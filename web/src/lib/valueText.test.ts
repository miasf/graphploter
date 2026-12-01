// valueText.ts のテスト（文書 2 の V1）。実行: npm test
import { formatApprox, formatNumber, shownValue, valueText } from './valueText.ts'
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
check('積分の 2', show(real(2, true)), '≈ 2')
check('NaN', show(real(NaN)), '定義されません')
check('√2 を押した後', show(real(Math.SQRT2), true), '≈ 1.4142135623730951')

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

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('valueText.ts: すべて成功')
