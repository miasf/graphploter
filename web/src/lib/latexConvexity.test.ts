// 支持関数 h_A・幅・極集合 polar(A)（文書 30 の DF10）の書き方が、計算エンジン（core/src/views/convexity.rs。テストは
// core/tests/view_convexity.rs）の読む文になること、⚙ を出す行、極集合の小窓の線。実行: npm test -- latexConvexity
import { latexToSetText, latexToText } from './latex.ts'
import { CALC_PAGES } from './calcKeys.ts'
import { SAMPLES } from './samples/views/convexity.ts'
import { fanPath, linePath } from './views/dualPane.ts'
import { hasFeature } from './views/features.ts'
import type { SceneData, SceneLayer } from './views/scene.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const bare = (text: string) => text.replace(/\s+/g, '')

// 1. 保存した行の文も、新しく打った行の文も同じ
for (const [latex, want] of [
  ['h_A\\left(\\theta\\right)', 'h_(A)(theta)'],
  ['h_{A}\\left(\\left(3,2\\right)\\right)', 'h_(A)((3,2))'],
  ['y=h_A\\left(x\\right)', 'y=h_(A)(x)'],
  ['h_{A+B}\\left(\\theta\\right)', 'h_(A+B)(theta)'],
  ['h_{\\operatorname{polar}\\left(A\\right)}\\left(\\theta\\right)', 'h_({polar}(A))(theta)'],
  ['ax+by=h_A\\left(\\left(a,b\\right)\\right)', 'ax+by=h_(A)((a,b))'],
  ['\\operatorname{width}\\left(A,\\theta\\right)', '{width}(A,theta)'],
  ['\\operatorname{width}\\left(A\\right)', '{width}(A)'],
  ['\\operatorname{polar}\\left(A\\right)', '{polar}(A)'],
  ['B=\\operatorname{polar}\\left(A\\right)', 'B={polar}(A)'],
  ['\\left(1,0\\right)\\in\\operatorname{polar}\\left(A\\right)', '(1,0)∈{polar}(A)'],
  ['\\operatorname{area}\\left(\\operatorname{polar}\\left(A\\right)\\right)', '{area}({polar}(A))'],
] as [string, string][]) {
  check(latex, bare(latexToText(latex)), want)
  check(`${latex}（新しい行）`, bare(latexToSetText(latex)), want)
}
check('名前', ['B=\\operatorname{polar}\\left(A\\right)', 'C_1=A\\cup\\operatorname{polar}\\left(A\\right)', 'y=h_A\\left(x\\right)'].map((l) => viewDefinitionName(latexToText(l))), ['B', 'C1', null])

// 2. キーの長押しに、支持関数・幅・極集合がある
const held = CALC_PAGES.flatMap((p) => p.rows.flat()).flatMap((k) => k.variants ?? [])
for (const v of ['h_{#?}\\left(\\theta\\right)', '\\operatorname{width}\\left(#?,\\theta\\right)', '\\operatorname{polar}\\left(#?\\right)']) check(`キー ${v}`, (held as unknown[]).includes(v), true)

// 3. ⚙ を出す行: 平面の集合・不等式の領域。曲線・数直線の集合・空間の領域・曲面には出さない
const row = (latex: string, kind: string, error?: string) => ({ latex, kind, error }) as unknown as Parameters<typeof hasFeature>[0]
const shown = (latex: string, kind: string, error?: string) => hasFeature(row(latex, kind, error), 'convexity')
const SET = 'A=\\left\\{\\left(x,y\\right)\\mid x^2+y^2\\le1\\right\\}'
check('出す行', [shown(SET, 'A の定義（不等式の領域）'), shown('x^2+y^2\\le1', '不等式の領域'), shown('\\operatorname{hull}\\left(P\\right)', '凸包（頂点 5 個）'), shown('A+B', '不等式の領域（2 本）'), shown(SET, 'A の定義'), shown('C=A\\cup B', 'C の定義'), shown('A=\\left[0,1\\right]\\times\\left[0,2\\right]', 'A の定義')], [true, true, true, true, true, true, true])
check('出さない行', [shown('y=x^2', 'y = f(x)'), shown('x^2+y^2=1', '陰関数の曲線'), shown('\\left\\{x\\mid0<x\\right\\}', '数直線の集合'), shown('x^2+y^2+z^2\\le1', '不等式の領域'), shown(SET, 'A の定義（不等式の領域）', '誤り'), shown('x\\in\\left[0,1\\right]', '不等式の領域（2D）'), shown('A=\\left\\{x\\mid0<x\\right\\}', 'A の定義'), shown('f\\left(x\\right)=x^2', 'f の定義（y = f(x)）'), shown('c=a+b', 'c の定義')], [false, false, false, false, false, false, false, false, false])

// 4. 小窓の線: 中心が原点で、上が正
const layer = (at: number, n: number) => ({ at, n }) as SceneLayer
const scene = { data: new Float32Array([-1, 0, 0, 0, 1, 0, NaN, NaN, NaN, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, -1, 0, 0]) } as SceneData
const pane = { half: 1, size: 100 }
check('線', linePath(scene, layer(0, 12), pane), 'M0.00 50.00L50.00 0.00M100.00 50.00')
check('扇', fanPath(scene, layer(12, 18), pane), 'M100.00 50.00L50.00 0.00L50.00 0.00L0.00 50.00Z')

// 5. サンプル: 使う文が変換でき、題に動かし方がある
for (const s of Object.values(SAMPLES).flat()) for (const it of s.items) latexToText(it.latex)
check('サンプルの数', Object.values(SAMPLES).flat().length, 3)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexConvexity: すべて成功')
