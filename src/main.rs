#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Desktop entrypoint for the Genshin Resource Tracker application.

use genshin_tracker::ui::TrackerApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([860.0, 600.0])
            .with_title("Genshin Resource Tracker"),
        ..Default::default()
    };

    eframe::run_native(
        "Genshin Resource Tracker",
        options,
        Box::new(|cc| Ok(Box::new(TrackerApp::new(cc)))),
    )
}
