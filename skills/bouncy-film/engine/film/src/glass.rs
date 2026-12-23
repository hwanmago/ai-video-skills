//! Liquid glass: the pixels already drawn are the backdrop. Blurred in the body, bent and
//! split a little into colours at the rim, tinted, with a lit hairline and a soft shadow.
//! Draw it only on a canvas that belongs to a surface (not inside a layer).
use crate::theme::{self, alpha, fill};
use skia_safe::{image_filters, RoundOut, runtime_effect::ChildPtr, BlurStyle, Canvas, Color, Data, FilterMode, ImageInfo, MaskFilter, MipmapMode, Paint, RRect, Rect, RuntimeEffect, SamplingOptions, TileMode};

const SKSL: &str = r#"
uniform shader sharp;
uniform shader soft;
uniform float2 origin;
uniform float2 center;
uniform float2 half_size;
uniform float radius;
uniform float4 tint;
uniform float rim;
uniform float opacity;

float sd(float2 p) {
  float2 q = abs(p - center) - half_size + radius;
  return length(max(q, float2(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}
half4 main(float2 p) {
  float d = -sd(p);
  if (d < 0.0) { return half4(0.0); }
  float2 n = float2(sd(p + float2(1.0, 0.0)) - sd(p - float2(1.0, 0.0)), sd(p + float2(0.0, 1.0)) - sd(p - float2(0.0, 1.0)));
  n /= max(length(n), 0.0001);
  float edge = 1.0 - smoothstep(0.0, rim, d);
  // the rim bends what is behind it, and each colour bends a slightly different amount
  float bend = rim * 0.9 * edge * edge;
  float2 q = p - origin - n * bend;
  float3 col = soft.eval(q * 0.5).rgb;
  float3 near = float3(sharp.eval(p - origin - n * bend * 0.8).r, sharp.eval(q).g, sharp.eval(p - origin - n * bend * 1.2).b);
  col = mix(col, near, edge);
  col = mix(col, tint.rgb, tint.a * (1.0 - 0.55 * edge * edge));
  float light = dot(n, float2(-0.55, -0.83));
  float hair = 1.0 - smoothstep(1.0, 3.4, d);
  col = mix(col, float3(1.0), hair * (0.35 + 0.6 * abs(light)));
  col += edge * edge * edge * (0.22 * max(light, 0.0) + 0.10 * max(-light, 0.0));
  float a = opacity * smoothstep(0.0, 1.2, d);
  return half4(half3(clamp(col, 0.0, 1.0) * a), a);
}"#;

thread_local! { static FX: RuntimeEffect = RuntimeEffect::make_for_shader(SKSL, None).expect("glass sksl"); }

fn floats(v: &[f32]) -> Data { Data::new_copy(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()) }

/// A glass pane. `tint` alpha is how much colour covers what is behind.
pub fn pane(c: &Canvas, r: Rect, radius: f32, tint: Color, opacity: f32) {
    if opacity <= 0.004 || r.width() < 4.0 || r.height() < 4.0 { return; }
    let rr = RRect::new_rect_xy(r, radius, radius);
    let mut shade = fill(alpha(theme::palette().ink, 0.26 * opacity));
    shade.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 22.0, true));
    c.save();
    c.clip_rrect(rr, skia_safe::ClipOp::Difference, true);
    c.draw_rrect(RRect::new_rect_xy(r.with_offset((0.0, 20.0)), radius, radius), &shade);
    c.restore();

    let m = c.local_to_device_as_3x3();
    let scale = (m.scale_x() * m.scale_x() + m.skew_y() * m.skew_y()).sqrt().max(0.001);
    let (dev, _) = m.map_rect(r);
    let blur = 18.0 * scale;
    // SAFETY: the surface is only read and used to make compatible layers
    let Some(mut surface) = (unsafe { c.surface() }) else { return };
    let want = dev.with_outset((blur * 2.5, blur * 2.5)).round_out();
    let Some(region) = skia_safe::IRect::intersect(&want, &skia_safe::IRect::from_wh(surface.width(), surface.height())) else { return };
    let Some(sharp) = surface.image_snapshot_with_bounds(region) else { return };
    let (w, h) = (region.width(), region.height());
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
    let mut half = surface.new_surface(&ImageInfo::new_n32_premul(((w + 1) / 2, (h + 1) / 2), None)).expect("glass layer");
    let mut p = Paint::default();
    p.set_image_filter(image_filters::blur((blur * 0.5, blur * 0.5), TileMode::Clamp, None, None));
    half.canvas().draw_image_rect_with_sampling_options(&sharp, None, Rect::from_wh(w as f32 / 2.0, h as f32 / 2.0), sampling, &p);
    let soft = half.image_snapshot();
    let child = |img: &skia_safe::Image| ChildPtr::from(img.to_shader((TileMode::Clamp, TileMode::Clamp), sampling, None).expect("child"));
    let u = [
        region.left as f32, region.top as f32, dev.center_x(), dev.center_y(), dev.width() / 2.0, dev.height() / 2.0,
        (radius * scale).min(dev.width().min(dev.height()) / 2.0),
        tint.r() as f32 / 255.0, tint.g() as f32 / 255.0, tint.b() as f32 / 255.0, tint.a() as f32 / 255.0,
        30.0 * scale, opacity,
    ];
    let kids = [child(&sharp), child(&soft)];
    let mut p = Paint::default();
    FX.with(|e| p.set_shader(e.make_shader(floats(&u), &kids, None)));
    c.save();
    c.reset_matrix();
    c.draw_rect(dev, &p);
    c.restore();
}
