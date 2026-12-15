/**
 * 級数・広義積分・∞ までの積（文書 19 の EL15）の判定の目安を文にする（文書 2 docs/plan-analysis.md の X3。D10・D11）。
 * 計算エンジンは数だけ返す（MeshResult.convergence。core/src/convergence.rs の `Convergence::flatten`）。文は画面側で組み立てる。
 *
 * 「確かな理由」（項が 0 に近づかない・ライプニッツ）と「目安」（比・べき p）は分けて書く。目安は証明ではない
 */
import type { ConvergenceHint, ConvergenceInfo } from './types'
import { formatNumber } from './valueText.ts'

const KINDS: ConvergenceHint['kind'][] = ['term', 'ratio', 'power', 'alternating', 'end-power', 'modulus']

/**
 * エンジンの並び `[種類, R にした端, 分けた点, 目安の数, (6 個) × 目安の数]` を読む。空なら undefined。
 * `index`: 和の添字・積分の変数の名前（MeshResult.convergence_index）
 */
export function convergenceInfo(flat: ArrayLike<number>, index = ''): ConvergenceInfo | undefined {
  if (flat.length < 4) return undefined
  const hints: ConvergenceHint[] = []
  for (let i = 0; i < flat[3]; i++) {
    const k = 4 + 6 * i
    if (k + 6 > flat.length) break
    const kind = KINDS[flat[k] - 1]
    if (!kind) continue
    hints.push({ kind, value: flat[k + 1], value2: flat[k + 2], stable: flat[k + 3] === 1, toward: flat[k + 4], at: flat[k + 5] })
  }
  return {
    series: flat[0] === 1 || flat[0] === 3,
    // 種類 3 は ∞ までの積（部分積 P_n。文書 19 の EL15）
    ...(flat[0] === 3 ? { product: true } : {}),
    moving: flat[1] < 0 ? -1 : 1,
    ...(Number.isNaN(flat[2]) ? {} : { split: flat[2] }),
    hints,
    index,
  }
}

/**
 * べき p の書き方: 小数 2 桁。丸めると 1.00 になるのに p ≠ 1 のとき（p = 1.001）は、1 と区別できる桁まで増やす（6 桁まで）
 */
export function formatPower(p: number): string {
  let digits = 2
  while (digits < 6 && Math.abs(p - 1) > 1e-9 && Number(p.toFixed(digits)) === 1) digits++
  return p.toFixed(digits).replace('-', '−')
}

/** 1 つの目安の文と、確かな理由か（目安でない）か */
export interface HintLine {
  text: string
  /** 確かな理由（項が 0 に近づかない・ライプニッツの判定法） */
  certain: boolean
}

const SUB: Record<string, string> = {
  a: 'ₐ', e: 'ₑ', h: 'ₕ', i: 'ᵢ', j: 'ⱼ', k: 'ₖ', l: 'ₗ', m: 'ₘ', n: 'ₙ', o: 'ₒ', p: 'ₚ', r: 'ᵣ', s: 'ₛ', t: 'ₜ', u: 'ᵤ', v: 'ᵥ', x: 'ₓ',
  '0': '₀', '1': '₁', '2': '₂', '3': '₃', '4': '₄', '5': '₅', '6': '₆', '7': '₇', '8': '₈', '9': '₉', '+': '₊',
}

/** 下付きの文字（無い文字があれば `_名前`） */
function sub(name: string): string {
  const chars = [...name]
  return chars.every((c) => c in SUB) ? chars.map((c) => SUB[c]).join('') : `_${name}`
}

/** 積分の端の言い方（x → +∞、x → 0 など） */
function endName(at: number, x: string): string {
  if (at === Infinity) return `${x} → +∞`
  if (at === -Infinity) return `${x} → −∞`
  return `${x} → ${formatNumber(at)}`
}

/**
 * 目安 1 つを文にする。`index`: 和の添字・積分の変数の名前（計算エンジンの MeshResult.convergence_index。無ければ k・x）。
 * `product`: ∞ までの積の行（文書 19 の EL15。項が 1 に近づかない・|aₖ − 1| のべき）
 */
