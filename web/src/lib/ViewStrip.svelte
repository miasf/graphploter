<script lang="ts">
  // 式のすぐ下の、見せ方の切り替え（viewChoices.ts）と、隠れた座標の値のスライダー。
  // 押しても高さ・位置は変わらない（スライダーは、使わない見せ方の間も場所を取ったまま薄くする。docs/ui-layout.md）
  import { playBounce } from './playWords'
  import EditableValue from './EditableValue.svelte'
  import { ndAxisColor } from './ndFrame'
  import type { ViewGroup } from './viewChoices'

  interface Coord {
    k: number
    name: string
    /** 断面の値 */
    value: number
    /** 動かす範囲（端は ±∞ でもよい。式で書いた端なら null: ⚙ の欄で直す）。無ければ、この座標は断面の値で止めている */
    span?: readonly [number, number] | null
    /** 範囲を決めていない値の色塗り（色の範囲は値の全体） */
    auto?: boolean
  }
  interface Props {
    group: ViewGroup | null
    /** 「座標を複素数にする」の今の値（出さない行は undefined） */
    complex?: boolean
    onComplex?: (on: boolean) => void
    /** 複素数の解の射影の今の値（出さない行は undefined） */
    shadow?: boolean
    onShadow?: (on: boolean) => void
    onPick: (id: string) => void
    /** 式が使っている、隠れた座標（全部） */
    coords: Coord[]
    range: readonly [number, number]
    /** 範囲が図に効く見せ方か（断面だけのときは、スライダーの端に使う） */
    ranged: boolean
    onSlice: (k: number, v: number) => void
    /** 値を自動で動かしている座標 */
    playing?: readonly number[]
    onPlay?: (k: number) => void
    /** 0 に戻す（自動の動きも止める） */
    onHome: (k: number) => void
    /** 範囲を決める（null なら動かすのをやめて、断面の値で止める） */
    onSpan: (k: number, span: readonly [number, number] | null) => void
  }
  let { group, complex, onComplex, shadow, onShadow, onPick, coords, range, ranged, onSlice, playing = [], onPlay, onHome, onSpan }: Props = $props()
  const num = (v: number) => (Object.is(v, -0) ? '0' : String(+v.toPrecision(4))).replace('-', '−')
  /** スライダーの端（値がいつも中に入る） */
  function ends(q: Coord): [number, number] {
    const [a, b] = q.span ?? range
    const [lo, hi] = [Number.isFinite(a) ? a : range[0], Number.isFinite(b) ? b : range[1]]
    return [Math.min(lo, q.value), Math.max(hi, q.value)]
  }
  /** 名前の文字と添字（w₂ → w と 2）。小さな添字だけでは見分けにくいので、添字を大きめに出す */
  const letters = (name: string) => [name.replace(/[₀-₉]/g, ''), name.replace(/[^₀-₉]/g, '').replace(/[₀-₉]/g, (d) => String('₀₁₂₃₄₅₆₇₈₉'.indexOf(d)))]
  const whole = (q: Coord) => !!q.span && q.span[0] === -Infinity && q.span[1] === Infinity
</script>

