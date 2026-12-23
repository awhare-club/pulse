//! The awhare forum colours: dark, wisteria used sparingly, no green.

use crossterm::style::Color;

const fn rgb(hex: u32) -> Color {
    Color::Rgb { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8 }
}

pub const TEXT: Color = rgb(0xEDEDED);
pub const TEXT_2: Color = rgb(0x9A95A6);
pub const TEXT_3: Color = rgb(0x6E6A78);
pub const ACCENT: Color = rgb(0xC9A0DC);
pub const DANGER: Color = rgb(0xE5868A);
pub const RAISED: Color = rgb(0x3A3A40);
pub const TRACK: Color = rgb(0x2F2F32);
/// Text on a coloured badge.
pub const ON_BADGE: Color = rgb(0x0C0C0D);
