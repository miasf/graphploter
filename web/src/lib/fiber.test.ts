// 1 本の直線の上の解（fiber.ts）のテスト。実行: npm test -- fiber
import { simplest, solveFiber, type Fiber, type Op } from './fiber.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const num = (v: number) => String(+v.toPrecision(9) || 0)
/** {点}・区間（[ ] は含む、( ) は含まない、| は範囲で切れただけ）・?未確定・×除いた所 */
function say(f: Fiber): string {
  const left = (e: Fiber['spans'][0]['from']) => (e.cut ? '|' : e.closed === null ? '?' : e.closed ? '[' : '(') + num(e.t)
  const right = (e: Fiber['spans'][0]['from']) => num(e.t) + (e.cut ? '|' : e.closed === null ? '?' : e.closed ? ']' : ')')
  return [
    ...(f.points.length > 0 ? [`{${f.points.map((p) => num(p.t)).join(', ')}}`] : []),
    ...f.spans.map((s) => `${left(s.from)}, ${right(s.to)}`),
    ...f.unsure.map(([a, b]) => `?${num((a + b) / 2)}`),
    ...f.breaks.filter((b) => b.kind === 'pole').map((b) => `×${num(b.t)}`),
  ].join(' ') || '空'
}
const OPS: Op[] = ['=', '<', '≤', '>', '≥']
const solve = (g: (t: number) => number, op: Op, lo = -2, hi = 2) => solveFiber((ts) => ts.map(g), lo, hi, op)
const table = (g: (t: number) => number, lo = -2, hi = 2) => OPS.map((op) => say(solve(g, op, lo, hi)))

// 6 つの基本の形 × 関係 5 種（手計算）。= < ≤ > ≥ の順
const CASES: [string, (t: number) => number, string[]][] = [
  ['4t² − 1', (t) => 4 * t * t - 1, ['{-0.5, 0.5}', '(-0.5, 0.5)', '[-0.5, 0.5]', '|-2, -0.5) (0.5, 2|', '|-2, -0.5] [0.5, 2|']],
  ['−3t²', (t) => -3 * t * t, ['{0}', '|-2, 0) (0, 2|', '|-2, 2|', '空', '{0}']],
  ['5t²', (t) => 5 * t * t, ['{0}', '空', '{0}', '|-2, 0) (0, 2|', '|-2, 2|']],
  ['(t − 0.02)(t − 0.03)', (t) => (t - 0.02) * (t - 0.03), ['{0.02, 0.03}', '(0.02, 0.03)', '[0.02, 0.03]', '|-2, 0.02) (0.03, 2|', '|-2, 0.02] [0.03, 2|']],
  ['(t − 0.03)² + 10⁻¹¹', (t) => (t - 0.03) ** 2 + 1e-11, ['空', '空', '空', '|-2, 2|', '|-2, 2|']],
  ['1/(t − 0.03)', (t) => 1 / (t - 0.03), ['×0.03', '|-2, 0.03) ×0.03', '|-2, 0.03) ×0.03', '(0.03, 2| ×0.03', '(0.03, 2| ×0.03']],
]
for (const [name, g, want] of CASES) {
  check(name, table(g), want)
  // 式を何倍しても（負なら関係が裏返る）、同じ答え
  for (const k of [1e6, 1e-6, 1e-15]) check(`${name} × ${k}`, table((t) => k * g(t)), want)
  check(`${name} × −1`, table((t) => -g(t)), [0, 3, 4, 1, 2].map((i) => want[i]))
  // 探す幅を変えても、同じ点の数・区間の数・端
  for (const [lo, hi] of [[-1, 3], [-37, 53], [-1000, 900], [-0.7, 0.9]]) check(`${name} を ${lo} 〜 ${hi} で`, table(g, lo, hi), want.map((w) => w.replace('|-2', `|${lo}`).replace('2|', `${hi}|`)))
}

