//! Beats 28-33. The slice hangs in the air. Something rises to meet it.
use super::kit::{self, lin, oval, pt, rad, soft};
use super::slice::{self, Slice};
use super::{art, Scene};
use crate::{cues, palette};
use film::camera::Camera;
use film::engine::Ctx;
use film::text::Gx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, seg};
use film::{ease, fx, spring};
use skia_safe::{Canvas, PathBuilder, Point};

pub struct DogShot;

struct Pose {
    /// middle of the mouth
    at: Point,
    /// jaws: 0 shut, 1 wide
    open: f32,
    /// 0 looking up at the slice, 1 eyes shut with joy
    joy: f32,
    /// ears lag behind the head
    flap: f32,
    chew: f32,
}

fn pose(t: f32) -> Pose {
    let peek = spring::Spring::settle(0.6, 0.45).step(t - b(28.35));
    let lunge = ease::in_back(seg(t, b(29.0), b(cues::CHOMP)), 1.8);
    let after = t - b(cues::CHOMP);
    let sink = 90.0 * spring::Spring::settle(0.42, 0.7).step(after);
    let chew = if t > b(31.25) { ((t - b(31.25)) * 15.0).sin().abs() * (1.0 - seg(t, b(32.2), b(32.5))) } else { 0.0 };
    let y = 2300.0 - 700.0 * peek - 700.0 * lunge + sink + 34.0 * chew;
    let open = if after < 0.0 { 0.25 * peek + 0.75 * ease::smooth(seg(t, b(28.9), b(29.3))) } else { (1.0 - after / 0.05).max(0.0) };
    let flap = spring::kick(t - b(29.2), 1.6, 3.0) - 0.7 * spring::kick(after - 0.05, 2.0, 3.5);
    Pose { at: pt(540.0, y), open, joy: seg(after, 0.0, 0.08), flap, chew }
}

fn ear(c: &Canvas, side: f32, flap: f32) {
    c.save();
    c.translate((side * 250.0, -440.0));
    c.rotate(side * (-8.0 - 30.0 * flap), None);
    c.scale((side, 1.0));
    let mut p = PathBuilder::new();
    p.move_to((-60.0, -20.0));
    p.cubic_to((90.0, -90.0), (230.0, 70.0), (210.0, 300.0));
    p.cubic_to((200.0, 440.0), (60.0, 450.0), (40.0, 310.0));
    p.cubic_to((20.0, 180.0), (-40.0, 110.0), (-60.0, -20.0));
    let p = p.detach();
    c.draw_path(&p, &soft(alpha(palette::INK, 0.4), 20.0));
    c.draw_path(&p, &lin(pt(0.0, -60.0), pt(200.0, 420.0), &[mix(palette::DOG, palette::DOG_DARK, 0.5), palette::DOG_DARK, mix(palette::DOG_DARK, palette::INK, 0.35)]));
    c.restore();
}

