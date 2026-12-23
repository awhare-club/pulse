//! Renders a screen off-screen to `target/screens/<name>.png`, for looking at the UI without
//! opening a window: `cargo test screens -- --ignored`.

use std::path::PathBuf;

pub fn render(name: &str, size: [f32; 2], mut draw: impl FnMut(&mut egui::Ui)) {
    // The theme's fonts take effect a frame after they are set, as in the app, where eframe sets
    // them before the first frame. So the first frame here only applies the theme.
    let mut themed = false;
    let mut harness = egui_kittest::Harness::builder().with_size(size).build_ui(move |ui| {
        if themed {
            draw(ui);
        } else {
            super::theme::apply(ui.ctx());
            themed = true;
            ui.ctx().request_repaint();
        }
    });
    for _ in 0..30 {
        harness.step();
    }
    let image = harness.render().expect("could not render the screen");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("screens");
    std::fs::create_dir_all(&dir).expect("could not create target/screens");
    image.save(dir.join(format!("{name}.png"))).expect("could not save the screen");
}
