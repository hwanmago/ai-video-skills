# ai-video-skills

Skills that teach an AI agent, such as Claude Code, to make videos.

| Skill | What it does | Made with |
|---|---|---|
| [flow-video](skills/flow-video) | Live action video on any subject: start and end pictures with Gemini, the video with Google Flow, then scripts that check, repair and join the takes | Gemini, Google Flow, Python |
| bouncy-film (coming soon) | Bouncy, beat-locked comedy films made entirely in code, with music | Rust, Skia |

![flow-video: a take before and after repair](skills/flow-video/docs/preview.gif)

## Install

```sh
git clone https://github.com/hwanmago/ai-video-skills
mkdir -p ~/.claude/skills
cp -R ai-video-skills/skills/flow-video ~/.claude/skills/
```

Then ask your agent for a video, for example: "Make a 10 second product video of this cup with Flow." Each skill folder has its own README with requirements, a demo you can run, and what it cannot do.

**Other skills, presets and tools that go well with these:** [TOOLS.md](TOOLS.md)

[한국어](README.ko.md)

## Licence

[MIT](LICENSE). Not affiliated with or endorsed by Google.
