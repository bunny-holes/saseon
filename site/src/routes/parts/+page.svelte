<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Bar from "#lib/Bar.svelte";
  import PartLink from "#lib/PartLink.svelte";
  import { groupWords, partNamed } from "#lib/parts.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  let groups = $derived(
    data.groups.map(({ name, parts }) => ({
      name,
      words: groupWords(name),
      parts: parts.map((part) => partNamed(part)!),
    })),
  );
</script>

<svelte:head>
  <title>{m.parts_title()}</title>
  <meta name="description" content={m.parts_description()} />
</svelte:head>

<main class="mx-auto max-w-300 px-[max(4vw,16px)] pt-[clamp(28px,4vw,64px)] pb-12">
  <Bar />
  <h1 class="mt-10 font-stencil text-[clamp(40px,6vw,72px)] leading-none font-bold">{m.parts()}</h1>
  <p class="mt-5 max-w-155 text-muted">{m.parts_intro()}</p>
  <nav class="mt-8" aria-label={m.parts_groups()}>
    <ul class="flex flex-wrap gap-2">
      {#each groups as { name, words, parts } (name)}
        <li>
          <a class="flex items-baseline gap-2 border border-hair bg-panel px-3 py-1.5 text-[15px] text-ink hover:border-ink" href="#{name}">
            {words.title()}
            <span class="font-mono text-[13px] text-muted tabular-nums">{parts.length}</span>
          </a>
        </li>
      {/each}
    </ul>
  </nav>

  {#each groups as { name, words, parts } (name)}
    <section aria-labelledby={name} class="mt-14 grid gap-x-14 gap-y-4 border-t border-hair pt-6 lg:grid-cols-[13rem_minmax(0,1fr)]">
      <header class="lg:sticky lg:top-8 lg:self-start">
        <h2 id={name} class="scroll-mt-8 step-heading">{words.title()}</h2>
        <p class="mt-2 text-[15px] text-muted">{words.says()}</p>
        <p class="mt-3 text-[14px]"><a class="link" href="/gallery/?group={name}">{m.group_live()} <span aria-hidden="true">→</span></a></p>
      </header>
      <ul class="grid content-start gap-x-10 sm:grid-cols-2">
        {#each parts as part (part.name)}
          <li class="border-b border-faint py-3.5">
            <PartLink {part} class="font-mono text-[15px] font-medium" />
            <p class="mt-1 text-[15px] text-muted">{part.use()}</p>
          </li>
        {/each}
      </ul>
    </section>
  {/each}

  <p class="mt-10 flex items-center gap-2 text-[14px] text-muted">
    <span class="size-1.5 rotate-45 border border-ink" aria-hidden="true"></span>{m.index_own()}
  </p>
</main>
