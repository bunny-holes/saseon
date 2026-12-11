<script lang="ts">
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
  import Shot from "./Shot.svelte";

  const desktop = { width: 1920, height: 1740 };
</script>

<Section id="platforms" title="어디서나 / platforms">
  <Note>
    갤러리 앱 하나(<code>gallery/</code>)를 다섯 곳에서 그렸습니다. 앱 코드는 같고, 달라지는 것은 GPUI가 고르는 플랫폼
    층뿐입니다. 그림은 이 페이지처럼 시스템의 밝음·어둠을 따릅니다.
  </Note>

  <!-- On a wide window the phone stays in the middle while the desktops pass it at two depths, over a hatched band that
       moves the other way. -->
  <div
    class="relative isolate mt-7 grid gap-x-7 gap-y-10 py-8 depth-stage sm:grid-cols-2 lg:grid-cols-[minmax(0,1fr)_clamp(170px,19vw,230px)_minmax(0,1fr)]"
  >
    <div
      aria-hidden="true"
      class="absolute -inset-x-[2vw] inset-y-[16%] -z-10 bg-[repeating-linear-gradient(135deg,var(--color-faint)_0_1px,transparent_1px_10px)] -drift-1"
    ></div>
    <Shot
      name="ios"
      label="iOS"
      on="iOS 시뮬레이터"
      caption="iOS 27.3 시뮬레이터 · Metal · 3배"
      width={1320}
      height={2868}
      device="phone"
      class="w-[min(220px,60%)] justify-self-center sm:col-span-2 lg:sticky lg:top-[max(24px,50vh-300px)] lg:col-span-1 lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:w-auto lg:self-start lg:justify-self-stretch"
    />
    <Shot
      name="macos"
      label="macOS"
      on="macOS"
      caption="Metal · Core Text · 2배, 창과 같은 렌더러로 창 없이"
      device="mac"
      {...desktop}
      class="drift-0.5 lg:col-start-1 lg:row-start-1"
    />
    <Shot
      name="windows"
      label="Windows"
      on="Windows"
      caption="Windows 11 · Direct3D 11 · DirectWrite · 100% 배율"
      device="windows"
      width={960}
      height={870}
      class="drift-1.5 lg:col-start-3 lg:row-start-1"
    />
    <Shot
      name="linux"
      label="Linux"
      on="Linux"
      caption="Ubuntu 24.04 · X11 (Xvfb) · wgpu, Mesa 소프트웨어 드라이버 · 2배"
      device="linux"
      {...desktop}
      class="drift-0.5 lg:col-start-1 lg:row-start-2"
    />
    <Shot
      name="web"
      label="Web"
      on="웹 브라우저"
      caption="Chrome · wasm · WebGL2 · 2배"
      device="browser"
      title="saseon.xiyo.dev/gallery/"
      {...desktop}
      live
      class="drift-1.5 lg:col-start-3 lg:row-start-2"
    />
  </div>

  <Panel class="mt-6 flex flex-wrap items-center justify-between gap-x-8 gap-y-4 px-6 py-5.5">
    <div>
      <p class="micro">live / wasm</p>
      <p class="mt-1.5 max-w-160 text-[15px] text-muted">
        웹 판은 이 사이트에서 바로 돌아갑니다. GPUI가 캔버스 하나에 그리고, WebGPU가 없으면 WebGL2로 그립니다. 처음 한 번
        15MB를 받습니다.
      </p>
    </div>
    <a class="cmd cmd-primary" href="gallery/">웹에서 실행 <span aria-hidden="true">→</span></a>
  </Panel>
</Section>
