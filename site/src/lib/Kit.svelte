<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { parts } from "./parts.ts";
  import Section from "./Section.svelte";

  let { numeral }: { numeral: string } = $props();

  const answered = parts.filter((part) => part.kit).length;

  const terms = [
    [m.kit_structure(), m.kit_structure_note()],
    [m.kit_code(), m.kit_code_note()],
    [m.kit_design(), m.kit_design_note()],
    [m.kit_apart(), m.kit_apart_note()],
  ];
</script>

<!-- What saseon owes GPUI Kit and what it does not, plainly: a ledger of two columns. -->
<Section id="kit" {numeral} title={m.kit_title()} lede={m.kit_lede({ answered, count: parts.length })}>
  <dl class="mt-10 grid gap-x-10 border-t border-faint sm:grid-cols-2">
    {#each terms as [term, note] (term)}
      <div class="border-b border-faint py-6">
        <dt class="font-display text-[17px] font-semibold">{term}</dt>
        <dd class="mt-2 max-w-[52ch] text-[15px] leading-[1.65] text-muted [&_code]:text-ink">{note}</dd>
      </div>
    {/each}
  </dl>
</Section>
