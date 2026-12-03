import { bounceStep, cycle, cycleDomain, flatRequestSpace, planeName, planeOf, planeRange, playStep, positionOf, positionsOf, uncycle, FLAT_PLAY_SECONDS, type FlatPlane } from './flatSlice.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}

// 古い保存データ・壊れた値は xy 平面・位置 0
check(planeOf({}), 2)
check(planeOf({ flatPlane: 5 }), 2)
check(planeOf({ flatPlane: '0' }), 2)
check(planeOf({ flatPlane: 0 }), 0)
check(positionsOf({}), [0, 0, 0])
check(positionsOf({ flatPos: [1, 'a', NaN] }), [1, 0, 0])
check(positionsOf({ flatPos: null }), [0, 0, 0])
check(positionOf({ flatPlane: 1, flatPos: [1, 2, 3] }), 2)
check(positionOf({ flatPos: [1, 2, 3] }), 3)

// 巡回（2.4）: 0 は（奥, 縦, 横）、1 は（縦, 横, 奥）、2 はそのまま。uncycle で戻る
check(cycle([0, 1, 2], 2), [0, 1, 2])
check(cycle([0, 1, 2], 0), [1, 2, 0])
check(cycle([0, 1, 2], 1), [2, 0, 1])
for (const p of [0, 1, 2] as FlatPlane[]) check(uncycle(cycle(['a', 'b', 'c'], p), p), ['a', 'b', 'c'])
// 4 次元で軸を入れ替えていても、その番号のまま巡回する（space.axes は書き換えない）
check(cycle([3, 1, 0], 0), [1, 0, 3])

// 表示範囲: 座標ごとの範囲は座標に付いたまま（z ∈ [−6, 6] は、yz 平面にしても z の範囲）
const d = { xmin: -1, xmax: 1, ymin: -2, ymax: 2, zmin: -6, zmax: 6 }
check(cycleDomain(d, 2), d)
check(cycleDomain(d, 0), { xmin: -2, xmax: 2, ymin: -6, ymax: 6, zmin: -1, zmax: 1 })
check(cycleDomain(d, 1), { xmin: -6, xmax: 6, ymin: -1, ymax: 1, zmin: -2, zmax: 2 })
check(planeRange(d, 2), [-6, 6])
check(planeRange(d, 0), [-1, 1])
check(planeRange(d, 1), [-2, 2])

// 依頼の 1 か所: 3D・既定（xy・位置 0）は今と同じ。投影は位置を渡さない
check(flatRequestSpace([0, 1, 2], d, { flatPlane: 0, flatPos: [1, 2, 3] }, false, true), { axes: [0, 1, 2], domain: d, pos: 0 })
check(flatRequestSpace([0, 1, 2], d, {}, true, true), { axes: [0, 1, 2], domain: d, pos: 0 })
check(flatRequestSpace([0, 1, 2], d, { flatPlane: 0, flatPos: [0.5, 0, 0] }, true, true), { axes: [1, 2, 0], domain: cycleDomain(d, 0), pos: 0.5 })
check(flatRequestSpace([0, 1, 2], d, { flatPlane: 0, flatPos: [0.5, 0, 0] }, true, false).pos, 0)

// 平面のボタンの名前（今の軸の名前で）
check(['xy', 'yz', 'zx'], [planeName(['x', 'y', 'z'], 2), planeName(['x', 'y', 'z'], 0), planeName(['x', 'y', 'z'], 1)])
check(planeName(['w', 'y', 'x'], 2), 'wy')

// 往復（D14）: 60 コマ/秒で 1 往復（8 秒）。端で跳ばない（変化はいつも 1 コマぶん以下）、両端に届き、最後は元の所の近くに戻る
{
  const [min, max] = [-5, 5]
  const dt = 1 / 60
  let pos = 0
  let dir = 1
  let hi = -Infinity
  let lo = Infinity
  const step = playStep(min, max, dt, 1)
  ok(Math.abs(step - 10 / FLAT_PLAY_SECONDS / 60) < 1e-12, 'step')
  for (let k = 0; k < 8 * 60; k++) {
    const r = bounceStep(pos, dir, min, max, step)
    ok(Math.abs(r.pos - pos) <= step + 1e-12, `${k}: ${pos} → ${r.pos} が 1 コマぶんを超えた`)
    ok(r.pos >= min && r.pos <= max, `${k}: 範囲の外 ${r.pos}`)
    pos = r.pos
    dir = r.dir
    hi = Math.max(hi, pos)
    lo = Math.min(lo, pos)
  }
  ok(hi > max - step && lo < min + step, `両端に届かない ${lo} ${hi}`)
  ok(Math.abs(pos) < 2 * step, `1 往復で元に戻らない ${pos}`)
}
// 端のちょうど手前: 反転して、越えた分だけ戻る
check(bounceStep(4.9, 1, -5, 5, 0.25), { pos: 4.85, dir: -1 })
check(bounceStep(-4.9, -1, -5, 5, 0.25), { pos: -4.85, dir: 1 })
// 範囲の外（書き込んだ値）からは、範囲の方へ（跳ばない）
check(bounceStep(8, 1, -5, 5, 0.5), { pos: 7.5, dir: -1 })
check(bounceStep(-8, -1, -5, 5, 0.5), { pos: -7.5, dir: 1 })
// 範囲が無い・数でない
check(bounceStep(1, 1, 2, 2, 0.1), { pos: 1, dir: 1 })
check(bounceStep(NaN, 1, -1, 1, 0.1), { pos: -1, dir: 1 })

console.log('flatSlice.test.ts: ok')
