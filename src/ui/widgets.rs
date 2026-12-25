//! Shared building blocks. Reuse these before writing new ones.

use eframe::egui::{self, Margin, RichText, Stroke};
use egui_phosphor::regular as icon;

use super::theme::{self, space};

/// A surface card with the standard padding, border and radius.
pub fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = theme::palette(ui);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(theme::RADIUS)
        .inner_margin(Margin::same(space::L as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

/// Screen title with an optional one-line description. One per screen.
pub fn page_header(ui: &mut egui::Ui, title: &str, subtitle: Option<&str>) {
    ui.heading(title);
    if let Some(sub) = subtitle {
        muted_label(ui, sub);
    }
    ui.add_space(space::M);
}

/// Title inside a card.
pub fn card_title(ui: &mut egui::Ui, title: &str) {
    ui.label(theme::strong(title).size(theme::size::TITLE));
    ui.add_space(space::XS);
}

/// Muted secondary text (uses the palette, so it works in both themes).
pub fn muted_label(ui: &mut egui::Ui, text: impl Into<String>) {
    let c = theme::palette(ui).muted;
    ui.label(RichText::new(text).color(c));
}

#[derive(Clone, Copy)]
#[allow(dead_code)] // all tones are available to screens, even if the starter uses only some
pub enum Tone {
    Info,
    Success,
    Warning,
    Danger,
}

/// A slim full-width message bar with optional buttons on the right.
pub fn banner(ui: &mut egui::Ui, tone: Tone, text: &str, buttons: impl FnOnce(&mut egui::Ui)) {
    let p = theme::palette(ui);
    let (color, glyph) = match tone {
        Tone::Info => (p.accent, icon::INFO),
        Tone::Success => (p.success, icon::CHECK_CIRCLE),
        Tone::Warning => (p.warning, icon::WARNING),
        Tone::Danger => (p.danger, icon::WARNING_OCTAGON),
    };
    egui::Frame::new()
        .fill(color.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.5)))
        .corner_radius(theme::RADIUS)
        .inner_margin(Margin::symmetric(space::M as i8, space::S as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(theme::icon(glyph).color(color).size(16.0));
                ui.label(text);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), buttons);
            });
        });
}

/// What a screen shows when it has nothing to show yet. Every list or table needs one.
pub fn empty_state(ui: &mut egui::Ui, glyph: &str, title: &str, text: &str) {
    let muted = theme::palette(ui).muted;
    ui.vertical_centered(|ui| {
        ui.add_space(space::XL);
        ui.label(theme::icon(glyph).size(40.0).color(muted));
        ui.add_space(space::S);
        ui.label(theme::strong(title).size(theme::size::TITLE));
        ui.label(RichText::new(text).color(muted));
        ui.add_space(space::XL);
    });
}

/// A primary (accent-filled) button.
pub fn primary_button(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    let p = theme::palette(ui);
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).color(p.accent_text)).fill(p.accent),
    )
}

/// A big number with a label, for dashboards.
pub fn kpi(ui: &mut egui::Ui, label: &str, value: &str, note: Option<&str>) {
    card(ui, |ui| {
        muted_label(ui, label);
        ui.label(theme::strong(value).size(26.0));
        if let Some(n) = note {
            muted_label(ui, n);
        }
    });
}
