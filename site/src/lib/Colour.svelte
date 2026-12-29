<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import type { Pairing, Scheme } from "./source";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let { numeral, schemes, pairings, tokens }: { numeral: string; schemes: Scheme[]; pairings: Pairing[]; tokens: Pairing[] } = $props();

  const looks: Record<string, string> = {
    saseon: m.colour_saseon(),
    silseon: m.colour_silseon(),
    gwangseon: m.colour_gwangseon(),
    jikseon: m.colour_jikseon(),
    gokseon: m.colour_gokseon(),
    neungseon: m.colour_neungseon(),
  };

  const roles: Record<string, string> = {
    primary: m.colour_primary(),
    secondary: m.colour_secondary(),
    tertiary: m.colour_tertiary(),
    success: m.colour_success(),
    warning: m.colour_warning(),
    error: m.colour_error(),
    surface: m.colour_surface(),
  };

  const uses: Record<string, string> = {
    ground: m.colour_ground(),
    panel: m.colour_panel(),
    panel2: m.colour_panel2(),
    ink: m.colour_ink(),
    muted: m.colour_muted(),
    hair: m.colour_hair(),
    faint: m.colour_faint(),
    accent: m.colour_accent(),
    plate: m.colour_plate(),
    onplate: m.colour_onplate(),
    onaccent: m.colour_onaccent(),
    signal: m.colour_signal(),
    ring: m.colour_ring(),
    success: m.colour_success(),
    onsuccess: m.colour_onsuccess(),
    warning: m.colour_warning(),
    onwarning: m.colour_onwarning(),
    error: m.colour_error(),
    onerror: m.colour_onerror(),
    selection: m.colour_selection(),
  };

  // Every name here must be described before the page builds.
  function described(record: Record<string, string>, name: string, what: string): string {
    const text = record[name];
    if (!text) throw new Error(`Colour.svelte: ${what} ${name} has no description`);
    return text;
  }

  // line.css and Theme::new pair the same tokens out of the same shades, or the page does not build.
  let paired = $derived.by(() => {
    const unpaired = tokens.find(({ name }) => !pairings.some((pairing) => pairing.name === name));
    if (unpaired) throw new Error(`Colour.svelte: Theme::${unpaired.name} is not a token of line.css`);
    return pairings.map((pairing) => {
      const token = tokens.find(({ name }) => name === pairing.name);
      if (!token) throw new Error(`Colour.svelte: --${pairing.name} of line.css is not paired by Theme::new`);
      if (token.light !== pairing.light || token.dark !== pairing.dark)
        throw new Error(`Colour.svelte: --${pairing.name} is ${pairing.light}/${pairing.dark} in line.css, ${token.light}/${token.dark} in Theme::new`);
      return { ...pairing, use: described(uses, pairing.name, "token") };
    });
  });
</script>

{#snippet chip(colour: string)}
  <span class="flex items-center gap-2">
    <span class="h-5 w-7 shrink-0 border border-hair" style:background="var(--color-{colour})"></span>
    <code class="whitespace-nowrap">{colour}</code>
  </span>
{/snippet}

<Section id="colour" {numeral} title={m.colour()}>
  <Note>
    <ParaglideMessage message={m.schemes} {term} />
  </Note>
  <div class="mt-4 grid gap-4">
    {#each schemes as scheme (scheme.name)}
      <div data-theme={scheme.name}>
        <Panel class="px-6 py-5.5">
          <p class="micro"><span class="text-ink">{scheme.name}</span> · {described(looks, scheme.name, "scheme")}</p>
          <div class="mt-3.5 grid gap-2.5">
            {#each scheme.ramps as ramp (ramp.role)}
              <div class="grid gap-1.5 sm:grid-cols-[9rem_1fr] sm:items-center">
                <p class="micro text-[10.5px]">
                  <span class="text-ink">{ramp.role}</span>
                  {#if ramp.same}· {m.same_shades({ role: ramp.same })}{:else}· {described(roles, ramp.role, "role")}{/if}
                </p>
                <ol class="flex flex-wrap gap-px border border-hair bg-hair">
                  {#each ramp.shades as { shade, oklch } (shade)}
                    <!-- Each step in its own colour, its label in the contrast colour Skeleton pairs with it. -->
                    <li
                      class="flex h-12 min-w-14 flex-1 flex-col justify-between px-1.5 py-1"
                      style:background="var(--color-{ramp.role}-{shade})"
                      style:color="var(--color-{ramp.role}-contrast-{shade})"
                      title={oklch ? `oklch(${oklch})` : undefined}
                    >
                      <span class="font-mono text-[10px] leading-none">{shade}</span>
                      {#if !ramp.same}<code class="text-[9px] leading-tight">{oklch}</code>{/if}
                    </li>
                  {/each}
                </ol>
              </div>
            {/each}
          </div>
        </Panel>
      </div>
    {/each}
  </div>

  <details class="group mt-8 border-y border-faint">
    <summary class="flex cursor-pointer list-none items-baseline justify-between gap-6 py-4 text-[15px] text-ink [&::-webkit-details-marker]:hidden">
      {m.colour_details({ count: paired.length })}
      <span class="micro transition-transform group-open:rotate-45" aria-hidden="true">+</span>
    </summary>
  <Note>
    <ParaglideMessage message={m.pairings} {term} />
  </Note>
  <Panel class="mt-4 mb-6 overflow-x-auto px-6 py-3">
    <table class="w-full min-w-170 text-sm whitespace-nowrap">
      <thead>
        <tr class="text-left [&>th]:micro [&>th]:py-2.5 [&>th]:font-medium">
          <th scope="col">{m.token()}</th>
          <th scope="col">{m.light()}</th>
          <th scope="col">{m.dark()}</th>
          <th scope="col">{m.token_use()}</th>
        </tr>
      </thead>
      <tbody>
        {#each paired as token (token.name)}
          <tr class="border-t border-faint [&>td]:py-2 [&>th]:py-2">
            <th scope="row" class="text-left font-normal">
              <span class="flex items-center gap-2.5">
                <!-- Both looks in one swatch, split on the diagonal. -->
                <span
                  class="size-6 shrink-0 border border-hair"
                  style:background="linear-gradient(135deg, var(--color-{token.light}) 50%, var(--color-{token.dark}) 50%)"
                ></span>
                <code>{token.name}</code>
              </span>
            </th>
            <td>{@render chip(token.light)}</td>
            <td>{@render chip(token.dark)}</td>
            <td class="text-muted">{token.use}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </Panel>
  </details>
</Section>
