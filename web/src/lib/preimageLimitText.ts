// → の左が式の極限の結果の読み取りと文（文書 2 `docs/plan-analysis.md` の X5。D12。言葉は 2.3 の表だけを使う）
import type { LimitBehavior, PreimageLimitBranch, PreimageLimitResult } from './types'
import { formatNumber } from './valueText.ts'
import { behaviorText } from './vectorLimitText.ts'

const STATES = ['unknown', 'finite', 'diverges', 'oscillating', 'differ'] as const
const VERDICTS = ['unknown', 'looks', 'differ', 'oscillates', 'infinite'] as const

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
 * 計算エンジンの並び（`MeshResult::preimage_limit`。`[n, 近づく先 × n, 片側, 結論, 値, a, b, B,
 * (種類, 行き先 × n, 使う側, 状態, 値, 左の状態, 左の値, 右の状態, 右の値) × B]`）と、変数の名前（カンマ区切り）・
 * 文（改行区切り。結論, 打ち切りの知らせ, (行き先の文, 理由の文) × B）を読む。→ の左が式の極限の行でなければ undefined
 */
export function preimageLimitInfo(flat: ArrayLike<number>, vars: string, texts: string): PreimageLimitResult | undefined {
  if (flat.length === 0) return undefined
  const n = flat[0]
  const at = 2 + n
  const count = flat[at + 4]
  const lines = texts.split('\n')
  const branches: PreimageLimitBranch[] = []
  for (let i = 0; i < count; i++) {
    const o = at + 5 + (n + 8) * i
    const s = o + n + 2
    const sides = Number.isNaN(flat[s + 2]) ? {} : { left: behavior(flat[s + 2], flat[s + 3]), right: behavior(flat[s + 4], flat[s + 5]) }
    branches.push({
      kind: flat[o],
      point: Array.from({ length: n }, (_, k) => flat[o + 1 + k]),
      side: flat[o + 1 + n],
      state: STATES[flat[s]] ?? 'unknown',
      value: flat[s + 1],
      ...sides,
      text: lines[2 + 2 * i] ?? '',
      detail: lines[3 + 2 * i] ?? '',
    })
  }
  return {
    vars: vars.split(',').filter((v) => v !== ''),
    target: Array.from({ length: n }, (_, k) => flat[1 + k]),
    side: flat[1 + n],
    verdict: VERDICTS[flat[at]] ?? 'unknown',
    value: flat[at + 1],
    a: flat[at + 2],
    b: flat[at + 3],
    branches,
    reason: lines[0] ?? '',
    truncated: lines[1] ?? '',
  }
}

const infinity = (v: number) => (v > 0 ? '+∞' : '−∞')

/**
 * 行き先ごとの中身の極限の文。1 変数は「≈ 1」「+∞ に発散」、両側で左右が違えば「左 −1・右 1」。
 * 多変数の有限の値は「近づいて見える」の言葉（2.3）
 */
export function branchText(r: PreimageLimitResult, b: PreimageLimitBranch): string {
  const multi = r.vars.length > 1
  const twoSided = !multi && b.side === 0 && b.kind === 0
  switch (b.state) {
    case 'finite': return multi ? `どの経路でも ${formatNumber(b.value)} に近づいて見えます` : `≈ ${formatNumber(b.value)}`
    case 'diverges':
      if (!Number.isNaN(b.value)) return `${infinity(b.value)} に発散`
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
  if (twoSided && b.left && b.right) return `左 ${behaviorText(b.left).replace('≈ ', '')}・右 ${behaviorText(b.right).replace('≈ ', '')}`
  return b.state === 'diverges' ? '発散' : '判定できません'
}

/** 結論の文。値があれば「1 に収束」（行き先が 2 つ以上なら「どの近づけ方でも」）、多変数は「近づいて見えます」。無ければエンジンの文 */
export function preimageLimitHeadline(r: PreimageLimitResult): string {
  if (r.reason) return r.reason
  const all = r.branches.length > 1 ? 'どの近づけ方でも' : ''
  if (r.vars.length > 1) {
    return `${all ? all + '、' : ''}どの経路でも ${formatNumber(r.value)} に近づいて見えます（数値では、存在するとは言い切れません）`
  }
  const head = all ? all + ' ' : ''
  return Number.isFinite(r.value) ? `${head}${formatNumber(r.value)} に収束` : `${head}${infinity(r.value)} に発散`
}

/** lim の下の「x² → 1」の右（「1」「0⁺」「(2, 0)」）。左は書いた式をそのまま出す */
export function preimageTargetText(r: PreimageLimitResult): string {
  const mark = r.side > 0 ? '⁺' : r.side < 0 ? '⁻' : ''
  const values = r.target.map((v) => formatNumber(v))
  return r.target.length > 1 ? `(${values.join(', ')})` : `${values[0]}${mark}`
}
