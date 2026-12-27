//! GitHub Releases update checker and verified Windows self-updater.
//!
//! All network operations run off the UI thread and never touch the user's
//! save directory (`Documents\Genshin Tracker\`).

use std::fmt;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Display name shown in Settings → About and update dialogs.
pub const APP_NAME: &str = "Genshin Resource Tracker";
/// Currently compiled application version (`Cargo.toml`).
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Verified GitHub repository owner.
pub const GITHUB_OWNER: &str = "6Delta9";
/// Verified GitHub repository name.
pub const GITHUB_REPO: &str = "genshin-prefarm-tracker";
/// Creator's GitHub profile URL.
pub const GITHUB_PROFILE_URL: &str = "https://github.com/6Delta9";
/// Public GitHub repository URL.
pub const GITHUB_REPO_URL: &str = "https://github.com/6Delta9/genshin-prefarm-tracker";
/// Issue tracker URL.
pub const GITHUB_ISSUES_URL: &str = "https://github.com/6Delta9/genshin-prefarm-tracker/issues";
/// GitHub Releases latest endpoint for stable releases.
pub const GITHUB_RELEASES_API_URL: &str =
    "https://api.github.com/repos/6Delta9/genshin-prefarm-tracker/releases/latest";

const CHECKSUMS_ASSET_NAME: &str = "SHA256SUMS.txt";
const USER_AGENT: &str = concat!("genshin-prefarm-tracker/", env!("CARGO_PKG_VERSION"));
const DOWNLOAD_CHUNK_BYTES: usize = 64 * 1024;
const CHECK_TIMEOUT: Duration = Duration::from_secs(12);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(180);

/// Parsed stable `MAJOR.MINOR.PATCH` semantic version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Parses a stable `vX.Y.Z` or `X.Y.Z` version string, rejecting prereleases and build metadata.
#[must_use]
pub fn parse_stable_version(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    if stripped.is_empty() || stripped.contains('-') || stripped.contains('+') {
        return None;
    }
    let mut parts = stripped.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next()?.parse::<u32>().ok()?;
    let patch = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(SemVer {
        major,
        minor,
        patch,
    })
}

/// Returns `true` when `candidate` is a valid stable version strictly newer than `current`.
#[must_use]
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (
        parse_stable_version(current),
        parse_stable_version(candidate),
    ) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Metadata extracted from the latest stable GitHub Release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: SemVer,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub exe_asset_name: Option<String>,
    pub exe_download_url: Option<String>,
    pub exe_size: u64,
    pub sha256sums_url: Option<String>,
}

/// Event returned by [`UpdateManager::poll`] when a background task completes a transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollOutcome {
    None,
    UpdateAvailable,
    UpToDate(String),
    Error { silent: bool },
}

/// Live state displayed by the Settings → Updates card and the update prompt modal.
#[derive(Debug, Clone, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking {
        silent: bool,
    },
    UpToDate {
        version: String,
    },
    Available(ReleaseInfo),
    Downloading {
        release: ReleaseInfo,
        downloaded: u64,
        total: u64,
    },
    Verifying {
        release: ReleaseInfo,
    },
    ReadyToInstall {
        release: ReleaseInfo,
        staged_exe: PathBuf,
    },
    Error {
        message: String,
        silent: bool,
    },
}

enum WorkerEvent {
    UpToDate(String),
    Available(ReleaseInfo),
    DownloadProgress {
        release: ReleaseInfo,
        downloaded: u64,
        total: u64,
    },
    Verifying(ReleaseInfo),
    ReadyToInstall {
        release: ReleaseInfo,
        staged_exe: PathBuf,
    },
    Error {
        message: String,
        silent: bool,
    },
}

/// Coordinates background GitHub release checks and verified Windows executable downloads.
#[derive(Default)]
pub struct UpdateManager {
    pub status: UpdateStatus,
    rx: Option<Receiver<WorkerEvent>>,
}

