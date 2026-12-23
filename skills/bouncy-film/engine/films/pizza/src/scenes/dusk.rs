//! Beats 0-7. The habitat: the box at dusk, one slice in it. The camera creeps in until a
//! hand's shadow falls over everything.
use super::kit::{self, pt};
use super::slice::{self, Slice};
use super::{art, hand, Scene};
use crate::{cues, palette};
use film::camera::Camera;
use film::engine::Ctx;
use film::theme::{alpha, fill};
use film::time::{b, seg};
use film::{ease, spring};
use skia_safe::{Canvas, Paint, Rect};

pub struct Dusk;

/// The wide shot sits this much higher than it is drawn, to leave the words room.
pub const RAISE: f32 = -120.0;
/// Where the slice rests in the wide shot.
pub const REST: (f32, f32) = (540.0, 1096.0);

/// Sky, table and box under `cam`; `inside` draws what lies in the box.
pub fn habitat(c: &Canvas, t: f32, cam: Camera, inside: impl FnOnce(&Canvas)) {
    c.save();
    cam.layer(c, 0.45);
    c.translate((0.0, RAISE));
    art::sky(c, t);
    c.restore();
    c.save();
    cam.apply(c);
    c.translate((0.0, RAISE));
    art::table(c, 940.0);
    art::pizza_box(c, t);
    inside(c);
    art::box_front(c);
    c.restore();
}

/// The dark of a hand passing in front of the lamp. `u` 0 is clear, 1 is black.
pub fn shadow(c: &Canvas, u: f32) {
    if u <= 0.0 { return; }
    let k = ease::in_quad(u);
    let mut layer = Paint::default();
    layer.set_image_filter(skia_safe::image_filters::blur((34.0, 34.0), skia_safe::TileMode::Decal, None, None));
    layer.set_alpha_f((u * 1.6).min(0.94));
    c.save_layer(&skia_safe::canvas::SaveLayerRec::default().paint(&layer));
    let dark = hand::Who { skin: palette::INK, shade: palette::INK, sleeve: palette::INK };
    hand::draw(c, dark, pt(1150.0 - 640.0 * k, -200.0 + 1750.0 * k), 34.0, 3.4, 1.0, 0.0, false);
    c.restore();
    c.draw_rect(Rect::from_wh(1080.0, 1920.0), &fill(alpha(palette::INK, seg(u, 0.55, 1.0))));
}

impl Scene for Dusk {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let u = seg(t, 0.0, b(cues::APPROACH));
        // moving from the first frame, then settling into the creep
        let go = 0.5 * u + 0.5 * ease::out_quad(u);
        let lunge = ease::in_cubic(seg(t, b(cues::SHADOW), b(cues::APPROACH)));
        let cam = Camera::at(540.0, 920.0 + 70.0 * go, 1.0 + 0.3 * go + 0.16 * lunge).drift(t, 1.0, 1.8);
        let wake = t - b(cues::WAKE);
        habitat(c, t, cam, |c| {
            // one blink, then awake
            let open = if wake < 0.0 { 0.0 } else { ease::out_back(wake / 0.3, 2.2) * (1.0 - spring::hit(wake - 0.34, 0.0, 16.0).max(0.0)) };
            let perk = spring::kick(wake, 2.4, 6.0);
            let slice = Slice { at: pt(REST.0, REST.1 - 14.0 * perk.max(0.0)), scale: 0.92, flat: 0.54, rot: -14.0 + 3.0 * perk, eyes: open, look: (0.8 * seg(t, b(cues::SHADOW), b(cues::SHADOW) + 0.1), -0.9 * seg(t, b(cues::SHADOW), b(cues::SHADOW) + 0.1)), ..Default::default() };
            slice::draw(c, &slice);
            kit::steam(c, t, pt(REST.0, REST.1 - 50.0), 1.0, wake, 0.2);
        });
        art::reeds(c, ease::in_out_quart(seg(t, 0.0, b(3.6))) * 0.8 + 0.2 * seg(t, 0.0, b(3.6)));
        kit::scrim(c, 1180.0, 1.0);
        kit::kicker(c, ctx, t, "FIELD NOTE 01 · DUSK", 1300.0, 236.0, 0.0, 9.0);
        let n = kit::Narr { x: kit::LEFT, y: 1402.0, size: 84.0, ink: palette::CREAM, until: 9.0 };
        kit::narrate(c, ctx, t, &[("Here", 0.5), ("we", 0.75), ("see", 1.0)], &n, &kit::calm);
        let n = kit::Narr { y: 1520.0, size: 118.0, ..n };
        kit::narrate(c, ctx, t, &[("the", 2.5), ("last", 3.0), ("slice.", 3.5)], &n, &|w, i, age| {
            let mut g = film::text::Gx::default();
            // "slice." is cut through: its letters part along the cut and close again
            if w == 2 {
                let cut = spring::kick(age - 0.12, 1.6, 4.2);
                let side = if i < 3 { -1.0 } else { 1.0 };
                g.dx = side * 17.0 * cut;
                g.dy = side * 24.0 * cut;
                g.rot = side * 5.0 * cut;
            }
            g
        });
        shadow(c, seg(t, b(cues::SHADOW), b(cues::APPROACH)));
    }
    fn motion(&self, t: f32) -> f32 { if t > b(cues::SHADOW) { 40.0 } else { 3.0 } }
}
