//! The running test: the speed right now, which size, and how far along the whole run is.

use egui::{Align2, Sense, pos2, vec2};

use super::events::Progress;
use crate::results::format;
use crate::ui::{palette, theme};

pub fn show(ui: &mut egui::Ui, progress: Option<&Progress>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let Some(p) = progress else {
        painter.text(rect.left_center(), Align2::LEFT_CENTER, "Warming up", theme::body(20.0), palette::TEXT_2);
        return;
    };

    let value = painter.text(
        pos2(rect.left(), rect.top() + 46.0),
        Align2::LEFT_BOTTOM,
        format::rate(p.mib_per_s),
        theme::semibold_font(40.0),
        palette::ACCENT,
    );
    painter.text(
        pos2(value.right() + 8.0, rect.top() + 42.0),
        Align2::LEFT_BOTTOM,
        "MiB/s",
        theme::body(15.0),
        palette::TEXT_2,
    );
    let step = format!("Reading {}, size {} of {}", format::bytes(u64::from(p.size)), p.step + 1, p.steps);
    painter.text(pos2(rect.right(), rect.top() + 42.0), Align2::RIGHT_BOTTOM, step, theme::body(15.0), palette::TEXT_2);

    let size_share = (p.elapsed.as_secs_f32() / p.total.as_secs_f32()).min(1.0);
    let share = (p.step as f32 + size_share) / p.steps as f32;
    let track = egui::Rect::from_min_size(pos2(rect.left(), rect.bottom() - 6.0), vec2(rect.width(), 4.0));
    let eased = ui.ctx().animate_value_with_time(ui.scope_id().with("meter"), share, 0.2);
    painter.rect_filled(track, 2, palette::RAISED);
    painter.rect_filled(egui::Rect::from_min_size(track.min, vec2(track.width() * eased, 4.0)), 2, palette::TEXT);
}
