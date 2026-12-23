//! Throughput per read size. Each planned size has a slot: finished sizes are bars, the size being
//! read grows live, sizes still to come are empty. The fastest bar is wisteria.

use egui::{Align2, CornerRadius, Rect, Sense, Shape, Stroke, pos2, vec2};

use super::{format, scale};
use crate::benchmark::SizeResult;
use crate::ui::{palette, theme};

const AXIS: f32 = 48.0;
const PLOT: f32 = 220.0;
const GAP: f32 = 12.0;

pub fn show(ui: &mut egui::Ui, sizes: &[u32], results: &[SizeResult], live: Option<(u32, f64)>) {
    let value_of = |size: u32| {
        results
            .iter()
            .find(|r| r.size == size)
            .map(|r| r.mib_per_s)
            .or_else(|| live.filter(|(s, _)| *s == size).map(|(_, v)| v))
    };
    let max = scale::nice_max(sizes.iter().filter_map(|&s| value_of(s)).fold(0.0, f64::max));
    let best = results.iter().map(|r| r.mib_per_s).fold(0.0, f64::max);

    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0 + PLOT + 28.0), Sense::hover());
    let plot =
        Rect::from_min_max(pos2(area.left() + AXIS, area.top() + 28.0), pos2(area.right(), area.top() + 28.0 + PLOT));
    let n = sizes.len().max(1) as f32;
    let slot_width = (plot.width() - GAP * (n - 1.0)) / n;
    let slot = |i: usize| {
        let left = plot.left() + i as f32 * (slot_width + GAP);
        Rect::from_min_max(pos2(left, plot.top()), pos2(left + slot_width, plot.bottom()))
    };
    let hover = response
        .hover_pos()
        .and_then(|p| (0..sizes.len()).find(|&i| slot(i).x_range().contains(p.x)))
        .filter(|&i| value_of(sizes[i]).is_some());
    let shown = hover.map(|i| sizes[i]).or(live.map(|(s, _)| s));

    let painter = ui.painter_at(area);
    readout(&painter, area, shown.and_then(|s| value_of(s).map(|v| (s, v))));

    for share in [0.25, 0.5, 0.75, 1.0] {
        let y = plot.bottom() - plot.height() * share as f32;
        painter.add(Shape::dashed_line(
            &[pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0, palette::LINE),
            3.0,
            3.0,
        ));
        let label = format::rate(max * share).trim_end_matches(".0").to_owned();
        painter.text(pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, label, theme::body(12.0), palette::TEXT_3);
    }
    painter.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0, palette::LINE_STRONG));

    for (i, &size) in sizes.iter().enumerate() {
        let slot = slot(i);
        let value = value_of(size).unwrap_or(0.0);
        let target = (value / max) as f32;
        let share = ui.ctx().animate_value_with_time(ui.scope_id().with(("bar", size)), target, 0.2);
        let width = slot.width().min(48.0);
        let bar = Rect::from_min_max(
            pos2(slot.center().x - width / 2.0, plot.bottom() - plot.height() * share),
            pos2(slot.center().x + width / 2.0, plot.bottom()),
        );
        let is_live = live.is_some_and(|(s, _)| s == size) && !results.iter().any(|r| r.size == size);
        let top = CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 };
        if is_live {
            painter.rect_filled(bar, top, palette::ACCENT_DIM);
            painter.line_segment([bar.left_top(), bar.right_top()], Stroke::new(2.0, palette::ACCENT));
        } else {
            let color = if value > 0.0 && value == best {
                palette::ACCENT
            } else if hover == Some(i) {
                palette::BAR_HOVER
            } else {
                palette::BAR
            };
            painter.rect_filled(bar, top, color);
        }
        let label_color = if shown == Some(size) { palette::TEXT } else { palette::TEXT_3 };
        let label = format::bytes(u64::from(size));
        painter.text(
            pos2(slot.center().x, plot.bottom() + 16.0),
            Align2::CENTER_CENTER,
            label,
            theme::body(12.0),
            label_color,
        );
    }
}

fn readout(painter: &egui::Painter, area: Rect, shown: Option<(u32, f64)>) {
    let at = area.left_top() + vec2(0.0, 8.0);
    match shown {
        Some((size, value)) => {
            let number =
                painter.text(at, Align2::LEFT_CENTER, format::rate(value), theme::semibold_font(13.0), palette::TEXT);
            let rest = format!(" MiB/s at {}", format::bytes(u64::from(size)));
            painter.text(pos2(number.right(), at.y), Align2::LEFT_CENTER, rest, theme::body(13.0), palette::TEXT_2);
        }
        None => {
            painter.text(
                at,
                Align2::LEFT_CENTER,
                "Throughput per read size, MiB/s",
                theme::body(13.0),
                palette::TEXT_2,
            );
        }
    }
}
