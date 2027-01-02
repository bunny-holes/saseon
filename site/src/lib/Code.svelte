<script lang="ts">
  let { file, code }: { file: string; code: string } = $props();

  // The block selects whole on a click, to copy: the site sends no script for a copy button.
  // Comments are quieter than the code around them; a Rust attribute (#[…]) is code.
  const isComment = (line: string) => /^\s*(\/\/|#(?!\[))/.test(line);
  let lines = $derived(code.split("\n"));
</script>

<figure class="relative m-0 border border-hair bg-panel rounded-row">
  <figcaption class="micro border-b border-faint px-5 py-3">{file}</figcaption>
  <pre class="overflow-x-auto px-5 py-4 select-all text-[13.5px] leading-[1.7]"><code
      >{#each lines as line, index (index)}{#if index > 0}{"\n"}{/if}<span class={{ "text-muted": isComment(line) }}
          >{line}</span
        >{/each}</code
    ></pre>
</figure>
