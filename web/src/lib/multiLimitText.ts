// 多変数の極限の結果の読み取りと文（文書 2 `docs/plan-analysis.md` の X0。言葉は 2.3 の表だけを使う）
import type { ExactState, LimitBehavior, MultiLimitPath, MultiLimitRadial, MultiLimitResult } from './types'
import { formatNumber } from './valueText.ts'

const VERDICTS = ['unknown', 'looks', 'differ', 'oscillates', 'infinite'] as const

/** 経路の状態（計算エンジンの PathState::pair: 0 判定できない, 1 有限, 2 ±∞, 3 振動, 5 標本が取れない） */
function pathState(status: number, value: number): MultiLimitPath['state'] {
  switch (status) {
    case 1: return { kind: 'finite', value }
    case 2: return { kind: 'infinite', value }
    case 3: return { kind: 'oscillating' }
    case 5: return { kind: 'undefined' }
    default: return { kind: 'unknown' }
  }
}

const SAMPLINGS = ['program', 'sampled', 'cut'] as const

/**
 * 計算エンジンの並び（`MeshResult::multi_limit`。`[n, 点 × n, 判定, 値, a, b, P, (形 6 個, 状態, 値) × P, 標本の求め方]`）と、
 * 変数の名前（カンマ区切り）・経路の式（改行区切り）を読む。多変数の極限の行でなければ undefined
 */
export function multiLimitInfo(flat: ArrayLike<number>, vars: string, texts: string): MultiLimitResult | undefined {
  if (flat.length === 0) return undefined
  const n = flat[0]
  const at = 1 + n
  const count = flat[at + 4]
  const lines = texts.split('\n')
  const paths: MultiLimitPath[] = []
  for (let i = 0; i < count; i++) {
    const o = at + 5 + 8 * i
    paths.push({ text: lines[i] ?? '', kind: flat[o] === 1 ? 'line' : flat[o] === 3 ? 'traced' : 'power', state: pathState(flat[o + 6], flat[o + 7]) })
  }
  return {
    vars: vars.split(',').filter((v) => v !== ''),
    point: Array.from({ length: n }, (_, i) => flat[1 + i]),
    verdict: VERDICTS[flat[at]] ?? 'unknown',
    value: flat[at + 1],
    a: flat[at + 2],
    b: flat[at + 3],
    paths,
    sampling: SAMPLINGS[flat[at + 5 + 8 * count]] ?? 'program',
  }
}

const RADIAL_STATES = [undefined, 'shrinks', 'stays', 'unclear'] as const

/**
 * 極座標の円の上の差の最大（計算エンジンの `MeshResult::multi_limit_radial`。`[状態, L, p, C, 追った経路, J, U, K, (r, M, θ) × J]`）と、
 * 極座標の図の格子（`take_multi_radial_grid`）を読む。調べていなければ undefined（文書 2 の X1）
 */
export function multiRadialInfo(flat: ArrayLike<number>, grid?: Float32Array): MultiLimitRadial | undefined {
  const state = RADIAL_STATES[flat[0]]
  if (flat.length < 8 || !state) return undefined
  const count = flat[5]
  const level = (k: number) => Array.from({ length: count }, (_, j) => flat[8 + 3 * j + k])
  return {
    state,
    limit: flat[1],
    p: flat[2],
    c: flat[3],
    traced: flat[4],
    radii: level(0),
    sup: level(1),
    tops: level(2),
    usable: flat[6],
    angles: flat[7],
    ...(grid && grid.length === count * flat[7] ? { grid } : {}),
  }
}

/** 有効 3 桁（「0.167」「1.00」） */
function digits3(v: number): string {
  if (v === 0 || !Number.isFinite(v)) return formatNumber(v)
  // 先に有効 3 桁に丸めてから桁の位置を決める（0.99999… が「1.000」にならないように）
  const places = Math.min(12, Math.max(0, 2 - Math.floor(Math.log10(Math.abs(Number(v.toPrecision(3)))))))
  return Math.abs(v) >= 1e-4 && Math.abs(v) < 1e10 ? v.toFixed(places).replace('-', '−') : formatNumber(v, 3)
}

/** 使えた段の最後の M(r) */
function lastSup(r: MultiLimitRadial): number {
  return r.usable > 0 ? r.sup[r.usable - 1] : NaN
}

/**
 * 円の上の差の最大の文（「円の上の差の最大も M(r) ≈ 0.167 r^4.00 で縮んで見えます」）。調べていなければ null。
 * 縮むと言えるのは数値の上だけなので、「存在する」とは言わない（2.3）
 */
