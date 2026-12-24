<script lang="ts">
  // 微分形式の図の ⚙ の項目（文書 39 の WF5）。計算エンジンの側は core/src/views/form_pictures.rs（鍵の意味もそこの頭）
  // 見せ方で使わない項目も薄く出しておく（見せ方を選んでも、項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { fineness, FORM_PICTURES, formChoices, FORM_SHOW, formShow } from './formPictures.ts'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const choices = $derived(formChoices(item))
  const show = $derived(formShow(item))
  const fine = $derived(fineness(show))
  const n = $derived(Number(item.view?.fpn ?? fine?.start ?? 0))
  const unit = $derived(Number(item.view?.fpu ?? 0))
  const pull = $derived(show === 'pull')
</script>

{#snippet number(key: string, text: string, fallback: number, enabled: boolean)}
  <span class="value"><EditableValue chars={5} value={Number(item.view?.[key] ?? fallback)} label={text} onChange={(v) => enabled && onView({ [key]: v })} {...field(`view.${key}`)} /></span>
{/snippet}

{#if choices.length > 1}
  <div class="sliders">
    <span class="label">見せ方</span>
    <select value={show} aria-label="微分形式の見せ方" onchange={(e) => onView({ [FORM_SHOW]: e.currentTarget.value === choices[0] ? undefined : e.currentTarget.value })}>
      {#each choices as c (c)}
        <option value={c}>{FORM_PICTURES[c]}</option>
      {/each}
    </select>
  </div>
  <div class="sliders">
    <span class="label">{fine?.label ?? '細かさ'}</span>
    <input type="range" min={fine?.min ?? 1} max={fine?.max ?? 10} step="1" value={n} disabled={!fine || field('view.fpn').expr !== undefined} aria-label={fine?.label ?? '細かさ'} oninput={(e) => onView({ fpn: e.currentTarget.valueAsNumber })} />
    <span class="value"><EditableValue chars={5} value={n} label="細かさ" onChange={(v) => fine && v >= 1 && onView({ fpn: Math.round(v) })} {...field('view.fpn')} /></span>
  </div>
  {#if choices.includes('lines') && choices.includes('arrows')}
    <div class="sliders">
      <span class="label">線 1 本の値</span>
      <input type="range" min="0" max="5" step="0.1" value={unit} disabled={show !== 'lines' || field('view.fpu').expr !== undefined} aria-label="線 1 本の値（0 なら自動）" oninput={(e) => onView({ fpu: e.currentTarget.valueAsNumber || undefined })} />
      <span class="value"><EditableValue chars={5} value={unit} label="線 1 本の値（0 なら自動）" onChange={(v) => onView({ fpu: v > 0 ? v : undefined })} {...field('view.fpu')} /></span>
    </div>
  {/if}
  {#if choices.includes('area') && (choices.includes('value') || choices[0] !== 'area')}
    <label class="check">
      <input type="checkbox" disabled={show !== 'area'} checked={item.view?.fpswap === true} onchange={(e) => onView({ fpswap: e.currentTarget.checked || undefined })} />
      2 本の矢印を入れ替える（値の符号と、回る向きが逆になる）
    </label>
  {/if}
  {#if choices.includes('pull')}
    {#each [0, 1] as k (k)}
      <div class="sliders">
        <span class="label">元の{k === 0 ? '横' : '縦'}の範囲</span>
        {@render number(`fplo${k}`, `元の${k === 0 ? '横' : '縦'}の下端`, 0, pull)}
        {@render number(`fphi${k}`, `元の${k === 0 ? '横' : '縦'}の上端`, 1, pull)}
      </div>
    {/each}
  {/if}
  <p class="hint">図の丸い点は、つかんで動かせます（2D の表示）</p>
{/if}