export function hintLine(h: ConvergenceHint, index = '', product = false): HintLine {
  const verdict = h.toward > 0 ? '収束の目安' : h.toward < 0 ? '発散の目安' : ''
  const k = index || (h.kind === 'end-power' ? 'x' : 'k')
  const a = `a${sub(k)}`
  const next = `a${sub(`${k}+1`)}`
  switch (h.kind) {
    case 'term': {
      if (product) {
        const to = Number.isNaN(h.value) ? '振動し続ける' : `${a} → ${h.value === Infinity ? '+∞' : formatNumber(h.value)}`
        return { text: `項 ${a} が 1 に近づかない（${to}）ので、積は収束しません`, certain: true }
      }
      const where = Number.isNaN(h.value) ? '振動し続ける' : h.value === Infinity ? `|${a}| → +∞` : `|${a}| → ${formatNumber(h.value)}`
      return { text: `項 ${a} が 0 に近づかない（${where}）ので、発散します（第 n 項判定法）`, certain: true }
    }
    case 'ratio': {
      const rho = formatNumber(h.value, 4)
      if (h.toward > 0) return { text: `比 |${next} / ${a}| → ${rho} < 1: ${verdict}（比判定法）`, certain: false }
      if (h.toward < 0) return { text: `比 |${next} / ${a}| → ${rho} > 1: ${verdict}（比判定法）`, certain: false }
      return { text: `比 |${next} / ${a}| → 1: 比では決まりません`, certain: false }
    }
    case 'power': {
      const [p, far] = [formatPower(h.value), formatPower(h.value2)]
      if (product) {
        // 積は Σ|aₖ − 1| が収束すれば絶対収束（0 の項が無ければ）。aₖ − 1 の符号が一定で発散すれば、積も発散（0 か +∞）
        const d = `|${a} − 1|`
        if (!h.stable) return { text: `${d} は ${k}⁻ᵖ の形ではありません（${k} = 2¹⁰〜2¹⁵ で p ≈ ${p}、2¹⁵〜2²⁰ で p ≈ ${far}）`, certain: false }
        if (h.toward > 0) return { text: `${d} ≈ C ${k}⁻ᵖ、p ≈ ${far} > 1: 絶対収束の目安`, certain: false }
        if (h.toward < 0) return { text: `${d} ≈ C ${k}⁻ᵖ、p ≈ ${far} ≤ 1: 発散の目安`, certain: false }
        return { text: `${d} ≈ C ${k}⁻ᵖ、p ≈ ${far} ≤ 1。${a} − 1 の符号が変わるので、べきでは決まりません`, certain: false }
      }
      if (!h.stable) {
        return { text: `項の大きさは ${k}⁻ᵖ の形ではありません（${k} = 2¹⁰〜2¹⁵ で p ≈ ${p}、2¹⁵〜2²⁰ で p ≈ ${far}）`, certain: false }
      }
      if (h.toward > 0) return { text: `|${a}| ≈ C ${k}⁻ᵖ、p ≈ ${far} > 1: ${verdict}`, certain: false }
      if (h.toward < 0) return { text: `|${a}| ≈ C ${k}⁻ᵖ、p ≈ ${far} ≤ 1: ${verdict}`, certain: false }
      return { text: `|${a}| ≈ C ${k}⁻ᵖ、p ≈ ${far} ≤ 1。項の符号が変わるので、べきでは決まりません`, certain: false }
    }
    case 'alternating':
      return h.value === 1
        ? { text: `符号が交互で、|${a}| が単調に減って 0 に近づくので、収束します（ライプニッツの判定法）`, certain: true }
        : { text: `符号が交互で、|${a}| は単調に減っています。|${a}| → 0 なら収束します（ライプニッツの判定法）が、0 に近づくかは数値で確かめられません`, certain: false }
    case 'end-power': {
      const infinite = !Number.isFinite(h.at)
      const base = infinite ? (h.at > 0 ? `${k}` : `|${k}|`) : h.at === 0 ? `|${k}|` : `|${k} − ${formatNumber(h.at)}|`
      const [p, far] = [formatPower(h.value), formatPower(h.value2)]
      if (!h.stable) {
        const near = infinite ? `|${k}| = 2¹⁰〜2¹⁵ で` : '端に近い所で'
        const nearer = infinite ? '2¹⁵〜2²⁰ で' : 'もっと近い所で'
        return { text: `${endName(h.at, k)} で、|f| は ${base}⁻ᵖ の形ではありません（${near} p ≈ ${p}、${nearer} p ≈ ${far}）`, certain: false }
      }
      const compare = infinite ? (h.value2 > 1 ? '> 1' : '≤ 1') : (h.value2 < 1 ? '< 1' : '≥ 1')
      const head = `${endName(h.at, k)} で |f| ≈ C ${base}⁻ᵖ、p ≈ ${far} ${compare}`
      if (h.toward !== 0) return { text: `${head}: ${verdict}`, certain: false }
      return { text: `${head}。中身の符号が変わるので、べきでは決まりません`, certain: false }
    }
    case 'modulus':
      return { text: `部分積の大きさは ${formatNumber(h.value)} に近づきますが、偏角が回り続けます（振動。点は部分積の実部）`, certain: true }
  }
}

/** 目安の全部を、確かな理由を先にして並べる */
export function hintLines(info: ConvergenceInfo): HintLine[] {
  const lines = info.hints.map((h) => hintLine(h, info.index, info.product))
  return [...lines.filter((l) => l.certain), ...lines.filter((l) => !l.certain)]
}
