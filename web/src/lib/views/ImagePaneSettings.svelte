<script lang="ts">
  // 写した先の小窓の ⚙（文書 25 の FV14b）。値は画面だけの鍵（../imagePane.ts）なので、行の本体の図は計算し直さない。
  // 入れる前も項目を薄く出しておく（入れても、項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { IMAGE_ABOUT, IMAGE_AREA, IMAGE_CHECK, IMAGE_CIRCLES, IMAGE_CURVE, IMAGE_ON, IMAGE_REGION } from '../imagePane'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.[IMAGE_ON] === true)
  const curves = $derived(item.image?.curves ?? [])
  const curve = $derived(String(item.view?.[IMAGE_CURVE] ?? 'auto'))
  const check_ = $derived(String(item.view?.[IMAGE_CHECK] ?? 'off'))
  const regions = $derived(item.image?.regions ?? [])
  const region = $derived(String(item.view?.[IMAGE_REGION] ?? 'auto'))
</script>

{#snippet check(key: string, text: string, enabled: boolean)}
  <label class="check">
    <input type="checkbox" checked={item.view?.[key] === true} disabled={!enabled} onchange={(e) => onView({ [key]: e.currentTarget.checked || undefined })} />
    {text}
  </label>
{/snippet}

{@render check(IMAGE_ON, '写した先を小窓に出す（格子・図形・カーソルの点）', true)}
{@render check(IMAGE_AREA, '面積の倍率の色（裏返る所は別の色）', on)}
{@render check(IMAGE_CIRCLES, '小さな円のゆがみ（円 → 楕円。小窓の楕円を押すと軸の比）', on)}
<div class="sliders">
  <span class="label">回った回数</span>
  <select value={curve} disabled={!on} aria-label="回った回数を数える曲線" onchange={(e) => onView({ [IMAGE_CURVE]: e.currentTarget.value === 'auto' ? undefined : e.currentTarget.value })}>
    <option value="auto">いちばん上の曲線</option>
    {#each curves as c (c.label)}
      <option value={c.latex}>{c.label}</option>
    {/each}
    {#if curve !== 'auto' && curve !== 'off' && !curves.some((c) => c.latex === curve)}<option value={curve}>（選んだ式がありません）</option>{/if}
    <option value="off">数えない</option>
  </select>
</div>
<div class="sliders">
  <span class="label">像の検査</span>
  <select value={check_} disabled={!on} aria-label="像の検査" onchange={(e) => onView({ [IMAGE_CHECK]: e.currentTarget.value === 'off' ? undefined : e.currentTarget.value })}>
    <option value="off">しない</option>
    <option value="sheets">重なりの枚数の色</option>
    <option value="bends">等角の破れの色</option>
  </select>
</div>
<div class="sliders">
  <span class="label">調べる領域</span>
  <select value={region} disabled={!on || check_ === 'off'} aria-label="像の検査で調べる領域" onchange={(e) => onView({ [IMAGE_REGION]: e.currentTarget.value === 'auto' ? undefined : e.currentTarget.value })}>
    <option value="auto">いちばん上の領域</option>
    {#each regions as r (r.label)}
      <option value={r.latex}>{r.label}</option>
    {/each}
    {#if region !== 'auto' && region !== 'view' && !regions.some((r) => r.latex === region)}<option value={region}>（選んだ式がありません）</option>{/if}
    <option value="view">見えている範囲</option>
  </select>
</div>
{#each IMAGE_ABOUT as key, k (key)}
  {@const value = Number(item.view?.[key] ?? 0)}
  <div class="sliders">
    <span class="label">{k === 0 ? '数える点の横' : '数える点の縦'}</span>
    <input type="range" min="-5" max="5" step="0.1" {value} disabled={!on || field(`view.${key}`).expr !== undefined} aria-label={k === 0 ? '数える点の横' : '数える点の縦'} oninput={(e) => onView({ [key]: e.currentTarget.valueAsNumber || undefined })} />
    <span class="value"><EditableValue chars={5} {value} label={k === 0 ? '数える点の横' : '数える点の縦'} onChange={(v) => onView({ [key]: v || undefined })} {...field(`view.${key}`)} /></span>
  </div>
{/each}
