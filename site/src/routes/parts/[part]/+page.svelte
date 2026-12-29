<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import Bar from "#lib/Bar.svelte";
  import Code from "#lib/Code.svelte";
  import Example from "#lib/Example.svelte";
  import Panel from "#lib/Panel.svelte";
  import PartsNav from "#lib/PartsNav.svelte";
  import { exampleWords, groupWords, message, partNamed, title } from "#lib/parts.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  let part = $derived(partNamed(data.name)!);
  let heading = $derived(title(part));
  let others = $derived(part.types.slice(1).map(({ type }) => type));
  let group = $derived(data.groups.find((group) => group.parts.includes(part.name))!);
  // The pages follow each other as the list does, from a group's last part to the next group's first.
  let order = $derived(data.groups.flatMap((group) => group.parts));
  let at = $derived(order.indexOf(part.name));
  let previous = $derived(partNamed(order[at - 1]));
  let next = $derived(partNamed(order[at + 1]));
  let examples = $derived(
    data.examples.map((example) => ({ ...example, words: exampleWords(part.name, example.name) })),
  );
  let usage = $derived(
    [
      ...new Set(part.types.map(({ module, type }) => `use saseon::${module}::${type};`)),
      "",
      data.examples[0].code,
    ].join("\n"),
  );
  let sections = $derived([
    { id: "installation", name: m.part_installation() },
    { id: "usage", name: m.part_usage() },
    { id: "examples", name: m.part_examples() },
    { id: "api", name: m.part_api() },
    { id: "keyboard", name: m.part_keyboard() },
    { id: "accessibility", name: m.part_accessibility() },
    { id: "tokens", name: m.part_tokens() },
  ]);
</script>

<svelte:head>
  <title>{m.part_page_title({ name: heading })}</title>
  <meta name="description" content={part.use()} />
</svelte:head>

