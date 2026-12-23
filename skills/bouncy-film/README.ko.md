# bouncy-film

통통 튀는 코미디 영상을 코드만으로 만드는 에이전트 스킬과 작은 시작용 엔진입니다.
말이 뜻 그대로 움직이고, 공이 박자에 맞춰 떨어져 문장을 끝내고, 화면과 같은 박자표를 읽어
음악과 효과음을 직접 합성합니다.

[English](README.md)

이야기, 그림, 농담, 음악이 모두 다른 영상 세 편이 들어 있습니다. 화면의 글은 영어입니다.

| 스누즈 | 마지막 한 조각 | 전체 답장 |
|---|---|---|
| ![snooze](preview/snooze.gif) | ![pizza](preview/pizza.gif) | ![replyall](preview/replyall.gif) |
| `snooze`, 9:16, 19.8초. 알람을 미루는 한순간을 한쪽 편만 드는 해설자가 세 가지로 말합니다 | `pizza`, 9:16, 19.5초. 파티에 남은 피자 한 조각을 숨죽여 지켜보는 자연 다큐멘터리 | `replyall`, 16:9, 19초. "Thanks!" 한마디가 412명에게 가서 사무실이 메일에 파묻힙니다 |
| [소리까지 보기](preview/snooze.mp4), [장면 모음](preview/snooze-contact.jpg) | [소리까지 보기](preview/pizza.mp4), [장면 모음](preview/pizza-contact.jpg) | [소리까지 보기](preview/replyall.mp4), [장면 모음](preview/replyall-contact.jpg) |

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
./demo.sh          # out/snooze.mp4 (19.8초, 1080x1920, 60fps)와 out/snooze-contact.png
./demo.sh --fast   # 절반 크기로 빠르게 확인
./demo.sh --cpu    # GPU 없이
./demo.sh <film>   # engine/films/의 다른 영상
```

처음 빌드할 때는 Skia 라이브러리를 내려받아 몇 분 걸립니다.

`<film>` 자리에는 `snooze`, `pizza`, `replyall`을 넣습니다. 주제는 무엇이든 바꿀 수 있습니다.

## 구성

| 경로 | 내용 |
|---|---|
| `SKILL.md`, `references/` | 만드는 법(영어): 이야기, 글자, 움직임, 유리 질감, 소리, 나레이션, 검수 |
| `engine/films/<이름>/` | 영상 하나에 폴더 하나: 시각표(화면과 소리가 함께 읽음), 장면, 색, 음악 |
| `engine/film/` | 모든 영상이 함께 쓰는 Rust와 Skia 렌더러 |
| `engine/sound/` | 함께 쓰는 Rust 신시사이저. 샘플 파일이 없습니다 |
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
- 영상 세 편은 예시이지 프레임워크가 아닙니다. 새 주제를 그리려면 영상 폴더를 복사해
  도형을 새로 그려야 합니다.

## 라이선스

MIT입니다([LICENSE](LICENSE)). 글꼴과 라이브러리의 라이선스는
[THIRD_PARTY.md](THIRD_PARTY.md)에 있습니다.
