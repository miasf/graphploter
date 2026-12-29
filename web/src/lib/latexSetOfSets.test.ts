// 集合の集合・行列の集合（文書 26 の SN21）の書き方が、計算エンジン（core/src/views/set_of_sets.rs・matrix_sets.rs。テストは
// core/tests/set_of_sets.rs）の読む文になること。実行: npm test -- latexSetOfSets
import { latexToSetText, latexToText } from './latex.ts'
import { isSingleSet, wantsPixel } from './views/lineMark.ts'
import { neededDims } from './params.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const bare = (text: string) => text.replace(/\s+/g, '')
const R = String.raw

// 保存した行の文・新しく打った行の文（同じなら省く）
for (const [latex, saved, typed] of [
  // 冪集合・∅ を並べた波括弧・頭が部分集合のものは、前は読めなかったので、保存した行の文でも波括弧は全部集合
  [R`\mathcal{P}\left(\left\{0,1\right\}\right)`, '{cal_P}(⦃0,1⦄)'],
  [R`\mathcal{P}(\{0\})`, '{cal_P}(⦃0⦄)'],
  [R`\mathcal{P}\left(\left\lbrace1,\dots,4\right\rbrace\right)`, '{cal_P}(⦃1,2,3,4⦄)'],
  [R`\mathscr{P}(A)`, '{scr_P}(A)'],
  [R`Q=\mathcal{P}(A)`, 'Q={cal_P}(A)'],
  [R`\left\{\emptyset,\left\{0\right\}\right\}`, '⦃∅,⦃0⦄⦄'],
  [R`F=\{\varnothing,\{0\},\{0,1\}\}`, 'F=⦃∅,⦃0⦄,⦃0,1⦄⦄', 'F=(⦃∅,⦃0⦄,⦃0,1⦄⦄)'],
  [R`\{0\}\in\mathcal{P}(\{0,1\})`, '⦃0⦄∈{cal_P}(⦃0,1⦄)'],
  [R`\{0\}\in\{\emptyset,\{0\}\}`, '⦃0⦄∈⦃∅,⦃0⦄⦄'],
  [R`\mathcal{P}(A)=\{\emptyset,\{0\}\}`, '{cal_P}(A)=⦃∅,⦃0⦄⦄'],
  [R`\left|\mathcal{P}(\{0,1\})\right|`, 'abs({cal_P}(⦃0,1⦄))'],
  [R`\{X\subseteq A\mid\left|X\right|=2\}`, '⦃X⊆A∣abs(X)=2⦄'],
  [R`\{X\in\mathcal{P}(A)\mid0\in X\}`, '⦃X∣(X∈{cal_P}(A))∧(0∈X)⦄'],
  // 波括弧だけの入れ子と、行の頭の 1 要素の集合は、新しい行だけ
  [R`\{\{1,2\},\{3\}\}`, '((1,2),@fracpart(3))', '⦃⦃1,2⦄,⦃3⦄⦄'],
  [R`\{0\}\in F`, '@fracpart(0)∈F', '⦃0⦄∈F'],
  [R`\{0\}\subseteq A`, '@fracpart(0)⊆A', '⦃0⦄⊆A'],
  // 小数部分・確率・ラプラス変換・ふつうの並びは今までどおり
  [R`y=\{x\}`, 'y=@fracpart(x)'],
  [R`\{x\}\in A`, '@fracpart(x)∈A'],
  [R`y=\{x\}+\{2x\}`, 'y=@fracpart(x)+@fracpart(2x)'],
  [R`\mathcal{P}(x)`, '{cal_P}(x)'],
  [R`\max\{a,b\}`, 'max(a,b)'],
  // 行列の集合
  [R`\left\{\begin{pmatrix}a&b\\0&a\end{pmatrix}\mid a,b\in\mathbb{R}\right\}`, '⦃⟦a,b;0,a⟧∣a,b∈ℝ⦄'],
  [R`\{M\in\mathbb{R}^{2\times2}\mid\det M=1\}`, '⦃M∣(M∈ℝ^(2×2))∧(@detM=1)⦄'],
] as const) {
  check(`保存 ${latex}`, bare(latexToText(latex)), saved)
  check(`新しい ${latex}`, bare(latexToSetText(latex)), typed ?? saved)
}

// 打った行の印: 波括弧の読みが変わる行に付く
check('印', [R`\{\{1,2\},\{3\}\}`, R`F=\{\emptyset,\{0\}\}`, R`\{0\}\in F`, R`y=\{x\}`].map((l) => isSingleSet(l)), [true, true, true, false])

// 札が重なるかを決めるために、1 画素の幅を知らせる行
check('画素', ['{cal_P} (A)', 'F=⦃∅,⦃0⦄⦄', 'F=⦃X⊆A∣abs(X)=2⦄', 'F', 'y=x^(2)', '⦃(x,y)∣x<1⦄'].map((t) => wantsPixel(t)), [true, true, true, true, false, false])

// 「次元を 4 にする」のボタンは、説明の文でも出る
check('次元の案内', neededDims('成分が 4 個の点の集合（次元を 4 にしてください。切り口か射影を描けます） · 3 ms'), 4)

if (failures > 0) throw new Error(`${failures} 件が違う`)
console.log('ok')
