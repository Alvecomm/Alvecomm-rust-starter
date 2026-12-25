//! Settings screen: Appearance, Updates, About. It edits `Settings` directly and returns actions for
//! anything that needs work done (the app runs those off the UI thread).

use eframe::egui::{self, RichText};
use egui_phosphor::regular as icon;

use super::theme::{self, space};
use super::widgets;
use crate::config;
use crate::settings::{Settings, ThemeChoice};

/// Read-only update status the screen displays.
pub struct UpdateView<'a> {
    pub status: &'a str,
    pub busy: bool,
    pub available: Option<String>,
    pub can_self_update: bool,
    pub rollback_to: Option<String>,
    pub has_token: bool,
}

pub enum Action {
    CheckNow,
    Update,
    Rollback,
    SaveToken(String),
    ClearToken,
    OpenLogs,
}

#[derive(Default)]
pub struct SettingsScreen {
    token_input: String,
}

impl SettingsScreen {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut Settings,
        update: &UpdateView,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        widgets::page_header(ui, "Settings", None);

        widgets::card(ui, |ui| {
            widgets::card_title(ui, "Appearance");
            ui.horizontal(|ui| {
                ui.label("Theme");
                for (choice, label) in [
                    (ThemeChoice::System, "System"),
                    (ThemeChoice::Light, "Light"),
                    (ThemeChoice::Dark, "Dark"),
                ] {
                    ui.selectable_value(&mut settings.theme, choice, label);
                }
            });
        });
        ui.add_space(space::M);

        widgets::card(ui, |ui| {
            widgets::card_title(ui, "Updates");
            ui.horizontal(|ui| {
                ui.label("Current version");
                let version = if config::is_dev_build() {
                    format!("{} (development build)", config::VERSION)
                } else {
                    config::VERSION.to_string()
                };
                ui.label(theme::strong(version));
            });
            ui.checkbox(
                &mut settings.auto_check_updates,
                "Automatically check for updates",
            );
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !update.busy,
                        egui::Button::new((theme::icon(icon::ARROWS_CLOCKWISE), "Check now")),
                    )
                    .clicked()
                {
                    actions.push(Action::CheckNow);
                }
                if let Some(v) = &update.available
                    && widgets::primary_button(
                        ui,
                        !update.busy && update.can_self_update,
                        &format!("Update to {v}"),
                    )
                    .clicked()
                {
                    actions.push(Action::Update);
                }
                if update.busy {
                    ui.spinner();
                }
            });
            widgets::muted_label(ui, update.status);
            if !update.can_self_update {
                let c = theme::palette(ui).warning;
                ui.label(
                    RichText::new("The app's folder isn't writable, so it can't update itself. Move it to a folder you own, such as %LOCALAPPDATA%\\Programs.")
                        .color(c),
                );
            }
            if let Some(prev) = &update.rollback_to
                && ui
                    .add_enabled(
                        !update.busy,
                        egui::Button::new(format!("Restore previous version ({prev})")),
                    )
                    .clicked()
            {
                actions.push(Action::Rollback);
            }

            ui.add_space(space::S);
            ui.collapsing("Private repository access", |ui| {
                widgets::muted_label(
                    ui,
                    "Only needed if the app's GitHub repository is private: a fine-grained token with read-only Contents access. It's stored in the system credential store.",
                );
                if update.has_token {
                    ui.horizontal(|ui| {
                        ui.label(theme::icon(icon::KEY));
                        ui.label("Token saved");
                        if ui.button("Remove").clicked() {
                            actions.push(Action::ClearToken);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.token_input).password(true).hint_text("github_pat_…"));
                        if ui.add_enabled(!self.token_input.trim().is_empty(), egui::Button::new("Save")).clicked() {
                            actions.push(Action::SaveToken(std::mem::take(&mut self.token_input)));
                        }
                    });
                }
            });
        });
        ui.add_space(space::M);

        widgets::card(ui, |ui| {
            widgets::card_title(ui, "About");
            ui.label(format!("{} {}", config::DISPLAY_NAME, config::VERSION));
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new((
                        theme::icon(icon::FOLDER_OPEN),
                        "Open log folder",
                    )))
                    .clicked()
                {
                    actions.push(Action::OpenLogs);
                }
                ui.label(theme::icon(icon::GITHUB_LOGO));
                ui.hyperlink_to("Source code", config::repo_url());
            });
        });

        actions
    }
}
