//! The one place for colour and the font file. Change these to reskin the film.
use skia_safe::{Color, Paint, PaintStyle};

/// Font used for every letter, relative to the repository root. OFL, licence beside it.
pub const FONT: &str = "fonts/BricolageGrotesque.ttf";

const fn rgb(v: u32) -> Color { Color::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }
pub const PAPER: Color = rgb(0xF5EEE0);
pub const CREAM: Color = rgb(0xFFFBF2);
pub const INK: Color = rgb(0x1D1813);
pub const TANGERINE: Color = rgb(0xFF6B22);
pub const PINE: Color = rgb(0x0E5A47);
pub const MINT: Color = rgb(0xBFE8D4);
pub const BUTTER: Color = rgb(0xFFD452);
pub const BLUSH: Color = rgb(0xFF9F8C);
pub const PLUM: Color = rgb(0x3A2233);

pub fn alpha(c: Color, a: f32) -> Color { Color::from_argb((a.clamp(0.0, 1.0) * 255.0).round() as u8, c.r(), c.g(), c.b()) }
pub fn mix(a: Color, c: Color, u: f32) -> Color {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * u.clamp(0.0, 1.0)).round() as u8;
    Color::from_argb(f(a.a(), c.a()), f(a.r(), c.r()), f(a.g(), c.g()), f(a.b(), c.b()))
}
pub fn fill(c: Color) -> Paint {
    let mut p = Paint::default();
    p.set_anti_alias(true);
    p.set_color(c);
    p
}
pub fn stroke(c: Color, width: f32) -> Paint {
    let mut p = fill(c);
    p.set_style(PaintStyle::Stroke);
    p.set_stroke_width(width);
    p.set_stroke_cap(skia_safe::PaintCap::Round);
    p.set_stroke_join(skia_safe::PaintJoin::Round);
    p
}
