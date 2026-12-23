//! Keeps the window open until a key is pressed, so a double-clicked pulse.exe does not vanish.

use std::io::{Write, stdout};

use crossterm::event::{self, Event, KeyEventKind};
use crossterm::style::{Print, PrintStyledContent, Stylize};
use crossterm::{queue, terminal};

use super::palette::TEXT_3;

pub fn wait_for_key() {
    let mut out = stdout();
    let _ = queue!(out, Print("\n  "), PrintStyledContent("Press any key to close".with(TEXT_3)), Print("\n"));
    let _ = out.flush();
    if terminal::enable_raw_mode().is_err() {
        return;
    }
    while let Ok(event) = event::read() {
        if matches!(event, Event::Key(key) if key.kind == KeyEventKind::Press) {
            break;
        }
    }
    let _ = terminal::disable_raw_mode();
}
