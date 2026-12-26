<script lang="ts">
  // パラメータ（a = 1 など）の値を決める部品。
  // 実数モード: スライダー / 複素数モード: 複素平面の上で点を動かす
  import ComplexPad from './ComplexPad.svelte'
  import MathInput from './MathInput.svelte'
  import { addButtons, formatNumber, formatShown, prettyName, sliderStep } from './params'
  import { missingOf } from './evalExpr'
  import type { ParamValue, SliderStyle } from './types'

  interface Props {
    name: string
    value: ParamValue
    slider: SliderStyle
    /** 範囲の式の誤りの説明 */
    error?: string
    /** 「a のスライダーを追加」を押したとき（範囲の式に未定義の文字があるとき） */
    onAddSlider?: (name: string) => void
    onChange: (re: number, im: number) => void
    onSlider: (slider: SliderStyle) => void
    /** 値を自動で動かしているか */
    playing: boolean
    onPlay: () => void
    /** 条件の行（ab > 1 など）があるとき、スライダーの範囲を等分した点ごとに、その値にできるか。無ければ undefined */
    allowed?: boolean[]
  }
  let { name, value, slider, error, onAddSlider, onChange, onSlider, playing, onPlay, allowed }: Props = $props()
  const displayName = $derived(prettyName(name))

  /** 動かせる所を色、条件で動かせない所を灰色の斜線にした帯の背景 */
  const allowedBar = $derived.by(() => {
    if (!allowed || allowed.length < 2 || allowed.every(Boolean)) return null
    const n = allowed.length
    const stops: string[] = []
    for (let k = 0; k < n; k++) {
      const [a, b] = [(k / n) * 100, ((k + 1) / n) * 100]
      const c = allowed[k] ? 'var(--accent, #2d70b3)' : 'transparent'
      stops.push(`${c} ${a}%`, `${c} ${b}%`)
    }
    return `linear-gradient(90deg, ${stops.join(', ')})`
  })

  /** 値を丸める刻み（範囲のおよそ 1/200） */
  const step = $derived(sliderStep(slider))

  /** 範囲の式（入力欄の中身）。式が無い古い設定なら、今の数値 */
  const bounds: [string, string] = $derived(slider.bounds ?? [String(slider.min), String(slider.max)])

  /** 範囲の端を式で決める。数値でも、ほかのパラメータを使った式（b, 2b, a+1 など）でもよい */
  function setBound(side: 0 | 1, latex: string) {
    if (bounds[side] === latex) return
    const next: [string, string] = [bounds[0], bounds[1]]
    next[side] = latex
    onSlider({ ...slider, bounds: next })
  }

  function toggleComplex() {
    const complex = !slider.complex
    onSlider({ ...slider, complex, stack: complex ? false : slider.stack })
    if (!complex && value.im !== 0) onChange(value.re, 0) // 実数モードに戻すときは虚部を 0 に
  }

  /** 範囲で重ねる: 最小値〜最大値で動かしたときに図形が通る領域を描く（実数だけ） */
  function toggleStack() {
    const stack = !slider.stack
    onSlider({ ...slider, stack, complex: stack ? false : slider.complex })
    if (stack && value.im !== 0) onChange(value.re, 0)
  }
</script>

