<script lang="ts">
  import Note from "./Note.svelte";
  import Panel from "./Panel.svelte";
  import Section from "./Section.svelte";
</script>

<Section id="modules" title="모듈 / modules">
  <Panel class="px-6 py-5.5">
    <dl class="grid grid-cols-[max-content_1fr] gap-x-7 gap-y-2.5 text-[15px] [&_dd]:text-muted [&_dd_code]:text-ink [&_dt_code]:font-medium [&_dt_code]:text-ink">
      <dt><code>theme</code></dt>
      <dd><code>Scheme</code>: Skeleton 체계의 색 구성 셋, <code>Theme</code>: 구성 하나를 밝음·어둠으로 짝지은 색 토큰, 글꼴 셋</dd>
      <dt><code>draw</code></dt>
      <dd>깎은 판, 점선 테두리, 빗금, 십자 표식, 포커스 링, 고리</dd>
      <dt><code>text</code></dt>
      <dd><code>micro</code>, <code>spaced_line</code>, 모르는 값의 대시</dd>
      <dt><code>motion</code></dt>
      <dd>CSS <code>ease</code>·<code>ease-out</code>·<code>ease-in-out</code>, Tailwind 곡선, <code>cubic-bezier</code></dd>
      <dt><code>a11y</code></dt>
      <dd>화면 읽기 프로그램에 비활성을 알리는 <code>disabled</code>, 줄을 정적 글로 읽히는 <code>static_text</code>, 대화상자가 모달임을 알리는 <code>modal</code>, 그 뒤의 내용을 열려 있는 동안 숨기는 <code>hidden_when</code></dd>
      <dt><code>assets</code></dt>
      <dd>아이콘과 글꼴을 바이너리에: <code>Assets</code>, <code>load_fonts</code></dd>
      <dt><code>callback</code></dt>
      <dd>View가 입력을 알리는 <code>Callback&lt;Event&gt;</code></dd>
      <dt><code>ui</code></dt>
      <dd><code>Toggle</code>, <code>OptionRow</code>, <code>Tip</code>, <code>Toast</code>, <code>AskDialog</code></dd>
      <dt><code>web/</code></dt>
      <dd>같은 선 언어의 웹 판: Skeleton 테마 <code>theme.css</code>와 <code>themes/</code>, 토큰과 유틸리티 <code>line.css</code></dd>
    </dl>
  </Panel>
  <Note>
    컨트롤은 <a href="draft/">시안</a>에서 직접 눌러 볼 수 있습니다. 시안은 Svelte로 먼저 그린 Burrow의 창이고, 사선의
    모든 크기는 거기서 쟀습니다.
  </Note>
</Section>
