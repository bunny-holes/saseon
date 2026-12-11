<script lang="ts">
  import type { Token } from "./source";
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  let { palettes }: { palettes: { light: Token[]; dark: Token[] } } = $props();

  const roles: Record<string, string> = {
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

  // A token the theme gained must be described here before the page builds.
  function role(name: string): string {
    const text = roles[name];
    if (!text) throw new Error(`Tokens.svelte: Theme::${name} has no description`);
    return text;
  }

  let schemes = $derived([
    { look: "light", palette: palettes.light },
    { look: "dark", palette: palettes.dark },
  ]);

  // The page's tokens set to one theme's colours, so a panel draws in that theme whatever the page's look is.
  const tokensOf = (palette: Token[]) => palette.map(({ name, hex }) => `--${name}: ${hex}`).join("; ");
</script>

<Section id="tokens" title="색 / tokens">
  <Note>
    <code>saseon::theme::Theme</code>의 토큰을 <code>src/theme.rs</code>에서 그대로 읽었습니다. 앱은 밝음과 어둠 가운데
    하나를 전역으로 두고, 모든 부품이 그것만 읽습니다.
  </Note>
  <div class="mt-4 grid grid-cols-[repeat(auto-fit,minmax(340px,1fr))] gap-4">
    {#each schemes as { look, palette } (look)}
      <Panel class="px-6 py-5.5 text-ink" style={tokensOf(palette)}>
        <p class="micro">Theme::{look}()</p>
        <ul class="mt-3.5 grid gap-2">
          {#each palette as token (token.name)}
            <li class="grid grid-cols-[28px_80px_72px_1fr] items-center gap-2.5 text-sm">
              <span class="h-5 w-7 border border-hair" style:background={token.hex}></span>
              <code>{token.name}</code>
              <code class="text-[13px] text-muted">{token.hex}</code>
              <span class="text-muted">{role(token.name)}</span>
            </li>
          {/each}
        </ul>
      </Panel>
    {/each}
  </div>
</Section>
