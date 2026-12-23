//! Beats 26-31. The heap has become a sea. The cursor surfs it, loses the board, sinks,
//! and the last wave breaks on the lens.
use super::art::{self, lerp, Mood};
use super::letters::Letters;
use super::Scene;
use crate::{cues, palette as p};
use film::camera::Camera;
use film::engine::Ctx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, hash, seg};
use film::{ease, fx, spring};
use skia_safe::{Canvas, Color, PathBuilder, Point, Rect};

pub struct Wave;

type P = (f32, f32);

fn bez(a: P, q: P, r: P, d: P, k: f32) -> P {
    let m = 1.0 - k;
    let f = |a: f32, q: f32, r: f32, d: f32| m * m * m * a + 3.0 * m * m * k * q + 3.0 * m * k * k * r + k * k * k * d;
    (f(a.0, q.0, r.0, d.0), f(a.1, q.1, r.1, d.1))
}

/// The great wave, moving left: a long hollow face, a crest and a lip that hooks over it.
/// `lift` raises it out of the frame's foot, `lean` throws the lip further forward.
struct Crest { x: f32, y: f32, lean: f32 }

impl Crest {
    fn at(t: f32) -> Crest {
        let k = ease::smooth(seg(t, b(cues::WAVE), b(cues::CRASH)));
        Crest { x: lerp(1640.0, 1330.0, k), y: lerp(330.0, 190.0, k) + 18.0 * (t * 4.0).sin(), lean: lerp(-40.0, 80.0, k) + 22.0 * (t * 2.7).sin() }
    }
    /// The hollow face, from the flat water on the left up to the crest.
    fn face(&self, k: f32) -> P { bez((-320.0, 900.0), (self.x - 800.0, 990.0), (self.x - 420.0, self.y - 40.0), (self.x + 60.0, self.y), k) }
    /// Height of the face at `x`, and its slope in degrees.
    fn ride(&self, x: f32) -> (f32, f32) {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..22 {
            let mid = (lo + hi) * 0.5;
            if self.face(mid).0 < x { lo = mid } else { hi = mid }
        }
        let (p, q) = (self.face((lo - 0.02).max(0.0)), self.face((lo + 0.02).min(1.0)));
        (self.face(lo).1, (q.1 - p.1).atan2(q.0 - p.0).to_degrees())
    }
    fn path(&self) -> skia_safe::Path {
        let (x, y) = (self.x, self.y);
        let mut s = PathBuilder::new();
        s.move_to((-320.0, 1500.0));
        s.line_to((-320.0, 900.0));
        s.cubic_to((x - 800.0, 990.0), (x - 420.0, y - 40.0), (x + 60.0, y));
        // over the top, down into the hook, and back up under it
        s.cubic_to((x + 330.0, y - 10.0), (x + 560.0, y + 220.0), (x + 900.0, y + 330.0));
        s.line_to((2400.0, y + 420.0));
        s.line_to((2400.0, 1500.0));
        s.close();
        s.detach()
    }
    fn lip(&self) -> skia_safe::Path {
        let (x, y, l) = (self.x, self.y, self.lean);
        let mut s = PathBuilder::new();
        s.move_to((x - 40.0, y + 6.0));
        s.cubic_to((x + 190.0, y - 90.0), (x - 120.0 - l, y - 150.0), (x - 300.0 - l, y + 40.0));
        s.cubic_to((x - 380.0 - l, y + 130.0), (x - 350.0 - l, y + 220.0), (x - 300.0 - l, y + 250.0));
        s.cubic_to((x - 270.0 - l, y + 140.0), (x - 180.0 - l, y + 90.0), (x - 90.0 - l * 0.6, y + 120.0));
        s.cubic_to((x + 10.0, y + 150.0), (x + 40.0, y + 250.0), (x - 30.0, y + 340.0));
        s.cubic_to((x + 190.0, y + 270.0), (x + 250.0, y + 100.0), (x + 180.0, y + 20.0));
        s.close();
        s.detach()
    }
}

/// An envelope riding the water at `at`, turned by `rot`.
fn rider_mail(c: &Canvas, at: P, rot: f32, w: f32, color: Color, open: f32) {
    c.save();
    c.translate(at);
    c.rotate(rot, None);
    art::envelope(c, w, 0.0, open, color);
    c.restore();
}

