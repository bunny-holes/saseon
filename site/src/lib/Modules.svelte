<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
</script>

<Section id="modules" title={m.modules()}>
  <Panel class="px-6 py-5.5">
    <dl class="grid grid-cols-[max-content_1fr] gap-x-7 gap-y-2.5 text-[15px] [&_dd]:text-muted [&_dd_code]:text-ink [&_dt_code]:font-medium [&_dt_code]:text-ink">
      <dt><code>theme</code></dt>
      <dd><ParaglideMessage message={m.module_theme} {term} /></dd>
      <dt><code>draw</code></dt>
      <dd>{m.module_draw()}</dd>
      <dt><code>text</code></dt>
      <dd><ParaglideMessage message={m.module_text} {term} /></dd>
      <dt><code>motion</code></dt>
      <dd><ParaglideMessage message={m.module_motion} {term} /></dd>
      <dt><code>a11y</code></dt>
      <dd><ParaglideMessage message={m.module_a11y} {term} /></dd>
      <dt><code>assets</code></dt>
      <dd><ParaglideMessage message={m.module_assets} {term} /></dd>
      <dt><code>callback</code></dt>
      <dd><ParaglideMessage message={m.module_callback} {term} /></dd>
      <dt><code>ui</code></dt>
      <dd><code>Toggle</code>, <code>OptionRow</code>, <code>Tip</code>, <code>Toast</code>, <code>AskDialog</code></dd>
      <dt><code>web/</code></dt>
      <dd><ParaglideMessage message={m.module_web} {term} /></dd>
    </dl>
  </Panel>
  <Note>
    <ParaglideMessage message={m.draft_note}>
      {#snippet link({ children })}<a href="/draft/">{@render children?.()}</a>{/snippet}
    </ParaglideMessage>
  </Note>
</Section>
