<script lang="ts">
  // 標構の ⚙ の項目（文書 25 の FV10）: 矢印（向き・速度と加速度）・矢印の長さ・接触円・縮閉線
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/frame.rs の arrows・length・circle・evolute）。
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  /** 面の標構の行（曲線だけの項目を出さない） */
  const surface = $derived((item.kind ?? '').startsWith('曲面の標構'))
  const on = (key: string, initial: boolean) => (item.view?.[key] === undefined ? initial : item.view[key] === true || item.view[key] === 'true')
  const put = (key: string, value: boolean, initial: boolean) => onView({ [key]: value === initial ? undefined : value })
  const length = $derived(Number(item.view?.length ?? 1) || 1)
  const setLength = (v: number) => onView({ length: v > 0 && v !== 1 ? v : undefined })
</script>

<div class="sliders">
  <span class="label">矢印</span>
  <select value={String(item.view?.arrows ?? '')} aria-label="描く矢印" onchange={(e) => onView({ arrows: e.currentTarget.value || undefined })}>
    <option value="">{surface ? '法線 n と主方向 e₁・e₂' : '向き T・N・B（長さ 1）'}</option>
    {#if !surface}<option value="motion">速度 v と加速度 a（接線と法線に分ける）</option>{/if}
    <option value="none">描かない</option>
  </select>
</div>
<div class="sliders">
  <span class="label">矢印の長さ</span>
  <input
    type="range"
    min="0.2"
    max="3"
    step="0.1"
    value={length}
    aria-label="矢印の長さ（1 は画面に合わせた長さ）"
    disabled={field('view.length').expr !== undefined}
    oninput={(e) => setLength(e.currentTarget.valueAsNumber)}
  />
  <span class="value"><EditableValue chars={5} value={length} label="矢印の長さ（1 は画面に合わせた長さ）" onChange={setLength} {...field('view.length')} /></span>
</div>
<label class="check">
  <input type="checkbox" checked={on('circle', true)} onchange={(e) => put('circle', e.currentTarget.checked, true)} />
  {surface ? '主方向の曲がり方の円弧' : '接触円'}
</label>
{#if !surface}
  <label class="check">
    <input type="checkbox" checked={on('evolute', false)} onchange={(e) => put('evolute', e.currentTarget.checked, false)} />
    接触円の中心の跡（縮閉線）
  </label>
{/if}
<p class="hint">
  {#if surface}
    n は曲面の法線、e₁・e₂ はいちばん大きく曲がる向きと、それに直交する向き。向きは長さ 1 で、画面では見やすい長さに伸ばして描きます。
  {:else}
    T は進む向き（接線）、N は曲がる側（法線）、B は両方に直交する向き（従法線。3D だけ）。画面では見やすい長さに伸ばして描きます。グラフの範囲は、曲線の行の範囲です。
  {/if}
</p>
