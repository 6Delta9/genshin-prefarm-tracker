//! Atomic JSON persistence and validated local image import.

use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::{ProjectDirs, UserDirs};
use image::ImageFormat;
use image::imageops::FilterType;

use crate::domain::model::TrackerState;

const STATE_FILE_NAME: &str = "tracker_state.json";
const STATE_TMP_NAME: &str = "tracker_state.json.tmp";
const MAX_IMAGE_DIM: u32 = 384;
const MAX_PORTRAIT_WIDTH: u32 = 384;
const MAX_PORTRAIT_HEIGHT: u32 = 512;

static IMAGE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Errors returned by [`AppStorage`] persistence and image import operations.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Image decoding or encoding error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Image has zero width or height")]
    EmptyImage,
}

/// Manages local JSON state persistence and imported square PNG thumbnails.
#[derive(Debug, Clone)]
pub struct AppStorage {
    data_dir: PathBuf,
    images_dir: PathBuf,
}

impl AppStorage {
    /// Creates storage rooted at `Documents/Genshin Tracker` (falling back to the local app
    /// data directory or `"data"`), and non-destructively migrates any legacy `%LOCALAPPDATA%`
    /// save if the Documents folder has no saved state yet.
    #[must_use]
    pub fn default_location() -> Self {
        let legacy_root = ProjectDirs::from("com", "genshin-tracker", "GenshinTracker")
            .map(|proj| proj.data_local_dir().to_path_buf());
        let documents_root = UserDirs::new()
            .and_then(|dirs| dirs.document_dir().map(|doc| doc.join("Genshin Tracker")));

        let root = documents_root
            .or_else(|| legacy_root.clone())
            .unwrap_or_else(|| PathBuf::from("data"));

        let storage = Self::with_root(root);
        if let Some(legacy_dir) = legacy_root
            && legacy_dir != storage.data_dir
        {
            storage.migrate_from_legacy_dir(&legacy_dir);
        }
        storage
    }

    /// Creates storage rooted at `root`, storing images in `root/images`.
    #[must_use]
    pub fn with_root(root: PathBuf) -> Self {
        let images_dir = root.join("images");
        Self {
            data_dir: root,
            images_dir,
        }
    }

    /// Returns the root data directory used by this storage instance.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Loads `tracker_state.json`, returning [`TrackerState::default()`] if it does not exist yet.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Io`] if reading the file fails for any reason other than
    /// [`std::io::ErrorKind::NotFound`], or [`StorageError::Json`] if the file contains invalid JSON.
    pub fn load_state(&self) -> Result<TrackerState, StorageError> {
        let path = self.data_dir.join(STATE_FILE_NAME);
        match std::fs::read_to_string(&path) {
            Ok(contents) => Ok(serde_json::from_str(&contents)?),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(TrackerState::default()),
            Err(err) => Err(StorageError::Io(err)),
        }
    }

    /// Atomically persists `state` as pretty-printed JSON to `tracker_state.json`.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Json`] if serialization fails, or [`StorageError::Io`] if creating
    /// the data directory, writing/syncing the temporary file, or replacing the target file fails.
    pub fn save_state(&self, state: &TrackerState) -> Result<(), StorageError> {
        std::fs::create_dir_all(&self.data_dir)?;
        let json = serde_json::to_string_pretty(state)?;
        let dest = self.data_dir.join(STATE_FILE_NAME);
        let tmp = self.data_dir.join(STATE_TMP_NAME);

        {
            let mut file = std::fs::File::create(&tmp)?;
            file.write_all(json.as_bytes())?;
            file.flush()?;
            file.sync_all()?;
        }

        if let Err(err) = std::fs::rename(&tmp, &dest) {
            if dest.exists() {
                std::fs::remove_file(&dest)?;
                std::fs::rename(&tmp, &dest)?;
            } else {
                return Err(StorageError::Io(err));
            }
        }

        Ok(())
    }

    /// Decodes a local image, center-crops it to a square, downscales to at most 384×384,
    /// saves it as a PNG under `images/`, and returns its relative filename.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Io`] if creating `images/` fails, [`StorageError::Image`] if
    /// decoding or PNG encoding fails, or [`StorageError::EmptyImage`] if either dimension is zero.
    pub fn import_image(&self, source: &Path) -> Result<String, StorageError> {
        let img = open_non_empty_image(source)?;
        let width = img.width();
        let height = img.height();

        let side = width.min(height);
        let x = (width - side) / 2;
        let y = (height - side) / 2;
        let cropped = img.crop_imm(x, y, side, side);

        let processed = if cropped.width() > MAX_IMAGE_DIM || cropped.height() > MAX_IMAGE_DIM {
            cropped.resize_exact(MAX_IMAGE_DIM, MAX_IMAGE_DIM, FilterType::Lanczos3)
        } else {
            cropped
        };

        self.save_processed_image(&processed)
    }

