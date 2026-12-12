<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { ParaglideMessage } from "@inlang/paraglide-js-svelte";
  import { term } from "./inline.svelte";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
  import Shot from "./Shot.svelte";

  const desktop = { width: 1920, height: 1740 };
</script>

<Section id="platforms" title={m.platforms()}>
  <Note>
    <ParaglideMessage message={m.platforms_note} {term} />
  </Note>

  <!-- On a wide window the phone stays in the middle while the desktops pass it at two depths, over a hatched band that
       moves the other way. -->
  <div
    class="relative isolate mt-7 grid gap-x-7 gap-y-10 py-8 depth-stage sm:grid-cols-2 lg:grid-cols-[minmax(0,1fr)_clamp(170px,19vw,230px)_minmax(0,1fr)]"
  >
    <div
      aria-hidden="true"
      class="absolute -inset-x-[2vw] inset-y-[16%] -z-10 bg-[repeating-linear-gradient(135deg,var(--color-faint)_0_1px,transparent_1px_10px)] -drift-1"
    ></div>
    <Shot
      name="ios"
      label={m.ios()}
      on={m.ios_device()}
      caption={m.ios_caption()}
      width={1320}
      height={2868}
      device="phone"
      class="w-[min(220px,60%)] justify-self-center sm:col-span-2 lg:sticky lg:top-[max(24px,50vh-300px)] lg:col-span-1 lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:w-auto lg:self-start lg:justify-self-stretch"
    />
    <Shot
      name="macos"
      label={m.macos()}
      on={m.macos()}
      caption={m.macos_caption()}
      device="mac"
      {...desktop}
      class="drift-0.5 lg:col-start-1 lg:row-start-1"
    />
    <Shot
      name="windows"
      label={m.windows()}
      on={m.windows()}
      caption={m.windows_caption()}
      device="windows"
      width={960}
      height={870}
      class="drift-1.5 lg:col-start-3 lg:row-start-1"
    />
    <Shot
      name="linux"
      label={m.linux()}
      on={m.linux()}
      caption={m.linux_caption()}
      device="linux"
      {...desktop}
      class="drift-0.5 lg:col-start-1 lg:row-start-2"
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
      class="drift-1.5 lg:col-start-3 lg:row-start-2"
    />
  </div>

  <Panel class="mt-6 flex flex-wrap items-center justify-between gap-x-8 gap-y-4 px-6 py-5.5">
    <div>
      <p class="micro">{m.live_web()}</p>
      <p class="mt-1.5 max-w-160 text-[15px] text-muted">
        {m.web_note()}
      </p>
    </div>
    <a class="cmd cmd-primary" href="/gallery/">{m.run_web()} <span aria-hidden="true">→</span></a>
  </Panel>
</Section>
