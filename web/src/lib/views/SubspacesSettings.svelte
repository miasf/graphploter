<script lang="ts">
  // 行列の部分空間・最小二乗・直交化の ⚙ の項目（文書 30 の DF4）。計算エンジンの側は core/src/views/subspaces.rs
  // 使わない項目も薄く出しておく（見せ方を選んでも、項目の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import { isEquationFigure, isLinearSystem, matrixViews, MATRIX_VIEW } from '../subspacesView'
  import type { ViewPanelProps } from './panels'
  import TensorGridSettings from './TensorGridSettings.svelte'

  let { item, onView, ask, field }: ViewPanelProps = $props()

  const NAMES = { four: '4 つの部分空間', qr: '直交化（▶ で 1 段ずつ）', fit: '最小二乗（射影と残差）', norm: '作用素ノルムと条件数（単位円の像）', mix: '混ぜ方（像・つぶれる向き・面積の倍率）', cells: '成分の格子（値・断面・足す軸）', elim: '掃き出し（▶ で 1 手ずつ）', equiv: '可逆と同値な条件（表）', spread: '広がりの向きから（1 行を 1 つの点と見る）' } as const
  const views = $derived(matrixViews(item))
  const show = $derived(String(item.view?.[MATRIX_VIEW] ?? ''))
  /** 入力側と出力側を描く図か */
  const sides = $derived(show === 'four' || show === 'fit' || show === 'norm' || isEquationFigure(item))
  /** 円と像は、選ばなければ原点に重ねる（ほかの図は並べる） */
  const side = $derived(String(item.view?.side ?? (show === 'norm' ? 'over' : 'both')))
  const setSide = (v: string) => onView({ side: v === (show === 'norm' ? 'over' : 'both') ? undefined : v })
  const reach = $derived(Number(item.view?.reach ?? 4))
</script>

{#snippet check(key: string, text: string, fallback: boolean, enabled: boolean)}
  <label class="check">
    <input
      type="checkbox"
      checked={item.view?.[key] === undefined ? fallback : item.view[key] === true}
      disabled={!enabled}
      onchange={(e) => onView({ [key]: e.currentTarget.checked === fallback ? undefined : !fallback })}
    />
    {text}
  </label>
{/snippet}

{#if views.length > 0}
  <div class="sliders">
    <span class="label">見せ方</span>
    <select value={show} aria-label="行列の見せ方" onchange={(e) => onView({ [MATRIX_VIEW]: e.currentTarget.value || undefined })}>
      <option value="">ふつうの図</option>
      {#each views as v (v)}
        <option value={v}>{NAMES[v]}</option>
      {/each}
    </select>
  </div>
{/if}
{#if views.length === 0 || (views[0] !== 'qr' && views[0] !== 'spread' && !isLinearSystem(item))}
  <div class="sliders">
    <span class="label">並べ方</span>
    <select value={side} disabled={!sides} aria-label="入力側と出力側の並べ方" onchange={(e) => setSide(e.currentTarget.value)}>
      {#if views.includes('norm')}
        <option value="over" disabled={show !== 'norm'}>原点に重ねる（単位円の像だけ）</option>
      {/if}
      <option value="both">入力側と出力側を並べる</option>
      <option value="input">入力側だけ（原点に）</option>
      <option value="output">出力側だけ（原点に）</option>
    </select>
  </div>
  <div class="sliders">
    <span class="label">描く広さ</span>
    <input type="range" min="1" max="20" step="0.5" value={reach} disabled={!sides || field('view.reach').expr !== undefined} aria-label="描く広さ" oninput={(e) => onView({ reach: e.currentTarget.valueAsNumber })} />
    <span class="value"><EditableValue chars={5} value={reach} label="描く広さ" onChange={(v) => v > 0 && onView({ reach: v })} {...field('view.reach')} /></span>
  </div>
{/if}
{#if views.includes('norm')}
  <!-- 行列の行では、4 つの部分空間の x と同じ項目（見せ方を替えても、項目の位置が動かない） -->
  {@render check('vector', views[0] === 'four' ? '動かせる点（x の成分・円の上の v）' : '円の上の動かせる v と Av', true, show === 'four' || show === 'norm')}
{/if}
{#if views.includes('qr')}
  {@render check('unit', '直交化の終わりに、長さを 1 にする', false, show === 'qr')}
{/if}
{#if show === 'cells'}
  <!-- いちばん下に: 出入りしても、上の項目は動かない -->
  <TensorGridSettings {item} {onView} {ask} {field} />
{/if}
