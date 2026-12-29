// 等式が 2 本以上の行・整数の条件の、影の 1 点の上の値（shadowSystem.ts）のテスト。実行: npm test -- shadowSystem
import { beyond, isSystem, solveRules, systemSpot, type Rule } from './shadowSystem.ts'
import { fiberParts, partsText, type Field } from './shadowWalk.ts'
import type { P3 } from './shadowSection.ts'

let failed = 0
const check = (name: string, got: unknown, want: unknown) => {
  const [a, b] = [JSON.stringify(got), JSON.stringify(want)]
  if (a !== b) {
    failed++
    console.error(`NG ${name}: ${a}（答えは ${b}）`)
  }
}
type F4 = (x: number, y: number, z: number, w: number) => number
const field = (g: F4): Field => (p, u, v, at) => at.map(([s, t]) => { const [x, y, z, w] = p.map((c, k) => c + s * u[k] + t * v[k]); return g(x, y, z, w) })
const rule = (op: Rule['op'], g: F4): Rule => ({ op, f: field(g) })
const [LO, HI] = [-5, 5]
/** p を押したときの文（1 画素 = 0.015、きりのよい刻み 0.05） */
const press = (rules: Rule[], p: P3, now: number | null = null, keep = false) => {
  const s = systemSpot(rules, p, now, LO, HI, 0.015, 0.05, keep)
  return s && { point: s.point, text: partsText(fiberParts({ ...s, beyond: beyond(rules, s.point, LO, HI) }, rules[0].op, 'w', 1, LO, HI)) }
}
const text = (rules: Rule[], p: P3, now: number | null = null) => press(rules, p, now)?.text ?? null

const unit = rule('=', (x, y, z) => x * x + y * y + z * z - 1)
const sum = rule('=', (x, y, z, w) => x + y + z - w)
const three = rule('=', (x, y, z, w) => x * x + y * y + z * z + w * w - 1)
const ball = rule('≤', (x, y, z) => x * x + y * y + z * z - 1)
const whole = rule('ℤ', (_x, _y, _z, w) => w)

check('どの行か', [isSystem([unit, sum]), isSystem([ball, whole]), isSystem([whole]), isSystem([unit, ball]), isSystem([ball, ball])], [true, true, true, false, false])

// w が片方の式から決まる。画素の粗さで外れた点を、球面のきりのよい点へ
check('球面と超平面', press([sum, unit], [0.604, 0.797, 0.003]), { point: [0.6, 0.8, 0], text: 'w = 7/5（1 点）' })
check('条件の順が逆', text([unit, sum], [0.604, 0.797, 0.003]), 'w = 7/5（1 点）')
const odd = press([sum, unit], [0.577, 0.578, 0.576])!
check('きりのよい点が無ければ、図形の上の点', [Math.abs(Math.hypot(...odd.point) - 1) < 1e-14, odd.text.startsWith('w = ') && odd.text.endsWith('（1 点）')], [true, true])
check('図形から離れた所は、断る', [text([sum, unit], [0.3, 0.1, 0]), text([sum, unit], [1.3, 0, 0])], [null, null])
// どちらの式も w の 1 次式でない
check('2 つの超球面の重なり', text([three, rule('=', (x, y, z, w) => (x - 1) ** 2 + y * y + z * z + w * w - 1)], [0.503, 0.001, 0]), 'w = −√3/2 √3/2（2 点）')
check('片方の解だけが、もう片方も満たす', text([rule('=', (x, _y, _z, w) => w * w - x), rule('=', (_x, y, _z, w) => w * w * w - y)], [1.004, 0.996, 0]), 'w = 1（1 点）')
check('両方満たす', text([rule('=', (x, _y, _z, w) => w * w - x), rule('=', (_x, y, _z, w) => w ** 4 - y)], [1.004, 0.996, 0]), 'w = −1 1（2 点）')
check('等式 3 本の線', text([sum, unit, rule('=', (_x, _y, z) => z)], [0.6, 0.804, 0.004]), 'w = 7/5（1 点）')
check('不等式も連ねる', [text([sum, unit, rule('≥', (_x, _y, _z, w) => w)], [0.6, 0.8, 0]), text([sum, unit, rule('≤', (_x, _y, _z, w) => w)], [0.6, 0.8, 0])], ['w = 7/5（1 点）', '−5 〜 5 の中には無い'])
check('w の無い等式 2 本', text([unit, rule('=', (_x, _y, z) => z)], [0.6, 0.801, 0]), 'w は調べた範囲 −5 〜 5 の全体')
// 決められない: w = sin の逆（解が無数にある）と、同じ値が続く式
check('候補が全部と言えない', text([rule('=', (_x, _y, _z, w) => Math.max(0, Math.abs(w) - 1)), rule('=', (x, _y, _z, w) => Math.min(0, w) - x)], [0, 0, 0]), null)

