<script lang="ts">
  import Code from "./Code.svelte";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
  import Step from "./Step.svelte";

  let {
    code,
  }: {
    code: {
      dependencies: string;
      run: string;
      main: string;
      look: string;
      card: string;
      controls: string;
      webInstall: string;
      webImports: string;
    };
  } = $props();

  const run = "cargo run -p saseon-gallery";
  const linuxPackages =
    "sudo apt install build-essential pkg-config clang cmake libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev libvulkan1 mesa-vulkan-drivers";
</script>

<Section id="use" title="쓰기 / use">
  <Note>
    아래 Rust 코드는 페이지를 만들 때 갤러리 앱의 소스에서 그대로 읽어 옵니다. <code>scripts/check.sh</code>가 매번
    컴파일하고 clippy로 검사하는 코드입니다.
  </Note>
  <ol class="mt-5 grid gap-9">
    <Step number="01" label="의존성" title="GPUI와 같은 판으로">
      {#snippet text()}
        사선은 GPUI를 정확한 판(<code>=0.3.0</code>)으로 묶으니, 앱도 같은 판을 씁니다. <code>gpui_platform</code>이 빌드
        대상에 맞춰 macOS, Windows, Linux, iOS, 웹 가운데 하나를 고릅니다.
      {/snippet}
      <Code file="Cargo.toml" code={code.dependencies} />
    </Step>

    <Step number="02" label="앱 열기" title="어디서나 같은 run">
      {#snippet text()}
        <code>Assets</code>는 아이콘을, <code>load_fonts</code>는 글꼴 셋을 바이너리에서 올립니다. 데스크톱과 iOS는
        <code>main</code>에서, 웹은 브라우저가 모듈을 읽을 때 같은 <code>run</code>을 부릅니다.
      {/snippet}
      <Code file="gallery/src/lib.rs" code={code.run} />
      <Code file="gallery/src/main.rs · macOS, Windows, Linux, iOS" code={code.main} />
    </Step>

    <Step number="03" label="밝음·어둠" title="시스템을 따라">
      {#snippet text()}
        테마는 전역 하나입니다. <code>follow_look</code>이 창의 모양을 따라 전역을 바꾸고 다시 그리니, 부품마다 할 일이
        없습니다. 설정에서 밝음·어둠을 고르게 하는 앱은 <code>hold_look</code>으로 고른 모양을 붙들고, <code>None</code>을
        넘겨 다시 시스템을 따르게 합니다. iOS에서는 상태 막대의 글자색도 테마를 따라 바꿉니다. <code>SASEON_APPEARANCE</code>는 시스템을 건드리지
        않고 두 모양을 찍으려고, <code>SASEON_SCHEME</code>은 다른 색 구성으로 그려 보려고 둔 것입니다.
      {/snippet}
      <Code file="src/theme.rs · gallery/src/lib.rs" code={code.look} />
    </Step>

    <Step number="04" label="그리기" title="판을 깔고, 부품을 얹고">
      {#snippet text()}
        깎은 판은 <code>relative</code> 상자의 첫 자식으로 둡니다. 부품은 테마를 전역에서 읽으니, 넘길 것은 글과 상태뿐입니다.
      {/snippet}
      <Code file="gallery/src/gallery.rs" code={code.card} />
      <Code file="gallery/src/gallery.rs" code={code.controls} />
    </Step>

    <Step number="05" label="플랫폼" title="다섯 곳에서 돌리기">
      {#snippet text()}
        데스크톱 셋은 <code>cargo run</code> 하나로 됩니다. iOS는 앱 묶음을, 웹은 wasm과 그 자바스크립트를 만드는 단계가 하나
        더 있습니다.
      {/snippet}
      <Panel class="table-wrap px-4.5 py-1.5">
        <table
          class="table text-sm [&_code]:text-ink [&_tbody_th]:font-display [&_tbody_th]:text-base [&_tbody_th]:font-semibold [&_tbody_th]:whitespace-nowrap [&_td]:text-muted [&_td,&_th]:border-faint [&_td,&_th]:px-2.5 [&_td,&_th]:py-3 [&_td,&_th]:text-left [&_td,&_th]:align-top [&_tbody_tr]:border-t [&_thead]:border-0"
        >
          <thead>
            <tr class="[&>th]:micro">
              <th scope="col">플랫폼</th>
              <th scope="col">준비</th>
              <th scope="col">실행</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <th scope="row">macOS</th>
              <td>Xcode 명령줄 도구</td>
              <td><code>{run}</code></td>
            </tr>
            <tr>
              <th scope="row">Windows</th>
              <td>Visual Studio Build Tools (MSVC)</td>
              <td><code>{run}</code></td>
            </tr>
            <tr>
              <th scope="row">Linux</th>
              <td>Ubuntu 24.04에서 이 패키지로 빌드했습니다. <code>{linuxPackages}</code></td>
              <td><code>{run}</code></td>
            </tr>
            <tr>
              <th scope="row">iOS</th>
              <td>Xcode, <code>rustup target add aarch64-apple-ios-sim</code></td>
              <td>
                <code>scripts/gallery-ios.sh install</code>, 그다음
                <code>xcrun simctl launch booted dev.xiyo.saseon.gallery</code>
              </td>
            </tr>
            <tr>
              <th scope="row">Web</th>
              <td>
                <code>rustup target add wasm32-unknown-unknown</code>,
                <code>cargo install wasm-bindgen-cli --version 0.2.130</code>
              </td>
              <td><code>scripts/gallery-web.sh</code>, 그다음 <code>target/web</code>을 아무 정적 서버로</td>
            </tr>
          </tbody>
        </table>
      </Panel>
    </Step>

    <Step number="06" label="웹 페이지" title="같은 선을 Tailwind로">
      {#snippet text()}
        같은 선 언어가 Tailwind CSS v4와 Skeleton v5용으로도 있습니다. 팔레트(<code>theme.css</code>)와 토큰·유틸리티(<code
          >line.css</code
        >)를 가져오면 <code>bg-panel</code>, <code>text-ink</code>, <code>cut-tr-14</code>, <code>hatch</code>,
        <code>cmd</code> 같은 클래스를 씁니다. 이 페이지와 Burrow의 시안이 이것으로 그렸습니다.
      {/snippet}
      <Code file="셸" code={code.webInstall} />
      <Code file="이 페이지의 src/routes/layout.css" code={code.webImports} />
    </Step>
  </ol>
  <Note>
    iOS 앱은 <code>Info.plist</code>에서 장면 대리자를 GPUI의 <code>GPUIIosSceneDelegate</code>로 둡니다
    (<code>gallery/ios</code>). 웹은 <code>gpui_platform</code>의 기본 기능 <code>multithreaded</code>를 끄면 안정판 Rust로
    빌드되고, 페이지에 교차 출처 격리가 필요 없습니다. 글꼴은 페이지가 직접 올립니다: 이 페이지는 크레이트의
    <code>assets/fonts</code>를 씁니다.
  </Note>
</Section>
