<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import { parts, title } from "./parts.ts";

  let { current }: { current?: string } = $props();
</script>

<nav aria-label={m.all_parts()} class="text-[14px]">
  <h2 class="micro">{m.parts()}</h2>
  <ul class="mt-3 flex flex-col gap-1.5 font-mono">
    {#each parts as part (part.name)}
      <li>
        {#if part.name === current}
          <span class="text-ink underline decoration-accent underline-offset-4" aria-current="page">{title(part)}</span>
        {:else}
          <a class="text-muted hover:text-ink" href={localizeHref(`/parts/${part.name}/`)}>{title(part)}</a>
        {/if}
      </li>
    {/each}
  </ul>
</nav>