<div class="param">
  <!-- 切り替えで高さが変わる平面・スライダーは共通操作の後ろに置く。 -->
  <div class="modes">
    <button class="mode" class:on={slider.complex} aria-pressed={!!slider.complex} onclick={toggleComplex} title="複素数の値にする">複素数</button>
    <button class="mode stack" class:on={slider.stack} aria-pressed={!!slider.stack} onclick={toggleStack} title="範囲で動かしたときに図形が通る領域を描く">範囲で重ねる</button>
  </div>
  <div class="bounds">
    <MathInput small value={bounds[0]} label="{displayName} の最小値" onInput={(v) => setBound(0, v)} />
    <span class="dots">{slider.complex ? '≤ Re, Im ≤' : `≤ ${displayName} ≤`}</span>
    <MathInput small value={bounds[1]} label="{displayName} の最大値" onInput={(v) => setBound(1, v)} />
  </div>
  {#if slider.stack}
    <p class="value">{displayName} を {formatNumber(slider.min, step, slider.min)} 〜 {formatNumber(slider.max, step, slider.max)} で動かして重ねています</p>
  {:else if slider.complex}
    <ComplexPad re={value.re} im={value.im} min={slider.min} max={slider.max} {step} {onChange} />
    <div class="slider-row">
      <button class="play" class:on={playing} onclick={onPlay} aria-label="{displayName} を{playing ? '止める' : '円に沿って回す'}" title={playing ? '止める' : '絶対値を変えずに、円に沿って回す'}>{playing ? '❚❚' : '▶'}</button>
      <p class="value">
        <!-- 使っている値をそのまま書く（式の欄に書いた細かい値を刻みの桁に丸めない。#267） -->
        {displayName} = {formatShown(value.re, step, slider.min)}
        {value.im < 0 ? '−' : '+'}
        {formatShown(Math.abs(value.im), step, slider.min)}<i>i</i>
      </p>
    </div>
  {:else}
    <div class="slider-row">
    <button
      class="play"
      class:on={playing}
      onclick={onPlay}
      aria-label="{displayName} を{playing ? '止める' : '自動で動かす'}"
      title={playing ? '止める' : '最小値から最大値まで自動で動かす'}>{playing ? '❚❚' : '▶'}</button
    >
    <div class="slider-wrap">
      <input
        class="slider"
        type="range"
        min={slider.min}
        max={slider.max}
        {step}
        value={value.re}
        aria-label="{displayName} の値"
        oninput={(e) => {
          onChange(e.currentTarget.valueAsNumber, 0)
          // 条件で止めたら、つまみも止めた値に戻す
          e.currentTarget.value = String(value.re)
        }}
      />
      {#if allowedBar}
        <div class="allowed" style:background-image={allowedBar} title="色の所だけ動かせます（灰色の所は、条件の行が成り立たない）"></div>
      {/if}
    </div>
    </div>
  {/if}

  {#if !slider.stack}
    <div class="step-row">
      <span>刻み</span>
      <MathInput
        small
        value={slider.stepExpr ?? ''}
        placeholder="自動"
        label="{displayName} の刻み"
        onInput={(v) => onSlider({ ...slider, stepExpr: v })}
      />
    </div>
  {/if}
  {#if error}
    <p class="error">
      {error}
      {#if onAddSlider}
        <!-- 範囲・刻みの欄の決めていない名前（全部。BF23。自分の名前は除く: 自分の範囲には使えない）。行のすぐ上に前の名前から足して、上から書いた順に並べる -->
        {#each addButtons(missingOf(error).filter((n) => n !== name), `${bounds.join(' ')} ${slider.stepExpr ?? ''}`) as b (b.label)}
          <button class="mode" onclick={() => b.names.forEach((n) => onAddSlider(n))}>{b.label}</button>
        {/each}
      {/if}
    </p>
  {/if}
</div>

<style>
  .param {
    display: grid;
    gap: 6px;
    margin-top: 6px;
  }
  .slider-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .slider-wrap {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .slider {
    width: 100%;
    min-width: 0;
    margin: 0;
  }
  /* 条件で動かせる範囲の帯（スライダーの下。つまみの幅の分だけ内側に寄せる） */
  .allowed {
    height: 4px;
    margin: 0 7px;
    border-radius: 2px;
    background-color: var(--border-strong);
    background-blend-mode: normal;
    opacity: 0.85;
  }
  .play {
    width: 28px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--muted);
    font-size: 11px;
    cursor: pointer;
  }
  .play.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .value {
    margin: 0;
    font: 14px var(--mono);
    color: var(--text);
  }
  .bounds {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 7em minmax(0, 1fr);
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
  }
  .error {
    margin: 0;
    font-size: 12px;
    color: #c74440;
  }
  .step-row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
  }
  .step-row :global(.wrap) {
    width: 7em;
  }
  .dots {
    text-align: center;
    overflow-wrap: anywhere;
    font-family: var(--mono);
  }
  .mode {
    padding: 3px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg);
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
  }
  .modes {
    display: flex;
    gap: 6px;
  }
  @media (pointer: coarse) {
    .mode, .play, .slider { min-height: 38px }
    .play { min-width: 38px }
  }
  .mode.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
</style>
