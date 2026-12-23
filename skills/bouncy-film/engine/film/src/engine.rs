//! Offscreen renderer on Metal or on the CPU: motion blur by subframes added in linear
//! light, then a little grain. `frame(t)` depends only on `t` and the bundled font.
use crate::scenes::{self, Enter, Entry};
use crate::time::{self, FPS, H, W};
use crate::{ease, text::Fonts, theme};
use skia_safe::{runtime_effect::ChildPtr, surfaces, AlphaType, BlendMode, Canvas, ColorType, Data, FilterMode, ImageInfo, MipmapMode, Paint, Path, Rect, RuntimeEffect, SamplingOptions, Surface, TileMode};

pub struct Ctx {
    pub fonts: Fonts,
}

/// Where surfaces come from.
enum Backend {
    Cpu,
    #[cfg(target_os = "macos")]
    Metal(Box<skia_safe::gpu::DirectContext>),
}

impl Backend {
    fn new(cpu: bool) -> Backend {
        #[cfg(target_os = "macos")]
        if !cpu {
            use foreign_types::ForeignType;
            use skia_safe::gpu::{self, mtl};
            let device = metal::Device::system_default().expect("no Metal device: run with --cpu");
            let queue = device.new_command_queue();
            let backend = unsafe { mtl::BackendContext::new(device.as_ptr() as mtl::Handle, queue.as_ptr() as mtl::Handle) };
            return Backend::Metal(Box::new(gpu::direct_contexts::make_metal(&backend, None).expect("skia metal context")));
        }
        let _ = cpu;
        Backend::Cpu
    }
    fn surface(&mut self, w: i32, h: i32, ct: ColorType, samples: usize) -> Surface {
        let info = ImageInfo::new((w, h), ct, AlphaType::Premul, None);
        match self {
            Backend::Cpu => surfaces::raster(&info, None, None).expect("cpu surface"),
            #[cfg(target_os = "macos")]
            Backend::Metal(g) => {
                use skia_safe::gpu;
                gpu::surfaces::render_target(&mut **g, gpu::Budgeted::Yes, &info, samples, gpu::SurfaceOrigin::TopLeft, None, false, None).expect("gpu surface")
            }
        }
    }
    fn flush(&mut self) {
        match self {
            Backend::Cpu => {}
            #[cfg(target_os = "macos")]
            Backend::Metal(g) => {
                let _ = g.flush_and_submit();
                g.perform_deferred_cleanup(std::time::Duration::from_millis(500), None);
            }
        }
    }
}

const SHUTTER: f32 = 0.5 / FPS;
/// Longest motion smear in px; past this a fast object looks like copies.
const MAX_SMEAR: f32 = 56.0;

const LIN: &str = r#"
uniform shader src; uniform float w;
half4 main(float2 p) {
  float3 c = src.eval(p).rgb;
  float3 l = mix(c / 12.92, pow((c + 0.055) / 1.055, float3(2.4)), step(float3(0.04045), c));
  return half4(half3(l * w), half(w));
}"#;
const FINISH: &str = r#"
uniform shader acc; uniform float frame; uniform float linear;
float h(float3 p) { p = fract(p * float3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yxz + 33.33); return fract((p.x + p.y) * p.z); }
half4 main(float2 p) {
  float3 c = acc.eval(p).rgb;
  if (linear > 0.5) { c = mix(c * 12.92, 1.055 * pow(max(c, float3(0.0)), float3(1.0 / 2.4)) - 0.055, step(float3(0.0031308), c)); }
  float2 g = floor(p);
  c += (h(float3(g, frame)) + h(float3(g.yx + 17.0, frame + 0.37)) - 1.0) * (1.6 / 255.0);
  return half4(half3(clamp(c, 0.0, 1.0)), 1.0);
}"#;

fn floats(v: &[f32]) -> Data { Data::new_copy(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()) }

