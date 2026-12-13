<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Device from "./Device.svelte";

  let {
    name,
    label,
    on,
    caption,
    width,
    height,
    device,
    title = m.gallery_title(),
    live = false,
    class: place = "",
  }: {
    name: string;
    label: string;
    on: string;
    caption: string;
    width: number;
    height: number;
    device: "mac" | "windows" | "linux" | "browser" | "phone";
    title?: string;
    live?: boolean;
    class?: string;
  } = $props();
</script>

<!-- One platform's picture of the gallery, in the look the page is in, inside what it was taken on. -->
<figure class={["m-0", place]}>
  <Device kind={device} {title}>
    <picture class="block">
      <source media="(prefers-color-scheme: dark)" srcset="/shots/{name}-dark.webp" />
      <img
        class="block h-auto w-full"
        src="/shots/{name}-light.webp"
        {width}
        {height}
        loading="lazy"
        alt={m.gallery_alt({ on })}
      />
    </picture>
  </Device>
  <figcaption
    class={[
      "mt-2.5 flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5 text-[13.5px] leading-[1.45] text-muted",
      device === "phone" && "flex-col",
    ]}
  >
    <span class="micro text-ink">{label}</span>
    <span>{caption}</span>
    {#if live}<a class="link" href="/gallery/">{m.try_it()}</a>{/if}
  </figcaption>
</figure>
