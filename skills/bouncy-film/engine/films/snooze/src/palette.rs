//! The colours of this film. Change these to reskin it.
use film::theme::{rgb, Palette};
use skia_safe::Color;

pub const PAPER: Color = rgb(0xF5EEE0);
pub const CREAM: Color = rgb(0xFFFBF2);
pub const INK: Color = rgb(0x1D1813);
pub const TANGERINE: Color = rgb(0xFF6B22);
pub const PINE: Color = rgb(0x0E5A47);
pub const MINT: Color = rgb(0xBFE8D4);
pub const BUTTER: Color = rgb(0xFFD452);
pub const BLUSH: Color = rgb(0xFF9F8C);
pub const PLUM: Color = rgb(0x3A2233);

/// What the shared drawing (ball, glass, liquid, outlines) paints with.
pub const PALETTE: Palette = Palette { paper: PAPER, ink: INK, cream: CREAM, accent: TANGERINE, second: BUTTER, cool: MINT, blush: BLUSH, shade: PLUM };
