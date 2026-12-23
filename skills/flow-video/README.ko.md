# flow-video

Google Flow로 영상을 만드는 에이전트 스킬입니다. 주제는 무엇이든 됩니다. 아이디어를 장면으로 나누고, 그림을 만들고, 프롬프트를 쓰고, 결과를 골라 한 편으로 편집하는 데까지 갑니다.

**만드는 순서:** 정지 그림(시작 장면, 끝 장면, 룩 참고 그림)은 Gemini 이미지 생성으로 만듭니다. 그 그림으로 Google Flow에서 실사 영상을 만듭니다. 이 폴더의 스크립트로 결과를 검사하고, 고치고, 이어 붙입니다. 받은 그림을 고칠 수 있는 이미지 도구라면 Gemini 대신 써도 됩니다.

설명은 [SKILL.md](SKILL.md)부터 읽으면 됩니다(영어).

## 설치

```sh
git clone https://github.com/hwanmago/ai-video-skills
mkdir -p ~/.claude/skills
cp -R ai-video-skills/skills/flow-video ~/.claude/skills/flow-video
cd ~/.claude/skills/flow-video
python3 -m venv .venv && .venv/bin/pip install -r requirements.txt   # Python 3.11 이상, ffmpeg 필요
./demo.sh
```

선택 기능인 공 도구는 패키지가 더 필요합니다: `.venv/bin/pip install -r ball-sports/requirements.txt`.

데모는 부엌 장면을 그린 뒤 빠진 프레임, 멈춘 프레임, 카메라 밀림, 딸깍 소리를 일부러 넣습니다. 그리고 검사로 찾아내고 고쳐서 `out/before_after.mp4`를 만듭니다. 계정도 비용도 필요 없습니다.

![수정 전과 후](docs/preview.gif)

## 할 수 없는 것

- Flow를 대신 호출하는 프로그램이 아닙니다. 에이전트가 내 브라우저에서 누르거나, 내가 직접 누릅니다.
- 검사는 카메라 밀림, 멈추거나 빠진 프레임, 딸깍 소리를 잽니다. 연기가 좋은지, 손가락이 여섯 개인지는 알지 못합니다.
- 고치는 것도 이 네 가지뿐입니다. 확대나 회전이 섞인 흔들림은 고치지 못합니다.
- 일반 예시 프롬프트 세 개는 실제로 돌려 보지 않았습니다. 이 방법은 테니스 영상 한 건을 만들며 확인한 것입니다([examples/tennis-take.md](examples/tennis-take.md)).
- Flow는 자주 바뀝니다. 여기 적은 버튼과 가격은 2026-12-22와 12-23에 본 것입니다.
- Flow 결과는 버리는 것까지 모두 크레딧이 듭니다. 스킬은 쓰기 전에 물어봅니다.
- Flow가 만든 결과에는 보이지 않는 표시(SynthID)가 들어가고, 나라와 요금제에 따라 보이는 워터마크도 붙습니다. 이 스킬은 어느 것도 지우지 않습니다. 결과를 쓰기 전에 Google 약관을 확인하세요.
- Apple M4 Pro의 macOS, Python 3.12에서 시험했습니다. 리눅스와 윈도우에서는 시험하지 않았습니다.

Google과 제휴하거나 승인받은 프로젝트가 아닙니다.
