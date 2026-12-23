//! The window: opening it, the header, and the per-frame wiring of the domains.

#[cfg(test)]
mod flows;
mod header;
mod paths;
mod pulse;
#[cfg(test)]
mod screens;

pub use paths::data_dir;

use pulse::Pulse;

/// "awhare pulse 0.3.1" for a release; local builds (0.0.0) show no number.
fn title() -> String {
    match env!("CARGO_PKG_VERSION") {
        "0.0.0" => "awhare pulse".into(),
        version => format!("awhare pulse {version}"),
    }
}

pub fn run() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(title())
        .with_inner_size([1040.0, 720.0])
        .with_min_inner_size([760.0, 560.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "awhare pulse",
        options,
        Box::new(|cc| {
            crate::ui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(Pulse::new()))
        }),
    )
}
