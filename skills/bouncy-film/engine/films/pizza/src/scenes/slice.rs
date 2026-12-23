//! The hero: one slice, with its crust, toppings, drips and, when it is frightened, eyes.
use super::kit::{lin, oval, pt, rad, soft};
use crate::palette;
use film::theme::{alpha, fill, mix, stroke};
use skia_safe::{Canvas, Path, PathBuilder, Point};

#[derive(Clone, Copy)]
pub struct Slice {
    pub at: Point,
    pub scale: f32,
    /// 1 seen from above, smaller seen from lower down
    pub flat: f32,
    /// degrees, turning on the table
    pub rot: f32,
    /// width factor when it is pulled
    pub pull: f32,
    /// height above the table in px: moves the shadow away
    pub lift: f32,
    /// 0 no eyes, 1 wide open
    pub eyes: f32,
    /// where the pupils point, -1..1
    pub look: (f32, f32),
}

impl Default for Slice {
    fn default() -> Self { Slice { at: pt(540.0, 960.0), scale: 1.0, flat: 1.0, rot: 0.0, pull: 1.0, lift: 0.0, eyes: 0.0, look: (0.0, 0.0) } }
}

/// The outline seen from above: crust at the top, tip at the bottom.
fn outline() -> Path {
    let mut p = PathBuilder::new();
    p.move_to((-268.0, -222.0));
    p.cubic_to((-150.0, -318.0), (150.0, -318.0), (268.0, -222.0));
    p.cubic_to((196.0, -40.0), (104.0, 170.0), (30.0, 310.0));
    p.quad_to((0.0, 350.0), (-30.0, 310.0));
    p.cubic_to((-104.0, 170.0), (-196.0, -40.0), (-268.0, -222.0));
    p.close();
    p.detach()
}

/// The melted top: wavy, with tongues that reach past the bread.
fn cheese() -> Path {
    let mut p = PathBuilder::new();
    p.move_to((-236.0, -206.0));
    p.cubic_to((-110.0, -260.0), (110.0, -260.0), (236.0, -206.0));
    p.cubic_to((214.0, -140.0), (236.0, -96.0), (190.0, -62.0));
    p.cubic_to((150.0, -30.0), (178.0, 30.0), (132.0, 60.0));
    p.cubic_to((96.0, 86.0), (116.0, 150.0), (70.0, 166.0));
    p.cubic_to((38.0, 180.0), (52.0, 272.0), (4.0, 282.0));
    p.cubic_to((-40.0, 290.0), (-22.0, 196.0), (-62.0, 184.0));
    p.cubic_to((-112.0, 168.0), (-72.0, 100.0), (-122.0, 76.0));
    p.cubic_to((-170.0, 50.0), (-132.0, 4.0), (-178.0, -28.0));
    p.cubic_to((-228.0, -62.0), (-200.0, -150.0), (-236.0, -206.0));
    p.close();
    p.detach()
}

fn pepperoni(c: &Canvas, x: f32, y: f32, r: f32) {
    oval(c, x + 4.0, y + 12.0, r, r * 0.96, &soft(alpha(palette::CRUST_DARK, 0.55), 7.0));
    c.draw_circle((x, y), r, &rad(pt(x - r * 0.3, y - r * 0.35), r * 1.5, &[mix(palette::TOMATO, palette::CHEESE, 0.2), palette::TOMATO, palette::TOMATO_DARK]));
    c.draw_circle((x, y), r - 5.0, &stroke(alpha(palette::TOMATO_DARK, 0.75), 6.0));
    for i in 0..6 {
        let a = i as f32 * 2.4 + x;
        let d = r * (0.2 + 0.1 * (i % 3) as f32 * 2.0);
        c.draw_circle((x + a.cos() * d, y + a.sin() * d), 3.5 + (i % 2) as f32 * 2.0, &fill(alpha(palette::TOMATO_DARK, 0.7)));
    }
    let mut glint = PathBuilder::new();
    glint.move_to((x - r * 0.66, y - r * 0.1));
    glint.quad_to((x - r * 0.55, y - r * 0.66), (x + r * 0.05, y - r * 0.68));
    c.draw_path(&glint.detach(), &stroke(alpha(palette::CREAM, 0.6), 7.0));
}

