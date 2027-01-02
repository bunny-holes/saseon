<script lang="ts">
  import type { Snippet } from "svelte";
  import type { ClassValue } from "svelte/elements";

  let {
    as = "div",
    class: extra = "",
    style,
    children,
  }: { as?: string; class?: ClassValue; style?: string; children: Snippet } = $props();
</script>

<!-- A box: a hairline round the panel colour, with soft corners. -->
<svelte:element this={as} class={["relative border border-hair bg-panel rounded-plate", extra]} {style}>
  {@render children()}
</svelte:element>
