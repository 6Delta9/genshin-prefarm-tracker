//! Pure-Rust Genshin Impact character resource tracker.
//!
//! Keeps domain calculation tables, persistent storage, and the `eframe`/`egui` UI
//! cleanly separated.

pub mod domain;
pub mod storage;
pub mod ui;
pub mod updater;
