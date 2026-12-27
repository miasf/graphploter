// 集合の行（文書 26 の SN5a・SN5）のテスト。実行: npm test -- latexSets
// 1. 入力欄の書き方が、計算エンジン（core/src/views/numbers.rs）の読む文になること 2. 新しく打った行の印（views/lineMark.ts）
import { latexToSetText, latexToText } from './latex.ts'
import { followedViews, joinedFrame, sameQuotient } from './views/quotientFollow.ts'
import { viewDefinitionName } from './views/viewNames.ts'
import { isSingleSet, pairReadings, readsAsPair, rowText, wantsPixel, withLineMark } from './views/lineMark.ts'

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
  // 群で割った商（文書 27 の NQ2。core/src/views/quotient.rs）: 割る側の冪は ℤ×ℤ に開かない（2ℤ² と 2ℤ×ℤ が同じ文になるため）
  ['\\mathbb{R}^2/\\mathbb{Z}^2', 'ℝ^(2)/ℤ^(2)', false],
  ['\\mathbb{R}^2/2\\mathbb{Z}^2', 'ℝ^(2)/2ℤ^(2)', false],
  ['\\mathbb{R}/2\\pi\\mathbb{Z}', 'ℝ/2 piℤ', false],
  ['\\mathbb{R}/\\frac12\\mathbb{Z}', 'ℝ/((1)/(2))ℤ', false],
  ['\\mathbb{R}^2/\\left(\\mathbb{Z}\\times\\left\\{0\\right\\}\\right)', 'ℝ^(2)/(ℤ×⦃0⦄)', false],
  ['\\mathbb{C}/\\left(\\mathbb{Z}+\\tau\\mathbb{Z}\\right)', 'ℂ/(ℤ+tauℤ)', false],
  ['\\mathbb{R}^2/\\left\\langle b_1,b_2\\right\\rangle', 'ℝ^(2)/⟨b_1,b_2⟩', false],
  ['\\mathbb{Z}/12\\mathbb{Z}', 'ℤ/12ℤ', false],
  ['\\mathbb{Z}/4\\mathbb{Z}\\times\\mathbb{Z}/5\\mathbb{Z}', 'ℤ/4ℤ×ℤ/5ℤ', false],
  ['\\left(\\mathbb{Z}/2\\mathbb{Z}\\right)^2', '(ℤ/2ℤ)^(2)', false],
  ['\\mathbb{Z}^2/\\left\\langle\\left(2,1\\right),\\left(0,3\\right)\\right\\rangle', 'ℤ^(2)/⟨(2,1),(0,3)⟩', false],
  ['\\mathbb{Q}/\\mathbb{Z}', 'ℚ/ℤ', false],
  ['T=\\mathbb{R}/\\mathbb{Z}', 'T=ℝ/ℤ', false],
  ['\\left[\\frac14\\right]_{\\mathbb{R}/\\mathbb{Z}}', '[((1)/(4))]_(ℝ/ℤ)', false],
  ['\\left[0\\right]_{\\mathbb{R}/\\mathbb{Z}}=\\left[10^{-20}\\right]_{\\mathbb{R}/\\mathbb{Z}}', '[0]_(ℝ/ℤ)=[10^(-20)]_(ℝ/ℤ)', false],
  // 同一視で割った商（文書 27 の NQ3。core/src/views/quotient/identify.rs）。波括弧の {0, 1} は組と読まない
  ['\\left[0,1\\right]\\times\\left[-1,1\\right]/\\left(\\left(0,t\\right)\\sim\\left(1,-t\\right)\\right)', '[0,1]×[-1,1]/((0,t)∼(1,-t))', false],
  ['[0,1]^2/((0,v)\\sim(1,v),(u,0)\\sim(1-u,1))', '[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(1-u,1))', false],
  ['\\mathbb{R}/\\left(x\\sim-x\\right)', 'ℝ/(x∼-x)', false],
  ['\\mathbb{R}/\\left\\{x\\sim-x\\right\\}', 'ℝ/(x∼-x)', false],
  ['S^2/\\left(p\\sim-p\\right)', 'S^(2)/(p∼-p)', false],
  ['S^{1}/\\left(p\\sim-p\\right)', 'S^(1)/(p∼-p)', false],
  ['\\frac{S^2}{p\\sim-p}', 'S^(2)/(p∼-p)', false],
  ['D^2/\\partial D^2', 'D^(2)/∂D^(2)', false],
  ['\\frac{D^2}{\\partial D^2}', 'D^(2)/∂D^(2)', false],
  ['\\left[0,1\\right]/\\left\\{0,1\\right\\}', '[0,1]/⦃0,1⦄', false],
  ['\\left[0,1\\right]^2/\\partial\\left[0,1\\right]^2', '[0,1]^(2)/∂[0,1]^(2)', false],
  ['M=\\left[0,1\\right]\\times\\left[-1,1\\right]/\\left(\\left(0,t\\right)\\sim\\left(1,-t\\right)\\right)', 'M=[0,1]×[-1,1]/((0,t)∼(1,-t))', false],
  ['\\left[\\left(0,b\\right)\\right]_{\\left[0,1\\right]^2/\\left(\\left(0,v\\right)\\sim\\left(1,v\\right)\\right)}', '[(0,b)]_([0,1]^(2)/((0,v)∼(1,v)))', false],
  ['\\left[p\\right]_{\\frac{S^2}{p\\sim-p}}', '[p]_(S^(2)/(p∼-p))', false],
  ['S^1', 'S^(1)', false],
  ['S^1\\times S^1', 'S^(1)×S^(1)', false],
  // 名前の冪は、名前がほかの行の集合なら直積（文書 33）。集合の D が無ければ、印があっても円板のまま
  ['D^2', 'D^(2)', true],
  // 同一視ではない行
  ['x\\sim y', 'x∼y', false],
  ['\\frac{\\partial f}{\\partial x}', latexToText('\\frac{\\partial}{\\partial x}f'), false],
  ['S^2/2', 'S^(2)/2', false],
  // 変えない行: 分数・ふつうの割り算・関係の類
  ['\\frac{\\mathbb{R}}{\\mathbb{Z}}', '((ℝ)/(ℤ))', false],
  ['x\\in\\mathbb{R}/2', 'x∈ℝ/2', false],
  ['f/g', 'f/g', false],
  ['\\left[a\\right]_{\\sim}', '@class(a,∼)', false],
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

