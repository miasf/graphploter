// 複素数の行の、枝を続けた値と逆像（complexBranch.ts）のテスト。実行: npm test -- complexBranch
import {
  apart, branchLines, circlePoint, Follower, moveProbe, preimageText, readoutTail, restartTrail, savedTrail, sheetsText, snapTarget, solutionText, spotName, stopText,
  trailPoints, turnsAround, turnsText, type Followed, type Preimage, type Spot, type Trail,
} from './complexBranch.ts'
import { newComplexRow, savedComplexRow, type ComplexRow, type Point } from './complexRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// 1. 道の作り方（幅 10: 0.125 より動いたら足す）
{
  const row = newComplexRow()
  moveProbe(row, [1, 0], 10)
  check('初めて置いた', row.trail, { points: [[1, 0]], near: 0.02 })
  moveProbe(row, [1.05, 0], 10)
  check('少し動かしただけでは足さない', [row.trail!.points, trailPoints(row)], [[[1, 0]], [[1, 0], [1.05, 0]]])
  moveProbe(row, [1.5, 0], 10)
  moveProbe(row, [1.5, 0.05], 10)
  check('離れたら足し、終わりは今の点', trailPoints(row), [[1, 0], [1.5, 0], [1.5, 0.05]])
  moveProbe(row, [-3, 1], 10)
  check('大きく跳んでも、動かした道は続く', trailPoints(row), [[1, 0], [1.5, 0], [-3, 1]])
  moveProbe(row, [-3, 1.001], 1)
  check('拡大したら、近さは小さい方', row.trail!.near, 0.002)
  moveProbe(row, [2, 2], 10, { jump: true })
  check('別の所に置いたら、そこから', row.trail, { points: [[2, 2]], near: 0.02 })
  moveProbe(row, [2.001, 2], 10, { every: true })
  check('▶ の小さい円は、短くても足す', row.trail!.points.length, 2)
  restartTrail(row)
  check('主値に戻すと、今の点から', trailPoints(row), [[2.001, 2]])
  check('点が無ければ道も無い', trailPoints(newComplexRow()), [])
  const old: ComplexRow = { ...newComplexRow(), probe: [1, 1] }
  moveProbe(old, [3, 1], 10)
  check('前に保存した、道の無い点からも続く', trailPoints(old), [[1, 1], [3, 1]])
}

// 2. 回った回数。▶ の 1 周はちょうど戻る
const loop = (o: Point, from: Point, turns: number, n = 40) => Array.from({ length: Math.round(Math.abs(turns) * n) + 1 }, (_, k) => circlePoint(o, from, (Math.sign(turns) * k) / n, 10))
check('1 周の終わりは、始めの点そのもの', [circlePoint([0, 0], [1.3, 0.7], 1, 10), circlePoint([0, 0], [1.3, 0.7], 0, 10)], [[1.3, 0.7], [1.3, 0.7]])
check('半周', circlePoint([1, 0], [2, 0], 0.5, 10), [0, 0])
check('左回り・右回り', [loop([0, 0], [1, 0], 1), loop([0, 0], [1, 0], -2), loop([5, 0], [6, 0], 1)].map((p) => Math.round(turnsAround(p, [0, 0]) * 1e6) / 1e6 + 0), [1, -2, 0])
check('文: 囲んだ点だけ', turnsText(loop([1, 0], [2, 0], 1), [[-1, 0], [1, 0]]), '1 のまわりを左回りに 1 周')
check('文: 両方・右回り 2 周', turnsText(loop([0, 0], [2, 0], -2), [[-1, 0], [1, 0]]), '−1 のまわりを右回りに 2 周、1 のまわりを右回りに 2 周')
check('文: 1 周に足りない', turnsText(loop([0, 0], [1, 0], 0.9), [[0, 0]]), 'まだ 1 周していません')
check('文: 分かれ目が分からないときは言わない', turnsText(loop([0, 0], [1, 0], 1), []), '')

