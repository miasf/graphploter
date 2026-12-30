<script lang="ts">
  // 複素数の零点の集合の見せ方（core/src/views/complex_zeros.rs）の ⚙: 虚部の上限・点・接ベクトルの角・接錐の拡大・無限遠の窓。
  // 今の見せ方で使わない項目は、消さずに薄くする（項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { ZEROS_AGAIN, ZEROS_ANGLE, ZEROS_LIMIT, ZEROS_POINT, ZEROS_SHRINK, ZEROS_WINDOW, tubeRow, windowName, zeroView, zerosOf } from './zerosRow.ts'

  let { item, onView, field }: ViewPanelProps = $props()

  const row = $derived(zerosOf(item))
  const mode = $derived(zeroView(item.view))
  const names = $derived(row?.names ?? ['z', 'w'])
  /** 決まらない所を調べ直せる見せ方（標本から探す射影・大きさと、管） */
  const again = $derived(mode === 're' || mode === 'im' || mode === 'size' || mode === 'tube' || (mode === null && tubeRow(item) > 0 && item.view?.cz === undefined))
  /** 決めていないときの点（draw.rs と同じ） */
  const START = $derived(mode === 'way' || mode === 'normal' ? [1, 0.5, 0.5, 1, 0.3, 0.7] : [mode === 'size' ? 2 : 0, 0, 0, 0, 0, 0])
  const value = (key: string, start: number) => {
    const v = Number(item.view?.[key] ?? start)
    return Number.isFinite(v) ? v : start
  }
  const bars = $derived([
    { key: ZEROS_LIMIT, name: '虚部の上限 L', title: '解の虚部の大きさ √(u² + v²) がこれ以下の所を調べる・塗る', to: 6, start: 3, used: mode === 'size' || mode === 're' || mode === 'im' },
    { key: ZEROS_ANGLE, name: 't の向きの角', title: '接ベクトルの中で t を回す。0 は it がいちばん接ベクトル、π/2 はいちばん外れる向き', to: 2 * Math.PI, start: 0, used: mode === 'way' || mode === 'normal' },
    { key: ZEROS_SHRINK, name: mode === 'tube' ? '管の ε' : '拡大の ε', title: mode === 'tube' ? '|F| = ε の ε。0 に近づけると、F = 0 の面に近づく（|F| = ε と書いた行では、式の ε を使う）' : '原点の近くを 1/ε 倍に拡大する。0 に近づけると、接錐に近づく', to: 1, start: 0.3, used: mode === 'cone' || mode === 'tube' },
  ])
  /** 点の実部を使う見せ方・虚部も使う見せ方 */
  const spot = $derived(mode === 'way' || mode === 'normal' ? 2 : mode === 'size' || ((mode === 're' || mode === 'im') && names.length > 2) ? 1 : 0)
</script>

{#each bars as b (b.key)}
  <div class="row" class:off={!b.used} title={b.title}>
    <span class="name">{b.name}</span>
    <input type="range" min="0" max={Math.max(b.to, value(b.key, b.start))} step="0.01" value={value(b.key, b.start)} disabled={!b.used || field(`view.${b.key}`).expr !== undefined} aria-label={b.name} oninput={(e) => onView({ [b.key]: Math.max(e.currentTarget.valueAsNumber, b.key === ZEROS_LIMIT ? 0.01 : 0) })} />
    <EditableValue chars={5} value={value(b.key, b.start)} label={b.name} disabled={!b.used} onChange={(v) => (b.key !== ZEROS_LIMIT || v > 0) && onView({ [b.key]: v })} {...field(`view.${b.key}`)} />
  </div>
{/each}
{#each names as n, k (k)}
  <div class="row" class:off={spot === 0} title="調べる点。図の点をつかんでも動かせる">
    <span class="name">点の {mode === 'im' ? 'Im' : 'Re'} {n}{spot === 2 ? `, Im ${n}` : ''}</span>
    {#each [0, 1] as part (part)}
      {@const key = ZEROS_POINT[2 * k + part]}
      {@const used = part === 0 ? spot > 0 : spot > 1}
      <span class:none={part === 1 && spot !== 2}>
        <EditableValue chars={6} value={value(key, START[2 * k + part])} label="点の {part ? 'Im' : 'Re'} {n}" disabled={!used} onChange={(v) => onView({ [key]: v })} {...field(`view.${key}`)} />
      </span>
    {/each}
  </div>
{/each}
<label class="row" class:off={!again} title="解が見つからなかった点・太さの決まらない三角形だけを、今の 2 倍の細かさで調べ直す。変わった所は式の下の注に出る">
  <span class="name">決まらない所を調べ直す</span>
  <input type="checkbox" checked={item.view?.[ZEROS_AGAIN] === true || item.view?.[ZEROS_AGAIN] === 'true'} disabled={!again} onchange={(e) => onView({ [ZEROS_AGAIN]: e.currentTarget.checked || undefined })} />
</label>
<label class="row" class:off={mode !== 'far'}>
  <span class="name">無限遠の窓</span>
  <select value={String(item.view?.[ZEROS_WINDOW] ?? '')} disabled={mode !== 'far'} onchange={(e) => onView({ [ZEROS_WINDOW]: e.currentTarget.value === '' ? undefined : Number(e.currentTarget.value) })}>
    <option value="">自動（無限遠の点が多く見える窓）</option>
    {#each Array.from({ length: names.length + 1 }, (_, k) => k) as k (k)}
      <option value={String(k + 1)}>{windowName(names, k)}</option>
    {/each}
  </select>
</label>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 8.5em;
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
  .none {
    visibility: hidden;
  }
</style>
