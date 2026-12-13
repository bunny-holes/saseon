<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import Colour from "#lib/Colour.svelte";
  import Drawing from "#lib/Drawing.svelte";
  import Hero from "#lib/Hero.svelte";
  import Icons from "#lib/Icons.svelte";
  import Modules from "#lib/Modules.svelte";
  import Platforms from "#lib/Platforms.svelte";
  import Principles from "#lib/Principles.svelte";
  import Type from "#lib/Type.svelte";
  import Use from "#lib/Use.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head>
  <title>{m.page_title()}</title>
  <meta name="description" content={m.page_description()} />
</svelte:head>

<main class="mx-auto max-w-300 px-[max(4vw,16px)] pt-[clamp(28px,4vw,64px)] pb-12">
  <Hero version={data.version} />
  <Platforms />
  <Principles />
  <Colour schemes={data.schemes} pairings={data.pairings} tokens={data.tokens} />
  <Type />
  <Drawing />
  <Icons glyphs={data.glyphs} />
  <Modules />
  <Use code={data.code} />
  <footer class="micro mt-18 flex flex-wrap gap-x-7 gap-y-2 border-t border-hair pt-4.5 [&_a]:link">
    <span>{m.licence()}</span>
    <span>{m.font_licence()}</span>
    <span><ParaglideMessage message={m.origin}>
      {#snippet link({ children })}<a href="https://github.com/bunny-holes/burrow">{@render children?.()}</a>{/snippet}
    </ParaglideMessage></span>
    <span><a href="https://github.com/bunny-holes/saseon">{m.github()}</a></span>
  </footer>
</main>