impl UpdateManager {
    /// Returns `true` when a background check or download task is currently running.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        matches!(
            self.status,
            UpdateStatus::Checking { .. }
                | UpdateStatus::Downloading { .. }
                | UpdateStatus::Verifying { .. }
        )
    }

    /// Starts a non-blocking check against GitHub Releases.
    pub fn check_now(&mut self, ctx: &egui::Context, silent: bool) {
        if self.is_busy() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = UpdateStatus::Checking { silent };
        let repaint_ctx = ctx.clone();

        thread::spawn(move || {
            let event = match fetch_latest_release() {
                Ok(release) if is_newer_version(CURRENT_VERSION, &release.tag_name) => {
                    WorkerEvent::Available(release)
                }
                Ok(_) => WorkerEvent::UpToDate(CURRENT_VERSION.to_owned()),
                Err(message) => WorkerEvent::Error { message, silent },
            };
            let _ = tx.send(event);
            repaint_ctx.request_repaint();
        });
    }

    /// Begins streaming download + SHA-256 verification of the Windows executable release.
    pub fn start_update(
        &mut self,
        ctx: &egui::Context,
        release: ReleaseInfo,
        staging_dir: PathBuf,
    ) {
        if self.is_busy() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = UpdateStatus::Downloading {
            release: release.clone(),
            downloaded: 0,
            total: release.exe_size,
        };
        let repaint_ctx = ctx.clone();

        thread::spawn(move || {
            let result = download_and_verify_release(&release, &staging_dir, &tx, &repaint_ctx);
            match result {
                Ok(staged_exe) => {
                    let _ = tx.send(WorkerEvent::ReadyToInstall {
                        release,
                        staged_exe,
                    });
                }
                Err(message) => {
                    let _ = tx.send(WorkerEvent::Error {
                        message,
                        silent: false,
                    });
                }
            }
            repaint_ctx.request_repaint();
        });
    }

    /// Polls any pending worker events without blocking the UI thread.
    ///
    /// Returns a [`PollOutcome`] when a background check finishes with a notable result.
    pub fn poll(&mut self) -> PollOutcome {
        let Some(rx) = self.rx.as_ref() else {
            return PollOutcome::None;
        };
        let mut outcome = PollOutcome::None;
        let mut finished = false;

        while let Ok(event) = rx.try_recv() {
            match event {
                WorkerEvent::UpToDate(version) => {
                    self.status = UpdateStatus::UpToDate {
                        version: version.clone(),
                    };
                    outcome = PollOutcome::UpToDate(version);
                    finished = true;
                }
                WorkerEvent::Available(release) => {
                    self.status = UpdateStatus::Available(release);
                    outcome = PollOutcome::UpdateAvailable;
                    finished = true;
                }
                WorkerEvent::DownloadProgress {
                    release,
                    downloaded,
                    total,
                } => {
                    self.status = UpdateStatus::Downloading {
                        release,
                        downloaded,
                        total,
                    };
                }
                WorkerEvent::Verifying(release) => {
                    self.status = UpdateStatus::Verifying { release };
                }
                WorkerEvent::ReadyToInstall {
                    release,
                    staged_exe,
                } => {
                    self.status = UpdateStatus::ReadyToInstall {
                        release,
                        staged_exe,
                    };
                    finished = true;
                }
                WorkerEvent::Error { message, silent } => {
                    self.status = UpdateStatus::Error { message, silent };
                    outcome = PollOutcome::Error { silent };
                    finished = true;
                }
            }
        }

        if finished {
            self.rx = None;
        }
        outcome
    }

    /// Replaces the current status with a non-silent error (for example if installer launch fails).
    pub fn set_error(&mut self, message: String) {
        self.rx = None;
        self.status = UpdateStatus::Error {
            message,
            silent: false,
        };
    }
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn is_exe_asset(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
}

fn select_windows_exe_asset(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
    let preferred_setup = assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        is_exe_asset(&a.name) && lower.contains("windows") && lower.contains("setup")
    });
    if preferred_setup.is_some() {
        return preferred_setup;
    }
    let preferred_x64 = assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        is_exe_asset(&a.name) && (lower.contains("windows") || lower.contains("x64"))
    });
    preferred_x64.or_else(|| assets.iter().find(|a| is_exe_asset(&a.name)))
}

fn parse_release_json(json_text: &str) -> Result<ReleaseInfo, String> {
    let release: GitHubRelease =
        serde_json::from_str(json_text).map_err(|e| format!("Invalid release metadata: {e}"))?;
    if release.draft || release.prerelease {
        return Err("Latest release endpoint did not return a stable release.".to_owned());
    }
    let version = parse_stable_version(&release.tag_name)
        .ok_or_else(|| format!("Unsupported release version tag: {}", release.tag_name))?;
    let exe_asset = select_windows_exe_asset(&release.assets);
    let sha256sums_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(CHECKSUMS_ASSET_NAME));

    Ok(ReleaseInfo {
        tag_name: release.tag_name,
        version,
        name: if release.name.trim().is_empty() {
            format!("Release v{version}")
        } else {
            release.name
        },
        body: release.body,
        html_url: release.html_url,
        exe_asset_name: exe_asset.map(|a| a.name.clone()),
        exe_download_url: exe_asset.map(|a| a.browser_download_url.clone()),
        exe_size: exe_asset.map_or(0, |a| a.size),
        sha256sums_url: sha256sums_asset.map(|a| a.browser_download_url.clone()),
    })
}