/// The dog, with the slice passed between its lower jaw and its nose.
fn animal(c: &Canvas, p: &Pose, prey: impl FnOnce(&Canvas)) {
    c.save();
    c.translate(p.at);
    // chest
    let mut chest = PathBuilder::new();
    chest.move_to((-250.0, 40.0));
    chest.cubic_to((-420.0, 340.0), (-520.0, 700.0), (-540.0, 1300.0));
    chest.line_to((540.0, 1300.0));
    chest.cubic_to((520.0, 700.0), (420.0, 340.0), (250.0, 40.0));
    chest.close();
    c.draw_path(&chest.detach(), &lin(pt(-300.0, 0.0), pt(300.0, 800.0), &[palette::DOG, palette::DOG_DARK]));
    oval(c, 0.0, 620.0, 200.0, 420.0, &soft(alpha(palette::DOG_PALE, 0.85), 50.0));
    // skull
    let mut head = PathBuilder::new();
    head.move_to((0.0, -590.0));
    head.cubic_to((230.0, -590.0), (330.0, -430.0), (330.0, -250.0));
    head.cubic_to((390.0, -80.0), (330.0, 170.0), (170.0, 220.0));
    head.quad_to((0.0, 270.0), (-170.0, 220.0));
    head.cubic_to((-330.0, 170.0), (-390.0, -80.0), (-330.0, -250.0));
    head.cubic_to((-330.0, -430.0), (-230.0, -590.0), (0.0, -590.0));
    head.close();
    let head = head.detach();
    c.draw_path(&head, &rad(pt(120.0, -420.0), 760.0, &[mix(palette::DOG, palette::LAMP, 0.55), palette::DOG, palette::DOG_DARK]));
    oval(c, 0.0, -400.0, 66.0, 220.0, &soft(alpha(palette::DOG_PALE, 0.7), 34.0));
    // eyes and brows
    for side in [-1.0f32, 1.0] {
        let (x, y) = (side * 150.0, -340.0);
        if p.joy < 0.5 {
            oval(c, x, y, 66.0, 74.0, &fill(mix(palette::DOG_DARK, palette::INK, 0.3)));
            oval(c, x, y, 56.0, 64.0, &fill(palette::CREAM));
            c.draw_circle((x - side * 6.0, y - 18.0), 42.0, &fill(mix(palette::DOG_DARK, palette::INK, 0.55)));
            c.draw_circle((x - side * 6.0, y - 20.0), 24.0, &fill(palette::INK));
            c.draw_circle((x - 16.0, y - 34.0), 13.0, &fill(palette::CREAM));
        } else {
            let mut shut = PathBuilder::new();
            shut.move_to((x - 62.0, y + 16.0));
            shut.quad_to((x, y - 62.0), (x + 62.0, y + 16.0));
            c.draw_path(&shut.detach(), &stroke(palette::INK, 20.0));
            oval(c, x + side * 40.0, y + 80.0, 56.0, 34.0, &soft(alpha(palette::PINK, 0.6), 14.0));
        }
        let lift = -30.0 * (1.0 - p.joy);
        let mut brow = PathBuilder::new();
        brow.move_to((x - 56.0, y - 100.0 + lift - side * 8.0));
        brow.quad_to((x, y - 130.0 + lift), (x + 56.0, y - 100.0 + lift + side * 8.0));
        c.draw_path(&brow.detach(), &stroke(palette::DOG_DARK, 24.0));
    }
    // inside of the mouth, teeth and tongue
    let (up, down) = (-150.0 * p.open, 250.0 * p.open);
    if p.open > 0.03 {
        let mut mouth = PathBuilder::new();
        mouth.move_to((-220.0, up - 10.0));
        mouth.quad_to((0.0, up - 60.0), (220.0, up - 10.0));
        mouth.cubic_to((250.0, down * 0.8), (130.0, down + 40.0), (0.0, down + 40.0));
        mouth.cubic_to((-130.0, down + 40.0), (-250.0, down * 0.8), (-220.0, up - 10.0));
        c.draw_path(&mouth.detach(), &lin(pt(0.0, up), pt(0.0, down), &[mix(palette::PINK_DARK, palette::INK, 0.75), mix(palette::PINK_DARK, palette::INK, 0.3)]));
        oval(c, 0.0, down - 30.0, 140.0, 70.0 * p.open + 4.0, &rad(pt(0.0, down - 60.0), 170.0, &[palette::PINK, palette::PINK_DARK]));
        c.draw_line((0.0, down - 80.0 * p.open - 20.0), (0.0, down), &stroke(alpha(palette::PINK_DARK, 0.8), 9.0));
    }
    c.save();
    c.translate(pt(-p.at.x, -p.at.y));
    prey(c);
    c.restore();
    // lower jaw
    let mut jaw = PathBuilder::new();
    jaw.move_to((-210.0, down + 6.0));
    jaw.quad_to((0.0, down + 46.0), (210.0, down + 6.0));
    jaw.cubic_to((180.0, down + 140.0), (-180.0, down + 140.0), (-210.0, down + 6.0));
    c.draw_path(&jaw.detach(), &lin(pt(0.0, down), pt(0.0, down + 130.0), &[palette::DOG_PALE, palette::DOG]));
    for side in [-1.0f32, 1.0] {
        for (x, h) in [(150.0, 62.0), (92.0, 34.0)] {
            let mut tooth = PathBuilder::new();
            tooth.move_to((side * (x - 24.0), down + 16.0));
            tooth.line_to((side * x, down + 16.0 - h * p.open));
            tooth.line_to((side * (x + 24.0), down + 12.0));
            tooth.close();
            c.draw_path(&tooth.detach(), &fill(palette::CREAM));
        }
    }
    // upper muzzle, teeth, nose
    c.translate((0.0, up));
    for side in [-1.0f32, 1.0] {
        let mut tooth = PathBuilder::new();
        tooth.move_to((side * 118.0, 20.0));
        tooth.line_to((side * 146.0, 20.0 + 74.0 * p.open));
        tooth.line_to((side * 176.0, 6.0));
        tooth.close();
        c.draw_path(&tooth.detach(), &fill(palette::CREAM));
    }
    let puff = 1.0 + 0.18 * p.chew;
    for side in [-1.0f32, 1.0] {
        oval(c, side * 112.0, -52.0, 150.0 * puff, 108.0 * puff, &soft(alpha(palette::DOG_DARK, 0.6), 12.0));
        oval(c, side * 112.0, -62.0, 146.0 * puff, 102.0 * puff, &rad(pt(side * 80.0, -120.0), 230.0, &[palette::CREAM, palette::DOG_PALE, mix(palette::DOG_PALE, palette::DOG, 0.55)]));
        for (dx, dy) in [(70.0, -40.0), (120.0, -62.0), (110.0, -14.0), (162.0, -34.0)] {
            c.draw_circle((side * dx, dy), 7.0, &fill(palette::DOG_DARK));
        }
    }
    let mut nose = PathBuilder::new();
    nose.move_to((-108.0, -172.0));
    nose.cubic_to((-60.0, -222.0), (60.0, -222.0), (108.0, -172.0));
    nose.cubic_to((112.0, -110.0), (40.0, -78.0), (0.0, -76.0));
    nose.cubic_to((-40.0, -78.0), (-112.0, -110.0), (-108.0, -172.0));
    c.draw_path(&nose.detach(), &lin(pt(0.0, -220.0), pt(0.0, -80.0), &[mix(palette::INK, palette::CREAM, 0.22), palette::INK]));
    oval(c, -30.0, -184.0, 38.0, 15.0, &soft(alpha(palette::CREAM, 0.75), 6.0));
    c.draw_line((0.0, -76.0), (0.0, -10.0), &stroke(palette::DOG_DARK, 10.0));
    c.restore();
    c.save();
    c.translate(p.at);
    ear(c, -1.0, p.flap);
    ear(c, 1.0, p.flap);
    c.restore();
}

