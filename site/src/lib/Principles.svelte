<script lang="ts">
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";

  const principles = [
    ["선", "경계는 1px 실선 하나입니다. 끊긴 것만 점선으로, 꺼진 것은 빗금으로 그립니다."],
    ["모서리", "상자는 45도로 깎습니다. 깎인 모서리에 붙은 버튼만 같은 방향으로 깎고, 나머지 버튼은 사각형입니다."],
    ["색", "회색 바탕, 밝은 판, 검은 판. 신호는 주황 하나뿐이고, 색은 모두 테마 토큰에서 옵니다."],
    ["기호", "글은 읽어야 하고 기호는 알아봅니다. 화면에는 기호를 두고, 이름은 툴팁과 화면 읽기 프로그램에 줍니다."],
    ["움직이지 않는 화면", "상태가 바뀌어도 주변이 밀리지 않습니다. 바뀌는 자리는 가장 큰 상태의 크기를 미리 잡아 둡니다."],
  ];
</script>

<Section id="principles" title="원칙 / principles">
  <div class="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-4">
    {#each principles as [title, text] (title)}
      <Panel as="article" marks class="px-6 py-5.5">
        <h3 class="mt-1.5 mb-2 font-display text-[22px] leading-tight font-semibold">{title}</h3>
        <p class="text-[15px] text-muted">{text}</p>
      </Panel>
    {/each}
  </div>
</Section>
