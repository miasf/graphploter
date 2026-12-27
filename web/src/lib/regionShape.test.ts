// 表示範囲の形: 欄の文字 → 計算エンジンの条件の文
import { BOX_REGION, regionEnds, regionLatex, regionRow, regionText, savedRegion, withShape } from './regionShape.ts'

let failures = 0
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) === JSON.stringify(expected)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(actual)}\n    期待: ${JSON.stringify(expected)}`)
}

check('直方体は条件なし', regionText(BOX_REGION), { text: '' })
const ball = withShape(BOX_REGION, 'ball', 10)
check('初めの大きさは、範囲に収まる', [ball.radius, ball.tube], ['6', '2'])
check('球', regionText(ball).text, 'x^(2)+y^(2)+z^(2)<=6^(2)')
check('4 次元の球', regionText(ball, 4).text, 'x^(2)+y^(2)+z^(2)+w^(2)<=6^(2)')
check('円柱', regionText({ ...ball, shape: 'cylinder', center: ['1', '-a', '5'] }).text, '(x-1)^(2)+(y-(-a))^(2)<=6^(2)')
check('トーラス', regionText({ ...ball, shape: 'torus', radius: '3', tube: 'a' }).text, '( sqrt(x^(2)+y^(2))-3)^(2)+z^(2)<=a^(2)')
check('選び直しても、書いた欄は残る', withShape({ ...ball, radius: 'a+1' }, 'torus', 10).radius, 'a+1')
check('式で書く: 前の形の式から始める', withShape(ball, 'formula', 10).formula, regionLatex(ball))
const formula = (f: string) => regionText({ ...ball, shape: 'formula', formula: f })
check('不等式', formula('x^2+y^2\\le4').text, 'x^(2)+y^(2)<=4')
check('かつ', formula('x>0\\land y>0').problem, undefined)
check('等号だけ', formula('x^2+y^2=4'), { text: '', problem: '等号だけの式には、内側がありません', inside: 'x^2+y^2\\le 4', outside: 'x^2+y^2\\ge 4' })
check('値だけ', formula('x^2').text, '')
check('半径が空', regionText({ ...ball, radius: ' ' }).problem, '半径を書いてください')
check('トーラスの箱', regionEnds({ ...ball, shape: 'torus', radius: '3', tube: '1', center: ['1', '0', '0'] }), { 0: ['-3.08', '5.08'], 1: ['-4.08', '4.08'], 2: ['-1.02', '1.02'] })
check('スライダーの箱', regionEnds({ ...ball, radius: 'a' })[2], ['0-1.02\\left(a\\right)', '0+1.02\\left(a\\right)'])
check('円柱は高さを決めない', Object.keys(regionEnds({ ...ball, shape: 'cylinder' })), ['0', '1'])
check('保存して開く', savedRegion(JSON.parse(JSON.stringify(ball))), ball)
for (const bad of [null, 3, {}, { ...ball, shape: 'cube' }, { ...ball, center: ['0'] }, { ...ball, formula: 5 }]) check('壊れた保存データ', savedRegion(bad), BOX_REGION)

for (const [latex, want] of [['x^2+y^2\\le4', true], ['x^2+y^2+z^2=4', true], ['z=x^2', false], ['f\\left(x\\right)=x^2', false], ['a=2', false], ['x\\in A', false], ['a<3', false], ['xy>1', true]] as const) check(`行 ${latex}`, regionRow(latex), want)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('regionShape: すべて成功')