// 3. 枝の文
const sqrt: Spot = { kind: 'root', p: 1, q: 2 }
check('場所の名前', [sqrt, { kind: 'root', p: 1, q: 3 }, { kind: 'root', p: 2, q: 3 }, { kind: 'ln' }, { kind: 'asin' }, { kind: 'power' }].map((s) => spotName(s)), ['√', '1/3 乗', '2/3 乗', 'ln', 'arcsin', '累乗'])
const sheet = (s: Spot, k: number, j = 0) => sheetsText({ spots: [s], sheets: [[k, j]] })
check('√ の枚数は 2 で戻る', [0, 1, 2, -1].map((k) => sheet(sqrt, k)), ['√: 2 枚のうち 1 枚目（主値）', '√: 2 枚のうち 2 枚目', '√: 2 枚のうち 1 枚目（主値）', '√: 2 枚のうち 2 枚目'])
check('ln', [0, 1, -1, 3].map((k) => sheet({ kind: 'ln' }, k)), ['ln: 主値の枝', 'ln: 主値 + 2πi の枝', 'ln: 主値 − 2πi の枝', 'ln: 主値 + 6πi の枝'])
// arcsin の枝: j = 1 は π − P + 2πk
check('arcsin', [[0, 1], [-1, 1], [1, 0], [1, 1]].map(([k, j]) => sheet({ kind: 'asin' }, k, j)), ['arcsin: π − 主値 の枝', 'arcsin: −π − 主値 の枝', 'arcsin: 主値 + 2π の枝', 'arcsin: 3π − 主値 の枝'])
check('arccos・arctan', [sheet({ kind: 'acos' }, 0, 1), sheet({ kind: 'acos' }, -1, 1), sheet({ kind: 'atan' }, 1), sheet({ kind: 'atan' }, -2)], ['arccos: −主値 の枝', 'arccos: −主値 − 2π の枝', 'arctan: 主値 + π の枝', 'arctan: 主値 − 2π の枝'])

// 4. 値の文: 続けた値と主値のどちらかを、いつも書く
const f = (o: Partial<Followed>): Followed => ({ spots: [sqrt], sheets: [[0, 0]], values: [], value: [1, 0], main: [1, 0], stop: null, ...o })
const src = { name: 'g', variable: 'w' }
const path = loop([0, 0], [1, 0], 1)
check('同じ値', branchLines(src, f({}), [[1, 0]], [[0, 0]]), {
  going: '続けた値: g(w) = 1', main: '主値: g(w) = 1（続けた値と同じ）', note: 'まだ 1 周していません', sheet: '√: 2 枚のうち 1 枚目（主値）',
  short: { going: '続けた値: 1', main: '主値: 1', note: 'まだ 1 周していません' },
})
check('1 周', branchLines({ variable: 'zeta' }, f({ value: [-1, 0], sheets: [[1, 0]] }), path, [[0, 0]]), {
  going: '続けた値: f(ζ) = −1', main: '主値: f(ζ) = 1（続けた値と違います）', note: '0 のまわりを左回りに 1 周', sheet: '√: 2 枚のうち 2 枚目',
  short: { going: '続けた値: −1', main: '主値: 1', note: '0 のまわりを左回りに 1 周' },
})
const stop = { why: 'branch' as const, spot: 0, value: [0, 0] as Point, at: [0, 0] as Point }
check('止まった', branchLines(src, f({ value: null, stop }), path, [[0, 0]]), {
  going: '続けた値: ありません', main: '主値: g(w) = 1', note: '√ の中が 0 になる点 0 の上か、すぐ近くを通ったので、続けられません', sheet: '［枝を主値に戻す］で、今の点から始めます',
  short: { going: '続けた値: ありません', main: '主値: 1', note: '0 の近くを通ったので、続けられません' },
})
check('∞ の側', stopText(f({ spots: [{ kind: 'ln' }] }), { ...stop, value: null, at: [2, 0] }), 'ln の中が限りなく大きくなる点 2 の上か、すぐ近くを通ったので、続けられません')
check('飛ぶ所', stopText(f({}), { ...stop, why: 'broken', at: [-1, 0] }), '−1 で √ の中の値が飛ぶ（または無い）ので、続けられません')
check('追えない関数', branchLines(src, f({ none: 'W' }), path, []).note, 'Wは、枝を続けて追えません。出しているのは主値です')
check('行の文に足す分', [f({}), f({ value: [-1, 0] }), f({ value: null, stop }), f({ spots: [], value: null }), null].map(readoutTail), ['', '（主値。続けた値は −1）', '（主値。続けた値は、ありません）', '', ''])
check('主値と違うか', [apart({ value: [1, 1e-14], main: [1, 0] }), apart({ value: [1, 1e-3], main: [1, 0] }), apart({ value: null, main: null }), apart({ value: [1, 0], main: null })], [false, true, false, true])

