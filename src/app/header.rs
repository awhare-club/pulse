//! The top bar: the wordmark, the tabs, and the link badge.

use egui::{Align, Layout, Sense, Stroke, vec2};

use crate::link::{Link, badge_view};
use crate::ui::{palette, theme};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Test,
    History,
}

const TABS: [(Tab, &str); 2] = [(Tab::Test, "Test"), (Tab::History, "History")];

/// True when the member asked to disconnect.
pub fn show(ui: &mut egui::Ui, tab: &mut Tab, link: &Link) -> bool {
    let frame = egui::Frame::new().fill(palette::BG).inner_margin(egui::Margin::symmetric(24, 0));
    egui::Panel::top("header")
        .exact_size(52.0)
        .resizable(false)
        .frame(frame)
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(theme::semibold("pulse", 17.0, palette::TEXT));
                ui.add_space(24.0);
                for (id, label) in TABS {
                    tab_button(ui, tab, id, label);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| badge_view::show(ui, link)).inner
            })
            .inner
        })
        .inner
}

fn tab_button(ui: &mut egui::Ui, tab: &mut Tab, id: Tab, label: &str) {
    let selected = *tab == id;
    let galley = ui.painter().layout_no_wrap(label.to_owned(), theme::body(15.0), palette::TEXT);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 16.0, ui.available_height()), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, selected, label));
    let color = if response.hovered() {
        palette::ACCENT
    } else if selected {
        palette::TEXT
    } else {
        palette::TEXT_2
    };
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, color);
    if selected {
        let y = rect.bottom() - 1.0;
        let x = [rect.left() + 8.0, rect.right() - 8.0];
        ui.painter().line_segment([egui::pos2(x[0], y), egui::pos2(x[1], y)], Stroke::new(2.0, palette::TEXT));
    }
    if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        *tab = id;
    }
}
