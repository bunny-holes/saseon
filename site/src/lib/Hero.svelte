<script lang="ts">
  let { version }: { version: string } = $props();
</script>

<header class="grid items-center gap-8 md:grid-cols-[minmax(0,1fr)_minmax(0,480px)]">
  <div>
    <p class="micro">Bunny Holes / saseon / {version}</p>
    <h1 class="mt-4.5 font-display text-[clamp(56px,9vw,104px)] leading-none font-semibold tracking-[0.02em]">
      <span class="inline-block bg-accent pt-3.5 pr-10 pb-2.5 pl-7 text-onaccent cut-br-30">SASEON</span>
    </h1>
    <p class="micro mt-4.5 flex items-center gap-3 text-ink">
      사선 <span class="h-px w-8 bg-ink"></span> line language <span class="h-1 w-10 bg-accent"></span> GPUI
    </p>
    <p class="mt-5.5 max-w-155 text-muted">
      사선(斜線)은 GPUI 앱을 위한 선 언어입니다. 회색 바탕 위에 1px 선을 긋고, 모서리를 45도로 깎고, 십자 표식과
      빗금을 두고, 주황 하나로만 신호를 줍니다. 테마 토큰과 그리기, 글꼴과 아이콘, 작은 컨트롤을 Rust 크레이트 하나에
      담았고, 같은 선 언어를 Tailwind CSS와 Skeleton으로 웹에서도 씁니다.
    </p>
    <nav class="mt-6 flex flex-wrap gap-2.5" aria-label="바로 가기">
      <a class="cmd cmd-primary" href="https://github.com/bunny-holes/saseon">GitHub</a>
      <a class="cmd cmd-line" href="gallery/">웹에서 실행 <span aria-hidden="true">→</span></a>
      <a class="cmd cmd-line" href="draft/">시안 보기 <span aria-hidden="true">→</span></a>
    </nav>
  </div>

  <!-- The grid, the diagonals and the rings rise at three speeds as the page scrolls. -->
  <svg class="h-auto w-full max-w-120 overflow-visible" viewBox="0 0 480 300" aria-hidden="true">
    <g class="rise-24 stroke-hair [stroke-dasharray:3_3]">
      <line x1="0" y1="60" x2="480" y2="60" />
      <line x1="0" y1="150" x2="480" y2="150" />
      <line x1="0" y1="240" x2="480" y2="240" />
      <line x1="90" y1="0" x2="90" y2="300" />
      <line x1="240" y1="0" x2="240" y2="300" />
      <line x1="390" y1="0" x2="390" y2="300" />
    </g>
    <g class="rise-72">
      <line class="stroke-ink" x1="0" y1="330" x2="330" y2="0" />
      <line class="stroke-accent stroke-2" x1="90" y1="240" x2="240" y2="90" />
    </g>
    <g class="rise-140 fill-ground stroke-[1.5]">
      <circle class="stroke-hair" cx="90" cy="240" r="7" />
      <circle class="stroke-ink" cx="165" cy="165" r="16" />
      <circle class="fill-ink stroke-none" cx="165" cy="165" r="5" />
      <circle class="stroke-ink stroke-3" cx="240" cy="90" r="22" />
      <circle class="fill-accent stroke-none" cx="240" cy="90" r="7" />
      <circle class="origin-center animate-sweep stroke-accent [transform-box:fill-box]" cx="390" cy="150" r="20" />
      <circle class="stroke-accent" cx="390" cy="150" r="9" />
      <circle class="stroke-muted [stroke-dasharray:4_4]" cx="390" cy="240" r="15" />
    </g>
  </svg>
</header>
