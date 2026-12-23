//! Segoe UI and the forum's colours applied to egui's style, once at start.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, TextStyle, vec2};

use super::palette::*;

const SEMIBOLD: &str = "semibold";

pub fn apply(ctx: &egui::Context) {
    fonts(ctx);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, semibold_family())),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Button, FontId::proportional(15.0)),
            (TextStyle::Small, FontId::proportional(13.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(16.0, 8.0);
        style.spacing.interact_size.y = 36.0;

        let v = &mut style.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = BG;
        v.text_edit_bg_color = Some(BG);
        v.faint_bg_color = PANEL;
        v.slider_trailing_fill = true;
        v.handle_shape = egui::style::HandleShape::Circle;
        style.spacing.slider_rail_height = 4.0;
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        for (state, stroke, text) in [
            (&mut v.widgets.inactive, LINE, TEXT),
            (&mut v.widgets.hovered, LINE_STRONG, ACCENT),
            (&mut v.widgets.active, LINE_STRONG, ACCENT),
            (&mut v.widgets.open, LINE_STRONG, TEXT),
        ] {
            state.bg_fill = RAISED;
            state.weak_bg_fill = RAISED;
            state.bg_stroke = Stroke::new(1.0, stroke);
            state.fg_stroke = Stroke::new(1.0, text);
            state.corner_radius = 6.into();
            state.expansion = 0.0;
        }
    });
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn semibold_font(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

pub fn semibold(text: &str, size: f32, color: egui::Color32) -> RichText {
    RichText::new(text).font(semibold_font(size)).color(color)
}

fn semibold_family() -> FontFamily {
    FontFamily::Name(SEMIBOLD.into())
}

/// Segoe UI from Windows; egui's own font stays as the fallback for anything it lacks.
fn fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let load = |file: &str| std::fs::read(format!(r"{windows}\Fonts\{file}")).ok();
    let mut semibold = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(regular) = load("segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), Arc::new(FontData::from_owned(regular)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
        semibold.insert(0, "segoe".into());
    }
    if let Some(bold) = load("seguisb.ttf") {
        fonts.font_data.insert("segoe-semibold".into(), Arc::new(FontData::from_owned(bold)));
        semibold.insert(0, "segoe-semibold".into());
    }
    fonts.families.insert(semibold_family(), semibold);
    ctx.set_fonts(fonts);
}
