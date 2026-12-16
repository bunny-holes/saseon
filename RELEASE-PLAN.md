# saseon 공개 출시 계획 (0.6.0)

이 문서 하나가 이번 작업의 이슈와 PR을 대신한다. 2026-12-16 대화에서 사용자와 정한 것을 모두 적었다.

- **여기 적힌 결정은 다시 논의하지 않는다.** 모호한 곳은 이 문서의 원칙으로 정하고, 무엇을 가정했는지 마지막 보고에 적는다.
- 진행 상황은 이 문서의 체크박스를 고쳐 남긴다. 이 문서는 출시 커밋에서 지운다.

## 0. 목표와 작업 방식

**목표**: saseon을 많은 사람이 쓰는 공개 라이브러리로 출시한다. crates.io와 npm에 올리고, 외부 사용자가 자기 색과 아이콘으로 쓸 수 있게 하고, semver를 견디는 공개 API를 갖춘다.

**방식** (사용자 지시, 이번 작업에만 적용):

- 이슈와 PR을 만들지 않는다. 사용자 전역 규칙(`~/.claude/rules/pull-requests.md`)과 saseon `AGENTS.md`의 "이슈에서 시작해 PR로 main에" 절차를 이번 작업에서는 따르지 않는다.
- **로컬 `main`에 바로 커밋하며** 만든다. 커밋은 작업 단위마다 작게, 메시지는 영어로 저장소 관례대로 쓴다.
- **원격 push는 7장의 전체 검사가 끝난 뒤 한 번만** 한다. Burrow가 원격 `main`을 Cargo로 따라가기 때문에 중간에 push하면 Burrow 빌드가 깨진다. (원격 `main`은 보호 설정이 없어 직접 push가 된다.)
- 오류와 테스트는 **마지막에 한꺼번에** 처리한다. 만드는 동안에는 컴파일(`cargo check`)만 맞춘다. 스냅숏 갱신과 전체 검사는 7장에서 한다.
- 사용자에게 확인 질문을 하지 않는다. 답과 보고는 한국어로 쓰고, 코드와 이름은 원래대로 둔다.
- 하위 호환은 이번 릴리스에서 신경 쓰지 않는다. 한 번에 깨고, 깨진 것은 CHANGELOG에 굵게 쓰고 옮기는 법을 적는다. semver는 출시한 뒤부터 지킨다.

## 1. 지금 상태 (main = `2033a36`, Release 0.5.0, 원격과 같음)

### 1.1 워크스페이스

| 크레이트·폴더 | 경로 | 역할 |
| --- | --- | --- |
| `saseon` | `src/` | 테마, 그리기, 컴포넌트, 창, 앱 셸, 테스트 지원 전부 (테스트 포함 약 2.8만 줄) |
| `saseon-kit` | `kit/` | GPUI Kit v1.0.0(`9c586e3a`)에서 복제한 비디자인 코드 약 2,000줄. Apache-2.0만 |
| `saseon-os` | `os/` | `unsafe` 시스템 호출: Windows 창 프레임, Apple Reduce Motion, Windows 창 캡처 |
| `saseon-gpui` | `gpui/` | GPUI 재수출. GPUI 매크로가 `::gpui`를 박아 넣으므로 앱은 이걸 `gpui`라는 이름으로 의존해야 한다 |
| `saseon-gallery` | `gallery/` | 모든 부품을 보여 주는 앱. `publish = false` |
| `xtask` | `xtask/` | `check`, `compare`, `web`, `ios`, `shots`, `webp`. `publish = false` |
| `web/` | npm 패키지 `saseon` (아직 안 올림) | Tailwind v4 + Skeleton v5용 CSS |
| `site/` | saseon.xiyo.dev | SvelteKit, 영어·한국어 |

### 1.2 의존성

- **gpui** `=0.3.0`(crates.io). `[patch.crates-io]`로 XIYO/gpui 포크 `11050f9d`에서 받는다. 이 포크가 고친 것은 세 가지다:
  - zed-industries/gpui#427: 창 밖으로 나간 포인터
  - XIYO/gpui#3: iOS 리턴 키를 Enter로
  - XIYO/gpui#4: Windows에서 숨겨서 연 창이 포커스를 뺏음
- **gpui-base** `=1.0.0`(crates.io): GPUI Kit의 동작 층. 의존한다. 소스는 `~/.cargo/registry/src/index.crates.io-*/gpui-base-1.0.0/`에 있다.
- **gpui-component**, **gpui-kit** 1.0.0: 의존하지 않고 읽기만 한다. 소스는 같은 registry 폴더의 `gpui-component-1.0.0/`, `gpui-kit-1.0.0/`.
- **서드파티**: accesskit, image, futures, raw-window-handle, objc2 계열, windows-sys(saseon-os), serde_json(`test-support`).

### 1.3 gpui-base를 쓰는 곳

saseon은 `use gpui_base as base;`로 들여온다. **`gpui_base::`로만 검색하면 놓친다.**

- **감싸는 동작 부품**:
  - Button → `base::Button`
  - Tag·Toggle → `base::Button`, `base::Toggle`
  - ToggleGroup → `base::RadioGroup`·`Radio`, `base::Tabs`·`Tab`
  - Checkbox, Radio·RadioGroup, Switch, Link, Progress → 같은 이름의 base 부품
  - TabBar·Tab → `base::Tabs`·`Tab`
  - Input → `base::InputBase`
- **틀**: `Root`, `RootPlugin`, `FocusTrapElement`, `Scrollbar`, `Placement`, `actions`, 테마 토큰(`ColorTokens`, `Theme`, `ThemeAppearance`), `init`, `apply_system_reduce_motion`
- **아직 안 쓰는 곳 (B7·B8에서 고친다)**:
  - Slider: 동작을 직접 구현했다. base에 `Slider`·`SliderState`가 있다.
  - Tooltip: `Placement`만 쓴다. base에 `tooltip`이 있다.
  - Dialog·AlertDialog: `FocusTrapElement`만 쓴다. base에 `dialog`·`alert_dialog`가 있다.

### 1.4 공개 API로 다시 내보내는 gpui-base 이름 (Kit 이름 그대로 유지)

`Disableable`, `Selectable`, `Placement`, `StyledExt`·`h_flex`·`v_flex`, `input::{InputState, InputEvent, MaskPattern}`, `input::{Undo, Redo, Cut, Copy, Paste, SelectAll}`, `keys::{Confirm, Cancel}`.

### 1.5 Burrow가 saseon을 쓰는 양 (burrow `origin/main`)

- `burrow-ui`는 19,274줄이고, 그중 46개 파일이 saseon을 쓴다.
- 모듈별 사용 횟수: theme 43, draw 17, a11y·app 12, label 10, open_window 8, tooltip 6, text 6, window 5, test 5, init 5, button 5, window_border 3, assets 3, switch 2, notification 2, motion 2, dialog 2, keys 1, checkbox 1.
- **`Theme` 필드를 private으로 바꾸면 Burrow가 가장 많이 깨진다.**
- Burrow는 아직 `gpui`·`gpui_platform`을 직접 의존한다. 8장에서 Burrow를 옮길 때 함께 정리한다.

### 1.6 출시 적대적 검토에서 나온 문제 (모두 이번에 고친다)

