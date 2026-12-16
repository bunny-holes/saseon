<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import Code from "./Code.svelte";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
  import Step from "./Step.svelte";

  let {
    numeral,
    code,
  }: {
    numeral: string;
    code: {
      dependencies: string;
      run: string;
      main: string;
      look: string;
      card: string;
      controls: string;
      webInstall: string;
      webImports: string;
    };
  } = $props();

  const run = "cargo run -p saseon-gallery";
  const linuxPackages =
    "sudo apt install build-essential pkg-config clang cmake libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev libvulkan1 mesa-vulkan-drivers";
</script>

<Section id="use" {numeral} title={m.use()}>
  <Note>
    <ParaglideMessage message={m.use_note} {term} />
  </Note>
  <ol class="mt-5 grid gap-9">
    <Step number="01" label={m.step_dependencies()} title={m.step_dependencies_title()}>
      {#snippet text()}
        <ParaglideMessage message={m.step_dependencies_note} {term} />
      {/snippet}
      <Code file="Cargo.toml" code={code.dependencies} />
    </Step>

    <Step number="02" label={m.step_start()} title={m.step_start_title()}>
      {#snippet text()}
        <ParaglideMessage message={m.step_start_note} {term} />
      {/snippet}
      <Code file="gallery/src/lib.rs" code={code.run} />
      <Code file="gallery/src/main.rs · macOS, Windows, Linux, iOS" code={code.main} />
    </Step>

    <Step number="03" label={m.step_look()} title={m.step_look_title()}>
      {#snippet text()}
        <ParaglideMessage message={m.step_look_note} {term} />
      {/snippet}
      <Code file="theme/src/theme.rs · gallery/src/lib.rs" code={code.look} />
    </Step>

    <Step number="04" label={m.step_plate()} title={m.step_plate_title()}>
      {#snippet text()}
        <ParaglideMessage message={m.step_plate_note} {term} />
      {/snippet}
      <Code file="gallery/src/gallery.rs" code={code.card} />
      <Code file="gallery/src/gallery.rs" code={code.controls} />
    </Step>

    <Step number="05" label={m.step_targets()} title={m.step_targets_title()}>
      {#snippet text()}
        <ParaglideMessage message={m.step_targets_note} {term} />
      {/snippet}
      <Panel class="table-wrap px-4.5 py-1.5">
        <table
          class="table text-sm [&_code]:text-ink [&_tbody_th]:font-display [&_tbody_th]:text-base [&_tbody_th]:font-semibold [&_tbody_th]:whitespace-nowrap [&_td]:text-muted [&_td,&_th]:border-faint [&_td,&_th]:px-2.5 [&_td,&_th]:py-3 [&_td,&_th]:text-left [&_td,&_th]:align-top [&_tbody_tr]:border-t [&_thead]:border-0"
        >
          <thead>
            <tr class="[&>th]:micro">
              <th scope="col">{m.platform()}</th>
              <th scope="col">{m.prepare()}</th>
              <th scope="col">{m.run()}</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <th scope="row">{m.macos()}</th>
              <td>{m.xcode_tools()}</td>
              <td><code>{run}</code></td>
            </tr>
            <tr>
              <th scope="row">{m.windows()}</th>
              <td>{m.msvc()}</td>
              <td><code>{run}</code></td>
            </tr>
            <tr>
              <th scope="row">{m.linux()}</th>
              <td>{m.ubuntu()} <code>{linuxPackages}</code></td>
              <td><code>{run}</code></td>
            </tr>
            <tr>
              <th scope="row">{m.ios()}</th>
              <td>{m.xcode()}, <code>rustup target add aarch64-apple-ios-sim</code></td>
              <td>
                <code>cargo xtask ios install</code>, {m.then_run()}
                <code>xcrun simctl launch booted dev.xiyo.saseon.gallery</code>
              </td>
            </tr>
            <tr>
              <th scope="row">{m.web()}</th>
              <td>
                <code>rustup target add wasm32-unknown-unknown</code>,
                <code>cargo install wasm-bindgen-cli --version 0.2.130</code>
              </td>
              <td><ParaglideMessage message={m.serve_web} {term} /></td>
            </tr>
          </tbody>
        </table>
      </Panel>
    </Step>

    <Step number="06" label={m.step_tailwind()} title={m.step_tailwind_title()}>
      {#snippet text()}
        <ParaglideMessage message={m.step_tailwind_note} {term} />
      {/snippet}
      <Code file={m.shell()} code={code.webInstall} />
      <Code file={m.page_css()} code={code.webImports} />
    </Step>
  </ol>
  <Note>
    <ParaglideMessage message={m.build_note} {term} />
  </Note>
</Section>
