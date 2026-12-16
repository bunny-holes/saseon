<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    id,
    numeral,
    title,
    lede,
    children,
  }: { id: string; numeral: string; title: string; lede?: string; children: Snippet } = $props();
</script>

<!-- A chapter of the page, set as a book sets one: its number and its name in the margin, what it says beside them.
     A hairline above it is the only thing that parts it from the chapter before. -->
<section
  aria-labelledby={id}
  class="mt-[clamp(72px,10vw,136px)] grid gap-x-14 gap-y-6 border-t border-hair pt-7 lg:grid-cols-[13rem_minmax(0,1fr)]"
>
  <header class="lg:sticky lg:top-8 lg:self-start">
    <p class="micro tabular-nums" aria-hidden="true">{numeral}</p>
    <h2 {id} class="mt-2 font-display text-[26px] leading-tight font-semibold text-balance">{title}</h2>
  </header>
  <div class="min-w-0">
    {#if lede}
      <p class="max-w-[62ch] text-[17px] leading-[1.7] text-pretty text-muted">{lede}</p>
    {/if}
    {@render children()}
  </div>
</section>
