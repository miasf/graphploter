<script lang="ts">
  // 行列と流れの展開の ⚙ の項目。図に出すもの・項の番号は、行の下の欄（ExpansionPanel.svelte）。鍵の意味は core/src/views/expansion.rs の頭
  // 入り切りのスイッチはいちばん上（押しても、押した所は動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { expansionKind } from './expansionRows'

  let { item, onView, field }: ViewPanelProps = $props()

  const kind = $derived(expansionKind(item))
  const on = $derived(item.view?.exp === true)
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }
  const WORDS = {
    symmetric: '展開して見る（I・S・S² の項ごと。S は対称行列）',
    product: '展開して見る（指数の中身を、次数ごとに）',
    ordered: '展開して見る（指数の中身を、次数ごとに）',
    tree: '展開して見る（根のある木 1 本ごと）',
    flow: '展開して見る（渦の無い部分・湧き出しの無い部分・一定の流れ）',
  } as const
</script>

{#if kind}
  <label class="check">
    <input type="checkbox" checked={on} onchange={(e) => onView({ exp: e.currentTarget.checked || undefined })} />
    {WORDS[kind]}
  </label>
  {#if on}
    {#if kind === 'product' || kind === 'ordered'}
      <div class="sliders">
        <span class="label">足し方</span>
        <select value={item.view?.exform === 'direct' ? 'direct' : 'inside'} aria-label="足し方" onchange={(e) => onView({ exform: e.currentTarget.value === 'direct' ? 'direct' : undefined })}>
          <option value="inside">指数の中身で足して、e の肩に</option>
          <option value="direct">直接足す（I + ∫A + ∬AA + …）</option>
        </select>
      </div>
    {/if}
    {#if kind !== 'symmetric' && kind !== 'flow'}
      <div class="row">
        <span class="label">{kind === 'tree' ? '始めの点からの幅 h' : '文字のままの時刻を、どこまで進めるか'}</span>
        <EditableValue chars={7} value={num('exlen', kind === 'tree' ? 0.5 : 1)} label={kind === 'tree' ? '幅 h' : '時刻の長さ'} onChange={(v) => v > 0 && onView({ exlen: v })} {...field('view.exlen')} />
      </div>
      <div class="row">
        <span class="label">項の番号（下の棒より先へ進めるとき）</span>
        <EditableValue chars={4} value={num('exk', 2)} label="項の番号" onChange={(v) => v >= 1 && onView({ exk: Math.round(v) })} {...field('view.exk')} />
      </div>
    {/if}
    {#if kind === 'flow'}
      <div class="row">
        <span class="label">1 辺の長さ（周期）</span>
        <EditableValue chars={7} value={num('exper', 2 * Math.PI)} label="1 辺の長さ" onChange={(v) => v > 0 && onView({ exper: Math.abs(v - 2 * Math.PI) < 1e-9 ? undefined : v })} {...field('view.exper')} />
      </div>
      <div class="sliders">
        <span class="label">縁</span>
        <select value={String(item.view?.exedge ?? 'join')} aria-label="縁の条件" onchange={(e) => onView({ exedge: e.currentTarget.value === 'join' ? undefined : e.currentTarget.value })}>
          <option value="join">向かい合う辺がつながる</option>
          <option value="tangent">縁あり: 回る部分が縁に沿う（R·n = 0）</option>
          <option value="zero">縁あり: 縁で p = 0（∇p が縁に垂直）</option>
        </select>
      </div>
      <label class="check">
        <input type="checkbox" checked={item.view?.exmesh === true} onchange={(e) => onView({ exmesh: e.currentTarget.checked || undefined })} />
        三角形の網の辺の上で分ける（平面だけ）
      </label>
    {/if}
  {/if}
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 32px;
  }
</style>
