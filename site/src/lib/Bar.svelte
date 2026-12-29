<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { page } from "$app/state";
  import { getLocale, locales, localizeHref } from "#lib/paraglide/runtime.js";

  let { part, group }: { part?: string; group?: { name: string; title: string } } = $props();
</script>

<!-- The way back on a page under the homepage, and the page in the other language. -->
<header class="micro flex flex-wrap items-center justify-between gap-3 border-b border-hair pb-4">
  <nav class="flex flex-wrap items-center gap-3" aria-label={m.shortcuts()}>
    <a class="link" href={localizeHref("/")}>{m.home()}</a>
    <span aria-hidden="true">/</span>
    {#if part}
      <a class="link" href={localizeHref("/parts/")}>{m.parts()}</a>
      <span aria-hidden="true">/</span>
      {#if group}
        <a class="link" href="{localizeHref('/parts/')}#{group.name}">{group.title}</a>
        <span aria-hidden="true">/</span>
      {/if}
      <span class="text-ink">{part}</span>
    {:else}
      <span class="text-ink">{m.parts()}</span>
    {/if}
  </nav>
  {#each locales as locale (locale)}
    {#if locale !== getLocale()}
      <a class="link" lang={locale} hreflang={locale} href={localizeHref(page.url.pathname, { locale })}>
        {m.language({}, { locale })}
      </a>
    {/if}
  {/each}
</header>