fn make_agent(timeout: Duration) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(true)
        .tls_config(tls)
        .user_agent(USER_AGENT)
        .build();
    config.into()
}

fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let agent = make_agent(CHECK_TIMEOUT);
    let mut response = agent
        .get(GITHUB_RELEASES_API_URL)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| friendly_http_error(&e))?;
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Failed reading update metadata: {e}"))?;
    parse_release_json(&text)
}

fn friendly_http_error(err: &ureq::Error) -> String {
    match err {
        ureq::Error::StatusCode(403) => {
            "GitHub API rate limit reached. Please try again later.".to_owned()
        }
        ureq::Error::StatusCode(404) => "No published GitHub release was found yet.".to_owned(),
        ureq::Error::StatusCode(code) => format!("GitHub returned HTTP {code}."),
        ureq::Error::Timeout(_) => {
            "Connection timed out. You can continue using the app offline.".to_owned()
        }
        _ => {
            "Unable to reach GitHub. Check your internet connection or continue offline.".to_owned()
        }
    }
}

/// Parses a `SHA256SUMS.txt` file and returns the lowercase 64-char SHA-256 hex digest
/// matching `target_filename` (case-insensitive).
#[must_use]
pub fn parse_sha256sums(text: &str, target_filename: &str) -> Option<String> {
    let target = target_filename.trim();
    if target.is_empty() {
        return None;
    }

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((digest, rest)) = trimmed.split_once(char::is_whitespace) else {
            continue;
        };
        let clean_name = rest.trim().trim_start_matches('*');
        if digest.len() == 64
            && digest.chars().all(|c| c.is_ascii_hexdigit())
            && clean_name.eq_ignore_ascii_case(target)
        {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

/// Verifies that `path` is a non-empty Windows PE (`MZ`) executable and matches `expected_sha256`.
///
/// # Errors
/// Returns a user-facing message when the file is unreadable, truncated, not a PE binary,
/// or fails its SHA-256 integrity check.
pub fn verify_downloaded_exe(path: &Path, expected_sha256: &str) -> Result<(), String> {
    let expected = expected_sha256.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Release checksum metadata is missing or invalid.".to_owned());
    }

    let mut file =
        File::open(path).map_err(|e| format!("Failed to read downloaded update file: {e}"))?;
    let mut header = [0u8; 2];
    file.read_exact(&mut header)
        .map_err(|_| "Downloaded update file is incomplete.".to_owned())?;
    if header != *b"MZ" {
        return Err("Downloaded file is not a valid Windows executable.".to_owned());
    }

    let mut hasher = Sha256::new();
    hasher.update(header);
    let mut buf = vec![0u8; DOWNLOAD_CHUNK_BYTES].into_boxed_slice();
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed hashing downloaded update: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }

    let actual = hex_lower(&hasher.finalize());
    if actual != expected {
        return Err("Integrity check failed: SHA-256 checksum mismatch.".to_owned());
    }
    Ok(())
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = fmt::Write::write_fmt(&mut out, format_args!("{byte:02x}"));
    }
    out
}