**P0**
1. CI가 없다. `.github`이 없다.
2. crates.io에 없다. 설치하려면 git 태그 2줄, `package` 이름 바꾸기, `[patch.crates-io]` 19줄 복사가 필요하다.
3. 자기 색을 못 쓴다. `Scheme`의 필드가 private이고 공개 생성자가 없다.
4. 자기 아이콘을 못 쓴다. 51개짜리 닫힌 `IconName`만 받는다.
5. semver를 못 견딘다.
   - `#[non_exhaustive]`가 0개다.
   - pub enum이 17개다.
   - 공개 필드가 있는 구조체: `Theme` 24개, `Words` 28개, `test::Pair` 4개, `image::Held` 2개, `slider::Slide` 2개.
6. bunny-holes `CLAUDE.md`에 "하위 호환을 지키지 않는다"가 있다. E2에서 saseon을 예외로 만든다.

**P1**
7. 부품이 부족하다. saseon 30개, Kit 60개 이상.
8. Kit과 이름은 같은데 뜻이 다른 부품이 있다. saseon의 Badge·Tag.
9. API가 고르지 않다.
   - `aria_label`(Input, Tab)과 `accessibility_label`이 섞여 있다.
   - Switch는 비활성이 안 된다.
   - `Sizable`이 6개 부품에만 있다.
10. MSRV 정책이 없다. `rust-version = "1.100"`은 지금 최신 stable이다.
11. docs.rs 설정이 없다.
12. `web/`가 npm에 없다.
13. CONTRIBUTING, SECURITY, 이슈·PR 템플릿이 없다.

## 2. 결정 사항 (다시 논의하지 않음)

1. **버전은 0.6.0으로 출시한다.** GPUI가 0.x이고 계속 깨지므로 1.0은 이르다. 출시 뒤에는 깨지는 변경마다 minor를 올린다.
2. **"의존 > 복제 > 직접 작성"**:
   - gpui-base에 있으면 의존해서 감싼다.
   - gpui-component에만 있으면 디자인이 아닌 코드만 `kit/`에 복제한다. 파일 머리말에 Kit 버전, 커밋, 경로와 바꾼 내용을 적고 `REUSE.toml`에 기록한다.
   - 둘 다 없을 때만 직접 쓴다.
   - gpui-component와 gpui-kit에는 의존하지 않는다.
3. **감싸기는 한 겹이다.** saseon 컴포넌트가 gpui-base 부품을 바로 감싼다. gpui-base를 또 감싸는 층을 만들지 않는다.
4. **크레이트 구조는 3장대로 한다.** 동작 층은 `saseon-core`(core라고 부른다), 디자인 층은 `saseon`이다. "presentation" 같은 다른 말은 쓰지 않는다.
5. **Kit과 같은 이름은 Kit과 같은 뜻이어야 한다.** 그래서 지금 Badge·Tag는 이름을 바꾸고, Kit 뜻의 Badge·Tag를 새로 만든다(B5).
6. **새 부품의 모양 기준은 saseon 자신이다.** 선 언어 토큰, `draw` 원시, 갤러리를 따른다. Burrow 시안(`burrow/design/`)은 더 이상 기준이 아니다. 시안에는 Select·Popover 같은 게 없다.
7. **자기 색은 사용자가 `Scheme`을 만들어 쓴다**(B3). **자기 아이콘은 Kit처럼 `IconNamed` 트레이트로 받는다**(B4).
8. **범위**: Kit에 있고 saseon에 없는 부품 중 C장의 1·2단계를 전부 만든다. 3단계(차트, 코드 에디터 등)는 이번 범위 밖이다.
9. **게시**:
   - crates.io: `publish = false`가 아닌 saseon 크레이트 전부를 같은 버전으로 올린다(lockstep).
   - npm: `web/`를 `saseon`이라는 이름으로 올린다.
   - 이름은 모두 비어 있다(2026-12-16에 확인). crates.io의 `saseon`, `saseon-core`, `saseon-theme`, `saseon-assets`, `saseon-test`, `saseon-gpui`, `saseon-kit`, `saseon-os`, npm의 `saseon`.
10. **패치 문제**: Cargo는 의존 크레이트의 `[patch]`를 읽지 않는다. 그래서 crates.io 사용자는 포크 패치를 받지 못한다.
    - saseon은 **패치 없는 gpui 0.3.0에서도 빌드되고 동작해야 한다.**
    - 패치가 고치는 세 가지의 증상과 패치 넣는 법을 README에 적는다.
11. **MSRV**: 최신 stable을 따르고, MSRV를 올리는 건 minor 변경으로 친다. README에 적는다.

## 3. 크레이트 구조 (목표)

```mermaid
flowchart BT
  gpui["gpui"]
  base["gpui-base"]
  sg["saseon-gpui"]
  kit["saseon-kit"]
  os["saseon-os"]
  theme["saseon-theme"]
  assets["saseon-assets"]
  core["saseon-core"]
  test["saseon-test"]
  ui["saseon"]
  sg --> gpui
  base --> gpui
  kit --> base
  core --> base
  core --> kit
  core --> os
  theme -.->|"기능 gpui"| gpui
  assets --> gpui
  test --> theme
  test --> kit
  ui --> core
  ui --> theme
  ui --> assets
  ui -.->|"기능 test-support"| test
```

| 크레이트 | 들어가는 것 | 의존 |
| --- | --- | --- |
| `saseon-theme` | **항상**: 자체 `Oklch` 색 타입, `Scheme`, `Palette`, `Role`, `Shade`, 라이트·다크 토큰 짝짓기, `Tone`, `Fill`, `ThemeMode`, `Space`, 글자 단계 `Step`의 값(이름·크기·두께), `web/themes` 동등성 테스트, Kit JSON 테마 내보내기(B9).<br>**기능 `gpui`(기본으로 켬)**: `Hsla` 변환, `Theme`(GPUI 색 토큰, 접근자로만 읽음), `Global`, `ActiveTheme`, `sync_system_appearance`, `change`, `in_mode`.<br>"색은 이 크레이트에서만 만든다." | (gpui: 선택) |
| `saseon-assets` | 폰트(OFL-1.1), 아이콘 SVG, `IconName`, `Assets`(`AssetSource`), 폰트 로딩. 앱 자산과 겹쳐 쓰는 방법(B4) | gpui |
| `saseon-core` | gpui-base에 더한 동작 (아래 표). 1.4의 gpui-base 이름 재수출 | gpui, gpui-base, saseon-kit, saseon-os, gpui_platform, accesskit, image, futures, raw-window-handle, objc2 계열 |
| `saseon-test` | 지금 `src/test.rs` 전부: 색·토큰·대비 표, 접근성 트리, 상자, `Still`, `SceneTest`, `ControlTrace`, `system`. Kit 테스트 도우미 재수출.<br>**saseon에 의존하지 않는다.** saseon이 `test-support` 기능으로 이걸 의존하므로 순환을 막아야 한다 | gpui(test-support), saseon-kit(test-support), saseon-theme, gpui_platform(test-support) |
| `saseon` | 디자인: `draw`, `styled`, `text`의 GPUI 요소, `label`, `icon`(View), 모든 컴포넌트, `open_window`의 디자인 부분(Root에 테두리와 타이틀바를 그림), `window_border`, `title_bar` 그림, 테마와 gpui-base를 잇는 부분(`keep_base_in_theme`), `init`.<br>나머지 크레이트를 **지금 경로 그대로** 다시 내보내서, 앱은 `saseon`과 `gpui` 둘만 적으면 되게 한다 | saseon-core, saseon-theme(gpui), saseon-assets, saseon-test(선택) |
| `saseon-gpui`, `saseon-kit`, `saseon-os` | 그대로 | |

**경계 규칙**: "색·크기·모양을 하나라도 알면 saseon, 아니면 core."
- core는 saseon과 saseon-theme에 의존하지 않는다. 그래서 컴파일러가 이 경계를 지켜 준다.
- 창 모양은 core가 다각형 값으로 받는다. 30px 컷이라는 숫자는 saseon이 넘긴다.

