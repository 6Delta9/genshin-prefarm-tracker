<p align="center">
  <img src="assets/app_icon.png" alt="Genshin Pre-Farm & Resource Tracker Icon" width="96" />
</p>

<h1 align="center">Genshin Pre-Farm & Resource Tracker</h1>

<p align="center">
  <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-d8b46a?style=flat-square" alt="Rust" />
  <img src="https://img.shields.io/github/v/release/6Delta9/genshin-prefarm-tracker?style=flat-square&color=52ba86" alt="Release" />
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-5caee2?style=flat-square" alt="Platform" />
  <img src="https://img.shields.io/badge/License-MIT-9aa6bd?style=flat-square" alt="License" />
</p>

A lightweight, fast, 100% offline desktop pre-farm & ascension calculator for **Genshin Impact** — built for planning upcoming, unreleased, or wishlist characters without spreadsheets or websites.

Starts completely empty: add only the characters you care about, set your level and talent targets, and track everything cleanly in one place.

![Genshin Pre-Farm & Resource Tracker](assets/screenshot.png)

---

## Download (Windows — No Rust Required)

1. Open the [**Latest Release**](https://github.com/6Delta9/genshin-prefarm-tracker/releases/latest).
2. Download `Genshin-Prefarm-Tracker-v0.4.0-windows-x64.zip`.
3. Extract the folder and double-click `genshin-tracker.exe`.

---

## Features at a Glance

- **Exact Canonical Genshin Math (`Lv. 1` → `Lv. 90` & Talents `1` → `10`):**
  Every 4★ and 5★ character uses the same ascension and talent costs — pick current & target milestones (or use one-click presets like `Lv 80+`, `Lv 90`, `1/9/9`, `8/8/8`, `9/9/9`, `10/10/10`) and get exact totals automatically.
- **3:1 Upward Crafting Built In:**
  Lower-tier surpluses for Elemental Gems, Common Enemy Drops, and Talent Books automatically craft upward at `3:1` (never downward), showing when lower tiers already cover higher tiers.
- **Hidden / TBD Toggles for Unreleased Characters:**
  Pre-farming an upcoming character whose boss drop, local specialty, or weekly boss isn't out yet? Mark those groups **Hide (TBD)** to keep your **Farmable Now** progress separate from your **Overall Total** while still seeing standard required counts.
- **Built-In Fixed Icons + Custom Character & Material Photos:**
  - **Fixed official icons & names (baked into the `.exe`):** **Elemental Gems** (auto-matched to your character's Element: *Agnidus Agate*, *Varunada Lazurite*, *Vayuda Turquoise*, *Vajrada Amethyst*, *Nagadus Emerald*, *Shivada Jade*, *Prithiva Topaz*), **Hero's Wit**, **Crown of Insight**, and **Mora**.
  - **Customizable character-specific slots:** **World Boss Material**, **Local Specialty**, **Common Enemy Drops**, **Talent Books**, and **Weekly Boss Material** let you rename the group and click or drag-and-drop any local `PNG`/`JPG`/`WebP`/`BMP` photo via clear visual `+` photo cues (right-click to clear).
- **Native Desktop Polish:**
  - Bundled custom application `.exe` and window/taskbar icon plus large 3:4 (`384×512`) character portrait cards and crisp `384×384` material thumbnails.
- **100% Offline & Private:**
  Zero internet requests, zero telemetry, zero accounts. Everything saves atomically to your local machine.

---

## Build from Source

Requires Rust `1.95+` (Edition 2024):

```bash
cargo run --release
```

Run the test suite:

```bash
cargo test --all-features
```

---

## Local Save Data

Your roster, counts, and imported photos are saved automatically on your computer:

- **Windows:** `%USERPROFILE%\Documents\Genshin Tracker\`
  - `tracker_state.json` (character roster & resource counts)
  - `images\` (cropped `384×512` 3:4 portrait PNGs for characters and `384×384` PNGs for material icons)
  - *(Upgrading from `v0.1`–`v0.3`? Any existing save in `%LOCALAPPDATA%` is copied to `Documents\Genshin Tracker\` automatically on first launch.)*

---

## Disclaimer

This is an unofficial fan-made utility. **Genshin Impact**, game items, and character icons are trademarks and copyrights of **HoYoverse / COGNOSPHERE**.
