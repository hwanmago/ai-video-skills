//! The habitat: an evening wall with party lights and far-off shapes, a table and the box.
use super::kit::{light, lin, oval, pt, rad, soft};
use crate::palette;
use film::theme::{alpha, fill, mix, stroke};
use film::time::hash;
use film::{spring, time};
use skia_safe::{Canvas, PathBuilder, Rect};

/// Out-of-focus party lights, for close shots.
pub fn bokeh(c: &Canvas, t: f32, seed: f32, jolt: f32) {
    c.draw_rect(Rect::new(-500.0, -500.0, 1580.0, 2420.0), &lin(pt(0.0, 0.0), pt(0.0, 1920.0), &[palette::NIGHT, palette::TEAL, palette::NIGHT]));
    let flare = 1.0 + 0.7 * spring::hit(jolt, 2.0, 4.0).max(0.0) * if jolt >= 0.0 { 1.0 } else { 0.0 };
    light(c, pt(980.0, 420.0), 900.0, palette::LAMP, 0.42 * flare);
    for i in 0..26 {
        let h = |k: f32| hash(i as f32 * 5.7 + seed + k);
        let x = h(1.0) * 1400.0 - 160.0 + (t * (0.5 + h(2.0)) + h(3.0) * 6.0).sin() * 30.0;
        let y = h(4.0) * 1100.0 - 60.0 - t * (8.0 + 14.0 * h(5.0));
        let col = [palette::LAMP, palette::CHEESE, palette::TEAL_LIGHT, palette::TOMATO][i % 4];
        c.draw_circle((x, y), (18.0 + 52.0 * h(6.0)) * flare.sqrt(), &soft(alpha(col, 0.2 + 0.22 * h(7.0)), 9.0));
    }
}

/// The dusk sky of the wide shot: lamp for a sun, bottles and guests for a horizon.
pub fn sky(c: &Canvas, t: f32) {
    c.draw_rect(Rect::new(-600.0, -600.0, 1680.0, 1000.0), &lin(pt(0.0, 0.0), pt(0.0, 990.0), &[palette::NIGHT, palette::TEAL, mix(palette::TEAL_LIGHT, palette::DUSK, 0.45), palette::DUSK]));
    let sun = pt(810.0, 790.0);
    light(c, sun, 720.0, palette::LAMP, 0.75);
    c.draw_circle(sun, 150.0, &rad(pt(sun.x - 40.0, sun.y - 50.0), 230.0, &[palette::CREAM, palette::CHEESE_PALE, palette::LAMP]));
    for i in 0..34 {
        let h = |k: f32| hash(i as f32 * 9.1 + k);
        let twinkle = 0.3 + 0.3 * (t * (1.0 + h(1.0) * 2.0) + h(2.0) * 6.0).sin();
        c.draw_circle((h(3.0) * 1300.0 - 110.0, h(4.0) * 420.0), 2.0 + 3.0 * h(5.0), &fill(alpha(palette::CREAM, twinkle)));
    }
    // two strings of bulbs swinging
    for (row, y0) in [(0.0f32, 250.0f32), (1.0, 420.0)] {
        let sway = (t * 1.3 + row * 2.0).sin() * 18.0;
        let at = |u: f32| pt(-120.0 + 1320.0 * u, y0 + 150.0 * 4.0 * u * (1.0 - u) * (1.0 - 0.3 * row) + sway * (std::f32::consts::PI * u).sin());
        let mut wire = PathBuilder::new();
        wire.move_to(at(0.0));
        for i in 1..=24 { wire.line_to(at(i as f32 / 24.0)); }
        c.draw_path(&wire.detach(), &stroke(alpha(palette::INK, 0.75), 5.0));
        for i in 0..9 {
            let p = at((i as f32 + 0.5 + 0.4 * row) / 9.5);
            let glow = 0.75 + 0.25 * (t * 2.6 + i as f32 * 1.7 + row).sin();
            light(c, pt(p.x, p.y + 20.0), 62.0, palette::LAMP, 0.55 * glow);
            oval(c, p.x, p.y + 20.0, 13.0, 18.0, &fill(mix(palette::LAMP, palette::CREAM, glow * 0.7)));
        }
    }
    // far guests dancing, then bottles and cups, as hills and trees
    let far = mix(palette::TEAL, palette::DUSK, 0.3);
    for i in 0..8 {
        let h = |k: f32| hash(i as f32 * 3.3 + k);
        let x = i as f32 * 165.0 - 80.0 + (t * (1.1 + h(1.0))).sin() * 16.0;
        let y = 850.0 + 60.0 * h(2.0) + (t * 4.2 + h(3.0) * 6.0).sin().abs() * -14.0;
        c.draw_circle((x, y), 44.0 + 14.0 * h(4.0), &fill(far));
        c.draw_round_rect(Rect::new(x - 84.0, y + 48.0, x + 84.0, 1100.0), 70.0, 70.0, &fill(far));
    }
    let near = mix(palette::TEAL, palette::INK, 0.45);
    for (x, high, wide) in [(36.0f32, 330.0f32, 92.0f32), (150.0, 250.0, 80.0), (930.0, 290.0, 86.0), (1056.0, 200.0, 96.0)] {
        let base = 1010.0;
        c.draw_round_rect(Rect::new(x - wide / 2.0, base - high * 0.66, x + wide / 2.0, base), 28.0, 28.0, &fill(near));
        c.draw_round_rect(Rect::new(x - wide * 0.17, base - high, x + wide * 0.17, base - high * 0.5), 12.0, 12.0, &fill(near));
        c.draw_round_rect(Rect::new(x + wide * 0.26, base - high * 0.58, x + wide * 0.36, base - 40.0), 5.0, 5.0, &fill(alpha(palette::LAMP, 0.55)));
    }
}