fn basil(c: &Canvas, x: f32, y: f32, turn: f32) {
    c.save();
    c.translate((x, y));
    c.rotate(turn, None);
    let mut p = PathBuilder::new();
    p.move_to((-52.0, 0.0));
    p.cubic_to((-24.0, -42.0), (30.0, -38.0), (56.0, -4.0));
    p.cubic_to((26.0, 36.0), (-28.0, 38.0), (-52.0, 0.0));
    let p = p.detach();
    c.save();
    c.translate((3.0, 9.0));
    c.draw_path(&p, &soft(alpha(palette::CRUST_DARK, 0.5), 6.0));
    c.restore();
    c.draw_path(&p, &lin(pt(0.0, -34.0), pt(0.0, 34.0), &[mix(palette::BASIL, palette::CHEESE_PALE, 0.25), palette::BASIL, mix(palette::BASIL, palette::INK, 0.3)]));
    let mut vein = PathBuilder::new();
    vein.move_to((-46.0, 0.0));
    vein.quad_to((0.0, -8.0), (44.0, -4.0));
    c.draw_path(&vein.detach(), &stroke(alpha(palette::CHEESE_PALE, 0.55), 4.0));
    c.restore();
}

/// One ring of olive.
pub fn olive(c: &Canvas, x: f32, y: f32, r: f32) {
    oval(c, x + 2.0, y + r * 0.35, r, r * 0.9, &soft(alpha(palette::INK, 0.4), r * 0.2));
    c.draw_circle((x, y), r, &rad(pt(x - r * 0.35, y - r * 0.4), r * 1.6, &[mix(palette::OLIVE, palette::BASIL, 0.45), palette::OLIVE, mix(palette::OLIVE, palette::INK, 0.6)]));
    c.draw_circle((x, y), r * 0.38, &fill(mix(palette::CHEESE, palette::CRUST_DARK, 0.35)));
    c.draw_circle((x, y), r * 0.38, &stroke(mix(palette::OLIVE, palette::INK, 0.5), r * 0.1));
    oval(c, x - r * 0.45, y - r * 0.45, r * 0.2, r * 0.13, &fill(alpha(palette::CREAM, 0.7)));
}

/// Cartoon eyes. `open` under 1 half closes them.
pub fn eyes(c: &Canvas, at: Point, size: f32, open: f32, look: (f32, f32), squash: f32) {
    if open <= 0.02 { return; }
    for side in [-1.0f32, 1.0] {
        c.save();
        c.translate((at.x + side * size * 1.08, at.y));
        c.scale((1.0, squash * open.min(1.15)));
        oval(c, 0.0, size * 0.18, size * 1.02, size * 1.14, &soft(alpha(palette::CRUST_DARK, 0.6), size * 0.14));
        oval(c, 0.0, 0.0, size * 0.96, size * 1.1, &rad(pt(-size * 0.2, -size * 0.4), size * 1.9, &[palette::CREAM, palette::CREAM, mix(palette::CREAM, palette::CRUST, 0.4)]));
        let p = pt(look.0 * size * 0.38, look.1 * size * 0.42);
        c.draw_circle(p, size * 0.48, &fill(palette::INK));
        c.draw_circle((p.x - size * 0.15, p.y - size * 0.18), size * 0.16, &fill(palette::CREAM));
        c.restore();
    }
}

