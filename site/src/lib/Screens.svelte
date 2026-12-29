<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Section from "./Section.svelte";

  let { numeral }: { numeral: string } = $props();

  const screens = [
    {
      name: "desk",
      title: m.screen_desk(),
      says: m.screen_desk_says(),
      open: m.screen_desk_open(),
      alt: m.screen_desk_alt(),
    },
    {
      name: "rig",
      title: m.screen_rig(),
      says: m.screen_rig_says(),
      open: m.screen_rig_open(),
      alt: m.screen_rig_alt(),
    },
    {
      name: "settings",
      title: m.screen_settings(),
      says: m.screen_settings_says(),
      open: m.screen_settings_open(),
      alt: m.screen_settings_alt(),
    },
  ];
</script>

<!-- What the parts make together, before the parts one by one: the first across the chapter, the others side by side. -->
<Section id="screens" {numeral} title={m.screens()} lede={m.screens_lede()}>
  <p class="mt-4 text-[15px]">
    <a class="link" href="/gallery/?screen=styles">{m.screen_styles_open()} <span aria-hidden="true">→</span></a>
  </p>
  <div class="mt-10 grid gap-x-8 gap-y-12 md:grid-cols-2">
    {#each screens as { name, title, says, open, alt }, index (name)}
      <figure class={["m-0", index === 0 && "md:col-span-2"]}>
        <picture class="block border border-hair">
          <source media="(prefers-color-scheme: dark)" srcset="/shots/{name}-dark.webp" />
          <img class="block h-auto w-full" src="/shots/{name}-light.webp" width="1920" height="1248" loading="lazy" {alt} />
        </picture>
        <figcaption class="mt-3.5 grid gap-1">
          <span class="step-name">{title}</span>
          <span class="max-w-[62ch] text-[15px] leading-normal text-muted">{says}</span>
          <span class="text-[15px] text-muted"
            ><a class="link" href="/gallery/?screen={name}">{open} <span aria-hidden="true">→</span></a></span
          >
        </figcaption>
      </figure>
    {/each}
  </div>
</Section>
