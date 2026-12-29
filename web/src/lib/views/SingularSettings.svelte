<script lang="ts">
  // 特異点のまわり（core/src/views/singular/around.rs）の ⚙。使えない項目は、消さずに薄くする（項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { GERM, GERM_ANGLE, GERM_CHART, GERM_MODE, GERM_MODES, GERM_RADIUS, GERM_SIZE, GERM_STAGE, GERM_TURN, germMode, germOn } from './germRow.ts'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(germOn(item.view))
  const mode = $derived(germMode(item).mode)
  const free = $derived(germMode(item).free)
  const value = (key: string, start: number) => {
    const v = Number(item.view?.[key] ?? start)
    return Number.isFinite(v) ? v : start
  }
  const TAU = 2 * Math.PI
  const bars = $derived([
    { key: GERM_RADIUS, name: '球面の半径 ε', title: '0 なら自動（特異点の近くの形がわかる半径）', from: 0, to: 2, start: 0, used: on && free && (mode === 'link' || mode === 'page') },
    { key: GERM_SIZE, name: 'c の絶対値', title: '式を f(z, w) = c と書いた行では、その c を使う', from: 0, to: 2, start: 1, used: on && mode === 'loops' },
    { key: GERM_TURN, name: 'c の偏角', title: '', from: 0, to: TAU, start: 0, used: on && mode === 'loops' },
    { key: GERM_ANGLE, name: '偏角 θ', title: '', from: 0, to: TAU, start: 0, used: on && mode === 'page' },
  ])
  const opening = $derived(on && mode === 'blow')
</script>

<label class="row">
  <input type="checkbox" checked={on} onchange={(e) => onView({ [GERM]: e.currentTarget.checked ? true : undefined })} />
  特異点のまわりを見る（原点の）
</label>
<label class="row" class:off={!on || !free}>
  <span class="name">見せ方</span>
  <select value={mode} disabled={!on || !free} onchange={(e) => onView({ [GERM_MODE]: e.currentTarget.value })}>
    {#each GERM_MODES as [key, name] (key)}
      <option value={key}>{name}</option>
    {/each}
  </select>
</label>
{#each bars as b (b.key)}
  <div class="row" class:off={!b.used} title={b.title || undefined}>
    <span class="name">{b.name}</span>
    <input type="range" min={b.from} max={Math.max(b.to, value(b.key, b.start))} step="0.01" value={value(b.key, b.start)} disabled={!b.used || field(`view.${b.key}`).expr !== undefined} aria-label={b.name} oninput={(e) => onView({ [b.key]: e.currentTarget.valueAsNumber })} />
    <EditableValue chars={5} value={value(b.key, b.start)} label={b.name} disabled={!b.used} onChange={(v) => onView({ [b.key]: v })} {...field(`view.${b.key}`)} />
  </div>
{/each}
<label class="row" class:off={!opening}>
  <span class="name">座標近傍</span>
  <select value={String(item.view?.[GERM_CHART] ?? '')} disabled={!opening} onchange={(e) => onView({ [GERM_CHART]: e.currentTarget.value || undefined })}>
    <option value="">自動</option>
    <option value="u">w = uz（y = ux）</option>
    <option value="v">z = vw（x = vy）</option>
  </select>
</label>
<div class="row" class:off={!opening}>
  <span class="name">ブローアップの回</span>
  <EditableValue chars={3} value={value(GERM_STAGE, 1)} label="何回目のブローアップを表示するか（1 以上の整数）" disabled={!opening} onChange={(v) => v >= 1 && onView({ [GERM_STAGE]: Math.round(v) })} {...field(`view.${GERM_STAGE}`)} />
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 9.5em;
  }

  .row input[type='range'] {
    flex: 1 1 60px;
    min-width: 40px;
  }

  .row select {
    flex: 1 1 auto;
    min-width: 0;
  }

  .off {
    opacity: 0.5;
  }
</style>
