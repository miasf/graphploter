// 数の集合だけの行（文書 26 の SN5a）のテスト。実行: npm test -- latexSets
// 1. 入力欄の書き方が、計算エンジン（core/src/views/numbers.rs）の読む文になること 2. 新しく打った行の印（views/lineMark.ts）
import { latexToText } from './latex.ts'
import { followedViews, sameQuotient } from './views/quotientFollow.ts'
import { viewDefinitionName } from './views/viewNames.ts'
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
  ['D^2', 'D^(2)', false],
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

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ok')
