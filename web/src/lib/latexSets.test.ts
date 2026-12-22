// 数の集合だけの行（文書 26 の SN5a）のテスト。実行: npm test -- latexSets
// 1. 入力欄の書き方が、計算エンジン（core/src/views/numbers.rs）の読む文になること 2. 新しく打った行の印（views/lineMark.ts）
import { latexToText } from './latex.ts'
import { isSingleSet, wantsPixel, withLineMark } from './views/lineMark.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// 書き方 → 計算エンジンの文・印を付ける行か（1 つの集合だけ。積と冪は、印が無くても描く）
for (const [latex, text, single] of [
  ['\\mathbb{R}', 'ℝ', true],
  ['\\mathbb{Z}', 'ℤ', true],
  ['\\mathbb{N}', 'ℕ', true],
  ['\\mathbb{Q}', 'ℚ', true],
  ['\\mathbb{C}', 'ℂ', true],
  ['\\mathbb{R}_{>0}', '(0,∞)', true],
  ['\\mathbb{R}_{\\ge0}', '[0,∞)', true],
  ['\\mathbb{R}^-', '(-∞,0)', true],
  ['\\mathbb{N}_0', '(ℤ∩[0,∞))', true],
  ['\\mathbb{Z}^+', '(ℤ∩(0,∞))', true],
  ['\\mathbb{Q}_{>0}', '(ℚ∩(0,∞))', true],
  ['A=\\mathbb{R}', 'A=ℝ', true],
  ['\\mathbb{R}^2', 'ℝ^(2)', false],
  ['\\mathbb{R}^3', 'ℝ^(3)', false],
  ['\\mathbb{R}^4', 'ℝ^(4)', false],
  ['\\mathbb{Z}^2', 'ℤ×ℤ', false],
  ['\\mathbb{C}^2', 'ℂ^(2)', false],
  ['\\mathbb{R}\\times\\mathbb{Z}', 'ℝ×ℤ', false],
  ['\\mathbb{R}^2\\times\\mathbb{Z}', 'ℝ^(2)×ℤ', false],
  ['\\mathbb{R}_{>0}^2', '(0,∞)^(2)', false],
  ['A=\\mathbb{R}^2', 'A=ℝ^(2)', false],
  // 数の集合だけではない行
  ['x\\in\\mathbb{R}', 'x∈ℝ', false],
  ['\\mathbb{R}/\\mathbb{Z}', 'ℝ/ℤ', false],
  ['\\mathbb{R}^2/\\mathbb{Z}^2', 'ℝ^(2)/ℤ×ℤ', false],
  ['\\left(0,1\\right)', '(0,1)', false],
  ['y=x', 'y=x', false],
] as const) {
  check(latex, latexToText(latex), text)
  check(`${latex} の印`, isSingleSet(latex), single)
}

// 打ち込むと印が付き、ほかの式にすると外れる（ほかの ⚙ の値は残す）
check('打った', withLineMark(undefined, '', '\\mathbb{Z}'), { line: true })
check('別の集合に', withLineMark({ line: true }, '\\mathbb{Z}', '\\mathbb{Q}'), { line: true })
check('別の式に', withLineMark({ line: true, n: 5 }, '\\mathbb{Z}', '\\mathbb{Z}+'), { n: 5 })
check('外れて何も残らない', withLineMark({ line: true }, '\\mathbb{Z}', 'y=x'), undefined)
check('関係の無い行', withLineMark({ n: 5 }, 'y=x', 'y=x^2'), { n: 5 })
// 保存した行を開いて入力欄が書き方だけを直しても、印は付かない
check('保存した行', withLineMark(undefined, '\\mathbb R', '\\mathbb{R}'), undefined)
check('印のある行', withLineMark({ line: true }, '\\mathbb R', '\\mathbb{R}'), { line: true })

check('画素の幅を知らせる行', ['ℤ', 'ℤ×ℤ', 'A=ℚ', 'A', '(0,∞)', 'y=x', 'x∈ℤ', 'ℝ∖⦃0⦄'].map(wantsPixel), [true, true, true, true, true, false, false, false])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ok')
