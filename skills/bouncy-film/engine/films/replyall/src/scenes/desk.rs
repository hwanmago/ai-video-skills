//! The sender's desk: window, lamp, cup, plant and the screen with its invented mail page.
//! Three scenes look at this one room, so the camera can travel through it without a seam.
use super::art::{self, lerp};
use crate::palette as p;
use film::camera::Camera;
use film::engine::Ctx;
use film::theme::{alpha, fill, mix, stroke};
use film::{fx, spring};
use skia_safe::{Canvas, Color, PathBuilder, Point, Rect};

/// Where the two buttons are, in desk coordinates.
pub const REPLY: Rect = Rect { left: 586.0, top: 624.0, right: 856.0, bottom: 728.0 };
pub const REPLY_ALL: Rect = Rect { left: 890.0, top: 624.0, right: 1334.0, bottom: 728.0 };

/// What the screen shows.
pub struct Screen<'a> {
    /// letters of "Thanks!" typed so far
    pub typed: usize,
    pub typed_size: f32,
    /// seconds since the mail landed; below zero the inbox is still empty
    pub mail: f32,
    /// 0..1 each: the cursor is over the button, and it is pushed in
    pub hover: (f32, f32),
    pub press: (f32, f32),
    /// 0..1: the small button turns into a second "Reply all"
    pub twin: f32,
    pub badge: u32,
    pub subject: &'a [(&'a str, f32)],
    pub to: &'a str,
}

impl Default for Screen<'_> {
    fn default() -> Self {
        Screen { typed: 0, typed_size: 122.0, mail: 9.0, hover: (0.0, 0.0), press: (0.0, 0.0), twin: 0.0, badge: 1, subject: &[("Cake in the kitchen!", 0.0)], to: "To: Everyone (412)" }
    }
}

/// The painted wall behind the desk, filling the frame whatever the camera does.
pub fn wall(c: &Canvas, t: f32, color: Color, ring: Option<(Point, f32)>) {
    fx::ground(c, color, alpha(p::PLUM, 0.34), t, ring);
}

/// The room, under camera `cam`. `hit` is seconds since the last thing that shook the desk.
pub fn room(c: &Canvas, ctx: &Ctx, cam: &Camera, t: f32, hit: f32, screen: &Screen) {
    let jolt = |hz: f32, decay: f32| spring::kick(hit, hz, decay);
    // the far wall moves less than the desk
    c.save();
    cam.layer(c, 0.85);
    window(c, t);
    c.restore();
    c.save();
    cam.apply(c);
    // the desk: a top and its front, an island once the camera backs off
    let front = Rect::new(-160.0, 900.0, 2080.0, 1220.0);
    art::card(c, front, 60.0, mix(p::VIOLET, p::PLUM, 0.35), 9.0, 0.0);
    for i in 0..6 {
        let x = -60.0 + i as f32 * 360.0;
        c.draw_line((x, 990.0), (x + 150.0, 990.0), &stroke(alpha(p::LILAC, 0.45), 14.0));
    }
    art::card(c, Rect::new(-200.0, 876.0, 2120.0, 932.0), 24.0, mix(p::PEACH, p::PAPER, 0.35), 9.0, 0.0);
    lamp(c, t, jolt(2.1, 3.5));
    cup(c, t, Point::new(1640.0, 884.0 - 46.0 * jolt(2.6, 6.0).max(0.0)), 7.0 * jolt(2.3, 4.0));
    plant(c, t, jolt(1.7, 3.0));
    monitor(c, ctx, t, 16.0 * jolt(3.2, 6.0), screen);
    c.restore();
}

fn window(c: &Canvas, t: f32) {
    let r = Rect::from_xywh(40.0, 70.0, 360.0, 440.0);
    art::card(c, r.with_outset((22.0, 22.0)), 200.0, p::PAPER, 9.0, 20.0);
    c.save();
    c.clip_path(&art::round(r, 180.0), None, true);
    c.draw_rect(r, &fill(mix(p::MINT, p::PAPER, 0.45)));
    let sun = Point::new(150.0, 250.0 + (t * 0.6).sin() * 6.0);
    fx::burst(c, sun, 86.0, 122.0, 12, t * 0.3, p::BUTTER, 16.0);
    c.draw_circle(sun, 68.0, &fill(p::BUTTER));
    for (i, y) in [(0, 190.0f32), (1, 330.0)] {
        let x = 60.0 + (t * (22.0 + 9.0 * i as f32) + 190.0 * i as f32).rem_euclid(460.0) - 40.0;
        for (dx, rad) in [(-40.0f32, 30.0f32), (0.0, 44.0), (44.0, 28.0)] { c.draw_circle((x + dx, y + (44.0 - rad) * 0.7), rad, &fill(p::WHITE)); }
    }
    c.draw_oval(Rect::new(-60.0, 420.0, 320.0, 640.0), &fill(p::TEAL));
    c.draw_oval(Rect::new(180.0, 450.0, 560.0, 640.0), &fill(mix(p::TEAL, p::MINT, 0.5)));
    c.restore();
    c.draw_path(&art::round(r, 180.0), &stroke(p::INK, 9.0));
}

