// 像の 1 点に来る元の点の ⚙（views/fibreRow.ts）: 出す行の見分けと、重みの読み書き
import { FIBRE_LATEX, FIBRE_WEIGHT, isFibreRow, isOn, putWeight, weightLatex } from './views/fibreRow.ts'
import { latexToText } from './latex.ts'

function check(got: unknown, want: unknown, name: string) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)} → expected ${JSON.stringify(want)}`)
}
type Row = Parameters<typeof isFibreRow>[0]
const row = (actions: unknown[], view?: Record<string, unknown>) => ({ scene: { actions }, view }) as unknown as Row
const offer = { label: '元の点を見る', set: ['fibre', 'true'] }

check(isFibreRow(row([offer])), true, 'ボタンの付いた行')
check(isFibreRow(row([])), false, 'ボタンの無い行')
check(isFibreRow(row([{ label: '乱数', set: ['seed', '3'] }])), false, 'ほかのボタン')
check(isFibreRow(row([], { fibre: 'true' })), true, 'もう入れてある行（誤りの間も）')
check(isFibreRow({ ...row([offer]), param: 'a' } as unknown as Row), false, 'スライダーの行')
// ボタンは文字、⚙ は真偽で入る
check([isOn({ fibre: true }), isOn({ fibre: 'true' }), isOn({ fibre: 'false' }), isOn(undefined)], [true, true, false, false], '入り切り')

const put = (l: string) => putWeight(l, (t) => latexToText(t).replace(/\s+/g, ''))
check(put('x'), { patch: { [FIBRE_WEIGHT]: 'x', [FIBRE_LATEX]: 'x' }, unread: false }, '重み x')
check(put(String.raw`\frac{x}{2}`).patch[FIBRE_WEIGHT], '((x)/(2))', '分数の重み')
check(put(' '), { patch: {}, unread: false }, '空の欄は、重みを消す')
check(put(String.raw`\frac{x}{`).unread, true, '打ちかけ')
check(weightLatex({ [FIBRE_WEIGHT]: '((x)/(2))', [FIBRE_LATEX]: String.raw`\frac{x}{2}` }), String.raw`\frac{x}{2}`, '欄に出す式')
console.log('OK 元の点の ⚙')
