//! awhare pulse: a quick read test of the DMA card, in the console.

mod app;
mod console;
mod device;
mod speed;
mod throughput;
mod update;
mod verdict;

fn main() {
    app::run();
}
