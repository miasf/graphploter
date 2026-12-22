// 数直線の位相（文書 26 の SN22: 閉包・内部・境界・部分空間の中での位相）と、⋃ の中の 1 要素の集合（SN15）の書き方が、
// 計算エンジン（core/src/views/topology.rs。テストは core/tests/set_line_topology.rs）の読む文になること。実行: npm test -- latexLineTopology
import { CALC_PAGES } from './calcKeys.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { hasStages, isSingleSet } from './views/lineMark.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const bare = (text: string) => text.replace(/\s+/g, '')

// 保存した行の文・新しく打った行の文（同じなら省く）
for (const [latex, saved, typed] of [
  [raw`\operatorname{int}_{Y}A`, '@relint(Y)A'],
  [raw`\operatorname{cl}_Y\left(A\right)`, '@relcl(Y)(A)'],
  [raw`\operatorname{ext}_{Y}A`, '@relext(Y)A'],
  [raw`\operatorname{cl}_{\left[0,2\right)}\left[1,2\right)`, '@relcl([0,2))[1,2)'],
  [raw`\partial_{\left[0,2\right)}\left[1,2\right)`, '@relbd([0,2))[1,2)'],
  [raw`B=\operatorname{int}_{Y}A`, 'B=@relint(Y)A'],
  // 名前の下付きは偏微分と同じ文（Y が集合かは、計算エンジンが見る）
  [raw`\partial_{Y}A`, '@diff(Y)A'],
  [raw`\partial_x f`, '@diff(x)f'],
  // 閉包
  [raw`\overline{\left[0,1\right)}`, '@cl([0,1))'],
  [raw`\overline{\left[0,1\right]}`, 'conj([0,1])', '@cl([0,1])'],
  [raw`\overline{\mathbb{Q}}`, '@cl(ℚ)'],
  [raw`\overline{\operatorname{int}A}`, '@cl(@interiorA)'],
  [raw`\overline{\left\{1,2\right\}}`, 'conj((1,2))', '@cl(⦃1,2⦄)'],
  [raw`\overline{z}`, 'conj(z)'],
  [raw`\overline{z+1}`, 'conj(z+1)'],
  // 有限集合の境界・内部
  [raw`\partial\left\{1,2\right\}`, '∂(1,2)', '∂⦃1,2⦄'],
  [raw`\partial\left\{2\right\}`, '∂@fracpart(2)', '∂⦃2⦄'],
  [raw`\operatorname{int}_{Y}\left\{1,2\right\}`, '@relint(Y)(1,2)', '@relint(Y)⦃1,2⦄'],
  // 番号で並べた有限集合の合併
  [raw`\bigcup_{k=1}^{3}\left\{4k^2\right\}`, '@bigcup(k;1<=k<=3)@fracpart(4k^(2))', '@bigcup(k;1<=k<=3)⦃4k^(2)⦄'],
  [raw`\bigcup_{k=1}^{3}\left\{\left(x,y\right)\mid x^2+y^2<k\right\}`, '@bigcup(k;1<=k<=3)⦃(x,y)∣x^(2)+y^(2)<k⦄'],
] as [string, string, string?][]) {
  check(latex, bare(latexToText(latex)), saved)
  check(`${latex}（新しい行）`, bare(latexToSetText(latex)), typed ?? saved)
}

// 部分空間は、集合の名前か式
try {
  latexToText(raw`\operatorname{int}_{x+1}A`)
  check('下付きの誤り', '変換できた', '誤り')
} catch (e) {
  check('下付きの誤り', String((e as Error).message).includes('部分空間'), true)
}

// 印: 条件で書いた数直線の集合と、番号で並べた和（開閉・長さの説明）。平面の集合・式の族・値の行には付かない
check(
  '印',
  [raw`E=\{x\mid0<x\le1\}`, raw`\{t\mid t^2<2\}`, raw`\bigcup_{k=1}^{3}\{4k^2\}`, raw`\{(x,y)\mid x<y\}`, raw`\{y=ax\mid a\in[1,2]\}`, raw`\overline{A}`, 'y=x^2'].map(isSingleSet),
  [true, true, true, false, false, false, false],
)

// ⚙「段に分けて見せる」を出す行
check(
  '段',
  [raw`A\cup(B\setminus C)`, raw`A\cap B`, raw`D=A\cup B`, raw`\operatorname{int}(\overline{A})`, raw`\overline{A}\setminus A`, 'A', raw`\overline{A}`, raw`[0,1]\cup[2,3]`, raw`A\subseteq B\cup C`, raw`x\in A\cap B`].map(hasStages),
  [true, true, true, true, true, false, false, false, false, false],
)

// キー: 境界・閉包・内部の長押しに、部分空間の中での演算
const keys = CALC_PAGES.flatMap((p) => p.rows.flat())
const filled = (label: string) => (keys.find((k) => k.label === label)?.variants ?? []).map((v) => bare(latexToText(v.replace('#?', 'Y').replace('#?', 'A'))))
check('長押し', [filled('∂A'), filled('Ā'), filled('A°')], [['@diff(Y)A'], ['@clY', '@relcl(Y)A'], ['@interiorY', '@relint(Y)A']])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexLineTopology: すべて成功')
