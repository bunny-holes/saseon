<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Marks from "./Marks.svelte";
  import Section from "./Section.svelte";

  const shape = "relative h-21 w-30";

  let { numeral }: { numeral: string } = $props();
</script>

{#snippet tile(name: string, what: string, art: import("svelte").Snippet)}
  <figure class="m-0 border border-hair bg-panel">
    <div class="grid h-35 place-items-center border-b border-hair">{@render art()}</div>
    <figcaption class="flex flex-col gap-0.5 px-3.5 py-2.5 text-sm text-muted">
      <code class="text-ink">{name}</code>{what}
    </figcaption>
  </figure>
{/snippet}

{#snippet ring(name: string, art: import("svelte").Snippet)}
  <span class="flex flex-col items-center gap-2.5 text-xs text-muted">
    <svg viewBox="0 0 24 24" class="size-11 overflow-visible fill-none stroke-ink">{@render art()}</svg>
    <code>{name}</code>
  </span>
{/snippet}

{#snippet plate()}<div class="{shape} border border-ink bg-panel cut-tr-22"></div>{/snippet}
{#snippet dashed()}<div class="{shape} border border-dashed border-hair"></div>{/snippet}
{#snippet hatched()}<div class="{shape} hatch border border-hair cut-tr-22"></div>{/snippet}
{#snippet field()}<div class="h-full w-full dots-6"></div>{/snippet}
{#snippet marked()}<div class="{shape} border border-hair cut-tr-14"><Marks /></div>{/snippet}
{#snippet focus()}<span class="cmd cmd-line outline-[1.5px] outline-offset-3 outline-accent outline-solid">{m.focus()}</span>{/snippet}
{#snippet live()}<circle cx="12" cy="12" r="8" /><circle class="fill-ink stroke-none" cx="12" cy="12" r="2.5" />{/snippet}
{#snippet offline()}<circle class="opacity-75 [stroke-dasharray:2.5_2.5]" cx="12" cy="12" r="7.5" />{/snippet}
{#snippet empty()}<circle class="opacity-75" cx="12" cy="12" r="3" />{/snippet}
{#snippet found()}
  <circle class="origin-center animate-sweep stroke-accent [transform-box:fill-box]" cx="12" cy="12" r="10" />
  <circle class="stroke-accent" cx="12" cy="12" r="4.5" />
{/snippet}
{#snippet rings()}
  <div class="flex w-full items-center justify-around px-3">
    {@render ring("live_ring", live)}
    {@render ring("offline_ring", offline)}
    {@render ring("empty_ring", empty)}
    {@render ring("NewRing", found)}
  </div>
{/snippet}

<Section id="draw" {numeral} title={m.drawing()}>
  <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-4">
    {@render tile("draw::plate", m.draw_plate(), plate)}
    {@render tile("draw::edged_plate", m.draw_edged_plate(), dashed)}
    {@render tile("draw::hatch", m.draw_hatch(), hatched)}
    {@render tile("draw::field", m.draw_field(), field)}
    {@render tile("draw::marks_inside_plate", m.draw_marks_inside_plate(), marked)}
    {@render tile("draw::focus_ring", m.draw_focus_ring(), focus)}
    {@render tile("draw", m.draw_rings(), rings)}
  </div>
</Section>
