<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";

  let { parts, schemes }: { parts: number; schemes: number } = $props();

  let figures = $derived([
    [parts, m.figure_parts()],
    [5, m.figure_platforms()],
    [schemes, m.figure_schemes()],
    [0, m.figure_pictures()],
  ] as const);
</script>

<!-- What saseon is, in four numbers, each over what it counts. -->
<dl class="mt-[clamp(64px,9vw,112px)] grid grid-cols-2 border-y border-hair md:grid-cols-4">
  {#each figures as [figure, what], index (what)}
    <div class={["flex flex-col gap-3 px-5 py-7 first:pl-0", index > 0 && "md:border-l md:border-faint", index % 2 === 1 && "border-l border-faint"]}>
      <dt class="font-display text-[clamp(36px,4.4vw,52px)] leading-none font-semibold tabular-nums">{figure}</dt>
      <dd class="max-w-[22ch] text-[14px] leading-normal text-muted">{what}</dd>
    </div>
  {/each}
</dl>
