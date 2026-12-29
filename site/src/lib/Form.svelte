<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import type { FormStep } from "./source";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let {
    numeral,
    cuts,
    lifts,
    strokes,
    paces,
  }: {
    numeral: string;
    cuts: FormStep[];
    lifts: FormStep[];
    strokes: FormStep[];
    paces: FormStep[];
  } = $props();

  const uses: Record<string, string> = {
    Key: m.form_key(),
    Row: m.form_row(),
    Plate: m.form_plate(),
    Window: m.form_window(),
    Float: m.form_float(),
    Dialog: m.form_dialog(),
    Hair: m.form_hair(),
    Line: m.form_line(),
    Mark: m.form_mark(),
    Bar: m.form_bar(),
    Wall: m.form_wall(),
    Answer: m.form_answer(),
    Settle: m.form_settle(),
    Slide: m.form_slide(),
    Turn: m.form_turn(),
    Sweep: m.form_sweep(),
  };

  // Each cut on what it is cut from, by the utilities of line.css.
  const plates: Record<string, string> = {
    Key: "h-9 w-24 cut-tr-key",
    Row: "h-14 w-40 cut-tr-row",
    Plate: "h-28 w-44 cut-tr-plate",
    Window: "h-28 w-44 cut-tr-window cut-bl-window",
  };

  // Each shadow under what casts it, with room for it before the words. No veil darkens this page, so a dialog's is as
  // light as the other.
  const floats: Record<string, string> = {
    Float: "h-14 w-40 mb-2.5 cut-tr-row lift-float",
    Dialog: "h-28 w-44 mb-4 cut-tr-plate lift-dialog [--deep-shadow:var(--shadow)]",
  };

  // Every name here must be described before the page builds.
  function described(record: Record<string, string>, name: string): string {
    const text = record[name];
    if (!text) throw new Error(`Form.svelte: the step ${name} is not described`);
    return text;
  }
</script>

{#snippet step(scale: string, { name, value }: FormStep, unit: string)}
  <code class="text-ink">{scale}::{name}</code>
  <span class="tabular-nums">{value}{unit}</span>
  <span>{described(uses, name)}</span>
{/snippet}

<Section id="form" {numeral} title={m.form()} lede={m.form_lede()}>
  <div class="mt-10 grid gap-4">
    <Panel class="flex flex-wrap items-end gap-x-6 gap-y-7 px-6 py-6">
      {#each cuts as cut (cut.name)}
        <figure class="m-0 grid gap-2.5">
          <div class={["bg-plate", described(plates, cut.name)]}></div>
          <figcaption class="grid gap-0.5 text-sm text-muted">{@render step("Chamfer", cut, "px")}</figcaption>
        </figure>
      {/each}
    </Panel>
    <Panel class="flex flex-wrap items-end gap-x-10 gap-y-7 px-6 py-6">
      {#each lifts as lift (lift.name)}
        <figure class="m-0 grid gap-2.5">
          <div class={["border border-ink bg-panel", described(floats, lift.name)]}></div>
          <figcaption class="grid gap-0.5 text-sm text-muted">{@render step("Lift", lift, "px")}</figcaption>
        </figure>
      {/each}
    </Panel>
    <div class="grid gap-4 md:grid-cols-2">
      <Panel class="grid content-start gap-4 px-6 py-6">
        {#each strokes as stroke (stroke.name)}
          <div class="grid gap-1.5 text-sm text-muted">
            <div class="w-full bg-ink" style:height="var(--stroke-{stroke.name.toLowerCase()})"></div>
            <p class="flex flex-wrap gap-x-3">{@render step("Stroke", stroke, "px")}</p>
          </div>
        {/each}
      </Panel>
      <Panel class="grid content-start gap-4 px-6 py-6">
        {#each paces as pace (pace.name)}
          <div class="grid gap-1.5 text-sm text-muted">
            <div class="h-0.5 max-w-full bg-ink" style:width="{pace.value / 20}%"></div>
            <p class="flex flex-wrap gap-x-3">{@render step("Pace", pace, "ms")}</p>
          </div>
        {/each}
      </Panel>
    </div>
  </div>
</Section>