/// The party's bottles and cups close to the lens: the camera peers out between them like a
/// wildlife crew behind reeds. `part` 0 they crowd the view, 1 they are gone.
pub fn reeds(c: &Canvas, part: f32) {
    if part >= 1.0 { return; }
    let dark = mix(palette::NIGHT, palette::TEAL, 0.35);
    for (side, x, high, wide) in [(-1.0f32, 150.0f32, 1250.0f32, 250.0f32), (-1.0, 330.0, 760.0, 190.0), (1.0, 960.0, 1050.0, 240.0), (1.0, 790.0, 620.0, 180.0)] {
        let x = x + side * 620.0 * part;
        let y = 1980.0 - high;
        let mut p = fill(alpha(dark, 0.97));
        p.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 16.0, true));
        c.draw_round_rect(Rect::new(x - wide / 2.0, y + high * 0.3, x + wide / 2.0, 2300.0), 80.0, 80.0, &p);
        c.draw_round_rect(Rect::new(x - wide * 0.18, y, x + wide * 0.18, y + high * 0.45), 34.0, 34.0, &p);
        c.draw_round_rect(Rect::new(x + wide * 0.24, y + high * 0.36, x + wide * 0.32, y + high * 0.8), 10.0, 10.0, &soft(alpha(palette::LAMP, 0.45), 8.0));
    }
}

pub fn table(c: &Canvas, top: f32) {
    c.draw_rect(Rect::new(-600.0, top, 1680.0, 2500.0), &lin(pt(0.0, top), pt(0.0, 1920.0), &[mix(palette::CRUST_DARK, palette::TEAL, 0.45), mix(palette::CRUST_DARK, palette::NIGHT, 0.72), palette::NIGHT]));
    c.draw_line((-600.0, top), (1680.0, top), &stroke(alpha(palette::LAMP, 0.8), 6.0));
    oval(c, 700.0, top + 260.0, 620.0, 230.0, &soft(alpha(palette::LAMP, 0.28), 90.0));
    for i in 0..9 {
        let y = top + 40.0 + (i * i) as f32 * 12.0;
        c.draw_line((-600.0, y), (1680.0, y + 14.0), &stroke(alpha(palette::INK, 0.16), 5.0));
    }
}

