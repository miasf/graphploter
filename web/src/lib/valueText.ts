// 値の書式（計画 docs/plan-analysis.md の V1）。エンジン（core/src/value.rs の `flatten`）が f64 で返した値を、画面の文字にする。
// 近似値の表示だけを受け持つ（厳密値は ExactValue.svelte）。頂点の座標（f32）から値を読む道は使わない
import type { ShownValue } from './types'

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

/** 複素数: a + bi・a − bi（虚部が 0 なら実数だけ、実部が 0 なら bi。±1 は i・−i） */
export function formatApprox(re: number, im: number, digits = 10): string {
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
  const one = (z: Z) => formatComplex(z, digits)
  const flat = v.items.flat()
  if (v.shape === 'scalar' && flat.length > 0 && Number.isNaN(flat[0].re)) return { relation: '', text: '定義されません' }
  const exact = !v.numeric && flat.every((z) => exactAt10(z.re) && exactAt10(z.im))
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