    /// Decodes a local image, crops it to a 3:4 vertical portrait (with top bias for faces),
    /// downscales to at most 384×512, saves it as a PNG under `images/`, and returns its relative
    /// filename.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError::Io`] if creating `images/` fails, [`StorageError::Image`] if
    /// decoding or PNG encoding fails, or [`StorageError::EmptyImage`] if either dimension is zero.
    pub fn import_portrait_image(&self, source: &Path) -> Result<String, StorageError> {
        let img = open_non_empty_image(source)?;
        let width = img.width();
        let height = img.height();

        let cropped = match (width * 4).cmp(&(height * 3)) {
            std::cmp::Ordering::Greater => {
                let target_w = ((height * 3) / 4).max(1);
                let x = (width - target_w) / 2;
                img.crop_imm(x, 0, target_w, height)
            }
            std::cmp::Ordering::Less => {
                let target_h = ((width * 4) / 3).max(1);
                let y = (height - target_h) / 5;
                img.crop_imm(0, y, width, target_h)
            }
            std::cmp::Ordering::Equal => img,
        };

        let processed =
            if cropped.width() > MAX_PORTRAIT_WIDTH || cropped.height() > MAX_PORTRAIT_HEIGHT {
                cropped.resize_exact(
                    MAX_PORTRAIT_WIDTH,
                    MAX_PORTRAIT_HEIGHT,
                    FilterType::Lanczos3,
                )
            } else {
                cropped
            };

        self.save_processed_image(&processed)
    }

    fn save_processed_image(&self, img: &image::DynamicImage) -> Result<String, StorageError> {
        std::fs::create_dir_all(&self.images_dir)?;
        let filename = next_image_filename();
        let dest = self.images_dir.join(&filename);
        img.save_with_format(&dest, ImageFormat::Png)?;
        Ok(filename)
    }

    /// Resolves a relative image filename inside `images/`, rejecting empty strings,
    /// path separators, parent traversal, or multi-component paths.
    #[must_use]
    pub fn resolve_image_path(&self, filename: &str) -> Option<PathBuf> {
        if filename.is_empty()
            || filename.contains('/')
            || filename.contains('\\')
            || filename.contains("..")
        {
            return None;
        }

        let mut components = Path::new(filename).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(_)), None) => Some(self.images_dir.join(filename)),
            _ => None,
        }
    }

    /// Deletes a previously imported image if `filename` is valid and the file exists.
    pub fn delete_image_if_exists(&self, filename: &str) {
        if let Some(path) = self.resolve_image_path(filename) {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Non-destructively copies `tracker_state.json` and `images/*` from an older save folder
    /// if the current data directory does not yet have a state file.
    pub fn migrate_from_legacy_dir(&self, legacy_root: &Path) {
        let dest_state = self.data_dir.join(STATE_FILE_NAME);
        let src_state = legacy_root.join(STATE_FILE_NAME);
        if dest_state.exists() || !src_state.exists() {
            return;
        }

        if std::fs::create_dir_all(&self.data_dir).is_err() {
            return;
        }
        let _ = std::fs::copy(&src_state, &dest_state);

        let src_images = legacy_root.join("images");
        if src_images.is_dir()
            && std::fs::create_dir_all(&self.images_dir).is_ok()
            && let Ok(entries) = std::fs::read_dir(&src_images)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && let Some(name) = path.file_name()
                {
                    let dest_img = self.images_dir.join(name);
                    if !dest_img.exists() {
                        let _ = std::fs::copy(&path, &dest_img);
                    }
                }
            }
        }
    }

    /// Ensures the save folder exists and opens it in the OS file explorer.
    pub fn open_data_dir(&self) {
        let _ = std::fs::create_dir_all(&self.data_dir);
        #[cfg(target_os = "windows")]
        let _ = std::process::Command::new("explorer")
            .arg(&self.data_dir)
            .spawn();
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open")
            .arg(&self.data_dir)
            .spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open")
            .arg(&self.data_dir)
            .spawn();
    }
}

fn open_non_empty_image(source: &Path) -> Result<image::DynamicImage, StorageError> {
    let img = image::open(source)?;
    if img.width() == 0 || img.height() == 0 {
        return Err(StorageError::EmptyImage);
    }
    Ok(img)
}

