<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
  import type { TextStep } from "./source";

  let { numeral, steps, lettering }: { numeral: string; steps: TextStep[]; lettering: string[] } = $props();

  // A font for each job, by the name of its constant, and the line each step is shown in.
  const jobs = [
    { family: "STENCIL", face: m.stencil(), job: m.type_stencil() },
    { family: "DISPLAY", face: m.display(), job: m.type_display() },
    { family: "SANS", face: m.sans(), job: m.type_sans() },
    { family: "MONO", face: m.mono(), job: m.type_mono() },
  ];
  const lines: Record<string, [step: string, line: string]> = {
    Sign: ["step-sign", m.type_sign()],
    Figure: ["step-figure", "7.2 98% 12:45"],
    Name: ["step-name", m.display_sample()],
    Heading: ["step-heading", m.display_sample()],
    Banner: ["step-banner", m.display_sample()],
    Small: ["step-small", m.type_small()],
    Label: ["step-label", m.type_label()],
    Body: ["step-body", m.type_body()],
    Strong: ["step-strong", m.type_strong()],
    Lead: ["step-lead", m.type_lead()],
    Title: ["step-title", m.type_title()],
    Mono: ["step-mono", m.mono_sample()],
    Value: ["step-value", "10.0.1.24:24800"],
  };

  // Every step has a line to show it, and its font a job, or the page does not build.
  const shown = $derived(
    jobs.map((job) => ({
      ...job,
      steps: steps
        .filter((step) => step.family === job.family)
        .map((step) => {
          const line = lines[step.name];
          if (!line) throw new Error(`Type.svelte: the step ${step.name} has no line`);
          return { ...step, shown: line };
        }),
    })),
  );
</script>

<Section id="type" {numeral} title={m.type_heading()} lede={m.type_lede()}>
  <div class="mt-10 grid gap-4">
    <Panel class="grid divide-y divide-faint">
      {#each shown as { family, face, job, steps } (family)}
        <div class="grid gap-x-10 gap-y-6 px-6 py-7 md:grid-cols-[12rem_minmax(0,1fr)]">
          <div>
            <p class="micro">{face}</p>
            <p class="mt-2 text-[14px] leading-normal text-muted">{job}</p>
          </div>
          <div class="grid content-start gap-5">
            {#each steps as { name, size, line, shown: [step, words] } (name)}
              <div class="grid gap-1">
                <p class={[step, "wrap-anywhere"]}>{words}</p>
                <p class="text-sm text-muted">
                  <code class="text-ink">Step::{name}</code> <span class="tabular-nums">{size}/{line}</span>
                </p>
              </div>
            {/each}
          </div>
        </div>
      {/each}
    </Panel>
    <Panel class="px-6 py-7">
      <p class="micro">{m.type_letters()}</p>
      <div class="mt-5 grid gap-4 font-stencil font-bold wrap-anywhere" role="img" aria-label={m.type_letters()}>
        {#each lettering as letters, at (letters)}
          <p class={at < 3 ? "text-[clamp(30px,5vw,50px)] leading-[1.2]" : "text-[24px] leading-[1.6] tracking-[0.16em]"}>{letters}</p>
        {/each}
      </div>
    </Panel>
  </div>
  <Note>
    <ParaglideMessage message={m.type_note} {term} />
  </Note>
</Section>
