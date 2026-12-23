//! A reaching hand with a sleeve. The origin is the pinch point between thumb and forefinger.
use super::kit::{lin, pt, soft};
use crate::palette;
use film::theme::{alpha, fill, mix, stroke};
use skia_safe::{Canvas, Color, PathBuilder, Point, Rect};

#[derive(Clone, Copy)]
pub struct Who {
    pub skin: Color,
    pub shade: Color,
    pub sleeve: Color,
}
pub const A: Who = Who { skin: palette::SKIN_A, shade: palette::SKIN_A_DARK, sleeve: palette::SLEEVE_A };
pub const B: Who = Who { skin: palette::SKIN_B, shade: palette::SKIN_B_DARK, sleeve: palette::SLEEVE_B };

/// A tapered bone: two round ends and the skin between them.
fn bone(c: &Canvas, a: Point, ra: f32, z: Point, rz: f32, color: Color) {
    let (dx, dy) = (z.x - a.x, z.y - a.y);
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    let (nx, ny) = (-dy / len, dx / len);
    let mut p = PathBuilder::new();
    p.move_to((a.x + nx * ra, a.y + ny * ra));
    p.line_to((z.x + nx * rz, z.y + ny * rz));
    p.line_to((z.x - nx * rz, z.y - ny * rz));
    p.line_to((a.x - nx * ra, a.y - ny * ra));
    p.close();
    c.draw_path(&p.detach(), &fill(color));
    c.draw_circle(a, ra, &fill(color));
    c.draw_circle(z, rz, &fill(color));
}

fn finger(c: &Canvas, who: Who, j: [Point; 3], r: [f32; 3], nail: bool) {
    bone(c, j[0], r[0] + 6.0, j[1], r[1] + 6.0, who.shade);
    bone(c, j[1], r[1] + 6.0, j[2], r[2] + 6.0, who.shade);
    bone(c, j[0], r[0], j[1], r[1], who.skin);
    bone(c, j[1], r[1], j[2], r[2], who.skin);
    // light along the back of the finger
    let mut lit = PathBuilder::new();
    lit.move_to((j[0].x - r[0] * 0.35, j[0].y));
    lit.quad_to((j[1].x - r[1] * 0.45, j[1].y), (j[2].x - r[2] * 0.3, j[2].y - r[2] * 0.3));
    let mut s = stroke(alpha(palette::CREAM, 0.22), r[1] * 0.45);
    s.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 6.0, true));
    c.draw_path(&lit.detach(), &s);
    // the joint crease
    let mut crease = PathBuilder::new();
    crease.move_to((j[1].x - r[1] * 0.55, j[1].y - 6.0));
    crease.quad_to((j[1].x, j[1].y + 6.0), (j[1].x + r[1] * 0.55, j[1].y - 4.0));
    c.draw_path(&crease.detach(), &stroke(alpha(who.shade, 0.5), 4.0));
    if nail {
        let angle = (j[2].y - j[1].y).atan2(j[2].x - j[1].x).to_degrees() - 90.0;
        c.save();
        c.translate(j[2]);
        c.rotate(angle, None);
        let n = Rect::new(-r[2] * 0.55, -r[2] * 0.55, r[2] * 0.55, r[2] * 0.82);
        c.draw_round_rect(n, r[2] * 0.55, r[2] * 0.55, &fill(mix(who.skin, palette::PINK, 0.45)));
        c.draw_round_rect(Rect::new(n.left + 5.0, n.top + 6.0, n.left + 13.0, n.bottom - 14.0), 4.0, 4.0, &fill(alpha(palette::CREAM, 0.7)));
        c.restore();
    }
}

