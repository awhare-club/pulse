//! A small toggle tile for presets and read sizes: quiet when off, raised with a hairline when on.

use egui::{Align2, Response, Role, Sense, Stroke, StrokeKind, WidgetInfo, vec2};

use super::{palette, theme};

pub fn tile(ui: &mut egui::Ui, label: &str, selected: bool, enabled: bool, width: f32, framed: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), sense);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, selected, label));
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 4, palette::RAISED);
        painter.rect_stroke(rect, 4, Stroke::new(1.0, palette::LINE_STRONG), StrokeKind::Inside);
    } else if framed {
        painter.rect_stroke(rect, 4, Stroke::new(1.0, palette::LINE), StrokeKind::Inside);
    }
    let color = match (enabled, selected, response.hovered()) {
        (false, true, _) => palette::TEXT_2,
        (false, false, _) => palette::TEXT_3,
        (true, _, true) => palette::ACCENT,
        (true, true, false) => palette::TEXT,
        (true, false, false) => palette::TEXT_2,
    };
    painter.text(rect.center(), Align2::CENTER_CENTER, label, theme::body(14.0), color);
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}
