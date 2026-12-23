//! Everything pulse prints: the header, one line per step, the results and the key prompt.

mod key;
pub mod numbers;
mod palette;
#[cfg(test)]
mod preview;
mod report;
mod step;

use std::io::{Write, stdout};

use crossterm::style::{Print, PrintStyledContent, Stylize};
use crossterm::{queue, terminal::SetTitle};

pub use key::wait_for_key;
pub use step::Step;

use palette::{ACCENT, DANGER, TEXT, TEXT_2, TEXT_3};

/// `version` is empty in development builds.
pub fn begin(version: &str) {
    let mut out = stdout();
    let _ = queue!(out, SetTitle(format!("awhare pulse {version}").trim_end()));
    let _ = header(&mut out, version);
    let _ = out.flush();
}

/// Before the updated pulse takes over the window.
pub fn clear() {
    let mut out = stdout();
    let _ =
        queue!(out, crossterm::terminal::Clear(crossterm::terminal::ClearType::All), crossterm::cursor::MoveTo(0, 0));
    let _ = out.flush();
}

pub fn report(report: &crate::verdict::Report) {
    let mut out = stdout();
    let _ = report::write(&mut out, report);
    let _ = out.flush();
}

pub fn failed(message: &str) {
    let mut out = stdout();
    let _ = queue!(
        out,
        Print("\n  "),
        PrintStyledContent(" FAIL ".with(palette::ON_BADGE).on(DANGER).bold()),
        Print("  "),
        PrintStyledContent(message.with(TEXT)),
        Print("\n")
    );
    let _ = out.flush();
}

pub(crate) fn header(out: &mut impl Write, version: &str) -> std::io::Result<()> {
    queue!(
        out,
        Print("\n  "),
        PrintStyledContent("[a] ".with(ACCENT)),
        PrintStyledContent("awhare pulse".with(TEXT).bold()),
        PrintStyledContent(format!(" {version}").with(TEXT_3)),
        Print("\n  "),
        PrintStyledContent("DMA read test. Read only: nothing is written to the other PC.".with(TEXT_2)),
        Print("\n\n")
    )
}
