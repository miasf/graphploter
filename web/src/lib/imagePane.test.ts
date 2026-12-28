// 写した先の小窓（文書 25 の FV14b）: 行の見分け・範囲・文・頼みと答え。node --experimental-strip-types で流す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import {
  areaText, askChecks, askFigure, askGrid, askTurns, CHECK_NOTES, cursorText, dotScene, IMAGE_CHECK, IMAGE_CURVE, IMAGE_ON, IMAGE_REGION, imageRow, isCurveKind, isMapRow, isPointKind,
  isRegionKind, paneMoved, regionRow, sourceRect, turnsRow,
} from './imagePane.ts'
import { latexToText } from './latex.ts'
import { part, type SceneData } from './views/scene.ts'
import { SAMPLES } from './samples/views/imagePane.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const row = (latex: string, kind = '', more: object = {}) => ({ latex, kind, visible: true, ...more }) as unknown as PlotItem

// 1. 写像の行か
const maps: [string, string][] = [
  ['F(x,y)=(x^2-y^2,2xy)', 'F の定義（ベクトル場）'],
  [R`P\left(r,\theta\right)=\left(r\cos\theta,r\sin\theta\right)`, 'P の定義'],
  ['f(z)=z^2', 'f の定義（y = f(x)）'],
  [R`g\left(\zeta\right)=\frac{1}{\zeta}`, ''],
  [R`z\mapsto z^2`, '等角写像 w = z^2'],
  [R`\vec{x}\mapsto A\vec{x}`, '線形写像 x ↦ A x（2×2）'],
]
for (const [l, k] of maps) check(`写像 ${l}`, isMapRow(row(l, k)), true)
const others: [string, string][] = [
  ['f(x)=x^2', 'f の定義（y = f(x)）'],
  ['F(x,y)=x^2+y^2', 'F の定義（z = f(x, y)）'],
  [R`\vec{x}\mapsto A\vec{x}`, '線形写像 x ↦ A x（3×3）'],
  ['x^2+y^2=1', '陰関数の曲線'],
  ['(1,2)', '点'],
  ['a=1', 'パラメータ'],
]
for (const [l, k] of others) check(`写像でない ${l}`, isMapRow(row(l, k)), false)
check('誤りの行', isMapRow(row('f(z)=z^2', '', { error: '誤り' })), false)
check('描いた機能', isMapRow(row(R`(x,y)\mapsto(x+y,y)`, '写像', { scene: { feature: 'imagepane' } })), true)
const on = { view: { [IMAGE_ON]: true } }
const list = [row('f(z)=z', '', { view: {} }), row('g(z)=z', '', { ...on, visible: false }), row('h(z)=z', '', on), row('k(z)=z', '', on)]
check('小窓は 1 つ', imageRow(list)?.latex, 'h(z)=z')
check('入れていなければ無い', imageRow([row('f(z)=z')]), undefined)

// 2. 行の文
const text: [string, string][] = [
  [R`(x,y)\mapsto(x+y,x-y)`, '{mapping}((x,y),(x+y,x-y))'],
  [R`\left(u,v\right)\mapsto\left(uv,v\right)`, '{mapping}((u,v),(uv,v))'],
  [R`(r,\theta)\mapsto(r\cos\theta,r\sin\theta)`, '{mapping}((r,theta),(r cos theta ,r sin theta ))'],
  [R`(x,y)\mapsto(x,y)+(1,2)`, '{mapping}((x,y),(x,y)+(1,2))'],
  [R`F\colon(x,y)\mapsto(x+y,xy)`, 'F(x,y)=(x+y,xy)'],
  // 今までの線形写像の行は変わらない
  [R`(x,y)\mapsto A(x,y)`, '@linear(A)'],
  [R`(x,y)\mapsto\begin{pmatrix}1&-2\\0&1\end{pmatrix}(x,y)`, '@linear(⟦1,-2;0,1⟧)'],
]
for (const [l, want] of text) check(l, latexToText(l), want)

// 3. 範囲
const home = { xmin: -2, xmax: 2, ymin: -2, ymax: 2, zmin: -2, zmax: 2 }
check('設定の範囲', sourceRect(home, { x0: -4, x1: 4, y0: -2, y1: 2 }), [-2, 2, -2, 2])
check('拡大したら画面', sourceRect(home, { x0: 0, x1: 1, y0: 0, y1: 1 }), [0, 1, 0, 1])
check('ずっと引いたら画面', sourceRect(home, { x0: -40, x1: 40, y0: -20, y1: 20 }), [-40, 40, -20, 20])
check('3D', sourceRect(home, null), [-2, 2, -2, 2])
check('小窓の動き', [paneMoved(null, [0, 1, 0, 1]), paneMoved([0, 1, 0, 1], [0.2, 1.2, 0, 1]), paneMoved([0, 1, 0, 1], [0.7, 1.7, 0, 1]), paneMoved([0, 1, 0, 1], [0.4, 0.6, 0.4, 0.6])], [true, false, true, true])

