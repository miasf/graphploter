<script lang="ts">
  // 番号ごとの項の図の ⚙ の項目。鍵の意味は core/src/views/opened.rs の表、値の読み書きは openedRow.ts。
  // 欄はいつも同じ数だけ出し、使えないものは薄くする（見方を替えても、押した所は動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { isOpenable, seeCell, sizesOf, toggled, WAYS } from './openedRow'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.opensum === true)
  const openable = $derived(isOpenable(item))
  const s = $derived(sizesOf(item))
  const held = $derived(typeof item.view?.opk === 'number' && s && item.view.opk < s.count ? item.view.opk : null)
</script>

<label class="check" class:off={!openable}>
  <input type="checkbox" checked={on} disabled={!openable} onchange={() => onView(toggled(item))} />
  番号ごとの項を開く
</label>
{#if !openable}
  <p class="hint">数だけの表からは、もとの表 2 枚は分かりません。C = AB か Σ の形で書いた行なら開けます</p>
{:else if on && s}
  <div class="sliders">
    <span class="label">見せ方</span>
    <select value={s.paths ? 'paths' : 'table'} disabled={!s.tables} aria-label="番号ごとの項の見せ方" onchange={(e) => onView({ opview: e.currentTarget.value, opframe: undefined })}>
      <option value="table">{s.tables ? '表 2 枚と棒' : '番号ごとの棒'}</option>
      <option value="paths" disabled={!s.tables}>中間の点を通る道</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">足し方と掛け方</span>
    <select value={String(item.view?.opway ?? '')} disabled={s.way === null} aria-label="足し方と掛け方" onchange={(e) => onView({ opway: e.currentTarget.value || undefined })}>
      <option value="">式に書いたまま</option>
      {#each WAYS as w (w.key)}
        <option value={w.key}>{w.name}</option>
      {/each}
    </select>
  </div>
  <div class="opened-row" class:off={s.rows * s.cols === 1}>
    <span class="label">見る成分</span>
    <span class="value">行 <EditableValue chars={4} value={s.at[0]} label={`答えの行の番号（${s.base[0]} から ${s.base[0] + s.rows - 1}）`} onChange={(v) => onView(seeCell(s, v, s.at[1]))} /></span>
    <span class="value">列 <EditableValue chars={4} value={s.at[1]} label={`答えの列の番号（${s.base[1]} から ${s.base[1] + s.cols - 1}）`} onChange={(v) => onView(seeCell(s, s.at[0], v))} /></span>
  </div>
  <div class="opened-row">
    <span class="label">{s.letter} を止める</span>
    <input
      type="range"
      min="0"
      max={s.count}
      step="1"
      value={held === null ? 0 : held + 1}
      disabled={s.count === 0}
      aria-label={`${s.letter} を止める（左の端は、全部を足す）`}
      oninput={(e) => onView({ opk: e.currentTarget.valueAsNumber > 0 ? e.currentTarget.valueAsNumber - 1 : undefined })}
    />
    <span class="value held">{held === null ? '全部' : `${held + 1} 番目`}</span>
  </div>
  <div class="opened-row">
    <span class="label">棒の右の端の値</span>
    <span class="value"><EditableValue chars={7} value={Number(s.scale.toPrecision(5))} label="棒の右の端の値（ほかの行の棒と同じ目盛りで比べるとき）" onChange={(v) => onView({ opscale: v })} {...field('view.opscale')} /></span>
    <button type="button" disabled={item.view?.opscale === undefined} onclick={() => onView({ opscale: undefined })}>自動</button>
  </div>
  {#if s.cut}
    <div class="opened-row">
      <span class="label">見せる項の数</span>
      <span class="value"><EditableValue chars={5} value={s.count} label="見せる項の数" onChange={(v) => v >= 1 && onView({ opn: Math.round(v) })} {...field('view.opn')} /></span>
    </div>
  {/if}
  {#each s.free as f (f.key)}
    <div class="opened-row">
      <span class="label">{f.name} の値</span>
      <span class="value"><EditableValue chars={7} value={f.value} label={`項を計算する ${f.name} の値`} onChange={(v) => onView({ [f.key]: v })} {...field(`view.${f.key}`)} /></span>
    </div>
  {/each}
  <div class="opened-row">
    <button type="button" onclick={() => onView({ opframe: undefined })}>今の表示範囲に合わせる</button>
  </div>
{/if}

<style>
  .opened-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    min-height: 28px;
  }
  .opened-row input {
    flex: 1;
    min-width: 80px;
  }
  .held {
    min-width: 5em;
  }
  .off {
    opacity: 0.5;
  }
  button {
    padding: 4px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: none;
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
</style>