모듈별 분류는 테마 참조, 색 값, 고정 픽셀 수를 세어 정했다.

| 가는 곳 | 모듈 |
| --- | --- |
| core 그대로 (색·크기 참조 0) | `a11y`, `app`(+`app/tests`), `keys`, `hover`, `callback`, `image`, `platform`, `window_ext`(층 관리와 `RootPlugin` 등록), `window/shape`, `surface` |
| core로, 일부 분리 | `window`: 시스템 프레임 끄기, Windows region, 크기 조절 띠는 core. 테두리와 타이틀바를 Root에 그리는 부분은 saseon<br>`motion`: Reduce Motion은 core. easing 곡선(`ease`, `ease_out`, `ease_in_out`, `standard`)은 saseon |
| 나눠야 함 | `button`: `guarded` 상태 기계는 core(재사용 가능한 guard로). 그리기는 saseon<br>`message_scroller`: `MessageScrollerState`는 core. View는 saseon<br>`title_bar`: 창 키 동작과 OS별 더블클릭은 core. 띠와 키 그림은 saseon<br>`test`: 전부 saseon-test로 |
| saseon-theme | `theme`의 값 부분, `space`, `text`의 `Step` 값 |
| saseon-assets | `assets`, `icon`의 `IconName`, `assets/fonts`, `assets/icons` |
| saseon | 나머지 전부 |

## 4. 작업 목록

순서는 **A → B → C**이고, D와 E는 아무 때나 해도 된다. 마지막이 7장이다.

### A. 구조 (먼저, 순서대로)

- [x] **A1 `saseon-theme`**
  - `theme.rs`의 값 부분, `space.rs`, `Step`의 값을 옮긴다.
  - 자체 `Oklch` 색 타입을 만들고, `gpui` 기능 아래에 `Hsla` 변환과 GPUI 쪽 API를 둔다.
  - `web/themes` 동등성 테스트도 옮긴다.
- [x] **A2 `saseon-assets`**
  - `assets.rs`, `IconName`, `assets/` 폴더를 옮긴다.
  - `REUSE.toml`의 경로를 고친다 (폰트는 OFL-1.1).
- [x] **A3 `saseon-test`**
  - `test.rs`를 옮긴다.
  - saseon 컴포넌트가 쓰는 `ControlTrace::watch`는 saseon이 `test-support` 기능에서 saseon-test를 의존하는 방식으로 잇는다. 순환이 생기면 안 된다.
- [x] **A4 `saseon-core`**
  - 3장 표대로 옮기고 나눈다.
  - 지금 모듈끼리 `pub(crate)`로 주고받던 것 중 크레이트 경계를 넘는 것은 `pub`으로 바꾸고 문서를 단다(`missing_docs`).
- [x] **A5 `saseon`**
  - 재수출 경로를 지금과 같게 맞춘다. 예: `saseon::open_window`, `saseon::app::install`, `saseon::theme::Theme`, `saseon::input::InputState`, `saseon::test::…`.
  - `init`이 각 크레이트의 초기화를 부르게 한다.
- [x] **A6 워크스페이스**
  - 루트 `Cargo.toml`의 `members`와 `[workspace.dependencies]`에 새 크레이트를 넣는다.
  - 크레이트마다 `[lints] workspace = true`, `#![forbid(unsafe_code)]`(saseon-os만 빼고), `rust-version`, 라이선스(saseon-kit만 Apache-2.0)를 둔다.
  - `REUSE.toml`, `xtask check`의 대상, `deny.toml`을 맞춘다.

### B. 공개 API (A 다음에)

- [x] **B1 `#[non_exhaustive]`**
  - 붙일 것: `IconName`, `Tone`, `Fill`, `ButtonVariant`, `AlertVariant`, `Step`, `Space`, `Border`, `WindowKey`, `StandardMenu`, `Need`, `ControlEvent`, `Side`.
  - 정의상 닫힌 것은 그대로 둔다: `Role`(Skeleton의 7개 역할), `Shade`(11단계), `ThemeMode`(라이트·다크), `Corner`(네 모서리).
  - 공개 필드가 있는 구조체도 B2를 하지 않는 것은 `non_exhaustive`로 막는다.
- [x] **B2 공개 필드를 private으로, 접근자 제공**
  - `Theme`(24개): 토큰별 접근자를 두고 `tone(Tone)`, `fill(Fill)`은 유지한다.
  - `Words`(28개): 빌더 메서드로.
  - `test::Pair`, `image::Held`, `slider::Slide`도 같은 식으로.
- [x] **B3 사용자 `Scheme`**
  - `Palette::new`와 `Scheme::new`를 `const fn`으로 공개한다. 각 Role마다 OKLCH 11단계와 그 위 글자색을 받는다.
  - 그러면 `static MY: Scheme = Scheme::new(…)`처럼 쓸 수 있고, `Theme::new(&'static Scheme, ThemeMode)`와 `Theme`의 `Copy`가 그대로 유지된다. 실행 중에 색을 읽어 오는 앱은 `Box::leak`을 쓴다고 문서에 적는다.
  - 대비 검사 도우미(`saseon-test`의 표)를 사용자 Scheme에도 쓸 수 있게 한다.
  - `web/` README에 같은 색을 CSS 테마로 쓰는 법을 적는다.
- [x] **B4 사용자 아이콘 (Kit 1.0.0의 `icon.rs`를 따른다)**
  - `IconNamed` 트레이트를 두고 `IconName`이 구현한다.
  - `Icon::new(impl IconNamed)`와 `Icon::path(…)`를 둔다.
  - 모든 `.icon(…)` 빌더(Button, Toggle, Tag 계열, Switch, Tab, Alert, AlertDialog, Notification, Badge, Input의 `prefix`)가 `impl IconNamed` 또는 `impl Into<Icon>`을 받게 한다.
  - 앱이 자기 SVG를 내놓을 수 있도록 `Assets`가 앱의 `AssetSource`를 뒤에 겹쳐 쓰게 한다(예: `Assets::with(app_assets)`).
- [x] **B5 이름 정리**
  - 지금 `badge::Badge`(그림 모서리 라벨) → `corner_label::CornerLabel`
  - 지금 `tag::Tag`(누르는 칩, 개수·점) → `chip::Chip`. `Toggle`과 `Card`가 이걸 쓰도록 바꾼다.
  - 새 `badge::Badge`: Kit 뜻. `count`, `max`, `dot`, `icon`, `color`로 다른 요소 위에 얹는 숫자·점.
  - 새 `tag::Tag`: Kit 뜻. 색 변형과 `outline`이 있는 정적 라벨.
- [x] **B6 일관성**
  - 접근성 이름은 전부 `accessibility_label`로 맞춘다(`Input::aria_label`, `Tab::aria_label`을 바꾼다).
  - Kit이 그 부품에 둔 공용 옵션(크기, 비활성, `tooltip`, `tab_stop`, `tab_index`)은 saseon에도 둔다. 최소한 다음은 꼭 한다:
    - Switch에 `Disableable`
    - `Sizable`을 Checkbox, Radio, Switch, Tab, Icon, Badge, Progress, Alert에
- [x] **B7 Slider를 `base::Slider`·`SliderState` 위로**
  - Kit 모양: 앱이 `Entity<SliderState>`를 들고, `min`·`max`·`step`, 범위, 세로 방향을 쓴다.
  - saseon의 `reach`와 `value_text`는 유지한다.
