// 条件を連ねた行の解の共通部分（shadowConditions.ts）のテスト。実行: npm test -- shadowConditions
import { solveFiber, type Op } from './fiber.ts'
import { conditionsOf, meet } from './shadowConditions.ts'
import { fiberParts, partsText } from './shadowWalk.ts'

let failed = 0
const check = (name: string, got: unknown, want: unknown) => {
  const [a, b] = [JSON.stringify(got), JSON.stringify(want)]
  if (a !== b) {
    failed++
    console.error(`NG ${name}: ${a}（答えは ${b}）`)
  }
}

const show = (s: string) => conditionsOf(s)?.map((c) => `${c.left} ${c.op} ${c.right}`) ?? null
check('カンマ', show('x^(2)+w^(2)<=1, x>0'), ['x^(2)+w^(2) ≤ 1', 'x > 0'])
check('かつ', show('x=1∧w>=0'), ['x = 1', 'w ≥ 0'])
check('続いた不等号', show('0<=x+w<1'), ['0 ≤ x+w', 'x+w < 1'])
check('1 本', show('w^(2)=1'), ['w^(2) = 1'])
check('括弧の中のカンマ', show('max(x,w)<1'), ['max(x,w) < 1'])
check('整数の条件', show('x^(2)+w^(2)<=1, w∈ℤ'), ['x^(2)+w^(2) ≤ 1', 'w ℤ '])
check('整数だけ・式の整数', [show('w∈ℤ'), show('2w+x∈ℤ∧x=1')], [['w ℤ '], ['2w+x ℤ ', 'x = 1']])
check('ほかの所属・整数でない条件は読まない', ['w∈ℚ', 'x>0,w∈A', 'w∉ℤ', 'x,w∈ℤ', '0<w∈ℤ', 'w∈ℤ^(2)'].map(show), Array(6).fill(null))
check('または', show('x>0∨w>0'), null)
check('関係の無い組', show('x>0, w'), null)
check('片側が無い', show('x>, w>0'), null)

/** 条件の並び [式, 関係] の、lo〜hi での解の共通部分の文 */
const over = (list: [(t: number) => number, Op][], lo = -2, hi = 2) => {
  const fiber = list.map(([f, op]) => solveFiber((ts) => ts.map(f), lo, hi, op)).reduce(meet)
  return partsText(fiberParts({ point: [0, 0, 0], rim: false, fiber }, '≤', 'w', 1, lo, hi))
}
const ball = (c: number) => (t: number) => t * t - c
check('球と、上の半分', over([[ball(1), '≤'], [(t) => -t, '<']]), over([[(t) => Math.max(t * t - 1, -t), '≤']]).replace('0 ≤ w', '0 < w').replace('2 つの', '').replace('端を含む', '含まない端もある'))
check('開いた端は、どちらかが開いていれば開く', over([[ball(1), '≤'], [ball(1), '<']]), over([[ball(1), '<']]))
check('触れるだけの点', over([[(t) => t - 1, '≤'], [(t) => 1 - t, '≤']]), 'w = 1（1 点）')
check('触れるが、片方が開いている', over([[(t) => t - 1, '≤'], [(t) => 1 - t, '<']]).includes('w ='), false)
check('離れている', over([[(t) => t - 0.5, '≤'], [(t) => 1 - t, '≤']]), '−2 〜 2 の中には無い')
check('等式と不等式', over([[ball(1), '='], [(t) => -t, '<']]), 'w = 1（1 点）')
check('等式の点が、開いた端の上', over([[ball(1), '='], [(t) => t - 1, '<']]), 'w = −1（1 点）')
check('等式の点が、閉じた端の上', over([[ball(1), '='], [(t) => t - 1, '≤']]), 'w = −1 1（2 点）')
check('見える座標だけの条件が成り立つ', over([[ball(1), '='], [() => -1, '<']]), 'w = −1 1（2 点）')
check('見える座標だけの条件が成り立たない', over([[ball(1), '='], [() => 1, '<']]).startsWith('ここには重なっていない'), true)
check('2 つに分かれる', over([[ball(1), '≤'], [(t) => 0.25 - t * t, '<']]).includes('2 つの区間'), true)
check('無限大の所で切れる', over([[(t) => 1 / t, '<'], [ball(1), '≤']]).includes('w < 0'), true)

// 無作為な 2 次式の組: 点ごとに条件を確かめた答えと、食い違わない
let seed = 7
const random = () => ((seed = (seed * 48271) % 2147483647) / 2147483647)
let bad = 0
for (let n = 0; n < 1500; n++) {
  const ops: Op[] = ['≤', '<', '≥', '>', '=']
  const list = Array.from({ length: 2 + (n % 2) }, (_, j): [(t: number) => number, Op] => {
    const [p, q, r] = [0, 0, 0].map(() => Math.round(random() * 8 - 4) / 2)
    return [(t) => p * t * t + q * t + r, ops[Math.floor(random() * (j === 0 ? 5 : 4))]]
  })
  const fiber = list.map(([f, op]) => solveFiber((ts) => ts.map(f), -2, 2, op)).reduce(meet)
  const holds = (t: number) => list.every(([f, op]) => { const y = f(t); return op === '=' ? y === 0 : op === '<' ? y < 0 : op === '≤' ? y <= 0 : op === '>' ? y > 0 : y >= 0 })
  for (let k = 0; k <= 64; k++) {
    const t = -2 + k / 16
    if (fiber.unsure.some(([a, b]) => t >= a - 1e-9 && t <= b + 1e-9)) continue
    // 端の誤差の中なら、端を含むかで決まる
    const ends = fiber.spans.flatMap((s) => [s.from, s.to]).filter((e) => Math.abs(e.t - t) <= e.err + 1e-15)
    if (ends.some((e) => e.closed === null)) continue
    const said = fiber.points.some((p) => Math.abs(p.t - t) <= p.err + 1e-15) || (ends.length > 0 ? ends.some((e) => e.closed || e.cut) : fiber.spans.some((s) => t > s.from.t && t < s.to.t))
    if (said !== holds(t)) {
      bad++
      if (bad < 4) console.error(`NG 無作為 ${n}: t = ${t}, 札 ${said}, 本当 ${holds(t)}`, JSON.stringify(fiber))
    }
  }
}
check('無作為な組の食い違い', bad, 0)

if (failed > 0) throw new Error(`${failed} 件`)
console.log('ok')
