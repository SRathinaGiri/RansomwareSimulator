#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    eframe::run_native(
        "Ransomware Awareness Simulator",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1280., 760.])
                .with_maximized(true),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(ransomware_awareness_simulator::app::App::new(cc)))),
    )
}
