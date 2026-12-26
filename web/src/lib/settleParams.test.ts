// 値の決まる行を、元のスライダーと同じ瞬間の組にそろえる（settleParams.ts）。実行: npm test
import { consistentParams, downstream, outdated, settle, type DerivedRow, type Params } from './settleParams.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
type Row = DerivedRow & { f: (p: Record<string, number>) => number | null }
const row = (id: number, name: string, uses: string[], f: Row['f']): Row => ({ id, name, uses, f })
const v = (re: number) => ({ re, im: 0, complex: false })
const params = (o: Record<string, number>): Params => Object.fromEntries(Object.entries(o).map(([k, x]) => [k, v(x)]))
const run = (rows: Row[], changed: string[], p: Record<string, number>) => {
  const r = settle(rows, changed, params(p), (row, now) => row.f(Object.fromEntries(Object.entries(now).map(([k, x]) => [k, x.re]))))
  return [r.moved.map((m) => [m.row.name, m.value]), r.waiting.map((w) => w.name)]
}

const b = row(1, 'b', ['a'], (p) => 2 * p.a)
const c = row(2, 'c', ['b', 'a'], (p) => p.b - p.a)

// ---- 順番 ----
check('下の行が先に書いてあっても、上流から', downstream([c, b], ['a']).map((r) => r.name), ['b', 'c'])
check('関係のない行は入れない', downstream([b, row(3, 'd', ['e'], () => 0)], ['a']).map((r) => r.name), ['b'])
check('輪になった組は入れない', downstream([row(1, 'b', ['c', 'a'], () => 0), row(2, 'c', ['b'], () => 0)], ['a']), [])

// ---- 値 ----
check('c − a はいつも 0', run([c, b], ['a'], { a: 7, b: 2, c: 1 }), [[['b', 14], ['c', 7]], []])
check('変わらない値は知らせない', run([row(1, 'b', ['a'], () => 5)], ['a'], { a: 1, b: 5 }), [[], []])
check('計算できない行と、その下流は待つ', run([row(1, 'b', ['a'], () => null), c, row(4, 'd', ['a'], (p) => p.a + 1)], ['a'], { a: 7, b: 2, c: 1, d: 0 }), [[['d', 8]], ['b', 'c']])
check('有限でない値も待つ', run([row(1, 'b', ['a'], (p) => 1 / p.a)], ['a'], { a: 0, b: 1 }), [[], ['b']])

// ---- 返事待ちの行を使う図 ----
const basis = new Map([['b', params({ a: 1 })]])
check('b を使う図には、b を出したときの a', consistentParams(params({ a: 7, b: 2 }), ['a', 'b'], basis), params({ a: 1, b: 2 }))
check('b を使わない図には、今の a', consistentParams(params({ a: 7, b: 2 }), ['a'], basis), params({ a: 7, b: 2 }))
const two = new Map([['b', params({ a: 1 })], ['c', params({ b: 2, a: 1 })]])
check('間の行を通しても同じ', consistentParams(params({ a: 7, b: 9, c: 1 }), ['c', 'a'], two), params({ a: 1, b: 2, c: 1 }))
const apart = new Map([['b', params({ a: 1 })], ['c', params({ a: 3 })]])
check('並んだ 2 つの行の元の値が食い違うなら、そろう組は無い', consistentParams(params({ a: 7, b: 2, c: 1 }), ['b', 'c'], apart), null)
const newer = new Map([['b', params({ a: 5 })], ['c', params({ b: 2, a: 1 })]])
check('上流の返事が先に進んでも、c を出したときの b と a', consistentParams(params({ a: 7, b: 10, c: 1 }), ['c', 'a'], newer), params({ a: 1, b: 2, c: 1 }))
check('b と c の両方を使う図も、c を出したときの b と a', consistentParams(params({ a: 7, b: 10, c: 1 }), ['b', 'c'], newer), params({ a: 1, b: 2, c: 1 }))
check('ずれを見分ける', [outdated(params({ a: 1 }), params({ a: 7 }), ['a']), outdated(params({ a: 7, z: 1 }), params({ a: 7, z: 2 }), ['a'])], [true, false])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('settleParams: すべて成功')