{#if group || complex !== undefined}
  <div class="view-strip" role="group" aria-label={group?.name ?? '座標'}>
    {#if complex !== undefined}
      <button type="button" class="field" aria-pressed={complex} aria-label="座標を複素数にする" title={complex ? '実数の座標に戻す' : '座標を複素数にする（x → x + i w、y → y + i w₂、z → z + i w₃）。実数の図の外にある解も見える'} onmousedown={(e) => e.preventDefault()} onclick={() => onComplex?.(!complex)}>ℂ</button>
    {/if}
    {#if shadow !== undefined}
      <button type="button" class="field shade" aria-pressed={shadow} aria-label="複素数の解の射影" title={shadow ? '複素数の解の射影を消す' : '複素数の解を、実部への射影で重ねる。射影の点を選ぶと、対応する虚部をすべて表示する'} onmousedown={(e) => e.preventDefault()} onclick={() => onShadow?.(!shadow)}>射影</button>
    {/if}
    {#each group?.choices ?? [] as v (v.id)}
      <button type="button" disabled={group?.idle} aria-pressed={group?.value === v.id} title={group?.idle ? '変数を範囲で重ねている間は選べません' : v.title} onmousedown={(e) => e.preventDefault()} onclick={() => onPick(v.id)}>{v.label}</button>
    {/each}
  </div>
{/if}
{#each coords as q (q.k)}
  {@const [lo, hi] = ends(q)}
  <div class="cut" style:--axis={ndAxisColor(q.k)}>
    <span class="name">{letters(q.name)[0]}<sub>{letters(q.name)[1]}</sub></span>
    <input type="range" min={lo} max={hi} step={(hi - lo) / 200} value={q.value} aria-label="{q.name} の値" style:--at="{(100 * (q.value - lo)) / (hi - lo)}%" oninput={(e) => onSlice(q.k, e.currentTarget.valueAsNumber)} />
    <span class="value">{num(q.value)}</span>
    {#if onPlay}
      {@const on = playing.includes(q.k)}
      <button type="button" class="home play" aria-pressed={on} title={playBounce(on, 4)} aria-label={on ? `${q.name} を止める` : `${q.name} を自動で動かす`} onclick={() => onPlay(q.k)}>{on ? '❚❚' : '▶'}</button>
    {/if}
    <button type="button" class="home" disabled={q.value === 0 && !playing.includes(q.k)} title="{q.name} を 0 に戻す" aria-label="{q.name} を 0 に戻す" onclick={() => onHome(q.k)}>⟲</button>
  </div>
  <!-- 範囲の行は、どの見せ方でも同じ高さで出しておく（見せ方を替えても下の行が動かない） -->
  <div class="cut span" class:idle={!ranged} style:--axis={ndAxisColor(q.k)}>
    <span class="label">範囲</span>
    {#if q.span && !whole(q)}
      <EditableValue chars={5} value={q.span[0]} label="{q.name} の範囲の最小" onChange={(v) => q.span && v < q.span[1] && onSpan(q.k, [v, q.span[1]])} />
      <!-- 長い名前（Im y）はすぐ上の段にあるので、くり返さない（ボタンが右へはみ出す） -->
      <span>{#if q.name.length > 2}〜{:else}≤ <i>{q.name}</i> ≤{/if}</span>
      <EditableValue chars={5} value={q.span[1]} label="{q.name} の範囲の最大" onChange={(v) => q.span && v > q.span[0] && onSpan(q.k, [q.span[0], v])} />
    {:else}
      <span class="say">{q.auto ? '値の全体（自動）' : q.span ? '制限なし' : q.span === null ? '式で決めています（⚙）' : '断面の値で止めています'}</span>
    {/if}
    <span class="gap"></span>
    <button type="button" class="chip" aria-pressed={whole(q)} title="{q.name} を実数全体で動かす（定義域の制限なし。もう一度押すと、断面の値の範囲 {num(range[0])} 〜 {num(range[1])} に戻す）" onclick={() => onSpan(q.k, whole(q) ? range : [-Infinity, Infinity])}>ℝ 全体</button>
    {#if coords.length > 1}
      <button type="button" class="chip" aria-pressed={q.span !== undefined || !!q.auto} title="{q.name} も動かして重ねる（切ると、断面の値で止める）" onclick={() => onSpan(q.k, q.span === undefined ? range : null)}>動かす</button>
    {/if}
  </div>
{/each}

<style>
  .view-strip {
    display: flex;
    gap: 3px;
    margin-top: 4px;
    /* 並び切らない種類の行だけ 2 段（段の数は種類で決まるので、押しても行は動かない） */
    flex-wrap: wrap;
  }
  button {
    flex: 1 0 auto;
    padding: 0 6px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 12px;
    white-space: nowrap;
    cursor: pointer;
  }
  .view-strip button {
    height: 28px;
  }
  .view-strip button.field {
    flex: 0 0 36px;
    margin-right: 4px;
    font-size: 16px;
  }
  .view-strip button.shade {
    margin-left: -4px;
    font-size: 13px;
  }
  button:hover:enabled {
    background: var(--hover);
  }
  button[aria-pressed='true'],
  button[aria-pressed='true']:hover:enabled {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .view-strip button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .cut {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    margin-top: 2px;
    padding-left: 7px;
    /* 座標ごとの色（軸の線と同じ）。スライダーと範囲の 2 行を 1 本の線でまとめる */
    box-shadow: inset 3px 0 0 var(--axis);
    font-size: 13px;
  }
  .cut.idle {
    opacity: 0.45;
  }
  .cut .name {
    flex: 0 0 auto;
    min-width: 22px;
    font-size: 15px;
    font-style: italic;
    font-weight: 600;
    line-height: 1;
  }
  .cut .name sub {
    font-size: 11px;
    font-style: normal;
    vertical-align: -3px;
  }
  .cut input {
    /* 溝も自分で描く（ブラウザ任せだと、色によって溝が黒くなる） */
    appearance: none;
    height: 20px;
    margin: 0;
    background: linear-gradient(90deg, var(--axis) var(--at), var(--border-strong) var(--at)) center / 100% 5px no-repeat;
    flex: 1 1 0;
    min-width: 0;
  }
  .cut input::-webkit-slider-thumb {
    appearance: none;
    width: 16px;
    height: 16px;
    border: 2px solid var(--panel);
    border-radius: 50%;
    background: var(--axis);
    box-shadow: 0 0 0 1px var(--axis);
  }
  .cut input::-moz-range-thumb {
    width: 12px;
    height: 12px;
    border: 2px solid var(--panel);
    border-radius: 50%;
    background: var(--axis);
    box-shadow: 0 0 0 1px var(--axis);
  }
  .cut input:focus-visible {
    outline: 2px solid var(--axis);
    outline-offset: 2px;
  }
  .cut.span {
    gap: 4px;
    margin-top: 0;
    font-size: 12px;
    white-space: nowrap;
  }
  .cut .label,
  .cut .say {
    color: var(--muted);
  }
  .cut .say {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cut .gap {
    flex: 1 1 0;
  }
  .cut .chip {
    flex: 0 0 auto;
    height: 22px;
    font-size: 11px;
  }
  .cut .value {
    flex: 0 0 48px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .cut .home {
    flex: 0 0 28px;
    height: 24px;
    padding: 0;
    font-size: 14px;
  }
  .cut .play {
    font-size: 11px;
  }
  .cut .home:disabled {
    opacity: 0.4;
    cursor: default;
  }
  @media (pointer: coarse) {
    /* ボタンとスライダーの大きさは touch.css（44 px） */
    .cut {
      height: 44px;
    }
    .cut .home {
      flex-basis: 44px;
    }
  }
</style>
