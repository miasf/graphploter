// convergenceText.ts のテスト（文書 2 の X3）。実行: npm test
import { convergenceInfo, formatPower, hintLine, hintLines } from './convergenceText.ts'
import type { ConvergenceHint } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const N = NaN
const hint = (kind: ConvergenceHint['kind'], value: number, value2 = N, stable = true, toward = 0, at = N): ConvergenceHint =>
  ({ kind, value, value2, stable, toward, at })
const text = (h: ConvergenceHint) => hintLine(h).text

// エンジンの並びを読む（core/src/convergence.rs の Convergence::flatten）
const series = convergenceInfo([1, 1, N, 2, 2, 1, N, 1, 0, N, 3, 1.01, 1.01, 1, 1, N])
check('級数', series?.series, true)
check('級数の目安の数', series?.hints.length, 2)
check('比', series?.hints[0], hint('ratio', 1))
check('べき', series?.hints[1], hint('power', 1.01, 1.01, true, 1))
check('分けていない積分', convergenceInfo([2, -1, N, 0])?.split, undefined)
check('分けた積分', convergenceInfo([2, -1, 1, 0], 't'), { series: false, moving: -1, split: 1, hints: [], index: 't' })
check('空', convergenceInfo([]), undefined)

// p の桁: 1 と区別できる桁まで
check('p 1.01', formatPower(1.01), '1.01')
check('p 1.001', formatPower(1.0010000000001), '1.001')
check('p ちょうど 1', formatPower(1.0000000000002), '1.00')
check('p 0.5', formatPower(0.5), '0.50')
check('p 0.999', formatPower(0.999), '0.999')

// 計画の表の目安
check('Σ 1/k の p', text(hint('power', 1, 1, true, -1)), '|aₖ| ≈ C k⁻ᵖ、p ≈ 1.00 ≤ 1: 発散の目安')
check('Σ 1/k^1.01 の p', text(hint('power', 1.01, 1.01, true, 1)), '|aₖ| ≈ C k⁻ᵖ、p ≈ 1.01 > 1: 収束の目安')
check('Σ 1/(k ln k) の p', text(hint('power', 1.114, 1.0816, false, 0)), '項の大きさは k⁻ᵖ の形ではありません（k = 2¹⁰〜2¹⁵ で p ≈ 1.11、2¹⁵〜2²⁰ で p ≈ 1.08）')
check('符号が変わる項', text(hint('power', 0.01, 0.01, true, 0)), '|aₖ| ≈ C k⁻ᵖ、p ≈ 0.01 ≤ 1。項の符号が変わるので、べきでは決まりません')
check('Σ (−1)^k', hintLine(hint('term', 1)), { text: '項 aₖ が 0 に近づかない（|aₖ| → 1）ので、発散します（第 n 項判定法）', certain: true })
check('Σ sin k', text(hint('term', N)), '項 aₖ が 0 に近づかない（振動し続ける）ので、発散します（第 n 項判定法）')
check('Σ k', text(hint('term', Infinity)), '項 aₖ が 0 に近づかない（|aₖ| → +∞）ので、発散します（第 n 項判定法）')
check('比 1', text(hint('ratio', 0.9999999999997)), '比 |aₖ₊₁ / aₖ| → 1: 比では決まりません')
check('比 0.5', text(hint('ratio', 0.5, N, true, 1)), '比 |aₖ₊₁ / aₖ| → 0.5 < 1: 収束の目安（比判定法）')
check('比 2', text(hint('ratio', 2, N, true, -1)), '比 |aₖ₊₁ / aₖ| → 2 > 1: 発散の目安（比判定法）')
check('ライプニッツ', hintLine(hint('alternating', 1)).certain, true)
check('ライプニッツ（0 に近づくか分からない）', hintLine(hint('alternating', 0)).certain, false)
check('∫_1^∞ dx/x', text(hint('end-power', 1, 1, true, -1, Infinity)), 'x → +∞ で |f| ≈ C x⁻ᵖ、p ≈ 1.00 ≤ 1: 発散の目安')
check('∫_0^1 dx/x', text(hint('end-power', 1, 1, true, -1, 0)), 'x → 0 で |f| ≈ C |x|⁻ᵖ、p ≈ 1.00 ≥ 1: 発散の目安')
check('∫_0^1 x^−0.97', text(hint('end-power', 0.97, 0.97, true, 1, 0)), 'x → 0 で |f| ≈ C |x|⁻ᵖ、p ≈ 0.97 < 1: 収束の目安')
check('∫_1^∞ x^−1.01', text(hint('end-power', 1.01, 1.01, true, 1, Infinity)), 'x → +∞ で |f| ≈ C x⁻ᵖ、p ≈ 1.01 > 1: 収束の目安')
check('∫_2^∞ dx/(x ln x)', text(hint('end-power', 1.114, 1.0816, false, 0, Infinity)), 'x → +∞ で、|f| は x⁻ᵖ の形ではありません（|x| = 2¹⁰〜2¹⁵ で p ≈ 1.11、2¹⁵〜2²⁰ で p ≈ 1.08）')
check('−∞ の端', text(hint('end-power', 0.5, 0.5, true, -1, -Infinity)), 'x → −∞ で |f| ≈ C |x|⁻ᵖ、p ≈ 0.50 ≤ 1: 発散の目安')