// 2 つの類の平らな距離・商の上の直線（文書 27 の NQ4。core/tests/view_quotient_moves.rs が同じ文を読む）
{
  const r = '\\mathbb{R}/\\mathbb{Z}'
  check('平らな距離', latexToText(`d\\left(\\left[\\frac14\\right]_{${r}},\\left[\\frac78\\right]_{${r}}\\right)`).replace(/\s/g, ''), 'd([((1)/(4))]_(ℝ/ℤ),[((7)/(8))]_(ℝ/ℤ))')
  check('短い括弧', latexToText(`d([\\frac14]_{${r}},[\\frac78]_{${r}})`).replace(/\s/g, ''), 'd([((1)/(4))]_(ℝ/ℤ),[((7)/(8))]_(ℝ/ℤ))')
  check('名前つきと式', latexToText(`d\\left(\\left[a\\right]_{T},\\left[(0,b)\\right]_{${r}\\times\\mathbb{R}}\\right)`).replace(/\s/g, ''), 'd(@class(a,T),[(0,b)]_(ℝ/ℤ×ℝ))')
  check('関数の d は今までどおり', latexToText('d\\left(x,y\\right)'), 'd(x,y)')
  check('関係の類の d も今までどおり', latexToText('d\\left(\\left[a\\right]_{\\sim},\\left[b\\right]_{\\sim}\\right)').replace(/\s/g, ''), 'd(@class(a,∼),@class(b,∼))')
  check('直線', latexToText('\\left[\\left(t,kt\\right)\\right]_{\\mathbb{R}^2/\\mathbb{Z}^2}'), '[(t,kt)]_(ℝ^(2)/ℤ^(2))')
  const row = (id: number, latex: string, view?: string) => ({ id, source: latexToText(latex), view, visible: true })
  const rows = [row(1, r, 'domain'), row(2, `d([a]_{${r}},[b]_{${r}})`), row(3, 'd(x,y)'), row(4, `T=${r}`), row(5, 'd([a]_T,[b]_T)')]
  check('距離の行も見方に合わせる', [...followedViews(rows)], [[2, 'domain,glued'], [5, 'domain,glued']])
  check('一緒に貼る行', sameQuotient(rows, 1), [2, 4, 5])
  // 貼る動きは一緒に、t は曲線の行だけ
  const space = { name: '貼る', count: 49, lead: 0, k: 48 }
  const curve = { name: 't', count: 169, lead: 49, k: 168 }
  check('貼る途中', joinedFrame({ ...space, k: 10 }, curve), 10)
  check('貼り終わったら全部', joinedFrame(space, { ...curve, k: 47 }), 168)
  check('t が進んでいる所は動かさない', joinedFrame(space, { ...curve, k: 90 }), 90)
  check('t が進む間は貼り終わったまま', joinedFrame({ ...curve, k: 60 }, { ...space, k: 3 }), 48)
  check('貼る動きの無い曲線', joinedFrame({ ...space, k: 3 }, { ...curve, lead: 0, count: 120, k: 119 }), 119)
}

