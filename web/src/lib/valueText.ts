// 値の書式（計画 docs/plan-analysis.md の V1）。エンジン（core/src/value.rs の `flatten`）が f64 で返した値を、画面の文字にする。
// 近似値の表示だけを受け持つ（厳密値は ExactValue.svelte）。頂点の座標（f32）から値を読む道は使わない
import type { DirectionalReport, ShownValue } from './types'

const SUP: Record<string, string> = { '-': '⁻', '0': '⁰', '1': '¹', '2': '²', '3': '³', '4': '⁴', '5': '⁵', '6': '⁶', '7': '⁷', '8': '⁸', '9': '⁹' }

/** 17 桁以上を頼まれたとき: f64 を正確に戻せる最短の表し方（`String(v)`） */
const FULL_DIGITS = 17

/** 指数を上付きにして `仮数 × 10ⁿ` にする */
function withPower(mantissa: string, exponent: number): string {
  const exp = String(exponent).split('').map((c) => SUP[c] ?? c).join('')
  return `${mantissa} × 10${exp}`
}

/**
 * 数 1 つ: 有効 `digits` 桁（17 以上なら最短の表し方）。末尾の 0 は消す。
 * $10^{-4} \le |v| < 10^{10}$ 以外は「仮数 × 10ⁿ」。負の符号は −
 */
export function formatNumber(v: number, digits = 10): string {
  if (Number.isNaN(v)) return '定義されません'
  if (!Number.isFinite(v)) return v > 0 ? '∞' : '−∞'
  if (v === 0) return '0'
  const a = Math.abs(v)
  const full = digits >= FULL_DIGITS
  let s: string
  if (a >= 1e-4 && a < 1e10) {
    s = full ? String(v) : v.toPrecision(digits)
    if (!full && s.includes('.')) s = s.replace(/0+$/, '').replace(/\.$/, '')
  } else {
    const [m, e] = (full ? v.toExponential() : v.toExponential(digits - 1)).split('e')
    const mant = !full && m.includes('.') ? m.replace(/0+$/, '').replace(/\.$/, '') : m
    s = withPower(mant, Number(e))
  }
  return s.replace('-', '−')
}

/**
 * 実数の式で、途中の値が実数でないので値が無い（エンジンの (NaN, NaN)。core/src/value.rs の `Approx::NotReal`。文書 22 の D11）。
 * もともと定義されない値（0/0）は (NaN, 0)
 */
export function notRealValue(z: { re: number; im: number }): boolean {
  return Number.isNaN(z.re) && Number.isNaN(z.im)
}

/** 複素数: a + bi・a − bi（虚部が 0 なら実数だけ、実部が 0 なら bi。±1 は i・−i） */
export function formatApprox(re: number, im: number, digits = 10): string {
  if (notRealValue({ re, im })) return '実数の値になりません'
  if (!Number.isFinite(im) || im === 0) return formatNumber(re, digits)
  const b = Math.abs(im)
  const bt = b === 1 ? '' : formatNumber(b, digits)
  if (re === 0) return `${im < 0 ? '−' : ''}${bt}i`
  return `${formatNumber(re, digits)} ${im < 0 ? '−' : '+'} ${bt}i`
}

export function formatComplex(z: { re: number; im: number }, digits = 10): string {
  return formatApprox(z.re, z.im, digits)
}

/** 10 桁に丸めた文字を読み戻して、元の f64 とちょうど一致するか（一致すれば「=」、しなければ「≈」） */
function exactAt10(v: number): boolean {
  return !Number.isFinite(v) || v === 0 || Number(v.toPrecision(10)) === v
}

/** リストを書き出す個数の上限（それより多ければ先頭だけと、全部の個数） */
export const SHOWN_LIST_LENGTH = 10

type Z = { re: number; im: number }

/**
 * 値を画面の文字にする。`full` なら 17 桁（押したとき）。
 * relation: `numeric`（積分・極限・∞ の和などの数値の手続き）なら「≈」。そうでなければ、10 桁に丸めて f64 が戻れば「=」、戻らなければ「≈」
 * （桁を切り替えても記号は変えない）。値が定義されないときは記号なし
 */