- [x] **B8 Tooltip은 base `tooltip`, Dialog·AlertDialog는 base `dialog`·`alert_dialog` 위로.** 그림은 지금 것을 유지한다.
- [x] **B9 Kit JSON 테마 내보내기**(saseon-theme)
  - Kit 사용자가 saseon 색을 쓸 수 있게 한다.
  - 형식은 `gpui-component-1.0.0/src/theme/schema.rs`의 `ThemeSet`을 따르고, 결과를 스냅숏으로 남긴다.
  - gpui-component에 의존하지 않는다.

### C. 새 부품 (B 다음에)

부품 하나마다 할 일:
- 동작은 gpui-base 부품(있으면)이나 `kit/` 복제로 만든다.
- 그림은 saseon 토큰과 `draw`로 그린다.
- **각 상태를 라이트·다크로 그린 테스트**(접근성 트리, 상자, 장면 스냅숏)와 대비 쌍을 둔다.
- 갤러리 페이지(`gallery/src/parts/<part>.rs`: 예제와 `KEYS`, 키 테스트)를 만든다.
- 홈페이지 문구(`site/messages/en.json`, `ko.json`)를 쓴다.
- CHANGELOG의 Added에 적는다.
- 공개 API 모양은 Kit(`gpui-component-1.0.0/src/…`)의 이름, 빌더, 콜백 이름을 따른다.

**1단계**

| 부품 | gpui-base | Kit 참고 |
| --- | --- | --- |
| Select | `select` | `select.rs` |
| Combobox | `combobox` | `combobox.rs` |
| Menu, ContextMenu, DropdownButton | `popup`, `positioner` | `menu/`, `button/dropdown_button.rs` |
| Popover | `popover` | `popover.rs` |
| HoverCard | `hover_card` | `hover_card.rs` |
| Sheet | `sheet` | `sheet.rs` |
| Textarea | `input`(textarea) | `input/textarea.rs` |
| NumberInput | `number_input` | `input/number_input.rs` |
| OtpInput | `otp_input` | `input/otp_input.rs` |
| List (가상 리스트, ListState, 검색·선택) | `virtual_list`, `list_settings` | `list/` |
| Table | `table` | `table/` |
| Tree | `tree` | `tree.rs` |
| Accordion | `accordion` | `accordion.rs` |
| Collapsible | `collapsible` | `collapsible.rs` |
| Pagination | `pagination` | `pagination.rs` |
| Toolbar | `toolbar` | `toolbar.rs` |
| ButtonGroup | `button` | `button/button_group.rs` |
| Avatar | `avatar` | `avatar/` |
| ProgressCircle | `progress` | `progress/progress_circle.rs` |
| Scroll 영역 | `scrollbar`, `scrollable_mask` | `scroll/` |
| Spinner, Kbd, Separator, Breadcrumb, Empty, DescriptionList | 없음 | 같은 이름의 `.rs` |

- [x] 1단계 부품 모두 (2026-12-16)

**2단계**

| 부품 | gpui-base | Kit 참고 |
| --- | --- | --- |
| DatePicker, Calendar, TimeField | `date_picker`, `calendar`, `time_field` | `time/` |
| ColorPicker | `color_picker` | `color_picker.rs` |
| Resizable | `resizable` | `resizable.rs` |
| Dock | `dock` | `dock/` |
| Sidebar, Rating, Stepper, Form, GroupBox, StatusBar, Clipboard | 없음 | 같은 이름의 파일·폴더 |

- [x] 2단계 부품 모두 (2026-12-16)

**3단계 (이번 범위 밖)**: chart, plot, editor(코드 에디터), diff, highlighter, speech, questionnaire, attachment, message, bubble, carousel, setting, marker, history, native_menu. 메뉴는 `app::install`이 맡는다.

### D. 출시 기반 (아무 때나)

- [x] **D1 GitHub Actions** (`.github/workflows/`)
  - macOS, Ubuntu, Windows에서 `cargo xtask check`를 돌린다. 필요한 도구는 cargo-nextest, cargo-deny, Vite+(`vp`)다. Ubuntu에는 GPUI의 Linux 빌드 패키지(xkbcommon, wayland, x11, fontconfig, vulkan 등)를 설치한다.
  - iOS 시뮬레이터 타깃 빌드와 wasm 빌드(`cargo xtask web`)도 돌린다.
- [x] **D2 `cargo-semver-checks` 작업.** 0.6.0을 게시한 뒤부터 그걸 기준으로 켠다. 워크플로는 지금 만들어 둔다.
- [x] **D3 docs.rs**: 게시하는 크레이트마다 `[package.metadata.docs.rs]`를 둔다. Linux에서 `cargo doc`이 되는지 확인한다.
- [x] **D4 `cargo xtask publish`**
  - 의존 순서대로 `cargo publish`(먼저 `--dry-run`): saseon-gpui → saseon-kit → saseon-os → saseon-theme → saseon-assets → saseon-test → saseon-core → saseon.
  - 크레이트마다 `description`, `homepage = "https://saseon.xiyo.dev"`, `documentation`, `readme`, `keywords`, `categories`를 채운다.
- [x] **D5** `CONTRIBUTING.md`, `SECURITY.md`, `.github/ISSUE_TEMPLATE/`, `.github/pull_request_template.md`
- [x] **D6 README(영어)를 다시 쓴다.**
  - crates.io로 설치하는 법: `saseon`과 `gpui = { package = "saseon-gpui", … }`
  - 크레이트 구조
  - 패치를 넣는 법과, 패치가 없을 때의 증상 세 가지
  - MSRV 정책
  - 사용자 Scheme과 아이콘을 쓰는 예
- [x] **D7 패치 없이 빌드 확인**
  - 임시로 `[patch.crates-io]`를 빼고 `cargo check --workspace`를 돌린다.
  - 포크에만 있는 API를 쓰고 있으면 대신할 방법을 찾는다. 끝나면 패치를 되돌린다(저장소는 계속 패치로 빌드한다).
- [x] **D8 `web/` npm 준비**: `package.json`의 `files`, `exports`, `license`, `repository`를 채우고, README에 `npm i saseon`을 적는다.

### E. 규칙과 문서 (끝 무렵)

- [x] **E1 saseon `AGENTS.md` 고치기**
  - "made for one owner's apps, as a backend-for-frontend"와 "an app draws nothing saseon lacks" → 범용 공개 라이브러리 기준으로 다시 쓴다.
  - "No code for a later need" → "부품은 로드맵에 있거나 사용자가 요청할 때 온다"로 바꾼다.
  - "The look follows the Svelte draft in Burrow's design/" → saseon의 갤러리와 `web/`이 기준이라고 바꾼다.
  - 크레이트 구조(3장)와 경계 규칙을 적는다.
  - semver 정책을 적는다: 0.x에서 깨지는 변경은 minor, CI의 `cargo-semver-checks`.
  - **"이슈에서 시작해 PR로 main에"는 그대로 둔다.** 이번 작업만 예외다.
- [x] **E2 bunny-holes `CLAUDE.md`**(`/Users/gimtaehui/IdeaProjects/bunny-holes/CLAUDE.md`)의 "하위 호환성을 지키지 않는다" 문단에 saseon 예외를 넣는다: 공개 라이브러리이므로 semver를 따른다. 이 저장소에는 그 파일 말고 다른 파일을 만들지 않는다.
- [x] **E3 `web/README.md`(영어)**: 사용자 테마 쓰는 법.
- [x] **E4 site**: 새 부품 페이지(영어·한국어), 크레이트 구조와 설치 페이지.
- [x] **E5 CHANGELOG Unreleased**: 모든 변경을 적는다. **깨지는 변경은 굵게 쓰고 옮기는 법을 붙인다.** 옛 이름 → 새 이름 표를 넣는다.

