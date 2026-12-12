<script module lang="ts">
  import type { Snippet } from "svelte";

  export { term };
</script>

{#snippet term({ children }: { children?: Snippet })}<code>{@render children?.()}</code>{/snippet}