export function valueText(v: ShownValue, full = false): { relation: '=' | '≈' | ''; text: string } {
  const digits = full ? FULL_DIGITS : 10
  // 数値の手続き（積分・極限など）の値は、大きさの 10⁻¹² 倍より小さい実部・虚部を丸めの残りとして 0 にする
  // （∮ dz/(z − 0.999) の 1.19 × 10⁻¹³ + 6.283i、∮ dz/sin z の 5.5 × 10⁻³¹ − 6.283i など。文書 6 の Z1 の続き、2026-12-08 に決定。
  // 求積の目標 10⁻¹⁰ より小さく、10 桁の表示の下）
  const snap = (z: Z): Z => {
    if (!v.numeric) return z
    const tiny = 1e-12 * Math.hypot(z.re, z.im)
    return { re: Math.abs(z.re) < tiny ? 0 : z.re, im: Math.abs(z.im) < tiny ? 0 : z.im }
  }
  const one = (z: Z) => formatComplex(snap(z), digits)
  const flat = v.items.flat()
  if (v.shape === 'scalar' && flat.length > 0 && Number.isNaN(flat[0].re)) return { relation: '', text: notRealValue(flat[0]) ? '実数の値になりません' : '定義されません' }
  const exact = !v.numeric && !v.partial && flat.every((z) => exactAt10(z.re) && exactAt10(z.im))
  const relation = exact ? '=' : '≈'
  const tuple = (row: Z[]) => `(${row.map(one).join(', ')})`
  let text: string
  switch (v.shape) {
    case 'scalar':
      text = one(v.items[0][0])
      break
    case 'tuple':
      text = tuple(v.items[0])
      break
    default: {
      const shown = v.items.slice(0, SHOWN_LIST_LENGTH).map((row) => (v.shape === 'listOfTuples' ? tuple(row) : one(row[0])))
      const more = v.total > shown.length
      text = `[${shown.join(', ')}${more ? ', …' : ''}]${more ? `（全 ${v.total} 個）` : ''}`
    }
  }
  // 時間で区切った途中の値（docs/plan-bugfix.md の 2.3）: 答えのように見せない
  if (v.partial) text += '（途中）'
  return { relation, text }
}

const SHAPES = [undefined, 'scalar', 'tuple', 'list', 'listOfTuples'] as const

/**
 * エンジンの `MeshResult::values()` の並び
 * `[形 (1 数, 2 組, 3 リスト, 4 組のリスト), 個数, 1 個の長さ, numeric (0/1), 全部の個数, (re, im) × 個数 × 長さ]` を読む。空なら undefined
 */
export function shownValue(flat: ArrayLike<number>): ShownValue | undefined {
  if (flat.length < 5) return undefined
  const shape = SHAPES[flat[0]]
  const [count, len] = [flat[1], flat[2]]
  if (!shape || count < 1 || len < 1 || flat.length !== 5 + 2 * count * len) return undefined
  const items: Z[][] = []
  for (let k = 0; k < count; k++) {
    const row: Z[] = []
    for (let j = 0; j < len; j++) {
      const at = 5 + 2 * (k * len + j)
      row.push({ re: flat[at], im: flat[at + 1] })
    }
    items.push(row)
  }
  return { shape, items, total: flat[4], numeric: flat[3] === 1 }
}

const TWO_SIDED = ['unknown', 'value', 'value', 'oscillating', 'split', 'undefined'] as const
const DIR_SHOWN = ['none', 'symbolic', 'limit', 'unchecked', 'undecided'] as const
const DIR_REASON = ['none', 'infinite', 'gradient', 'nonlinear', 'direction'] as const

/**
 * エンジンの `MeshResult::ddir_report()` の並び（文書 2 の W1。core/src/directional.rs の `flatten`）
 * `[S, 両側の状態, 両側の値, 右の状態, 右の値, 1 次か, 出した値, 理由, 偏微分からの ∇f·û, 理由の向き, 変数の数]` を読む。空なら undefined
 */
export function directionalReport(flat: ArrayLike<number>, name = 'f'): DirectionalReport | undefined {
  if (flat.length !== 11) return undefined
  const twoSided = TWO_SIDED[flat[1]]
  const shown = DIR_SHOWN[flat[6]]
  const reason = DIR_REASON[flat[7]]
  if (!twoSided || !shown || !reason) return undefined
  return {
    symbolic: flat[0],
    twoSided,
    limit: flat[2],
    // 右の状態 1（有限）・2（無限）のときだけ値がある
    right: flat[3] === 1 || flat[3] === 2 ? flat[4] : undefined,
    linear: flat[5] === 0 ? false : flat[5] === 1 ? true : null,
    shown,
    reason,
    gradient: flat[8],
    direction: flat[9],
    dims: flat[10],
    name: name || 'f',
  }
}

