<script lang="ts">
  // 体積の図の「奥行きの読み方」の ⚙（../sight.ts）。値は画面だけの鍵なので、選んでも行は計算し直さない。
  // 説明の高さは、どれを選んでも同じ（下の項目が動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { isFog, SIGHT, sightOf, SIGHTS } from '../sight'

  let { item, onView }: ViewPanelProps = $props()

  const now = $derived(sightOf(item.view) ?? '')
  const fog = $derived(isFog(item.kind))
  const NOTES = {
    '': '図の 1 点を押すと、その視線の上の値のグラフが札に出ます（横は深さ。合計・一番大きい値とその場所・重心も）。グラフをつまむと、図のその位置に 3 枚の断面が出ます。',
    sum: '1 つの画素が 1 本の視線で、色は、視線の上の値 × 長さの合計です（ほぼ 0 の所は透明）。向こう側に重なった分も足されるので、山が 2 つ並ぶ向きでは 2 倍になります。',
    max: '1 つの画素が 1 本の視線で、色は、視線の上で一番大きい値です（ほぼ 0 の所は透明）。いくつ重なっているかは分かりません（山が 2 つ並ぶ向きでも、1 つのときと同じ色）。',
    depth: '色は、一番大きい値のある所の深さです。0 は、表示範囲の箱を囲む球の手前の端。同点なら手前の深さ、灰色は、どこも同じ値で決まらない所。',
  }
</script>

<div class="read">
  <span class="label">奥行きの読み方</span>
  <select value={now} onchange={(e) => onView({ [SIGHT]: e.currentTarget.value || undefined })}>
    <option value="">まとめない（式の下の見せ方）</option>
    {#each SIGHTS.filter((s) => !fog || s.id !== 'max') as s (s.id)}
      <option value={s.id}>{fog && s.id === 'sum' ? '視線が領域の中を通る長さ' : fog ? '領域に入る深さ（長さ）' : s.label}</option>
    {/each}
  </select>
</div>
<p class="hint sight">{fog && now === 'sum' ? '1 つの画素が 1 本の視線で、色は、視線が領域の中を通る長さです（中で 1、外で 0 の値の合計）。' : fog && now === 'depth' ? '色は、視線が初めて領域に入る深さです。0 は、表示範囲の箱を囲む球の手前の端。' : NOTES[now]}</p>

<style>
  .read {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
  }
  .read .label {
    white-space: nowrap;
  }
  select {
    min-width: 0;
    max-width: 100%;
    font: inherit;
    padding: 2px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
  }
  .sight {
    min-height: 6.2em;
  }
</style>