fn download_and_verify_release(
    release: &ReleaseInfo,
    staging_dir: &Path,
    tx: &Sender<WorkerEvent>,
    repaint_ctx: &egui::Context,
) -> Result<PathBuf, String> {
    let exe_name = release
        .exe_asset_name
        .as_deref()
        .ok_or_else(|| "This release does not include a Windows .exe asset.".to_owned())?;
    let exe_url = release
        .exe_download_url
        .as_deref()
        .ok_or_else(|| "Release download URL is missing.".to_owned())?;
    if !exe_url.starts_with("https://") {
        return Err("Refusing to download update over a non-HTTPS connection.".to_owned());
    }
    let sums_url = release.sha256sums_url.as_deref().ok_or_else(|| {
        "Release is missing SHA256SUMS.txt; automatic install was aborted for safety.".to_owned()
    })?;
    if !sums_url.starts_with("https://") {
        return Err("Refusing to fetch checksums over a non-HTTPS connection.".to_owned());
    }

    fs::create_dir_all(staging_dir)
        .map_err(|e| format!("Failed to prepare update download folder: {e}"))?;

    // 1. Fetch official SHA256SUMS.txt before trusting the downloaded binary.
    let check_agent = make_agent(CHECK_TIMEOUT);
    let mut sums_resp = check_agent
        .get(sums_url)
        .call()
        .map_err(|e| friendly_http_error(&e))?;
    let sums_text = sums_resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Failed reading checksum file: {e}"))?;
    let expected_sha256 = parse_sha256sums(&sums_text, exe_name).ok_or_else(|| {
        format!("No SHA-256 entry for {exe_name} was found in {CHECKSUMS_ASSET_NAME}.")
    })?;

    // 2. Stream the executable into a temporary staging path.
    let part_path = staging_dir.join(format!("genshin-tracker-{}.download", release.version));
    let staged_path = staging_dir.join(format!("genshin-tracker-{}.exe", release.version));
    let _ = fs::remove_file(&part_path);
    let _ = fs::remove_file(&staged_path);

    let dl_agent = make_agent(DOWNLOAD_TIMEOUT);
    let mut response = dl_agent
        .get(exe_url)
        .call()
        .map_err(|e| friendly_http_error(&e))?;
    let total = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(release.exe_size);

    let mut reader = response.body_mut().as_reader();
    let mut file = File::create(&part_path)
        .map_err(|e| format!("Failed creating temporary update file: {e}"))?;
    let mut buf = vec![0u8; DOWNLOAD_CHUNK_BYTES];
    let mut downloaded: u64 = 0;
    let mut last_reported: u64 = 0;

    loop {
        let n = reader.read(&mut buf).map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Download interrupted: {e}")
        })?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Failed writing update file: {e}")
        })?;
        downloaded = downloaded.saturating_add(n as u64);

        if downloaded.saturating_sub(last_reported) >= 128 * 1024
            || (total > 0 && downloaded >= total)
        {
            last_reported = downloaded;
            let _ = tx.send(WorkerEvent::DownloadProgress {
                release: release.clone(),
                downloaded,
                total,
            });
            repaint_ctx.request_repaint();
        }
    }
    file.flush()
        .map_err(|e| format!("Failed flushing downloaded update: {e}"))?;
    drop(file);

    // 3. Verify PE header & SHA-256 digest before renaming to staged .exe.
    let _ = tx.send(WorkerEvent::Verifying(release.clone()));
    repaint_ctx.request_repaint();

    if let Err(err) = verify_downloaded_exe(&part_path, &expected_sha256) {
        let _ = fs::remove_file(&part_path);
        return Err(err);
    }

    fs::rename(&part_path, &staged_path)
        .map_err(|e| format!("Failed finalizing staged update: {e}"))?;
    Ok(staged_path)
}

