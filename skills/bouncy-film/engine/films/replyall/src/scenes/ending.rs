//! Beats 31-38. The desk is buried. IT reports a fix: both buttons now say "Reply all".
//! One more tiny "Thanks!".
use super::art::{self, lerp, Mood};
use super::desk::{self, Screen, REPLY, REPLY_ALL};
use super::{wave, Scene};
use crate::{cues, palette as p};
use film::camera::Camera;
use film::engine::Ctx;
use film::time::{b, hash, seg};
use film::{ease, spring};
use skia_safe::{Canvas, Point};

pub struct Ending;

/// What is left lying about, lowest at the middle so the screen can be seen.
fn heap(c: &Canvas, t: f32, rumble: f32) {
    for i in 0..190 {
        let h = |k: f32| hash(i as f32 * 6.7 + k);
        let x = h(1.0) * 2140.0 - 110.0;
        let edge = ((x - 960.0).abs() / 960.0).min(1.0);
        let high = 110.0 + 330.0 * edge.powi(3);
        let y = 1110.0 - high * h(2.0) * h(2.0).sqrt();
        c.save();
        let jump = rumble * 40.0 * ((t * 23.0 + h(5.0) * 9.0).sin().max(0.0)) * (0.4 + h(6.0));
        c.translate((x, y - jump));
        c.rotate((h(3.0) - 0.5) * 66.0 + rumble * 9.0 * (t * 31.0 + i as f32).sin(), None);
        art::envelope(c, 150.0 + 60.0 * h(4.0), 0.0, if i % 11 == 3 { 0.85 } else { 0.0 }, match i % 8 { 2 => p::PEACH, 5 => p::MINT, _ => p::PAPER });
        c.restore();
    }
}

fn pointer(t: f32) -> (Point, f32) {
    let pit = Point::new(1500.0, 1000.0);
    let rest = Point::new(1500.0, 690.0);
    let bad = Point::new(REPLY_ALL.center_x() + 130.0, REPLY_ALL.center_y() + 10.0);
    let look = Point::new(REPLY.center_x() + 80.0, REPLY.center_y() + 24.0);
    // pops out of the heap, then thinks it over
    let up = spring::Spring::settle(0.34, 0.6).step(t - b(cues::ENDING + 0.7));
    let go = ease::in_out_quart(seg(t, b(cues::THANKS_AGAIN - 0.2), b(cues::THANKS_AGAIN + 0.6)));
    let left = ease::in_out_quart(seg(t, b(35.1), b(35.45)));
    let right = ease::in_out_quart(seg(t, b(35.55), b(35.9)));
    let home = Point::new(lerp(pit.x, rest.x, up), lerp(pit.y, rest.y, up));
    let mut at = Point::new(lerp(home.x, 1180.0, go), lerp(home.y, 600.0, go));
    at = Point::new(lerp(lerp(at.x, look.x, left), bad.x, right), lerp(lerp(at.y, look.y, left), bad.y, right));
    let hit = t - b(cues::CLICK_AGAIN);
    (at, if hit >= 0.0 { 0.24 * spring::hit(hit, 3.6, 9.0) } else { 0.0 })
}

fn camera(t: f32) -> Camera {
    let calm = ease::smooth(seg(t, b(cues::ENDING), b(cues::FIXED)));
    let read = spring::Spring::settle(0.7, 0.9).step(t - b(cues::FIXED));
    let close = spring::Spring::settle(0.68, 0.8).step(t - b(cues::THANKS_AGAIN - 0.2));
    let out = ease::in_out_quart(seg(t, b(cues::CLICK_AGAIN + 0.5), b(cues::CLICK_AGAIN + 1.7)));
    let creep = seg(t, b(cues::FIXED), b(cues::END_BEAT));
    let zoom = lerp(lerp(lerp(lerp(1.08, 1.0, calm), 1.3, read), 1.52, close), 0.94, out) * (1.0 + 0.04 * creep);
    let x = lerp(lerp(960.0, 975.0, close), 960.0, out);
    let y = lerp(lerp(lerp(540.0, 436.0, read), 512.0, close), 540.0, out);
    Camera::at(x, y, zoom).drift(t, 5.0, 0.6).shaken(t, b(cues::CLICK_AGAIN), 22.0).shaken(t, b(cues::CLICK_AGAIN + 1.2), 12.0)
}

