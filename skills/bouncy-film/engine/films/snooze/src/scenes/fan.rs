//! Beats 8-16. First reading: your biggest fan. "light" lifts the whole line off the page,
//! the strand tears and it floats away. A rewind, then the sleeper pulls the blanket over
//! the lens.
use crate::palette;
use super::{art, kit, Scene};
use film::camera::Camera;
use crate::cues;
use film::engine::Ctx;
use film::soft::Soft;
use film::text::Gx;
use film::time::{b, seg};
use film::{ball, ease, fx, glass, goo, spring, theme};
use skia_safe::{Canvas, PathBuilder, Point, Rect};

pub struct Fan;

/// Replay time: runs forward from `start`, then spools back fast from `rewind`.
pub fn tape(t: f32, start: f32, rewind: f32) -> f32 {
    if t < rewind { t - start } else { (rewind - start) - (t - rewind) * 7.0 }
}

/// The rewind overlay: scan lines and two arrows.
pub fn rewinding(c: &Canvas, t: f32, rewind: f32) {
    let u = t - rewind;
    if u < 0.0 { return; }
    c.save();
    c.clip_rrect(skia_safe::RRect::new_rect_xy(kit::CARD, 56.0, 56.0), None, true);
    for i in 0..9 {
        let y = kit::CARD.top + ((i as f32 * 83.0 - u * 1900.0).rem_euclid(640.0));
        c.draw_rect(Rect::from_xywh(kit::CARD.left, y, kit::WIDTH, 14.0 + (i % 3) as f32 * 10.0), &theme::fill(theme::alpha(palette::CREAM, 0.55)));
    }
    c.restore();
    let k = spring::Spring::settle(0.52, 0.28).step(u);
    let mid = kit::CARD.center();
    c.save();
    c.translate((mid.x, mid.y));
    c.scale((k, k));
    glass::pane(c, Rect::from_xywh(-150.0, -90.0, 300.0, 180.0), 90.0, theme::alpha(palette::INK, 0.6), 1.0);
    for (i, x) in [-50.0f32, 45.0].into_iter().enumerate() {
        let x = x - 14.0 * film::time::beat_pulse(t - 0.08 * i as f32);
        let mut a = PathBuilder::new();
        a.move_to((x - 45.0, 0.0));
        a.line_to((x + 40.0, -48.0));
        a.line_to((x + 40.0, 48.0));
        a.close();
        c.draw_path(&a.detach(), &theme::fill(palette::CREAM));
    }
    c.restore();
}

/// How high the balloon has climbed `u` seconds after it filled.
fn climb(u: f32) -> f32 { 200.0 * ease::out_back(u / 0.5, 1.4) + 150.0 * u + 330.0 * u * u }

impl Scene for Fan {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let start = b(cues::FAN);
        let age = t - start;
        let rewind = b(cues::REWIND_A);
        let lift = t - b(cues::FLOAT);
        let land = t - b(cues::FAN_PERIOD);
        let slap = start + 0.15 + art::SLAP;
        fx::ground(c, palette::TANGERINE, theme::alpha(palette::BUTTER, 0.75), t, Some((Point::new(540.0, 1220.0), land)));
        let mut cam = Camera::default().drift(t, 3.0, 1.0).shaken(t, slap, 20.0).shaken(t, b(cues::FAN_PERIOD), 14.0);
        // lean in on the slap, then look up after the balloon
        cam.zoom *= 1.0 + 0.07 * spring::Spring::settle(0.6, 0.9).step(t - slap) - 0.07 * ease::smooth(seg(t, b(cues::FLOAT), b(cues::FAN_PERIOD)));
        cam.y -= 90.0 * ease::smooth(seg(lift, 0.1, 0.9)) * (1.0 - ease::smooth(seg(t, b(14.0), rewind)));
        c.save();
        cam.layer(c, 0.35);
        fx::rays(c, Point::new(820.0, 520.0), 16, t * 0.14 + 0.12 * spring::kick(t - slap, 1.4, 3.0), theme::alpha(palette::BUTTER, 0.13));
        fx::motes(c, t, 10, 130.0, theme::alpha(palette::CREAM, 0.3), 26.0);
        c.restore();

