//! One row per size. The fastest size's throughput is the one figure in wisteria.

use std::collections::HashMap;

use egui::{Align2, Color32, Sense, Stroke, pos2, vec2};

use super::format;
use crate::benchmark::SizeResult;
use crate::ui::{palette, theme};

const HEADER: f32 = 32.0;
const ROW: f32 = 40.0;
const COLUMNS: [&str; 7] = ["Size", "MiB/s", "vs last", "Reads/s", "Mean µs", "p99 µs", "Failed"];
/// Right edge of each number column, as a share of the width; Size is left aligned at 0.
const EDGES: [f32; 6] = [0.30, 0.44, 0.58, 0.72, 0.86, 1.0];

pub fn show(ui: &mut egui::Ui, results: &[SizeResult], changes: &HashMap<u32, f64>) {
    let best = results.iter().map(|r| r.mib_per_s).fold(0.0, f64::max);
    let height = HEADER + ROW * results.len() as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    let x = |column: usize| {
        if column == 0 { rect.left() } else { rect.left() + rect.width() * EDGES[column - 1] }
    };
    let cell = |column: usize, y: f32, text: String, color: Color32, strong: bool| {
        let (anchor, at) = if column == 0 { (Align2::LEFT_CENTER, x(0)) } else { (Align2::RIGHT_CENTER, x(column)) };
        let font = if strong { theme::semibold_font(15.0) } else { theme::body(15.0) };
        painter.text(pos2(at, y), anchor, text, font, color);
    };

    for (column, title) in COLUMNS.iter().enumerate() {
        let (anchor, at) = if column == 0 { (Align2::LEFT_CENTER, x(0)) } else { (Align2::RIGHT_CENTER, x(column)) };
        painter.text(pos2(at, rect.top() + HEADER / 2.0), anchor, *title, theme::body(13.0), palette::TEXT_2);
    }

    for (i, r) in results.iter().enumerate() {
        let top = rect.top() + HEADER + ROW * i as f32;
        painter.line_segment([pos2(rect.left(), top), pos2(rect.right(), top)], Stroke::new(1.0, palette::LINE));
        let y = top + ROW / 2.0;
        let delta = changes.get(&r.size).copied();
        let is_best = r.mib_per_s == best;
        cell(0, y, format::bytes(u64::from(r.size)), palette::TEXT, false);
        cell(1, y, format::rate(r.mib_per_s), if is_best { palette::ACCENT } else { palette::TEXT }, is_best);
        let delta_color = match delta {
            Some(d) if d >= 0.0 => palette::GAIN,
            Some(_) => palette::DANGER,
            None => palette::TEXT_3,
        };
        cell(2, y, format::change(delta), delta_color, false);
        cell(3, y, format::count(r.reads_per_s), palette::TEXT, false);
        cell(4, y, format::micros(r.latency.mean_us), palette::TEXT, false);
        cell(5, y, format::micros(r.latency.p99_us), palette::TEXT, false);
        let failed_color = if r.failed > 0 { palette::DANGER } else { palette::TEXT_3 };
        cell(6, y, format::count(r.failed as f64), failed_color, false);
    }
}
