//! Soft lilac and cream paper, a violet ink, hot coral for alarm, mint for calm.
use film::theme::{rgb, Palette};
use skia_safe::Color;

pub const INK: Color = rgb(0x261B3D);
pub const PAPER: Color = rgb(0xFBF4E4);
pub const LILAC: Color = rgb(0xC8B8EC);
pub const LILAC_PALE: Color = rgb(0xE6DCF8);
pub const VIOLET: Color = rgb(0x8E76C9);
pub const PLUM: Color = rgb(0x52407F);
pub const CORAL: Color = rgb(0xFF5A47);
pub const PEACH: Color = rgb(0xFFB59A);
pub const MINT: Color = rgb(0x9BE3C4);
pub const TEAL: Color = rgb(0x2F9C86);
pub const BUTTER: Color = rgb(0xFFD873);
pub const WHITE: Color = rgb(0xFFFDF7);

pub const PALETTE: Palette = Palette { paper: PAPER, ink: INK, cream: PAPER, accent: CORAL, second: BUTTER, cool: TEAL, blush: PEACH, shade: PLUM };