/// `turn` degrees (0 reaches down the screen), `open` 0 pinched to 1 spread, `wave` moves the
/// slack fingers, `mirror` puts the thumb on the other side.
#[allow(clippy::too_many_arguments)]
pub fn draw(c: &Canvas, who: Who, at: Point, turn: f32, scale: f32, open: f32, wave: f32, mirror: bool) {
    c.save();
    c.translate(at);
    c.rotate(turn, None);
    c.scale((if mirror { -scale } else { scale }, scale));
    let o = open;
    let w = |k: f32| (wave + k).sin() * 9.0;
    // the arm and its sleeve
    bone(c, pt(0.0, -400.0), 82.0, pt(12.0, -600.0), 92.0, who.skin);
    let mut arm = PathBuilder::new();
    arm.move_to((-110.0, -520.0));
    arm.cubic_to((-150.0, -900.0), (-190.0, -1300.0), (-200.0, -1900.0));
    arm.line_to((250.0, -1900.0));
    arm.cubic_to((220.0, -1300.0), (170.0, -900.0), (130.0, -520.0));
    arm.close();
    let arm = arm.detach();
    c.draw_path(&arm, &lin(pt(-180.0, 0.0), pt(240.0, 0.0), &[mix(who.sleeve, palette::CREAM, 0.16), who.sleeve, mix(who.sleeve, palette::INK, 0.45)]));
    c.save();
    c.clip_path(&arm, None, true);
    for k in [-700.0f32, -880.0, -1120.0] {
        let mut fold = PathBuilder::new();
        fold.move_to((-190.0, k));
        fold.quad_to((0.0, k + 70.0), (190.0, k - 30.0));
        let mut s = stroke(alpha(palette::INK, 0.22), 26.0);
        s.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 9.0, true));
        c.draw_path(&fold.detach(), &s);
    }
    c.restore();
    let cuff = Rect::new(-122.0, -570.0, 144.0, -480.0);
    c.draw_round_rect(cuff.with_offset((0.0, 18.0)), 40.0, 40.0, &soft(alpha(palette::INK, 0.35), 10.0));
    c.draw_round_rect(cuff, 40.0, 40.0, &lin(pt(-120.0, -570.0), pt(140.0, -480.0), &[mix(who.sleeve, palette::CREAM, 0.3), mix(who.sleeve, palette::INK, 0.2)]));

    let dim = Who { skin: mix(who.skin, who.shade, 0.42), ..who };
    let mid = Who { skin: mix(who.skin, who.shade, 0.2), ..who };
    finger(c, dim, [pt(-92.0, -300.0), pt(-156.0 - 20.0 * o, -232.0 + w(2.4)), pt(-150.0 - 40.0 * o, -168.0 + w(3.0) + 30.0 * o)], [38.0, 31.0, 25.0], false);
    finger(c, mid, [pt(-72.0, -262.0), pt(-138.0 - 22.0 * o, -176.0 + w(1.2)), pt(-126.0 - 56.0 * o, -96.0 + w(1.8) + 26.0 * o)], [44.0, 36.0, 28.0], false);
    finger(c, mid, [pt(-40.0, -240.0), pt(-102.0 - 14.0 * o, -134.0 + w(0.0)), pt(-92.0 - 50.0 * o, -48.0 + w(0.6) + 20.0 * o)], [48.0, 39.0, 31.0], false);
    // palm
    let mut palm = PathBuilder::new();
    palm.move_to((-82.0, -440.0));
    palm.cubic_to((-150.0, -340.0), (-130.0, -240.0), (-60.0, -214.0));
    palm.cubic_to((0.0, -196.0), (40.0, -200.0), (62.0, -228.0));
    palm.cubic_to((130.0, -260.0), (130.0, -330.0), (96.0, -440.0));
    palm.close();
    let palm = palm.detach();
    c.draw_path(&palm, &stroke(who.shade, 12.0));
    c.draw_path(&palm, &lin(pt(-100.0, -440.0), pt(110.0, -220.0), &[mix(who.skin, palette::CREAM, 0.12), who.skin, mix(who.skin, who.shade, 0.45)]));
    finger(c, who, [pt(20.0, -236.0), pt(-44.0 - 30.0 * o, -126.0), pt(-30.0 - 58.0 * o, -24.0 - 12.0 * o)], [52.0, 42.0, 33.0], true);
    finger(c, who, [pt(66.0, -300.0), pt(108.0 + 34.0 * o, -156.0), pt(46.0 + 74.0 * o, -48.0 - 22.0 * o)], [62.0, 47.0, 36.0], true);
    // warm rim from the lamp
    let mut rim = PathBuilder::new();
    rim.move_to((108.0, -420.0));
    rim.quad_to((138.0, -300.0), (84.0, -238.0));
    let mut s = stroke(alpha(palette::LAMP, 0.75), 13.0);
    s.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 4.0, true));
    c.draw_path(&rim.detach(), &s);
    c.restore();
}