// 4. 文・行の種類・数える曲線
check('カーソル', cursorText([1, 2], [-3, 4, 20, 4.4721, 4.4721]), '(1, 2) → (−3, 4)・面積 ×20・円の伸び 1 : 1')
check('裏返り', cursorText([0, 1], [0, 0, -2, 2, 1]), '(0, 1) → (0, 0)・面積 ×2（裏返る）・円の伸び 2 : 1')
check('つぶれ', cursorText([0, 0], [0, 0, 0, 0, 0]), '(0, 0) → (0, 0)・面積 ×0（つぶれる）')
check('値なし', cursorText([0, 0], null), '(0, 0) → 値がありません')
check('同じ倍率', [areaText('面積の倍率は −1〜−1（小窓'), areaText('面積の倍率は 0〜3（小窓'), areaText(undefined)], ['面積の倍率は −1（小窓', '面積の倍率は 0〜3（小窓', undefined])
check('点の行', ['点', 'P の定義（点）', '点 × 3', '媒介変数表示の曲線'].map(isPointKind), [true, true, true, false])
check('曲線の行', ['媒介変数表示の曲線', '陰関数の曲線', '不等式の領域（2D）', '点', 'y = f(x)'].map(isCurveKind), [true, true, true, false, false])
const curves = [{ latex: 'A' }, { latex: 'B' }]
check('数える曲線', [undefined, { [IMAGE_CURVE]: 'B' }, { [IMAGE_CURVE]: '無い' }, { [IMAGE_CURVE]: 'off' }].map((v) => turnsRow(curves, v)?.latex), ['A', 'B', 'A', undefined])
check('領域の行', ['不等式の領域（2D）', '像集合（近似）', 'D の定義（不等式の領域）', '有限集合（2 個: 1, 3）', '点', '陰関数の曲線'].map(isRegionKind), [true, true, true, false, false, false])
check('調べる領域', [undefined, { [IMAGE_REGION]: 'B' }, { [IMAGE_REGION]: '無い' }, { [IMAGE_REGION]: 'view' }].map((v) => regionRow(curves, v)?.latex), ['A', 'B', 'A', undefined])
check('検査の頼み', askChecks('checks', [-1, 1, -2, 2], [-3, 3, -3, 3], [0, 0.5], true, null), 'checks;-1,1,-2,2;-3,3,-3,3;0,0.5;1')
check('点の絵', Array.from(part(dotScene([[1, 2], [3, 4]]), dotScene([[1, 2], [3, 4]]).points[0])), [1, 2, 0, 3, 4, 0])

// 5. サンプルと、計算エンジンの答え（WASM が無ければ飛ばす）
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('imagePane: WASM が無いので、頼みは飛ばした')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const ask = (lines: string[], sliders: Record<string, number>, args: string): SceneData => {
    api.definitions(lines.join('\n'))
    api.view_settings('')
    const r = api.view_ask('imagepane', args, lines[0], Object.keys(sliders).join(','), new Float64Array(Object.values(sliders).flatMap((v) => [v, 0])))
    return { ...JSON.parse(r.head()), data: r.take_data() }
  }
  const pane = [-6, 6, -4.5, 4.5] as const
  // 式の欄で打った行のまま: z² で単位円 1 周は 2 周、1/z は −1 周
  const circle = latexToText(R`\left(\cos t,\sin t\right)`)
  const t = { t: ['0', '2pi'] as [string, string] }
  for (const [f, n] of [['z^2', '2'], [R`\frac{1}{z}`, '−1'], [R`\overline{z}`, '−1']])
    check(`f(z)=${f} の回った回数`, ask([latexToText(`f(z)=${f}`)], {}, askTurns([-2, 2, -2, 2], pane, [0, 0], t, circle)).notes[0].match(/回数 (\S+)（/)?.[1], n)
  // サンプル: スライダーの両端と途中で、格子・図形が全部描ける
  for (const [group, samples] of Object.entries(SAMPLES)) {
    for (const s of samples) {
      const slider = s.items.find((i) => i.param)!
      const { min, max } = slider.options!.slider as { min: number; max: number }
      const rest = s.items.filter((i) => !i.param).map((i) => ({ text: latexToText(i.latex), hidden: i.options?.visible === false }))
      check(`${group}: 画面に出す`, imageRow(s.items.map((i) => row(i.latex, '', { scene: { feature: i.options?.view?.[IMAGE_ON] ? 'imagepane' : '' }, view: i.options?.view })))?.latex, s.items[1].latex)
      const box = s.view!.xy ?? [-s.view!.half!, s.view!.half!, -s.view!.half!, s.view!.half!]
      for (const v of [min, (min + max) / 2, max]) {
        const at = { [slider.param!]: v }
        const lines = rest.map((r) => r.text)
        check(`${group}: 格子`, ask(lines, at, askGrid('grid', box, pane, 0.5, true, true)).lines.length > 0, true)
        // 像の検査: スライダーのどこでも、説明の行の数が同じ
        if (s.items[1].options?.view?.[IMAGE_CHECK]) {
          const source = rest.slice(1).find((r) => !r.hidden)!.text
          for (const bends of [false, true]) {
            const got = ask(lines, at, askChecks('checks', box, pane, [0.2, 0.2], bends, { ranges: t, source }))
            check(`${group}: 検査 ${v}`, [got.notes.length, got.notes.every((n) => n !== ''), got.fills.length > 0], [CHECK_NOTES, true, true])
          }
          ask(lines, at, askChecks('checksfrom', box, pane, [0.2, 0.2], false, { ranges: t, source }))
        }
        for (const r of rest.slice(1).filter((r) => !r.hidden)) {
          const got = ask(lines, at, askFigure(box, pane, t, r.text))
          check(`${group}: ${r.text}`, got.lines.length + got.points.length > 0 || r.text === '(0,1.5)', true)
        }
      }
    }
  }
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('imagePane: すべて成功')