// 断面の点: 今の値のまま寄せる
check('断面の点', press([sum, unit], [0.603, 0.798, 0.001], 1.4), { point: [0.6, 0.8, 0], text: 'w = 7/5（1 点）' })
const cut = systemSpot([sum, unit], [0.7, 0.7123, -0.0801], 1.3, LO, HI, 0.015, 0.05)
check('断面の値から離れない', cut && Math.abs(cut.point.reduce((a, b) => a + b) - 1.3) < 1e-12, true)
check('保存した点は動かさない', press([sum, unit], [0.28, 0.96, 0], null, true), { point: [0.28, 0.96, 0], text: 'w = 31/25（1 点）'.replace('31/25', '1.24') })

// 整数の条件
const list = 'w = −5 −4 … 4 5（11 点。−5 〜 5 で調べた）'
check('球と整数', [text([ball, whole], [0.001, 0, 0]), text([ball, whole], [0.9, 0.7, 0])], [list, 'ここには重なっていない（空）'])
check('整数だけ', text([whole], [1.7, 0.3, 0]), list)
check('範囲のある整数', text([ball, whole, rule('≤', (_x, _y, _z, w) => w * w - 3)], [0, 0, 0]), 'w = −1 0 1（3 点）')
check('半分の整数', text([ball, rule('ℤ', (_x, _y, _z, w) => 2 * w), rule('≤', (_x, _y, _z, w) => w * w - 1)], [0, 0, 0]), 'w = −1 −1/2 0 1/2 1（5 点）')
check('点で決まる整数', text([rule('ℤ', (x, _y, _z, w) => x + w), rule('≤', (_x, _y, _z, w) => Math.abs(w) - 1)], [0.25, 0, 0]), 'w = −1/4 3/4（2 点）')
const third = rule('=', (x, _y, _z, w) => w - 3 * x)
check('w = 3x と整数', text([third, whole], [1 / 3 + 1e-3, 0.2, 0]), 'w = 1（1 点）')
check('w = 3x と整数、間の点', text([third, whole], [0.5, 0.2, 0]), null)
check('見える座標が整数', [text([ball, rule('ℤ', (x) => 3 * x)], [1 / 3 + 1e-3, 0.2, 0]), text([ball, rule('ℤ', (x) => 3 * x)], [0.5, 0.2, 0])], ['w は調べた範囲 −5 〜 5 の全体', null])
check('1 次式でない整数の条件は、断る', text([rule('ℤ', (_x, _y, _z, w) => w * w)], [0, 0, 0]), null)
check('1 本の直線の上', [solveRules([ball, whole], [0, 0, 0], 0.2, 0.8)?.none, solveRules([ball, whole], [0, 0, 0], 0.5, 1)?.points.length], ['range', 1])

// 範囲の外にも値があるか
const cube = rule('=', (x, _y, _z, w) => (x - w) ** 2 - 1)
check('範囲の外の値', [beyond([cube], [5, 0, 0], LO, HI), beyond([cube], [0, 0, 0], LO, HI), beyond([rule('=', (x, _y, _z, w) => Math.sin(w) - x)], [0, 0, 0], LO, HI)], [true, false, true])

if (failed > 0) throw new Error(`${failed} 件`)
console.log('ok')
