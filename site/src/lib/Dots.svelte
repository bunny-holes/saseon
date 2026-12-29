<script lang="ts">
  import { m } from "#lib/paraglide/messages.js";
  import { localizeHref } from "#lib/paraglide/runtime.js";
  import type { DotScreen, FormStep } from "./source";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let {
    numeral,
    screens,
    sizes,
    swell,
  }: { numeral: string; screens: Record<string, DotScreen>; sizes: FormStep[]; swell: number } = $props();

  /** A state: its name in the crate, what it says, its screen in the crate's snapshot, and how large and in what colour
   * its dots are. */
  interface State {
    name: string;
    says: string;
    screen: string;
    size: string;
    dots: "stroke-ink" | "stroke-muted" | "stroke-signal" | "stroke-hair" | "stroke-onaccent";
    word?: "fill-ink" | "fill-muted" | "fill-onaccent";
    mark?: "crosshair" | "pointer";
  }

  const states: State[] = [
    { name: "PieceVariant::Default", says: m.dots_there(), screen: "there", size: "Lit", dots: "stroke-hair", word: "fill-ink" },
    { name: "PieceVariant::Accent", says: m.dots_this(), screen: "there", size: "Lit", dots: "stroke-onaccent", word: "fill-onaccent" },
    { name: "PieceVariant::Offline", says: m.dots_away(), screen: "away", size: "Hatched", dots: "stroke-muted", word: "fill-muted" },
    { name: "PieceVariant::Pending", says: m.dots_waits(), screen: "waits", size: "Lit", dots: "stroke-ink", word: "fill-ink" },
    { name: "PieceVariant::New", says: m.dots_new(), screen: "new", size: "Lit", dots: "stroke-signal", word: "fill-ink" },
    { name: "PieceVariant::Aside", says: m.dots_aside(), screen: "waits", size: "Edge", dots: "stroke-muted", word: "fill-muted" },
    { name: "Slot::free", says: m.dots_free(), screen: "a free cell", size: "Edge", dots: "stroke-signal", mark: "crosshair" },
    { name: "Slot::taken", says: m.dots_taken(), screen: "a cell that refuses", size: "Lit", dots: "stroke-ink" },
    { name: "Piece::pointer", says: m.dots_pointer(), screen: "there", size: "Lit", dots: "stroke-hair", word: "fill-ink", mark: "pointer" },
  ];

  const uses: Record<string, string> = {
    Field: m.dots_size_field(),
    Edge: m.dots_size_edge(),
    Lit: m.dots_size_lit(),
    Hatched: m.dots_size_hatched(),
    Swollen: m.dots_size_swollen(),
  };

  // The middle of a screen, and a place on it for the pointer, in half steps from the top left of its picture.
  const middle = { x: 14, y: 10 };
  const pointer = { x: 23, y: 14 };

  // Every name here must be read from the crate, and every size of the crate described, before the page builds.
  function known<T>(record: Record<string, T>, name: string): T {
    const value = record[name];
    if (value === undefined) throw new Error(`Dots.svelte: ${name} is not known`);
    return value;
  }

  const shares = $derived(Object.fromEntries(sizes.map(({ name, value }) => [name, value])));

  /** The lit dots of a state as lines of no length with round ends, gathered by how thick they are. */
  function lines({ screen, size, mark }: State): [thick: number, line: string][] {
    const [share, swollen] = [known(shares, size), known(shares, "Swollen")];
    const gathered = new Map<number, string>();
    for (const [x, y] of known(screens, screen).lit) {
      const far = Math.hypot(x - pointer.x, y - pointer.y) / swell;
      const near = mark === "pointer" ? Math.max(0, 1 - far) : 0;
      const thick = near > 0 ? Math.round((share + (swollen - share) * near) * 10) / 10 : share;
      gathered.set(thick, `${gathered.get(thick) ?? ""}M${x} ${y}h0`);
    }
    return [...gathered];
  }
</script>

