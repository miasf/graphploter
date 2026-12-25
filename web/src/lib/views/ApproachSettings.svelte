<script lang="ts">
  // 多変数の極限の「自分の経路」の ⚙（issue 127）。値は item.view の paths・panel.paths（approachPaths.ts）。計算と絵は core/src/views/approach.rs
  // 「経路を足す」は並びの上に置き、欄は下へ足す（続けて押しても、押した所は動かない。docs/ui-layout.md）
  import MathInput from '../MathInput.svelte'
  import { latexToText } from '../latex.ts'
  import { pathsOf, putPaths } from './approachPaths'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const paths = $derived(pathsOf(item.view))
  let unread = $state<number[]>([])

  function put(next: string[]) {
    const { patch, unread: bad } = putPaths(next, latexToText)
    unread = bad
    onView(patch)
  }
</script>

<div class="head">
  <span class="label">自分の経路</span>
  <button type="button" onclick={() => put([...paths, ''])}>＋ 経路を足す</button>
</div>
<p class="hint">通る道を (t, t²) か y = x² の形で書くと、道ごとの値を比べます（t → 0 で、近づく先へ行くように）</p>
{#each paths as latex, k (k)}
  <div class="path" class:unread={unread.includes(k)} title={unread.includes(k) ? '式がまだ読めません' : undefined}>
    <span class="label">{k + 1}</span>
    <MathInput small value={latex} placeholder={'(t,t^2)'} label="経路 {k + 1} の式" onInput={(v) => v !== latex && put(paths.map((p, j) => (j === k ? v : p)))} />
    <button type="button" aria-label="経路 {k + 1} を消す" title="この経路を消す" onclick={() => put(paths.filter((_, j) => j !== k))}>×</button>
  </div>
{/each}

<style>
  .head,
  .path {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
    min-height: 36px;
  }
  .head {
    grid-template-columns: minmax(0, 1fr) auto;
  }
  .path.unread {
    opacity: 0.6;
  }
  button {
    min-width: 32px;
    min-height: 32px;
    padding: 4px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 13px;
    cursor: pointer;
  }
</style>
