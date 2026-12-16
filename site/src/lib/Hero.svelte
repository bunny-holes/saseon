<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";

  let { version, count }: { version: string; count: number } = $props();
</script>

{#snippet install(label: string, command: string)}
  <div class="flex items-center border border-hair bg-panel">
    <span class="micro w-24 shrink-0 border-r border-faint px-3.5 py-3">{label}</span>
    <code class="px-4 py-3 text-[14px] text-ink select-all">{command}</code>
  </div>
{/snippet}

<div class="mt-[clamp(56px,9vw,120px)] grid items-end gap-x-14 gap-y-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,400px)]">
  <div>
    <p class="micro flex items-center gap-3">
      <span class="h-px w-10 bg-accent" aria-hidden="true"></span>
      {m.hero_eyebrow({ version })}
    </p>
    <h1 class="mt-7 max-w-[14ch] text-[clamp(42px,6.6vw,84px)] leading-[1.02] font-normal tracking-[-0.025em] text-balance">
      {m.hero_title()}
    </h1>
    <p class="mt-8 max-w-[58ch] text-[clamp(17px,1.6vw,19px)] leading-[1.7] text-pretty text-muted">
      {m.hero_lede({ count })}
    </p>
    <div class="mt-10 grid max-w-120 gap-2">
      {@render install(m.rust(), "cargo add saseon")}
      {@render install(m.css(), "npm i -D saseon")}
    </div>
    <nav class="mt-9 flex flex-wrap gap-x-8 gap-y-3 text-[15px] [&_a]:link" aria-label={m.begin()}>
      <a href={localizeHref("/parts/")}>{m.hero_parts({ count })} <span aria-hidden="true">→</span></a>
      <a href="/gallery/">{m.run_web()} <span aria-hidden="true">→</span></a>
      <a href="#use">{m.hero_begin()} <span aria-hidden="true">↓</span></a>
    </nav>
  </div>

  <!-- The line language in one drawing: a dotted grid, one diagonal in the ink and a shorter one in the signal, rings
       on the points it passes. The layers rise at three speeds as the page scrolls, and stand still for anyone who asks
       for less motion. -->
  <svg class="h-auto w-full max-w-100 justify-self-end overflow-visible" viewBox="0 0 400 400" aria-hidden="true">
    <g class="rise-16 stroke-faint [stroke-dasharray:2_4]">
      {#each [80, 160, 240, 320] as at (at)}
        <line x1="0" y1={at} x2="400" y2={at} />
        <line x1={at} y1="0" x2={at} y2="400" />
      {/each}
    </g>
    <g class="rise-48">
      <line class="stroke-ink" x1="0" y1="400" x2="400" y2="0" />
      <line class="stroke-accent stroke-2" x1="80" y1="320" x2="240" y2="160" />
    </g>
    <g class="rise-96 fill-ground stroke-[1.25]">
      <circle class="stroke-hair" cx="80" cy="320" r="6" />
      <circle class="stroke-ink" cx="160" cy="240" r="14" />
      <circle class="fill-ink stroke-none" cx="160" cy="240" r="4" />
      <circle class="stroke-ink" cx="240" cy="160" r="20" />
      <circle class="fill-accent stroke-none" cx="240" cy="160" r="6" />
      <circle class="stroke-muted [stroke-dasharray:3_3]" cx="320" cy="80" r="12" />
    </g>
  </svg>
</div>
