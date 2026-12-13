<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  const principles = [
    [m.lines(), m.lines_note()],
    [m.corners(), m.corners_note()],
    [m.signal(), m.signal_note()],
    [m.symbols(), m.symbols_note()],
    [m.space(), m.space_note()],
  ];
</script>

<Section id="principles" title={m.principles()}>
  <div class="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-4">
    {#each principles as [title, text] (title)}
      <Panel as="article" marks class="px-6 py-5.5">
        <h3 class="mt-1.5 mb-2 font-display text-[22px] leading-tight font-semibold">{title}</h3>
        <p class="text-[15px] text-muted">{text}</p>
      </Panel>
    {/each}
  </div>
</Section>