/// The body of the wave: flat colour, flow lines that follow the face, then mail.
fn great(c: &Canvas, t: f32, w: &Crest) {
    let body = w.path();
    art::cast(c, &body, -16.0, 26.0, 0.25);
    c.draw_path(&body, &fill(p::PLUM));
    c.save();
    c.clip_path(&body, None, true);
    for (i, (drop, color, width)) in [(120.0f32, p::VIOLET, 90.0f32), (260.0, p::LILAC, 26.0), (340.0, p::VIOLET, 54.0), (470.0, p::LILAC, 14.0)].iter().enumerate() {
        let mut s = PathBuilder::new();
        for n in 0..=40 {
            let q = w.face(n as f32 / 40.0);
            let at = (q.0 + 40.0 * i as f32, q.1 + drop + 14.0 * (n as f32 * 0.5 - t * 7.0 + i as f32).sin());
            if n == 0 { s.move_to(at); } else { s.line_to(at); }
        }
        s.line_to((2400.0, w.y + 300.0 + drop));
        c.draw_path(&s.detach(), &stroke(*color, *width));
    }
    // mail carried up the face, in step
    for i in 0..30 {
        let h = |k: f32| hash(i as f32 * 2.3 + k);
        let k = (i as f32 / 30.0 + t * 0.16).fract();
        let q = w.face(k);
        let r = w.face((k + 0.02).min(1.0));
        let deep = 34.0 + 250.0 * h(1.0) * h(1.0);
        rider_mail(c, (q.0 + 30.0, q.1 + deep), (r.1 - q.1).atan2(r.0 - q.0).to_degrees() + (h(2.0) - 0.5) * 24.0, 120.0 + 60.0 * h(3.0), match i % 5 { 1 => p::PEACH, 3 => p::LILAC_PALE, _ => p::PAPER }, 0.0);
    }
    for i in 0..26 {
        let h = |k: f32| hash(i as f32 * 4.9 + 70.0 + k);
        let x = w.x + 60.0 + (i % 7) as f32 * 150.0 + h(1.0) * 90.0 - (t * 60.0) % 150.0;
        let y = w.y + 250.0 + (i / 7) as f32 * 180.0 + h(2.0) * 80.0 + (x - w.x) * 0.3;
        rider_mail(c, (x, y), 18.0 + (h(3.0) - 0.5) * 50.0, 130.0 + 50.0 * h(4.0), p::PAPER, 0.0);
    }
    c.restore();
    c.draw_path(&body, &stroke(p::INK, 11.0));
    let lip = w.lip();
    art::cast(c, &lip, 26.0, 22.0, 0.3);
    c.draw_path(&lip, &fill(p::PLUM));
    c.save();
    c.clip_path(&lip, None, true);
    c.draw_path(&lip, &stroke(p::LILAC, 70.0));
    c.draw_path(&lip, &stroke(p::VIOLET, 30.0));
    c.restore();
    c.draw_path(&lip, &stroke(p::INK, 11.0));
    // white-capped: a crown of open envelopes and foam curls down the lip
    for i in 0..15 {
        let h = |k: f32| hash(i as f32 * 3.1 + 900.0 + k);
        let k = i as f32 / 14.0;
        let q = bez((w.x + 200.0, w.y + 40.0), (w.x + 130.0, w.y - 110.0), (w.x - 180.0 - w.lean, w.y - 130.0), (w.x - 320.0 - w.lean, w.y + 90.0), k);
        let bob = 12.0 * (t * 9.0 + i as f32 * 1.7).sin();
        c.draw_circle((q.0, q.1 + bob * 0.5), 22.0 + 36.0 * h(1.0), &fill(p::WHITE));
        c.draw_circle((q.0, q.1 + bob * 0.5), 22.0 + 36.0 * h(1.0), &stroke(p::INK, 7.0));
        if i % 2 == 0 { rider_mail(c, (q.0, q.1 - 26.0 + bob), -60.0 + 130.0 * (1.0 - k) - 60.0 + (h(2.0) - 0.5) * 40.0, 86.0 + 40.0 * h(3.0), p::WHITE, if i % 4 == 0 { 0.9 } else { 0.0 }); }
    }
    // spray off the hook
    for i in 0..22 {
        let h = |k: f32| hash(i as f32 * 5.7 + 40.0 + k);
        let u = (t * (1.1 + 0.6 * h(1.0)) + h(2.0)).fract();
        let q = (w.x - 300.0 - w.lean - 380.0 * u * h(3.0), w.y + 240.0 - 220.0 * u * h(4.0) + 380.0 * u * u);
        if i % 2 == 0 { rider_mail(c, q, u * 340.0 + h(5.0) * 90.0, 66.0 * (1.0 - 0.6 * u), p::WHITE, 0.0); }
        else {
            c.draw_circle(q, 15.0 * (1.0 - u), &fill(p::WHITE));
            c.draw_circle(q, 15.0 * (1.0 - u), &stroke(p::INK, 5.0));
        }
    }
}