fn lamp(c: &Canvas, t: f32, jolt: f32) {
    let base = Point::new(232.0, 884.0);
    c.save();
    c.translate((base.x, base.y));
    let lean = 9.0 * jolt + 0.6 * (t * 1.9).sin();
    c.rotate(lean, None);
    let elbow = Point::new(-92.0, -200.0);
    let head = Point::new(38.0 + 30.0 * jolt, -318.0);
    for (a, b) in [(Point::new(0.0, -20.0), elbow), (elbow, head)] {
        c.draw_line(a, b, &stroke(p::INK, 34.0));
        c.draw_line(a, b, &stroke(p::VIOLET, 17.0));
    }
    art::card(c, Rect::new(-86.0, -34.0, 86.0, 0.0), 17.0, p::PLUM, 9.0, 0.0);
    c.draw_circle(elbow, 23.0, &fill(p::BUTTER));
    c.draw_circle(elbow, 23.0, &stroke(p::INK, 9.0));
    c.translate((head.x, head.y));
    c.rotate(24.0 + 16.0 * jolt, None);
    let mut light = PathBuilder::new();
    light.move_to((-66.0, 40.0));
    light.line_to((-160.0, 420.0));
    light.line_to((170.0, 420.0));
    light.line_to((70.0, 40.0));
    light.close();
    c.draw_path(&light.detach(), &fill(alpha(p::BUTTER, 0.20)));
    let mut shade = PathBuilder::new();
    shade.move_to((-44.0, -52.0));
    shade.cubic_to((20.0, -96.0), (80.0, -20.0), (96.0, 46.0));
    shade.quad_to((10.0, 74.0), (-92.0, 46.0));
    shade.cubic_to((-90.0, 0.0), (-70.0, -34.0), (-44.0, -52.0));
    shade.close();
    art::inked(c, &shade.detach(), p::CORAL, 9.0);
    c.restore();
}

pub fn cup(c: &Canvas, t: f32, foot: Point, tilt: f32) {
    c.save();
    c.translate((foot.x, foot.y));
    c.rotate(tilt, None);
    // steam: two ribbons climbing
    for (i, x) in [(0.0f32, -28.0f32), (1.0, 30.0)] {
        let mut s = PathBuilder::new();
        s.move_to((x, -170.0));
        let w = |k: f32| (t * 3.1 + i * 2.0 + k).sin() * 26.0;
        s.cubic_to((x + w(0.0), -210.0), (x + w(1.3), -250.0), (x + w(2.6), -300.0 - 20.0 * i));
        c.draw_path(&s.detach(), &stroke(alpha(p::WHITE, 0.85), 15.0));
    }
    c.draw_circle((88.0, -84.0), 42.0, &stroke(p::INK, 38.0));
    c.draw_circle((88.0, -84.0), 42.0, &stroke(p::MINT, 18.0));
    let mut body = PathBuilder::new();
    body.move_to((-88.0, -156.0));
    body.line_to((88.0, -156.0));
    body.line_to((74.0, -34.0));
    body.cubic_to((68.0, 6.0), (-68.0, 6.0), (-74.0, -34.0));
    body.close();
    art::inked(c, &body.detach(), p::MINT, 9.0);
    c.draw_oval(Rect::new(-88.0, -172.0, 88.0, -140.0), &fill(mix(p::PLUM, p::PEACH, 0.3)));
    c.draw_oval(Rect::new(-88.0, -172.0, 88.0, -140.0), &stroke(p::INK, 9.0));
    heart(c, Point::new(0.0, -74.0), 30.0, p::CORAL);
    c.restore();
}

pub fn heart(c: &Canvas, at: Point, s: f32, color: Color) {
    let mut h = PathBuilder::new();
    h.move_to((at.x, at.y + s * 0.8));
    h.cubic_to((at.x - s * 1.5, at.y - s * 0.3), (at.x - s * 0.6, at.y - s * 1.3), (at.x, at.y - s * 0.4));
    h.cubic_to((at.x + s * 0.6, at.y - s * 1.3), (at.x + s * 1.5, at.y - s * 0.3), (at.x, at.y + s * 0.8));
    h.close();
    art::inked(c, &h.detach(), color, s * 0.2);
}

