<script lang="ts">
  import Colour from "#lib/Colour.svelte";
  import Drawing from "#lib/Drawing.svelte";
  import Hero from "#lib/Hero.svelte";
  import Icons from "#lib/Icons.svelte";
  import Modules from "#lib/Modules.svelte";
  import Platforms from "#lib/Platforms.svelte";
  import Principles from "#lib/Principles.svelte";
  import Type from "#lib/Type.svelte";
  import Use from "#lib/Use.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head>
  <title>saseon · 사선, GPUI를 위한 선 언어</title>
  <meta
    name="description"
    content="사선(saseon)은 GPUI 앱을 위한 선 언어입니다. 1px 선, 45도로 깎은 모서리, 십자 표식, 빗금, 주황 하나. 테마 토큰과 그리기, 글꼴과 아이콘, 작은 컨트롤을 담은 Rust 크레이트로 macOS, Windows, Linux, iOS, 웹에서 같은 모습으로 그리고, Tailwind CSS와 Skeleton으로 웹 페이지에도 씁니다."
  />
</svelte:head>

<main class="mx-auto max-w-300 px-[max(4vw,16px)] pt-[clamp(28px,4vw,64px)] pb-12">
  <Hero version={data.version} />
  <Platforms />
  <Principles />
  <Colour ramps={data.ramps} pairings={data.pairings} palettes={data.palettes} />
  <Type />
  <Drawing />
  <Icons glyphs={data.glyphs} />
  <Modules />
  <Use code={data.code} />
  <footer class="micro mt-18 flex flex-wrap gap-x-7 gap-y-2 border-t border-hair pt-4.5 [&_a]:link">
    <span>MIT OR Apache-2.0</span>
    <span>글꼴 OFL-1.1</span>
    <span><a href="https://github.com/bunny-holes/burrow">Burrow</a>에서 나왔습니다</span>
    <span><a href="https://github.com/bunny-holes/saseon">GitHub</a></span>
  </footer>
</main>
