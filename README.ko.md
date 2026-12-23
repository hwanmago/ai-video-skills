# ai-video-skills

Claude Code 같은 AI 에이전트에게 영상 만드는 법을 알려 주는 스킬 모음입니다.

| 스킬 | 하는 일 | 쓰는 도구 |
|---|---|---|
| [flow-video](skills/flow-video/README.ko.md) | 어떤 주제든 실사 영상 만들기. 시작·끝 그림은 Gemini로, 영상은 Google Flow로 만들고, 스크립트로 검사하고 고치고 이어 붙입니다 | Gemini, Google Flow, Python |
| [bouncy-film](skills/bouncy-film/README.ko.md) | 박자에 맞춰 통통 튀는 코미디 영상을 음악까지 전부 코드로 만들기 | Rust, Skia |

## bouncy-film

그림과 음악 모두 코드로 만들었습니다. 촬영 영상, 이미지 생성, 녹음된 소리를 쓰지 않았습니다.

| 스누즈 | 마지막 한 조각 | 전체 답장 |
|---|---|---|
| ![snooze](skills/bouncy-film/preview/snooze.gif) | ![pizza](skills/bouncy-film/preview/pizza.gif) | ![replyall](skills/bouncy-film/preview/replyall.gif) |
| [소리까지 보기](skills/bouncy-film/preview/snooze.mp4) | [소리까지 보기](skills/bouncy-film/preview/pizza.mp4) | [소리까지 보기](skills/bouncy-film/preview/replyall.mp4) |

## flow-video

![flow-video: 고치기 전과 후](skills/flow-video/docs/preview.gif)

데모 장면에 일부러 넣은 문제를 고치기 전과 후입니다.

## 설치

```sh
git clone https://github.com/hwanmago/ai-video-skills
mkdir -p ~/.claude/skills
cp -R ai-video-skills/skills/flow-video ai-video-skills/skills/bouncy-film ~/.claude/skills/
```

그다음 에이전트에게 "이 컵으로 10초짜리 제품 영상을 Flow로 만들어 줘"나 "지각하는 이야기로 통통 튀는 영상 만들어 줘"처럼 말하면 됩니다. 필요한 프로그램, 직접 돌려 보는 데모, 할 수 없는 것은 각 스킬 폴더의 설명서에 있습니다.

**같이 쓰면 좋은 스킬, 프리셋, 도구:** [TOOLS.ko.md](TOOLS.ko.md)

[English](README.md)

## 라이선스

[MIT](LICENSE). Google과 제휴하거나 승인받은 프로젝트가 아닙니다.
