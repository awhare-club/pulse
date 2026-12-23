//! One run, top to bottom: open the card, the speed test, the throughput test, the verdict, wait for a key.

use std::time::Instant;

use crate::console::{self, Step};
use crate::update::{self, Outcome};
use crate::{device, speed, throughput, verdict};

pub fn run() {
    update::clean_up();
    console::begin(version());
    if let Some(code) = update_first() {
        std::process::exit(code);
    }
    if let Err(message) = test() {
        console::failed(&message);
    }
    console::wait_for_key();
}

/// Some(exit code) when a newer pulse was installed and has already run in this console.
fn update_first() -> Option<i32> {
    let step = Step::start("Update");
    match update::check(env!("CARGO_PKG_VERSION"), |share| step.progress(share, "downloading")) {
        Outcome::Current(version) => step.done(&format!("{version} is the newest")),
        Outcome::Skipped(reason) => step.done(&format!("skipped, {reason}")),
        Outcome::Installed(version) => {
            step.done(&format!("{version} installed, restarting"));
            console::clear();
            return Some(update::restart());
        }
    }
    None
}

fn test() -> Result<(), String> {
    let started = Instant::now();

    let step = Step::start("DMA card");
    let card = device::Card::open().inspect_err(|_| step.fail())?;
    step.done(&console::numbers::ram(card.ram_bytes()));

    let step = Step::start("Speed test");
    let speed = speed::run(&card, |share| step.progress(share, "")).inspect_err(|_| step.fail())?;
    step.done(&console::numbers::seconds(speed.seconds));

    let step = Step::start("Throughput test");
    let throughput = throughput::run(&card, |share, pages| step.progress(share, &console::numbers::pages(pages)))
        .inspect_err(|_| step.fail())?;
    step.done(&console::numbers::seconds(throughput.seconds));

    let report = verdict::Report::new(speed, throughput, started.elapsed());
    console::report(&report);
    Ok(())
}

/// Release builds carry the tag's version; development builds say nothing.
fn version() -> &'static str {
    match env!("CARGO_PKG_VERSION") {
        "0.0.0" => "",
        version => version,
    }
}