pub fn draw(c: &Canvas, s: &Slice) {
    let edge = outline();
    let thick = 44.0;
    // contact shadow stays on the table
    c.save();
    c.translate((s.at.x + s.lift * 0.25, s.at.y + 34.0 * s.scale + s.lift));
    c.scale((s.scale * s.pull, s.scale * s.flat));
    c.rotate(s.rot, None);
    c.draw_path(&edge, &soft(alpha(palette::INK, 0.55 / (1.0 + s.lift / 260.0)), 26.0));
    c.restore();

    c.save();
    c.translate(s.at);
    c.scale((s.scale * s.pull, s.scale * s.flat / s.pull.sqrt()));
    // the side of the bread: the outline stacked downwards
    for i in (0..=10).rev() {
        c.save();
        c.translate((0.0, thick / s.flat.max(0.4) * i as f32 / 10.0));
        c.rotate(s.rot, None);
        c.draw_path(&edge, &fill(mix(palette::CRUST, palette::CRUST_DARK, 0.35 + 0.65 * i as f32 / 10.0)));
        c.restore();
    }
    c.rotate(s.rot, None);
    c.draw_path(&edge, &lin(pt(-260.0, -300.0), pt(200.0, 300.0), &[palette::CHEESE_PALE, palette::CRUST, palette::CRUST_DARK]));
    // sauce, then cheese
    c.save();
    c.translate((0.0, -30.0));
    c.scale((0.9, 0.9));
    c.translate((0.0, 30.0));
    c.draw_path(&edge, &rad(pt(0.0, -60.0), 420.0, &[palette::TOMATO, palette::TOMATO, palette::TOMATO_DARK]));
    c.restore();
    let top = cheese();
    c.save();
    c.translate((0.0, 12.0));
    c.draw_path(&top, &soft(alpha(palette::TOMATO_DARK, 0.7), 6.0));
    c.restore();
    c.draw_path(&top, &rad(pt(-90.0, -150.0), 500.0, &[palette::CHEESE_PALE, palette::CHEESE, mix(palette::CHEESE, palette::TOMATO, 0.28)]));
    c.save();
    c.clip_path(&top, None, true);
    for (x, y, r) in [(-150.0, -120.0, 46.0), (60.0, -190.0, 40.0), (130.0, -40.0, 34.0), (-70.0, 130.0, 30.0), (20.0, 40.0, 26.0), (-20.0, -130.0, 28.0)] {
        c.draw_circle((x, y), r, &soft(alpha(mix(palette::CRUST, palette::TOMATO, 0.3), 0.55), 16.0));
        c.draw_circle((x - 8.0, y - 10.0), r * 0.42, &soft(alpha(palette::CREAM, 0.5), 7.0));
    }
    c.restore();
    c.draw_path(&top, &stroke(alpha(palette::CHEESE_PALE, 0.8), 5.0));
    pepperoni(c, -104.0, -128.0, 68.0);
    pepperoni(c, 112.0, -92.0, 62.0);
    pepperoni(c, -8.0, 92.0, 56.0);
    basil(c, 30.0, -178.0, -18.0);
    basil(c, -96.0, 24.0, 42.0);
    olive(c, 96.0, 40.0, 27.0);
    olive(c, -6.0, 196.0, 22.0);
    // the crust: a fat roll with a lit top and blisters
    let mut roll = PathBuilder::new();
    roll.move_to((-258.0, -226.0));
    roll.cubic_to((-140.0, -318.0), (140.0, -318.0), (258.0, -226.0));
    let roll = roll.detach();
    c.save();
    c.translate((0.0, 16.0));
    let mut under = stroke(alpha(palette::CRUST_DARK, 0.75), 88.0);
    under.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 9.0, true));
    c.draw_path(&roll, &under);
    c.restore();
    c.draw_path(&roll, &stroke(palette::CRUST_DARK, 90.0));
    c.save();
    c.translate((0.0, -7.0));
    c.draw_path(&roll, &stroke(palette::CRUST, 72.0));
    c.translate((0.0, -12.0));
    let mut shine = stroke(alpha(palette::CHEESE_PALE, 0.7), 24.0);
    shine.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 7.0, true));
    c.draw_path(&roll, &shine);
    c.restore();
    for (x, y, r) in [(-170.0, -272.0, 17.0), (-60.0, -300.0, 12.0), (34.0, -292.0, 20.0), (148.0, -282.0, 13.0), (214.0, -250.0, 9.0)] {
        oval(c, x, y, r * 1.3, r * 0.8, &soft(alpha(palette::CRUST_DARK, 0.85), 4.0));
        oval(c, x - 3.0, y - 5.0, r * 0.7, r * 0.3, &fill(alpha(palette::CHEESE_PALE, 0.8)));
    }
    eyes(c, pt(0.0, -46.0), 42.0, s.eyes, s.look, 1.0 / s.flat.max(0.5));
    c.restore();
}

/// A strand of cheese from `a` to `z`: thick at the ends, thin in the middle, sagging.
/// `snap` 0 holds; above 0 it has broken and the halves curl back.
pub fn strand(c: &Canvas, a: Point, z: Point, width: f32, sag: f32, snap: f32) {
    let ctrl = pt((a.x + z.x) / 2.0, (a.y + z.y) / 2.0 + sag * 2.0);
    let at = |u: f32| {
        let v = 1.0 - u;
        pt(v * v * a.x + 2.0 * u * v * ctrl.x + u * u * z.x, v * v * a.y + 2.0 * u * v * ctrl.y + u * u * z.y)
    };
    let half = |from: f32, to: f32| {
        const N: usize = 18;
        let mut up = vec![];
        let mut down = vec![];
        for i in 0..=N {
            let u = from + (to - from) * i as f32 / N as f32;
            let p = at(u);
            let w = width * (0.16 + 0.84 * (2.0 * u - 1.0).abs().powf(2.4));
            up.push(pt(p.x, p.y - w / 2.0));
            down.push(pt(p.x, p.y + w / 2.0));
        }
        let mut path = PathBuilder::new();
        path.move_to(up[0]);
        for p in &up[1..] { path.line_to(*p); }
        for p in down.iter().rev() { path.line_to(*p); }
        path.close();
        let path = path.detach();
        c.draw_path(&path, &fill(palette::CHEESE));
        c.draw_path(&path, &stroke(alpha(palette::CHEESE_PALE, 0.9), 3.0));
        let end = at(to);
        c.draw_circle((end.x, end.y), width * 0.13, &fill(palette::CHEESE));
    };
    if snap <= 0.0 {
        half(0.0, 1.0);
    } else if snap < 1.0 {
        let k = 0.5 * (1.0 - film::ease::out_cubic(snap));
        half(0.0, k);
        half(1.0, 1.0 - k);
    }
}
