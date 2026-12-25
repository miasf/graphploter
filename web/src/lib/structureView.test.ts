// 構造の行（文書 31 の LF6）: LaTeX → 計算エンジンの文（core/tests/structures.rs の式）と、⚙ の見分け。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { readsAsPair } from './views/lineMark.ts'
import { relationDefinitionName, structureKind } from './views/structureKind.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
const raw = String.raw
function same(what: string, got: unknown, want: unknown) {
  if (got === want) return
  failures++
  console.log(`NG  ${what}\n    結果: ${got}\n    期待: ${want}`)
}
const clean = (s: string) => s.replace(/\s+/g, '')
/** 新しく打った行の文と、保存した行の文（違うときだけ `saved`） */
function check(latex: string, want: string, saved = want) {
  same(`${latex}（新しい行）`, clean(latexToSetText(latex)), want)
  same(`${latex}（保存した行）`, clean(latexToText(latex)), saved)
}

// 組の行
check(raw`G=(\mathbb Z/6\mathbb Z,+)`, 'G=(ℤ/6ℤ,+)')
check(raw`F=\left(\mathbb{Z}/n\mathbb{Z},+,\times\right)`, 'F=(ℤ/nℤ,+,×)')
check(raw`G=(\{0,1,2\},-)`, 'G=(⦃0,1,2⦄,-)')
check(raw`P=(\{1,2,3,6\},\mid)`, 'P=(⦃1,2,3,6⦄,∣)')
check(raw`P=(\{1,2,3,6\},\le)`, 'P=(⦃1,2,3,6⦄,<=)')
check(raw`P=(\{1,2,3\},\sim)`, 'P=(⦃1,2,3⦄,∼)')
check(raw`P=(\{1,2,3\},\preceq)`, 'P=(⦃1,2,3⦄,≼)')
check(raw`T=(\{1,2,3\},\{\varnothing,\{1\},\{1,2,3\}\})`, 'T=(⦃1,2,3⦄,⦃∅,⦃1⦄,⦃1,2,3⦄⦄)')
check(raw`X=(\mathbb R^2,d)`, 'X=(ℝ^(2),d)')
// 演算の添字
check(raw`a\star_Gb`, 'a⋆_(G)b')
check(raw`a+_Gb`, 'a+_(G)b')
check(raw`2\cdot_{R}4+_{R}1`, '2*_(R)4+_(R)1')
check(raw`a\times_{G_1}b`, 'a×_(G_1)b')
// 短い書き方
check(raw`\langle2\rangle_G`, '{gen_G}(2)')
check(raw`\left\langle g\right\rangle_{G_1}`, '{gen}_(G_1)(g)')
check(raw`G/\langle2\rangle_G`, 'G/{gen_G}(2)')
check(raw`e_G`, '{e_G}')
check(raw`2+e_{G_1}`, '2+{e}_(G_1)')
check(raw`\operatorname{ord}_G(2)`, '{ord_G}(2)')
check(raw`B_X((1,0),2)`, 'B_(X)((1,0),2)')
check(raw`\bar B_X((1,0),2)`, '{bar_B_X}((1,0),2)')
check(raw`d_X((0,0),(1,3))`, 'd_(X)((0,0),(1,3))')
// 今までの読みのまま: 組合せの前の添字・内積・自然対数の底
check(raw`1+_5C_2`, '1+nCr(5,2)')
check(raw`1+_{n}C_r`, '1+nCr(n,r)')
check(raw`\langle a,b\rangle`, clean(latexToText(raw`\langle a,b\rangle`)))
check(raw`e^x`, 'e^(x)')
check(raw`P=(1,2)`, 'P=(1,2)')
check(raw`P=(A,B)`, 'P=(A,B)')
for (const bad of [raw`\langle a\rangle`]) {
  let thrown = false
  try {
    latexToText(bad)
  } catch {
    thrown = true
  }
  same(`${bad} は誤り`, thrown, true)
}
// 行の名前（この行を直したら、使う行を計算し直す）
for (const [latex, name] of [[raw`G=(\mathbb Z/6\mathbb Z,+)`, 'G'], [raw`X=(\mathbb R^2,d)`, 'X'], [raw`P=(\{1,2\},\sim)`, 'P'], [raw`T=(\{1\},O)`, 'T']]) {
  same(`${latex} の名前`, viewDefinitionName(latexToText(latex)), name)
}
// 関係の定義の行の記号（隠した行でも、使う行に届く）
for (const [latex, name] of [[raw`a\sim b\Leftrightarrow\left|a-b\right|\le k`, '∼'], [raw`a\preceq b:\Leftrightarrow a\mid b`, '≼'], [raw`(x,y)\sim(u,v)\iff x=u`, '∼'], [raw`1\sim2`, null], [raw`a\sim b`, null], [raw`f(x)\sim x^2`, null], [raw`X\sim N(0,1)`, null]] as const) {
  same(`${latex} の記号`, relationDefinitionName(latexToText(latex)), name)
}
// 「点｜区間」の選択は出さない（数の組でない）
for (const latex of [raw`G=(\mathbb Z/n\mathbb Z,\times)`, raw`X=(\mathbb R^2,d)`]) same(`${latex} の選択`, readsAsPair(latex), false)
same('A=(0,1) の選択', readsAsPair('A=(0,1)'), true)
// ⚙
for (const [kind, want] of [
  ['可換群 G（元 6 個）', 'operation'], ['構造 G（元は無限個）', 'endless'], ['可換群 (ℝ, ⋆)（元は無限個）', 'endless'], ['体 F（元は無限個）', 'operation'], ['体 F（元 5 個、演算 2 つ）', 'ring'], ['構造 R（元 3 個、演算 2 つ）', 'ring'],
  ['公理 2: 演算 ⋆（右からの単位元）', 'axioms'], ['公理からは出ません（偽）', 'claim'], ['公理から出る（真）', 'claim'], ['大きさ 4 までの表では成り立つ（公理から出るとは言えない）', 'claim'], ['構造 X（距離。点 3 個）', 'distance'], ['構造 P（関係。元 3 個）', 'relation'], ['構造 T（集合の族。点 3 個・集合 4 個）', 'family'],
  ['構造 A（作用。元 8 個が、4 個の点を動かす）', 'action'], ['代数 K（元 3 個、指定値 {1}）', null], ['ブール代数 B（元 2 個、指定値 {1}）', null], ['成り立つ（真）', null],
] as const) {
  same(kind, structureKind(kind), want)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('structureView: すべて成功')
