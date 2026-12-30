// 複素数の零点の集合を実部と虚部に分けて見る、見せ方の並び・軸の入れ替え・窓の名前（views/zerosRow.ts）
import { tubeRow, ZERO_VIEWS, axesText, savedAxes, windowName, withZeros, zeroAxes, zeroView, zerosOf, zerosPatch, type ZeroView } from './views/zerosRow.ts'
import { patchView, savedViewSettings, viewRequest } from './views/settings.ts'
import { hasFeature } from './views/features.ts'
import type { PlotItem } from './types.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)} → expected ${JSON.stringify(want)}`)
}

const knobs = [{ key: 'cz', name: '', value: 2 }, { key: 'czl', name: 'z,w', value: 3 }]
const row = (view?: Record<string, string>) => ({ latex: 'z^2+w^2=1', scene: { feature: 'complex_zeros', knobs }, view }) as unknown as PlotItem
const base = { name: 'Im w の見せ方', value: 'slice', choices: [{ id: 'slice', label: '断面', title: '' }, { id: 'stack', label: '通過範囲', title: '' }] }

check('読む', zerosOf(row()), { count: 2, names: ['z', 'w'], limit: 3 })
check('印の無い行', zerosOf({ latex: 'x=1' } as unknown as PlotItem), null)
check('⚙ を出す', [hasFeature(row(), 'complex_zeros'), hasFeature({ latex: 'x=1' } as PlotItem, 'complex_zeros')], [true, false])

// 今ある並びの後ろに、いつも同じ数だけ足す（押しても並びが変わらない）
const plain = withZeros(base, row())!
check('並び', plain.choices.map((c) => c.label), ['断面', '通過範囲', ...ZERO_VIEWS.map((v) => v.label)])
check('選んでいないとき', plain.value, 'slice')
const cut = withZeros(base, row({ cz: 'cut' }))!
check('選んだとき', [cut.value, cut.choices.length], ['zeros:cut', plain.choices.length])
check('id が重ならない', new Set(plain.choices.map((c) => c.id)).size, plain.choices.length)
check('ほかの行の並びは変えない', withZeros(base, { latex: 'x=1' } as unknown as PlotItem), base)

// 押したときの書き換え
check('自分のボタン', zerosPatch('zeros:far', undefined), { patch: { cz: 'far' }, own: true })
check('今ある見せ方に戻す', zerosPatch('stack', { cz: 'far' }), { patch: { cz: undefined }, own: false })
check('関係の無いボタン', zerosPatch('stack', undefined), null)
check('知らない見せ方', [zeroView({ cz: 'other' }), zeroView({ cz: 'im' })], [null, 'im'])

// 軸: 要る座標が出ていれば変えない。出ていなければ、同じ文字のもう片方と入れ替える
const axes = (v: ZeroView, n: number, a: [number, number, number], flat = false) => zeroAxes(v, n, a, flat)
check('実部は出ている', axes('re', 2, [0, 1, 2]), [0, 1, 2])
check('虚部の射影は Im w を出す', axes('im', 2, [0, 1, 2]), [0, 1, 3])
check('接ベクトル・局所座標は、見ている軸のまま', [axes('way', 2, [1, 3, 0]), axes('solve', 2, [0, 1, 2])], [[1, 3, 0], [0, 1, 2]])
check('既約な成分・法線・接錐も、見ている軸のまま', (['parts', 'normal', 'cone'] as const).map((v) => axes(v, 2, [1, 3, 0])), [[1, 3, 0], [1, 3, 0], [1, 3, 0]])
check('2D は横と縦に', [axes('size', 2, [0, 1, 2], true), axes('im', 2, [0, 1, 2], true)], [[0, 2, 1], [3, 1, 2]])
check('文字 3 つ', [axes('cut', 3, [0, 1, 2]), axes('im', 3, [0, 1, 2])], [[0, 4, 2], [5, 1, 3]])
for (const v of ['re', 'im', 'size', 'far'] as const)
  for (const a of [[0, 1, 2], [1, 3, 0], [2, 3, 1]] as [number, number, number][])
    for (const flat of [false, true]) check(`軸は 3 つとも別: ${v} ${a}`, new Set(axes(v, 2, a, flat)).size, 3)

check('覚えた軸', [savedAxes(axesText([0, 1, 3]), 4), savedAxes('0,1,5', 4), savedAxes('0,0,1', 4), savedAxes(undefined, 4), savedAxes('0,,1', 4)], [[0, 1, 3], null, null, null, null])
// 保存に残り、計算エンジンには軸の覚えを送らない
const view = patchView(undefined, { cz: 're', czl: 2.5, 'panel.czaxes': '0,1,2' })
check('保存', savedViewSettings(JSON.parse(JSON.stringify(view))), view)
check('送る文', viewRequest(view, []), 'cz=re\nczl=2.5')

check('窓の名前', [0, 1, 2].map((k) => windowName(['z', 'w'], k)), ['[1 : w/z : 1/z]', '[z/w : 1 : 1/w]', '[z : w : 1]'])

// |F| = ε と書いた集合の行: 初めから［管］。［断面］で今までの図に戻し、もう一度［管］を押せる
const tubeKnobs = (kind: number, view?: Record<string, string>) => ({ latex: 'x', scene: { feature: 'complex_zeros', knobs: [...knobs, { key: 'czo', name: '', value: kind }] }, view }) as unknown as PlotItem
check('管の行', [tubeRow(row()), tubeRow(tubeKnobs(1)), tubeRow(tubeKnobs(2))], [0, 1, 2])
check('管が初めの図', withZeros(base, tubeKnobs(1))!.value, 'zeros:tube')
check('断面に戻した後', withZeros(base, tubeKnobs(1, { cz: 'plain' }))!.value, 'slice')
check('断面を押す', zerosPatch('slice', undefined, 1), { patch: { cz: 'plain' }, own: false })
check('もう断面なら何もしない', zerosPatch('slice', { cz: 'plain' }, 1), null)
check('≤ の行は管だけを足す', withZeros(base, tubeKnobs(2))!.choices.map((c) => c.id), ['slice', 'stack', 'zeros:tube'])
