# bouncy-film

통통 튀는 코미디 영상을 코드만으로 만드는 에이전트 스킬과 작은 시작용 엔진입니다.
말이 뜻 그대로 움직이고, 공이 박자에 맞춰 떨어져 문장을 끝내고, 화면과 같은 박자표를 읽어
음악과 효과음을 직접 합성합니다.

[English](README.md)

![미리보기](preview/preview.gif)

소리까지 전체 보기: [preview/snooze.mp4](preview/snooze.mp4)

영상 전체를 한 장으로 보려면 [preview/contact.jpg](preview/contact.jpg)를 여세요.

## 스킬로 설치

```sh
git clone https://github.com/hwanmago/ai-video-skills
mkdir -p ~/.claude/skills
ln -s "$PWD/ai-video-skills/skills/bouncy-film" ~/.claude/skills/bouncy-film   # 또는 cp -R
```

설치한 뒤 에이전트에게 통통 튀는 영상을 만들어 달라고 하면 [SKILL.md](SKILL.md)를 읽고
따라갑니다.

## 데모 실행

Rust와 ffmpeg가 필요합니다. 움직임 검사에는 Python 3와 numpy도 필요합니다. 스킬 폴더 안에서 실행합니다.

```sh
./demo.sh          # out/demo.mp4 (19.8초, 1080x1920, 60fps)와 out/contact.png
./demo.sh --fast   # 절반 크기로 빠르게 확인
./demo.sh --cpu    # GPU 없이
```

처음 빌드할 때는 Skia 라이브러리를 내려받아 몇 분 걸립니다.

데모는 알람을 미루는 아침 한 장면을 세 가지 시선으로 다르게 말하는 영상입니다. 화면의
글은 영어입니다. 주제는 무엇이든 바꿀 수 있습니다.

## 구성

| 경로 | 내용 |
|---|---|
| `SKILL.md`, `references/` | 만드는 법(영어): 이야기, 글자, 움직임, 유리 질감, 소리, 나레이션, 검수 |
| `engine/cues.rs` | 영상의 모든 시각. 화면과 소리가 함께 읽습니다 |
| `engine/film/` | Rust와 Skia로 만든 렌더러: `still`, `sheet`, `render` |
| `engine/sound/` | Rust 신시사이저. 샘플 파일 없이 음악과 효과음을 만듭니다 |
| `scripts/` | 움직임 검사 |

## 확인한 것과 확인하지 못한 것

- 확인한 것: Apple 실리콘 맥에서 Metal과 `--cpu` 두 방식으로 렌더링했고, 같은 장면이 같게
  나왔습니다(ffmpeg SSIM 0.998).
- 확인하지 못한 것: Linux, Windows, Intel 맥. `--cpu` 방식은 `skia-safe` 빌드가 제공되는
  환경이면 동작하도록 만들었습니다. `demo.sh`는 POSIX 셸이 필요합니다.
- 소리는 음량, 최고점, 효과음 시각을 수치로만 확인했고 귀로 평가하지는 않았습니다.
- 나레이션과 실사 영상은 없습니다. 목소리를 넣으려면 직접 쓰는 음성 서비스가 필요합니다.
  방법은 [references/narration.md](references/narration.md)에 있습니다.
- `scripts/pace.py`는 움직임의 양을 잴 뿐 영상의 완성도를 판단하지 않습니다.
- 데모는 예시 하나이지 프레임워크가 아닙니다. 새 주제를 그리려면 장면 파일을 복사해
  도형을 새로 그려야 합니다.

## 라이선스

MIT입니다([LICENSE](LICENSE)). 글꼴과 라이브러리의 라이선스는
[THIRD_PARTY.md](THIRD_PARTY.md)에 있습니다.
