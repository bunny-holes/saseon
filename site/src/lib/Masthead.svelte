<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { page } from "$app/state";
  import { getLocale, locales, localizeHref } from "#lib/paraglide/runtime.js";
</script>

<!-- The page's name at the left, the ways on and the other language at the right, over one hairline. -->
<header class="flex flex-wrap items-baseline justify-between gap-x-8 gap-y-3 border-b border-hair pb-4">
  <a class="font-display text-[17px] font-semibold tracking-[0.08em] text-ink" href={localizeHref("/")}>
    {m.wordmark()}
  </a>
  <nav class="micro flex flex-wrap items-baseline gap-x-6 gap-y-2 [&_a:hover]:text-ink" aria-label={m.shortcuts()}>
    <a href={localizeHref("/parts/")}>{m.parts()}</a>
    <a href="/gallery/">{m.nav_gallery()}</a>
    <a href="https://github.com/bunny-holes/saseon">{m.github()}</a>
    {#each locales as locale (locale)}
      {#if locale !== getLocale()}
        <a class="text-ink" lang={locale} hreflang={locale} href={localizeHref(page.url.pathname, { locale })}>
          {m.language({}, { locale })}
        </a>
      {/if}
    {/each}
  </nav>
</header>