/// A low scalloped swell, nearer or farther than the great one.
fn chop(c: &Canvas, t: f32, base: f32, speed: f32, color: Color, size: f32, seed: f32) {
    let top = |x: f32| base + (x * 0.008 + t * speed + seed).sin() * 34.0 + (x * 0.017 - t * speed * 0.6).sin() * 14.0;
    let mut s = PathBuilder::new();
    s.move_to((-320.0, 1500.0));
    for n in 0..=64 { let x = -320.0 + 40.0 * n as f32; s.line_to((x, top(x))); }
    s.line_to((2240.0, 1500.0));
    s.close();
    let s = s.detach();
    art::cast(c, &s, -12.0, 18.0, 0.22);
    c.draw_path(&s, &fill(color));
    c.draw_path(&s, &stroke(p::INK, 10.0));
    for i in 0..17 {
        let h = |k: f32| hash(seed * 31.0 + i as f32 * 3.3 + k);
        let x = (i as f32 * 152.0 + t * 90.0 * speed.signum() + h(1.0) * 60.0).rem_euclid(2584.0) - 320.0;
        rider_mail(c, (x, top(x) + 16.0 + 40.0 * h(2.0)), (h(3.0) - 0.5) * 36.0 + 10.0 * (t * 4.0 + h(4.0) * 9.0).sin(), size * (0.8 + 0.4 * h(5.0)), match i % 4 { 1 => p::PEACH, _ => p::PAPER }, 0.0);
    }
}

/// A shout, with as many copies behind it as it claims.
#[allow(clippy::too_many_arguments)]
fn shout(c: &Canvas, ctx: &Ctx, t: f32, text: &str, at: Point, copies: usize, when: f64, color: Color, rot: f32) {
    let age = t - b(when);
    if age < 0.0 { return; }
    let pop = spring::Spring::settle(0.38, 0.5).step(age);
    for n in (0..copies).rev() {
        let lag = spring::Spring::settle(0.42, 0.5).step(age - 0.06 * n as f32);
        let off = 30.0 * n as f32 * lag;
        let col = if n == 0 { color } else { mix(color, p::PAPER, 0.28 * n as f32) };
        let ink = if n == 0 && color != p::BUTTER { p::WHITE } else { p::INK };
        let bob = (t * 4.0 + n as f32).sin() * 6.0;
        art::pill(c, ctx, Point::new(at.x + off, at.y + off * 0.7 * if copies > 2 { 1.0 } else { -1.0 } + bob * (n as f32).min(1.0)), 108.0, text, col, ink, pop, rot);
    }
}

impl Scene for Wave {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let start = b(cues::WAVE);
        let age = t - start;
        let rise = spring::Spring::settle(0.62, 0.75).step(age);
        if age < 0.6 { Letters.draw(c, t, ctx); }
        let wipe = b(cues::WIPEOUT);
        let pull = ease::smooth(seg(t, start, b(cues::WIPEOUT)));
        let dive = spring::Spring::settle(0.6, 0.6).step(t - wipe);
        let mut cam = Camera::at(960.0 + 90.0 * pull - 260.0 * dive, 600.0 - 60.0 * pull + 90.0 * dive, lerp(1.16, 1.0, pull) + 0.22 * dive).drift(t, 3.0, 0.8).shaken(t, wipe + 0.3, 30.0);
        cam.rot += -3.0 * pull + 3.5 * dive;
        if age >= 0.6 {
            fx::ground(c, p::PEACH, alpha(p::PLUM, 0.3), t, None);
            c.save();
            cam.layer(c, 0.45);
            fx::rays(c, Point::new(1500.0, 320.0), 20, t * 0.2, alpha(p::BUTTER, 0.35));
            c.draw_circle((1650.0, 240.0), 110.0, &fill(p::BUTTER));
            c.draw_circle((1650.0, 240.0), 110.0, &stroke(p::INK, 9.0));
            c.restore();
        }
        c.save();
        cam.layer(c, 0.75);
        c.translate((0.0, 900.0 * (1.0 - rise)));
        chop(c, t, 800.0, 2.2, p::VIOLET, 110.0, 1.0);
        c.restore();
        c.save();
        cam.apply(c);
        c.translate((0.0, 1200.0 * (1.0 - rise)));
        let w = Crest::at(t);
        great(c, t, &w);

