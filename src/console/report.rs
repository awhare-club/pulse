//! The results: one block per test, its headline number with a grade, then the overall verdict.

use std::io::Write;

use crossterm::queue;
use crossterm::style::{Color, Print, PrintStyledContent, Stylize};

use super::numbers::{count, micros, percent, seconds};
use super::palette::{ACCENT, DANGER, ON_BADGE, RAISED, TEXT, TEXT_2, TEXT_3};
use crate::verdict::{Grade, Report};

const NAME: usize = 20;
const VALUE: usize = 16;

pub fn write(out: &mut impl Write, report: &Report) -> std::io::Result<()> {
    let speed = &report.speed;
    heading(out, "Speed", "4 KiB random reads")?;
    graded(out, "Reads per second", &count(speed.per_second().round() as u64), report.speed_grade)?;
    row(out, "Total reads", &count(speed.reads))?;
    row(out, "Failed", &format!("{}  ({})", count(speed.failed), percent(speed.failed_share())))?;
    row(out, "Fastest", &micros(speed.fastest))?;
    row(out, "Average", &micros(speed.average))?;
    row(out, "Slowest", &micros(speed.slowest))?;

    let throughput = &report.throughput;
    heading(out, "Throughput", &format!("{} pages", count(throughput.pages)))?;
    graded(out, "Read speed", &format!("{:.2} MB/s", throughput.mb_per_second()), report.throughput_grade)?;
    row(out, "Failed pages", &format!("{}  ({})", count(throughput.failed), percent(throughput.failed_share())))?;

    let (label, colour) = if report.passed() { (" PASS ", ACCENT) } else { (" FAIL ", DANGER) };
    queue!(
        out,
        Print("\n  "),
        PrintStyledContent(label.with(ON_BADGE).on(colour).bold()),
        PrintStyledContent(format!("   took {}", seconds(report.took.as_secs_f64())).with(TEXT_3)),
        Print("\n")
    )
}

fn heading(out: &mut impl Write, name: &str, detail: &str) -> std::io::Result<()> {
    queue!(
        out,
        Print("\n  "),
        PrintStyledContent(name.with(TEXT).bold()),
        PrintStyledContent(format!("  {detail}").with(TEXT_3)),
        Print("\n")
    )
}

fn row(out: &mut impl Write, name: &str, value: &str) -> std::io::Result<()> {
    queue!(
        out,
        Print("    "),
        PrintStyledContent(format!("{name:<NAME$}").with(TEXT_2)),
        PrintStyledContent(value.with(TEXT)),
        Print("\n")
    )
}

fn graded(out: &mut impl Write, name: &str, value: &str, grade: Grade) -> std::io::Result<()> {
    let (fg, bg): (Color, Color) = match grade {
        Grade::Good => (ON_BADGE, ACCENT),
        Grade::Ok => (TEXT, RAISED),
        Grade::Bad => (ON_BADGE, DANGER),
    };
    queue!(
        out,
        Print("    "),
        PrintStyledContent(format!("{name:<NAME$}").with(TEXT_2)),
        PrintStyledContent(format!("{value:<VALUE$}").with(TEXT).bold()),
        PrintStyledContent(format!(" {} ", grade.label()).with(fg).on(bg).bold()),
        Print("\n")
    )
}