{#snippet term({ children }: { children?: import("svelte").Snippet })}<code>{@render children?.()}</code>{/snippet}

<main class="mx-auto max-w-360 px-[max(4vw,16px)] pt-[clamp(28px,4vw,64px)] pb-12">
  <Bar part={heading} group={{ name: group.name, title: groupWords(group.name).title() }} />
  <div class="mt-8 grid gap-10 lg:grid-cols-[180px_minmax(0,1fr)] xl:grid-cols-[180px_minmax(0,1fr)_180px]">
    <aside class="hidden lg:block">
      <div class="sticky top-6"><PartsNav groups={data.groups} current={part.name} /></div>
    </aside>

    <article class="min-w-0">
      <p class="micro">saseon::{part.types[0].module}</p>
      <h1 class="mt-2 font-mono text-[clamp(28px,4vw,40px)] leading-tight font-medium">{heading}</h1>
      {#if others.length}<p class="mt-1 font-mono text-[14px] text-muted">{others.join(", ")}</p>{/if}
      <p class="mt-3 max-w-155 text-[17px] text-muted">{part.use()}</p>
      <p class="mt-3 max-w-155 text-[15px] text-muted [&_code]:text-ink">
        {#if part.kit}
          <ParaglideMessage message={m.part_kit_answers} inputs={{ kit: part.kit }} {term} />
        {:else}
          {m.part_own()}
        {/if}
      </p>
      <Example
        id="preview"
        part={part.name}
        name={examples[0].name}
        title={examples[0].words.title()}
        says={examples[0].words.says()}
        code={examples[0].code}
        tree={examples[0].tree}
        height={examples[0].height}
        file={data.path}
        lead
      />

      <h2 id="installation" class="micro mt-16 mb-4 scroll-mt-6">{m.part_installation()}</h2>
      <Code file="Cargo.toml" code={data.dependencies} />
      <p class="mt-3 text-[15px] text-muted">{m.part_installation_note()}</p>

      <h2 id="usage" class="micro mt-16 mb-4 scroll-mt-6">{m.part_usage()}</h2>
      <Code file={data.path} code={usage} />
      <p class="mt-3 text-[15px] text-muted">{m.part_usage_note()}</p>

      <h2 id="examples" class="micro mt-16 scroll-mt-6">{m.part_examples()}</h2>
      <p class="mt-3 text-[15px] text-muted">{m.part_examples_note()}</p>
      {#each examples as example (example.name)}
        <Example
          id="example-{example.name}"
          part={part.name}
          name={example.name}
          title={example.words.title()}
          says={example.words.says()}
          code={example.code}
          tree={example.tree}
          height={example.height}
          file={data.path}
        />
      {/each}

      <h2 id="api" class="micro mt-16 mb-4 scroll-mt-6">{m.part_api()}</h2>
      {#if data.api.length === 0}
        <p class="text-[15px] text-muted">{m.part_api_none()}</p>
      {/if}
      {#each data.api as type (type.type)}
        <h3 id="api-{type.type}" class="mt-8 font-mono text-[17px] font-medium text-ink">{type.type}</h3>
        <p class="mt-2 text-[15px] text-muted [&_code]:text-ink">
          {#if type.made !== undefined}{m.api_made()}: <code>{type.type}::new({type.made})</code>{/if}
          {#if type.traits.length}
            {type.made !== undefined ? "·" : ""} {m.api_traits()}: {#each type.traits as name, index (name)}{index > 0 ? ", " : ""}<code>{name}</code>{/each}
          {/if}
        </p>
        <Panel class="mt-3 overflow-x-auto">
          <table class="w-full text-left text-[14px]">
            <thead class="micro">
              <tr class="border-b border-faint">
                <th class="px-4 py-2.5 font-normal">{m.api_builder()}</th>
                <th class="px-4 py-2.5 font-normal">{m.api_default()}</th>
                <th class="px-4 py-2.5 font-normal">{m.api_says()}</th>
              </tr>
            </thead>
            <tbody>
              {#each type.builders as builder (builder.name)}
                <tr class="border-b border-faint align-top last:border-0">
                  <td class="px-4 py-2.5 font-mono text-ink">
                    .{builder.name}({builder.takes})
                    {#if builder.trait}<span class="block text-[12px] text-muted">{builder.trait}</span>{/if}
                  </td>
                  <td class="px-4 py-2.5 font-mono text-muted">{builder.default ?? "—"}</td>
                  <td class="px-4 py-2.5 text-muted" lang="en">{builder.doc}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </Panel>
      {/each}
      <p class="mt-3 text-[15px] text-muted [&_code]:text-ink">
        <ParaglideMessage message={m.part_api_note} inputs={{ path: part.types[0].file }} {term} />
      </p>

      <h2 id="keyboard" class="micro mt-16 mb-4 scroll-mt-6">{m.part_keyboard()}</h2>
      {#if data.keys.length === 0}
        <p class="text-[15px] text-muted">{m.part_keyboard_none()}</p>
      {:else}
      <Panel class="overflow-x-auto">
        <table class="w-full text-left text-[14px]">
          <thead class="micro">
            <tr class="border-b border-faint">
              <th class="px-4 py-2.5 font-normal">{m.key_keys()}</th>
              <th class="px-4 py-2.5 font-normal">{m.key_does()}</th>
            </tr>
          </thead>
          <tbody>
            {#each data.keys as key (key.keys + key.does)}
              <tr class="border-b border-faint last:border-0">
                <td class="px-4 py-2.5"><kbd class="font-mono text-ink">{key.keys}</kbd></td>
                <td class="px-4 py-2.5 text-muted">{message(`key_${key.does}`)()}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </Panel>
      <p class="mt-3 text-[15px] text-muted">{m.part_keyboard_note()}</p>
      {/if}

      <h2 id="accessibility" class="micro mt-16 mb-4 scroll-mt-6">{m.part_accessibility()}</h2>
      <Code file="structure_{part.name}_{examples[0].name}.snap" code={examples[0].tree} />
      <p class="mt-3 text-[15px] text-muted">{m.part_accessibility_note()}</p>

      <h2 id="tokens" class="micro mt-16 mb-4 scroll-mt-6">{m.part_tokens()}</h2>
      {#if data.tokens.length}
        <p class="text-[15px] text-muted [&_code]:text-ink">
          {m.token_used()}: {#each data.tokens as token, index (token)}{index > 0 ? ", " : ""}<code>{token}</code>{/each}
        </p>
        <Panel class="mt-3 overflow-x-auto">
          <table class="w-full text-left text-[14px]">
            <thead class="micro">
              <tr class="border-b border-faint">
                <th class="px-4 py-2.5 font-normal">{m.token_pair()}</th>
                <th class="px-4 py-2.5 font-normal">{m.token_need()}</th>
                {#each data.looks as look (look)}
                  <th class="px-2.5 py-2.5 text-right font-normal">
                    {look.split(" ")[0]}<span class="block">{look.split(" ")[1]}</span>
                  </th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each data.contrast as row (row.pair)}
                <tr class="border-b border-faint last:border-0">
                  <td class="px-4 py-2.5 font-mono text-ink">{row.pair}</td>
                  <td class="px-4 py-2.5 font-mono whitespace-nowrap text-muted">{row.need}</td>
                  {#each data.looks as look (look)}
                    <td class="px-2.5 py-2.5 text-right font-mono text-ink">{row.ratios[look]?.ratio ?? "—"}</td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </Panel>
        <p class="mt-3 text-[15px] text-muted">{m.part_tokens_note()}</p>
      {:else}
        <p class="text-[15px] text-muted">{m.part_tokens_none()}</p>
      {/if}

      <nav class="mt-16 grid gap-4 border-t border-hair pt-6 sm:grid-cols-2" aria-label="{m.previous()}, {m.next()}">
        {#if previous}
          <a class="block border border-hair px-4 py-3 hover:border-ink" href={localizeHref(`/parts/${previous.name}/`)}>
            <span class="micro block">{m.previous()}</span>
            <span class="mt-1 block font-mono text-ink">{title(previous)}</span>
          </a>
        {:else}<span></span>{/if}
        {#if next}
          <a class="block border border-hair px-4 py-3 text-right hover:border-ink" href={localizeHref(`/parts/${next.name}/`)}>
            <span class="micro block">{m.next()}</span>
            <span class="mt-1 block font-mono text-ink">{title(next)}</span>
          </a>
        {/if}
      </nav>
    </article>

    <aside class="hidden xl:block">
      <nav class="sticky top-6 text-[14px]" aria-label={m.on_this_page()}>
        <h2 class="micro">{m.on_this_page()}</h2>
        <ul class="mt-3 flex flex-col gap-1.5">
          {#each sections as section (section.id)}
            <li><a class="text-muted hover:text-ink" href="#{section.id}">{section.name}</a></li>
            {#if section.id === "examples"}
              {#each examples as example (example.name)}
                <li class="pl-3"><a class="text-muted hover:text-ink" href="#example-{example.name}">{example.words.title()}</a></li>
              {/each}
            {/if}
          {/each}
        </ul>
      </nav>
    </aside>
  </div>
</main>
