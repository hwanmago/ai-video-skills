//! "Reply all": one tiny click on the wrong button.
mod cues;
mod palette;
mod scenes;
mod tune;

film::film!(film::Film {
    size: (1920, 1080),
    beat: cues::BEAT,
    end_beat: cues::END_BEAT,
    palette: palette::PALETTE,
    scenes: scenes::table,
    cues: cues::CUES,
    music: tune::music,
    noises: tune::paper,
});
