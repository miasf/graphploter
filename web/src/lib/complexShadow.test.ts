import { drawFigures, shadeStarts, readable, isWhole, onScreen, readShadow, shadeText, shadeAxes, shadowWords, type Figures, type ShadowSet } from './complexShadow.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
  }
}
const outside: ShadowSet = { state: 'formula', parts: [{ kind: 'outside', dim: 2, text: 'x^(2)+y^(2)>=4', words: '円の外側' }], words: '円の外側' }
const whole: ShadowSet = { state: 'formula', parts: [{ kind: 'whole', dim: 2, text: '0<=0', words: '全体' }] }
check('1 つの条件', shadeText(outside), 'x^(2)+y^(2)>=4')
check('2 つの条件', shadeText({ state: 'formula', parts: [{ kind: 'region', dim: 2, text: 'x>0', words: '' }, { kind: 'region', dim: 2, text: 'y>0', words: '' }] }), '(x>0)∨(y>0)')
check('全体・点だけ・式なしは塗らない', [whole, { state: 'points only' }, { state: 'pointwise' }].map((s) => shadeText(s as ShadowSet)), [null, null, null])
check('全体', [isWhole(whole), isWhole(outside), shadowWords(whole, 're')], [true, false, '全体（どの実部の上にも解がある）'])

const r = Math.sqrt(3.5)
const circle: Figures = { state: 'found', parts: [{ kind: 'circle', dim: 1, center: [0, 0, 0], radius: r, axes: [{ direction: [0, 1, 0], semi: r, real: true }, { direction: [0, 0, 1], semi: r, real: true }], words: '円' }] }
const drawn = drawFigures(circle, 10)
check('円は 1 本の閉じた線', [drawn.lines.length, drawn.partial], [1, false])
check('円の点は p に垂直で、半径どおり', drawn.lines[0].every((q) => q[0] === 0 && Math.abs(Math.hypot(...q) - r) < 1e-12), true)
check('点', drawFigures({ state: 'found', parts: [{ kind: 'point', dim: 0, count: 2, points: [[0, -2], [0, 2]], words: '' }] }, 10).dots, [[0, -2], [0, 2]])
const line = drawFigures({ state: 'found', parts: [{ kind: 'line', dim: 1, count: 1, points: [[5, 1]], directions: [[1, 0]], words: '' }] }, 3).lines
check('直線は原点に近い所から両側へ', line, [[[-3, 1], [3, 1]]])
const h = drawFigures({ state: 'found', parts: [{ kind: 'hyperbola', dim: 1, center: [0, 0], axes: [{ direction: [1, 0], semi: 1, real: false }, { direction: [0, 1], semi: 2, real: true }], words: '' }] }, 5).lines
check('双曲線は 2 本、式どおり', [h.length, h.flat().every(([x, y]) => Math.abs((y / 2) ** 2 - x * x - 1) < 1e-9)], [2, true])
check('絵にできない図形は文だけ', drawFigures({ state: 'found', parts: [{ kind: 'variety', dim: null, words: '', samples: [[1, 2]] }] }, 5), { lines: [], dots: [[1, 2]], partial: true })
check('空', drawFigures({ state: 'empty' }, 5), { lines: [], dots: [], partial: false })
check('画面の軸', [shadeAxes(['x', 'y']), shadeAxes(['y', 'z']), shadeAxes(['u', 'v'])], [[0, 1], [1, 2], null])
check('画面の点', onScreen([3, 4], [1, 2], [7, 0, 0]), [7, 3, 4])
check('初めの点', shadeStarts(3, 10).slice(0, 3), [[4, 2, 1], [4, -2, 1], [1, 0.5, 0.3]])
check('初めの点（1 文字）', shadeStarts(1, 10).slice(0, 2), [[4], [-4]])
check('読む文', readable('x^2+x y<=1∧x y>0'), 'x²+x y ≤ 1 かつ x y > 0')
check('保存', [readShadow({ side: 're', at: [1, 2] }), readShadow({ side: 'x', at: [1] }), readShadow({ side: 'im', at: [NaN] }), readShadow(null)], [{ side: 're', at: [1, 2] }, undefined, undefined, undefined])
if (failed) throw new Error(`${failed} 件`)
console.log('complexShadow: OK')