fn plant(c: &Canvas, t: f32, jolt: f32) {
    let foot = Point::new(1832.0, 884.0);
    for (i, ang) in [-44.0f32, -16.0, 14.0, 40.0].iter().enumerate() {
        c.save();
        c.translate((foot.x, foot.y - 100.0));
        c.rotate(ang + 3.0 * (t * 1.7 + i as f32).sin() + 14.0 * jolt * (1.0 + i as f32 * 0.3), None);
        let len = 170.0 + 50.0 * ((i % 2) as f32);
        let mut l = PathBuilder::new();
        l.move_to((0.0, 0.0));
        l.cubic_to((-62.0, -len * 0.35), (-40.0, -len * 0.9), (0.0, -len));
        l.cubic_to((40.0, -len * 0.9), (62.0, -len * 0.35), (0.0, 0.0));
        art::inked(c, &l.detach(), if i % 2 == 0 { p::TEAL } else { mix(p::TEAL, p::MINT, 0.6) }, 8.0);
        c.draw_line((0.0, -14.0), (0.0, -len * 0.7), &stroke(alpha(p::INK, 0.4), 6.0));
        c.restore();
    }
    let mut pot = PathBuilder::new();
    pot.move_to((foot.x - 76.0, foot.y - 120.0));
    pot.line_to((foot.x + 76.0, foot.y - 120.0));
    pot.line_to((foot.x + 52.0, foot.y));
    pot.line_to((foot.x - 52.0, foot.y));
    pot.close();
    art::inked(c, &pot.detach(), p::PEACH, 9.0);
}

fn monitor(c: &Canvas, ctx: &Ctx, t: f32, shake: f32, s: &Screen) {
    c.save();
    c.translate((0.0, shake));
    art::card(c, Rect::new(892.0, 780.0, 1028.0, 872.0), 12.0, p::VIOLET, 9.0, 0.0);
    art::card(c, Rect::new(770.0, 852.0, 1150.0, 890.0), 19.0, p::VIOLET, 9.0, 0.0);
    art::card(c, Rect::new(470.0, 48.0, 1450.0, 794.0), 54.0, p::PLUM, 10.0, 34.0);
    let glass = Rect::new(500.0, 78.0, 1420.0, 764.0);
    art::card(c, glass, 30.0, p::WHITE, 7.0, 0.0);
    c.save();
    c.clip_path(&art::round(glass, 30.0), None, true);
    // the header: an invented mail page, only "Inbox" and a count
    c.draw_rect(Rect::new(500.0, 78.0, 1420.0, 168.0), &fill(p::LILAC_PALE));
    c.draw_line((500.0, 168.0), (1420.0, 168.0), &stroke(p::INK, 6.0));
    for (i, col) in [p::CORAL, p::BUTTER, p::MINT].iter().enumerate() {
        c.draw_circle((540.0 + i as f32 * 38.0, 123.0), 12.0, &fill(*col));
        c.draw_circle((540.0 + i as f32 * 38.0, 123.0), 12.0, &stroke(p::INK, 4.0));
    }
    ctx.fonts.black(44.0, "Inbox").draw_mid(c, 960.0, 139.0, &fill(p::INK));
    if s.mail >= 0.0 && s.badge > 0 {
        let k = 1.0 + 0.35 * spring::hit(s.mail, 3.0, 6.0);
        let count = if s.badge >= 1000 { format!("{},{:03}", s.badge / 1000, s.badge % 1000) } else { s.badge.to_string() };
        art::pill(c, ctx, Point::new(1330.0, 123.0), 36.0, &count, p::CORAL, p::WHITE, k, 0.0);
    }
    if s.mail < 0.0 {
        let bob = (t * 2.4).sin() * 7.0;
        let sun = Point::new(960.0, 330.0 + bob);
        fx::burst(c, sun, 74.0, 104.0, 10, t * 0.4, p::BUTTER, 13.0);
        c.draw_circle(sun, 56.0, &fill(p::BUTTER));
        c.draw_circle(sun, 56.0, &stroke(p::INK, 7.0));
        for x in [-20.0f32, 20.0] {
            let mut e = PathBuilder::new();
            e.move_to((sun.x + x - 11.0, sun.y - 6.0));
            e.quad_to((sun.x + x, sun.y + 8.0), (sun.x + x + 11.0, sun.y - 6.0));
            c.draw_path(&e.detach(), &stroke(p::INK, 6.0));
        }
        c.draw_arc(Rect::from_xywh(sun.x - 14.0, sun.y + 6.0, 28.0, 22.0), 10.0, 160.0, false, &stroke(p::INK, 6.0));
        ctx.fonts.black(110.0, "All quiet.").draw_mid(c, 960.0, 566.0, &fill(p::INK));
    } else {
        message(c, ctx, t, s);
    }
    c.restore();
    c.draw_path(&art::round(glass, 30.0), &stroke(p::INK, 7.0));
    c.restore();
}

