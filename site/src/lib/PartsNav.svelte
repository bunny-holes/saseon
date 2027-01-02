<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import { groupWords, partNamed, title, type Group } from "./parts.ts";

  let { groups, current }: { groups: Group[]; current: string } = $props();
</script>

<!-- Every part under its group, as the gallery's library lists them: this page's group open, the others a press away. -->
<nav aria-label={m.all_parts()} class="text-[14px]">
  <h2 class="micro">{m.parts()}</h2>
  <div class="mt-3 grid gap-2">
    {#each groups as group (group.name)}
      <details class="group" open={group.parts.includes(current)}>
        <summary class="flex cursor-pointer list-none items-baseline gap-2 text-ink before:w-2 before:font-mono before:text-muted before:content-['+'/''] group-open:before:content-['−'/''] [&::-webkit-details-marker]:hidden">
          {groupWords(group.name).title()}
          <span class="text-[13px] text-muted tabular-nums">{group.parts.length}</span>
        </summary>
        <ul class="mt-2 mb-1 flex flex-col gap-1.5 ps-4 font-mono">
          {#each group.parts as name (name)}
            <li>
              {#if name === current}
                <span class="-mx-2 block bg-plate px-2 py-1 text-onplate rounded-key" aria-current="page">{title(partNamed(name)!)}</span>
              {:else}
                <a class="text-muted hover:text-ink" href={localizeHref(`/parts/${name}/`)}>{title(partNamed(name)!)}</a>
              {/if}
            </li>
          {/each}
        </ul>
      </details>
    {/each}
  </div>
</nav>
