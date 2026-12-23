//! The font file, paint helpers and the colour roles the shared drawing uses. Each film gives
//! its own colours in its `palette.rs`.
use skia_safe::{Color, Paint, PaintStyle};

/// Font used for every letter, relative to the repository root. OFL, licence beside it.
pub const FONT: &str = "fonts/BricolageGrotesque.ttf";

/// The colours the shared drawing needs, by the job each one does.
pub struct Palette {
    /// what an unpainted pixel shows
    pub paper: Color,
    /// outlines and shadows
    pub ink: Color,
    /// highlights
    pub cream: Color,
    /// the hot accent: the ball
    pub accent: Color,
    /// the warm second colour
    pub second: Color,
    /// the cool accent
    pub cool: Color,
    pub blush: Color,
    /// the dark side of the ball
    pub shade: Color,
}

/// The colours of the film being drawn.
pub fn palette() -> &'static Palette { &crate::current().palette }

pub const fn rgb(v: u32) -> Color { Color::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }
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
