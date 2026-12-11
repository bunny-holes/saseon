<script lang="ts">
  import type { Glyph } from "./source";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let { glyphs }: { glyphs: Glyph[] } = $props();
</script>

<Section id="icons" title="아이콘 / icons">
  <Note>
    24단위 정사각형에 1.25단위 선, 사각 끝과 각진 이음. <code>assets::Icon</code>으로 고르고, 색은 글자색을 따릅니다.
  </Note>
  <Panel as="ul" class="mt-4 grid grid-cols-[repeat(auto-fill,minmax(110px,1fr))] gap-1 p-6">
    {#each glyphs as glyph (glyph.name)}
      <li class="flex flex-col items-center gap-2.5 px-1.5 pt-4 pb-3 text-xs hover:bg-panel2">
        <!-- The repository's own SVG files, read at build time. -->
        <span class="size-7 text-ink [&>svg]:size-full" aria-hidden="true">{@html glyph.svg}</span>
        <code class="text-muted">{glyph.name}</code>
      </li>
    {/each}
  </Panel>
</Section>
