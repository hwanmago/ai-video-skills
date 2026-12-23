# bouncy-film

An agent skill, and a small starter engine, for bouncy comedy films made entirely from code, on
any subject: words act out what they say, a ball lands on the beat to end sentences, and a
synthesised soundtrack follows the same beat table as the picture.

The demo is a 19.8 s film about hitting snooze, told three ways by a biased narrator.
[한국어](README.ko.md)

![preview](preview/preview.gif)

The whole film with sound: [preview/snooze.mp4](preview/snooze.mp4). Every frame of the demo, one per beat or so: [preview/contact.jpg](preview/contact.jpg).

## What is in the folder

| Path | What |
|---|---|
| `SKILL.md`, `references/` | how to make a film: story, text, motion, glass and dots, sound, narration, checking |
| `engine/cues.rs` | every moment of the film; picture and sound both read it |
| `engine/film/` | renderer in Rust and Skia: `still`, `sheet`, `render` |
| `engine/sound/` | synthesiser in Rust: music and effects with no sample files |
| `scripts/` | the movement check |

## Install as a skill

```sh
git clone https://github.com/hwanmago/ai-video-skills
mkdir -p ~/.claude/skills
ln -s "$PWD/ai-video-skills/skills/bouncy-film" ~/.claude/skills/bouncy-film   # or cp -R
```

Then ask your agent for a bouncy film. It reads [SKILL.md](SKILL.md).

## Run the demo

Needs Rust, ffmpeg, and Python 3 with numpy for the movement check. Run it from this folder.

```sh
./demo.sh          # out/demo.mp4 (19.8 s, 1080x1920, 60 fps) and out/contact.png
./demo.sh --fast   # half size, for a quick look
./demo.sh --cpu    # no GPU
```

The first build downloads Skia's prebuilt library and takes a few minutes.

## What was and was not tested

- Tried: macOS on Apple silicon, with Metal and with `--cpu`. The two renderings of the same
  frames were compared and look the same (ffmpeg SSIM 0.998).
- Not tried: Linux, Windows, Intel Macs. The CPU path is meant to work wherever `skia-safe`
  provides a build. `demo.sh` needs a POSIX shell.
- The soundtrack was measured (loudness, true peak, cue timing) but not judged by ear.
- No narration and no live footage. [references/narration.md](references/narration.md) says how
  to add a voice with your own speech service.
- `scripts/pace.py` measures movement, not quality.
- The demo is one example, not a framework. Scenes are plain Rust files you copy and edit, and
  drawing a new subject means writing new shapes.

The font and libraries have their own licences, see [THIRD_PARTY.md](THIRD_PARTY.md).

## Licence

MIT ([LICENSE](LICENSE)).
