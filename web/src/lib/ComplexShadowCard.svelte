<script lang="ts">
  // 複素数まで広げた等式の影の札（complexShadow.ts）。どちらの影かを選び、影の 1 点 p（虚部への射影なら q）を決めて、その上の解の全体を小さな図と文で出す。
  // グラフの左下に重ねるので、式の一覧の位置は動かない。札の高さは、点を動かしても変わらない（文の場所を取っておく）
  import EditableValue from './EditableValue.svelte'
  import { drawFigures, readable, shadowWords, type ComplexShadow, type Figures, type ShadowSide, type ShadowSummary } from './complexShadow'

  interface Props {
    index: number
    shadow: ComplexShadow
    /** 影の形。まだなら null */
    summary: ShadowSummary | null
    /** 今の点の上の解。まだなら null */
    over: Figures | null
    /** 計算できなかったわけ */
    problem: string
    width: number
    height: number
    onSide: (side: ShadowSide) => void
    onPoint: (p: number[]) => void
    onClose: () => void
  }
  let { index, shadow, summary, over, problem, width, height, onSide, onPoint, onClose }: Props = $props()

  const SIDES: { side: ShadowSide; label: string; title: string }[] = [
    { side: 're', label: '実部への射影', title: '解 Z = p + iq の実部 p の全体。実数の図は、このうち q = 0 の所だけ' },
    { side: 'im', label: '虚部への射影', title: '解 Z = p + iq の虚部 q の全体' },
  ]
  const real = $derived(shadow.side === 're')
  const vars = $derived(summary?.vars ?? [])
  /** 点の側と、解の側の座標の名前 */
  const [own, other] = $derived(real ? ['Re', 'Im'] : ['Im', 'Re'])
  const tidy = (v: number) => Number(v.toPrecision(6))

  // ---- 解の図 ----
  const W = 268
  const H = $derived(height < 460 || width < 480 ? 100 : 170)
  let turn = $state<[number, number]>([0.6, 0.42])
  const n = $derived(vars.length)
  /** 図の大きさ（解が入る切りのよい数。点を動かしても跳ねないように、2 倍ごと） */
  const far = $derived.by(() => {
    const d = over && drawFigures(over, 0)
    const size = Math.max(0, ...(d ? [...d.dots, ...d.lines.flat()].map((q) => Math.max(...q.map(Math.abs))) : []))
    return 2 ** Math.ceil(Math.log2(Math.max(size * 1.15, 1)))
  })
  const drawn = $derived(over ? drawFigures(over, 1.6 * far) : null)
  /** 解の側の点 → 図の点（3 つの文字なら斜めから見た図） */
  const at = $derived.by(() => {
    const s = (H / 2 - 14) / far
    const [cy, sy, cx, sx] = [Math.cos(turn[0]), Math.sin(turn[0]), Math.cos(turn[1]), Math.sin(turn[1])]
    return (q: readonly number[]): [number, number] => {
      if (q.length < 2) return [W / 2 + s * (q[0] ?? 0), H / 2]
      if (q.length === 2) return [W / 2 + s * q[0], H / 2 - s * q[1]]
      const [x, y] = [cy * q[0] + sy * q[1], -sy * q[0] + cy * q[1]]
      return [W / 2 + s * 0.8 * x, H / 2 - s * 0.8 * (cx * q[2] + sx * y)]
    }
  })
  const path = (line: readonly number[][]) => line.map((q, k) => `${k ? 'L' : 'M'}${at(q).map((v) => v.toFixed(1)).join(' ')}`).join('')
  const unit = (k: number, v: number) => Array.from({ length: Math.max(1, n) }, (_, j) => (j === k ? v : 0))
  function spin(e: PointerEvent) {
    if (n !== 3) return
    const el = e.currentTarget as SVGSVGElement
    el.setPointerCapture(e.pointerId)
    const [x, y, from] = [e.clientX, e.clientY, turn]
    const move = (m: PointerEvent) => (turn = [from[0] + (m.clientX - x) * 0.01, Math.max(-1.5, Math.min(1.5, from[1] + (m.clientY - y) * 0.01))])
    const up = () => (el.removeEventListener('pointermove', move), el.removeEventListener('pointerup', up), el.removeEventListener('pointercancel', up))
    el.addEventListener('pointermove', move)
    el.addEventListener('pointerup', up)
    el.addEventListener('pointercancel', up)
  }
  const told = $derived(
    problem || (over === null ? '計算中…' : over.state === 'empty' ? `この点に対応する解はありません（射影の外）` : over.state === 'undecided' ? (over.why ?? '') : readable(over.words ?? '')),
  )
