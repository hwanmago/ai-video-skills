//! Beats 33-39. The opening again, only now the box holds one olive. A hand comes down.
use super::kit::{self, oval, pt, soft};
use super::{dog, dusk, hand, slice, Scene};
use crate::{cues, palette};
use film::camera::Camera;
use film::engine::Ctx;
use film::text::Gx;
use film::theme::{alpha, fill};
use film::time::{b, seg};
use film::{ease, spring};
use skia_safe::{Canvas, PathBuilder, Rect};

pub struct Ending;

impl Scene for Ending {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let back = ease::out_cubic(seg(t, b(cues::END), b(36.0)));
        let in_again = ease::smooth(seg(t, b(cues::AGAIN), b(cues::END_BEAT)));
        let cam = Camera::at(540.0, 990.0 - 70.0 * back + 40.0 * in_again, 1.46 - 0.36 * back + 0.2 * in_again).drift(t, 8.0, 1.8);
        dusk::habitat(c, t, cam, |c| {
            // what is left: a wedge of sauce, crumbs and a thread of cheese
            let mut wedge = PathBuilder::new();
            wedge.move_to((400.0, 1040.0));
            wedge.quad_to((540.0, 990.0), (690.0, 1046.0));
            wedge.quad_to((590.0, 1120.0), (532.0, 1210.0));
            wedge.quad_to((470.0, 1120.0), (400.0, 1040.0));
            c.draw_path(&wedge.detach(), &soft(alpha(palette::TOMATO_DARK, 0.45), 7.0));
            for (x, y, r) in [(420.0, 1070.0, 18.0), (650.0, 1090.0, 12.0), (600.0, 1180.0, 15.0), (470.0, 1190.0, 9.0), (690.0, 1150.0, 10.0)] {
                oval(c, x, y, r, r * 0.6, &fill(palette::CHEESE));
            }
            slice::strand(c, pt(420.0, 1074.0), pt(520.0, 1120.0), 16.0, 20.0, 0.0);
            let woke = t - b(36.25);
            let gulp = spring::kick(t - b(38.0), 2.2, 4.0);
            let hop = spring::kick(woke, 1.8, 5.0).max(0.0);
            let at = pt(548.0, 1100.0 - 26.0 * hop);
            c.save();
            c.translate(at);
            c.scale((1.0 + 0.1 * gulp, 1.0 - 0.14 * gulp));
            slice::olive(c, 0.0, 0.0, 58.0);
            let open = if woke < 0.0 { 0.0 } else { ease::out_back(woke / 0.22, 2.0) };
            let up = seg(t, b(cues::AGAIN) + 0.1, b(cues::AGAIN) + 0.25);
            slice::eyes(c, pt(0.0, -28.0), 21.0, open, (0.4 * up, -0.9 * up), 1.0);
            c.restore();
            // the same kind of hand, the same intentions
            let come = spring::Spring::settle(0.66, 0.85).act(t - b(cues::AGAIN), 0.06);
            let halt = spring::Spring::settle(0.38, 0.4).step(t - b(38.0));
            if t > b(cues::AGAIN) - 0.1 {
                let tip = pt(1340.0 - 752.0 * come + 30.0 * halt, 40.0 + 1005.0 * come - 45.0 * halt);
                hand::draw(c, hand::B, tip, 40.0, 0.72, 0.75 - 0.3 * halt, t * if halt > 0.3 { 15.0 } else { 3.0 }, false);
            }
        });
        kit::scrim(c, 1180.0, 1.0);
        kit::kicker(c, ctx, t, "FIELD NOTE 02 · NIGHT", 1300.0, 236.0, 33.75, 99.0);
        let n = kit::Narr { x: kit::LEFT, y: 1402.0, size: 84.0, ink: palette::CREAM, until: 99.0 };
        kit::narrate(c, ctx, t, &[("Here", 33.75), ("we", 34.0), ("see", 34.25)], &n, &kit::calm);
        let n = kit::Narr { y: 1520.0, size: 118.0, ..n };
        kit::narrate(c, ctx, t, &[("the", 34.5), ("last", 35.0), ("olive.", 35.5)], &n, &|w, i, age| {
            // the "o" rolls in on its own, like an olive
            if w == 2 && i == 0 {
                let k = spring::Spring::settle(0.52, 0.75).step(age);
                return Gx { dx: 260.0 * (1.0 - k), rot: 540.0 * (1.0 - k), ..Default::default() };
            }
            Gx::default()
        });
        dog::lick(c, t);
        let dark = seg(t, b(cues::END_BEAT) - 0.12, b(cues::END_BEAT));
        if dark > 0.0 { c.draw_rect(Rect::from_wh(1080.0, 1920.0), &fill(alpha(palette::INK, dark))); }
    }
    fn motion(&self, t: f32) -> f32 {
        if t < b(33.7) { 52.0 } else if t > b(cues::AGAIN) && t < b(38.3) { 26.0 } else { 4.0 }
    }
}
