#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod panel_ui;
mod pdf_snap;
mod pdf_vector;
mod xlsx_export;

use app::PlanCrawlerApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "PlanCrawler",
        options,
        Box::new(|cc| Ok(Box::new(PlanCrawlerApp::new(cc)))),
    )
}
