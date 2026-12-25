// 集合の計算（文書 26 の SN18: A + B・dom f・argmin・距離・p ノルム・conv）の書き方が、計算エンジン（core/src/views/setmath.rs。
// テストは core/tests/set_math.rs）の読む文になること。実行: npm test -- latexSetMath
import { latexToSetText, latexToText, offersLogic } from './latex.ts'
import { isSingleSet } from './views/lineMark.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const bare = (text: string) => text.replace(/\s+/g, '')

// 保存した行の文・新しく打った行の文（同じなら省く）
for (const [latex, saved, typed] of [
  ['\\operatorname{dom}f', '{dom}f'],
  ['\\operatorname{dom}\\left(f\\right)\\cap\\left[0,3\\right]', '{dom}(f)∩[0,3]'],
  ['2\\in\\operatorname{dom}f', '2∈{dom}f'],
  ['\\operatorname{ran}f', 'Imf'],
  ['A+B', 'A+B'],
  ['C=A+B', 'C=A+B'],
  ['A+\\left(1,2\\right)', 'A+(1,2)'],
  ['\\left[0,1\\right]+\\left[2,5\\right)', '[0,1]+[2,5)'],
  ['\\left[0,1\\right]+\\left[2,3\\right]', '[0,1]+[2,3]'],
  // 閉区間だけの和の定義は、括弧を 2 重にして見分ける（保存した行は、並びの足し算のまま）
  ['C=\\left[0,1\\right]+\\left[2,3\\right]', 'C=[0,1]+[2,3]', 'C=(([0,1]+[2,3]))'],
  ['C=\\left[0,1\\right]-\\left[2,3\\right]', 'C=[0,1]-[2,3]', 'C=(([0,1]-[2,3]))'],
  ['C=\\left(0,1\\right)+\\left[2,3\\right)', 'C=(0,1)+[2,3)', 'C=(((0,1)+[2,3)))'],
  // 丸括弧だけは、点の足し算のまま
  ['C=\\left(0,1\\right)+\\left(2,3\\right)', 'C=(0,1)+(2,3)'],
  ['\\left\\{1,2\\right\\}+\\left\\{10,20\\right\\}', '(1,2)+(10,20)', '⦃1,2⦄+⦃10,20⦄'],
  ['\\left\\{(0,0),(2,0)\\right\\}+\\left\\{(x,y)\\mid x^2+y^2\\le1\\right\\}', '((0,0),(2,0))+⦃(x,y)∣x^(2)+y^(2)<=1⦄', '⦃(0,0),(2,0)⦄+⦃(x,y)∣x^(2)+y^(2)<=1⦄'],
  ['d\\left(p,A\\right)', 'd(p,A)'],
  ['\\left\\{p\\mid\\operatorname{dist}\\left(p,A\\right)<\\varepsilon\\right\\}', '⦃p∣@dist(p,A)<{varepsilon}⦄'],
  ['\\operatorname{argmin}_{x\\in A}f\\left(x\\right)', '{argmin}_(x∈A)f(x)'],
  ['\\operatorname*{arg\\,max}_{x\\in\\left[0,3\\right]}f\\left(x\\right)', '{argmax}_(x∈[0,3])f(x)'],
  ['\\arg\\min_{x\\in A}f\\left(x\\right)', '{argmin}_(x∈A)f(x)'],
  ['\\arg\\,\\max_{x\\in A}f\\left(x\\right)', '{argmax}_(x∈A)f(x)'],
  ['\\left\\lVert\\left(x,y\\right)\\right\\rVert_p\\le1', '@lpnorm((x,y),p)<=1'],
  ['\\left\\lVert\\left(x,y\\right)\\right\\rVert_{\\infty}\\le1', '@lpnorm((x,y),∞)<=1'],
  ['\\operatorname{conv}\\left(\\left\\{\\left(0,0\\right),\\left(2,0\\right),\\left(1,2\\right)\\right\\}\\right)', '{conv}(((0,0),(2,0),(1,2)))'],
  // 今までの読み方のまま
  ['A\\oplus B', 'A⊕B'],
  ['\\arg z', 'argz'],
  ['\\nu=\\mu|_A', bare(latexToText('\\nu=\\mu|_A'))],
] as [string, string, string?][]) {
  check(latex, bare(latexToText(latex)), saved)
  check(`${latex}（新しい行）`, bare(latexToSetText(latex)), typed ?? saved)
}

// 新しく打った行の印: 閉区間の和は、保存した行（並びの足し算）と読みが違うので要る。集合の名前の和は要らない
check('印', ['\\left[0,1\\right]+\\left[2,3\\right]', 'C=\\left[0,1\\right]+\\left[2,3\\right]', '\\left\\{1,2\\right\\}+\\left\\{10,20\\right\\}', 'A+B', 'x+1'].map(isSingleSet), [true, true, true, false, false])

// 集合の和と読めた行には、「ブール代数として読む」の案内を出さない
check('案内', [offersLogic('A+B', '不等式の領域（2D）'), offersLogic('AB+BC', 'z = f(x, y)')], [false, true])

// 1・0 のあるブール代数の等式は、A が決まっていない（数の式として読めない）ときだけ案内する
const lost = "変数 'A' はここでは使えません"
const hints = (latexes: string[], error?: string) => latexes.map((l) => offersLogic(l, undefined, error))
check('1 と 0 のある等式の案内', hints(['A+1=1', 'A\\cdot0=0', 'A+\\overline{A}=1', 'A\\overline{A}=0', 'A\\oplus1=\\overline{A}', 'A+AB=A'], lost), [true, true, true, true, true, true])
check('数の式には案内しない', [...hints(['A+1=1', 'A\\overline{A}=0']), ...hints(['A+10=12', 'A=1', '2A+1=0', 'Ax+1=0', 'A^2=1'], lost)], [false, false, false, false, false, false, false])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexSetMath: すべて成功')
