<p align="center">
  <img src="assets/app_icon.png" alt="Genshin Resource Tracker App Icon" width="112" height="112" />
</p>

<h1 align="center">Genshin Resource Tracker</h1>

<p align="center">
  <strong>A fast, offline-first personal progression library for planning Genshin Impact characters, weapons, and pre-farm materials.</strong>
</p>

<p align="center">
  <a href="https://github.com/6Delta9/genshin-prefarm-tracker/releases/latest">
    <img src="https://img.shields.io/badge/Release-v0.8.1-d4a957?style=for-the-badge" alt="Release v0.8.1" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-1f6feb?style=for-the-badge" alt="Windows x64" />
  <img src="https://img.shields.io/badge/Built%20With-Rust%20%2B%20egui-ce422b?style=for-the-badge" alt="Built with Rust and egui" />
  <img src="https://img.shields.io/badge/100%25-Offline%20Catalog-2ea043?style=for-the-badge" alt="Offline Catalog" />
</p>

<p align="center">
  <a href="https://github.com/6Delta9/genshin-prefarm-tracker/releases/latest"><strong>Download Windows .exe (v0.8.1)</strong></a>
  &nbsp;•&nbsp;
  <a href="#screenshot-gallery">Screenshots</a>
  &nbsp;•&nbsp;
  <a href="#automatic-updates">Auto-Updates</a>
  &nbsp;•&nbsp;
  <a href="#build--test-from-source">Build from Source</a>
  &nbsp;•&nbsp;
  <a href="https://github.com/6Delta9/genshin-prefarm-tracker/issues">Report an Issue</a>
</p>

<p align="center">
  <img src="docs/screenshots/01-profile-home.png" alt="Genshin Resource Tracker cinematic profile home screen showing Furina banner, centered Twilight Lumine avatar, and tracked character posters" width="100%" />
</p>

---

## Why Use Genshin Resource Tracker?

Instead of juggling spreadsheets and browser tabs before a banner arrives, **Genshin Resource Tracker** gives you a crisp, movie-library-style desktop app built in pure Rust (`eframe`/`egui`). Everything you need — **131 playable characters**, **246 upgradeable weapons**, **483 material icons**, transparent portraits, fixed currency/gem icons, and a generated celestial wallpaper — is bundled straight inside a single **~19 MB Windows executable**.

- **Zero accounts, zero login, zero ads** — works completely offline from first launch.
- **Fast & lightweight** — ~505–605 ms cold window startup and ~186 MB working set across the entire 131-character grid thanks to bounded LRU texture caching.
- **Starts clean** — `My Characters` always begins empty so you only track the characters you care about.
- **Safe local saves** — atomic JSON writes inside your `Documents\Genshin Tracker` folder, preserved across updates.

---

## Download for Windows

No Rust, Cargo, or installer wizard is required.

