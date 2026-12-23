//! `sound --out demo.wav`: the whole soundtrack, synthesised.
#[path = "../../cues.rs"]
#[allow(dead_code)]
mod cues;
mod dsp;
mod master;
mod music;
mod sfx;
mod syn;

use dsp::{db, idx, Stereo};

/// Target integrated loudness and true peak ceiling.
const LUFS: f32 = -12.0;
const PEAK_DB: f32 = -2.0;

fn wav24(path: &str, s: &Stereo) -> std::io::Result<()> {
    let data = s.l.len() as u32 * 6;
    let mut out = Vec::with_capacity(data as usize + 44);
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for v in [16u32.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), 2u16.to_le_bytes().to_vec(), 48000u32.to_le_bytes().to_vec(), (48000u32 * 6).to_le_bytes().to_vec(), 6u16.to_le_bytes().to_vec(), 24u16.to_le_bytes().to_vec()] {
        out.extend(v);
    }
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for (l, r) in s.l.iter().zip(&s.r) {
        for x in [l, r] { out.extend(&((x.clamp(-1.0, 1.0) * 8_388_607.0) as i32).to_le_bytes()[..3]); }
    }
    std::fs::write(path, out)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("sound --out demo.wav");
        return;
    }
    let Some(out) = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1)) else {
        eprintln!("sound --out demo.wav");
        std::process::exit(2);
    };
    let len = idx(cues::END_BEAT * cues::BEAT);
    let mut mix = music::music(len);
    mix.mix(&sfx::effects(len, cues::CUES), 1.0);
    mix.mix(&sfx::alarms(len), 1.0);
    // bring it to loudness, then hold the peaks; twice, because limiting costs a little level
    for _ in 0..3 {
        let g = db(LUFS - master::lufs(&mix));
        for x in mix.l.iter_mut().chain(mix.r.iter_mut()) { *x *= g; }
        master::limit(&mut mix, db(PEAK_DB));
    }
    println!("{:.1} LUFS, {:.1} s", master::lufs(&mix), len as f32 / dsp::SR);
    if let Err(e) = wav24(out, &mix) {
        eprintln!("{out}: {e}");
        std::process::exit(1);
    }
}
