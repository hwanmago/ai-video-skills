# flow-video

An agent skill for making videos with Google Flow, on any subject: from an idea to pictures, a prompt, a chosen take and an edited film.

**The pipeline:**

1. Still pictures (start frame, end frame, look references) are made with Gemini image generation.
2. Live action video is made from those pictures in Google Flow.
3. The scripts here check, repair and join the takes.

Another image tool works for step 1 if it can edit a picture you give it.

The instructions start at [SKILL.md](SKILL.md).

## Install

```sh
git clone https://github.com/hwanmago/ai-video-skills
mkdir -p ~/.claude/skills
cp -R ai-video-skills/skills/flow-video ~/.claude/skills/flow-video
cd ~/.claude/skills/flow-video
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt   # Python 3.11+, and ffmpeg on PATH
./demo.sh
```

The optional ball tools need a few more packages: `.venv/bin/pip install -r ball-sports/requirements.txt`.

The demo draws a kitchen scene, plants a dropped frame, a frozen frame, a camera shift and a click, finds them, repairs them and writes `out/before_after.mp4`. It needs no account and costs nothing.

![before and after](docs/preview.gif)

## What it cannot do

- It is not a Flow client or API. An agent clicks in your browser, or you do.
- The checks measure camera drift, repeated and skipped frames and clicks that stand alone in quiet. They cannot tell a good performance from a bad one, or see a sixth finger.
- Repairs cover those four faults. A shift that happens with a zoom or rotation is not repaired.
- The three general example prompts have not been run. The method comes from one tested job, a tennis take ([examples/tennis-take.md](examples/tennis-take.md)).
- Flow changes often. Steps and prices here were noted on 2026-12-22 and 2026-12-23.
- Every Flow result costs credits, including ones you throw away. The skill asks before spending.
- Flow marks everything it makes with an invisible watermark (SynthID), and in some countries and plans a visible one. This skill does not remove either. Check Google's terms before you use the output.
- Tried on macOS on an Apple M4 Pro with Python 3.12. Not tried on Linux or Windows.

Not affiliated with, or endorsed by, Google. Google Flow and Gemini are Google's.