// 類の行は、同じ図の商の行の見方に合わせる（views/quotientFollow.ts）
{
  const row = (id: number, latex: string, view?: string, visible = true) => ({ id, source: latexToText(latex), view, visible })
  const cls = '\\left[\\frac14\\right]_{\\mathbb{R}/\\mathbb{Z}}'
  const follow = (rows: ReturnType<typeof row>[]) => [...followedViews(rows)]
  check('商の行が無い', follow([row(1, cls)]), [])
  check('見方に合わせる', follow([row(1, '\\mathbb{R}/\\mathbb{Z}', 'cover'), row(2, cls)]), [[2, 'cover']])
  check('分数の形も同じ商', follow([row(1, '\\frac{\\mathbb{R}}{\\mathbb{Z}}'), row(2, cls)]), [[2, 'glued']])
  check('2 つの見方', follow([row(1, '\\mathbb{R}/\\mathbb{Z}'), row(3, '\\mathbb{R}/\\mathbb{Z}', 'domain'), row(2, cls)]), [[2, 'domain,glued']])
  check('隠した行・違う商には合わせない', follow([row(1, '\\mathbb{R}/\\mathbb{Z}', 'cover', false), row(3, '\\mathbb{R}/2\\mathbb{Z}'), row(2, cls)]), [])
  const named = [row(1, 'T=\\mathbb{R}^2/\\mathbb{Z}^2', 'domain'), row(2, '[(\\frac14,0)]_T'), row(3, '[(0,0)]_{\\mathbb{R}^2/\\left(\\mathbb{Z}\\times\\mathbb{Z}\\right)}'), row(4, 'y=x')]
  check('名前つき', follow(named), [[2, 'domain'], [3, 'domain']])
  check('一緒に進む行', sameQuotient(named, 1), [2, 3])
  check('商でない行', sameQuotient(named, 4), [])
  // 同一視で割った商も同じ（文書 27 の NQ3）
  const band = '\\left[0,1\\right]\\times\\left[-1,1\\right]/\\left(\\left(0,t\\right)\\sim\\left(1,-t\\right)\\right)'
  const glued = [row(1, `M=${band}`, 'domain'), row(2, `\\left[\\left(0,b\\right)\\right]_{${band}}`), row(3, '\\left[\\left(0,b\\right)\\right]_{M}'), row(4, 'D^2/\\partial D^2')]
  check('同一視の類', follow(glued), [[2, 'domain'], [3, 'domain']])
  check('同一視の仲間', sameQuotient(glued, 1), [2, 3])
  check('名前', ['M=[0,1]×[-1,1]/((0,t)∼(1,-t))', 'P_1=S^(2)/(p∼-p)', 'T=ℝ/(x∼-x)', 'a=1/2'].map(viewDefinitionName), ['M', 'P1', 'T', null])
}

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
  // 直積に開けない指数（文字・10 から）の区間の冪の定義は、点の集合の形で。名前の無い行は今までどおり
  [raw`D=[-1,1]^n`, 'D=[-1,1]^(n)', 'D=⦃x∣x∈[-1,1]^(n)⦄', true],
  [raw`D=[0,1)^{12}`, 'D=[0,1)^(12)', 'D=⦃x∣x∈[0,1)^(12)⦄', true],
  // 組の冪は無く（前は「ベクトルのべきは使えません」）、新しい行の {0,1}^n は ⦃0,1⦄ で届くので、丸括弧の冪は開いた区間の直積。小文字の名前はそのまま
  [raw`D=(-1,1)^n`, 'D=(-1,1)^(n)', 'D=⦃x∣x∈(-1,1)^(n)⦄', true],
  [raw`d=(-1,1)^n`, 'd=(-1,1)^(n)', null, false],
  [raw`[-1,1]^n`, '[-1,1]^(n)', null, false],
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
  // 条件で書いた数直線の集合: 文と図は同じで、開閉と長さの説明が付く（文書 26 の SN22）
  [raw`\{x\mid x^2<4\}`, '⦃x∣x^(2)<4⦄', null, true],
  [raw`A+1`, 'A+1', null, false],
  // 終わりが文字の並びの集合と、集合の列の極限 A_∞ の要素の数（|…| の閉じ括弧）
  [raw`A_n=\{1,2,\dots,n\}`, 'A_(n)=⦃j∣(j∈ℤ)∧(1<=j<=n)⦄', null, true],
  [raw`|A_\infty|`, 'abs( {A_infty} )', null, false],
  // 名前の冪（直積か要素ごとの冪かは、計算エンジンが A の中身で決める）。数や式の冪には印を付けない
  [raw`A^2`, 'A^(2)', 'A^( 2)', true],
  [raw`B=A^2`, 'B=A^(2)', 'B=A^( 2)', true],
  [raw`y=x^2`, 'y=x^(2)', null, false],
  [raw`x^2+y^2=1`, 'x^(2)+y^(2)=1', null, false],
] as const) {
  check(`${latex}（保存した行）`, latexToText(latex), saved)
  check(`${latex}（新しい行）`, latexToSetText(latex), fresh ?? saved)
  check(`${latex} の印`, isSingleSet(latex), mark)
  check(`${latex} の行の文`, [rowText(latex, undefined), rowText(latex, { line: true })], [saved, fresh ?? saved])
}
// 新しい行の文を作った後も、保存した行の文は変わらない（読み方の切り替えが残らない）
// ---- 伸ばしてずらした数の集合・有理数の像・詰まった商（文書 27 の NQ5。計算エンジンは core/src/views/numbers/scaled.rs・core/tests/number_sets.rs） ----
for (const [latex, text] of [
  [raw`2\mathbb{Z}`, '2ℤ'],
  [raw`3\mathbb{Z}+1`, '3ℤ+1'],
  [raw`\mathbb{Z}+\frac14`, 'ℤ+((1)/(4))'],
  [raw`\left(\frac12\right)\mathbb{Z}`, '(((1)/(2)))ℤ'],
  [raw`a\mathbb{Z}_{>0}`, 'a(ℤ∩(0,∞))'],
  [raw`\mathbb{Z}+\tau\mathbb{Z}`, 'ℤ+ tau ℤ'],
  [raw`\mathbb{Z}\left[i\right]`, 'ℤ @gauss(i)'],
  [raw`\left(1,0\right)\mathbb{Z}+\left(0,1\right)\mathbb{Z}`, '(1,0)ℤ+(0,1)ℤ'],
  // 係数の付いた冪は、2ℤ×ℤ と違う文にする
  [raw`2\mathbb{Z}^2`, '2(ℤ×ℤ)'],
  [raw`2\mathbb{Z}\times\mathbb{Z}`, '2ℤ×ℤ'],
  [raw`\mathbb{Z}\times\mathbb{Z}^2`, 'ℤ×ℤ×ℤ'],
  [raw`\left(x,y\right)\in\mathbb{Z}^2`, '(x,y)∈ℤ×ℤ'],
  [raw`10^{20}+1\in2\mathbb{Z}`, '10^(20)+1∈2ℤ'],
  [raw`\left\{\left(\frac{1-t^2}{1+t^2},\frac{2t}{1+t^2}\right)\mid t\in\mathbb{Q}\right\}`, '⦃(((1-t^(2))/(1+t^(2))),((2t)/(1+t^(2))))∣t∈ℚ⦄'],
  [raw`\mathbb{R}/\mathbb{Q}`, 'ℝ/ℚ'],
  [raw`\mathbb{R}/\left(\mathbb{Z}+\sqrt2\mathbb{Z}\right)`, 'ℝ/(ℤ+sqrt(2)ℤ)'],
  [raw`\left[\sqrt2\right]_{\mathbb{R}/\mathbb{Q}}=\left[0\right]_{\mathbb{R}/\mathbb{Q}}`, '[sqrt(2)]_(ℝ/ℚ)=[0]_(ℝ/ℚ)'],
])
  check(latex, latexToText(latex), text)
