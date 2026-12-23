// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! awhare pulse: how fast the second PC reads the gaming PC's memory over the DMA card.

mod app;
mod benchmark;
mod history;
mod link;
mod results;
mod ui;

fn main() -> eframe::Result {
    app::run()
}