// 近い根。幅との比では決めない
for (const d of [1e-3, 1e-5, 1e-7]) check(`間が ${d} の 2 根`, [solve((t) => (t - 0.3) * (t - 0.3 - d), '=').points.length, solve((t) => (t - 0.3) * (t - 0.3 - d), '<').spans.length], [2, 1])
// 丸めの大きさ（式の項 0.1 ほど × 2⁻⁵²）より浅い谷は、2 根か重根かを決められないので 1 つ。項が小さいと分かっていれば 2 つ
check('間が 10⁻⁹ の 2 根', [undefined, () => 1e-9].map((terms) => solveFiber((ts) => ts.map((t) => (t - 0.3) * (t - 0.3 - 1e-9)), -2, 2, '=', terms).points.map((p) => p.order)), [[2], [1, 1]])
check('間が 10⁻⁶ の 2 根の位置', solve((t) => (t - 0.3) * (t - 0.300001), '=').points.map((p) => Math.abs(p.t - 0.3) < 1e-14 || Math.abs(p.t - 0.300001) < 1e-14), [true, true])
check('3 根が近い', say(solve((t) => (t - 0.1) * (t - 0.101) * (t - 0.102), '≤')), '|-2, 0.1] [0.101, 0.102]')
check('重根と、小さい正の最小値', [1e-6, 1e-10, 1e-14, 0, -1e-14, -1e-10].map((e) => solve((t) => (t - 0.7) ** 2 + e, '=').points.length), [0, 0, 0, 1, 2, 2])
check('展開した重根', [say(solve((t) => t * t - 1.4 * t + 0.49, '=')), say(solve((t) => t * t - 1.4 * t + 0.4901, '='))], ['{0.7}', '空'])
check('球の縁（定数との引き算の丸め）', [0.36 + 0.64, 0.1 ** 2 + 0.7 ** 2 + 0.5].map((s) => solveFiber((ts) => ts.map((t) => s + t * t - 1), -5, 5, '=', () => 2).points.map((p) => [+p.t.toFixed(6), p.order])), [[[0, 2]], [[0, 2]]])
check('大きな数の引き算の丸め（重根と、それより大きい隙間）', [0, 1e-9].map((e) => solve((t) => 1000.3 + (t - 0.3) ** 2 - 1000.3 + e, '=').points.map((p) => [+p.t.toFixed(5), p.order])), [[[0.3, 2]], []])
check('3 重・4 重の根', [solve((t) => (t - 0.4) ** 3, '=').points.map((p) => [+p.t.toFixed(4), p.order]), say(solve((t) => (t - 0.4) ** 3, '<')), solve((t) => (t - 0.4) ** 4, '=').points.map((p) => [+p.t.toFixed(3), p.order]), say(solve((t) => (t - 0.4) ** 4 + 1e-8, '='))], [[[0.4, 3]], '|-2, 0.4)', [[0.4, 4]], '空'])
check('端の上の根', [say(solve((t) => t * t - 4, '=')), say(solve((t) => t * t - 4, '<')), say(solve((t) => (t - 2) ** 2, '≤'))], ['{-2, 2}', '(-2, 2)', '{2}'])