        // the rider, on one big envelope, carving down the face
        let lost = t - wipe;
        let x = 700.0 + 130.0 * (age * 2.4).sin() + 60.0 * pull;
        let (y, slope) = w.ride(x);
        let fly = lost.max(0.0);
        rider_mail(c, (x - 420.0 * fly, y - 30.0 - 900.0 * fly + 1500.0 * fly * fly), slope - 620.0 * fly + 4.0 * (t * 8.0).sin(), 340.0, p::BUTTER, 0.0);
        if lost < 0.0 {
            let crouch = 0.1 * (t * 9.0).sin();
            c.save();
            c.translate((x + 10.0, y - 80.0));
            c.rotate(slope + 8.0 * (age * 5.0).sin(), None);
            art::cursor(c, t, Point::new(-60.0, -215.0), 1.15, -8.0, crouch, if t < b(cues::ME_THREE) { Mood::Happy } else { Mood::Wide });
            c.restore();
        } else {
            // tumbles, goes under, comes up as a fin with eyes
            let k = seg(lost, 0.0, 0.4);
            let bob = ease::out_back(seg(lost, 0.55, 0.85), 2.0);
            if k < 1.0 {
                art::cursor(c, t, Point::new(x + 40.0 * k, y - 260.0 - 260.0 * (std::f32::consts::PI * k).sin() + 520.0 * k * k), 1.15, -26.0 + 700.0 * ease::in_quad(k), 0.0, Mood::Wide);
            }
            if lost >= 0.55 {
                let at = Point::new(x + 20.0, 940.0 - 210.0 * bob + 12.0 * (t * 7.0).sin());
                art::cursor(c, t, at, 1.15, -8.0 + 9.0 * (t * 5.0).sin(), 0.0, Mood::Dizzy);
            }
            fx::confetti(c, Point::new(x, y), lost - 0.36, 40, 1100.0);
        }
        // the near water, over the sinker's chin
        chop(c, t, 985.0, 3.4, p::VIOLET, 150.0, 4.0);
        c.restore();

        shout(c, ctx, t, "Me too!", Point::new(330.0, 140.0), 2, cues::ME_TOO, p::CORAL, -5.0);
        shout(c, ctx, t, "Me three!", Point::new(420.0, 368.0), 3, cues::ME_THREE, p::INK, 4.0);

        // the lip rolls over the lens
        let k = ease::in_cubic(seg(t, b(cues::CRASH) - 0.12, b(cues::ENDING)));
        if k > 0.0 { curtain(c, t, lerp(-1250.0, 0.0, k)); }
    }
    fn motion(&self, t: f32) -> f32 {
        let (a, w) = (t - b(cues::WAVE), t - b(cues::WIPEOUT));
        if a < 0.5 || (0.0..0.5).contains(&w) || t > b(cues::CRASH) - 0.1 { 44.0 } else { 14.0 }
    }
}

/// A wall of envelopes covering the frame, its top at `y` (0 covers everything).
pub fn curtain(c: &Canvas, t: f32, y: f32) {
    c.draw_rect(Rect::new(-40.0, y - 40.0, 1960.0, y + 1180.0), &fill(p::PLUM));
    for r in 0..10 {
        for i in 0..11 {
            let h = |k: f32| hash((r * 13 + i) as f32 * 4.1 + k);
            c.save();
            c.translate((i as f32 * 194.0 + (r % 2) as f32 * 96.0 + h(1.0) * 40.0 - 20.0, y + r as f32 * 124.0 + h(2.0) * 36.0 - 30.0 + 10.0 * (t * 5.0 + h(3.0) * 9.0).sin()));
            c.rotate((h(4.0) - 0.5) * 46.0, None);
            art::envelope(c, 260.0, 0.0, 0.0, match (r + i) % 5 { 1 => p::PEACH, 3 => p::LILAC_PALE, _ => p::PAPER });
            c.restore();
        }
    }
}