/// Formats a byte count compactly (`14.2 MB`, `512 KB`).
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "Display-only byte formatting does not require exact precision beyond 53 bits"
    )]
    let b = bytes as f64;
    if b >= MIB {
        format!("{:.1} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

/// Default temporary staging directory for update downloads (never inside `Documents\Genshin Tracker`).
#[must_use]
pub fn default_staging_dir() -> PathBuf {
    std::env::temp_dir().join("genshin_tracker_update")
}

/// Launches a detached Windows swap-and-restart script using environment variables (safe against
/// spaces/special characters in paths) and a `.bak` rollback copy.
///
/// The script never reads, modifies, or deletes `Documents\Genshin Tracker\`.
///
/// # Errors
/// Returns an error if the current executable cannot be located, the script cannot be written,
/// or launching on a non-Windows platform is attempted.
#[cfg(target_os = "windows")]
pub fn launch_windows_installer_and_exit(staged_exe: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const SWAP_SCRIPT: &str = "\
@echo off\r\n\
setlocal EnableExtensions\r\n\
set \"TRIES=0\"\r\n\
:wait_exit\r\n\
tasklist /FI \"PID eq %GT_PID%\" /NH 2>NUL | findstr /R \"\\<%GT_PID%\\>\" >NUL\r\n\
if not errorlevel 1 (\r\n\
  set /a TRIES+=1\r\n\
  if %TRIES% GEQ 30 goto done\r\n\
  ping -n 2 127.0.0.1 >NUL\r\n\
  goto wait_exit\r\n\
)\r\n\
set \"COPY_TRIES=0\"\r\n\
if exist \"%GT_BAK%\" del /F /Q \"%GT_BAK%\" >NUL 2>&1\r\n\
if exist \"%GT_DST%\" copy /Y \"%GT_DST%\" \"%GT_BAK%\" >NUL 2>&1\r\n\
:do_copy\r\n\
copy /Y \"%GT_SRC%\" \"%GT_DST%\" >NUL 2>&1\r\n\
if errorlevel 1 (\r\n\
  set /a COPY_TRIES+=1\r\n\
  if %COPY_TRIES% GEQ 8 (\r\n\
    if exist \"%GT_BAK%\" move /Y \"%GT_BAK%\" \"%GT_DST%\" >NUL 2>&1\r\n\
    goto done\r\n\
  )\r\n\
  ping -n 2 127.0.0.1 >NUL\r\n\
  goto do_copy\r\n\
)\r\n\
if exist \"%GT_BAK%\" del /F /Q \"%GT_BAK%\" >NUL 2>&1\r\n\
if exist \"%GT_SRC%\" del /F /Q \"%GT_SRC%\" >NUL 2>&1\r\n\
start \"\" \"%GT_DST%\"\r\n\
:done\r\n\
del /F /Q \"%~f0\" >NUL 2>&1\r\n";

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Could not determine current executable path: {e}"))?;
    if !staged_exe.is_file() {
        return Err("Staged update executable is no longer present.".to_owned());
    }
    let bak_exe = current_exe.with_extension("exe.bak");
    let script_path = std::env::temp_dir().join("genshin_tracker_apply_update.cmd");
    fs::write(&script_path, SWAP_SCRIPT)
        .map_err(|e| format!("Could not write update swap script: {e}"))?;

    Command::new("cmd")
        .args(["/C"])
        .arg(&script_path)
        .env("GT_PID", std::process::id().to_string())
        .env("GT_SRC", staged_exe)
        .env("GT_DST", &current_exe)
        .env("GT_BAK", &bak_exe)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed launching update installer: {e}"))?;
    Ok(())
}

/// Non-Windows stub returning a clear message so callers direct users to GitHub Releases.
#[cfg(not(target_os = "windows"))]
pub fn launch_windows_installer_and_exit(_staged_exe: &Path) -> Result<(), String> {
    Err("Automatic executable replacement is only supported on Windows.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_stable_version_handles_valid_and_rejects_prerelease() {
        assert_eq!(
            parse_stable_version("v0.7.0"),
            Some(SemVer {
                major: 0,
                minor: 7,
                patch: 0
            })
        );
        assert_eq!(
            parse_stable_version("1.12.3"),
            Some(SemVer {
                major: 1,
                minor: 12,
                patch: 3
            })
        );
        assert_eq!(parse_stable_version("v0.8.0-rc.1"), None);
        assert_eq!(parse_stable_version("0.8.0+build5"), None);
        assert_eq!(parse_stable_version("0.8"), None);
        assert_eq!(parse_stable_version(""), None);
    }

    #[test]
    fn version_comparison_is_numeric_not_lexicographic() {
        assert!(is_newer_version("0.6.0", "v0.7.0"));
        assert!(is_newer_version("0.9.9", "v0.10.0"));
        assert!(is_newer_version("0.7.0", "1.0.0"));
        assert!(!is_newer_version("0.7.0", "v0.7.0"));
        assert!(!is_newer_version("0.7.0", "v0.6.9"));
        assert!(!is_newer_version("0.7.0", "v0.8.0-beta.1"));
    }

    #[test]
    fn parse_sha256sums_matches_binary_and_text_formats() {
        let hash = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";
        let upper = hash.to_ascii_uppercase();
        let text = format!(
            "# release checksums\n{upper}  Genshin-Tracker-v0.7.0-windows-x64.exe\n{hash} *other.bin\n"
        );
        assert_eq!(
            parse_sha256sums(&text, "genshin-tracker-v0.7.0-windows-x64.exe").as_deref(),
            Some(hash)
        );
        assert_eq!(parse_sha256sums(&text, "other.bin").as_deref(), Some(hash));
        assert_eq!(parse_sha256sums(&text, "missing.exe"), None);
    }

    #[test]
    fn parse_release_json_selects_windows_exe_and_checksums() {
        let sample = r#"{
            "tag_name": "v0.8.0",
            "name": "v0.8.0 Release",
            "body": "Notes here",
            "html_url": "https://github.com/6Delta9/genshin-prefarm-tracker/releases/tag/v0.8.0",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "Genshin-Tracker-v0.8.0-windows-x64.exe",
                    "browser_download_url": "https://github.com/6Delta9/genshin-prefarm-tracker/releases/download/v0.8.0/Genshin-Tracker-v0.8.0-windows-x64.exe",
                    "size": 18000000
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/6Delta9/genshin-prefarm-tracker/releases/download/v0.8.0/SHA256SUMS.txt",
                    "size": 105
                }
            ]
        }"#;
        let info = parse_release_json(sample);
        assert!(info.is_ok());
        if let Ok(info) = info {
            assert_eq!(
                info.version,
                SemVer {
                    major: 0,
                    minor: 8,
                    patch: 0
                }
            );
            assert_eq!(
                info.exe_asset_name.as_deref(),
                Some("Genshin-Tracker-v0.8.0-windows-x64.exe")
            );
            assert!(info.sha256sums_url.is_some());
        }
    }

    #[test]
    fn verify_downloaded_exe_accepts_valid_pe_and_rejects_tampering() {
        let temp_dir = std::env::temp_dir().join(format!("gt_updater_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&temp_dir);
        let good_path = temp_dir.join("good.exe");
        let payload = b"MZfake-pe-payload-for-verification-test";
        assert!(fs::write(&good_path, payload).is_ok());

        let mut hasher = Sha256::new();
        hasher.update(payload);
        let digest = hex_lower(&hasher.finalize());

        assert!(verify_downloaded_exe(&good_path, &digest).is_ok());
        assert!(
            verify_downloaded_exe(
                &good_path,
                "0000000000000000000000000000000000000000000000000000000000000000"
            )
            .is_err()
        );

        let bad_pe = temp_dir.join("not_pe.exe");
        let bad_bytes = b"not-a-pe-executable";
        assert!(fs::write(&bad_pe, bad_bytes).is_ok());
        let mut h2 = Sha256::new();
        h2.update(bad_bytes);
        let bad_digest = hex_lower(&h2.finalize());
        assert!(verify_downloaded_exe(&bad_pe, &bad_digest).is_err());

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn make_agent_configures_native_tls() {
        let agent = make_agent(CHECK_TIMEOUT);
        assert_eq!(
            agent.config().tls_config().provider(),
            ureq::tls::TlsProvider::NativeTls
        );
    }

    #[test]
    fn poll_reports_available_up_to_date_and_error_outcomes() {
        let sample_release = ReleaseInfo {
            tag_name: "v0.8.0".to_owned(),
            version: SemVer {
                major: 0,
                minor: 8,
                patch: 0,
            },
            name: "v0.8.0".to_owned(),
            body: "Changelog".to_owned(),
            html_url: GITHUB_REPO_URL.to_owned(),
            exe_asset_name: Some("Genshin-Tracker-v0.8.0-windows-x64.exe".to_owned()),
            exe_download_url: Some("https://example.com/update.exe".to_owned()),
            exe_size: 1024,
            sha256sums_url: Some("https://example.com/SHA256SUMS.txt".to_owned()),
        };

        let mut mgr = UpdateManager::default();
        assert_eq!(mgr.poll(), PollOutcome::None);

        let (tx, rx) = mpsc::channel();
        mgr.rx = Some(rx);
        assert!(tx.send(WorkerEvent::Available(sample_release)).is_ok());
        assert_eq!(mgr.poll(), PollOutcome::UpdateAvailable);
        assert!(matches!(mgr.status, UpdateStatus::Available(_)));
        assert!(mgr.rx.is_none());

        let (tx, rx) = mpsc::channel();
        mgr.rx = Some(rx);
        assert!(tx.send(WorkerEvent::UpToDate("0.7.1".to_owned())).is_ok());
        assert_eq!(mgr.poll(), PollOutcome::UpToDate("0.7.1".to_owned()));
        assert!(matches!(mgr.status, UpdateStatus::UpToDate { .. }));

        let (tx, rx) = mpsc::channel();
        mgr.rx = Some(rx);
        assert!(
            tx.send(WorkerEvent::Error {
                message: "offline".to_owned(),
                silent: true,
            })
            .is_ok()
        );
        assert_eq!(mgr.poll(), PollOutcome::Error { silent: true });
        assert!(matches!(
            mgr.status,
            UpdateStatus::Error { silent: true, .. }
        ));
    }
}