// 5. 道の途中までの答えを覚える: 計算エンジンの代わりに、√ を 0 のまわりの角で続ける
{
  let asked = 0
  const engine = (args: string) => {
    asked++
    const [, , s, p] = args.split(';')
    const n = p.split(',').map(Number)
    const pts = Array.from({ length: n.length / 2 }, (_, k): Point => [n[2 * k], n[2 * k + 1]])
    let k = s ? Number(s.split(',')[0]) : 0
    const at = (z: Point, k: number): Point => {
      const [r, t] = [Math.sqrt(Math.hypot(...z)), Math.atan2(z[1], z[0]) / 2 + Math.PI * k]
      return [r * Math.cos(t), r * Math.sin(t)]
    }
    const path = [at(pts[0], k)]
    for (let i = 1; i < pts.length; i++) {
      const [a, b] = [pts[i - 1], pts[i]].map((z) => Math.atan2(z[1], z[0]))
      k += Math.round((a + 2 * Math.PI * turnsAround([pts[i - 1], pts[i]], [0, 0]) - b) / (2 * Math.PI))
      path.push(at(pts[i], k))
    }
    return { spots: [sqrt], path, sheets: [[k, 0]], main: at(pts[pts.length - 1], 0), stop: null }
  }
  const row = newComplexRow()
  const step = new Follower()
  let last: Followed | null = null
  const round = (v: Point | null | undefined) => v && v.map((t) => Math.round(t * 1e6) / 1e6 + 0)
  for (const [k, p] of [...loop([0, 0], [1, 0], 1), ...loop([0, 0], [1, 0], 1).slice(1)].entries()) {
    moveProbe(row, p, 10)
    last = step.run('a', row, engine)
    const all = new Follower().run('a', row, engine)
    check(`少しずつ追っても、まとめて追っても同じ（${k}）`, [round(last!.value), last!.sheets, last!.values.length], [round(all!.value), all!.sheets, trailPoints(row).length])
    if (k === 40) check('1 周で符号が変わる', [round(last!.value), round(last!.main)], [[-1, 0], [1, 0]])
  }
  check('2 周で戻る', [round(last!.value), apart(last!)], [[1, 0], false])
  asked = 0
  step.run('a', row, engine)
  check('動いていなければ、頼むのは今の点だけ', asked, 1)
  step.run('b', row, engine)
  check('式・スライダーが変われば、始めから', step.run('b', row, engine)!.values.length, trailPoints(row).length)
  restartTrail(row)
  check('主値に戻す', step.run('b', row, engine)!.sheets, [[0, 0]])
  check('一価の行か', [step.single, (() => { const s = new Follower(); s.run('a', row, (a) => ({ ...engine(a), spots: [], sheets: [] })); return s.single })(), new Follower().single], [false, true, false])
  check('準備待ち', new Follower().run('a', row, () => null), null)
  check('止まった後は、動かしても値を出さない', (() => {
    const r = newComplexRow()
    const s = new Follower()
    const cut = (args: string) => ({ ...engine(args), path: args.split(';')[3].split(',').filter((_, k) => k % 2).map((_, k) => (k ? null : [1, 0])), stop })
    moveProbe(r, [1, 0], 10)
    s.run('a', r, engine)
    moveProbe(r, [-1, 0], 10)
    s.run('a', r, cut)
    moveProbe(r, [-1, 2], 10)
    const got = s.run('a', r, engine)!
    return [got.value, got.stop !== null]
  })(), [null, true])
}

