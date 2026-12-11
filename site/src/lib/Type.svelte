<script lang="ts">
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
</script>

<Section id="type" title="글꼴 / type">
  <Panel class="grid gap-5.5 px-6 py-5.5">
    <div class="grid gap-1.5">
      <p class="micro">DISPLAY · Chakra Petch 600</p>
      <p class="font-display text-[clamp(32px,5vw,48px)] leading-[1.1] font-semibold">studio-mac 24800</p>
    </div>
    <div class="grid gap-1.5">
      <p class="micro">SANS · Inter Tight 400 · 500 · 600</p>
      <p class="text-[clamp(20px,3vw,28px)] leading-[1.3]">
        <span class="font-normal">One keyboard,</span>
        <span class="font-medium">one mouse,</span>
        <span class="font-semibold">one desk.</span>
      </p>
    </div>
    <div class="grid gap-1.5">
      <p class="micro">MONO · JetBrains Mono 400 · 500</p>
      <p class="font-mono text-[17px] leading-[1.4]">
        latency 2 ms · port 24800 · <span class="micro text-ink">ml-kem</span>
      </p>
    </div>
  </Panel>
  <Note>
    GPUI 글자에는 자간이 없어서 <code>text::spaced_line</code>이 글리프를 하나씩 밀어 그립니다. 작은 대문자 줄은
    <code>text::micro</code>입니다.
  </Note>
</Section>