1. Open the [**Latest Release (`v0.8.1`)**](https://github.com/6Delta9/genshin-prefarm-tracker/releases/latest).
2. Download **`Genshin-Tracker-v0.8.1-windows-x64.exe`** (single self-contained executable — all artwork, icons, and catalog data are embedded inside).
3. *(Optional)* Download **`SHA256SUMS.txt`** to verify integrity:
   ```powershell
   Get-FileHash .\Genshin-Tracker-v0.8.1-windows-x64.exe -Algorithm SHA256
   ```
4. Double-click the `.exe` to launch. Your progress saves automatically to `Documents\Genshin Tracker\`.

> **Upgrading from an older version (`v0.4.0`–`v0.8.0`)?** Simply replace your old `.exe` with the new one (or click **Update Now** from `v0.7.x`–`v0.8.0`). Your existing `tracker_state.json`, portraits, custom images, and preferences migrate automatically without data loss.

---

## Automatic Updates

Starting with `v0.7.0`, the app includes an **optional, verified Windows updater** in **Settings → Updates**:

- **Off the UI thread:** Optionally checks `releases/latest` on startup (can be disabled anytime with the **Automatically check for updates on startup** checkbox) or manually via **Check for Updates**.
- **Full user control:** When a newer stable release exists (prereleases are ignored), a compact prompt lets you **Update Now**, **View Release Notes**, or **Remind Me Later**.
- **Integrity-verified:** Streams the `.exe` to `%TEMP%`, confirms a valid Windows PE (`MZ`) header, and verifies its exact **SHA-256 digest** against the release's official `SHA256SUMS.txt` before touching the running binary.
- **Safe rollback & zero data loss:** A detached Windows swap script waits for the app to close, creates a `.bak` backup of the previous executable, swaps the new binary in, restarts the app, and restores the backup if copying ever fails. **`Documents\Genshin Tracker\` is never touched during updates.**

If you are offline or GitHub is unreachable, the app shows a friendly status message and stays 100% usable.

---

## Features

| Category | Highlights |
| --- | --- |
| **Cinematic Profile Library** | Wide hero banner with vertically centered **136×136** avatar (double-ring gold frame), account progression overview, elemental poster cards, and a **Built** badge toggle showing **100%** completion (`All`, `In Progress`, `Built` filters + 6 sort modes). |
| **Multiple Local Profiles** | Create, rename, switch, and safely delete independent local profiles (with confirmation). Each profile keeps its own roster, weapons, inventory, avatar, banner, and wallpaper while sharing the immutable offline catalog. |
| **131-Character Offline Library** | Browse every bundled playable character with transparent RGBA WebP portraits over vibrant 7-element gradients, search, rarity/element/weapon filters, duplicate prevention (added characters move cleanly from the Library into your Profile), and a `+ Custom` option for upcoming/TBD characters. |
| **246-Weapon Progression** | Optionally assign any matching weapon to a character with an instant picker (no entrance animation lag), track Lv. 1→90 ascension materials, Weapon EXP, Mystic Enhancement Ores, and Mora. Unequipping preserves progress; equipped weapons flow into Shared Inventory with zero double counting. |
| **Exact Material Math & Crafting** | Canonical Genshin leveling, ascension, and talent tables with **3:1 upward crafting** (never uncrafts downward), `Hidden / TBD` group toggles excluded from farmable progress, enlarged **125% default** Character Materials UI (adjustable `100%`–`175%` in **Settings**), one-click **Copy Material Name** buttons, and a quick **Interactive Map** link. |
| **Shared Inventory** | Aggregated view across all active (non-Built) characters and equipped weapons, with `Shortfall Only` toggle, category chips, search, and copy buttons. |
| **Fan Art & Avatar Picker** | Dedicated **Fan Art** tab with larger **84×84** tiles, bundled **Twilight Lumine** default portrait (`assets/profile.jpg`) plus **14 bundled fan art portraits** (`assets/avatars/`), multi-file local import into `fanart/`, custom uploads, and right-click gallery removal. |
| **Wallpaper & Appearance** | Pick custom images or use any character's artwork (`Set as Profile`) as Avatar, Banner, or Wallpaper with live preview, configurable **Blur Strength** (`1.0 px` default), **Brightness** (`90%` default), **Dark Overlay Opacity** (`35%` default), and **Reset Visuals / Reset All**. |
| **Performance & Memory Hygiene** | Bounded LRU texture cache (`72` catalog / `40` local), per-frame decode budget (`6`/frame), viewport culling, resized `256×256` default avatar upload, and CPU wallpaper buffer release once uploaded to GPU. |

---

## Screenshot Gallery

<table>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/01-profile-home.png" alt="Cinematic profile home screen" />
      <p align="center"><strong>1. Cinematic Profile Home</strong> — Large centered avatar, Furina banner blend, multi-profile switcher, elemental poster cards, and Built status badge.</p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/02-character-library.png" alt="Character Library grid" />
      <p align="center"><strong>2. Character Library</strong> — 131 bundled playable characters with transparent portraits, elemental gradients, search, and instant filtering.</p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/03-character-detail.png" alt="Character detail view" />
      <p align="center"><strong>3. Character Detail &amp; Materials</strong> — High-presence artwork header, framing controls, level/talent targets, and Mark as Built toggle.</p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/04-weapon-tracking.png" alt="Weapon selection and progression" />
      <p align="center"><strong>4. Weapon Tracking</strong> — Optional per-character weapon plan with Lv. 1→90 materials, EXP/ores, copy buttons, and preserved progress on unequip.</p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/05-shared-inventory.png" alt="Shared Inventory view" />
      <p align="center"><strong>5. Shared Inventory</strong> — Unified material totals across active characters and equipped weapons, automatically excluding Built characters.</p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/06-fanart-avatar-picker.png" alt="Fan Art avatar picker modal" />
      <p align="center"><strong>6. Fan Art Avatar Picker</strong> — Dedicated offline Fan Art gallery with larger 84×84 tiles, bundled Twilight Lumine default, and custom uploads.</p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/screenshots/07-appearance-customization.png" alt="Profile and wallpaper customization" />
      <p align="center"><strong>7. Profile &amp; Wallpaper Customization</strong> — Edit name, subtitle, Fan Art avatar, character banner preview, and live blurred wallpaper sliders.</p>
    </td>
    <td width="50%">
      <img src="docs/screenshots/08-settings-updates.png" alt="Settings, Updates, and About section" />
      <p align="center"><strong>8. Settings, Live Updates &amp; About</strong> — Official GitHub Releases check, startup toggle, save folder shortcut, catalog snapshot, and creator links.</p>
    </td>
  </tr>
</table>

---

## Getting Started

1. **Browse the Library:** Click **Library** in the compact left rail and click any character card to add them to **My Characters** with their artwork and exact materials pre-filled.
2. **Set Targets & Track Owned Materials:** Open a character poster to choose current/target levels and talents, type owned quantities (or use `-1` / `+1` / `+5` / `✓`), and toggle **Hidden / TBD** for unreleased materials.
3. **Assign a Weapon (Optional):** Click **Assign Weapon** inside a character's detail page to pick a matching weapon and track its ascension alongside the character.
4. **Customize Your Look:** Click your profile avatar to open the **Fan Art** picker, use **Set as Profile** on any character card or detail view to reuse their artwork with a live preview, or tune wallpaper blur/brightness/overlay in **Settings**.
5. **Mark Finished Characters as Built:** Click **Mark as Built** to preserve all data while excluding that character from active farming totals and Shared Inventory.

---

## Save Locations & Data Preservation

All user data stays strictly local in your Documents folder:

```text
Documents\Genshin Tracker\
├── tracker_state.json   # All local profiles, characters, weapons, counts, notes & settings (schema v2)
├── images\              # Imported custom portraits, avatars, banners, wallpapers & material icons
└── fanart\              # Your personal offline Fan Art avatar gallery (reusable across profiles)
```

- **Atomic writes:** State is saved safely to prevent corruption if the app closes unexpectedly.
- **Automatic migration:** Legacy `%LOCALAPPDATA%` saves migrate non-destructively to `Documents\Genshin Tracker\` when empty; schema v1 saves upgrade cleanly to v2 multi-profile format while preserving your custom wallpaper sliders and progress.
- **Isolated testing / portable override:** Set the optional `GENSHIN_TRACKER_DATA_DIR` environment variable to point the app at a custom save directory without touching your Documents folder.

---

## Build & Test from Source

Requires **Rust 1.95+** (Edition 2024) on Windows x64 (or desktop Rust toolchain).

```powershell
# Format check
cargo fmt --all -- --check

# Strict Clippy lints (zero warnings allowed)
cargo clippy --all-targets --all-features -- -D warnings

# Run full unit test suite
cargo test --all-features

# Build optimized single-file release executable
cargo build --release
```

The release binary is produced at `target\release\genshin-tracker.exe`.

> **Rebuilding the bundled catalog (optional):** `scripts/sync_genshin_catalog.py` regenerates `assets/catalog.json` and the `GPK1` binary asset pack (`assets/catalog_pack.bin`) for offline bundling.

---

## Asset Credits & Disclaimer

- Full provenance, counts, and bundled asset details live in [`assets/PROVENANCE.md`](assets/PROVENANCE.md).
- **Default Profile Avatar (`assets/profile.jpg`):** Bundled locally as the default avatar for new profiles (*Twilight Lumine*).
- **Fan Art Avatars (`assets/avatars/`):** 14 bundled square portraits (*Arlecchino I/II*, *Columbina*, *Flins*, *Kaedehara Kazuha*, *Nahida*, *Navia*, *Nefer*, *Raiden Shogun*, *Wanderer*, *Shenhe*, *Yoimiya I/II*, and *Zhongli*) alongside the default portrait (15 total). You can add more portraits anytime via **+ Add Fan Art...** in the picker, stored offline inside `Documents\Genshin Tracker\fanart\`.
- **Official Game Assets:** Character names, weapon names, material icons, and character artwork belong to HoYoverse / COGNOSPHERE.
- **Unofficial Fan Project:** Genshin Resource Tracker is an unofficial, non-commercial fan utility created by [6Delta9](https://github.com/6Delta9). It is not affiliated with, endorsed by, or sponsored by HoYoverse / COGNOSPHERE.

---

## Feedback & Issue Reporting

Found a bug, a missing material mapping, or have a feature idea? Open a ticket on the [**GitHub Issue Tracker**](https://github.com/6Delta9/genshin-prefarm-tracker/issues) or reach it directly from **Settings → About → Report an Issue** inside the app.
