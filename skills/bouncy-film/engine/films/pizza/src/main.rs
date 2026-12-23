//! "The last slice": a hushed nature documentary about one slice of pizza at a party.
mod cues;
mod palette;
mod scenes;
mod tune;

film::film!(film::Film {
    size: (1080, 1920),
    beat: cues::BEAT,
    end_beat: cues::END_BEAT,
    palette: palette::PALETTE,
    scenes: scenes::table,
    cues: cues::CUES,
    music: tune::music,
    noises: tune::room,
});