fn message(c: &Canvas, ctx: &Ctx, t: f32, s: &Screen) {
    let land = spring::Spring::settle(0.5, 0.55).step(s.mail);
    c.save();
    c.translate((0.0, -110.0 * (1.0 - land)));
    // who it went to: a huddle of faces
    for (i, col) in [p::PEACH, p::MINT, p::LILAC, p::BUTTER, p::CORAL].iter().enumerate() {
        let at = Point::new(590.0 + i as f32 * 34.0, 214.0 + 3.0 * (t * 4.0 + i as f32).sin());
        c.draw_circle(at, 26.0, &fill(*col));
        c.draw_circle(at, 26.0, &stroke(p::INK, 5.0));
        for x in [-8.0f32, 8.0] { c.draw_circle((at.x + x, at.y - 3.0), 3.5, &fill(p::INK)); }
    }
    ctx.fonts.bold(40.0, s.to).draw(c, 770.0, 228.0, &fill(p::PLUM));
    for &(line, y) in s.subject {
        let text = ctx.fonts.black(74.0, line);
        let y = if y == 0.0 { 318.0 } else { y };
        text.draw_mid(c, 960.0, y, &fill(p::INK));
    }
    c.restore();
    let open = spring::Spring::settle(0.58, 0.5).step(s.mail - 0.2);
    if open < 0.02 { return; }
    c.save();
    c.translate((960.0, 678.0));
    c.scale((open, open));
    c.translate((-960.0, -678.0));
    art::card(c, Rect::new(586.0, 362.0, 1334.0, 590.0), 34.0, mix(p::PAPER, p::WHITE, 0.4), 7.0, 0.0);
    let word = "Thanks!";
    if s.typed > 0 || (t * 1.9).fract() < 0.6 {
        let line = ctx.fonts.black(s.typed_size, &word[..s.typed.min(word.len())]);
        let full = ctx.fonts.black(s.typed_size, word);
        let x = 960.0 - full.width / 2.0;
        let y = 476.0 + s.typed_size * 0.36;
        line.draw(c, x, y, &fill(p::INK));
        let cx = if s.typed == 0 { 960.0 } else { x + line.width + 14.0 };
        if (t * 1.9).fract() < 0.6 || (1..word.len()).contains(&s.typed) {
            c.draw_line((cx, y - s.typed_size * 0.74), (cx, y + s.typed_size * 0.1), &stroke(p::CORAL, 8.0));
        }
    }
    let twin = s.twin;
    let small = if twin > 0.5 { "Reply all" } else { "Reply" };
    // flipping over to its new label
    let flip = (1.0 - 2.0 * twin).abs().max(0.04);
    button(c, ctx, REPLY, small, if twin > 0.5 { p::CORAL } else { p::MINT }, s.hover.0, s.press.0, flip);
    button(c, ctx, REPLY_ALL, "Reply all", p::CORAL, s.hover.1, s.press.1, 1.0);
    c.restore();
}

#[allow(clippy::too_many_arguments)]
fn button(c: &Canvas, ctx: &Ctx, r: Rect, label: &str, color: Color, hover: f32, press: f32, flip: f32) {
    c.save();
    c.translate((r.center_x(), r.center_y()));
    let grow = 1.0 + 0.07 * hover - 0.05 * press;
    c.scale((grow, grow * flip));
    let body = Rect::from_xywh(-r.width() / 2.0, -r.height() / 2.0, r.width(), r.height());
    art::card(c, body.with_offset((0.0, 14.0)), 52.0, mix(color, p::INK, 0.45), 7.0, 0.0);
    let top = body.with_offset((0.0, 12.0 * press));
    art::card(c, top, 52.0, mix(color, p::WHITE, lerp(0.10, 0.30, hover)), 7.0, 0.0);
    let ink = if color == p::CORAL { p::WHITE } else { p::INK };
    ctx.fonts.black(58.0, label).draw_mid(c, 0.0, 20.0 + 12.0 * press, &fill(ink));
    c.restore();
}
