// valueText.ts のテスト（文書 2 の V1）。実行: npm test
import { directionalNotes, directionalReport, formatApprox, formatNumber, sameDigits, shownValue, valueText } from './valueText.ts'
import type { ShownValue } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const real = (re: number, numeric = false): ShownValue => ({ shape: 'scalar', items: [[{ re, im: 0 }]], total: 1, numeric })
const cplx = (re: number, im: number): ShownValue => ({ shape: 'scalar', items: [[{ re, im }]], total: 1, numeric: false })
const list = (xs: number[], total = xs.length): ShownValue => ({ shape: 'list', items: xs.map((re) => [{ re, im: 0 }]), total, numeric: false })
const tuple = (xs: number[]): ShownValue => ({ shape: 'tuple', items: [xs.map((re) => ({ re, im: 0 }))], total: 1, numeric: false })
const show = (v: ShownValue, full = false) => {
  const { relation, text } = valueText(v, full)
  return relation ? `${relation} ${text}` : text
}

// 計画（docs/plan-analysis.md V1）の表
check('3', show(real(3)), '= 3')
check('√2', show(real(Math.SQRT2)), '≈ 1.414213562')
check('0.1+0.2', show(real(0.1 + 0.2)), '≈ 0.3')
check('314159265.35897931', show(real(314159265.35897931)), '≈ 314159265.4')
check('10^50', show(real(1e50)), '= 1 × 10⁵⁰')
check('1.2246467991473532e-16', show(real(1.2246467991473532e-16)), '≈ 1.224646799 × 10⁻¹⁶')
check('-2.5', show(real(-2.5)), '= −2.5')
check('1+2i', show(cplx(1, 2)), '= 1 + 2i')
check('0.5+0.866i', show(cplx(0.5, 0.8660254037844386)), '≈ 0.5 + 0.8660254038i')
check('πi', show(cplx(0, Math.PI)), '≈ 3.141592654i')
check('list', show(list([1, 4, 9])), '= [1, 4, 9]')
check('tuple', show(tuple([4, 1, 0])), '= (4, 1, 0)')
check('1〜200', show(list(Array.from({ length: 64 }, (_, k) => k + 1), 200)), '= [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, …]（全 200 個）')
check('1/3 numeric', show(real(1 / 3, true)), '≈ 0.3333333333')
// 数値の手続きの複素数の値の、丸めの残りの実部・虚部は 0 にする（文書 6 の Z1 の続き）
const ncplx = (re: number, im: number): ShownValue => ({ shape: 'scalar', items: [[{ re, im }]], total: 1, numeric: true })
check('∮ の丸めの残りの実部', show(ncplx(1.190159082e-13, 6.283185307179586)), show(ncplx(0, 6.283185307179586)))
check('∮ の丸めの残りの実部（とても小さい）', show(ncplx(5.477e-31, -6.283185307179586)), show(ncplx(0, -6.283185307179586)))
check('数値でも大きい実部は残す', show(ncplx(1e-6, 1)).includes('10⁻⁶') || show(ncplx(1e-6, 1)).includes('0.000001'), true)
check('式の値（数値の手続きでない）は丸めない', show(cplx(1e-13, 1)) === show(cplx(0, 1)), false)
check('積分の 2', show(real(2, true)), '≈ 2')
check('NaN', show(real(NaN)), '定義されません')
// 実数の式で途中の値が実数でない（√−1 · √−1。エンジンの (NaN, NaN)。文書 22 の D11）
check('実数でない', show(cplx(NaN, NaN)), '実数の値になりません')
check('組の成分が実数でない', show({ shape: 'tuple', items: [[{ re: 1, im: 0 }, { re: NaN, im: NaN }]], total: 1, numeric: false }), '= (1, 実数の値になりません)')
check('√2 を押した後', show(real(Math.SQRT2), true), '≈ 1.4142135623730951')
// 時間で区切った途中の値（docs/plan-bugfix.md の 2.3。BF16）: 「≈」と「（途中）」
check('途中の値', show({ ...real(1.6449), partial: true }), '≈ 1.6449（途中）')
check('途中の値（整数でも ≈）', show({ ...real(3), partial: true }), '≈ 3（途中）')

