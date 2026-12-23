//! Beats 27-35. Third reading, seen through the ring: a life coach. "LONGER" gets longer,
//! shoves the bubble and the card out of its way, and the morning runs out.
use crate::palette;
use super::{art, fan, hater, kit, Scene};
use film::camera::Camera;
use crate::cues;
use film::engine::Ctx;
use film::soft::Soft;
use film::text::{Gx, Weight};
use crate::cues::B;
use film::time::{b, seg};
use film::{ease, fx, glass, spring, theme};
use skia_safe::{Canvas, PathBuilder, Point, Rect};

pub struct Coach;

/// Minutes slept past 7:00 once he has had his way: 11:47.
pub const OVERSLEPT: f32 = 287.0;

impl Scene for Coach {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let start = b(cues::COACH);
        let oh_no = t - b(cues::OH_NO);
        let stretch = t - b(cues::STRETCH);
        let shove = spring::Spring::settle(0.46, 0.6).step(stretch - 0.04) - spring::Spring::settle(0.58, 0.45).step(oh_no);
        fx::ground(c, palette::PINE, theme::alpha(palette::MINT, 0.42), t, Some((Point::new(540.0, 1220.0), oh_no)));
        let mut cam = Camera::default().drift(t, 5.0, 1.0).shaken(t, b(cues::OH_NO), 34.0);
        // pull back to make room for the long word, then slam in on the bad news
        cam.zoom *= 1.04 - 0.09 * shove.max(0.0) + 0.025 * spring::Spring::settle(0.5, 0.5).step(oh_no);
        c.save();
        cam.layer(c, 0.4);
        // lane lines running past, faster as the time does
        fx::stripes(c, -18.0, 260.0, t * 48.0 + 900.0 * ease::in_quad(seg(t, b(cues::STRETCH), b(cues::OH_NO))), theme::alpha(palette::MINT, 0.05));
        c.restore();

        c.save();
        cam.apply(c);
        kit::header(c, ctx, t, stretch - 0.35);

        // one value per output frame, or the blur smears two sets of digits together
        let whole = (t * 60.0 + 0.01).floor() / 60.0;
        let minutes = OVERSLEPT * ease::smooth(seg(whole, b(cues::STRETCH), b(cues::OH_NO) - 0.1));
        c.save();
        // the card is squeezed up and tipped by the word below it
        c.translate((-60.0 * shove, 400.0 + 90.0 * shove));
        c.rotate(-7.0 * shove - 1.4 + 0.5 * (t * 2.0).sin(), Some(Point::new(64.0, 390.0)));
        c.translate((540.0, 700.0));
        c.scale((1.0 - 0.1 * shove, 1.0 - 0.16 * shove));
        c.translate((-540.0, -700.0));
        kit::replay(c, ctx, t, fan::tape(t, start + 0.15, 1e9), minutes, 1.0, Point::new(476.0, 310.0), |c| {
            // telestrator: the arc of a perfect slap, drawn like a machine
            let d = ease::in_out_quart(seg(t, b(28.0), b(28.8)));
            if d > 0.0 && stretch < 0.0 {
                let mut arc = PathBuilder::new();
                arc.move_to((420.0, 392.0));
                arc.quad_to((540.0, 20.0), (770.0, 170.0));
                let arc = arc.detach();
                let mut p = theme::stroke(palette::TANGERINE, 14.0);
                p.set_path_effect(skia_safe::PathEffect::dash(&[600.0 * d, 2000.0], 0.0));
                c.draw_path(&arc, &p);
                if d >= 1.0 {
                    let k = spring::Spring::settle(0.8, 0.24).step(t - b(28.8));
                    c.save();
                    c.translate((640.0, 120.0));
                    c.scale((k, k));
                    c.rotate(t * 40.0, None);
                    art::star(c, Point::new(0.0, 0.0), 92.0, palette::BUTTER);
                    c.rotate(-t * 40.0, None);
                    c.draw_circle((0.0, 0.0), 56.0, &theme::fill(palette::TANGERINE));
                    c.draw_circle((0.0, 0.0), 56.0, &theme::stroke(palette::INK, 8.0));
                    let mut tick = PathBuilder::new();
                    tick.move_to((-26.0, 0.0));
                    tick.line_to((-6.0, 22.0));
                    tick.line_to((30.0, -20.0));
                    c.draw_path(&tick.detach(), &theme::stroke(palette::CREAM, 15.0));
                    c.restore();
                }
            }
        });
        c.restore();
        // the time, running away in the space the card gave up
        if stretch >= 0.2 {
            let k = spring::Spring::settle(0.66, 0.3).step(stretch - 0.2) * (1.0 + 0.24 * spring::kick(oh_no, 1.7, 4.0));
            let total = 7 * 60 + minutes.round() as i32;
            let label = format!("{}:{:02}", total / 60, total % 60);
            c.save();
            c.translate((830.0, 322.0));
            c.scale((k, k));
            c.rotate(5.0 * (t * 3.1).sin() * (1.0 - seg(oh_no, 0.0, 0.1)), None);
            let r = Rect::from_xywh(-180.0, -72.0, 360.0, 144.0);
            glass::pane(c, r, 56.0, theme::alpha(palette::INK, 0.78), 1.0);
            let color = if oh_no >= 0.0 { palette::TANGERINE } else { palette::CREAM };
            ctx.fonts.black(108.0, &label).draw_mid(c, 0.0, 38.0, &theme::fill(color));
            c.restore();
        }