</script>

<div class="shadow-card" style:max-width="{width - 16}px" role="group" aria-label="式 {index} の複素数の解の射影">
  <div class="bar">
    <span class="which">式 {index}</span>
    {#each SIDES as s (s.side)}
      <button type="button" aria-pressed={shadow.side === s.side} title={s.title} onclick={() => onSide(s.side)}>{s.label}</button>
    {/each}
    <span class="gap"></span>
    <button type="button" class="close" title="射影を消す" aria-label="射影を消す" onclick={onClose}>×</button>
  </div>
  <p class="words" title={summary ? shadowWords(summary[shadow.side], shadow.side) : ''}>{summary ? shadowWords(summary[shadow.side], shadow.side) : problem ? '' : '計算中…'}</p>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <svg width={W} height={H} viewBox="0 0 {W} {H}" class:turns={n === 3} onpointerdown={spin}>
    {#each vars as v, k (v)}
      {@const [a, b] = [at(unit(k, -far)), at(unit(k, far))]}
      <line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} class="axis" />
      <text x={b[0] + (n >= 2 && k === n - 1 ? 5 : 3)} y={b[1] + (n >= 2 && k === n - 1 ? 8 : -5)}>{other} {v}</text>
    {/each}
    <text x="4" y={H - 5} class="scale">±{far}</text>
    {#each drawn?.lines ?? [] as line, k (k)}
      <path d={path(line)} />
    {/each}
    {#each drawn?.dots ?? [] as q, k (k)}
      <circle cx={at(q)[0]} cy={at(q)[1]} r="5" />
    {/each}
  </svg>
  <div class="point">
    {#each vars as v, k (v)}
      <span><i>{own} {v}</i>{n < 3 ? ' = ' : ' '}<EditableValue chars={n < 3 ? 6 : 4} value={tidy(shadow.at[k] ?? 0)} label="{own} {v}" onChange={(x) => onPoint(vars.map((_, j) => (j === k ? x : (shadow.at[j] ?? 0))))} /></span>
    {/each}
  </div>
  <p class="told" title={told}><b>この点の上の {other}:</b> {told}</p>
</div>

<style>
  .shadow-card {
    box-sizing: border-box;
    width: 286px;
    padding: 0 8px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 2px 10px rgb(0 0 0 / 0.16);
    font-size: 13px;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 5px;
    height: 32px;
    margin-top: 6px;
  }
  .which {
    color: var(--muted);
    font-size: 12px;
  }
  .gap {
    flex: 1;
  }
  button {
    height: 100%;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover {
    background: var(--hover);
  }
  button[aria-pressed='true'] {
    border-color: var(--accent, #2d70b3);
    background: var(--accent, #2d70b3);
    color: #fff;
  }
  .close {
    width: 32px;
    padding: 0;
    border-color: transparent;
    font-size: 16px;
  }
  p {
    margin: 4px 0;
    line-height: 18px;
  }
  .words {
    height: 18px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .told {
    height: 36px;
    margin-bottom: 0;
    overflow: hidden;
  }
  svg {
    display: block;
    border-radius: 6px;
    background: var(--hover);
  }
  svg.turns {
    cursor: grab;
    touch-action: none;
  }
  .axis {
    stroke: var(--muted);
    stroke-width: 1;
  }
  text {
    fill: var(--muted);
    font-size: 11px;
  }
  path {
    fill: none;
    stroke: #d81b3c;
    stroke-width: 2.2;
  }
  circle {
    fill: #d81b3c;
    stroke: var(--panel);
    stroke-width: 1.5;
  }
  .point span {
    white-space: nowrap;
  }
  .point {
    display: flex;
    justify-content: space-between;
    gap: 4px;
    height: 26px;
    align-items: center;
  }
</style>
