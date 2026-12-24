<script lang="ts">
  // 測度と、測度の積分の ⚙ の項目（文書 28 の RL2・RL5・RL7）: 塗り・点の重みの棒・区間で覆う ▶ の段の数・値域を刻む・収束の種類を見比べる
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/views/measure/draw.rs・
  // core/src/views/lebesgue/slices.rs（slice・slicen・slicenodes）・converge.rs（modes・modeseps・modesp）・
  // core/src/views/measure/capacity/draw.rs（caplayers・capcut。文書 41 の CG8）と同じ。
  // 使わない項目も消さずに薄くする（行を書き換えても・入り切りしても、ほかの項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const shown = (key: string) => item.view?.[key] !== false
  const stages = $derived(String(item.view?.stages ?? ''))
  const on = (key: string) => item.view?.[key] === true
  const nodes = $derived(String(item.view?.slicenodes ?? ''))
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }

  /** 段の数: 空なら既定に戻す。1 以上の整数でなければ入れず、前の値に戻す */
  function change(input: HTMLInputElement) {
    const v = Math.floor(Number(input.value))
    if (input.value.trim() === '') onView({ stages: undefined })
    else if (Number.isFinite(v) && v >= 1) onView({ stages: v })
    input.value = stages
  }
</script>

{#snippet check(key: string, label: string)}
  <label class="row">
    <input type="checkbox" checked={shown(key)} onchange={(e) => onView({ [key]: e.currentTarget.checked ? undefined : false })} />
    {label}
  </label>
{/snippet}

{#snippet turn(key: string, label: string)}
  <label class="row">
    <input type="checkbox" checked={on(key)} onchange={(e) => onView({ [key]: e.currentTarget.checked || undefined })} />
    {label}
  </label>
{/snippet}

{@render check('paint', '密度の下・集合の上の部分を塗る')}
{@render check('atoms', '点の重みを棒と ● で描く')}
<label class="row">
  <span class="name">重みの見せ方</span>
  <select value={String(item.view?.bars ?? '')} onchange={(e) => onView({ bars: e.currentTarget.value || undefined })}>
    <option value="">棒（高さ f）と、重みの札</option>
    <option value="column">柱（高さ f × 重み。∫ f dμ の行）</option>
  </select>
</label>
<label class="row">
  <span class="name">覆う段の数</span>
  <input type="text" inputmode="numeric" value={stages} placeholder="7" onchange={(e) => change(e.currentTarget)} />
</label>
{@render turn('slice', '値域を刻む（∫ f dμ の行）')}
<div class="row" class:off={!on('slice') || nodes.trim() !== ''}>
  <span class="name">刻みの数 n</span>
  <EditableValue chars={6} value={num('slicen', 4)} label="値域を等分する数 n" onChange={(v) => onView({ slicen: Math.max(1, Math.round(v)) })} {...field('view.slicen')} />
</div>
<label class="row" class:off={!on('slice')}>
  <span class="name">刻みの分割</span>
  <input
    type="text"
    value={nodes}
    placeholder="等分（Δ や [0,1/4,1] も）"
    title="図の分割の行の名前 Δ か、点の並び [0,1/4,1]。空なら n 等分"
    onchange={(e) => onView({ slicenodes: e.currentTarget.value.trim() || undefined })}
  />
</label>
{@render turn('modes', '収束の種類を見比べる（fₙ → f の行）')}
<div class="row" class:off={!on('modes')}>
  <span class="name">大きさの境目 ε</span>
  <EditableValue chars={6} value={num('modeseps', 0.1)} label="差がこれを超える所の大きさを測る ε" onChange={(v) => onView({ modeseps: v > 0 ? v : undefined })} {...field('view.modeseps')} />
</div>
<div class="row" class:off={!on('modes')}>
  <span class="name">ノルムの p</span>
  <EditableValue chars={6} value={num('modesp', 1)} label="L^p ノルムの p" onChange={(v) => onView({ modesp: v >= 1 ? v : undefined })} {...field('view.modesp')} />
</div>
<div class="row">
  <span class="name">切る層の数</span>
  <EditableValue chars={6} value={num('caplayers', 12)} label="(C)∫・(S)∫ の図で、関数を横に切る層の数" onChange={(v) => onView({ caplayers: Math.max(1, Math.round(v)) })} {...field('view.caplayers')} />
</div>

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

  .row input[type='text'],
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .off {
    opacity: 0.5;
  }
</style>
