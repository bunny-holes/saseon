<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import Code from "./Code.svelte";

  let {
    id,
    part,
    name,
    title,
    says,
    code,
    tree,
    height,
    file,
    lead = false,
  }: {
    id: string;
    part: string;
    name: string;
    title: string;
    says: string;
    code: string;
    tree: string;
    height: number;
    file: string;
    /** The page's first preview, under its title: no heading of its own. */
    lead?: boolean;
  } = $props();

  let frame = $derived(`frame-${part}-${id}`);
  /** The gallery's address for this example, in a look and a scheme; a link loads it in the frame, with no script. */
  const live = (look?: string, scheme?: string) =>
    `/gallery/?${new URLSearchParams({ part, example: name, ...(look && { look }), ...(scheme && { scheme }) })}`;
  const tabs = [
    { tab: "preview", name: m.tab_preview },
    { tab: "code", name: m.tab_code },
    { tab: "tree", name: m.tab_tree },
  ];
</script>

<!-- Preview, Code and Tree, chosen by radio buttons that CSS reads: the page sends no script. -->
<section aria-labelledby="{id}-title" class="example mt-10 scroll-mt-6" {id}>
  <h3 id="{id}-title" class={lead ? "sr-only" : "text-[17px] font-medium text-ink"}>{title}</h3>
  {#if !lead}<p class="mt-1 text-[15px] text-muted">{says}</p>{/if}
  <fieldset class="mt-3.5 flex gap-1.5 border-b border-hair">
    <legend class="sr-only">{title}</legend>
    {#each tabs as tab, index (tab.tab)}
      <label class="tab micro cursor-pointer border-b-2 border-transparent px-3 py-2">
        <input class="sr-only" type="radio" name="tabs-{frame}" value={tab.tab} checked={index === 0} />
        {tab.name()}
      </label>
    {/each}
  </fieldset>
  <div class="pane preview mt-3">
    <div class="border border-hair bg-ground p-px">
      <iframe
        name={frame}
        title={m.part_frame({ name: part, example: title })}
        src={live()}
        loading="lazy"
        class="block w-full"
        style:height="{height}px"
      ></iframe>
    </div>
    <p class="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-[14px]">
      <a class="link" target={frame} href={live()}>{m.look_system()}</a>
      <a class="link" target={frame} href={live("light")}>{m.look_light()}</a>
      <a class="link" target={frame} href={live("dark")}>{m.look_dark()}</a>
      <a class="link font-mono" target={frame} href={live(undefined, "silseon")}>silseon</a>
      <a class="link font-mono" target={frame} href={live(undefined, "gwangseon")}>gwangseon</a>
    </p>
  </div>
  <div class="pane code mt-3"><Code {file} {code} /></div>
  <div class="pane tree mt-3"><Code file="{m.tab_tree()} · structure_{part}_{name}.snap" code={tree} /></div>
</section>

<style>
  .pane {
    display: none;
  }
  .example:has(input[value="preview"]:checked) .preview,
  .example:has(input[value="code"]:checked) .code,
  .example:has(input[value="tree"]:checked) .tree {
    display: block;
  }
  .tab:has(input:checked) {
    border-color: var(--color-accent);
    color: var(--color-ink);
  }
  .tab:has(input:focus-visible) {
    outline: 2px solid var(--color-accent);
    outline-offset: -2px;
  }
</style>
