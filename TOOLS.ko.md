# 같이 쓰면 좋은 스킬과 도구

복사본이 아니라 원래 프로젝트로 가는 링크입니다. 그래야 업데이트를 바로 받고, 만든 사람이 드러나고, 라이선스도 지켜집니다. 라이선스는 2026-12-23에 확인했습니다. 상업용으로 쓰기 전에는 다시 확인하세요.

## 스타일과 프리셋

| 프로젝트 | 얻는 것 | 라이선스 | 설치 |
|---|---|---|---|
| [Lemo-Opuscar](https://github.com/lemomo-ai/lemo-opuscar) | 코드로 만드는 영상 스타일 99가지와 스타일별 데모 | 파일마다 다름. 안내서와 스타일 파일은 **비상업용**(CC BY-NC 4.0) | `claude plugin marketplace add lemomo-ai/lemo-opuscar`<br>`claude plugin install lemo-opuscar@lemolab` |
| [Video ShotCraft](https://github.com/Vincentwei1021/video-shotcraft) | 제품 영상용 장면 레시피 | Apache-2.0. 렌더링에 쓰는 Remotion은 규모가 큰 회사에 유료 | `npx skills add Vincentwei1021/video-shotcraft` |
| [HyperFrames](https://github.com/heygen-com/hyperframes) | HTML로 만드는 영상. 전환, 자막, 차트 등 완성 블록 200개 이상 | Apache-2.0. 거절하지 않으면 스킬이 사용 기록을 보냄 | `claude plugin marketplace add heygen-com/hyperframes`<br>`claude plugin install hyperframes@hyperframes` |
| [pixelfx](https://github.com/patch-gg/pixelfx) | 코드로 된 픽셀 아트 효과 244개 | MIT | `/plugin marketplace add patch-gg/pixelfx`<br>`/plugin install pixelfx@pixelfx` |
| [motion-skills](https://github.com/iart-ai/motion-skills) | 모션그래픽 스킬 56개 | MIT | `npx skills add iart-ai/motion-skills` |
| [bang-motion](https://github.com/bangtutorial/bang-motion) | 오프닝, 홍보 영상, 움직이는 글자 | MIT | `/plugin marketplace add bangtutorial/bang-motion`<br>`/plugin install bang-motion@bang-motion` |

## 재료가 되는 도구

| 프로젝트 | 쓰임 | 라이선스 |
|---|---|---|
| [Manim](https://github.com/ManimCommunity/manim) | 3Blue1Brown 느낌의 수학·도식 애니메이션 | MIT |
| [librosa](https://github.com/librosa/librosa) | 음악의 박자와 타격음을 찾아 컷 맞추기 | ISC |
| [MCP for Blender](https://github.com/ahujasid/mcp-for-blender) | 에이전트로 Blender 3D 장면 만들기 | GPL-3.0 |
| [React Three Rapier](https://github.com/pmndrs/react-three-rapier) | 브라우저 3D에 실제 물리 넣기 | MIT |
| [rust-skia](https://github.com/rust-skia/rust-skia) | Rust에서 구글 Skia 엔진으로 2D 영상 화면을 빠르게 그리기 | MIT |

## 편집과 출시 영상

| 프로젝트 | 쓰임 | 라이선스 | 설치 |
|---|---|---|---|
| [Herk Edit Kit](https://github.com/nateherkai/herk-edit-kit) | 촬영 원본 편집, 무음 제거, 쇼츠 | MIT, 브랜드 자산 제외 | 해당 README 참고 |
| [brag](https://github.com/latent-spaces/brag) | 완성한 프로젝트로 짧은 출시 영상 만들기 | MIT | `/plugin marketplace add latent-spaces/brag`<br>`/plugin install brag@brag` |

더 찾아보려면 여러 스킬을 비교한 [awesome-claude-video-skills](https://github.com/zhuyansen/awesome-claude-video-skills)를 보세요.

## 이 스킬들을 만들 때 쓴 플러그인

| 프로젝트 | 쓰임 | 라이선스 |
|---|---|---|
| [100x](https://github.com/DeadInternetStudios/100x-engineer-skill) | 지시서를 쓰고, 만들고, 다른 모델이 심사하는 제작 순서 | MIT |
| [pstack for Claude Code](https://github.com/michael-denyer/pstack-claude) | 계획, 검증, 쉬운 글쓰기에 대한 작업 규칙 | MIT |

## 써 본 것과 안 써 본 것

이 스킬들의 바탕이 된 영상은 rust-skia, librosa, OpenCV, ffmpeg로 만들었습니다. HyperFrames는 설치만 했고 완성 영상에는 쓰지 않았습니다. 나머지 영상 도구는 설명서와 라이선스만 읽었습니다. 목록에 있다고 시험을 마쳤다는 뜻은 아닙니다. 모두 다른 사람이 만든 프로젝트이니, 설치하기 전에 무엇을 하는 플러그인인지 읽어 보세요.

Lemo-Opuscar, Manim, pixelfx, librosa, Video ShotCraft, MCP for Blender, React Three Rapier는 [Cash Kali의 영상](https://www.youtube.com/watch?v=TxjjdO4gG_M)에 나온 목록입니다.

[English](TOOLS.md)