// 6. 逆像の文
const pre = (o: Partial<Preimage>): Preimage => ({ state: 'all', roots: [], ...o })
const z = { variable: 'z' }
check('3 点', preimageText(z, [1, 0], pre({ roots: [[1, 0, 1, 0], [-0.5, 0.866, 1, 0], [-0.5, -0.866, 1, 0]] })), { head: 'f(z) = 1 となる z: 3 点', note: '見えている範囲の全部（個数は確かめ済み）' })
check('3 重', preimageText(src, [0, 0], pre({ roots: [[0, 0, 3, 0]] })).head, 'g(w) = 0 となる w: 1 点（重複度込みで 3）')
check('無い', preimageText(z, [0, 0], pre({})), { head: 'f(z) = 0 となる z: 無い', note: '見えている範囲で（個数は確かめ済み）' })
check('縁の上', preimageText(z, [0, 0], pre({ roots: [[5, 0, 1, 1]] })).note, '見えている範囲の全部（縁の上も入れて、個数は確かめ済み）')
for (const why of ['holomorphic', 'essential', 'values', 'mismatch'] as const) check(`全部と言わない（${why}）`, /全部かは確かめられません$/.test(preimageText(z, [0, 0], pre({ state: 'some', why, roots: [[1, 0, 0, 0]] })).note), true)
check('見つからないだけ', preimageText(z, [0, 0], pre({ state: 'some', why: 'values' })).head, 'f(z) = 0 となる z: 見つかりません')
check('曲線・全部・多い', (['curve', 'everywhere', 'many'] as const).map((state) => preimageText(z, [1, 0], pre({ state, count: 6000 })).head), ['f(z) = 1 となる z: 点の一覧にできません', 'f(z) = 1 となる z: どの点でも', 'f(z) = 1 となる z: 6000 個（重複度込み）'])
check('解の文', ([[0, 1, 1, 0], [0, 0, 3, 0], [5, 0, 2, 1], [1, 1, 0, 0]] as const).map((r) => solutionText([...r])), ['i', '0（3 重）', '5（2 重・縁の上）', '1+i'])
check('0・軸に合わせる', [snapTarget([0.02, -0.03], 0.05), snapTarget([1, 0.03], 0.05), snapTarget([1, 0.3], 0.05)], [[0, 0], [1, 0], [1, 0.3]])

// 7. 保存
const trail: Trail = { points: [[1, 0], [0, 1]], near: 0.02 }
const back = (o: object) => savedComplexRow(JSON.parse(JSON.stringify({ ...newComplexRow(), ...o })))!
check('保存して開き直す', [back({ probe: [0, 2], trail, target: [0, 1] }).trail, back({ probe: [0, 2], trail, target: [0, 1] }).target], [trail, [0, 1]])
check('点が無ければ道も無い', back({ trail }).trail, undefined)
check('前の保存には無い', ['trail' in back({ probe: [1, 1] }), 'target' in back({})], [false, false])
check('壊れた道は使わない', [savedTrail({ points: [[1, 0], [null, 1]] }), savedTrail({ points: [] }), savedTrail(3), savedTrail({ points: [[1, 0]], near: 'x' })], [undefined, undefined, undefined, { points: [[1, 0]], near: 0 }])

if (failures > 0) throw new Error(`complexBranch: ${failures} 件の失敗`)
console.log('complexBranch: すべて成功')