impl Scene for Ending {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let age = t - b(cues::ENDING);
        let hit = t - b(cues::CLICK_AGAIN);
        desk::wall(c, t, p::LILAC, Some((Point::new(1100.0, 700.0), hit)));
        let cam = camera(t);
        let fixed = t >= b(cues::FIXED);
        let typed = if t < b(cues::THANKS_AGAIN) { 0 } else { (((t - b(cues::THANKS_AGAIN)) / b(0.125)) as usize + 1).min(7) };
        let subject: &[(&str, f32)] = &[("We fixed the buttons.", 318.0)];
        let swap = seg(t, b(34.25), b(34.25) + 0.22);
        let over = ease::smooth(seg(t, b(35.2), b(35.45))) * (1.0 - seg(t, b(35.6), b(35.8)));
        let onto = ease::smooth(seg(t, b(35.75), b(35.95))) * (1.0 - seg(t, b(cues::CLICK_AGAIN), b(cues::CLICK_AGAIN) + 0.1));
        let held = if hit >= 0.0 { 1.0 - 0.6 * ease::out_cubic(hit / 0.3) } else { 0.0 };
        let screen = Screen {
            mail: if fixed { t - b(cues::FIXED) } else { -1.0 },
            typed,
            // the second one really is tiny
            typed_size: 70.0,
            twin: swap,
            hover: (over, onto),
            press: (0.0, held),
            badge: art::landed(t) as u32 * 17,
            subject,
            to: "IT, to Everyone (412)",
        };
        let jolt = if hit >= 0.0 { hit } else { age - 0.2 };
        desk::room(c, ctx, &cam, t, jolt, &screen);
        let rumble = ease::in_quad(seg(t, b(cues::CLICK_AGAIN + 0.6), b(cues::END_BEAT)));
        c.save();
        cam.apply(c);
        let (at, squash) = pointer(t);
        art::smack_marks(c, at, hit, 66.0);
        let buried = t < b(cues::THANKS_AGAIN);
        let mood = if hit > b(0.9) { Mood::Wide } else if hit >= 0.0 { Mood::Happy } else if age < b(1.6) { Mood::Dizzy } else if t > b(35.1) { Mood::Sweat } else { Mood::Calm };
        if buried { art::cursor(c, t, at, lerp(1.1, 0.9, ease::smooth(seg(t, b(33.0), b(34.5)))), -8.0 + 14.0 * spring::kick(age - b(0.7), 3.0, 4.0), squash, mood); }
        c.restore();
        c.save();
        cam.layer(c, 1.22);
        heap(c, t, rumble);
        c.restore();
        if !buried {
            c.save();
            cam.apply(c);
            art::cursor(c, t, at, lerp(0.9, 0.62, ease::smooth(seg(t, b(34.5), b(35.2)))), -4.0, squash, mood);
            c.restore();
        }
        // away it goes, and the answers are already coming
        let fly = seg(t, b(cues::CLICK_AGAIN + 0.5), b(cues::CLICK_AGAIN + 1.3));
        if fly > 0.0 && fly < 1.0 {
            let k = ease::in_back(fly, 1.3);
            c.save();
            c.translate((lerp(1150.0, 2300.0, k), lerp(720.0, 80.0, ease::out_quad(fly))));
            c.rotate(-18.0 - 20.0 * k, None);
            art::envelope(c, lerp(60.0, 300.0, ease::out_back(fly * 2.0, 2.0)), 16.0 * (t * 26.0).sin(), 0.0, p::PAPER);
            c.restore();
        }
        for i in 0..34 {
            let h = |k: f32| hash(i as f32 * 12.9 + k);
            let go = b(cues::CLICK_AGAIN + 1.2) + b(1.0) * h(1.0) * h(1.0).sqrt();
            let u = t - go;
            if u < 0.0 { continue; }
            c.save();
            c.translate((h(2.0) * 1920.0 + 40.0 * (u * 8.0 + h(3.0) * 9.0).sin(), -120.0 + 900.0 * u + 700.0 * u * u));
            c.rotate((h(4.0) - 0.5) * 300.0 * u, None);
            art::envelope(c, 150.0 + 90.0 * h(5.0), 10.0 * (u * 19.0).sin(), 0.0, p::PAPER);
            c.restore();
        }
        // the wave slides off the glass
        let off = ease::in_quad(seg(age, 0.0, 0.42));
        if off < 1.0 { wave::curtain(c, t, 1200.0 * off); }
    }
    fn motion(&self, t: f32) -> f32 {
        let (a, h) = (t - b(cues::ENDING), t - b(cues::CLICK_AGAIN));
        if a < 0.5 || h > 0.3 { 40.0 } else { 6.0 }
    }
}
