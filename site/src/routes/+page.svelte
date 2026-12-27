<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import Colour from "#lib/Colour.svelte";
  import Dots from "#lib/Dots.svelte";
  import Drawing from "#lib/Drawing.svelte";
  import Figures from "#lib/Figures.svelte";
  import Form from "#lib/Form.svelte";
  import Hero from "#lib/Hero.svelte";
  import Icons from "#lib/Icons.svelte";
  import Index from "#lib/Index.svelte";
  import Kit from "#lib/Kit.svelte";
  import Masthead from "#lib/Masthead.svelte";
  import { parts } from "#lib/parts.ts";
  import Platforms from "#lib/Platforms.svelte";
  import Principles from "#lib/Principles.svelte";
  import Screens from "#lib/Screens.svelte";
  import Type from "#lib/Type.svelte";
  import Use from "#lib/Use.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head>
  <title>{m.page_title()}</title>
  <meta name="description" content={m.page_description()} />
</svelte:head>

<!-- The page reads as a short book: a masthead, the title, four figures, then chapters numbered in the margin, and a
     colophon to close. -->
<div class="mx-auto max-w-300 px-[max(4vw,16px)] pt-[clamp(20px,3vw,40px)] pb-14">
  <Masthead />
  <main>
    <Hero version={data.version} count={parts.length} />
    <Figures parts={parts.length} schemes={data.schemes.length} />
    <Principles numeral="I" />
    <Screens numeral="II" />
    <Platforms numeral="III" />
    <Index numeral="IV" />
    <Colour numeral="V" schemes={data.schemes} pairings={data.pairings} tokens={data.tokens} />
    <Type numeral="VI" {...data.type} />
    <Form numeral="VII" {...data.form} />
    <Dots numeral="VIII" {...data.dots} />
    <Drawing numeral="IX" />
    <Icons numeral="X" glyphs={data.glyphs} />
    <Kit numeral="XI" />
    <Use numeral="XII" code={data.code} />
  </main>
  <footer class="mt-[clamp(72px,10vw,136px)] grid gap-x-14 gap-y-5 border-t border-hair pt-7 lg:grid-cols-[13rem_minmax(0,1fr)]">
    <p class="micro">{m.colophon()}</p>
    <div class="grid gap-5">
      <p class="max-w-[62ch] text-[15px] leading-[1.7] text-muted">{m.colophon_type()}</p>
      <p class="micro flex flex-wrap gap-x-7 gap-y-2 [&_a]:link">
        <span>{m.licence()}</span>
        <span>{m.font_licence()}</span>
        <span><ParaglideMessage message={m.origin}>
          {#snippet link({ children })}<a href="https://github.com/bunny-holes/burrow">{@render children?.()}</a>{/snippet}
        </ParaglideMessage></span>
        <span><a href="/draft/">{m.see_draft()}</a></span>
        <span><a href="https://github.com/bunny-holes/saseon">{m.github()}</a></span>
      </p>
    </div>
  </footer>
</div>
