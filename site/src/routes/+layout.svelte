<script lang="ts">
  import "./layout.css";
  import { page } from "$app/state";
  import favicon from "#lib/assets/favicon.svg";
  import { baseLocale, locales, localizeHref, type Locale } from "#lib/paraglide/runtime.js";
  import type { LayoutProps } from "./$types";

  let { children }: LayoutProps = $props();

  const alternate = (locale: Locale) =>
    new URL(localizeHref(page.url.pathname, { locale }), "https://saseon.xiyo.dev").href;
</script>

<svelte:head>
  <link rel="icon" href={favicon} />
  {#each locales as locale (locale)}
    <link rel="alternate" hreflang={locale} href={alternate(locale)} />
  {/each}
  <link rel="alternate" hreflang="x-default" href={alternate(baseLocale)} />
</svelte:head>

{@render children()}
