<script lang="ts">
  import type { Pairing, Ramp, Token } from "./source";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let {
    ramps,
    pairings,
    palettes,
  }: { ramps: Ramp[]; pairings: Pairing[]; palettes: { light: Token[]; dark: Token[] } } = $props();

  const roles: Record<string, string> = {
    primary: "신호 하나: 켜짐, 고름, 새것",
    surface: "바탕과 판, 글과 선: 따뜻한 회색",
  };

  const uses: Record<string, string> = {
    ground: "창 밖의 바탕",
    panel: "창과 상자의 판",
    panel2: "판 위 컨트롤의 hover",
    ink: "중요한 글과 선",
    muted: "아이콘, 덜 중요한 글",
    hair: "나누고 두르는 가는 선",
    faint: "말만 하는 상자의 선",
    accent: "켜짐, 고름, 새것: 신호 하나",
    plate: "알림의 판, 잉크와 같은 색",
    onplate: "판 위의 글",
    onaccent: "주황 위의 글",
  };

  // Every name here must be described, and be a colour of the GPUI Theme too, before the page builds.
  function described(record: Record<string, string>, name: string, what: string): string {
    const text = record[name];
    if (!text) throw new Error(`Colour.svelte: ${what} ${name} has no description`);
    return text;
  }

  function hex(look: Token[], name: string): string {
    const token = look.find((candidate) => candidate.name === name);
    if (!token) throw new Error(`Colour.svelte: --${name} of line.css is not in the GPUI Theme`);
    return token.hex;
  }

  let tokens = $derived.by(() => {
    const paired = new Set(pairings.map(({ name }) => name));
    const unpaired = palettes.light.find(({ name }) => !paired.has(name));
    if (unpaired) throw new Error(`Colour.svelte: Theme::${unpaired.name} is not a token of line.css`);
    return pairings.map((pairing) => ({
      ...pairing,
      use: described(uses, pairing.name, "token"),
      lightHex: hex(palettes.light, pairing.name),
      darkHex: hex(palettes.dark, pairing.name),
    }));
  });
</script>

{#snippet chip(colour: string, hexValue: string)}
  <span class="flex items-center gap-2">
    <span class="h-5 w-7 shrink-0 border border-hair" style:background="var(--color-{colour})"></span>
    <code class="whitespace-nowrap">{colour}</code>
    <code class="text-[12px] text-muted">{hexValue}</code>
  </span>
{/snippet}

<Section id="colour" title="색 / colour">
  <Note>
    사선의 색은 Skeleton의 색 체계를 따릅니다. 역할마다 50에서 950까지 열한 단계를 OKLCH로 두고, 단계마다 그 위에 쓸
    글자색(대비색)을 정합니다. 사선은 신호를 주황 하나로 두니 역할은 <code>primary</code>와 <code>surface</code>
    둘뿐입니다. 값은 <code>web/theme.css</code>에서 그대로 읽었습니다.
  </Note>
  <div class="mt-4 grid gap-4">
    {#each ramps as ramp (ramp.role)}
      <Panel class="px-6 py-5.5">
        <p class="micro"><span class="text-ink">{ramp.role}</span> · {described(roles, ramp.role, "role")}</p>
        <ol class="mt-3.5 flex flex-wrap gap-px border border-hair bg-hair">
          {#each ramp.shades as { shade, oklch } (shade)}
            <!-- Each step in its own colour, its label in the contrast colour Skeleton pairs with it. -->
            <li
              class="flex h-18 min-w-21 flex-1 flex-col justify-between p-2"
              style:background="var(--color-{ramp.role}-{shade})"
              style:color="var(--color-{ramp.role}-contrast-{shade})"
            >
              <span class="micro text-current">{shade}</span>
              <code class="text-[10px] leading-tight">{oklch}</code>
            </li>
          {/each}
        </ol>
      </Panel>
    {/each}
  </div>

  <Note>
    밝음과 어둠은 테마 두 벌이 아니라 한 팔레트의 짝입니다. 토큰마다 밝음에서 쓸 단계와 어둠에서 쓸 단계를 고르고(<code
      >ink</code
    >는 <code>surface-950</code>과 <code>surface-50</code>), 브라우저는 <code>light-dark()</code>로, GPUI는 같은 짝을 sRGB로
    옮긴 <code>Theme::light()</code>와 <code>Theme::dark()</code>로 그립니다. 짝은 <code>web/line.css</code>에서, hex는
    <code>src/theme.rs</code>에서 읽었습니다.
  </Note>
  <Panel class="mt-4 overflow-x-auto px-6 py-3">
    <table class="w-full min-w-170 text-sm whitespace-nowrap">
      <thead>
        <tr class="text-left [&>th]:micro [&>th]:py-2.5 [&>th]:font-medium">
          <th scope="col">토큰</th>
          <th scope="col">밝음</th>
          <th scope="col">어둠</th>
          <th scope="col">쓰임</th>
        </tr>
      </thead>
      <tbody>
        {#each tokens as token (token.name)}
          <tr class="border-t border-faint [&>td]:py-2 [&>th]:py-2">
            <th scope="row" class="text-left font-normal">
              <span class="flex items-center gap-2.5">
                <!-- Both looks in one swatch, split on the diagonal. -->
                <span
                  class="size-6 shrink-0 border border-hair"
                  style:background="linear-gradient(135deg, var(--color-{token.light}) 50%, var(--color-{token.dark}) 50%)"
                ></span>
                <code>{token.name}</code>
              </span>
            </th>
            <td>{@render chip(token.light, token.lightHex)}</td>
            <td>{@render chip(token.dark, token.darkHex)}</td>
            <td class="text-muted">{token.use}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </Panel>
</Section>