// そのほかの書式
check('0', show(real(0)), '= 0')
check('∞', show(real(Infinity)), '= ∞')
check('−∞', show(real(-Infinity)), '= −∞')
check('i', show(cplx(0, 1)), '= i')
check('−i', show(cplx(0, -1)), '= −i')
check('1 − 2i', show(cplx(1, -2)), '= 1 − 2i')
check('1e-4 は指数にしない', formatNumber(1e-4), '0.0001')
check('1e-5 は指数', formatNumber(1e-5), '1 × 10⁻⁵')
check('1e10 は指数', formatNumber(1e10), '1 × 10¹⁰')
check('9999999999 は指数にしない', formatNumber(9999999999), '9999999999')
check('17 桁: 0.1', formatNumber(0.1, 17), '0.1')
check('17 桁: 1e-7', formatNumber(1e-7, 17), '1 × 10⁻⁷')
check('17 桁: 1.5e300', formatNumber(1.5e300, 17), '1.5 × 10³⁰⁰')
check('formatApprox', formatApprox(0.5, -0.25), '0.5 − 0.25i')
check('リスト 10 個ちょうど', show(list([1, 2, 3, 4, 5, 6, 7, 8, 9, 10])), '= [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]')
check('リスト 12 個', show(list(Array.from({ length: 12 }, (_, k) => k + 1))), '= [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, …]（全 12 個）')
check('1 つでも ≈ なら ≈', show(list([1, Math.SQRT2])), '≈ [1, 1.414213562]')
check('組のリスト', show({ shape: 'listOfTuples', items: [[{ re: 1, im: 0 }, { re: 2, im: 0 }], [{ re: 3, im: 0 }, { re: 4, im: 0 }]], total: 2, numeric: false }), '= [(1, 2), (3, 4)]')
check('組の中の ≈', show(tuple([1, Math.PI])), '≈ (1, 3.141592654)')

// エンジンの並びを読む
check('shownValue 空', shownValue([]), undefined)
check('shownValue 数', shownValue([1, 1, 1, 0, 1, 3, 0]), real(3))
check('shownValue numeric', shownValue([1, 1, 1, 1, 1, 2, 0]), real(2, true))
check('shownValue 複素数', shownValue([1, 1, 1, 0, 1, 1, 2]), cplx(1, 2))
check('shownValue 組', shownValue([2, 1, 3, 0, 1, 4, 0, 1, 0, 0, 0]), tuple([4, 1, 0]))
check('shownValue リスト', shownValue([3, 3, 1, 0, 3, 1, 0, 4, 0, 9, 0]), list([1, 4, 9]))
check('shownValue 組のリスト', shownValue([4, 2, 2, 0, 2, 1, 0, 2, 0, 3, 0, 4, 0])?.items.length, 2)
check('shownValue 長さが合わない', shownValue([1, 1, 1, 0, 1, 3]), undefined)

