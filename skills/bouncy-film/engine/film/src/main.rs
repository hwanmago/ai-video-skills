mod ball;
mod camera;
mod ease;
mod engine;
mod fx;
mod glass;
mod goo;
mod scenes;
mod soft;
mod spring;
mod text;
mod theme;
mod time;
#[path = "../../cues.rs"]
#[allow(dead_code)]
mod cues;

use skia_safe::{images, AlphaType, ColorType, Data, EncodedImageFormat, Image, ImageInfo, Paint, Rect, SamplingOptions};
use std::io::Write;

/// The skill folder: found from where the binary sits, so a copied or linked folder works.
fn default_root() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.ancestors().find(|dir| dir.join(theme::FONT).is_file()).map(|dir| dir.display().to_string()))
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../..").to_string())
}

const USAGE: &str = "film still  --t 2.35|b5            --out x.png\nfilm sheet  --from b0 --to b44     --out sheet.png [--fps 3 --cols 8 --thumb 270]\nfilm render --from b0 --to b44     --out part.mp4  [--fps 60]\noptions: --cpu (no GPU), --fast (half size, little blur), --root <folder that holds fonts/>\ntimes: seconds, or b<beat>";

fn parse_t(s: &str) -> Result<f32, String> {
    let n = |x: &str| x.parse::<f64>().map_err(|_| format!("bad time {s:?}"));
    Ok(match s.strip_prefix('b') { Some(beat) => time::b(n(beat)?), None => n(s)? as f32 })
}
fn image(e: &engine::Engine, buf: &[u8]) -> Image {
    let info = ImageInfo::new((e.w, e.h), ColorType::RGBA8888, AlphaType::Premul, None);
    images::raster_from_data(&info, Data::new_copy(buf), (e.w * 4) as usize).expect("image")
}
fn save_png(img: &Image, path: &str) -> Result<(), String> {
    let d = img.encode(None, EncodedImageFormat::PNG, 100).ok_or("png encode")?;
    std::fs::write(path, d.as_bytes()).map_err(|e| format!("{path}: {e}"))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let flag = |k: &str| args.iter().any(|a| a == k);
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    if flag("--help") || flag("-h") {
        println!("{USAGE}");
        return Ok(());
    }
    if !["still", "sheet", "render"].contains(&cmd) { return Err(USAGE.into()); }
    let root = get("--root").unwrap_or_else(default_root);
    let out = get("--out").ok_or(USAGE)?;
    let number = |k: &str, d: f32| get(k).map_or(Ok(d), |s| s.parse::<f32>().map_err(|_| format!("bad {k} {s:?}")));
    if number("--fps", 60.0)? <= 0.0 { return Err("--fps must be above 0".into()); }
    let from = parse_t(&get("--from").unwrap_or("b0".into()))?;
    let to = parse_t(&get("--to").unwrap_or(format!("b{}", cues::END_BEAT)))?.min(time::end());
    if !std::path::Path::new(&root).join(theme::FONT).is_file() {
        return Err(format!("no {} under {root}", theme::FONT));
    }
    let mut e = engine::Engine::new(&root, flag("--cpu"), flag("--fast"));
    match cmd {
        "still" => {
            let t = parse_t(&get("--t").ok_or(USAGE)?)?;
            let buf = e.frame(t);
            save_png(&image(&e, &buf), &out)
        }
        "sheet" => {
            let cols = (number("--cols", 8.0)? as usize).max(1);
            let tw = number("--thumb", 270.0)?.max(16.0);
            let th = tw * 16.0 / 9.0;
            let ts = engine::frame_times(from, to, number("--fps", 3.0)?);
            let cell = th + 34.0;
            let size = (((tw + 8.0) * cols as f32) as i32, (cell * ts.len().div_ceil(cols) as f32) as i32);
            let mut s = skia_safe::surfaces::raster_n32_premul(size).ok_or("sheet surface")?;
            s.canvas().clear(theme::INK);
            for (i, &t) in ts.iter().enumerate() {
                // snap to the 60 fps grid so the sheet shows real frames
                let t = (t * 60.0).round() / 60.0;
                let buf = e.frame(t);
                let img = image(&e, &buf);
                let (x, y) = ((i % cols) as f32 * (tw + 8.0), (i / cols) as f32 * cell);
                let sampling = SamplingOptions::from(skia_safe::CubicResampler::mitchell());
                s.canvas().draw_image_rect_with_sampling_options(&img, None, Rect::from_xywh(x, y + 34.0, tw, th), sampling, &Paint::default());
                e.ctx.fonts.bold(24.0, &format!("b{:.2}  {:.2}s", time::beat(t), t)).draw(s.canvas(), x + 6.0, y + 26.0, &theme::fill(theme::CREAM));
            }
            save_png(&s.image_snapshot(), &out)
        }
        _ => {
            let fps = number("--fps", 60.0)?;
            let ts = engine::frame_times(from, to, fps);
            let mut ff = std::process::Command::new("ffmpeg")
                .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{}x{}", e.w, e.h), "-r", &fps.to_string(), "-i", "-"])
                .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p"])
                .args(["-c:v", "libx264", "-preset", "medium", "-crf", "16", "-profile:v", "high"])
                .args(["-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-color_range", "tv", "-an", &out])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .map_err(|e| format!("ffmpeg: {e}"))?;
            {
                let mut pipe = ff.stdin.take().ok_or("ffmpeg stdin")?;
                for &t in &ts {
                    let buf = e.frame(t);
                    pipe.write_all(&buf).map_err(|e| format!("ffmpeg pipe: {e}"))?;
                }
            }
            let status = ff.wait().map_err(|e| e.to_string())?;
            if !status.success() { return Err("ffmpeg failed".into()); }
            eprintln!("{} frames -> {out}", ts.len());
            Ok(())
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