pub struct Engine {
    backend: Backend,
    sub: Surface,
    acc: Surface,
    out: Surface,
    lin: RuntimeEffect,
    finish: RuntimeEffect,
    pub ctx: Ctx,
    pub table: Vec<Entry>,
    pub w: i32,
    pub h: i32,
    scale: f32,
    fast: bool,
}

impl Engine {
    pub fn new(root: &str, cpu: bool, fast: bool) -> Self {
        let mut backend = Backend::new(cpu);
        let scale = if fast { 0.5 } else { 1.0 };
        let (w, h) = ((W * scale) as i32, (H * scale) as i32);
        let sub = backend.surface(w, h, ColorType::RGBAF16, 4);
        let acc = backend.surface(w, h, ColorType::RGBAF16, 0);
        let out = backend.surface(w, h, ColorType::RGBA8888, 0);
        let fx = |s: &str| RuntimeEffect::make_for_shader(s, None).expect("finish sksl");
        let ctx = Ctx { fonts: Fonts::load(&format!("{root}/{}", theme::FONT)) };
        Engine { backend, sub, acc, out, lin: fx(LIN), finish: fx(FINISH), ctx, table: scenes::table(), w, h, scale, fast }
    }

    /// Draw the film at time `t` onto `c`: the current scene, and while it is still
    /// entering, the previous one with it.
    fn compose(table: &[Entry], ctx: &Ctx, c: &Canvas, t: f32) {
        let i = scenes::at(table, t);
        let next = |c: &Canvas| {
            c.save();
            table[i].scene.draw(c, t, ctx);
            c.restore();
        };
        let enter = table[i].scene.enter();
        let age = t - time::b(table[i].start);
        if i == 0 || age >= enter.seconds() { return next(c); }
        let prev = |c: &Canvas| {
            c.save();
            table[i - 1].scene.draw(c, t, ctx);
            c.restore();
        };
        let p = age / enter.seconds();
        match enter {
            Enter::Cut => next(c),
            Enter::Whip => {
                let k = ease::in_out_quart(p);
                c.save();
                c.translate((0.0, H * k));
                c.clip_rect(Rect::from_wh(W, H), None, false);
                prev(c);
                c.restore();
                c.save();
                c.translate((0.0, H * (k - 1.0)));
                c.clip_rect(Rect::from_wh(W, H), None, false);
                next(c);
                c.restore();
            }
            Enter::Ring(from) => {
                prev(c);
                let k = ease::in_cubic(p);
                // it wobbles in place, then rolls to the middle while it grows
                let at = skia_safe::Point::new(from.x + (W / 2.0 - from.x) * ease::smooth(p), from.y + (H / 2.0 - from.y) * ease::smooth(p));
                let r = 40.0 + 260.0 * ease::out_back(p * 2.2, 2.0) * (1.0 - k) + 1500.0 * k;
                c.save();
                c.clip_path(&Path::circle(at, r, None), skia_safe::ClipOp::Intersect, true);
                next(c);
                c.restore();
                let band = 30.0 + r * 0.08;
                c.draw_circle(at, r + band / 2.0, &theme::stroke(theme::INK, band + 18.0));
                c.draw_circle(at, r + band / 2.0, &theme::stroke(theme::BUTTER, band - 4.0));
                let a = -std::f32::consts::FRAC_PI_2 + p * 5.5;
                let gem = skia_safe::Point::new(at.x + a.cos() * (r + band), at.y + a.sin() * (r + band));
                c.draw_circle(gem, band * 0.9, &theme::fill(theme::MINT));
                c.draw_circle(gem, band * 0.9, &theme::stroke(theme::INK, 10.0));
            }
            Enter::Drop => {
                next(c);
                let k = ease::in_back(p, 1.6);
                c.save();
                c.translate((60.0 * k, H * 1.08 * k));
                c.rotate(9.0 * k, Some(skia_safe::Point::new(W / 2.0, H / 2.0)));
                c.clip_rect(Rect::from_wh(W, H), None, true);
                prev(c);
                c.restore();
            }
        }
    }