<!-- What dots say. Each screen is drawn from the letters a test of the crate keeps of it, on the field it stands on. -->
<Section id="dots" {numeral} title={m.dots()} lede={m.dots_lede()}>
  <svg class="absolute size-0" aria-hidden="true">
    <defs>
      <pattern id="dot-field" x="-0.5" y="-0.5" width="2" height="2" patternUnits="userSpaceOnUse">
        <path
          class="stroke-(--field) [stroke-linecap:round]"
          stroke-width={known(shares, "Field")}
          d="M1.5 0.5h0M0.5 1.5h0"
        />
      </pattern>
    </defs>
  </svg>
  <div class="mt-10 grid grid-cols-[repeat(auto-fill,minmax(240px,1fr))] gap-4">
    {#each states as state (state.name)}
      {@const accent = state.word === "fill-onaccent"}
      {@const stroke = accent || state.screen === "new" ? "stroke-signal" : state.word === "fill-muted" ? "stroke-muted" : "stroke-ink"}
      <figure class="m-0 border border-hair bg-panel">
        <div class="overflow-hidden border-b border-hair bg-ground">
          <svg viewBox="0 -0.5 28 24" class="block h-35 w-full overflow-visible fill-none" aria-hidden="true">
            <rect x="-60" y="-10" width="150" height="40" fill="url(#dot-field)" />
            {#if state.word}
              <path
                class={[accent ? "fill-accent" : "fill-panel", (state.screen === "there" || state.screen === "away") && stroke]}
                d="M1.5 1.5H24.1L26.5 3.9V18.5H1.5Z"
                vector-effect="non-scaling-stroke"
              />
              <path
                class={[stroke, "stroke-(length:--stroke-line)"]}
                d="M14 18.5V21M10 21H18"
                vector-effect="non-scaling-stroke"
              />
            {/if}
            <g class={[state.dots, "[stroke-linecap:round]", accent && "opacity-70"]}>
              {#each lines(state) as [thick, line] (thick)}<path stroke-width={thick} d={line} />{/each}
            </g>
            {#if state.mark === "crosshair"}
              <g class={[state.dots, "stroke-(length:--stroke-mark) [&>*]:[vector-effect:non-scaling-stroke]"]}>
                <circle cx={middle.x} cy={middle.y} r="1.67" />
                {#each [[1, 0], [0, 1], [-1, 0], [0, -1]] as [x, y] (`${x} ${y}`)}
                  <line
                    x1={middle.x + x * 1.3}
                    y1={middle.y + y * 1.3}
                    x2={middle.x + x * 2.67}
                    y2={middle.y + y * 2.67}
                  />
                {/each}
              </g>
            {/if}
            {#if state.word}
              <text
                class={["font-display font-semibold", state.word]}
                x={middle.x}
                y={middle.y}
                font-size="2.9"
                text-anchor="middle"
                dominant-baseline="central">desk</text
              >
            {/if}
            {#if state.mark === "pointer"}
              <circle class="fill-panel" cx={pointer.x} cy={pointer.y} r="1.8" />
              <circle class="fill-ink" cx={pointer.x} cy={pointer.y} r="1.15" />
            {/if}
          </svg>
        </div>
        <figcaption class="flex flex-col gap-0.5 px-3.5 py-2.5 text-sm text-muted">
          <code class="text-ink">{state.name}</code>{state.says}
        </figcaption>
      </figure>
    {/each}
  </div>
  <p class="mt-4 flex flex-wrap items-baseline gap-x-6 gap-y-2 text-sm text-muted">
    {m.dots_kept()}
    <a class="link" href={localizeHref("/parts/board/")}>{m.dots_board()} <span aria-hidden="true">→</span></a>
  </p>
  <Panel class="mt-8 grid grid-cols-[repeat(auto-fill,minmax(128px,1fr))] gap-x-6 gap-y-7 px-6 py-6">
    {#each sizes as { name, value } (name)}
      <figure class="m-0 grid content-start gap-2.5">
        <div class="lattice h-16" style:--share="var(--dot-{name.toLowerCase()})"></div>
        <figcaption class="grid gap-0.5 text-sm text-muted">
          <code class="text-ink">Dot::{name}</code>
          <span class="tabular-nums">{value}</span>
          <span>{known(uses, name)}</span>
        </figcaption>
      </figure>
    {/each}
  </Panel>
</Section>

<style>
  /* Dots of a size on their lattice, 8px to half a step. */
  .lattice {
    --r: calc(8px * var(--share) / 2);
    --dot: radial-gradient(circle, var(--ink) calc(var(--r) - 0.25px), transparent calc(var(--r) + 0.25px));
    background-image: var(--dot), var(--dot);
    background-size: 16px 16px;
    background-position:
      0 0,
      8px 8px;
  }
</style>
