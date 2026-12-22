// 集合の行（文書 26 の SN5a・SN5）のテスト。実行: npm test -- latexSets
// 1. 入力欄の書き方が、計算エンジン（core/src/views/numbers.rs）の読む文になること 2. 新しく打った行の印（views/lineMark.ts）
import { latexToSetText, latexToText } from './latex.ts'
import { isSingleSet, readsAsPair, rowText, wantsPixel, withLineMark } from './views/lineMark.ts'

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

// ---- 波括弧の並び・区間・集合の演算（SN5。計算エンジンは core/src/views/lines.rs・core/tests/set_reading.rs） ----
const raw = String.raw
// 書き方 → 保存した行の文（変えない）・新しい行の文（同じなら null）・印を付けるか
for (const [latex, saved, fresh, mark] of [
  [raw`\{1,2,3\}`, '(1,2,3)', '⦃1,2,3⦄', true],
  [raw`\left\{1,2,3\right\}`, '(1,2,3)', '⦃1,2,3⦄', true],
  [raw`\{1,2,\dots,5\}`, '(1,2,3,4,5)', '⦃1,2,3,4,5⦄', true],
  [raw`\{2\}`, '@fracpart(2)', '⦃2⦄', true],
  [raw`\{(0,0)\}`, '((0,0))', '⦃(0,0)⦄', true],
  [raw`A=\{2\}`, 'A=(2)', 'A=(⦃2⦄)', true],
  [raw`A=\{1,2,3\}`, 'A=⦃1,2,3⦄', 'A=(⦃1,2,3⦄)', true],
  [raw`A_1=\{1,2\}`, 'A_1=⦃1,2⦄', 'A_1=(⦃1,2⦄)', true],
  [raw`\{1,2,3\}\times\{4,5,6\}`, '(1,2,3)×(4,5,6)', '⦃1,2,3⦄×⦃4,5,6⦄', true],
  [raw`\{0,2\}\times[0,1]`, '(0,2)×[0,1]', '⦃0,2⦄×[0,1]', true],
  [raw`[-1,1]\times(0,3]\times\{0\}`, '[-1,1]×(0,3]× @fracpart(0)', '[-1,1]×(0,3]×⦃0⦄', true],
  [raw`[-1,1]\times(0,3]`, '[-1,1]×(0,3]', null, true],
  [raw`C=\{0,1\}\times\{0,1,2\}`, 'C=(0,1)×(0,1,2)', 'C=(⦃0,1⦄×⦃0,1,2⦄)', true],
  [raw`[0,1]^2`, '[0,1]^(2)', '[0,1]×[0,1]', true],
  [raw`\{0,1\}^3`, '(0,1)^(3)', '⦃0,1⦄×⦃0,1⦄×⦃0,1⦄', true],
  [raw`\{1,3\}\cup\{5\}`, '⦃1,3⦄∪⦃5⦄', null, true],
  [raw`[0,1]\cup[2,3]`, '[0,1]∪[2,3]', null, true],
  [raw`\left[0,1\right)`, '[0,1)', null, true],
  [raw`A=[0,1]`, 'A=[0,1]', 'A=⦃x∣x∈([0,1])⦄', true],
  [raw`A=[0,1]\cup\{3\}`, 'A=[0,1]∪⦃3⦄', 'A=([0,1]∪⦃3⦄)', true],
  [raw`A\setminus B`, 'A∖B', null, true],
  [raw`A\triangle B`, 'A△B', null, true],
  [raw`A^c`, 'A^(c)', null, true],
  [raw`A\times B`, 'A×B', null, true],
  [raw`\mathbb{R}\setminus\{0\}`, 'ℝ∖⦃0⦄', null, true],
  [raw`\{1,2,3\}+1`, '(1,2,3)+1', '⦃1,2,3⦄+1', true],
  [raw`\{1,2,3\}\cdot(1,0,0)`, '(1,2,3)*(1,0,0)', '⦃1,2,3⦄*(1,0,0)', true],
  [raw`|\{1,2,3\}|`, 'abs((1,2,3))', 'abs(⦃1,2,3⦄)', true],
  [raw`f(\{1,2\})`, 'f((1,2))', 'f(⦃1,2⦄)', true],
  // 今までどおり: 小数部分・括弧の代わり・範囲の波括弧・関数の引数・並び・ベクトル・点の名前
  [raw`\{x\}`, '@fracpart(x)', null, false],
  [raw`y=\{x\}`, 'y= @fracpart(x)', null, false],
  [raw`2\{x\}`, '2 @fracpart(x)', null, false],
  [raw`A=\{x+1\}`, 'A=(x+1)', null, false],
  [raw`y=x^2\{0<x\le1\}`, 'y=x^(2), 0<x<=1', null, false],
  [raw`\max\{1,2\}`, 'max (1,2)', null, false],
  [raw`\gcd\{4,6\}`, 'gcd (4,6)', null, false],
  [raw`L=[1,2,4]`, 'L=[1,2,4]', null, false],
  [raw`[(0,0),(1,1)]`, '[(0,0),(1,1)]', null, false],
  [raw`[x,2x]`, '[x,2x]', null, false],
  [raw`(1,2,3)`, '(1,2,3)', null, false],
  [raw`(1,2)\times(3,4)`, '(1,2)×(3,4)', null, false],
  [raw`x=\{1,2\}`, 'x=⦃1,2⦄', null, false],
  [raw`x\in\{1,2\}`, 'x∈⦃1,2⦄', null, false],
  [raw`\{x\mid x^2<4\}`, '⦃x∣x^(2)<4⦄', null, false],
  [raw`A+1`, 'A+1', null, false],
] as const) {
  check(`${latex}（保存した行）`, latexToText(latex), saved)
  check(`${latex}（新しい行）`, latexToSetText(latex), fresh ?? saved)
  check(`${latex} の印`, isSingleSet(latex), mark)
  check(`${latex} の行の文`, [rowText(latex, undefined), rowText(latex, { line: true })], [saved, fresh ?? saved])
}
// 新しい行の文を作った後も、保存した行の文は変わらない（読み方の切り替えが残らない）
check('切り替えの後', latexToText(raw`\{7,8\}`), '(7,8)')
try {
  latexToSetText(raw`\{7,8\}+\left(`)
} catch {
  // 書きかけの式
}
check('誤りの後', latexToText(raw`\{7,8,9\}`), '(7,8,9)')