// 点での方向微分の説明（文書 2 の W1）。並びは core/tests/directional.rs と同じ
const ddir = (flat: number[]) => {
  const r = directionalReport(flat)
  return r ? directionalNotes(r) : undefined
}
const N = NaN
check('方向微分 空', directionalReport([]), undefined)
check('方向微分 一致', ddir([3.2, 1, 3.2, 1, 3.2, 1, 1, 0, 3.2, N, 2]), [])
check('方向微分 読み', directionalReport([0, 1, 0.25, 1, 0.25, 0, 2, 2, 0, N, 2]), {
  symbolic: 0, twoSided: 'value', limit: 0.25, right: 0.25, linear: false, shown: 'limit', reason: 'gradient', gradient: 0, direction: N, dims: 2, name: 'f',
})
// 関数の名前（D_u g(0, 0) なら g）
check('方向微分 関数の名前', directionalNotes(directionalReport([0, 1, 0.24564774821694, 1, 0.24564774821694, 0, 2, 2, 0, N, 2], 'g')!), [
  'この点で g は微分可能ではないので、∇g·û は使えません（定義の極限で計算）',
  '方向微分が向き u について 1 次ではありません（8 方向の値が A cos θ + B sin θ の形になりません）',
  '偏微分から作った ∇g·û ≈ 0 と、定義の極限が違います',
])
check('方向微分 微分可能でない（x²y/(x²+y²)）', ddir([0, 1, 0.24564774821694, 1, 0.24564774821694, 0, 2, 2, 0, N, 2]), [
  'この点で f は微分可能ではないので、∇f·û は使えません（定義の極限で計算）',
  '方向微分が向き u について 1 次ではありません（8 方向の値が A cos θ + B sin θ の形になりません）',
  '偏微分から作った ∇f·û ≈ 0 と、定義の極限が違います',
])
check('方向微分 片側だけ（|x| + |y|）', ddir([0, 4, N, 1, 1.3817732907229655, 2, 0, 0, N, N, 2]), ['両側の方向微分はありません（h → 0⁺ の片側なら ≈ 1.381773291）'])
check('方向微分 片側も無い', ddir([N, 4, N, 0, N, 2, 0, 0, N, N, 2]), ['両側の方向微分はありません'])
check('方向微分 f(a) が無い', ddir([N, 5, N, 0, N, 2, 0, 0, N, N, 2]), ['この点で f が定義されていないので、方向微分はありません'])
check('方向微分 記号微分の取り違え', ddir([0, 1, 1.4142135623730951, 1, 1.4142135623730951, 1, 2, 0, 1.4142135623730951, N, 2]), [
  '記号微分の ∇f·û ≈ 0 が定義の極限と合わないので、定義の極限で計算しました',
])
check('方向微分 ほかの向き', ddir([N, 1, 0, 1, 0, 2, 2, 4, 0, 1, 2])?.[1], 'θ = π/4 の向きでは、両側の方向微分がありません')
check('方向微分 3 変数の軸', ddir([N, 1, 0, 1, 0, 2, 2, 4, 0, 2, 3])?.[1], 'z 軸の向きでは、両側の方向微分がありません')
check('方向微分 値は一致・1 次でない', ddir([0, 1, 0, 1, 0, 0, 1, 3, 0, N, 2]), [
  '値は定義の極限と一致しますが、この点で f は微分可能ではありません',
  '方向微分が向き u について 1 次ではありません（8 方向の値が A cos θ + B sin θ の形になりません）',
])
check('方向微分 確かめられない', ddir([2, 0, N, 0, N, 2, 3, 0, N, N, 2]), ['定義の極限を数値で確かめられませんでした（値は記号微分の ∇f·û）'])
check('方向微分 判定できない・片側だけ（√x の原点）', ddir([Infinity, 0, N, 2, Infinity, 2, 4, 0, N, N, 2]), [
  '方向微分の値は判定できません（記号微分でも定義の極限でも求まりません）',
  'h → 0⁺ の片側の極限は ≈ ∞',
])

// 厳密値と近似値が同じ文字なら、近似値を出さない（= 3 ≈ 3 にしない）
for (const [latex, approx, want] of [
  ['3', '3', true],
  ['-7', '−7', true],
  ['0.5', '0.5', true],
  ['\\frac{1}{2}', '0.5', false],
  ['\\sqrt{2}', '1.414213562', false],
  ['1267650600228229401496703205376', '1.2676506 × 10³⁰', false],
] as [string, string, boolean][]) check(`同じ数字 ${latex}`, String(sameDigits(latex, approx)), String(want))

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('valueText.ts: すべて成功')
