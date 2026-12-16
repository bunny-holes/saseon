<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import Note from "./Note.svelte";
    import Section from "./Section.svelte";
  import Shot from "./Shot.svelte";

  let { numeral }: { numeral: string } = $props();

  const desktop = { width: 1920, height: 1740 };
</script>

<Section id="platforms" {numeral} title={m.platforms()}>
  <Note>
    <ParaglideMessage message={m.platforms_note} {term} />
  </Note>

  <!-- On a wide window the phone stands in the middle, the four desktops two on each side of it. -->
  <div
    class="mt-10 grid gap-x-8 gap-y-12 sm:grid-cols-2 lg:grid-cols-[minmax(0,1fr)_clamp(160px,17vw,210px)_minmax(0,1fr)]"
  >
    <Shot
      name="ios"
      label={m.ios()}
      on={m.ios_device()}
      caption={m.ios_caption()}
      width={1320}
      height={2868}
      device="phone"
      class="w-[min(220px,60%)] justify-self-center sm:col-span-2 lg:self-center lg:col-span-1 lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:w-auto lg:justify-self-stretch"
    />
    <Shot
      name="macos"
      label={m.macos()}
      on={m.macos()}
      caption={m.macos_caption()}
      device="mac"
      {...desktop}
      class="lg:col-start-1 lg:row-start-1"
    />
    <Shot
      name="windows"
      label={m.windows()}
      on={m.windows()}
      caption={m.windows_caption()}
      device="windows"
      width={960}
      height={870}
      class="lg:col-start-3 lg:row-start-1"
    />
    <Shot
      name="linux"
      label={m.linux()}
      on={m.linux()}
      caption={m.linux_caption()}
      device="linux"
      {...desktop}
      class="lg:col-start-1 lg:row-start-2"
    />
    <Shot
      name="web"
      label={m.web()}
      on={m.web_device()}
      caption={m.web_caption()}
      device="browser"
      title={m.gallery_address()}
      {...desktop}
      live
      class="lg:col-start-3 lg:row-start-2"
    />
  </div>

  <p class="mt-10 flex flex-wrap items-baseline gap-x-6 gap-y-2 border-t border-faint pt-5 text-[15px] text-muted">
    <span class="max-w-[62ch]">{m.web_note()}</span>
    <a class="link" href="/gallery/">{m.run_web()} <span aria-hidden="true">→</span></a>
  </p>
</Section>
