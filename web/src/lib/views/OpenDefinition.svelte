<script lang="ts">
  // 「定義を開く」（文書 33 の TS7）: 短い名前の行を、定義だけの行に書き替えるボタン。押した後は、同じ所・同じ幅の「元に戻す」になる。
  // 開き方は definitionPairs.ts、行の書き替えは App.svelte の toggleDefinition。
  // 式のすぐ下に置く（計算の結果で伸び縮みする図・説明より上。ExpressionItem）。注はボタンより下に出るので、押した所は注のせいでは動かない
  import type { PlotItem } from '../types'

  let { item, onToggle }: { item: PlotItem; onToggle: () => void } = $props()
  const back = $derived(item.definition !== undefined && 'before' in item.definition)
</script>

<div class="open-definition">
  <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない -->
  <button type="button" onmousedown={(e) => e.preventDefault()} onclick={onToggle}
    title={back ? '短い名前の式に戻し、足した行を消します' : 'この命令を、教科書の定義だけで書いた式に書き替えます。答えは同じです'}>{back ? '元に戻す' : '定義を開く'}</button>
  {#if item.definition?.note}
    <p>{item.definition.note}</p>
  {/if}
</div>

<style>
  button {
    min-width: 8em;
    margin: 6px 0 0;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  p {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
</style>