        c.save();
        cam.apply(c);
        // the balloon passes behind the header and bumps it
        kit::header(c, ctx, t, lift - 0.95);
        c.save();
        let enter = spring::Spring::settle(0.62, 0.8).act(age - 0.05, 0.03);
        c.translate((0.0, 900.0 * (1.0 - enter)));
        c.rotate(7.0 * (1.0 - enter) - 0.6 * (t * 1.9).sin(), Some(Point::new(540.0, 700.0)));
        let u = tape(t, start + 0.15, rewind);
        kit::replay(c, ctx, t, u, 0.0, 1.0 + 0.1 * spring::Spring::settle(0.5, 0.7).step(t - slap), Point::new(700.0, 260.0), |c| {
            // to a fan it is all gold
            let s = u - art::SLAP;
            if s > 0.0 && t < rewind {
                for (i, (x, y, r)) in [(640.0, 90.0, 34.0), (905.0, 110.0, 46.0), (880.0, 260.0, 24.0), (660.0, 210.0, 22.0)].into_iter().enumerate() {
                    let k = spring::Spring::settle(0.3, 0.5 + 0.1 * i as f32).step(s - i as f32 * 0.07);
                    let tw = 1.0 + 0.18 * (t * 9.0 + i as f32 * 2.0).sin();
                    art::star(c, Point::new(x, y), r * k * tw, palette::BUTTER);
                }
            }
        });
        rewinding(c, t, rewind);
        c.restore();

        // the words leave with the tape, faster than they came
        let out = ease::in_back(seg(t, rewind, rewind + 0.28), 1.4);
        c.save();
        c.translate((-1300.0 * out, 0.0));
        let come = t - b(8.8);
        if come > 0.0 {
            let k = spring::Spring::settle(0.4, 0.55).step(come);
            let torn = lift - 0.55;
            // the word drags the bubble up with it until the strand gives way
            let drag = ease::out_cubic(lift / 0.55) * if torn < 0.0 { 1.0 } else { 0.0 };
            let snap = if torn >= 0.0 { spring::kick(torn, 2.7, 4.5) } else { 0.0 };
            let under = if land >= 0.0 { spring::kick(land, 2.3, 4.0) } else { 0.0 };
            let body = Soft {
                lift: 18.0 * drag - 12.0 * snap,
                sag: 70.0 * under + 20.0 * spring::kick(come, 2.0, 4.0),
                bulge: 18.0 * spring::kick(come - 0.05, 2.5, 5.0) - 26.0 * drag,
                lean: 22.0 * drag * (lift * 3.0).sin() + 12.0 * snap,
                ..Soft::new(Rect::new(64.0, 1056.0 - 46.0 * drag, 1016.0, 1396.0 - 16.0 * drag), 66.0)
            };
            c.save();
            c.translate((230.0, 1396.0));
            c.scale((0.25 + 0.75 * k, 0.25 + 0.75 * k));
            c.translate((-230.0, -1396.0));
            kit::bubble(c, &body, palette::CREAM, Some(Point::new(188.0, 1462.0)));
            let s = kit::Say { size: 150.0, center: Point::new(540.0, 1222.0), leading: 146.0, ink: palette::INK, mark: palette::BUTTER, mark_ink: palette::INK, arrive: kit::Arrive::Rise };
            let laid = kit::layout(ctx, &[&[("What", 9.0), ("a", 9.5), ("light", 10.0)], &[("touch", 11.0)]], &s);
            for (w, p) in &laid {
                if w.0 == "light" && lift >= 0.0 { continue; }
                let marked = (w.0 == "touch" && t >= b(w.1) && t < b(w.1) + 0.7) || (w.0 != "touch" && t >= b(w.1) && t < b(w.1) + 0.22);
                // the rest of the line is pulled up after it, the nearest word most
                let pull = match w.0 { "a" => 46.0, "What" => 26.0, _ => 0.0 } * drag - 30.0 * snap;
                let q = kit::Placed { baseline: p.baseline - pull, rect: p.rect.with_offset((0.0, -pull)), ..*p };
                let tipped = -5.0 * drag * if w.0 == "touch" { 0.3 } else { 1.0 };
                c.save();
                c.rotate(tipped, Some(q.rect.center()));
                kit::word(c, ctx, t, w.0, &q, &s, marked, b(w.1), |i, mut g| {
                    if w.0 == "touch" && land >= 0.0 { g.dy += 36.0 * spring::kick(land - 0.035 * (4 - i.min(4)) as f32, 2.3, 4.0); }
                    g
                });
                c.restore();
            }
            let touch = laid[3].1;
            let r = 34.0;
            let at = Point::new(touch.rect.right + r + 12.0, touch.baseline - r);
            if let Some(mut ball) = ball::drop_in(t, b(cues::FAN_PERIOD), Point::new(1200.0, at.y - 170.0), at, r) {
                ball.y += 36.0 * under;
                ball::draw(c, ball);
            }
            c.restore();
            if lift >= 0.0 { balloon(c, ctx, &laid[2].1, lift, body.rect.top - body.lift * 0.75); }
        }
        c.restore();
        kit::speaker(c, ctx, t, Point::new(178.0, 1484.0), art::Mood::Fan, start + 0.12, kit::talking(t, 9.0, 11.0), "MO, YOUR #1 FAN", palette::BUTTER, palette::INK);
        c.restore();
        kit::blanket(c, t, 0.5 * seg(t, b(15.3), b(cues::HATER)));
    }
    fn motion(&self, t: f32) -> f32 {
        let age = t - b(cues::FAN);
        if t > b(cues::REWIND_A) { 56.0 } else if age < 0.6 || (t - b(cues::FAN_PERIOD)).abs() < 0.3 || age < 1.3 { 36.0 } else { 9.0 }
    }
    fn enter(&self) -> super::Enter { super::Enter::Whip }
}

