<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import Bar from "#lib/Bar.svelte";
  import Panel from "#lib/Panel.svelte";
  import { parts, title } from "#lib/parts.ts";
</script>

<svelte:head>
  <title>{m.parts_title()}</title>
  <meta name="description" content={m.parts_description()} />
</svelte:head>

<main class="mx-auto max-w-300 px-[max(4vw,16px)] pt-[clamp(28px,4vw,64px)] pb-12">
  <Bar />
  <h1 class="mt-10 font-display text-[clamp(40px,6vw,72px)] leading-none font-semibold">{m.parts()}</h1>
  <p class="mt-5 max-w-155 text-muted">{m.parts_intro()}</p>
  <ul class="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
    {#each parts as part (part.name)}
      <li>
        <Panel class="h-full px-5 py-4.5">
          <a class="block font-mono text-[15px] font-medium text-ink decoration-accent underline-offset-3 hover:underline" href={localizeHref(`/parts/${part.name}/`)}>
            {title(part)}
          </a>
          <p class="micro mt-1.5">{part.kit ? `${m.part_kit()} ${part.kit}` : m.part_own_short()}</p>
          <p class="mt-2.5 text-[15px] text-muted">{part.use()}</p>
        </Panel>
      </li>
    {/each}
  </ul>
</main>
