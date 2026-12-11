<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    kind,
    title,
    children,
  }: {
    kind: "mac" | "windows" | "linux" | "browser" | "phone";
    title: string;
    children: Snippet;
  } = $props();

  // Minimize, maximize and close, on a 10-unit square.
  const captions = ["M0 5.5h10", "M.5.5h9v9h-9z", "M.5.5l9 9m0-9l-9 9"];
  const back = "M6.5 1.5 3 5l3.5 3.5";
  const forward = "M3.5 1.5 7 5 3.5 8.5";
</script>

<!-- What a picture was taken on, drawn around it in the line language: hairlines and tokens, no brand colours. -->

{#snippet dots()}
  <span class="flex gap-1.5">
    {#each [1, 2, 3] as dot (dot)}<span class="size-2 rounded-full border border-hair bg-panel2"></span>{/each}
  </span>
{/snippet}

{#snippet glyph(path: string)}
  <svg viewBox="0 0 10 10" class="size-2.5 fill-none stroke-ink"><path d={path} /></svg>
{/snippet}

{#if kind === "phone"}
  <!-- The screen's corners and the island are an iPhone's, in proportion to the screen (440 by 956 points). -->
  <div class="relative rounded-[15%/7%] bg-surface-950 p-[3%] shadow-2xl ring-1 shadow-black/30 ring-hair">
    <span aria-hidden="true" class="absolute top-[17%] -left-0.75 h-[4%] w-0.75 rounded-l-sm bg-hair"></span>
    <span aria-hidden="true" class="absolute top-[23.5%] -left-0.75 h-[7%] w-0.75 rounded-l-sm bg-hair"></span>
    <span aria-hidden="true" class="absolute top-[32%] -left-0.75 h-[7%] w-0.75 rounded-l-sm bg-hair"></span>
    <span aria-hidden="true" class="absolute top-[26%] -right-0.75 h-[10%] w-0.75 rounded-r-sm bg-hair"></span>
    <div class="relative overflow-hidden rounded-[12.5%/5.75%]">
      {@render children()}
      <span
        aria-hidden="true"
        class="absolute top-[1.15%] left-1/2 h-[3.9%] w-[28.6%] -translate-x-1/2 rounded-full bg-surface-950"
      ></span>
    </div>
  </div>
{:else}
  <div
    class={[
      "overflow-hidden border border-hair bg-panel shadow-xl shadow-black/15",
      { mac: "rounded-[7px]", browser: "rounded-[7px]", windows: "rounded-[5px]", linux: "rounded-t-[8px]" }[kind],
    ]}
  >
    <div aria-hidden="true" class="relative flex h-6 items-center gap-2.5 border-b border-hair px-2.5 text-[11px]">
      {#if kind === "mac"}
        {@render dots()}
        <span class="absolute inset-x-0 text-center font-semibold text-muted">{title}</span>
      {:else if kind === "browser"}
        {@render dots()}
        <span class="flex gap-1">{@render glyph(back)}{@render glyph(forward)}</span>
        <span class="flex h-4 flex-1 items-center rounded-full bg-panel2 px-2.5 font-mono text-[10px] text-muted">
          {title}
        </span>
      {:else if kind === "windows"}
        <span class="text-ink">{title}</span>
        <span class="-mr-2.5 ml-auto flex h-full">
          {#each captions as path (path)}<span class="grid h-full w-8 place-items-center">{@render glyph(path)}</span>{/each}
        </span>
      {:else}
        <span class="absolute inset-x-0 text-center font-semibold text-ink">{title}</span>
        <span class="relative ml-auto flex gap-1.5">
          {#each captions as path (path)}<span class="grid size-4 place-items-center rounded-full bg-panel2"
              >{@render glyph(path)}</span
            >{/each}
        </span>
      {/if}
    </div>
    {@render children()}
  </div>
{/if}