## 5. 그대로 지키는 규칙 (saseon `AGENTS.md`)

- 앱 이야기(업무 단어)를 넣지 않는다. 이름, 필드, 기본 글에 앱이 무엇인지 드러나면 안 된다.
- **색은 saseon-theme에서만 만든다.** 다른 곳은 토큰을 읽는다. 내장 Scheme 이름은 선 이름(`saseon`, `silseon`, `gwangseon`)이다.
- Kit 코드는 `kit/`에만 둔다. `unsafe`는 `os/`에만 두고 이유를 적는다. 다른 크레이트는 `#![forbid(unsafe_code)]`.
- 모든 공개 항목에 문서를 단다(`missing_docs`). 가시성은 가장 작게.
- 테스트 밖에서 `unwrap`을 쓰지 않는다. `expect("…")`에는 왜 실패할 수 없는지 적는다. 린트를 끌 때는 `#[expect(lint, reason = "…")]`만 쓴다.
- View마다 상태별로 접근성 트리, 상자, 장면 스냅숏을 둔다(insta, `snapshots/`). 대비가 모자란 쌍은 테스트 실패다.
- `web/themes`와 Rust Scheme은 같은 OKLCH 숫자다. 다르면 테스트가 실패한다.
- 홈페이지 문구는 `site/messages/en.json`과 `ko.json` 둘 다 쓴다. README는 영어만.
- saseon 작업은 `xtask`(Rust)로 한다. 셸 스크립트를 두지 않는다.
- GPUI와 gpui-base는 루트 `[workspace.dependencies]`에서만 정확히 고정한다.

## 6. 이 Mac의 빌드 규칙 (bunny-holes `CLAUDE.md`)

- target은 worktree마다 따로 둔다. `CARGO_TARGET_DIR` 하나를 여러 worktree가 같이 쓰지 않는다.
- sccache의 `SCCACHE_BASEDIRS`는 worktree 뿌리로 준다.
- cold 빌드와 전체 검사는 이 Mac 전체에서 동시에 2개까지만 돌린다.
- 시작 전에 `pgrep -x 'rustc|clippy-driver|rustdoc' | wc -l`이 16 미만인지 본다. load average는 보지 않는다.
  - 기다려야 하면 turn을 끝내지 말고 이렇게 기다린다: `until [ "$(pgrep -x 'rustc|clippy-driver|rustdoc' | wc -l)" -lt 16 ]; do sleep 5; done`
- release 빌드는 하지 않는다(`--release` 금지).
- sccache 디렉터리는 `sccache --stop-server` 뒤에만 비운다.
- 디스크 예산은 thread마다 약 6.5 GB, sccache 30 GB다.

## 7. 마지막: 검사와 출시 (이 순서로)

1. [x] `cargo xtask check` 전체 통과: fmt, clippy `-D warnings`, nextest, cargo-deny, 갤러리, xtask, site(`vp check`, `vp run types`, `vp build`, `vp test`).
2. [x] 스냅숏 검토. 크레이트·부품별로 `cargo insta review`를 돌린다. `INSTA_UPDATE=always`로 통째로 받기 전에 대비 표와 예전 부품의 장면 diff는 반드시 읽는다. 예전 부품은 이름이 바뀐 것 말고 모양이 같아야 한다.
3. [x] `cargo xtask compare v0.5.0`로 바뀐 부품의 전후 그림을 만든다. PR이 없으므로 그림은 세션 scratchpad에 두고 사용자에게 보인다.
4. [x] 플랫폼 스크린샷: `cargo xtask shots macos`, `cargo xtask shots ios`. Windows와 Linux는 다른 기계에서 찍는다(`ssh desktop-xiyo`, `ssh able-tei`, `ssh able-tei-wsl`. `~/.config/machine.md` 참고). 그다음 `cargo xtask webp`.
5. [ ] 패치 없이 빌드 다시 확인(D7).
6. [ ] 출시 커밋:
   - `Cargo.toml`들, `web/package.json`, `README.md`, `web/README.md`의 버전을 0.6.0으로 올린다.
   - CHANGELOG의 Unreleased를 `## [0.6.0] - 날짜` 아래로 옮긴다.
   - **이 문서(`RELEASE-PLAN.md`)를 지운다.**
7. [ ] 원격 `main`에 push하고, `main`에서 태그 `v0.6.0`을 만들어 push한다.
8. [ ] `cargo xtask publish`(D4), `web/`에서 npm publish, `site/`에서 `vp run deploy`.
9. [ ] 사용자에게 보고한다: 한 일, 가정한 것, 남은 것, 전후 그림.

## 8. 출시 뒤: Burrow 옮기기

burrow 저장소에서 Burrow의 규칙대로 한다.
- saseon 0.6.0으로 올린다.
- 깨진 곳을 고친다. 특히 `Theme` 필드 43곳을 접근자로 바꾸고, 이름이 바뀐 것을 반영한다.
- Burrow가 `gpui`·`gpui_platform`을 직접 의존하던 것을 `saseon-gpui`와 `saseon::platform`으로 옮긴다.
- 로컬 `../burrow`는 `origin/main`보다 54커밋 뒤처져 있다(2026-12-16). 먼저 받아 와야 한다.

## 9. 참고 위치

- Kit 소스(읽기 전용): `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/` 아래 `gpui-base-1.0.0`, `gpui-component-1.0.0`, `gpui-kit-1.0.0`
- gpui-base 문서: "Primitives deliberately avoid presentation styles." 부품은 스타일이 없다. 모양은 `Styled` API로 준다. 스스로 그리는 건 스크롤바, 스크롤 마스크, 크기 조절 핸들, 텍스트 노드뿐이다.
- Kit의 창구 크레이트 `gpui-kit`은 자기 매크로 포크(`gpui-pre-macros`)가 `gpui-kit`이라는 이름을 찾아 경로를 돌려서 의존성 하나로 끝낸다. 공식 GPUI 매크로는 `::gpui`를 쓰므로 saseon은 `saseon-gpui`를 따로 둔다.
- saseon `AGENTS.md`, bunny-holes `CLAUDE.md`, 사용자 규칙 `~/.claude/rules/asking.md`, `~/.claude/rules/pull-requests.md`

## 작업 기록 (가정과 결정, 마지막 보고에 옮긴다)