fn next_image_filename() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let counter = IMAGE_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("img_{nanos}_{counter}.png")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::Element;
    use image::{Rgba, RgbaImage};

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDirGuard {
        path: PathBuf,
    }

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let id = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
            let pid = std::process::id();
            let path =
                std::env::temp_dir().join(format!("genshin_tracker_test_{label}_{pid}_{id}"));
            if let Err(err) = std::fs::create_dir_all(&path) {
                panic!("failed to create temp test dir: {err}");
            }
            Self { path }
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn empty_initial_load_returns_empty_state() {
        let temp = TempDirGuard::new("empty_load");
        let storage = AppStorage::with_root(temp.path.clone());

        let Ok(state) = storage.load_state() else {
            panic!("expected default state when file does not exist");
        };

        assert_eq!(state.characters.len(), 0);
        assert_eq!(state.selected_id, None);
        assert_eq!(state.version, 1);
    }

    #[test]
    fn save_and_reload_roundtrip_preserves_characters() {
        let temp = TempDirGuard::new("roundtrip");
        let storage = AppStorage::with_root(temp.path.clone());

        let mut state = TrackerState::default();
        let id1 = state.add_character("Furina".to_owned(), Element::Hydro, true);
        let id2 = state.add_character("Bennett".to_owned(), Element::Pyro, false);
        assert_eq!(state.selected_id, Some(id2));

        if let Err(err) = storage.save_state(&state) {
            panic!("failed to save initial state: {err}");
        }

        // Verify overwriting an existing file also succeeds.
        state.selected_id = Some(id1);
        if let Err(err) = storage.save_state(&state) {
            panic!("failed to overwrite state: {err}");
        }

        let Ok(reloaded) = storage.load_state() else {
            panic!("failed to reload saved state");
        };

        assert_eq!(reloaded, state);
        assert_eq!(reloaded.characters.len(), 2);
        assert_eq!(reloaded.characters[0].name, "Furina");
        assert_eq!(reloaded.characters[1].name, "Bennett");
    }

    #[test]
    fn import_image_crops_and_downscales_png_and_rejects_text() {
        let temp = TempDirGuard::new("import_image");
        let storage = AppStorage::with_root(temp.path.clone());

        // 1. Large non-square PNG (600x400) -> cropped to 400x400 -> downscaled to 384x384.
        let large_src = temp.path.join("large.png");
        let large_img = RgbaImage::from_pixel(600, 400, Rgba([120, 180, 240, 255]));
        if let Err(err) = large_img.save_with_format(&large_src, ImageFormat::Png) {
            panic!("failed to write test PNG: {err}");
        }

        let Ok(filename) = storage.import_image(&large_src) else {
            panic!("expected large PNG import to succeed");
        };
        assert!(filename.starts_with("img_"));
        assert!(
            Path::new(&filename)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        );

        let Some(resolved) = storage.resolve_image_path(&filename) else {
            panic!("expected imported filename to resolve");
        };
        assert!(resolved.exists());

        let Ok(imported) = image::open(&resolved) else {
            panic!("failed to reopen imported PNG");
        };
        assert_eq!((imported.width(), imported.height()), (384, 384));

        // 2. Small non-square PNG (100x60) -> cropped to 60x60, not upscaled.
        let small_src = temp.path.join("small.png");
        let small_img = RgbaImage::from_pixel(100, 60, Rgba([200, 90, 90, 255]));
        if let Err(err) = small_img.save_with_format(&small_src, ImageFormat::Png) {
            panic!("failed to write small test PNG: {err}");
        }

        let Ok(small_name) = storage.import_image(&small_src) else {
            panic!("expected small PNG import to succeed");
        };
        let Some(small_resolved) = storage.resolve_image_path(&small_name) else {
            panic!("expected small filename to resolve");
        };
        let Ok(small_imported) = image::open(&small_resolved) else {
            panic!("failed to reopen small imported PNG");
        };
        assert_eq!((small_imported.width(), small_imported.height()), (60, 60));

        // 3. Delete imported image.
        storage.delete_image_if_exists(&filename);
        assert!(!resolved.exists());

        // 4. Reject non-image text file.
        let text_src = temp.path.join("not_an_image.txt");
        if let Err(err) = std::fs::write(&text_src, b"not a valid image") {
            panic!("failed to write text file: {err}");
        }
        assert!(storage.import_image(&text_src).is_err());
    }

    #[test]
    fn resolve_image_path_rejects_unsafe_inputs() {
        let temp = TempDirGuard::new("resolve_path");
        let storage = AppStorage::with_root(temp.path.clone());

        assert_eq!(storage.resolve_image_path(""), None);
        assert_eq!(storage.resolve_image_path("../secret.png"), None);
        assert_eq!(storage.resolve_image_path("a/b.png"), None);
        assert_eq!(storage.resolve_image_path(r"a\b.png"), None);
        assert_eq!(storage.resolve_image_path("."), None);

        let valid = storage.resolve_image_path("img_12345_0.png");
        assert_eq!(
            valid,
            Some(temp.path.join("images").join("img_12345_0.png"))
        );
    }

    #[test]
    fn import_portrait_image_crops_to_three_by_four_and_caps_at_384x512() {
        let temp = TempDirGuard::new("import_portrait");
        let storage = AppStorage::with_root(temp.path.clone());

        // 1. Wide image (800x400) -> 300x400 (exact 3:4, no upscaling).
        let wide_src = temp.path.join("wide.png");
        let wide_img = RgbaImage::from_pixel(800, 400, Rgba([100, 140, 220, 255]));
        if let Err(err) = wide_img.save_with_format(&wide_src, ImageFormat::Png) {
            panic!("failed to write wide PNG: {err}");
        }
        let Ok(wide_name) = storage.import_portrait_image(&wide_src) else {
            panic!("expected wide portrait import to succeed");
        };
        let Some(wide_path) = storage.resolve_image_path(&wide_name) else {
            panic!("expected wide portrait filename to resolve");
        };
        let Ok(wide_out) = image::open(&wide_path) else {
            panic!("failed to reopen wide portrait PNG");
        };
        assert_eq!((wide_out.width(), wide_out.height()), (300, 400));

        // 2. Tall large image (600x1200) -> 600x800 -> downscaled to 384x512.
        let tall_src = temp.path.join("tall.png");
        let tall_img = RgbaImage::from_pixel(600, 1200, Rgba([220, 140, 100, 255]));
        if let Err(err) = tall_img.save_with_format(&tall_src, ImageFormat::Png) {
            panic!("failed to write tall PNG: {err}");
        }
        let Ok(tall_name) = storage.import_portrait_image(&tall_src) else {
            panic!("expected tall portrait import to succeed");
        };
        let Some(tall_path) = storage.resolve_image_path(&tall_name) else {
            panic!("expected tall portrait filename to resolve");
        };
        let Ok(tall_out) = image::open(&tall_path) else {
            panic!("failed to reopen tall portrait PNG");
        };
        assert_eq!((tall_out.width(), tall_out.height()), (384, 512));
    }

    #[test]
    fn migrate_from_legacy_dir_copies_when_dest_empty_and_never_overwrites() {
        let legacy_guard = TempDirGuard::new("migrate_legacy");
        let dest_guard = TempDirGuard::new("migrate_dest");

        let legacy_storage = AppStorage::with_root(legacy_guard.path.clone());
        let mut legacy_state = TrackerState::default();
        legacy_state.add_character(
            "Skirk".to_owned(),
            crate::domain::model::Element::Cryo,
            true,
        );
        if let Err(err) = legacy_storage.save_state(&legacy_state) {
            panic!("failed to save legacy state: {err}");
        }

        let src_img = legacy_guard.path.join("src.png");
        let rgba = RgbaImage::from_pixel(64, 64, Rgba([50, 120, 200, 255]));
        if let Err(err) = rgba.save_with_format(&src_img, ImageFormat::Png) {
            panic!("failed to write legacy png: {err}");
        }
        let Ok(img_name) = legacy_storage.import_image(&src_img) else {
            panic!("failed to import legacy png");
        };

        let dest_storage = AppStorage::with_root(dest_guard.path.clone());
        dest_storage.migrate_from_legacy_dir(&legacy_guard.path);

        let Ok(migrated) = dest_storage.load_state() else {
            panic!("failed to load migrated state");
        };
        assert_eq!(migrated.characters.len(), 1);
        assert_eq!(migrated.characters[0].name, "Skirk");
        let Some(migrated_img) = dest_storage.resolve_image_path(&img_name) else {
            panic!("expected migrated image path to resolve");
        };
        assert!(migrated_img.exists());

        // Now modify destination state and ensure a second migration never overwrites it.
        let mut new_state = migrated;
        new_state.add_character(
            "Dainsleif".to_owned(),
            crate::domain::model::Element::Unknown,
            true,
        );
        if let Err(err) = dest_storage.save_state(&new_state) {
            panic!("failed to save updated dest state: {err}");
        }

        dest_storage.migrate_from_legacy_dir(&legacy_guard.path);
        let Ok(after_second) = dest_storage.load_state() else {
            panic!("failed to reload dest state");
        };
        assert_eq!(after_second.characters.len(), 2);
    }
}
