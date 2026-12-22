// 対数の軸（文書 25 の FV23b）の座標・範囲・目盛り
import { fromLog, logDomain, logLines, logTicks, positiveRange, powerText, realView, roundReal, savedLog, toLog, LINEAR } from './logAxes.ts'
import { domainWithView, viewText } from './view2dSave.ts'
import { fieldText, valuesFor } from './dragPoints.ts'

let n = 0
function check(what: string, actual: unknown, expected: unknown) {
  n++
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${what}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

// 点の往復。0 以下は対数の軸に無い
check('点', toLog([100, 5], [true, false]), [2, 5])
check('0 以下', toLog([0, -5], [true, false]).map(Number.isNaN), [true, false])
check('戻す', fromLog([-2, 3], [true, true]), [0.01, 1000])
check('10 のべきはちょうど', fromLog([Math.log10(1000), 0], [true, false]), [1000, 0])
check('画面 V', realView([-2, 3, -1, 1], [true, false]), [0.01, 1000, -1, 1])
// 後ろに付いた数（画素の大きさ）は変えない
check('枠', realView([0, 1, 0, 2, 800, 600], [true, true]), [1, 10, 1, 100, 800, 600])

// 範囲
check('正の範囲はそのまま', positiveRange(0.5, 20), [0.5, 20])
check('既定の箱', positiveRange(-10, 10), [0.01, 1000])
check('0 から', positiveRange(0, 100), [0.01, 100])
check('全部が負', positiveRange(-5, -1), [0.01, 1000])
const box = { xmin: 0.01, xmax: 1000, ymin: -4, ymax: 4, zmin: -6, zmax: 6 }
check('箱', logDomain(box, [true, false]), { ...box, xmin: -2, xmax: 3 })
check('ふつうの軸の箱は同じ物', logDomain(box, LINEAR) === box, true)
check('今の画面を表示範囲に', domainWithView(box, { x0: -1, x1: 2.5, y0: -2, y1: 2 }, 2, [true, false]), { ...box, xmin: 0.1, xmax: 316.2, ymin: -2, ymax: 2 })
check('今の画面の文', viewText({ x0: -1, x1: 2.5, y0: -2, y1: 2 }, 'x', 'y', [true, false]), '0.1 ≤ x ≤ 316.2、−2.000 ≤ y ≤ 2.000')
check('丸め', roundReal(123456), 123500)

// 保存
check('保存', savedLog([true, false]), [true, false])
for (const bad of [undefined, null, 1, [true], [1, 0], 'xy', [true, false, true]]) check('読めない保存', savedLog(bad), [false, false])

// 数の文字
check('べき', [-5, -4, -1, 0, 1, 4, 5, 12].map((k) => powerText(k)), ['10⁻⁵', '0.0001', '0.1', '1', '10', '10000', '10⁵', '10¹²'])
check('2 と 5', [powerText(-2, 2), powerText(0, 5), powerText(6, 5)], ['0.02', '5', '5×10⁶'])

// 5 桁を 1000 画素で: 桁ごとに数、間に 2〜9
const five = logTicks(-2, 3, 1000)!
const lines = logLines(-2, 3, five)
check('桁ごと', lines.major, [-2, -1, 0, 1, 2, 3])
check('細い線', lines.minorLines.length, 40)
check('数', lines.labels.filter((l) => Number.isInteger(l.at)).map((l) => l.text), ['0.01', '0.1', '1', '10', '100', '1000'])
check('細い線の所', lines.minorLines.filter((v) => v > 0 && v < 1), [2, 3, 4, 5, 6, 7, 8, 9].map(Math.log10))
// 狭い画面（390 画素）でも数が重ならない
for (const px of [300, 390, 800, 1500]) {
  for (const wide of [0.2, 0.7, 0.99, 1, 1.5, 3, 5, 12, 60]) {
    const t = logTicks(-1.3, -1.3 + wide, px)!
    const ls = logLines(-1.3, -1.3 + wide, t).labels.map((l) => l.at).sort((a, b) => a - b)
    const gap = Math.min(...ls.slice(1).map((v, i) => ((v - ls[i]) / wide) * px))
    check(`数が 1 つはある ${px} ${wide}`, ls.length >= 1, true)
    check(`間隔 ${px} ${wide} ${gap}`, ls.length < 2 || gap >= 28, true)
  }
}
// 広い範囲は桁を飛ばし、間の桁は細い線
const far = logTicks(-20, 20, 800)!
check('飛ばす', far.every > 1 && far.minor === 'decades', true)
check('飛ばした数', logLines(-20, 20, far).major.every((k) => k % far.every === 0), true)
// 1 桁より狭い: ふつうの 1・2・5 の数を対数の所に（2〜5 を 800 画素）
const near = logTicks(Math.log10(2), Math.log10(5), 800)!
const close = logLines(Math.log10(2), Math.log10(5), near)
check('狭い', [near.every, near.step], [0, 0.5])
check('狭い範囲の数', close.labels.map((l) => l.text), ['2', '2.5', '3', '3.5', '4', '4.5', '5'])
check('狭い範囲の所', close.major.map((v) => Number((10 ** v).toFixed(9))), [2, 2.5, 3, 3.5, 4, 4.5, 5])
check('空の範囲', [logTicks(1, 1, 800), logTicks(0, 1, 0)], [null, null])

// つかんだ点の欄: 刻みは成分ごと（0.02 の所を動かしても 0 にならない）
check('欄の刻み', fieldText(0.021234, 0.02), '0.02123')
check('成分ごとの刻み', valuesFor({ kind: 'field', at: [0, 0, 0], fields: ['t0', 'init:0', null] }, [0.021234, 512.3456, 0], {}, 1, [0.02, 500]), { t0: 0.02123, 'init:0': 512.3 })

console.log(`logAxes.ts: ${n} 件すべて成功`)