- A1: `in_mode`와 gpui-base에 테마를 넘기는 부분(`keep_base_in_theme`, `base_colors`)은 gpui-base가 필요해서 saseon-theme가 아니라 saseon의 `theme` 모듈에 둔다. saseon-theme는 gpui-base에 의존하지 않는다.
- A1: 토큰 짝짓기는 `Token`(20개, `#[non_exhaustive]`)과 `Token::pairing()`(`Pairing`)으로 공개한다. `Theme::new`와 `web/line.css` 테스트가 같은 표를 읽는다.
- A1/B2: `Theme` 필드를 private으로 바꾸는 일(B2의 Theme 부분)을 A1에서 같이 했다. 접근자 이름은 필드 이름 그대로(`theme.ink()`), `Theme::token(Token)`과 `Theme::tokens()`(이름·색 목록)를 더했다.
- A1/B3: `Scheme::new(name, primary, surface)`에 `.secondary()`·`.tertiary()`·`.success()`·`.warning()`·`.error()` const 빌더를 붙이는 모양으로 했다(일곱 Palette를 위치로 받으면 헷갈리기 때문). 기본 상태색은 saseon의 GREEN·YELLOW·RED. 내장 팔레트 16개는 `saseon_theme::palettes`로 공개했다.
- A1: 테마 스냅숏 테스트(색표, 대비표, gpui-base 표)는 saseon-test를 써야 해서 saseon의 `theme` 모듈 테스트로 남겼다. 그래서 스냅숏 이름이 그대로다.
- B9: Kit JSON은 serde 없이 직접 쓴다(`saseon_theme::kit::theme_set`). Kit의 hover·active 색은 한 단계 진한 shade로 정했다.
- E4 할 일: site의 추출기(`site/src/lib/source.ts`, `rust.ts`, `parts.ts`)가 `src/theme.rs`, `src/icon.rs`를 직접 읽는다. 새 경로(`theme/src/…`, `assets/src/…`)로 고쳐야 한다.
- A2: 폰트와 아이콘 폴더는 원래 자리(`assets/fonts`, `assets/icons`)가 새 크레이트 `assets/` 안이 되어 `REUSE.toml`의 경로는 그대로다. saseon-assets의 라이선스는 `(MIT OR Apache-2.0) AND OFL-1.1`이고, `deny.toml`에 `OFL-1.1`을 더했다.
- A3: saseon-test는 saseon에 의존하지 않는다. `Harness` 트레이트(`init`, `root`)를 두고 `SceneTest<H = Bare>`로 일반화했다. saseon은 `saseon::test::SceneTest`를 `SceneTest<Saseon>`의 별칭으로 내놓아 경로가 그대로다. `ROLES`·`SHADES`·`tokens()`는 `Role::ALL`, `Shade::ALL`, `Theme::tokens()`로 옮겼다.
- A4: `window_ext`(대화상자·알림 열기)는 그림을 그리므로 saseon에 남겼다. 그 장부는 이미 saseon-kit에 있다. `title_bar`는 창 키 동작(`WindowKey`, `minimize`, `zoom`, `press_strip`)과 OS별 배치(`Side`, `lay_out_for`)를 core에, 띠와 키 그림을 saseon에 두었다. `button`의 확인 누름 상태는 `saseon_core::guard::Guard`로 뺐다. `Cut`(모서리 잘림 수치)은 창 region이 써야 해서 `saseon_core::geometry::Cut`으로 옮기고 saseon `draw`가 재수출한다.
- A4: core로 옮긴 모듈의 테스트 중 saseon 부품을 그리는 것(a11y, surface, keys, motion)은 saseon의 같은 이름 모듈에 남겨 스냅숏 이름이 그대로다. 부품을 쓰지 않는 `app`, `image`, `guard`, `window`(프레임 끄기) 테스트는 core로 옮겼고, `app` 스냅숏 이름은 `saseon_core__app__…`로 바뀌었다.
- A4: `MessageScrollerState`는 core에 두고, 뷰가 쓰는 내부(`LEAD`, `Shown`, `Lift`, `Reached`, `lead`, `reached`, `see`, `list_state`, `lift`, `scrolled_changed`, 시험용 `OVERDRAW`·`PAGE`)는 `#[doc(hidden)] pub`으로 열었다. 앱이 쓸 것이 아니라 saseon 뷰만 쓰는 이음새다.
- A6: 버전·에디션·rust-version·라이선스·저장소·홈페이지를 `[workspace.package]` 한 곳에 두고, saseon 크레이트들을 `[workspace.dependencies]`에 넣었다. 출시 때 버전은 이 두 곳만 고치면 된다(`saseon-gpui`는 갤러리가 `gpui`라는 이름으로 path 의존해서 workspace 의존에 넣지 않았다). 게시하는 크레이트마다 `LICENSE-MIT`·`LICENSE-APACHE`(saseon-kit은 Apache만, saseon-assets는 `LICENSE-OFL`도)를 복사해 두었고, 루트 saseon은 `include`로 라이브러리만 싣는다. saseon-kit에도 `#![forbid(unsafe_code)]`를 넣었다(unsafe가 없다).
- B1: 계획의 목록에 더해 `Token`, `Pairing`, `Danger`, `Reached`, `draw::Cut`에도 `#[non_exhaustive]`를 붙였다. `core::title_bar::Side`(Start·End)는 닫힌 것이라 두었다.
- B2: `Words`는 필드를 private으로 하고 낱말마다 같은 이름의 빌더를 두었다(읽는 접근자는 쓰는 곳이 없어 두지 않았다). `test::Pair`는 `Pair::new`와 접근자, `image::Held`는 접근자. `slider::Slide`는 B7에서 Slider를 다시 짤 때 함께 한다.
- B3: 대비 검사 도우미는 `saseon::test::pairs(theme)`로 내놓았다. 그 전에는 테마 테스트 안의 `pairs_drawn`이었다. 문서 예시가 사용자 Scheme을 검사하는 법을 보인다.
- B4: Kit의 `Icon::new(icon)`과 달리 saseon의 `Icon`은 접근성 노드와 툴팁 때문에 id를 받는 채로 두었다: `Icon::new(id, impl IconNamed)`. 부품의 `.icon(…)`은 `impl IconNamed`를 받는다(`impl Into<Icon>`이 아니라). saseon 부품은 글리프의 경로만 쓰기 때문이다.
- B5: 새 `Badge`는 Kit처럼 id 없이 `Badge::new()`이고 `color`는 Kit의 `Hsla` 대신 saseon의 `Fill`을 받는다(색은 테마에서만). 수는 숫자나 `accessibility_label`로 읽히고, 점·아이콘은 라벨이 있을 때만 읽힌다. 새 `Tag`는 Kit의 `Color`·`Custom` 변형을 뺐고(색을 받는 변형), `Info`는 plate로 그린다. GPUI가 상자 안 글자를 접근성 트리에 넣지 않으므로 Tag는 `accessibility_label`로 읽힌다(없으면 debug_assert). `CornerLabel`과 `Chip`은 Kit에 짝이 없어 사이트에서 saseon 고유 부품으로 표시된다.
- B6: Tab의 크기는 막대 전체의 높이를 정한다(막대는 한 높이로 그린다). 탭에 준 크기 중 가장 큰 것이 막대의 `with_size`보다 앞선다. 기존 부품의 Medium 모양은 그대로이고, 새 크기는 각 부품의 `size_tests` 스냅숏(밝은 모양)으로 남긴다.
- B7: Slider는 base의 `Slider`(뿌리: 역할·키·보조 기술 동작)·`SliderTrack`(포인터)·`SliderIndicator`(선, 값 위치 계산)·`SliderThumb`(표식 끌기)로 그린다. `value_text`는 base 뿌리 노드에 쓸 방법이 없어 base 슬라이더를 그 자리에서 render해 나온 요소를 core의 새 `a11y::value_text` 감싸개로 감쌌다. `Slide`와 `on_change`는 없애고 Kit처럼 `SliderEvent`를 구독하게 했다(B2의 `Slide`는 이것으로 끝). 보조 기술의 step 값은 base가 f32를 f64로 넓혀 `0.05000000074505806`처럼 보인다. `reach`는 매핑 없이 선형으로 놓는다.
- B8: Dialog는 늘(창의 층이 들든 뷰에 그리든) base `Dialog` 호스트 위에 그린다. 호스트가 포커스 추적·포커스 가둠·`Dialog` 키 문맥·Return/Escape·modal(맨 위 층만)·층 순서(deferred, 우선순위 10+층)를 맡고, saseon은 scrim을 backdrop으로, 틀을 popup으로 넘긴다. base의 backdrop은 뒤를 포인터에서 가리지 않아(occlude 없음) saseon scrim이 occlude를 지키고 눌림도 스스로 받는다(`close_on_backdrop_press(false)`): occlude가 부모 backdrop의 hitbox를 막기 때문이다. AlertDialog는 창의 층이 들 때만 base `AlertDialog` 호스트(역할 AlertDialog)를 쓰고, 앱이 제자리에 그리는 견본은 호스트 없이 지금처럼 그 자리에 그리며 같은 키를 스스로 받는다(base 호스트는 창 전체를 덮어 견본의 그림이 바뀌기 때문). 호스트가 deferred라 알림이 대화상자 밑으로 가지 않게 알림 묶음을 우선순위 1000으로 deferred 했다. Tooltip은 base `TooltipOverlay`·`TooltipDefaults`(500ms 지연)를 쓰지 않고(초안의 150ms 대기·페이드를 지키려고) 라벨 상자를 base `Tooltip`(역할 Tooltip)으로 감쌌다. 접근성 트리와 상자 스냅숏은 바뀌고, 장면은 7장에서 같음을 확인한다.
- C: Spinner·ProgressCircle·Separator의 `color`는 Kit의 `Hsla` 대신 `Tone`을 받는다(색은 테마에서만). `Kbd::format`은 OS를 인자로 받는다(시험이 한 OS의 키를 어디서나 쓰도록). Accordion의 제목은 글자이고, Empty는 접근성을 위해 라벨을 받아야 한다. DescriptionText에는 Kit의 `Text` 변형이 없다. ProgressCircle 값은 0..100, Collapsible에는 `motion_id`가 없다. Avatar는 선 언어대로 네모다. Toolbar는 `group()`과 `axis()`로 묶는다.
- C: Button은 Popover 등의 트리거가 되면(`Selectable::open`) 동작 없이도 눌리는 여는 단추가 된다. 동작 없는 Button은 원래 꺼진 단추로 그려지기 때문이다.
- C: PopupMenu에는 하위 메뉴, 스크롤, `menu_element`가 없다(쓰는 앱이 없다). Select의 검색은 동기(`SearchableListDelegate::perform_search`)이고, 섹션·`title_prefix`·`menu_max_h`가 없다. `IndexPath`는 루트에 재수출했다. Combobox에는 `render_trigger`·footer·칩이 없다.
- C: Sheet의 제목은 글자이고 크기 조절이 없다. `close_dialog`는 맨 위 층이 시트면 시트를 닫는다. HoverCard가 열린 장면은 Popover와 같은 표면이라 따로 스냅숏하지 않았다.
- C: OtpInput은 칸을 감싼 노드 하나(TextInput)로 읽힌다. NumberInput은 base대로 SpinButton 안에 TextInput이 있다.
- C: Scroll 영역은 Kit의 `scroll/scrollable.rs`를 `kit/src/scroll.rs`로 복사했다(인스펙터 검사와 base 시험 감싸개 impl은 뺐다). `saseon::scroll`이 `ScrollableElement`·`Scrollable`과 base의 `ScrollbarAxis`·`ScrollbarHandle`(이 API의 시그니처에 나오는 타입)을 재수출한다. 막대 색은 base가 saseon의 ink에서 얻는다.
- C: List의 `ListState`·`ListDelegate`·`List`는 saseon이 직접 썼다. Kit의 `list/list.rs`는 Kit의 Input·아이콘·테마로 그려 `kit/`에 옮길 수 없기 때문이다. 행 위치 계산(`list/cache.rs`)만 `kit/src/list_rows.rs`로 복사했다. Kit의 loading·`render_loading`·`render_initial`·`has_more`·`load_more`·오른쪽 클릭·`scroll_bounce`·`hold_items_height`는 쓰는 앱이 없어 뺐다. 행은 saseon의 `ListItem`(id와 제목을 받는 기존 행)을 쓴다. 검색칸이 있으면 그 칸이 탭 정지점이다. `ListEvent`는 `#[non_exhaustive]`다.
- C: Table은 Kit의 `table/table.rs`(정적 표)만 만들었다. DataTable(`TableState`·`TableDelegate`, 약 5000줄)은 쓰는 앱이 없어 이번 범위에서 뺐다. GPUI가 상자 안 글자를 접근성 트리에 넣지 않으므로 `TableHead`·`TableCell`에 `text`(칸의 글자이자 읽히는 이름)를 더했다(Kit에 없다). Kit의 `ChildElement`·`AnyChildElement`를 `kit/src/child_element.rs`로 복사하고 `ChildElement`를 루트에 재수출했다.
- C: Tree는 Kit의 `tree(state, render_item)`(ListItem을 돌려받는 콜백), `context_menu`, `scroll_bounce` 없이 `Tree::new(&state)`가 saseon의 행(깊이만큼 들여 쓰고, 폴더 앞에 꺾쇠, 고른 행은 ListItem처럼)을 그린다. `TreeState`·`TreeItem`·`TreeEntry`·`TreeEvent`는 base 것을 재수출한다. base의 트리 포커스는 탭 정지점이 아니어서 그릴 때 `tab_stop(true)`로 켠다.
- C2: Rating의 기본 색은 Accent이고 각 별은 "n of max"로 읽힌다. GroupBox에는 Kit의 `from_str`·`as_str`(변형 이름 변환)이 없다. Form은 Kit의 일부 빌더(라벨 폭 등 쓰는 앱이 없는 것)를 빼고 id를 받는다. Stepper는 단계마다 `accessibility_label`을 받고 점은 선 언어대로 네모다.
- C2: Sidebar의 행은 Kit의 한 정지점(roving)과 달리 행마다 Tab 정지점이고, 위·아래·Home·End가 사이드바 안을 오가며 오른쪽·왼쪽이 하위 메뉴를 연다. 접힘은 애니메이션 없이 한 프레임에 바뀐다. 문맥 메뉴와 `label_style`은 쓰는 앱이 없어 뺐다. 토글은 양쪽 모두 PanelLeft 아이콘이다. base의 `Collapsible`(트레이트)과 `Side`를 Kit처럼 루트에 재수출했다.
- C2: Resizable은 애니메이션이 없다. 시험 스냅숏에서 `size(120)`·`size(80)`을 준 판이 100으로 그려진다(base가 첫 프레임에 크기를 고르게 나누는 듯하다). 7장 스냅숏 검토에서 다시 본다.
- C2: Calendar의 달·요일 이름은 영어만이다. base가 키보드로 옮겨 다니는 날을 공개하지 않아 날 하나에 포커스 링을 그리지 못하고 달력 전체에 그린다. base 달력은 탭 정지점이 아니어서 그릴 때 포커스 핸들을 `tab_stop(true)`로 켠다. 날짜 타입은 jiff의 것이라 `calendar::civil`로 재수출했다. GPUI 시험 창의 Enter는 문자가 없어 base가 입력기 키로 여기므로 시험은 Space로 고른다(실제 키보드는 문자가 있다).
- C2: DatePicker는 base `DatePicker` 뿌리 위에 Select와 같은 모양의 칸을 그린다. 대화상자 밖에서는 Return이 `Confirm`에 묶이지 않아 칸이 포커스일 때 Return·Space를 직접 받아 연다. Kit의 presets는 쓰는 앱이 없어 뺐다. 날짜 형식 기본값은 Kit과 같은 `%Y/%m/%d`.
- C2: TimeField는 Kit에 짝이 없는 base 부품이라 base 이름을 쓴다. 편집 중인 부분은 글 선택색(Selection)으로 칠한다.
- C2: ColorPicker의 기본 팔레트는 saseon-theme의 팔레트 열두 개(빨강에서 회색까지)를 300·500·700 세 shade로 늘어놓은 것이다(색은 테마에서만). Kit의 HSLA 슬라이더 판(`HslaSliders`)과 아이콘 트리거는 쓰는 앱이 없어 뺐다. 열면 16진 칸에 포커스를 두고, 칸은 팔레트의 마지막 정지점이다.
- C2: Dock은 base `DockArea`에 saseon의 `DockSkin`(두 렌더러 트레이트)을 입힌다. 패널 제목은 saseon의 `Panel: BasePanel` 트레이트와 `panel_handle`이 주는 구체 핸들로 되찾는다(Kit의 `PanelHandle`과 같은 개념, 코드는 saseon이 따로 썼다). 탭은 포인터로만 고르고 끌며 키보드 정지점이 아니다. Kit의 PanelStyle(패널 하나면 제목만), 확대(zoom)·도구막대·메뉴·접힌 탭 막대 설정은 쓰는 앱이 없어 뺐다. `DockSkin::dock_area`는 설정할 것이 없어 Kit처럼 `(area, skin)` 짝이 아니라 area만 돌려준다. 도크 가장자리 끌기는 GPUI의 `on_drag_move`로 따라가고 놓을 때(`on_drop`) `end_resize`를 부른다.
- 갤러리의 Badge·Tag 테스트는 B5 때 돌리지 않은 채 들어갔다. 접근성 트리의 정적 글자 줄(`Label  value=…`)을 보도록 고쳤다.
- C2: DatePicker·ColorPicker의 base 뿌리는 Dialog 문맥에서만 묶인 Confirm으로 열린다. 그래서 saseon이 뿌리에 포커스가 있을 때 Enter·Space를 `on_key_down`으로 직접 받아 연다. DatePicker의 팝업은 select 모양 트리거 아래 떠 있는 Calendar다. ColorPicker는 12색 × 3단계(S300·S500·S700) 견본과 hex 입력칸이고, 열면 hex 칸에 포커스가 간다.
- C2: Dock은 base의 `DockAreaRenderer`·`TabGroupRenderer`로 탭 띠와 가장자리 크기 조절을 saseon이 그린다. 패널은 base `Panel`에 `title`을 더한 saseon `Panel` 트레이트를 구현한다. `DockSkin::dock_area`가 그 렌더러를 끼운 `DockArea`를 만든다.
- D3: 크레이트마다 `[package.metadata.docs.rs]`가 이미 있었다. `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked`가 macOS와 Linux(able-tei WSL, Ubuntu 24.04)에서 통과한다. 깨진 문서 링크 몇 개를 고쳤다.
- D4: `cargo xtask publish --dry-run`은 여덟 크레이트를 한 번의 `cargo publish --dry-run -p …`로 검사한다(아직 올라가지 않은 서로를 찾을 수 있도록). 실제 게시는 순서대로 하나씩 한다. 루트 `saseon`의 `include`는 `src/**/*.rs`로 좁혀 스냅숏을 싣지 않는다.
- D2: semver 워크플로(`.github/workflows/semver.yml`)는 만들어 두었고, 0.6.0이 crates.io에 오른 뒤부터 그걸 기준으로 비교한다.
- D7: `[patch.crates-io]`를 빼고 crates.io의 gpui 0.3.0으로 `cargo check --workspace --all-targets`가 통과했다. 포크에만 있는 API는 쓰지 않는다.
- E1: AGENTS.md에서 Burrow의 `AGENTS.md`를 가리키는 깨끗한 코드 규칙은 그대로 두었다(규칙 자체가 그 줄에 다 적혀 있다).
- E2: bunny-holes `CLAUDE.md`의 커밋은 그 저장소 관례대로 한국어 `docs:` 메시지로 로컬에만 했다.
- E4: 사이트의 추출기는 새 경로(`theme/src/`, `assets/src/`, `core/src/`)를 읽는다. 부품 예시는 예시별 함수가 없으면 `prepare`와 `draw` 전체를 보인다. 메시지 파일에 겹쳐 있던 키(`colour_success` 등)는 뒤의 값으로 하나가 되었다.
- 7.2: 예전 부품의 장면은 툴팁 하나 말고 그대로다. 툴팁 라벨 시험 장면은 상자가 100px에서 글자 폭 69px로 줄었다: 시험 틀이 base Tooltip 없이 라벨을 늘이던 것이 사라진 것이고, 실제 툴팁은 원래 글자 폭이다. 갤러리 장면에서 창 밖으로 잘린 카드 두 개가 72px 길어졌다(창 안의 그림은 같다). 바뀐 것은 B7·B8에 적은 접근성 트리와 상자다: 슬라이더의 f32 step·value와 키 동작, 대화상자의 modal 표시가 base 호스트로 옮긴 것, 툴팁 노드. 대비 표는 바뀌지 않았다.
- 7.2: 툴팁 노드가 이름 없이 보여서 라벨의 글자를 정적 글(`Label value=…`)로 읽히게 고쳤다. Tag 시험은 같은 글자의 태그가 한 부모 안에 겹쳐 접근성 id가 부딪쳤다. 시험의 줄마다 id를 주고 Tag 문서에 "같은 글자의 태그는 id 있는 부모에 둔다"를 적었다.
- 7.2: base 달력의 날짜는 `aria_label`만 있고 역할이 없어 접근성 트리에 나오지 않는다(Calendar, 열린 DatePicker). saseon에서 고칠 수 없는 base의 한계다. HoverCard의 폭은 Kit처럼 앱이 정한다(긴 글은 앱이 폭을 주어야 줄이 바뀐다).
- 7.2: core로 옮긴 `window::shape` 시험의 예전 스냅숏 두 개(`src/window/snapshots/`)는 아무 시험도 읽지 않아 지웠다(core의 것과 내용이 같다).
- 7.1: clippy는 대부분 `--fix`로, 나머지는 손으로 고쳤다. 밑줄 필드는 이름을 바꿨고, Kit 빌더 플래그가 많은 구조체(`ButtonGroup`, `SidebarMenuItem`)와 인자가 많은 `checkbox::indicator`는 `#[expect]`에 이유를 적었다. Kit에서 복사한 `list_rows` 시험도 Kit 그대로 두려고 `#[expect]`했다.
- 7.1: 사이트의 API 표는 saseon 자신의 impl이 없는 타입(base 재수출, 매크로가 만드는 타입, 트레이트)을 `table: false`로 표시해 건너뛴다. saseon의 트레이트(`ScrollableElement`)는 그 메서드를 표로 보인다. 표가 하나도 없는 부품(Resizable)은 "타입은 동작 층의 것"이라는 문장(`part_api_none`)을 보인다.
- 7.3: `cargo xtask compare v0.5.0`은 처음에 실패했다. 기준 worktree와 이 checkout이 target 하나를 같이 써서, 이름과 버전이 같은 saseon-kit을 Cargo가 기준의 빌드로 여겼다. compare가 기준을 `target/compare-base`에 따로 빌드하게 고쳤다. 다시 돌리니 세 Scheme × 두 모습 모두 v0.5.0과 바이트까지 같았다(갤러리 Examples 화면은 예전 부품만 그린다). 그래서 바뀐 그림은 없다.
- 7.4: macOS·iOS(iPhone 18 Pro Max 시뮬레이터)는 이 Mac에서 찍었다. Linux는 able-tei WSL(Ubuntu 24.04, Xvfb·lavapipe)에서, Windows는 desktop-xiyo의 로그인 세션에서 작업 스케줄러(`/IT`)로 찍었다. Windows 그림은 예전처럼 960×870이다.
