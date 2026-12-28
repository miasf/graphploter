<script lang="ts">
  // 順序と履歴の展開の ⚙（core/src/views/histories.rs。鍵の意味はそこの表）: 4 つの見方を 1 つの欄で切り替え、項の番号はスライダー。
  // 項目は行の種類だけで決まり、見方・次数では出し入れしない（docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const kind = $derived(item.kind ?? '')
  const path = $derived(kind.includes('反復積分') || /\\operatorname\{sig\}|\\int/.test(item.latex) && !item.scene?.lines.every((l) => l.name !== '道'))
  const lagged = $derived(kind.includes('遅れの積'))
  const poles = $derived(kind.includes('遠くから見た電荷'))
  const ordered = $derived(kind.includes('順番のある指数'))
  const open = $derived(item.view?.exopen === true || item.view?.exopen === 'true')
  /** 展開の図が出ているか（道は、いつも出ている） */
  const active = $derived(path || open)
  const show = $derived(String(item.view?.exshow ?? (path || lagged ? 'term' : 'sum')))
  const low = $derived(path ? 1 : 0)
  const high = $derived(path ? 3 : lagged ? 4 : 20)
  const n = $derived(Number(item.view?.exn ?? 2))
  const at = $derived(Number(item.view?.exat ?? NaN))
  /** 今の時刻（⚙ で選んでいなければ、注の始め y(8) = … の番号） */
  const time = $derived(Number.isFinite(at) ? at : Number(/\((-?\d+)\)/.exec(item.scene?.notes.find((t) => /^\S+\(-?\d+\) /.test(t)) ?? '')?.[1] ?? 1))
</script>

{#if active}
  <div class="sliders">
    <span class="label">見方</span>
    <select value={show} aria-label="展開の見方" onchange={(e) => onView({ exshow: e.currentTarget.value })}>
      <option value="whole">{path ? '元の道' : '元の式'}</option>
      <option value="term">選んだ 1 項</option>
      <option value="sum">足した所まで</option>
      <option value="rest">元との差</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">項の番号</span>
    <input type="range" min={low} max={Math.max(high, n)} step="1" value={n} disabled={field('view.exn').expr !== undefined} aria-label="項の番号（次数）" oninput={(e) => onView({ exn: e.currentTarget.valueAsNumber })} />
    <span class="value"><EditableValue chars={3} value={n} label="項の番号（次数）" onChange={(v) => v >= low && Number.isInteger(v) && onView({ exn: v })} {...field('view.exn')} /></span>
  </div>
  {#if lagged}
    <div class="sliders">
      <span class="label">時刻</span>
      <input type="range" min="1" max={Math.max(12, time)} step="1" value={time} disabled={field('view.exat').expr !== undefined} aria-label="組を見る時刻" oninput={(e) => onView({ exat: e.currentTarget.valueAsNumber })} />
      <span class="value"><EditableValue chars={4} value={time} label="組を見る時刻" onChange={(v) => Number.isInteger(v) && onView({ exat: v })} {...field('view.exat')} /></span>
    </div>
    <label class="check">
      <input type="checkbox" checked={item.view?.exsym === true} onchange={(e) => onView({ exsym: e.currentTarget.checked || undefined })} />
      2 次の表を対称にする（(i, j) と (j, i) を平均）
    </label>
  {:else if poles}
    <div class="sliders">
      <span class="label">見る中心</span>
      <span class="value"><EditableValue chars={6} value={Number(item.view?.excx ?? 0)} label="見る中心の横の座標" onChange={(v) => onView({ excx: v })} {...field('view.excx')} /></span>
      <span class="value"><EditableValue chars={6} value={Number(item.view?.excy ?? 0)} label="見る中心の縦の座標" onChange={(v) => onView({ excy: v })} {...field('view.excy')} /></span>
    </div>
  {:else if ordered}
    <label class="check">
      <input type="checkbox" checked={item.view?.exswap === true} onchange={(e) => onView({ exswap: e.currentTarget.checked || undefined })} />
      2 つの時刻の A を交換した差の矢印
    </label>
  {/if}
{/if}
