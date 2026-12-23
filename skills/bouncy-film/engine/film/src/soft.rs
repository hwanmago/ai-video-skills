//! A soft body: a rounded box whose edges bend. It sags under weight, lifts when something
//! pulls it, bulges when pushed and keeps wobbling after a hit.
#![allow(deprecated)] // gradient_shader is deprecated but still the short form

use crate::theme::{self, alpha, fill, mix, stroke};
use skia_safe::{gradient_shader, Canvas, Color, Path, PathBuilder, Point, Rect, TileMode};

#[derive(Clone, Copy)]
pub struct Soft {
    pub rect: Rect,
    pub radius: f32,
    /// px the middle of the top edge is pulled up
    pub lift: f32,
    /// px the middle of the bottom edge hangs down
    pub sag: f32,
    /// px the left and right edges swell
    pub bulge: f32,
    /// px the top leans sideways
    pub lean: f32,
}

impl Soft {
    pub fn new(rect: Rect, radius: f32) -> Self { Soft { rect, radius, lift: 0.0, sag: 0.0, bulge: 0.0, lean: 0.0 } }

    pub fn path(&self) -> Path {
        let Rect { left: l, top: t, right: r, bottom: b } = self.rect;
        let k = self.radius.min((r - l) / 2.0).min((b - t) / 2.0);
        let (mx, my, n) = ((l + r) / 2.0, (t + b) / 2.0, self.lean);
        let c = 0.45 * k;
        let mut p = PathBuilder::new();
        p.move_to((l + k + n, t));
        p.cubic_to((l + (r - l) * 0.33 + n, t - self.lift * 1.33), (l + (r - l) * 0.67 + n, t - self.lift * 1.33), (r - k + n, t));
        p.cubic_to((r - c + n, t), (r + n, t + c), (r + n * 0.8, t + k));
        p.cubic_to((r + self.bulge * 1.33 + n * 0.5, my - (b - t) * 0.17), (r + self.bulge * 1.33, my + (b - t) * 0.17), (r, b - k));
        p.cubic_to((r, b - c), (r - c, b), (r - k, b));
        p.cubic_to((mx + (r - l) * 0.17, b + self.sag * 1.33), (mx - (r - l) * 0.17, b + self.sag * 1.33), (l + k, b));
        p.cubic_to((l + c, b), (l, b - c), (l, b - k));
        p.cubic_to((l - self.bulge * 1.33, my + (b - t) * 0.17), (l - self.bulge * 1.33 + n * 0.5, my - (b - t) * 0.17), (l + n * 0.8, t + k));
        p.cubic_to((l + n, t + c), (l + c + n, t), (l + k + n, t));
        p.close();
        p.detach()
    }

    /// Shadow, body lit from the top left, ink outline and a highlight.
    pub fn draw(&self, c: &Canvas, color: Color) {
        let path = self.path();
        let mut shade = fill(alpha(theme::palette().ink, 0.28));
        shade.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 18.0, true));
        c.save();
        c.translate((0.0, 26.0));
        c.draw_path(&path, &shade);
        c.restore();
        let r = self.rect;
        let mut body = fill(color);
        let cols = [mix(color, theme::palette().cream, 0.28), color, mix(color, theme::palette().ink, 0.10)];
        body.set_shader(gradient_shader::linear((Point::new(r.left, r.top), Point::new(r.left + r.width() * 0.3, r.bottom)), cols.as_ref(), [0.0, 0.55, 1.0].as_ref(), TileMode::Clamp, None, None));
        c.draw_path(&path, &body);
        c.save();
        c.clip_path(&path, None, true);
        let mut glint = stroke(alpha(theme::palette().cream, 0.75), 14.0);
        // the highlight fades out along the curve instead of ending
        let fade = [alpha(theme::palette().cream, 0.75), alpha(theme::palette().cream, 0.0)];
        glint.set_shader(gradient_shader::linear((Point::new(r.left, r.top), Point::new(r.left + r.width() * 0.7, r.top + r.height() * 0.55)), fade.as_ref(), None, TileMode::Clamp, None, None));
        glint.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 3.0, true));
        c.save();
        c.translate((10.0, 16.0));
        c.draw_path(&path, &glint);
        c.restore();
        c.restore();
        c.draw_path(&path, &stroke(theme::palette().ink, 9.0));
    }
}
