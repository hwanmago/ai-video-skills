//! Liquid: tapered capsules merged like drops of the same material, with an ink outline and
//! a soft highlight. Drips, strands that stretch and tear, splashes, things that stick.
use crate::theme;
use skia_safe::{Canvas, Color, Data, Paint, Point, Rect, RuntimeEffect};

const MAX: usize = 24;

/// A capsule from `a` (radius `ra`) to `b` (radius `rb`). A drop has a == b.
#[derive(Clone, Copy)]
pub struct Seg { pub a: Point, pub b: Point, pub ra: f32, pub rb: f32 }
pub fn drop(p: Point, r: f32) -> Seg { Seg { a: p, b: p, ra: r, rb: r } }

/// A strand between `a` and `b` that thins as it stretches. `waist` <= 0 tears it in two.
pub fn strand(out: &mut Vec<Seg>, a: Point, b: Point, end: f32, waist: f32, sag: f32) {
    let ctrl = Point::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5 + sag);
    let at = |u: f32| {
        let v = 1.0 - u;
        Point::new(v * v * a.x + 2.0 * u * v * ctrl.x + u * u * b.x, v * v * a.y + 2.0 * u * v * ctrl.y + u * u * b.y)
    };
    if waist <= 0.0 {
        out.push(Seg { a, b: at(0.2), ra: end, rb: end * 0.3 });
        out.push(Seg { a: b, b: at(0.8), ra: end, rb: end * 0.3 });
        return;
    }
    let radius = |u: f32| waist + (end - waist) * (2.0 * u - 1.0).abs().powf(2.2);
    for i in 0..5 {
        let (u0, u1) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
        out.push(Seg { a: at(u0), b: at(u1), ra: radius(u0), rb: radius(u1) });
    }
}

const SKSL: &str = r#"
uniform float4 seg[24];
uniform float2 rad[24];
uniform float4 body;
uniform float4 ink;
uniform float merge;
uniform float3 lx;
uniform float3 ly;
float field(float2 p) {
  float d = 1000.0;
  for (int i = 0; i < 24; ++i) {
    if (rad[i].x > 0.0) {
      float2 pa = p - seg[i].xy;
      float2 ba = seg[i].zw - seg[i].xy;
      float u = clamp(dot(pa, ba) / max(dot(ba, ba), 0.001), 0.0, 1.0);
      float e = length(pa - ba * u) - mix(rad[i].x, rad[i].y, u);
      float h = clamp(0.5 + 0.5 * (d - e) / merge, 0.0, 1.0);
      d = mix(d, e, h) - merge * h * (1.0 - h);
    }
  }
  return d;
}
half4 main(float2 dp) {
  float2 p = float2(dot(lx, float3(dp, 1.0)), dot(ly, float3(dp, 1.0)));
  float d = field(p);
  if (d > 9.0) { return half4(0.0); }
  float cover = clamp(8.5 - d, 0.0, 1.0);
  float inside = clamp(0.5 - d, 0.0, 1.0);
  float shine = (1.0 - smoothstep(0.0, 6.0, abs(field(p + float2(7.0, 10.0)) + 3.0))) * inside * 0.55;
  float3 c = mix(ink.rgb, mix(body.rgb, float3(1.0), shine), inside);
  float a = cover * body.a;
  return half4(half3(c * a), a);
}"#;

thread_local! { static FX: RuntimeEffect = RuntimeEffect::make_for_shader(SKSL, None).expect("goo sksl"); }

/// Draw the merged liquid in `color`. `merge` is how far drops reach for each other.
pub fn draw(c: &Canvas, segs: &[Seg], color: Color, merge: f32) {
    let segs = &segs[..segs.len().min(MAX)];
    let mut data = vec![0.0f32; MAX * 4 + MAX * 2];
    let mut bounds: Option<Rect> = None;
    for (i, s) in segs.iter().enumerate() {
        if s.ra <= 0.5 && s.rb <= 0.5 { continue; }
        data[i * 4..i * 4 + 4].copy_from_slice(&[s.a.x, s.a.y, s.b.x, s.b.y]);
        data[MAX * 4 + i * 2] = s.ra.max(0.5);
        data[MAX * 4 + i * 2 + 1] = s.rb.max(0.5);
        let r = s.ra.max(s.rb) + merge + 12.0;
        let b = Rect::new(s.a.x.min(s.b.x) - r, s.a.y.min(s.b.y) - r, s.a.x.max(s.b.x) + r, s.a.y.max(s.b.y) + r);
        bounds = Some(match bounds { None => b, Some(a) => Rect::new(a.left.min(b.left), a.top.min(b.top), a.right.max(b.right), a.bottom.max(b.bottom)) });
    }
    let Some(bounds) = bounds else { return };
    let f = |x: Color| [x.r() as f32 / 255.0, x.g() as f32 / 255.0, x.b() as f32 / 255.0, x.a() as f32 / 255.0];
    data.extend(f(color));
    data.extend(f(theme::palette().ink));
    data.push(merge.max(1.0));
    let m = c.local_to_device_as_3x3();
    let Some(inv) = m.invert() else { return };
    data.extend([inv.scale_x(), inv.skew_x(), inv.translate_x(), inv.skew_y(), inv.scale_y(), inv.translate_y()]);
    let bytes = Data::new_copy(&data.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    let mut paint = Paint::default();
    FX.with(|e| paint.set_shader(e.make_shader(bytes, &[], None)));
    let (dev, _) = m.map_rect(bounds);
    c.save();
    c.reset_matrix();
    c.draw_rect(dev, &paint);
    c.restore();
}
