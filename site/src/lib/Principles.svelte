<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Section from "./Section.svelte";

  let { numeral }: { numeral: string } = $props();

  const principles = [
    [m.lines(), m.lines_note()],
    [m.corners(), m.corners_note()],
    [m.signal(), m.signal_note()],
    [m.symbols(), m.symbols_note()],
    [m.space(), m.space_note()],
  ];
</script>

<Section id="principles" {numeral} title={m.principles()} lede={m.principles_lede()}>
  <ol class="mt-10 grid border-t border-faint">
    {#each principles as [title, text], index (title)}
      <li class="grid gap-x-8 gap-y-1.5 border-b border-faint py-6 sm:grid-cols-[3rem_12rem_minmax(0,1fr)]">
        <span class="micro tabular-nums" aria-hidden="true">{String(index + 1).padStart(2, "0")}</span>
        <h3 class="font-display text-[19px] leading-snug font-semibold">{title}</h3>
        <p class="max-w-[60ch] text-[16px] leading-[1.65] text-muted">{text}</p>
      </li>
    {/each}
  </ol>
</Section>
