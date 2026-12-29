<script lang="ts">
  // 名前の自由な系の ⚙ の項目（文書 25 の FV7）: 軸に出す量・見張る量・計算する時間・時間のグラフ・解き方を比べる
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  // 式の欄は、計算エンジンの文（axes・watch）と、欄に出す LaTeX（axesLatex・watchLatex）の両方を覚える
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import MathInput from '../MathInput.svelte'
  import NumberInput from '../NumberInput.svelte'
  import { latexToText } from '../latex.ts'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  /** 入り切り（既定の値と同じなら消す） */
  const on = (key: string, initial: boolean) => (item.view?.[key] === undefined ? initial : item.view[key] === true || item.view[key] === 'true')
  const put = (key: string, value: boolean, initial: boolean) => onView({ [key]: value === initial ? undefined : value })

  /** 打っている途中で読めない式の欄（前の式のまま描いておく） */
  let unread = $state<Record<string, boolean>>({})
  function putExpr(key: string, latex: string) {
    if (latex.trim() === '') {
      unread[key] = false
      onView({ [key]: undefined, [`${key}Latex`]: undefined })
      return
    }
    try {
      const text = latexToText(latex)
      unread[key] = false
      onView({ [key]: text, [`${key}Latex`]: latex })
    } catch {
      unread[key] = true
    }
  }
  const latexOf = (key: string) => String(item.view?.[`${key}Latex`] ?? item.view?.[key] ?? '')

  const METHODS = [
    ['euler', 'オイラー（傾きの向きへまっすぐ進む）'],
    ['symplectic', '半陰的オイラー（先に進めた値を使う）'],
    ['leapfrog', 'リープフロッグ（位置と速さを半歩ずつずらす）'],
    ['midpoint', '陰的中点（1 歩の真ん中の点を方程式で決める）'],
    ['rk4', '4 次のルンゲ・クッタ（途中の 4 つの傾きの平均）'],
  ] as const
  const h = $derived(Number(item.view?.h ?? 0.1))
  const from = $derived(Number(item.view?.from ?? 0))
  const to = $derived(Number(item.view?.to ?? from + 30))
</script>

{#snippet check(key: string, label: string, initial: boolean)}
  <label class="check">
    <input type="checkbox" checked={on(key, initial)} onchange={(e) => put(key, e.currentTarget.checked, initial)} />
    {label}
  </label>
{/snippet}

{#snippet expr(key: string, label: string, placeholder: string)}
  <div class="line" class:unread={unread[key]} title={unread[key] ? '式がまだ読めません（前の式のまま描いています）' : undefined}>
    <span class="label">{label}</span>
    <MathInput small value={latexOf(key)} {placeholder} {label} onInput={(v) => putExpr(key, v)} />
  </div>
{/snippet}

<div class="states-settings">
  {@render expr('axes', '軸に出す量', 'q,p')}
  {@render expr('watch', '見張る量', '\\frac{p^2}{2}-\\cos q')}
  <p class="hint">
    軸に出す量は、式をカンマで並べます（x_1, y_1; x_2, y_2 のように ; で区切ると、動く点が増えます）。見張る量は時間のグラフになり、変わらなければ「保存」と出ます
  </p>
  <div class="line">
    <span class="label">計算する時間（行に 0 ≤ t ≤ 60 と書けば、そちら）</span>
    <NumberInput value={from} label="時間の始まり" onChange={(v) => onView({ from: v })} />
    <span>から</span>
    <NumberInput value={to} label="時間の終わり" onChange={(v) => onView({ to: v })} />
  </div>
  <div role="group" aria-label="解き方を比べる">
    <span class="label">解き方を比べる（わざと粗い計算を、別の色で重ねる）</span>
    {#each METHODS as [key, label] (key)}
      {@render check(key, label, false)}
    {/each}
    <div class="line">
      <span class="label">刻み h</span>
      <NumberInput value={h} label="解き方を比べる刻み h" onChange={(v) => onView({ h: v === 0.1 ? undefined : v })} />
    </div>
    {@render check('drift', '見張る量の、初めからのずれのグラフ（縦は対数）', false)}
  </div>
  {@render check('graph', '時間のグラフ（全部の状態）', true)}
  {@render check('velocity', '速度の矢印（ベクトルの微分方程式。軸に出す量を選んでいないとき）', true)}
  {@render check('acceleration', '加速度の矢印（ベクトルの微分方程式。軸に出す量を選んでいないとき）', false)}
</div>

<style>
  .states-settings {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .unread {
    outline: 1px solid #c74440;
    border-radius: 4px;
  }
  .hint {
    margin: 0;
    font-size: 0.85em;
    opacity: 0.8;
  }
</style>
