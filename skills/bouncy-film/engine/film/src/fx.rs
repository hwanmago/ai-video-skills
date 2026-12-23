//! The ground (a flat colour with a living dot field), flying bits and ringing lines.
use crate::theme::{self, alpha, fill, stroke};
use crate::time;
use skia_safe::{Canvas, Color, Data, Paint, Point, Rect, RuntimeEffect};

const DOTS: &str = r#"
uniform float4 bg;
uniform float4 ink;
uniform float t;
uniform float4 ring;   // x, y, radius, strength
uniform float beat;    // 1 on the beat, falling to 0
uniform float scale;
uniform float2 size;
half4 main(float2 p) {
  float2 q = p / scale;
  const float STEP = 30.0;
  float2 cell = floor(q / STEP);
  float2 odd = float2(mod(cell.y, 2.0) * STEP * 0.5, 0.0);
  float2 g = (floor((q - odd) / STEP) + 0.5) * STEP + odd;
  // two slow swells crossing: dots grow and brighten toward the crests
  float a = 0.5 + 0.5 * sin(length(g - float2(120.0, 300.0)) * 0.0085 - t * 1.6);
  float b = 0.5 + 0.5 * sin(length(g - float2(size.x - 100.0, size.y - 270.0)) * 0.0110 - t * 2.1);
  float e = a * a * b * b;
  float d = (length(g - ring.xy) - ring.z) / 90.0;
  e += ring.w * exp(-d * d);
  e += 0.22 * beat;
  float r = 1.4 + 5.2 * clamp(e, 0.0, 1.0);
  float m = 1.0 - smoothstep(r - 1.0, r + 1.0, length(q - g));
  float k = m * ink.a * (0.35 + 0.65 * clamp(e, 0.0, 1.0));
  return half4(half3(mix(bg.rgb, ink.rgb, k)), 1.0);
}"#;

thread_local! { static FX: RuntimeEffect = RuntimeEffect::make_for_shader(DOTS, None).expect("dots sksl"); }

fn floats(v: &[f32]) -> Data { Data::new_copy(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()) }

/// Paint the whole canvas. `ring` is (centre, age in seconds) of the latest impact.
pub fn ground(c: &Canvas, bg: Color, dots: Color, t: f32, ring: Option<(Point, f32)>) {
    let f = |x: Color| [x.r() as f32 / 255.0, x.g() as f32 / 255.0, x.b() as f32 / 255.0, x.a() as f32 / 255.0];
    let mut u = f(bg).to_vec();
    u.extend(f(dots));
    u.push(t);
    match ring {
        Some((p, age)) if (0.0..0.8).contains(&age) => u.extend([p.x, p.y, 40.0 + 1700.0 * age, 1.0 - age / 0.8]),
        _ => u.extend([0.0, 0.0, 0.0, 0.0]),
    }
    u.push(time::beat_pulse(t));
    u.push(1.0);
    u.extend([time::w(), time::h()]);
    let mut p = Paint::default();
    FX.with(|e| p.set_shader(e.make_shader(floats(&u), &[], None)));
    c.draw_rect(Rect::from_wh(time::w(), time::h()), &p);
}

/// Confetti thrown from `at`, `u` seconds after the throw.
pub fn confetti(c: &Canvas, at: Point, u: f32, n: u32, power: f32) {
    if !(0.0..1.6).contains(&u) { return; }
    let cols = [theme::palette().accent, theme::palette().second, theme::palette().cool, theme::palette().blush, theme::palette().cream];
    for i in 0..n {
        let h = |k: f32| time::hash(i as f32 * 7.31 + k);
        let ang = -std::f32::consts::FRAC_PI_2 + (h(1.0) - 0.5) * 3.4;
        let v = power * (0.45 + 0.75 * h(2.0));
        let drag = (1.0 - (-2.6 * u).exp()) / 2.6;
        let x = at.x + ang.cos() * v * drag;
        let y = at.y + ang.sin() * v * drag + 620.0 * u * u;
        c.save();
        c.translate((x, y));
        c.rotate((h(3.0) - 0.5) * 900.0 * u + h(4.0) * 360.0, None);
        let s = 12.0 + 16.0 * h(5.0);
        let p = fill(alpha(cols[(i % 5) as usize], 1.0 - ((u - 1.1) / 0.5).clamp(0.0, 1.0)));
        c.draw_round_rect(Rect::from_xywh(-s / 2.0, -s / 4.0, s, s / 2.0), 3.0, 3.0, &p);
        c.restore();
    }
}

/// Comic lines around something that rings or was just hit.
#[allow(clippy::too_many_arguments)]
pub fn burst(c: &Canvas, at: Point, inner: f32, outer: f32, n: u32, turn: f32, color: Color, width: f32) {
    let p = stroke(color, width);
    for i in 0..n {
        let a = turn + i as f32 / n as f32 * std::f32::consts::TAU;
        c.draw_line((at.x + a.cos() * inner, at.y + a.sin() * inner), (at.x + a.cos() * outer, at.y + a.sin() * outer), &p);
    }
}

/// Soft round light.
pub fn glow(c: &Canvas, at: Point, radius: f32, color: Color, a: f32) {
    if a <= 0.003 || radius <= 1.0 { return; }
    let mut p = fill(alpha(color, a));
    p.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, radius * 0.45, true));
    c.draw_circle(at, radius * 0.6, &p);
}

/// Wedges turning around `at`: a background that keeps moving behind a still subject.
pub fn rays(c: &Canvas, at: Point, n: u32, turn: f32, color: Color) {
    let step = std::f32::consts::TAU / n as f32;
    for i in 0..n {
        let a = turn + i as f32 * step;
        let mut p = skia_safe::PathBuilder::new();
        p.move_to(at);
        p.line_to((at.x + a.cos() * 2600.0, at.y + a.sin() * 2600.0));
        p.line_to((at.x + (a + step * 0.5).cos() * 2600.0, at.y + (a + step * 0.5).sin() * 2600.0));
        p.close();
        c.draw_path(&p.detach(), &fill(color));
    }
}

/// Slanted bands sliding by.
pub fn stripes(c: &Canvas, angle: f32, gap: f32, shift: f32, color: Color) {
    c.save();
    c.rotate(angle, Some(Point::new(time::w() / 2.0, time::h() / 2.0)));
    let mut x = -1200.0 + shift.rem_euclid(gap);
    while x < time::w() + 1200.0 {
        c.draw_rect(Rect::from_xywh(x, -900.0, gap * 0.5, time::h() + 1800.0), &fill(color));
        x += gap;
    }
    c.restore();
}

/// Big soft shapes drifting far behind, each at its own speed.
pub fn motes(c: &Canvas, t: f32, n: u32, rise: f32, color: Color, size: f32) {
    for i in 0..n {
        let h = |k: f32| time::hash(i as f32 * 3.17 + k);
        let y = (h(1.0) * (time::h() + 400.0) - t * rise * (0.5 + h(2.0))).rem_euclid(time::h() + 400.0) - 200.0;
        let x = h(3.0) * time::w() + (t * (0.6 + h(4.0)) + h(5.0) * 7.0).sin() * 60.0;
        c.draw_circle((x, y), size * (0.4 + h(6.0)), &fill(color));
    }
}
