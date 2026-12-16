<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import type { Glyph } from "./source";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let { numeral, glyphs }: { numeral: string; glyphs: Glyph[] } = $props();
</script>

<Section id="icons" {numeral} title={m.icons()}>
  <Note>
    <ParaglideMessage message={m.icons_note} {term} />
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