export function radialNote(r: MultiLimitResult): string | null {
  const q = r.radial
  if (!q) return null
  if (r.sampling !== 'program') {
    // 標本ごとに計算した中身は、円の上を間引いて調べる（文書 2 の X4）。縮んで見えても、粗く調べたことを添える
    const head = `円の上の差の最大は粗く調べました（${q.angles} 点 × ${q.radii.length} 段）。`
    switch (q.state) {
      case 'shrinks':
        return head + (Number.isFinite(q.p) ? `M(r) ≈ ${digits3(q.c)} r^${q.p.toFixed(2)} で縮んで見えます` : 'M(r) は計算の精度の中で 0 です')
      case 'stays': {
        const traced = r.paths[q.traced]
        const m = `M(r) が ≈ ${formatNumber(lastSup(q), 3)} のまま縮みません`
        if (!traced) return `${head}${m}（山の頂上を追えませんでした）`
        if (r.verdict === 'differ' && r.b === q.traced) return `${head}${m}。山の頂上を追った経路で、違う値が見つかりました`
        return `${head}${m}（山の頂上を追った経路: ${traced.text} に沿うと ${reasonValue(traced.state)}）`
      }
      default:
        return `${head}M(r) が縮むか、数値では確かめられません`
    }
  }
  switch (q.state) {
    case 'shrinks':
      return Number.isFinite(q.p)
        ? `円の上の差の最大も M(r) ≈ ${digits3(q.c)} r^${q.p.toFixed(2)} で縮んで見えます`
        : '円の上の差の最大も、計算の精度の中で 0 です'
    case 'stays': {
      const m = `円の上の差の最大 M(r) が ≈ ${formatNumber(lastSup(q), 3)} のまま縮みません`
      const traced = r.paths[q.traced]
      if (!traced) return `${m}（山の頂上を追えませんでした）`
      if (r.verdict === 'differ' && r.b === q.traced) return `${m}。山の頂上を追った経路で、違う値が見つかりました`
      return `${m}（山の頂上を追った経路: ${traced.text} に沿うと ${reasonValue(traced.state)}）`
    }
    default:
      return '円の上の差の最大 M(r) が縮むか、数値では確かめられません'
  }
}

const infinity = (v: number) => (v > 0 ? '+∞' : '−∞')

/** 経路に沿った極限の文（「≈ 0.5」「+∞ に発散」「振動」） */
export function pathValueText(state: MultiLimitPath['state']): string {
  switch (state.kind) {
    case 'finite': return `≈ ${formatNumber(state.value)}`
    case 'infinite': return `${infinity(state.value)} に発散`
    case 'oscillating': return '振動'
    case 'undefined': return '標本が取れない（数えない）'
    default: return '判定できません'
  }
}

/** 理由の文の中の値（「0」「+∞ に発散」） */
function reasonValue(state: LimitBehavior | { kind: 'undefined' }): string {
  if (state.kind === 'finite') return formatNumber(state.value)
  return pathValueText(state)
}

type Summary = { headline: string; reason: string | null; notes: string[]; exists: boolean }

/**
 * 厳密値の道（文書 8 の LM3。`core/src/exact/multilimit.rs`）が示したこと。厳密値が見つかった → 存在する（値は下の厳密値）、
 * 存在しない → 理由つき（理由は下の厳密値の行）。推定・見つからない・計算中は null（数値の言葉のまま）
 */
export type MultiLimitProof = { kind: 'exists' } | { kind: 'notExist'; reason: string }

/** 行の厳密値の状態から、厳密な判定の結果を読む */
export function multiLimitProof(exact: ExactState | undefined | null): MultiLimitProof | null {
  if (exact?.kind === 'found') return { kind: 'exists' }
  if (exact?.kind === 'notExist') return { kind: 'notExist', reason: exact.reason }
  return null
}

const PROVED_EXISTS = '厳密な計算で示しました（値は下の厳密値）'
const PROVED_NOT = '厳密な計算で、極限が無いことを示しました（理由は下）'

/**
 * 結論（headline）・根拠（reason）・添え書き（notes）。
 * 数値だけでは「存在する」とは言わない（2.3）。存在しないときは、違う値の 2 本の経路の式と値を添える。
 * 厳密な判定（proof。文書 8 の LM3）があれば、結論を「（証明つき）」にする。行は足さず、数値の「言い切れません」の文を置き換える
 * （厳密値が届いても位置をずらさない。docs/ui-layout.md）。数値で違う値・振動・発散の経路が見えたのに「存在する」と
 * 言われたら食い違いなので、数値の言葉のままにする（存在しない極限を「存在します」と言わない）
 */
