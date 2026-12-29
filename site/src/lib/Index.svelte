<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import { parts } from "./parts.ts";
  import Section from "./Section.svelte";

  let { numeral }: { numeral: string } = $props();

  // Every part by the name of its first type, under the letter it starts with, as the index at the back of a book.
  const letters = Object.entries(
    Object.groupBy(
      parts
        .map((part) => ({ part, name: part.types[0]?.type ?? part.name }))
        .toSorted((a, b) => a.name.localeCompare(b.name, "en")),
      ({ name }) => name[0] ?? "",
    ),
  );
</script>

<Section id="index" {numeral} title={m.index_title()} lede={m.index_lede({ count: parts.length })}>
  <div class="mt-10 columns-2 gap-x-6 sm:columns-3 sm:gap-x-10 xl:columns-4">
    {#each letters as [letter, entries] (letter)}
      <section class="mb-7 break-inside-avoid" aria-label={letter}>
        <p class="mb-2 font-display text-[15px] font-semibold text-ink" aria-hidden="true">{letter}</p>
        <ul class="grid gap-1.5 text-[15px]">
          {#each entries ?? [] as { part, name } (part.name)}
            <li class="flex items-baseline gap-2">
              <a class="text-ink decoration-accent underline-offset-3 hover:underline" href={localizeHref(`/parts/${part.name}/`)}>{name}</a>
              {#if part.types.length > 1}<span class="shrink-0 text-[13px] text-muted tabular-nums">+{part.types.length - 1}</span>{/if}
              {#if !part.kit}<span class="size-1.5 shrink-0 translate-y-[-2px] rotate-45 border border-ink" title={m.part_own_short()}></span>{/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  </div>
  <p class="mt-4 flex flex-wrap items-baseline gap-x-6 gap-y-2 border-t border-faint pt-5 text-[14px] text-muted">
    <span class="flex items-center gap-2"><span class="size-1.5 rotate-45 border border-ink" aria-hidden="true"></span>{m.index_own()}</span>
    <a class="link" href={localizeHref("/parts/")}>{m.index_all()} <span aria-hidden="true">→</span></a>
  </p>
</Section>
