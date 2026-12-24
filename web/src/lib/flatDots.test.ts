// 2D の点の印（平らな円。文書 15 の PI1）の、形のデータの並びのテスト
import { DENSE_DOTS, DOT_PX, FINE_DOTS, POI_COLOR, RING_PX, dotAttributes, dotScaleFor, pointDotPx, type FlatDot } from './flatDots.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function near(actual: ArrayLike<number>, expected: number[], tol = 1e-6) {
  check(actual.length, expected.length)
  for (let i = 0; i < expected.length; i++) {
    if (!(Math.abs(actual[i] - expected[i]) <= tol)) throw new Error(`[${i}] ${actual[i]} → expected ${expected[i]}`)
  }
}

// 大きさ（D20）: 注目する点 9 px・乗った点と押した点 12 px・押した印 12 px・白丸 11 px・点の行 8 px（太さの倍率 1）。縁 2 px
check(DOT_PX, { poi: 9, active: 12, pick: 12, hole: 11, point: 8, cloud: 3.5, fine: 1.5 })
check(RING_PX, 2)
check(POI_COLOR, 0x8a8f98)

// 灰色の注目する点 3 個（2 つ目が乗った点）・押した印（行の色の ●）・○
const line = 0x2b6cb0
const dots: FlatDot[] = [
  { p: [-1, 2, 0], px: DOT_PX.poi, filled: true, color: POI_COLOR, ring: POI_COLOR },
  { p: [0, 0, 0], px: DOT_PX.active, filled: true, color: POI_COLOR, ring: POI_COLOR },
  { p: [1, -2, 0], px: DOT_PX.poi, filled: true, color: POI_COLOR, ring: POI_COLOR },
  { p: [0.5, 0.25, 0], px: DOT_PX.pick, filled: true, color: line, ring: line },
  { p: [0, 1, 0], px: DOT_PX.hole, filled: false, color: line, ring: 0x000000 },
]
const a = dotAttributes(dots)
near(a.position, [-1, 2, 0, 0, 0, 0, 1, -2, 0, 0.5, 0.25, 0, 0, 1, 0])
near(a.size, [9, 12, 9, 12, 11])
near(a.filled, [1, 1, 1, 1, 0])
const g = [0x8a / 255, 0x8f / 255, 0x98 / 255]
const b = [0x2b / 255, 0x6c / 255, 0xb0 / 255]
near(a.color, [...g, ...g, ...g, ...b, ...b])
near(a.ring, [...g, ...g, ...g, ...b, 0, 0, 0])

// 点の行の直径: 8 px × 太さの倍率。点が 1,000 個以上の行（点の集まり）は 3.5 px × 倍率（計画との違い。0 章）
check(pointDotPx(1, 1), 8)
check(pointDotPx(999, 1.5), 12)
// 線を太くした式でも点は 1.25 倍まで（太さ 6〜9 で 16〜24 px になっていた。2026-12-18）
check(dotScaleFor(3), 1)
check(dotScaleFor(1), 0.7)
check(pointDotPx(1, dotScaleFor(9)), 10)
check(dotScaleFor(9), 1.25)
check(pointDotPx(DENSE_DOTS, 1), 3.5)
check(pointDotPx(8000, 2), 7)
// 数万個の点（分岐図）は、模様が見えるよう小さく
check(pointDotPx(FINE_DOTS - 1, 1), 3.5)
check(pointDotPx(FINE_DOTS, 1), 1.5)
const many: FlatDot[] = Array.from({ length: 1000 }, (_, i) => ({ p: [(i + 1) / 100, Math.sin((i + 1) / 100), 0], px: pointDotPx(1000, 1), filled: true, color: 0xff0000, ring: 0xff0000 }))
const m = dotAttributes(many)
check(m.size.length, 1000)
check(new Set(m.size).size, 1)
near([m.size[0]], [3.5])
near([m.color[0], m.color[1], m.color[2]], [1, 0, 0])
near([m.position[3 * 999], m.position[3 * 999 + 1]], [10, Math.sin(10)])

// 空でもよい
check(dotAttributes([]).size.length, 0)

console.log('flatDots.test.ts: 通った')