pub fn world(c: &Canvas, t: f32, ctx: &Ctx) {
    let after = t - b(cues::CHOMP);
    let push = ease::smooth(seg(t, b(cues::CHOMP) + 0.2, b(cues::LICK)));
    let cam = Camera::at(540.0, 950.0 - 20.0 * push, 0.98 + 0.1 * push + 0.04 * spring::Spring::settle(0.5, 0.5).step(after)).drift(t, 6.0, 1.8).shaken(t, b(cues::CHOMP), 52.0);
    c.save();
    cam.layer(c, 0.35);
    art::bokeh(c, t, 41.0, after);
    fx::rays(c, pt(540.0, 800.0), 16, -t * 0.25, alpha(palette::LAMP, 0.07 + 0.1 * spring::hit(after, 0.0, 3.0).max(0.0) * seg(after, -0.01, 0.0)));
    c.restore();
    c.save();
    cam.apply(c);
    let p = pose(t);
    // the slice turns lazily in slow air, then drops into the mouth
    let fall = ease::in_cubic(seg(t, b(28.8), b(cues::CHOMP)));
    let hang = 640.0 - 70.0 * ease::out_cubic(seg(t, b(28.0), b(28.8)));
    let bitten = seg(after, 0.0, 0.05);
    let y = hang + (p.at.y + 10.0 - hang) * fall + if after > 0.0 { p.at.y + 30.0 - (p.at.y + 10.0) } else { 0.0 };
    let slice = Slice { at: pt(540.0 + 20.0 * (t * 2.0).sin() * (1.0 - fall), y), scale: 0.86 - 0.3 * bitten, pull: 1.0 + 0.05 * (t * 5.0).sin() * (1.0 - bitten), rot: -38.0 + 44.0 * seg(t, b(28.0), b(cues::CHOMP)), lift: 1400.0, eyes: 1.3 * (1.0 - bitten), look: (0.0, 0.9), ..Default::default() };
    animal(c, &p, |c| {
        if after < 0.0 { slice::strand(c, pt(slice.at.x - 40.0, slice.at.y + 200.0), pt(slice.at.x - 130.0, slice.at.y + 420.0), 30.0, 40.0, 0.0); }
        slice::draw(c, &slice);
    });
    fx::confetti(c, pt(p.at.x, p.at.y), after, 34, 1300.0);
    c.restore();
    kit::scrim(c, 1240.0, 0.96 * seg(t, b(29.4), b(30.0)));
    kit::kicker(c, ctx, t, "ENTER, FROM BELOW", 1308.0, 232.0, 29.75, 32.3);
    let n = kit::Narr { x: kit::LEFT, y: 1410.0, size: 96.0, ink: palette::CREAM, until: 32.3 };
    kit::narrate(c, ctx, t, &[("The", 30.0), ("apex", 30.25)], &n, &kit::calm);
    let n = kit::Narr { y: 1534.0, size: 140.0, ink: palette::CHEESE, ..n };
    kit::narrate(c, ctx, t, &[("predator.", 30.5)], &n, &|_, i, age| {
        // bitten down: the word snaps shut from both ends
        let bite = spring::hit(age - 0.14 - 0.012 * (4.0 - (i as f32 - 4.0).abs()), 3.2, 8.0) * if age > 0.16 { 1.0 } else { 0.0 };
        Gx { sy: 1.0 - 0.3 * bite, sx: 1.0 + 0.12 * bite, dy: 14.0 * bite, ..Default::default() }
    });
}

