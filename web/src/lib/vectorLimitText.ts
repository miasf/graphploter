// ベクトルの極限の結果の読み取りと文（文書 2 `docs/plan-analysis.md` の X6。D13。言葉は 2.3 の表だけを使う）
import type { LimitBehavior, VectorLimitPart, VectorLimitResult } from './types'
import { formatNumber } from './valueText.ts'

const STATES = ['unknown', 'finite', 'diverges', 'oscillating', 'differ'] as const

/** 左右の極限（計算エンジンの Behavior::pair: 0 判定できない, 1 有限, 2 ±∞, 3 振動） */
function behavior(status: number, value: number): LimitBehavior {
  switch (status) {
    case 1: return { kind: 'finite', value }
    case 2: return { kind: 'infinite', value }
    case 3: return { kind: 'oscillating' }
    default: return { kind: 'unknown' }
  }
}

/**
 * 計算エンジンの並び（`MeshResult::vector_limit`。`[n, 近づく先 × n, 向き, 数列, m, 名指しする成分, (状態, 値, 左の状態, 左の値, 右の状態, 右の値) × m]`）と、
 * 変数の名前（カンマ区切り）・文（改行区切り。結論と成分ごとの理由）を読む。ベクトルの極限の行でなければ undefined
 */
export function vectorLimitInfo(flat: ArrayLike<number>, vars: string, texts: string): VectorLimitResult | undefined {
  if (flat.length === 0) return undefined
  const n = flat[0]
  const at = 1 + n
  const count = flat[at + 2]
  const lines = texts.split('\n')
  const parts: VectorLimitPart[] = []
  for (let i = 0; i < count; i++) {
    const o = at + 4 + 6 * i
    const sides = Number.isNaN(flat[o + 2]) ? {} : { left: behavior(flat[o + 2], flat[o + 3]), right: behavior(flat[o + 4], flat[o + 5]) }
    parts.push({ state: STATES[flat[o]] ?? 'unknown', value: flat[o + 1], ...sides, detail: lines[i + 1] ?? '' })
  }
  return {
    vars: vars.split(',').filter((v) => v !== ''),
    point: Array.from({ length: n }, (_, i) => flat[1 + i]),
    side: flat[at],
    sequence: flat[at + 1] === 1,
    parts,
    failed: flat[at + 3],
    reason: lines[0] ?? '',
  }
}

const infinity = (v: number) => (v > 0 ? '+∞' : '−∞')
const number = (v: number) => (Number.isFinite(v) ? formatNumber(v) : infinity(v))

/** 左右の極限の文（「≈ 1」「+∞ に発散」「振動」「判定できません」） */
export function behaviorText(b: LimitBehavior): string {
  switch (b.kind) {
    case 'finite': return `≈ ${formatNumber(b.value)}`
    case 'infinite': return `${infinity(b.value)} に発散`
    case 'oscillating': return '振動'
    default: return '判定できません'
  }
}

/**
 * 成分の結果の文。1 変数の両側の極限で左右が違えば「左 −∞・右 +∞」のように両方。多変数の有限の値は「近づいて見える」の言葉（2.3）
 */
export function partText(r: VectorLimitResult, p: VectorLimitPart): string {
  const multi = r.vars.length > 1
  const twoSided = !multi && r.side === 0 && Number.isFinite(r.point[0])
  switch (p.state) {
    case 'finite': return multi ? `どの経路でも ${formatNumber(p.value)} に近づいて見えます` : `≈ ${formatNumber(p.value)}`
    case 'diverges':
      if (!Number.isNaN(p.value)) return `${infinity(p.value)} に発散`
      break
    case 'oscillating':
      if (!twoSided || multi) return '振動'
      break
    case 'differ':
      if (multi) return '経路によって違う値'
      break
    default:
      if (!twoSided) return '判定できません'
  }
  if (twoSided && p.left && p.right) return `左 ${behaviorText(p.left).replace('≈ ', '')}・右 ${behaviorText(p.right).replace('≈ ', '')}`
  return p.state === 'diverges' ? '発散' : '判定できません'
}

/** 全部の成分が有限の値に近づくときの結論（「(1, 0) に近づいて見えます」）。そうでなければエンジンの文 */
export function vectorLimitHeadline(r: VectorLimitResult): string {
  if (r.failed >= 0) return r.reason
  const tuple = `(${r.parts.map((p) => number(p.value)).join(', ')})`
  return r.vars.length > 1 ? `どの経路でも ${tuple} に近づいて見えます（数値では、存在するとは言い切れません）` : `${tuple} に収束`
}
