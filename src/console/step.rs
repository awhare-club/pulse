//! One line per step, redrawn in place while it runs: a progress bar, then a check mark and a detail.

use std::io::{Write, stdout};

use crossterm::style::{Print, PrintStyledContent, Stylize};
use crossterm::terminal::{Clear, ClearType};
use crossterm::{cursor::MoveToColumn, queue};

use super::palette::{ACCENT, DANGER, TEXT, TEXT_2, TEXT_3, TRACK};

const LABEL: usize = 18;
const BAR: usize = 28;

pub struct Step {
    label: &'static str,
}

impl Step {
    pub fn start(label: &'static str) -> Step {
        let step = Step { label };
        step.redraw(|out| running(out, label));
        step
    }

    pub fn progress(&self, share: f64, detail: &str) {
        self.redraw(|out| progress(out, self.label, share, detail));
    }

    pub fn done(self, detail: &str) {
        self.redraw(|out| done(out, self.label, detail));
        println!();
    }

    pub fn fail(&self) {
        self.redraw(|out| failed(out, self.label));
        println!();
    }

    fn redraw(&self, draw: impl FnOnce(&mut std::io::Stdout) -> std::io::Result<()>) {
        let mut out = stdout();
        let _ = queue!(out, MoveToColumn(0), Clear(ClearType::CurrentLine));
        let _ = draw(&mut out);
        let _ = out.flush();
    }
}

pub fn running(out: &mut impl Write, label: &str) -> std::io::Result<()> {
    queue!(
        out,
        Print("  "),
        PrintStyledContent("·".with(TEXT_3)),
        Print(" "),
        PrintStyledContent(pad(label).with(TEXT))
    )
}

pub fn progress(out: &mut impl Write, label: &str, share: f64, detail: &str) -> std::io::Result<()> {
    let filled = ((share.clamp(0.0, 1.0) * BAR as f64).round() as usize).min(BAR);
    queue!(
        out,
        Print("  "),
        PrintStyledContent("·".with(TEXT_3)),
        Print(" "),
        PrintStyledContent(pad(label).with(TEXT)),
        PrintStyledContent("━".repeat(filled).with(ACCENT)),
        PrintStyledContent("━".repeat(BAR - filled).with(TRACK)),
        PrintStyledContent(format!("  {:>3.0}%", share.clamp(0.0, 1.0) * 100.0).with(TEXT_2)),
        PrintStyledContent(if detail.is_empty() { String::new() } else { format!("   {detail}") }.with(TEXT_3))
    )
}

pub fn done(out: &mut impl Write, label: &str, detail: &str) -> std::io::Result<()> {
    queue!(
        out,
        Print("  "),
        PrintStyledContent("√".with(ACCENT)),
        Print(" "),
        PrintStyledContent(pad(label).with(TEXT)),
        PrintStyledContent(detail.with(TEXT_2))
    )
}

pub fn failed(out: &mut impl Write, label: &str) -> std::io::Result<()> {
    queue!(
        out,
        Print("  "),
        PrintStyledContent("x".with(DANGER)),
        Print(" "),
        PrintStyledContent(pad(label).with(TEXT))
    )
}

fn pad(label: &str) -> String {
    format!("{label:<LABEL$}")
}
