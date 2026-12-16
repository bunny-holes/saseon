<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<p class="mt-4 max-w-[62ch] text-[16px] leading-[1.65] text-muted first:mt-0 [&_a]:link [&_code]:text-ink">
  {@render children()}
</p>
