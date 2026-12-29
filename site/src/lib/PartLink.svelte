<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import { title, type Part } from "./parts.ts";

  let { part, class: extra = "" }: { part: Part; class?: string } = $props();
</script>

<!-- A part in a list: its name, how many types come with it, and a mark when it is saseon's own. -->
<p class={["flex items-baseline gap-2", extra]}>
  <a class="text-ink decoration-accent underline-offset-3 hover:underline" href={localizeHref(`/parts/${part.name}/`)}>{title(part)}</a>
  {#if part.types.length > 1}<span class="shrink-0 text-[13px] text-muted tabular-nums">+{part.types.length - 1}</span>{/if}
  {#if !part.kit}<span class="size-1.5 shrink-0 translate-y-[-2px] rotate-45 border border-ink" title={m.part_own_short()}></span>{/if}
</p>
