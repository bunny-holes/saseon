<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import PartLink from "./PartLink.svelte";
  import { parts, title } from "./parts.ts";
  import Section from "./Section.svelte";

  let { numeral }: { numeral: string } = $props();

  // Every part by its name, under the letter it starts with, as the index at the back of a book.
  const letters = Object.entries(
    Object.groupBy(
      parts
        .map((part) => ({ part, name: title(part) }))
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
          {#each entries ?? [] as { part } (part.name)}
            <li><PartLink {part} /></li>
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
