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

  <!-- The design in one drawing: a window, its list and a card over it, with the accent on what goes ahead. The layers
       rise at three speeds as the page scrolls, and stand still for anyone who asks for less motion. -->
  <svg class="h-auto w-full max-w-100 justify-self-end overflow-visible" viewBox="0 0 400 400" aria-hidden="true">
    <g class="rise-16">
      <rect class="fill-panel stroke-hair" x="20" y="40" width="340" height="300" rx="10" />
      <path class="fill-none stroke-hair" d="M20 76H360M130 76V340" />
      <circle class="fill-hair" cx="38" cy="58" r="5" />
      <circle class="fill-hair" cx="54" cy="58" r="5" />
      <circle class="fill-hair" cx="70" cy="58" r="5" />
    </g>
    <g class="rise-48">
      <rect class="fill-plate" x="30" y="90" width="90" height="26" rx="6" />
      {#each [103, 135, 167, 199] as y, at (y)}
        <rect class={at ? "fill-faint" : "fill-ink"} x="42" y={y - 3} width={[56, 44, 60, 38][at]} height="6" rx="3" />
      {/each}
      <rect class="fill-ink" x="150" y="98" width="96" height="8" rx="4" />
      {#each [126, 146, 166] as y, at (y)}
        <rect class="fill-faint" x="150" {y} width={[186, 170, 120][at]} height="6" rx="3" />
      {/each}
    </g>
    <g class="rise-96">
      <rect class="fill-panel stroke-hair" x="176" y="206" width="214" height="120" rx="10" />
      <rect class="fill-ink" x="196" y="228" width="110" height="8" rx="4" />
      <rect class="fill-faint" x="196" y="250" width="160" height="6" rx="3" />
      <rect class="fill-panel stroke-hair" x="226" y="282" width="68" height="28" rx="6" />
      <rect class="fill-accent" x="302" y="282" width="72" height="28" rx="6" />
    </g>
  </svg>
</div>