check('名前', ['A=2ℤ', 'B_1=aℤ+1', 'L=ℤ+ tau ℤ', 'y=2ℤ', 'n∈2ℤ', 'T=ℝ/ℚ'].map(viewDefinitionName), ['A', 'B1', 'L', null, null, 'T'])
check('画素の幅', ['2ℤ', 'A=3ℤ+1', '2ℤ∩3ℤ', 'ℝ/ℚ', '[0]_(ℝ/ℚ)'].map(wantsPixel), [true, true, true, true, true])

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
check(
  '使われ方で区間と読む',
  [...pairReadings([
    { id: 1, latex: raw`A=(0,1)` },
    { id: 2, latex: raw`B=(2,3)` },
    { id: 3, latex: raw`C=(2,3)`, view: { read: 'point' } },
    { id: 4, latex: raw`D=(4,5)`, view: { read: 'used' } },
    { id: 5, latex: raw`A\cup C` },
    { id: 6, latex: raw`2B` },
  ])],
  [[1, 'used'], [4, undefined]].map(([a, b]) => [a, b]),
)
check('使われ方で決まった行の文', rowText(raw`A=(0,1)`, { read: 'used' }), 'A=⦃x∣x∈((0,1))⦄')
check('剰余の集合を動く ∀・∃', [raw`\forall a\in\mathbb{Z}/6\mathbb{Z},\ 6a=0`, raw`\exists a\in\left(\mathbb Z/n\mathbb Z\right),\ a^2=3`, raw`\forall a\in\mathbb{Z},\ a=a`].map((l) => rowText(l, { line: true }).trim()), ['@forall(a∈ℤ/6ℤ) 6a=0', '@exists(a∈(ℤ/nℤ)) a^(2)=3', '@forall(a∈ℤ) a=a'])
check('下付きの無い ⋃・⋂', [raw`\bigcup v_3`, raw`W=\bigcap\{I\mid\varnothing\in I\}`].map((l) => rowText(l, { line: true }).replace(/\s+/g, ' ').trim()), ['@cupof v_3', 'W= @capof ⦃I∣∅∈I⦄'])
check('点の行に印は付かない', withLineMark(undefined, '', '(0,1)'), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ok')