    /// RGBA8 pixels of the frame whose shutter opens at `t`.
    pub fn frame(&mut self, t: f32) -> Vec<u8> {
        let i = scenes::at(&self.table, t);
        let entering = i > 0 && t - time::b(self.table[i].start) < self.table[i].scene.enter().seconds();
        let smear = if entering { MAX_SMEAR } else { self.table[i].scene.motion(t).min(MAX_SMEAR) } * 0.5;
        let n = ((smear / 1.6).ceil() as usize).clamp(1, if self.fast { 4 } else { 16 });
        let near = SamplingOptions::new(FilterMode::Nearest, MipmapMode::None);
        let clamp = (TileMode::Clamp, TileMode::Clamp);
        self.acc.canvas().clear(skia_safe::Color::TRANSPARENT);
        for k in 0..n {
            let ti = t + SHUTTER * (k as f32 / n as f32);
            let c = self.sub.canvas();
            c.clear(theme::PAPER);
            c.save();
            c.scale((self.scale, self.scale));
            Self::compose(&self.table, &self.ctx, c, ti);
            c.restore();
            if n == 1 { break; }
            let img = self.sub.image_snapshot();
            let src = img.to_shader(clamp, near, None).unwrap();
            let sh = self.lin.make_shader(floats(&[1.0 / n as f32]), &[ChildPtr::from(src)], None).unwrap();
            let mut p = Paint::default();
            p.set_shader(sh);
            p.set_blend_mode(BlendMode::Plus);
            self.acc.canvas().draw_paint(&p);
        }
        let img = if n == 1 { self.sub.image_snapshot() } else { self.acc.image_snapshot() };
        let src = ChildPtr::from(img.to_shader(clamp, near, None).unwrap());
        let frame = (t * FPS).round();
        let u = [frame % 1024.0, if n == 1 { 0.0 } else { 1.0 }];
        let mut p = Paint::default();
        p.set_shader(self.finish.make_shader(floats(&u), &[src], None).unwrap());
        p.set_blend_mode(BlendMode::Src);
        self.out.canvas().draw_rect(Rect::from_wh(self.w as f32, self.h as f32), &p);
        self.backend.flush();
        let info = ImageInfo::new((self.w, self.h), ColorType::RGBA8888, AlphaType::Premul, None);
        let mut buf = vec![0u8; (self.w * self.h * 4) as usize];
        assert!(self.out.read_pixels(&info, &mut buf, (self.w * 4) as usize, (0, 0)), "readback");
        buf
    }
}

/// Times of the frames from `from` to `to`: exactly round((to - from) * fps) of them.
pub fn frame_times(from: f32, to: f32, fps: f32) -> Vec<f32> {
    let n = ((to - from) * fps).round().max(0.0) as usize;
    (0..n).map(|i| from + i as f32 / fps).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_range_writes_round_of_length_times_fps_frames() {
        for fps in [24.0, 30.0, 60.0] {
            for i in 0..200 {
                let (a, b) = (i as f32 * 0.137, i as f32 * 0.137 + (i % 37) as f32 * 0.113);
                assert_eq!(frame_times(a, b, fps).len(), ((b - a) * fps).round() as usize);
            }
        }
        // four parts joined are as long as the whole film
        let cut = [0.0, 11.0, 22.0, 33.0, crate::cues::END_BEAT].map(time::b);
        let parts: usize = cut.windows(2).map(|w| frame_times(w[0], w[1], 60.0).len()).sum();
        assert_eq!(parts, frame_times(0.0, time::end(), 60.0).len());
    }
    /// The same time gives the same pixels, whatever was rendered in between.
    #[test]
    fn a_frame_depends_only_on_its_time() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let mut e = Engine::new(root, true, true);
        let t = time::b(10.3);
        let first = e.frame(t);
        e.frame(time::b(33.0));
        e.frame(time::b(1.0));
        assert_eq!(first, e.frame(t));
    }
}
