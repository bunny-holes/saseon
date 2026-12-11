<script lang="ts">
  let {
    name,
    label,
    on,
    caption,
    width,
    height,
    phone = false,
    live = false,
    class: place = "",
  }: {
    name: string;
    label: string;
    on: string;
    caption: string;
    width: number;
    height: number;
    phone?: boolean;
    live?: boolean;
    class?: string;
  } = $props();
</script>

<!-- One platform's picture of the gallery, in the look the page is in. -->
<figure class={["m-0", place]}>
  <picture
    class={[
      "block border bg-panel",
      phone ? "border-ink p-1.25 shadow-[0_24px_48px_rgb(0_0_0/0.35)]" : "border-hair p-1.5",
    ]}
  >
    <source media="(prefers-color-scheme: dark)" srcset="shots/{name}-dark.webp" />
    <img
      class="block h-auto w-full"
      src="shots/{name}-light.webp"
      {width}
      {height}
      loading="lazy"
      alt="{on}에서 그린 사선 갤러리: 색 토큰, 글꼴, 그리기, 컨트롤, 아이콘, 묻는 상자"
    />
  </picture>
  <figcaption
    class={[
      "mt-2.5 flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5 text-[13.5px] leading-[1.45] text-muted",
      phone && "flex-col",
    ]}
  >
    <span class="micro text-ink">{label}</span>
    <span>{caption}</span>
    {#if live}<a class="link" href="gallery/">직접 실행</a>{/if}
  </figcaption>
</figure>
