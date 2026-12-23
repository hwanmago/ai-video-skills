# bouncy-film

An agent skill, and a small starter engine, for bouncy comedy films made entirely from code, on
any subject: words act out what they say, a ball lands on the beat to end sentences, and a
synthesised soundtrack follows the same beat table as the picture.

[한국어](README.ko.md)

Three films come with it, each with its own story, look, jokes and music.

| Hit snooze | The last slice | Reply all |
|---|---|---|
| ![snooze](preview/snooze.gif) | ![pizza](preview/pizza.gif) | ![replyall](preview/replyall.gif) |
| `snooze`, 9:16, 19.8 s. One ordinary moment told three ways by a biased narrator | `pizza`, 9:16, 19.5 s. A hushed nature documentary about the last slice of pizza at a party | `replyall`, 16:9, 19 s. One tiny "Thanks!" goes to 412 people and buries the office in mail |
| [film with sound](preview/snooze.mp4), [all shots](preview/snooze-contact.jpg) | [film with sound](preview/pizza.mp4), [all shots](preview/pizza-contact.jpg) | [film with sound](preview/replyall.mp4), [all shots](preview/replyall-contact.jpg) |

## What is in the folder

| Path | What |
|---|---|
| `SKILL.md`, `references/` | how to make a film: story, text, motion, glass and dots, sound, narration, checking |
| `engine/films/<name>/` | one film each: cues (read by picture and sound), scenes, palette, tune |
| `engine/film/` | shared renderer in Rust and Skia |
| `engine/sound/` | shared synthesiser in Rust: no sample files |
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
./demo.sh          # out/snooze.mp4 (19.8 s, 1080x1920, 60 fps) and out/snooze-contact.png
./demo.sh --fast   # half size, for a quick look
./demo.sh --cpu    # no GPU
./demo.sh <film>   # another film in engine/films/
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
- The three films are examples, not a framework. A film is a folder of plain Rust files you copy and edit, and
  drawing a new subject means writing new shapes.

The font and libraries have their own licences, see [THIRD_PARTY.md](THIRD_PARTY.md).

## Licence

MIT ([LICENSE](LICENSE)).
