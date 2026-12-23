---
name: flow-video
description: Make videos with Google Flow, on any subject. Turns an idea into shots, start and end pictures (made with Gemini or another image tool), a Flow prompt, a chosen take, a 4K download and an edited film, in the user's own browser and account, with scripts that check takes for camera drift, frozen or dropped frames and sound pops, repair them and join shots. Use when someone wants to make, fix or edit an AI video made with Google Flow.
compatibility: Scripts need Python 3.11+, ffmpeg and the packages in requirements.txt (the optional ball tools also need ball-sports/requirements.txt). The Flow steps need the user's own Google account and a browser the agent can control, or the user doing the clicks.
---

# Making videos with Google Flow

## The pipeline

1. **Still pictures** (start frame, end frame, look references) are made with Gemini image generation.
2. **Live action video** is made from those pictures in Google Flow.
3. **The scripts here** check, repair and join the takes.

Another image tool works for step 1 if it can edit a picture you give it. The scripts do not care which tool made anything.

## Rules that do not bend

- **Stop and ask** before every step that signs in, accepts terms or spends credits. Show the number of credits on the screen first. Never buy credits or a plan. The user types passwords and codes.
- **No real people.** Invent the people. If Flow blocks a face as a famous person, make a different, invented person. Do not reword a prompt to get past the block.
- **Never remove, crop out or cover a watermark or provenance mark**, and do not try to get past a content block, a CAPTCHA or a sign-in.
- **Say the footage is generated** wherever it is shown to people who would otherwise think it was filmed.
- Removing lettering the model made up on clothes, walls or objects is fine. That is a repair, not a disguise.

## The path, in order

| Step | What you do | Read |
|---|---|---|
| 1 | Turn the idea into shots: one action per shot, 10 seconds or less | [references/idea-to-shots.md](references/idea-to-shots.md) |
| 2 | Make the start and end pictures with Gemini | [references/pictures.md](references/pictures.md) |
| 3 | Write the prompt | [references/prompt.md](references/prompt.md) |
| 4 | Fill in Flow, show the cost, send | [references/flow-steps.md](references/flow-steps.md) |
| 5 | Choose between takes | [references/choosing.md](references/choosing.md) |
| 6 | Download, 4K if wanted | [references/4k.md](references/4k.md) |
| 7 | Repair | [references/repairs.md](references/repairs.md) |
| 8 | Sound | [references/sound.md](references/sound.md) |
| 9 | Edit the shots into one film | [references/editing.md](references/editing.md) |
| - | Fix a bad take or a Flow error | [references/failures.md](references/failures.md) |

One tested take, with its prompt and everything that went wrong on the way: [examples/tennis-take.md](examples/tennis-take.md).

## The picture step in short

Ask Gemini for the start frame. Then give Gemini that start frame and ask for the end frame, changing only what moves. Same person, place, light and camera. Check both before spending Flow credits. The end picture sets how big the action is: a small change in the picture gives a small movement, whatever the prompt says. Details and example prompts: [references/pictures.md](references/pictures.md).

## The scripts

Install once: `python3 -m venv .venv && .venv/bin/pip install -r requirements.txt`, and have ffmpeg on PATH (for the ball tools use `ball-sports/requirements.txt`). Every script has `--help`. `./demo.sh` (it uses `.venv` by itself) shows them on a drawn scene with planted faults and needs no Flow account.

| Script | Use |
|---|---|
| `scripts/take_check.py take.mp4` | camera drift, frozen frames, jumping frames, sound pops. Add `--moving-camera` when the prompt asked the camera to move |
| `scripts/repair.py take.mp4 fixed.mp4` | holds the camera still, rebuilds frozen frames, bridges pops; `--fill-jumps` adds a skipped frame back |
| `scripts/sheet.py take.mp4 --out sheet.png` | contact sheet; `--at 3.2 --centre x,y` zooms into a moment |
| `scripts/compare.py a.mp4 b.mp4 --out both.mp4` | takes side by side, with slow replays |
| `scripts/inbetween.py take.mp4 smooth.mp4` | twice the frame rate |
| `scripts/align_sound.py take.mp4 --at 0.8 --out fixed.mp4` | moves a hit, tap or step onto the frame where you see it |
| `scripts/join.py a.mp4 b.mp4@1-3 --out film.mp4` | joins shots |

For ball sports on a court there is an optional folder that replaces the generated ball with a simulated one: [ball-sports/README.md](ball-sports/README.md).

## Before you say it is done

Run `take_check.py` on the final file, look at `sheet.py` output around every moment where two things touch, and watch it once with sound. The check measures the camera and the frames; it cannot tell whether hands have five fingers or a cup passed through a table.
