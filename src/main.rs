#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod logging;
mod paths;
mod settings;
mod single_instance;
mod ui;
mod updater;

use std::time::Duration;

use eframe::egui;
use single_instance::Instance;

fn main() -> eframe::Result {
    let paths = paths::get();
    let _log_guard = logging::init(&paths.logs);
    logging::install_panic_hook(&paths.data);
    tracing::info!("starting {} {}", config::APP_NAME, config::VERSION);

    // A copy started by the updater waits for the old one to close.
    let after_update = std::env::args().any(|a| a == "--after-update");
    let wait = if after_update {
        Duration::from_secs(10)
    } else {
        Duration::ZERO
    };
    let instance = match single_instance::acquire(&paths.data, wait) {
        Ok(Instance::Primary(p)) => Some(p),
        Ok(Instance::Secondary) => {
            tracing::info!("already running; asked the running copy to show itself");
            return Ok(());
        }
        Err(e) => {
            tracing::warn!("single-instance lock unavailable: {e}");
            None
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(config::DISPLAY_NAME)
            .with_app_id(config::APP_NAME)
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([720.0, 480.0])
            .with_icon(app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        config::APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc, instance)))),
    )
}

/// A simple generated icon (accent rounded square with a white ring). Replace with your own artwork:
/// `eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))`.
fn app_icon() -> egui::IconData {
    const N: u32 = 64;
    let accent = ui::theme::LIGHT.accent;
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    let c = (N as f32 - 1.0) / 2.0;
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = ((x as f32 - c).abs(), (y as f32 - c).abs());
            // Rounded square: inside if the corner distance is within the radius.
            let r = 14.0;
            let (qx, qy) = ((dx - (c - r)).max(0.0), (dy - (c - r)).max(0.0));
            let inside = qx * qx + qy * qy <= r * r;
            let d = (dx * dx + dy * dy).sqrt();
            let ring = (13.0..=19.0).contains(&d);
            let px = match (inside, ring) {
                (false, _) => [0, 0, 0, 0],
                (true, true) => [255, 255, 255, 255],
                (true, false) => [accent.r(), accent.g(), accent.b(), 255],
            };
            rgba.extend_from_slice(&px);
        }
    }
    egui::IconData {
        rgba,
        width: N,
        height: N,
    }
}