// 添字・変数の名前
check('添字 n', hintLine(hint('ratio', 1), 'n').text, '比 |aₙ₊₁ / aₙ| → 1: 比では決まりません')
check('下付きの無い文字', hintLine(hint('term', 1), 'q').text, '項 a_q が 0 に近づかない（|a_q| → 1）ので、発散します（第 n 項判定法）')
check('積分の変数 t', hintLine(hint('end-power', 1, 1, true, -1, 2), 't').text, 't → 2 で |f| ≈ C |t − 2|⁻ᵖ、p ≈ 1.00 ≥ 1: 発散の目安')

// 確かな理由を先に
const lines = hintLines({ series: true, moving: 1, hints: [hint('ratio', 1), hint('alternating', 1)], index: 'k' })
check('確かな理由が先', lines.map((l) => l.certain), [true, false])

// ∞ までの積（文書 19 の EL15。種類 3）
const product = convergenceInfo([3, 1, N, 1, 3, 1, 1, 1, -1, N], 'k')
check('積', [product?.series, product?.product], [true, true])
check('級数は product なし', series?.product, undefined)
const ptext = (h: ConvergenceHint) => hintLine(h, 'k', true).text
check('Π(1 + 1/k) の p', ptext(hint('power', 1, 1, true, -1)), '|aₖ − 1| ≈ C k⁻ᵖ、p ≈ 1.00 ≤ 1: 発散の目安')
check('Π(1 + 1/k²) の p', ptext(hint('power', 2, 2, true, 1)), '|aₖ − 1| ≈ C k⁻ᵖ、p ≈ 2.00 > 1: 絶対収束の目安')
check('符号が変わる積', ptext(hint('power', 0.75, 0.75, true, 0)), '|aₖ − 1| ≈ C k⁻ᵖ、p ≈ 0.75 ≤ 1。aₖ − 1 の符号が変わるので、べきでは決まりません')
check('Π 2', hintLine(hint('term', 2), 'k', true), { text: '項 aₖ が 1 に近づかない（aₖ → 2）ので、積は収束しません', certain: true })
check('積の振動', hintLine(hint('modulus', 1.917310071525985), 'k', true), { text: '部分積の大きさは 1.917310072 に近づきますが、偏角が回り続けます（振動。点は部分積の実部）', certain: true })
check('積の理由は積の言い方', hintLines({ ...product!, hints: [hint('term', 0.5)] })[0].text, '項 aₖ が 1 に近づかない（aₖ → 0.5）ので、積は収束しません')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('convergenceText.ts: すべて成功')
