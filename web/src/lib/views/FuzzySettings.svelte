<script lang="ts">
  // 多値・t ノルム・関係の合成の ⚙ の項目（文書 32 の BA7）。値は item.view に入れる。鍵の意味は core/src/views/fuzzy.rs の頭。
  // - 2 変数の関数の行: [0, 1] の演算として見る（角の 4 点と、t ノルムの条件）
  // - 関係の合成の行: 見るマス（表をたたいても、▶ でも選べる）
  import EditableValue from '../EditableValue.svelte'
  import { compositionAt, compositionSize } from './fuzzyView'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const size = $derived(compositionSize(item))
  const at = $derived(size ? compositionAt(item.view, size, item.viewFrame) : null)
  /** マス (i, j) の真ん中の座標を入れる（たたいたときと同じ鍵） */
  function see(i: number, j: number) {
    if (!size) return
    const [m, k, n] = size
    const [row, col] = [Math.min(Math.max(Math.round(i), 1), m), Math.min(Math.max(Math.round(j), 1), n)]
    onView({ rcX: k + col + 0.5, rcY: -(k + row) - 0.5 })
  }
</script>

{#if size && at}
  <div class="fuzzy-row">
    <span class="label">見るマス</span>
    <span class="value">i = <EditableValue chars={4} value={at[0]} label={`合成の表の行の番号（1 から ${size[0]}）`} onChange={(v) => see(v, at[1])} /></span>
    <span class="value">j = <EditableValue chars={4} value={at[1]} label={`合成の表の列の番号（1 から ${size[2]}）`} onChange={(v) => see(at[0], v)} /></span>
  </div>
{:else}
  <label class="check">
    <input type="checkbox" checked={item.view?.tnorm === true} onchange={(e) => onView({ tnorm: e.currentTarget.checked || undefined })} />
    [0, 1] の演算として見る（角の 4 点と、t ノルムの条件）
  </label>
{/if}

<style>
  .fuzzy-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
  }
</style>