// 多項式でない式
check('三角関数', say(solve((t) => Math.sin(3 * t), '=')), `{${[-Math.PI / 3, 0, Math.PI / 3].map(num).join(', ')}}`)
check('接する三角関数', [say(solve((t) => Math.cos(t - 0.3) - 1, '=')), say(solve((t) => Math.cos(t - 0.3) - 1.000001, '='))], ['{0.3}', '空'])
check('細かく揺れる', solve((t) => Math.sin(100 * t + 0.1), '=').points.length, 127)
check('尖り: |t − 0.3| − c', [0.1, 0, -1e-9].map((c) => solve((t) => Math.abs(t - 0.3) + c, '=').points.length), [0, 1, 2])
check('尖り ≤ と <', [say(solve((t) => Math.abs(t), '≤')), say(solve((t) => Math.abs(t), '<')), say(solve((t) => Math.abs(t) - 1, '<'))], ['{0}', '空', '(-1, 1)'])
check('極 2 つ', table((t) => 1 / (t * t - 1)), ['×-1 ×1', '(-1, 1) ×-1 ×1', '(-1, 1) ×-1 ×1', '|-2, -1) (1, 2| ×-1 ×1', '|-2, -1) (1, 2| ×-1 ×1'])
check('符号の変わらない極', [say(solve((t) => 1 / t ** 2, '>')), say(solve((t) => 1 / t ** 2 - 1, '='))], ['|-2, 0) (0, 2| ×0', '{-1, 1} ×0'])
check('対数: 値の無い所', [say(solve((t) => Math.log(t), '=')), say(solve((t) => Math.log(t), '<')), say(solve((t) => Math.log(t), '≥'))], ['{1} ×0', '(0, 1) ×0', '[1, 2| ×0'])
check('平方根: 値のある範囲の端', [say(solve((t) => Math.sqrt(1 - t * t) - 2, '<')), say(solve((t) => Math.sqrt(1 - t * t), '=')), say(solve((t) => Math.sqrt(1 - t * t), '>'))], ['[-1, 1]', '{-1, 1}', '(-1, 1)'])
check('飛び', [say(solve((t) => Math.floor(t), '=')), say(solve((t) => Math.floor(t) - 0.5, '=')), say(solve((t) => Math.floor(t) - 0.5, '<'))], ['[0, 1)', '空', '|-2, 1)'])
check('いつも 0', [say(solve(() => 0, '=')), say(solve(() => 0, '<')), say(solve(() => 0, '≥'))], ['|-2, 2|', '空', '|-2, 2|'])
// 範囲の端ちょうどの根: 端の値は 0 でなく、t の丸めが傾きで広がった 10⁻¹⁵ ほど。範囲を少し広げても同じ数
for (const k of [1, 2, 4]) {
  const g = (t: number) => Math.sin(k * Math.PI * t)
  check(`sin ${k}πt の根の数`, [2, 2.000001, 2.1].map((h) => solve(g, '=', -h, h).points.length), [4 * k + 1, 4 * k + 1, 4 * k + 1])
  check(`sin ${k}πt の両端の根`, [0, -1].map((i) => num(solve(g, '=').points.at(i)!.t)), ['-2', '2'])
  // 根が端のすぐ外にあるときは、端を根にしない
  check(`sin ${k}π(t − 10⁻¹²) の根の数`, solve((t) => g(t - 1e-12), '=').points.length, 4 * k)
}
// 0 が続く所の端: 含むかまで決まる。端のすぐ隣を少しずつ削って手数を使い切らない
for (const c of [1 / 2, 1 / 3]) {
  const g = (t: number) => Math.max(0, Math.abs(t) - c)
  const e = num(c)
  for (const h of [2, 2.000001, 2.1, 2.125]) {
    let used = 0
    const f = solveFiber((ts) => ((used += ts.length), ts.map(g)), -h, h, '=')
    check(`max(0, |t| − ${e}) = 0（幅 ${h}）`, [say(f), used < 20000], [`[-${e}, ${e}]`, true])
  }
  check(`max(0, |t| − ${e}) の不等式`, OPS.slice(1).map((op) => say(solve(g, op))), ['空', `[-${e}, ${e}]`, `|-2, -${e}) (${e}, 2|`, '|-2, 2|'])
  // 台地が 0 から浮いていれば、根は無い
  check(`max(0, |t| − ${e}) + 10⁻⁹ = 0`, say(solve((t) => g(t) + 1e-9, '=')), '空')
}
check('片側だけの台地', say(solve((t) => Math.max(0, t - 0.3), '=')), '|-2, 0.3]')
check('決められない所は未確定', solve((t) => Math.sin(1 / t), '=').unsure.length > 0, true)
// 無いときの言い分け
check('どこにも無い・範囲に無い・見つからない', [solve((t) => t * t + 1, '=').none, solve((t) => t - 7, '=').none, solve((t) => Math.exp(t) + 0.1, '=').none, solve((t) => t, '=').none], ['nowhere', 'range', 'unseen', null])
check('一番きりのよい数', [simplest(0.33, 0.34), simplest(-0.61, -0.59), simplest(-1, 2), simplest(0.9999, 1.0001), simplest(3, 3)], [1 / 3, -3 / 5, 0, 1, 3])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('fiber: すべて成功')
