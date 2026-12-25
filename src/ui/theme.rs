//! Design tokens (colors, spacing, text sizes), fonts and egui style. Screens use only these values.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, RichText,
    Stroke, TextStyle, Theme, vec2,
};

/// One color palette per theme.
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(245, 246, 250),
    surface: Color32::WHITE,
    border: Color32::from_rgb(226, 229, 236),
    text: Color32::from_rgb(24, 27, 36),
    muted: Color32::from_rgb(105, 112, 128),
    accent: Color32::from_rgb(52, 98, 235),
    accent_text: Color32::WHITE,
    success: Color32::from_rgb(22, 140, 88),
    warning: Color32::from_rgb(196, 124, 10),
    danger: Color32::from_rgb(208, 52, 52),
};

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(17, 19, 25),
    surface: Color32::from_rgb(27, 30, 38),
    border: Color32::from_rgb(45, 49, 60),
    text: Color32::from_rgb(232, 234, 240),
    muted: Color32::from_rgb(146, 152, 168),
    accent: Color32::from_rgb(98, 140, 255),
    accent_text: Color32::WHITE,
    success: Color32::from_rgb(64, 190, 128),
    warning: Color32::from_rgb(236, 170, 60),
    danger: Color32::from_rgb(240, 98, 98),
};

/// Spacing scale. Use these instead of ad hoc numbers.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
    pub const XL: f32 = 24.0;
}

/// Text sizes.
pub mod size {
    pub const HEADING: f32 = 22.0;
    pub const TITLE: f32 = 16.0;
    pub const BODY: f32 = 14.0;
    pub const SMALL: f32 = 12.0;
}

pub const RADIUS: u8 = 8;
const SEMIBOLD: &str = "semibold";
const ICONS: &str = "icons";

pub fn palette(ui: &egui::Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

/// Text in the semibold Inter face (egui has no bold weight of its own).
pub fn strong(text: impl Into<String>) -> RichText {
    RichText::new(text).family(FontFamily::Name(SEMIBOLD.into()))
}

/// An icon glyph (`egui_phosphor::regular::*`). Always draw icons through this, as their own piece of
/// text: Inter has glyphs at some of the icon codepoints, so an icon mixed into a normal string can show
/// up as a stray character. For a button with an icon and a label, pass a tuple:
/// `egui::Button::new((theme::icon(icon::GEAR), "Settings"))`.
pub fn icon(glyph: &str) -> RichText {
    RichText::new(glyph).family(FontFamily::Name(ICONS.into()))
}

/// Call once at startup.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(size::HEADING, FontFamily::Name(SEMIBOLD.into())),
            ),
            (TextStyle::Body, FontId::proportional(size::BODY)),
            (TextStyle::Button, FontId::proportional(size::BODY)),
            (TextStyle::Small, FontId::proportional(size::SMALL)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        s.spacing.item_spacing = vec2(space::S, space::S);
        s.spacing.button_padding = vec2(space::M, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.window_margin = Margin::same(space::L as i8);
        let r = CornerRadius::same(RADIUS);
        let w = &mut s.visuals.widgets;
        for v in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            v.corner_radius = r;
        }
        s.visuals.window_corner_radius = CornerRadius::same(12);
        s.visuals.menu_corner_radius = r;
    });
    style_for(ctx, Theme::Light, &LIGHT);
    style_for(ctx, Theme::Dark, &DARK);
}

fn style_for(ctx: &egui::Context, theme: Theme, p: &Palette) {
    ctx.style_mut_of(theme, |s| {
        let v = &mut s.visuals;
        v.panel_fill = p.bg;
        v.window_fill = p.surface;
        v.faint_bg_color = p.bg;
        v.extreme_bg_color = p.bg;
        v.text_edit_bg_color = Some(p.surface);
        v.window_stroke = Stroke::new(1.0, p.border);
        v.hyperlink_color = p.accent;
        v.selection.bg_fill = p.accent;
        v.selection.stroke = Stroke::new(1.0, p.accent_text);
        v.warn_fg_color = p.warning;
        v.error_fg_color = p.danger;
        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
        w.inactive.bg_stroke = Stroke::new(1.0, p.border);
        w.hovered.bg_stroke = Stroke::new(1.0, p.accent);
        // Text colors per widget state (selected widgets use `selection.stroke`, white on accent).
        for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            state.fg_stroke = Stroke::new(1.0, p.text);
        }
    });
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "Inter-SemiBold".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );
    let text_fallbacks: Vec<String> = fonts.families[&FontFamily::Proportional].clone();
    let stack = |first: &str| -> Vec<String> {
        let mut v = vec![first.to_string()];
        v.extend(text_fallbacks.iter().cloned());
        v
    };
    fonts
        .families
        .insert(FontFamily::Proportional, stack("Inter"));
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), stack("Inter-SemiBold"));
    // Icons get their own family with the icon font first (see `icon`).
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    fonts.families.insert(
        FontFamily::Name(ICONS.into()),
        vec!["phosphor".into(), "Inter".into()],
    );
    fonts
}
