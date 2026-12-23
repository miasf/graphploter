<script lang="ts">
  // 2 変数のフーリエ変換・ラドン変換の ⚙ の項目（文書 30 の DF9）。計算の側は core/src/views/plane_transform.rs（鍵の名前の一覧はその頭）、
  // 小窓は PlaneTransformPanel.svelte。どの 2 変数の関数・集合の行にも出るので、ひとまとめに畳んでおく。
  // 使わない項目も消さずに薄くする（選び直しても、ほかの項目の位置が動かない。docs/ui-layout.md）
  import { untrack } from 'svelte'
  import EditableValue from '../EditableValue.svelte'
  import { PASSES, passShape } from './planePane'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const mode = $derived(String(item.view?.pfMode ?? ''))
  const waves = $derived(mode === 'fourier')
  const lines = $derived(mode === 'radon')
  /** 使っている行は、開いた形から始める（その後は自分で開け閉めする） */
  let open = $state(untrack(() => !!item.view?.pfMode))
  const pass = $derived(passShape(item).kind)

  const num = (key: string, initial: number) => {
    const v = Number(item.view?.[key] ?? item.scene?.keep[key] ?? initial)
    return Number.isFinite(v) ? v : initial
  }
  const text = (key: string, initial: string) => String(item.view?.[key] ?? initial)
</script>

{#snippet value(key: string, label: string, off: boolean, least = -Infinity, initial = 0)}
  <div class="row" class:off>
    <span class="name">{label}</span>
    <EditableValue chars={8} value={num(key, initial)} {label} onChange={(v) => v >= least && onView({ [key]: v })} {...field(`view.${key}`)} />
  </div>
{/snippet}

{#snippet choice(key: string, label: string, options: readonly (readonly [string, string])[], off: boolean)}
  <label class="row" class:off>
    <span class="name">{label}</span>
    <select value={text(key, options[0][0])} onchange={(e) => onView({ [key]: e.currentTarget.value === options[0][0] ? undefined : e.currentTarget.value })}>
      {#each options as [v, name] (v)}<option value={v}>{name}</option>{/each}
    </select>
  </label>
{/snippet}

{#snippet check(key: string, label: string, initial: boolean, off: boolean)}
  <label class="row" class:off>
    <input
      type="checkbox"
      checked={item.view?.[key] === undefined ? initial : item.view[key] === true}
      onchange={(e) => onView({ [key]: e.currentTarget.checked === initial ? undefined : e.currentTarget.checked })}
    />
    {label}
  </label>
{/snippet}

<details class="plane-settings" bind:open>
  <summary>周波数の図・直線の積分の図</summary>
  {@render choice('pfMode', '出す図', [['', '出さない'], ['fourier', '周波数の図（フーリエ変換）'], ['radon', '直線の積分の図（ラドン変換）']], false)}
  <p class="hint">式の下に小窓が出ます。調べるのは、図に出る四角の中だけです</p>
  {@render value('pfX', '範囲の真ん中の横', mode === '')}
  {@render value('pfY', '範囲の真ん中の縦', mode === '')}
  {@render value('pfH', '範囲の半分の幅', mode === '', Number.MIN_VALUE, 1)}
  <button type="button" class="fit" disabled={mode === ''} onclick={() => onView({ pfX: undefined, pfY: undefined, pfH: undefined })}>範囲を今の画面に合わせる</button>
  {@render choice('pfN', '1 辺のマスの数', [['256', '256（ふつう）'], ['128', '128（粗い・速い）'], ['512', '512（細かい）'], ['1024', '1024（とても細かい）']], mode === '')}
  {@render choice('pfWindow', '端の窓', [['', '無し（切り取るだけ）'], ['hann', 'ハン（端へ向かって 0 に）'], ['gauss', 'ガウス']], !waves)}
  {@render choice('pfPass', '通す周波数', PASSES, !waves)}
  {@render value('pfR', '半径（輪は外側）', !waves || !['low', 'high', 'ring'].includes(pass), 0)}
  {@render value('pfQ', '輪の内側の半径', !waves || pass !== 'ring', 0)}
  {@render value('pfA', '帯の向き（°）', !waves || pass !== 'strip')}
  {@render value('pfW', '帯の半分の幅', !waves || pass !== 'strip', 0)}
  {@render value('pfU', '点の横 u', !waves || pass !== 'spot')}
  {@render value('pfV', '点の縦 v', !waves || pass !== 'spot')}
  {@render value('pfP', '点のまわりの半径', !waves || pass !== 'spot', 0)}
  {@render check('pfSoft', '縁をなだらかにする（波打ちが減る）', false, !waves || pass === '')}
  {@render check('pfSwap', '通す所と止める所を入れかえる', false, !waves || pass === '')}
  {@render check('pfDraw', '戻した図を、本体の図に重ねる', true, !waves)}
  {@render value('pfF', '見せる周波数の端（0 は自動）', !waves, 0)}
  {@render value('pfT', '直線の角度 θ（°）', !lines, -Infinity, 30)}
  {@render value('pfS', '直線の距離 s', !lines)}
  {@render choice('pfBack', '投影を足し戻す', [['', 'しない'], ['ramp', 'フィルターあり（元に戻る）'], ['hann', 'なめらかなフィルター'], ['plain', 'フィルターなし（ぼける）']], !lines)}
</details>

<style>
  summary {
    min-height: 32px;
    line-height: 32px;
    font-size: 13px;
    cursor: pointer;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }
  .name {
    flex: 0 0 9em;
  }
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
  .off {
    opacity: 0.5;
  }
  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .fit {
    min-height: 28px;
    padding: 2px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-size: 13px;
    cursor: pointer;
  }
  .fit:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
