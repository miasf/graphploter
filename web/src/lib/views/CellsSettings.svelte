<script lang="ts">
  // セルで測るの ⚙ の項目（文書 25 の FV13）: 1 辺を半分にする回数・境目だけ細かく割る・小さなグラフ
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/cells.rs の steps・adapt・graph）。
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  /** 既定は cells.rs の STEPS と同じ数に */
  const STEPS = 6
  const steps = $derived(Number(item.view?.steps ?? STEPS))
  const setSteps = (v: number) => {
    const n = Math.max(0, Math.round(v))
    if (Number.isFinite(n)) onView({ steps: n === STEPS ? undefined : n })
  }
  const adapt = $derived(item.view?.adapt === true || item.view?.adapt === 'true')
</script>

<div class="sliders">
  <span class="label">半分にする回数</span>
  <input
    type="range"
    min="0"
    max="9"
    step="1"
    value={steps}
    aria-label="マスの 1 辺を半分にする回数"
    disabled={field('view.steps').expr !== undefined}
    oninput={(e) => setSteps(e.currentTarget.valueAsNumber)}
  />
  <span class="value"><EditableValue chars={4} value={steps} label="マスの 1 辺を半分にする回数" onChange={setSteps} {...field('view.steps')} /></span>
</div>
<div class="sliders">
  <span class="label">グラフ</span>
  <select value={String(item.view?.graph ?? '')} aria-label="式の下のグラフ" onchange={(e) => onView({ graph: e.currentTarget.value || undefined })}>
    <option value="">自動（面があれば幅、無ければ数）</option>
    <option value="width">挟みの幅</option>
    <option value="count">境目のマスの数</option>
  </select>
</div>
<label class="check">
  <input type="checkbox" checked={adapt} onchange={(e) => onView({ adapt: e.currentTarget.checked || undefined })} />
  境目だけ細かく割る
</label>
<p class="hint">中と決まったマスは、割っても中のままです。境目だけ割っても、面積の挟みは同じ数になります（見るマスの数だけが減ります）。</p>