// 並べた所属と ∧（#385 の 4 つ目）
check('m,n∈S∧…', latexToText(raw`\{(m,n)\mid m,n\in\{0,1,2\}\land m\ne n\}`), '⦃(m,n)∣m∈⦃0,1,2⦄∧n∈⦃0,1,2⦄∧m≠n⦄')
check('a,b,c∈S∧…', latexToText(raw`\{(a,b,c)\mid a,b,c\in S\wedge a<b\}`), '⦃(a,b,c)∣a∈S∧b∈S∧c∈S∧a<b⦄')
check('m,n∈S,…', latexToText(raw`\{(m,n)\mid m,n\in S,m\ne n\}`), '⦃(m,n)∣m,n∈S,m≠n⦄')

// 「点｜区間」の選択（D5）
for (const [latex, shown, text] of [
  [raw`(0,1)`, true, '⦃x∣x∈(0,1)⦄'],
  [raw`A=\left(3,1\right)`, true, 'A=⦃x∣x∈((3,1))⦄'],
  [raw`(a,2a)`, true, '⦃x∣x∈(a,2a)⦄'],
  [raw`(0,1,2)`, false, '(0,1,2)'],
  [raw`(x,1)`, false, '(x,1)'],
  [raw`(\cos t,\sin t)`, false, '( cos t, sin t)'],
  [raw`[0,1]`, false, '[0,1]'],
  [raw`\{0,1\}`, false, '(0,1)'],
  [raw`y=(0,1)`, false, 'y=(0,1)'],
] as const) {
  check(`${latex} の選択`, [readsAsPair(latex), rowText(latex, { read: 'interval' })], [shown, text])
}
check('組のまま直しても選択は残る', withLineMark({ read: 'interval' }, '(0,1)', '(0,2)'), { read: 'interval' })
check('組でなくなれば外れる', withLineMark({ read: 'interval' }, '(0,1)', '[0,1)'), { line: true })
check('点の行に印は付かない', withLineMark(undefined, '', '(0,1)'), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ok')