        let come = t - b(27.8);
        if come > 0.0 {
            let k = spring::Spring::settle(0.66, 0.4).step(come);
            let wobble = spring::kick(oh_no, 2.2, 3.6);
            let body = Soft {
                sag: 50.0 * wobble + 18.0 * spring::kick(stretch - 0.6, 2.4, 4.0),
                bulge: 10.0 * shove.max(0.0) - 16.0 * wobble,
                ..Soft::new(Rect::new(64.0 - 34.0 * shove, 1056.0 - 8.0 * shove, 1016.0 + 34.0 * shove, 1396.0 + 40.0 * shove), 66.0)
            };
            c.save();
            c.translate((-1100.0 * (1.0 - k), -626.0));
            kit::bubble(c, &body, palette::CREAM, None);
            let s = kit::Say { size: 150.0, center: Point::new(540.0, 1222.0), leading: 150.0, ink: palette::INK, mark: palette::BUTTER, mark_ink: palette::INK, arrive: kit::Arrive::Snap };
            if t < b(30.0) {
                let laid = kit::layout(ctx, &[&[("Great", 28.0), ("form.", 28.5)]], &s);
                for (w, p) in &laid {
                    let marked = t >= b(w.1) && t < b(w.1) + if w.0 == "form." { 0.5 } else { 0.22 };
                    kit::word(c, ctx, t, w.0, p, &s, marked, b(w.1), |i, mut g| {
                        // a coach's clap: the letters jump together on the beat
                        g.dy -= 26.0 * spring::kick(t - b(29.0) - 0.03 * i as f32, 2.6, 6.0).max(0.0);
                        g
                    });
                }
            } else if oh_no < 0.0 {
                let laid = kit::layout(ctx, &[&[("Now", 30.0), ("sleep", 30.5)]], &kit::Say { center: Point::new(540.0, 1148.0), size: 128.0, ..s });
                for (w, p) in &laid {
                    let marked = t >= b(w.1) && t < b(w.1) + 0.22;
                    kit::word(c, ctx, t, w.0, p, &s, marked, b(w.1), |_, mut g| {
                        g.dy -= 30.0 * shove.max(0.0);
                        g
                    });
                }
                if stretch > -0.12 { longer(c, ctx, stretch + 0.12); }
            } else {
                let style = kit::Say { size: 190.0, center: Point::new(540.0, 1228.0), arrive: kit::Arrive::Drop, ..s };
                let laid = kit::layout(ctx, &[&[("...oh", cues::OH_NO), ("no.", cues::OH_NO + 0.4)]], &style);
                for (w, p) in &laid {
                    kit::word(c, ctx, t, w.0, p, &style, false, b(w.1), |i, mut g| {
                        g.rot += 4.0 * (t * 31.0 + i as f32 * 2.0).sin() * (-oh_no * 2.0).exp();
                        g.dy += 4.0 * (t * 2.4 + i as f32).sin();
                        g
                    });
                }
            }
            c.restore();
        }
        let mood = if oh_no >= 0.0 { art::Mood::Shock } else { art::Mood::Coach };
        let talk = kit::talking(t, 28.0, 28.5).max(kit::talking(t, 30.0, 32.0)).max(kit::talking(t, cues::OH_NO, cues::OH_NO));
        let hop = 40.0 * spring::kick(t - b(29.0), 1.8, 4.0).max(0.0);
        kit::speaker(c, ctx, t, Point::new(178.0, 1484.0 - hop), mood, start + 0.22, talk, "MO, LIFE COACH", palette::MINT, palette::INK);
        c.restore();
    }
    fn motion(&self, t: f32) -> f32 {
        let age = t - b(cues::COACH);
        if age < 0.6 { 50.0 } else if (b(cues::STRETCH)..b(cues::OH_NO)).contains(&t) { 36.0 } else if age < 1.5 { 30.0 } else { 9.0 }
    }
    fn enter(&self) -> super::Enter { super::Enter::Ring(hater::PILLOW) }
}

/// "LONGER" acts itself out: one more O every third of a beat, each pulled like taffy.
fn longer(c: &Canvas, ctx: &Ctx, u: f32) {
    const WORDS: [&str; 4] = ["LONGER", "LOONGER", "LOOONGER", "LOOOONGER"];
    let step = 0.34 * B;
    let extra = ((u - 0.25) / step).floor().clamp(0.0, 3.0) as usize;
    let since = u - 0.25 - extra as f32 * step;
    let line = ctx.fonts.line(Weight::Black, 164.0, WORDS[extra]);
    let pop = spring::Spring::settle(0.38, 0.5).step(u);
    c.save();
    c.translate((540.0, 1300.0));
    c.scale((pop, pop));
    c.translate((-540.0, -1300.0));
    let snap = if extra > 0 { spring::hit(since, 4.0, 10.0) } else { 0.0 };
    line.draw_with(c, 540.0 - line.width * 0.5, 1350.0, &theme::fill(palette::TANGERINE), |g| {
        // the newest O arrives stretched, its neighbours feel the pull
        let newest = g.i == extra + 1;
        let o = g.i >= 1 && g.i <= extra + 1;
        let wave = if o { (u * 11.0 - g.i as f32 * 0.9).sin() * 9.0 * (1.0 - seg(u, 1.4, 1.9)) } else { 0.0 };
        Gx { sx: if newest { 1.0 + 0.45 * snap } else { 1.0 }, sy: if newest { 1.0 - 0.2 * snap } else { 1.0 }, dy: wave, ..Default::default() }
    });
    c.restore();
}