fn quad(c: &Canvas, p: [(f32, f32); 4], paint: &skia_safe::Paint) {
    let mut path = PathBuilder::new();
    path.move_to(p[0]);
    for q in &p[1..] { path.line_to(*q); }
    path.close();
    c.draw_path(&path.detach(), paint);
}

/// The open box, seen from the front: the lid is the mountain behind the slice.
pub fn pizza_box(c: &Canvas, t: f32) {
    oval(c, 540.0, 1335.0, 540.0, 60.0, &soft(alpha(palette::INK, 0.65), 34.0));
    // lid
    let lid = [(188.0, 560.0), (892.0, 560.0), (940.0, 992.0), (140.0, 992.0)];
    quad(c, lid, &lin(pt(200.0, 560.0), pt(880.0, 1000.0), &[mix(palette::CARD, palette::CREAM, 0.12), palette::CARD, palette::CARD_DARK]));
    quad(c, [(188.0, 560.0), (892.0, 560.0), (872.0, 524.0), (208.0, 524.0)], &fill(mix(palette::CARD, palette::CREAM, 0.28)));
    c.draw_line((892.0, 560.0), (940.0, 992.0), &stroke(alpha(palette::LAMP, 0.95), 9.0));
    c.draw_line((188.0, 560.0), (892.0, 560.0), &stroke(alpha(palette::CARD_DARK, 0.8), 5.0));
    // grease and a doodle of a sun inside the lid
    for (x, y, rx, ry) in [(360.0, 700.0, 70.0, 44.0), (712.0, 868.0, 96.0, 52.0), (300.0, 900.0, 40.0, 30.0)] {
        oval(c, x, y, rx, ry, &soft(alpha(palette::CARD_DARK, 0.42), 9.0));
    }
    let print = stroke(alpha(palette::TOMATO_DARK, 0.6), 12.0);
    c.draw_circle((540.0, 750.0), 86.0, &print);
    film::fx::burst(c, pt(540.0, 750.0), 112.0, 146.0, 14, 0.1 * (t * 0.7).sin(), alpha(palette::TOMATO_DARK, 0.6), 12.0);
    // tray floor, walls
    quad(c, [(140.0, 992.0), (940.0, 992.0), (1038.0, 1262.0), (42.0, 1262.0)], &lin(pt(0.0, 992.0), pt(0.0, 1262.0), &[palette::CARD_DARK, palette::CARD, mix(palette::CARD, palette::CREAM, 0.2)]));
    for (x, y, rx) in [(300.0, 1180.0, 70.0), (770.0, 1100.0, 90.0), (640.0, 1225.0, 40.0)] {
        oval(c, x, y, rx, rx * 0.34, &soft(alpha(palette::CARD_DARK, 0.45), 8.0));
    }
    for i in 0..28 {
        let h = |k: f32| time::hash(i as f32 * 2.9 + k);
        let y = 1030.0 + h(1.0) * 210.0;
        let x = 140.0 + h(2.0) * 800.0;
        oval(c, x, y, 4.0 + 9.0 * h(3.0), 3.0 + 4.0 * h(4.0), &fill(mix(palette::CRUST, palette::CHEESE_PALE, h(5.0))));
    }
    quad(c, [(140.0, 992.0), (42.0, 1262.0), (42.0, 1206.0), (140.0, 952.0)], &fill(mix(palette::CARD, palette::CARD_DARK, 0.4)));
    quad(c, [(940.0, 992.0), (1038.0, 1262.0), (1038.0, 1206.0), (940.0, 952.0)], &fill(mix(palette::CARD, palette::LAMP, 0.3)));
}

/// The front wall goes over whatever is in the box.
pub fn box_front(c: &Canvas) {
    quad(c, [(42.0, 1262.0), (1038.0, 1262.0), (1030.0, 1336.0), (50.0, 1336.0)], &lin(pt(0.0, 1262.0), pt(0.0, 1336.0), &[mix(palette::CARD, palette::CREAM, 0.1), palette::CARD_DARK]));
    c.draw_line((42.0, 1262.0), (1038.0, 1262.0), &stroke(alpha(palette::CREAM, 0.7), 6.0));
}
