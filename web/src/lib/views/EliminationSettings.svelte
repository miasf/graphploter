<script lang="ts">
  // 掃き出しの ⚙ の項目（文書 37 の LN3）。計算エンジンの側は core/src/views/elimination.rs。
  // どこまで掃き出すか・単位行列を右に並べるか。使わない項目も薄く出しておく（項目の位置が動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { fixedElimination, isAugmented } from '../subspacesView'

  let { item, onView }: ViewPanelProps = $props()

  const goal = $derived(String(item.view?.elimgoal ?? ''))
  /** 分解の行（PA = LU）は、行き先が決まっている */
  const split = $derived(/分解/.test(item.kind ?? ''))
  const alone = $derived(!split && !fixedElimination(item) && !isAugmented(item))
</script>

<div class="sliders">
  <span class="label">どこまで</span>
  <select value={goal} disabled={split} aria-label="どこまで掃き出すか" onchange={(e) => onView({ elimgoal: e.currentTarget.value || undefined, elimops: undefined, elimat: undefined })}>
    <option value="">簡約した階段形（ピボットを 1、上も 0 に）</option>
    <option value="echelon">階段形（下だけを 0 に）</option>
  </select>
</div>
<label class="check">
  <input
    type="checkbox"
    checked={item.view?.elimbeside === 'I'}
    disabled={!alone}
    onchange={(e) => onView({ elimbeside: e.currentTarget.checked ? 'I' : undefined, elimops: undefined, elimat: undefined })}
  />
  右に単位行列を並べる（終わると右側が逆行列）
</label>
<!-- 行列の大きさを変えて、選んだ手が使えなくなったとき（誤りの間は、式の下の表が出ない）にも戻せるように -->
<div class="sliders">
  <button type="button" disabled={item.view?.elimops === undefined} onclick={() => onView({ elimops: undefined, elimat: undefined })}>自分で選んだ手を、自動に戻す</button>
</div>
