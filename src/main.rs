#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Desktop entrypoint for the Genshin Resource Tracker application.

use genshin_tracker::ui::TrackerApp;

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([940.0, 620.0])
        .with_title("Genshin Resource Tracker");
    if let Some(icon) = genshin_tracker::ui::builtin_icons::load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Genshin Resource Tracker",
        options,
        Box::new(|cc| Ok(Box::new(TrackerApp::new(cc)))),
    )
}
