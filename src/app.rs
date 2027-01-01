//! App shell: navigation, top-level layout and the update flow. Screens live in `ui/`.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Margin, Stroke};
use egui_phosphor::regular as icon;

use crate::settings::{self, Settings, ThemeChoice};
use crate::single_instance::Primary;
use crate::ui::settings::{Action, SettingsScreen, UpdateView};
use crate::ui::theme::{self, space};
use crate::ui::{home::Home, widgets};
use crate::{config, logging, paths, updater};

const AUTO_CHECK_EVERY_SECS: u64 = 24 * 60 * 60;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Settings,
}

enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    Available(updater::Release),
    Downloading(f32),
    Failed(String),
}

/// Messages from background work to the UI.
enum Msg {
    Checked {
        manual: bool,
        result: Result<Option<updater::Release>, String>,
    },
    Progress(f32),
    Installed(Result<(), String>),
    RolledBack(Result<(), String>),
}

pub struct App {
    /// None if the single-instance lock couldn't be set up (the app still runs).
    instance: Option<Primary>,
    screen: Screen,
    home: Home,
    settings_screen: SettingsScreen,
    settings: Settings,
    saved_settings: Settings,
    update: UpdateState,
    show_notes: bool,
    has_token: bool,
    can_self_update: bool,
    previous_crash: Option<String>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    ctx: egui::Context,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, instance: Option<Primary>) -> Self {
        let ctx = cc.egui_ctx.clone();
        theme::install(&ctx);
        if let Some(i) = &instance {
            i.set_context(&ctx);
        }
        let paths = paths::get();
        let settings = Settings::load(&settings::path(&paths.config));
        apply_theme(&ctx, settings.theme);
        let (tx, rx) = channel();
        let mut app = Self {
            instance,
            screen: Screen::Home,
            home: Home,
            settings_screen: SettingsScreen::default(),
            saved_settings: settings.clone(),
            settings,
            update: UpdateState::Idle,
            show_notes: false,
            has_token: updater::load_token().is_some(),
            can_self_update: updater::exe_dir_writable(),
            previous_crash: logging::take_previous_crash(&paths.data),
            tx,
            rx,
            ctx,
        };
        if app.should_auto_check() {
            app.start_check(false);
        }
        app
    }

    fn should_auto_check(&self) -> bool {
        let due = self
            .settings
            .last_update_check
            .is_none_or(|t| now_secs().saturating_sub(t) >= AUTO_CHECK_EVERY_SECS);
        !config::is_dev_build() && self.settings.auto_check_updates && due
    }

    // --- Background work -------------------------------------------------------

    fn spawn(&self, name: &str, work: impl FnOnce(&Sender<Msg>) + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        let result = std::thread::Builder::new()
            .name(name.into())
            .spawn(move || {
                work(&tx);
                ctx.request_repaint();
            });
        if let Err(e) = result {
            tracing::error!("could not start {name} thread: {e}");
        }
    }

    fn start_check(&mut self, manual: bool) {
        self.update = UpdateState::Checking;
        self.settings.last_update_check = Some(now_secs());
        self.spawn("update-check", move |tx| {
            let token = updater::load_token();
            let result =
                updater::check(config::VERSION, token.as_deref()).map_err(|e| format!("{e:#}"));
            let _ = tx.send(Msg::Checked { manual, result });
        });
    }

    fn start_install(&mut self) {
        let UpdateState::Available(release) = &self.update else {
            return;
        };
        let release = release.clone();
        self.settings.previous_version = Some(config::VERSION.to_string());
        self.update = UpdateState::Downloading(0.0);
        let ctx = self.ctx.clone();
        self.spawn("update-install", move |tx| {
            let token = updater::load_token();
            let progress = |p: f32| {
                let _ = tx.send(Msg::Progress(p));
                ctx.request_repaint();
            };
            let result = updater::install(&release, token.as_deref(), &progress)
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(Msg::Installed(result));
        });
    }

    fn drain_messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Checked { manual, result } => {
                    self.update = match result {
                        Ok(Some(r)) => {
                            let skipped = self.settings.skipped_version.as_deref()
                                == Some(&r.version.to_string());
                            if skipped && !manual {
                                UpdateState::Idle
                            } else {
                                UpdateState::Available(r)
                            }
                        }
                        Ok(None) => UpdateState::UpToDate,
                        Err(e) => {
                            tracing::warn!("update check failed: {e}");
                            UpdateState::Failed(format!("Couldn't check for updates: {e}"))
                        }
                    };
                }
                Msg::Progress(p) => self.update = UpdateState::Downloading(p),
                Msg::Installed(Ok(())) => self.restart(),
                Msg::Installed(Err(e)) => {
                    tracing::error!("update failed: {e}");
                    self.update = UpdateState::Failed(format!("Update failed: {e}"));
                }
                Msg::RolledBack(Ok(())) => {
                    self.settings.previous_version = None;
                    self.restart();
                }
                Msg::RolledBack(Err(e)) => {
                    self.update = UpdateState::Failed(format!("Restore failed: {e}"))
                }
            }
        }
    }

    fn restart(&mut self) {
        self.save_settings();
        match updater::restart_after_update() {
            Ok(()) => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => {
                self.update = UpdateState::Failed(format!(
                    "Installed, but couldn't restart: {e:#}. Restart the app yourself."
                ))
            }
        }
    }

    fn handle(&mut self, action: Action) {
        match action {
            Action::CheckNow => self.start_check(true),
            Action::Update => self.start_install(),
            Action::Rollback => self.spawn("rollback", |tx| {
                let _ = tx.send(Msg::RolledBack(
                    updater::rollback().map_err(|e| format!("{e:#}")),
                ));
            }),
            Action::SaveToken(t) => match updater::save_token(&t) {
                Ok(()) => self.has_token = true,
                Err(e) => self.update = UpdateState::Failed(format!("{e:#}")),
            },
            Action::ClearToken => {
                if let Err(e) = updater::clear_token() {
                    self.update = UpdateState::Failed(format!("{e:#}"));
                }
                self.has_token = false;
            }
            Action::OpenLogs => paths::open_folder(&paths::get().logs),
        }
    }

    fn save_settings(&mut self) {
        if self.settings == self.saved_settings {
            return;
        }
        if self.settings.theme != self.saved_settings.theme {
            apply_theme(&self.ctx, self.settings.theme);
        }
        match self.settings.save(&settings::path(&paths::get().config)) {
            Ok(()) => self.saved_settings = self.settings.clone(),
            Err(e) => tracing::error!("saving settings failed: {e:#}"),
        }
    }

    // --- Layout ------------------------------------------------------------------

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let p = theme::palette(ui);
        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(200.0)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(space::M as i8, space::L as i8))
                    .stroke(Stroke::new(1.0, p.border)),
            )
            .show(ui, |ui| {
                ui.label(theme::strong(config::DISPLAY_NAME).size(theme::size::TITLE));
                ui.add_space(space::L);
                for (screen, glyph, label) in [
                    (Screen::Home, icon::HOUSE, "Home"),
                    (Screen::Settings, icon::GEAR, "Settings"),
                ] {
                    let selected = self.screen == screen;
                    let button = egui::Button::selectable(selected, (theme::icon(glyph), label))
                        .min_size(egui::vec2(ui.available_width(), 32.0));
                    if ui.add(button).clicked() {
                        self.screen = screen;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    widgets::muted_label(ui, format!("v{}", config::VERSION));
                });
            });
    }

    fn banners(&mut self, ui: &mut egui::Ui) {
        if let Some(crash) = self.previous_crash.clone() {
            let mut dismiss = false;
            widgets::banner(
                ui,
                widgets::Tone::Danger,
                &format!("The app closed unexpectedly last time: {crash}"),
                |ui| {
                    dismiss = ui.button("Dismiss").clicked();
                    if ui.button("Open log folder").clicked() {
                        paths::open_folder(&paths::get().logs);
                    }
                },
            );
            if dismiss {
                self.previous_crash = None;
            }
            ui.add_space(space::S);
        }

        let available = match &self.update {
            UpdateState::Available(r) => Some(r.version.to_string()),
            _ => None,
        };
        if let Some(version) = available {
            let mut action = None;
            widgets::banner(
                ui,
                widgets::Tone::Info,
                &format!("Version {version} is available."),
                |ui| {
                    if ui.button("Skip this version").clicked() {
                        action = Some("skip");
                    }
                    if ui.button("What's new").clicked() {
                        action = Some("notes");
                    }
                    if widgets::primary_button(ui, self.can_self_update, "Update").clicked() {
                        action = Some("update");
                    }
                },
            );
            match action {
                Some("skip") => {
                    self.settings.skipped_version = Some(version);
                    self.update = UpdateState::Idle;
                }
                Some("notes") => self.show_notes = true,
                Some("update") => self.start_install(),
                _ => {}
            }
            ui.add_space(space::S);
        }
        if let UpdateState::Downloading(p) = self.update {
            ui.add(
                egui::ProgressBar::new(p).text(format!("Downloading update… {:.0}%", p * 100.0)),
            );
            ui.add_space(space::S);
        }
    }

    fn notes_window(&mut self, ctx: &egui::Context) {
        let UpdateState::Available(release) = &self.update else {
            self.show_notes = false;
            return;
        };
        let notes = if release.notes.trim().is_empty() {
            "No release notes.".to_string()
        } else {
            release.notes.clone()
        };
        egui::Window::new(format!("What's new in {}", release.version))
            .open(&mut self.show_notes)
            .collapsible(false)
            .default_width(480.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| ui.label(notes));
            });
    }

    fn update_view_status(&self) -> String {
        match &self.update {
            UpdateState::Idle => match self.settings.last_update_check {
                Some(t) => format!("Last checked {}.", ago(t)),
                None => "Not checked yet.".into(),
            },
            UpdateState::Checking => "Checking for updates…".into(),
            UpdateState::UpToDate => "You're on the latest version.".into(),
            UpdateState::Available(r) => format!("Version {} is available.", r.version),
            UpdateState::Downloading(p) => format!("Downloading… {:.0}%", p * 100.0),
            UpdateState::Failed(e) => e.clone(),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.drain_messages();
        if self
            .instance
            .as_ref()
            .is_some_and(Primary::take_show_request)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        self.sidebar(ui);
        let fill = ui.visuals().panel_fill;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(fill)
                    .inner_margin(Margin::same(space::XL as i8)),
            )
            .show(ui, |ui| {
                self.banners(ui);
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| match self.screen {
                        Screen::Home => self.home.show(ui),
                        Screen::Settings => {
                            let status = self.update_view_status();
                            let view = UpdateView {
                                status: &status,
                                busy: matches!(
                                    self.update,
                                    UpdateState::Checking | UpdateState::Downloading(_)
                                ),
                                available: match &self.update {
                                    UpdateState::Available(r) => Some(r.version.to_string()),
                                    _ => None,
                                },
                                can_self_update: self.can_self_update,
                                rollback_to: self
                                    .settings
                                    .previous_version
                                    .clone()
                                    .filter(|_| updater::rollback_available()),
                                has_token: self.has_token,
                            };
                            let actions = self.settings_screen.show(ui, &mut self.settings, &view);
                            for a in actions {
                                self.handle(a);
                            }
                        }
                    });
            });
        if self.show_notes {
            self.notes_window(&ctx);
        }
        self.save_settings();
    }
}

fn apply_theme(ctx: &egui::Context, choice: ThemeChoice) {
    ctx.set_theme(match choice {
        ThemeChoice::System => egui::ThemePreference::System,
        ThemeChoice::Light => egui::ThemePreference::Light,
        ThemeChoice::Dark => egui::ThemePreference::Dark,
    });
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn ago(t: u64) -> String {
    ago_text(now_secs().saturating_sub(t))
}

fn ago_text(s: u64) -> String {
    match s {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..86400 => format!("{} h ago", s / 3600),
        86400..172800 => "1 day ago".into(),
        _ => format!("{} days ago", s / 86400),
    }
}

#[cfg(test)]
mod tests {
    use super::ago_text;

    #[test]
    fn elapsed_time_uses_whole_units_and_singular_day() {
        for (seconds, expected) in [
            (0, "just now"),
            (59, "just now"),
            (60, "1 min ago"),
            (3600, "1 h ago"),
            (86400, "1 day ago"),
            (172799, "1 day ago"),
            (3 * 86400, "3 days ago"),
        ] {
            assert_eq!(ago_text(seconds), expected);
        }
    }
}