/// The tongue that wipes the lens. It covers the whole frame half way through.
pub fn lick(c: &Canvas, t: f32) {
    let u = seg(t, b(cues::LICK), b(2.0 * cues::END - cues::LICK));
    if u <= 0.0 || u >= 1.0 { return; }
    let k = ease::in_out_quart(u) * 0.6 + u * 0.4;
    let x = 1120.0 - 2900.0 * k;
    c.save();
    c.rotate(-7.0 * (1.0 - k) + 4.0, Some(pt(540.0, 960.0)));
    let mut p = PathBuilder::new();
    // a round tip leads
    p.move_to((x + 440.0, -300.0));
    p.cubic_to((x + 330.0, 300.0), (x - 90.0, 420.0), (x - 90.0, 960.0));
    p.cubic_to((x - 90.0, 1500.0), (x + 330.0, 1620.0), (x + 440.0, 2220.0));
    p.line_to((x + 1480.0, 2220.0));
    p.cubic_to((x + 1880.0, 1500.0), (x + 1860.0, 320.0), (x + 1500.0, -300.0));
    p.close();
    let p = p.detach();
    c.draw_path(&p, &soft(alpha(palette::INK, 0.55), 40.0));
    c.draw_path(&p, &lin(pt(x, 0.0), pt(x + 1700.0, 1500.0), &[mix(palette::PINK, palette::CREAM, 0.3), palette::PINK, palette::PINK_DARK]));
    let mut mid = PathBuilder::new();
    mid.move_to((x + 140.0, 980.0));
    mid.quad_to((x + 800.0, 900.0), (x + 1700.0, 1010.0));
    c.draw_path(&mid.detach(), &stroke(alpha(palette::PINK_DARK, 0.75), 34.0));
    for i in 0..60 {
        let h = |k: f32| film::time::hash(i as f32 * 8.3 + k);
        c.draw_circle((x + 220.0 + h(1.0) * 1200.0, h(2.0) * 1900.0), 10.0 + 14.0 * h(3.0), &fill(alpha(palette::CREAM, 0.16)));
    }
    c.restore();
}

impl Scene for DogShot {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        world(c, t, ctx);
        lick(c, t);
    }
    fn motion(&self, t: f32) -> f32 {
        if (b(29.0)..b(cues::CHOMP) + 0.2).contains(&t) || t > b(cues::LICK) { 52.0 } else if t < b(29.0) { 24.0 } else { 6.0 }
    }
}
