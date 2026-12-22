<script lang="ts">
  // 量が近づく極限の ⚙ の項目（文書 28 の RL3・RL6）: δ の段の数・図の描き方（分割の極限では、図は短冊と帯）
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/netlimit/draw.rs・netlimit/partitions/draw.rs と同じ。
  // 出す行は features.ts が決める。項目の数と並びは、どの行でも同じ
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const steps = $derived(String(item.view?.steps ?? ''))
  /** 分割の極限（|Δ| → 0・番号で変わる分割の n → ∞）の行か。種類の文の下の小さなグラフの題から */
  const title = $derived(item.scene?.graphs[0]?.title ?? '')
  const parts = $derived(title.includes('|Δ|') || title.endsWith('と値の広がり') && !title.startsWith('δ'))

  /** 段の数: 空なら既定に戻す。6 より小さい数・数でないものは入れず、前の値に戻す */
  function change(input: HTMLInputElement) {
    const text = input.value.trim()
    const v = Math.floor(Number(text))
    if (text === '') onView({ steps: undefined })
    else if (Number.isFinite(v) && v >= 6) onView({ steps: v })
    input.value = steps
  }
</script>

<label class="row">
  <span class="name">δ の段の数</span>
  <input type="text" inputmode="numeric" value={steps} placeholder={parts ? '10' : '40'} title="δ = 1/2, 1/4, 1/8, … を何段目まで調べるか（6 以上）" onchange={(e) => change(e.currentTarget)} />
</label>
<label class="row">
  <span class="name">図</span>
  <select value={String(item.view?.show ?? '')} onchange={(e) => onView({ show: e.currentTarget.value || undefined })}>
    <option value="">{parts ? '短冊と、下の和から上の和までの帯' : 'δ の線と、最大・最小の点'}</option>
    <option value="ring">{parts ? '短冊だけ' : 'δ の線だけ'}</option>
    <option value="none">描かない</option>
  </select>
</label>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 7em;
  }

  .row select,
  .row input {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
