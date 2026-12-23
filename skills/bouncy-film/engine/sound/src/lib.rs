//! The shared synthesiser: instruments, effects, mastering and the wav file. The tune and the
//! cue list belong to each film.
pub mod dsp;
mod master;
pub mod sfx;
pub mod syn;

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

/// Mix the film's tune, its cues and its picture noises, master them and write `out`.
pub fn render(out: &str, beat: f64, end_beat: f64, cues: &[(f64, sfx::Sfx)], music: fn(usize) -> Stereo, noises: fn(usize) -> Stereo) -> Result<(), String> {
    let len = idx(end_beat * beat);
    let mut mix = music(len);
    mix.mix(&sfx::effects(len, cues, beat), 1.0);
    mix.mix(&noises(len), 1.0);
    // bring it to loudness, then hold the peaks; twice, because limiting costs a little level
    for _ in 0..3 {
        let g = db(LUFS - master::lufs(&mix));
        for x in mix.l.iter_mut().chain(mix.r.iter_mut()) { *x *= g; }
        master::limit(&mut mix, db(PEAK_DB));
    }
    println!("{:.1} LUFS, {:.1} s", master::lufs(&mix), len as f32 / dsp::SR);
    wav24(out, &mix).map_err(|e| format!("{out}: {e}"))
}