export function multiLimitSummary(r: MultiLimitResult, proof: MultiLimitProof | null = null): Summary {
  const s = numericSummary(r)
  if (!proof) return s
  if (proof.kind === 'exists') {
    if ((r.verdict !== 'looks' && r.verdict !== 'unknown') || r.radial?.state === 'stays') return s
    if (r.verdict === 'looks') return { ...s, headline: '極限は存在します（証明つき）', notes: [PROVED_EXISTS, ...s.notes.slice(1)], exists: true }
    return { ...s, headline: '極限は存在します（証明つき）', reason: PROVED_EXISTS, exists: true }
  }
  if (r.verdict === 'infinite' && proof.reason === `${infinity(r.value)} に発散します`) {
    return { ...s, headline: `${infinity(r.value)} に発散します（証明つき）`, notes: ['厳密な計算で示しました', ...s.notes.slice(1)], exists: false }
  }
  const headline = '極限は存在しません（証明つき）'
  switch (r.verdict) {
    case 'differ':
    case 'oscillates':
      return { ...s, headline, exists: false }
    case 'looks':
    case 'infinite':
      return { ...s, headline, notes: [PROVED_NOT, ...s.notes.slice(1)], exists: false }
    default:
      return { ...s, headline, reason: PROVED_NOT, exists: false }
  }
}

/**
 * 自分で置いた経路（⚙。issue 127）で違う値が見つかったのに、決まった経路では「近づいて見える」「判定できない」なら、
 * 結論を「存在しません」にする（食い違う 2 つの結論を並べない）。証明つきの結論は変えない
 */
export function withOwnPaths(s: Summary, differ: boolean): Summary {
  if (!differ || s.headline.includes('存在')) return s
  return { headline: '極限は存在しません', reason: '自分で置いた経路で、値が 1 つにそろいません（決まった経路だけでは見つかりませんでした）', notes: s.notes.slice(1), exists: false }
}

/** 数値の判定だけの文（2.3 の言葉） */
function numericSummary(r: MultiLimitResult): Summary {
  const counted = r.paths.filter((p) => p.state.kind !== 'undefined')
  const skipped = r.paths.length - counted.length
  const notes: string[] = []
  let headline: string
  let reason: string | null = null
  switch (r.verdict) {
    case 'looks':
      headline = `どの経路でも ${formatNumber(r.value)} に近づいて見えます`
      notes.push(`数値では、存在するとは言い切れません（調べた経路 ${counted.length} 本）`)
      break
    case 'infinite':
      headline = `どの経路でも ${infinity(r.value)} に発散して見えます`
      notes.push(`数値では、言い切れません（調べた経路 ${counted.length} 本）`)
      break
    case 'differ': {
      headline = '極限は存在しません'
      const a = r.paths[r.a]
      const b = r.paths[r.b]
      if (a && b) reason = `${a.text} に沿うと ${reasonValue(a.state)}、${b.text} に沿うと ${reasonValue(b.state)}`
      break
    }
    case 'oscillates': {
      headline = '極限は存在しません'
      const a = r.paths[r.a]
      if (a) reason = `${a.text} に沿うと振動します`
      break
    }
    default: {
      headline = '判定できません'
      const unknown = counted.filter((p) => p.state.kind === 'unknown').length
      if (r.sampling === 'cut') {
        // 計算量・時間の上限で打ち切った（文書 2 の X4）
        reason = '中身の計算が重く、計算量の上限（標本の数・2 秒）で経路を調べるのを打ち切りました'
        if (Number.isFinite(r.value)) reason += `（調べ終えた経路はどれも ≈ ${formatNumber(r.value)}）`
      } else if (counted.length === 0) reason = 'どの経路でも、点の近くの値が計算できません'
      else if (unknown > 0) {
        reason = `判定できない経路が ${unknown} 本あります`
        if (Number.isFinite(r.value)) reason += `（判定できた経路はどれも ≈ ${formatNumber(r.value)}）`
      } else if (r.radial && r.radial.state !== 'shrinks') {
        // どの経路でも同じ値なのに、円の上の差の最大が縮まない・縮むか確かめられない（文書 2 の X1）
        reason = `どの経路でも ≈ ${formatNumber(r.radial.limit)} ですが、円の上では ${formatNumber(r.radial.limit)} から離れた所が残ります`
        if (r.radial.state === 'unclear') reason = `どの経路でも ≈ ${formatNumber(r.radial.limit)} ですが、円の上の差の最大が縮むか確かめられません`
      }
    }
  }
  const note = radialNote(r)
  if (note) notes.push(note)
  if (r.sampling !== 'program') {
    // 円の上を間引いて調べた（2 変数で経路が近づいて見えたとき）なら、その文は radialNote が添える
    notes.push(r.radial ? '中身に積分・Σ があるので、標本ごとに計算しました（経路を減らしています）' : '中身に積分・Σ があるので、標本ごとに計算しました（経路を減らし、円の上の差の最大は調べていません）')
  }
  if (skipped > 0) notes.push(`標本が取れない経路 ${skipped} 本（定義されない・点の近くを細かく表せない）は数えていません`)
  return { headline, reason, notes, exists: r.verdict === 'looks' }
}

/** 近づく先の点の文（「(x, y) → (1, 2)」） */
export function approachText(r: MultiLimitResult): string {
  return `(${r.vars.join(', ')}) → (${r.point.map((v) => formatNumber(v)).join(', ')})`
}
