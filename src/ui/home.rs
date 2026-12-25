//! Example screen. Replace it with your app's first real screen; keep the pattern
//! (header, cards, an empty state, no I/O in here).

use eframe::egui;
use egui_phosphor::regular as icon;

use super::theme::space;
use super::widgets;
use crate::config;

#[derive(Default)]
pub struct Home;

impl Home {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            "Home",
            Some(&format!("Welcome to {}.", config::DISPLAY_NAME)),
        );

        // KPI row: columns adapt to the window width.
        ui.columns(3, |cols| {
            widgets::kpi(&mut cols[0], "Items", "0", Some("Nothing added yet"));
            widgets::kpi(&mut cols[1], "This month", "0", None);
            widgets::kpi(&mut cols[2], "Status", "Ready", None);
        });
        ui.add_space(space::L);

        widgets::card(ui, |ui| {
            widgets::card_title(ui, "Recent activity");
            widgets::empty_state(
                ui,
                icon::TRAY,
                "No activity yet",
                "Things you do in the app will show up here.",
            );
        });
    }
}
