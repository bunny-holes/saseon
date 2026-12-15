<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { page } from "$app/state";
  import { getLocale, locales, localizeHref } from "#lib/paraglide/runtime.js";

  let { version }: { version: string } = $props();
</script>

<header class="grid items-center gap-8 md:grid-cols-[minmax(0,1fr)_minmax(0,480px)]">
  <div>
    <p class="micro flex flex-wrap justify-between gap-2">
      <span>{m.release({ version })}</span>
      {#each locales as locale (locale)}
        {#if locale !== getLocale()}
          <a class="link" lang={locale} hreflang={locale} href={localizeHref(page.url.pathname, { locale })}>
            {m.language({}, { locale })}
          </a>
        {/if}
      {/each}
    </p>
    <h1 class="mt-4.5 font-display text-[clamp(56px,9vw,104px)] leading-none font-semibold tracking-[0.02em]">
      <span class="inline-block bg-accent pt-3.5 pr-10 pb-2.5 pl-7 text-onaccent cut-br-30">{m.wordmark()}</span>
    </h1>
    <p class="micro mt-4.5 flex items-center gap-3 text-ink">
      {m.name()} <span class="h-px w-8 bg-ink"></span> {m.line_language()} <span class="h-1 w-10 bg-accent"></span> {m.gpui()}
    </p>
    <p class="mt-5.5 max-w-155 text-muted">
      {m.introduction()}
    </p>
    <nav class="mt-6 flex flex-wrap gap-2.5" aria-label={m.shortcuts()}>
      <a class="cmd cmd-primary" href="https://github.com/bunny-holes/saseon">{m.github()}</a>
      <a class="cmd cmd-line" href={localizeHref("/parts/")}>{m.parts_link()} <span aria-hidden="true">→</span></a>
      <a class="cmd cmd-line" href="/gallery/">{m.run_web()} <span aria-hidden="true">→</span></a>
      <a class="cmd cmd-line" href="/draft/">{m.see_draft()} <span aria-hidden="true">→</span></a>
    </nav>
  </div>

  <!-- The grid, the diagonals and the rings rise at three speeds as the page scrolls. -->
  <svg class="h-auto w-full max-w-120 overflow-visible" viewBox="0 0 480 300" aria-hidden="true">
    <g class="rise-24 stroke-hair [stroke-dasharray:3_3]">
      <line x1="0" y1="60" x2="480" y2="60" />
      <line x1="0" y1="150" x2="480" y2="150" />
      <line x1="0" y1="240" x2="480" y2="240" />
      <line x1="90" y1="0" x2="90" y2="300" />
      <line x1="240" y1="0" x2="240" y2="300" />
      <line x1="390" y1="0" x2="390" y2="300" />
    </g>
    <g class="rise-72">
      <line class="stroke-ink" x1="0" y1="330" x2="330" y2="0" />
      <line class="stroke-accent stroke-2" x1="90" y1="240" x2="240" y2="90" />
    </g>
    <g class="rise-140 fill-ground stroke-[1.5]">
      <circle class="stroke-hair" cx="90" cy="240" r="7" />
      <circle class="stroke-ink" cx="165" cy="165" r="16" />
      <circle class="fill-ink stroke-none" cx="165" cy="165" r="5" />
      <circle class="stroke-ink stroke-3" cx="240" cy="90" r="22" />
      <circle class="fill-accent stroke-none" cx="240" cy="90" r="7" />
      <circle class="origin-center animate-sweep stroke-accent [transform-box:fill-box]" cx="390" cy="150" r="20" />
      <circle class="stroke-accent" cx="390" cy="150" r="9" />
      <circle class="stroke-muted [stroke-dasharray:4_4]" cx="390" cy="240" r="15" />
    </g>
  </svg>
</header>