/// "light" is light: a balloon inflates behind it and carries it off the line, still tied to
/// the bubble by a strand of it until that tears.
fn balloon(c: &Canvas, ctx: &Ctx, slot: &kit::Placed, u: f32, roof: f32) {
    let mid = slot.rect.center();
    let sway = (u * 3.4).sin() * 40.0 * (u * 1.6).min(1.0);
    let at = Point::new(mid.x + sway - 60.0 * u, mid.y - climb(u));
    let k = spring::Spring::settle(0.28, 0.8).step(u);
    let (rx, ry) = (slot.rect.width() * 0.5 + 38.0, slot.size * 0.62);
    let foot = Point::new(at.x, at.y + ry * k);
    let mut segs = vec![];
    let torn = u - 0.55;
    if torn < 0.0 {
        let waist = 22.0 * (1.0 - u / 0.55) - 2.0;
        goo::strand(&mut segs, foot, Point::new(mid.x, roof + 10.0), 30.0, waist.max(3.0), 0.0);
    }
    goo::draw(c, &segs, palette::CREAM, 26.0);
    let mut string = PathBuilder::new();
    string.move_to(foot);
    string.cubic_to((at.x - 40.0 - sway, at.y + ry + 60.0), (at.x + 34.0 - sway, at.y + ry + 100.0), (at.x - 10.0 - sway * 1.4, at.y + ry + 160.0));
    c.draw_path(&string.detach(), &theme::stroke(palette::INK, 6.0));
    c.save();
    c.translate(at);
    c.rotate((u * 3.4).cos() * 9.0 * (u * 3.0).min(1.0), None);
    // the balloon fills behind the word; the word itself never shrinks
    c.save();
    c.scale((k, k * (1.0 + 0.1 * spring::kick(u, 2.0, 3.0))));
    let skin = Rect::new(-rx, -ry, rx, ry);
    c.draw_oval(skin, &theme::fill(palette::BUTTER));
    c.draw_oval(skin, &theme::stroke(palette::INK, 8.0));
    c.draw_oval(Rect::from_xywh(-rx * 0.68, -ry * 0.72, rx * 0.34, ry * 0.22), &theme::fill(palette::CREAM));
    c.restore();
    let line = ctx.fonts.black(slot.size * (1.0 - 0.08 * k.min(1.0)), "light");
    line.draw_with(c, -line.width * 0.5, slot.size * 0.32, &theme::fill(palette::INK), |g| Gx { dy: (u * 6.0 - g.i as f32 * 0.9).sin() * 9.0, ..Default::default() });
    c.restore();
}
