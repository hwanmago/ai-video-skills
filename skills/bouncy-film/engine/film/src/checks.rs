//! The rules every film must keep. [`crate::film!`] turns each one into a test of that film.
use crate::{ball, engine, install, time, Film};
use skia_safe::Point;
use sound::sfx::{self, Sfx};

pub fn scene_cover(film: &'static Film) {
    let t = (film.scenes)();
    assert_eq!(t[0].start, 0.0);
    assert_eq!(t.last().unwrap().end, film.end_beat);
    for e in &t { assert!(e.start < e.end); }
    for w in t.windows(2) { assert_eq!(w[0].end, w[1].start); }
}

/// Things that bounce alike read as one thing: each gets its own weight. Looks at every
/// source file of the film and at the shared words.
pub fn spring_reuse(film_dir: &str) {
    fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).expect("film sources") {
            let path = entry.expect("film sources").path();
            if path.is_dir() { sources(&path, out); }
            else if path.extension().is_some_and(|e| e == "rs") {
                out.push((path.display().to_string(), std::fs::read_to_string(&path).expect("source")));
            }
        }
    }
    let mut files = vec![("words.rs".to_string(), include_str!("words.rs").to_string())];
    sources(&std::path::Path::new(film_dir).join("src"), &mut files);
    for (name, src) in files {
        let mut seen = std::collections::HashMap::new();
        for call in src.split("Spring::settle(").skip(1) {
            // the two arguments, without the closing parenthesis and what follows
            let args = call.split(").").next().unwrap_or(call);
            let n = seen.entry(args.to_string()).or_insert(0);
            *n += 1;
            assert!(*n <= 2, "{name}: Spring::settle({args}) used {n} times");
        }
    }
}

/// A range writes round(length x fps) frames, and the parts cut on scene beats are together
/// as long as the whole film.
pub fn frame_count(film: &'static Film) {
    install(film);
    for fps in [24.0, 30.0, 60.0] {
        for i in 0..200 {
            let (a, b) = (i as f32 * 0.137, i as f32 * 0.137 + (i % 37) as f32 * 0.113);
            assert_eq!(engine::frame_times(a, b, fps).len(), ((b - a) * fps).round() as usize);
        }
    }
    let parts: usize = (film.scenes)().iter().map(|e| engine::frame_times(time::b(e.start), time::b(e.end), 60.0).len()).sum();
    assert_eq!(parts, engine::frame_times(0.0, time::end(), 60.0).len());
}

/// The same time gives the same pixels, whatever was rendered in between.
pub fn frame_time(film: &'static Film) {
    install(film);
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let mut e = engine::Engine::new(root, true, true);
    let at = |part: f64| time::b(film.end_beat * part);
    let first = e.frame(at(0.23));
    e.frame(at(0.75));
    e.frame(at(0.02));
    assert_eq!(first, e.frame(at(0.23)));
}

/// Every ball cue in the sound list is the frame on which the ball reaches its spot.
pub fn ball_on_beat(film: &'static Film) {
    install(film);
    let (from, to) = (Point::new(900.0, -100.0), Point::new(500.0, 1200.0));
    for &(beat, sfx) in film.cues.iter().filter(|c| matches!(c.1, Sfx::Plop | Sfx::Smack)) {
        let land = time::b(beat);
        let at = ball::drop_in(land, land, from, to, 40.0).unwrap();
        let before = ball::drop_in(land - 1.0 / 60.0, land, from, to, 40.0).unwrap();
        assert!((at.y - to.y).abs() < 0.5, "{sfx:?} at beat {beat}");
        assert!(before.y < to.y - 20.0, "{sfx:?} at beat {beat} arrived early");
        let arc = ball::fly(land, land - 0.4, land, from, to, 200.0, 40.0);
        assert!((arc.y - to.y).abs() < 0.5 && (arc.x - to.x).abs() < 0.5);
    }
}

/// Each effect starts within one picture frame (800 samples) of its cue's beat.
pub fn cue_on_beat(film: &'static Film) {
    let len = sound::dsp::idx(film.end_beat * film.beat);
    for &(beat, kind) in film.cues {
        let one = sfx::effects(len, &[(beat, kind)], film.beat);
        let first = one.l.iter().zip(&one.r).position(|(l, r)| l.abs().max(r.abs()) > 0.004).expect("silent cue");
        let want = sound::dsp::idx(beat * film.beat);
        assert!(first >= want && first - want <= 800, "{kind:?} at beat {beat}: {} samples late", first as i64 - want as i64);
    }
}

pub fn cue_order(film: &'static Film) {
    assert!(film.cues.windows(2).all(|w| w[0].0 <= w[1].0));
    assert!(film.cues.iter().all(|c| c.0 >= 0.0 && c.0 < film.end_beat));
}
