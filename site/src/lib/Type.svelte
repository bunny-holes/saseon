<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let { numeral }: { numeral: string } = $props();
</script>

<Section id="type" {numeral} title={m.type_heading()}>
  <Panel class="grid gap-5.5 px-6 py-5.5">
    <div class="grid gap-1.5">
      <p class="micro">{m.display()}</p>
      <p class="font-display text-[clamp(32px,5vw,48px)] leading-[1.1] font-semibold">{m.display_sample()}</p>
    </div>
    <div class="grid gap-1.5">
      <p class="micro">{m.sans()}</p>
      <p class="text-[clamp(20px,3vw,28px)] leading-[1.3]">
        <span class="font-normal">{m.keyboard()}</span>
        <span class="font-medium">{m.mouse()}</span>
        <span class="font-semibold">{m.desk()}</span>
      </p>
    </div>
    <div class="grid gap-1.5">
      <p class="micro">{m.mono()}</p>
      <p class="font-mono text-[17px] leading-[1.4]">
        {m.mono_sample()} <span class="micro text-ink">{m.algorithm()}</span>
      </p>
    </div>
  </Panel>
  <Note>
    <ParaglideMessage message={m.type_note} {term} />
  </Note>
</Section>
