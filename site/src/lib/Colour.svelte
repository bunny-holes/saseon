<script lang="ts">
  import type { Pairing, Scheme } from "./source";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let { schemes, pairings, tokens }: { schemes: Scheme[]; pairings: Pairing[]; tokens: Pairing[] } = $props();

  const looks: Record<string, string> = {
    saseon: "기본. 따뜻한 회색 위에 주황 신호 하나",
    silseon: "차가운 회색 위에 파랑 신호 하나, 조용하고 평평하게",
    gwangseon: "먹과 종이 위에 호박색 신호. 어둠이 먼저라, 신호와 상태가 400에서 먹 위에 밝게 앉습니다",
  };

  const roles: Record<string, string> = {
    primary: "신호: 켜짐, 고름, 새것",
    secondary: "둘째 신호",
    tertiary: "셋째 신호",
    success: "잘 된 것",
    warning: "살펴볼 것",
    error: "실패한 것",
    surface: "바탕과 판, 글과 선",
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
    onaccent: "신호 위의 글",
  };

  // Every name here must be described before the page builds.
  function described(record: Record<string, string>, name: string, what: string): string {
    const text = record[name];
    if (!text) throw new Error(`Colour.svelte: ${what} ${name} has no description`);
    return text;
  }

  // line.css and Theme::new pair the same tokens out of the same shades, or the page does not build.
  let paired = $derived.by(() => {
    const unpaired = tokens.find(({ name }) => !pairings.some((pairing) => pairing.name === name));
    if (unpaired) throw new Error(`Colour.svelte: Theme::${unpaired.name} is not a token of line.css`);
    return pairings.map((pairing) => {
      const token = tokens.find(({ name }) => name === pairing.name);
      if (!token) throw new Error(`Colour.svelte: --${pairing.name} of line.css is not paired by Theme::new`);
      if (token.light !== pairing.light || token.dark !== pairing.dark)
        throw new Error(`Colour.svelte: --${pairing.name} is ${pairing.light}/${pairing.dark} in line.css, ${token.light}/${token.dark} in Theme::new`);
      return { ...pairing, use: described(uses, pairing.name, "token") };
    });
  });
</script>

{#snippet chip(colour: string)}
  <span class="flex items-center gap-2">
    <span class="h-5 w-7 shrink-0 border border-hair" style:background="var(--color-{colour})"></span>
    <code class="whitespace-nowrap">{colour}</code>
  </span>
{/snippet}

<Section id="colour" title="색 / colour">
  <Note>
    사선의 색은 Skeleton의 색 체계를 그대로 따릅니다. 색 구성 하나가 Skeleton의 테마 하나입니다: 일곱 역할마다 50에서
    950까지 열한 단계를 OKLCH로 두고, 단계마다 그 위에 쓸 글자색(대비색)을 정합니다. 구성은 셋을 내장하고 기본은
    <code>saseon</code>이며, 다른 구성은 <code>data-theme</code>로 페이지에도, 상자 하나에도 씌웁니다. 아래 판은 저마다 제
    구성으로 그렸습니다. 값은 <code>web/themes/</code>에서 그대로 읽었고, GPUI의 <code>Scheme</code>도 같은 수입니다. 둘이
    다르면 크레이트의 시험이 실패합니다.
  </Note>
  <div class="mt-4 grid gap-4">
    {#each schemes as scheme (scheme.name)}
      <div data-theme={scheme.name}>
        <Panel class="px-6 py-5.5">
          <p class="micro"><span class="text-ink">{scheme.name}</span> · {described(looks, scheme.name, "scheme")}</p>
          <div class="mt-3.5 grid gap-2.5">
            {#each scheme.ramps as ramp (ramp.role)}
              <div class="grid gap-1.5 sm:grid-cols-[9rem_1fr] sm:items-center">
                <p class="micro text-[10.5px]">
                  <span class="text-ink">{ramp.role}</span>
                  {#if ramp.same}· {ramp.same}와 같음{:else}· {described(roles, ramp.role, "role")}{/if}
                </p>
                <ol class="flex flex-wrap gap-px border border-hair bg-hair">
                  {#each ramp.shades as { shade, oklch } (shade)}
                    <!-- Each step in its own colour, its label in the contrast colour Skeleton pairs with it. -->
                    <li
                      class="flex h-12 min-w-14 flex-1 flex-col justify-between px-1.5 py-1"
                      style:background="var(--color-{ramp.role}-{shade})"
                      style:color="var(--color-{ramp.role}-contrast-{shade})"
                      title={oklch ? `oklch(${oklch})` : undefined}
                    >
                      <span class="font-mono text-[10px] leading-none">{shade}</span>
                      {#if !ramp.same}<code class="text-[9px] leading-tight">{oklch}</code>{/if}
                    </li>
                  {/each}
                </ol>
              </div>
            {/each}
          </div>
        </Panel>
      </div>
    {/each}
  </div>

  <Note>
    밝음과 어둠은 테마 두 벌이 아니라 한 구성의 짝입니다. 토큰마다 밝음에서 쓸 단계와 어둠에서 쓸 단계를 고르고(<code
      >ink</code
    >는 <code>surface-950</code>과 <code>surface-50</code>), 브라우저는 <code>light-dark()</code>로, GPUI는 같은 짝을
    <code>Theme::new</code>로 그립니다. 짝은 <code>web/line.css</code>에서 읽었고, <code>src/theme.rs</code>의 짝과 하나라도
    다르면 이 페이지가 만들어지지 않습니다.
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
        {#each paired as token (token.name)}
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
            <td>{@render chip(token.light)}</td>
            <td>{@render chip(token.dark)}</td>
            <td class="text-muted">{token.use}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </Panel>
</Section>