const ANGLES = ['0', 'π/4', 'π/2', '3π/4']

/** 微分可能でない理由の文（2.3。理由に使った数を添える） */
function brokenText(r: DirectionalReport): string[] {
  const out: string[] = []
  // 1 次でないことは、ほかの理由が先に立っても添える（2.4 の 8 方向の確かめ）
  if (r.reason === 'nonlinear' || r.linear === false) out.push('方向微分が向き u について 1 次ではありません（8 方向の値が A cos θ + B sin θ の形になりません）')
  if (r.reason === 'infinite') out.push('方向微分が有限ではありません')
  if (r.reason === 'gradient') out.push(`偏微分から作った ∇${r.name}·û ≈ ${formatNumber(r.gradient)} と、定義の極限が違います`)
  if (r.reason === 'direction') {
    const where = r.dims === 2 ? `θ = ${ANGLES[r.direction] ?? '?'} の向き` : `${'xyz'[r.direction] ?? '?'} 軸の向き`
    out.push(`${where}では、両側の方向微分がありません`)
  }
  return out
}

/**
 * 点での方向微分の説明（値の欄の下に出す文。文書 2 の 2.3 の言葉）。
 * 記号の値と定義の極限が一致し、微分可能でない理由も無ければ空（値だけ。「微分可能です」とは言わない）
 */
export function directionalNotes(r: DirectionalReport): string[] {
  const f = r.name
  switch (r.shown) {
    case 'none':
      if (r.twoSided === 'undefined') return [`この点で ${f} が定義されていないので、方向微分はありません`]
      if (r.twoSided === 'oscillating') return ['定義の極限 h → 0 が振動するので、方向微分はありません']
      return [`両側の方向微分はありません${r.right !== undefined ? `（h → 0⁺ の片側なら ≈ ${formatNumber(r.right)}）` : ''}`]
    case 'symbolic':
      return r.reason === 'none' ? [] : [`値は定義の極限と一致しますが、この点で ${f} は微分可能ではありません`, ...brokenText(r)]
    case 'limit':
      if (r.reason !== 'none') return [`この点で ${f} は微分可能ではないので、∇${f}·û は使えません（定義の極限で計算）`, ...brokenText(r)]
      // 記号微分が場合分けの境目・0 割りで正しい ∇f·û にならなかった（微分可能でないとは言えない）
      return [
        Number.isNaN(r.symbolic)
          ? `記号微分の ∇${f}·û がこの点で計算できない（0 で割るなど）ので、定義の極限で計算しました`
          : `記号微分の ∇${f}·û ≈ ${formatNumber(r.symbolic)} が定義の極限と合わないので、定義の極限で計算しました`,
      ]
    case 'unchecked':
      return [`定義の極限を数値で確かめられませんでした（値は記号微分の ∇${f}·û）`, ...oneSided(r)]
    case 'undecided':
      return r.reason === 'none'
        ? ['方向微分の値は判定できません（記号微分でも定義の極限でも求まりません）', ...oneSided(r)]
        : [`方向微分の値は判定できません。この点で ${f} は微分可能ではありません`, ...brokenText(r), ...oneSided(r)]
  }
}

/** 両側の極限が判定できなくても、右の極限が求まっていれば添える（D7。√x の原点の x の向きのように、片側でしか f が定義されないとき） */
function oneSided(r: DirectionalReport): string[] {
  return r.twoSided === 'unknown' && r.right !== undefined ? [`h → 0⁺ の片側の極限は ≈ ${formatNumber(r.right)}`] : []
}

/** 厳密値の LaTeX が数字だけの数（3・-0.5）で、近似値の文字と同じか */
export function sameDigits(latex: string, approx: string): boolean {
  const plain = (s: string) => s.replace(/\s|\{,\}/g, '').replace('−', '-')
  return /^-?\d+(\.\d+)?$/.test(plain(latex)) && plain(latex) === plain(approx)
}
