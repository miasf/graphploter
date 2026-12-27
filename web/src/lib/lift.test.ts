import { isGraphSurface, liftBase, liftScale, heightRange, fitRange } from './lift.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

// 完了の条件（文書 12 の IV3）: 持ち上げの基準の高さ（D8）
for (const k of ['z = f(x, y)', 'z = f(x, y)（色はガウス曲率 K: 青 −0.1 〜 白 0 〜 赤 0.1）', 'z = f(x, y)（測地線が端で止まりました）', 'z = f(x, y)（色は平均曲率 H: H ≈ 0（95 % の点で |H| ≤ 3.1 × 10⁻⁷））']) check(isGraphSurface(k), true)
for (const k of [undefined, '陰関数', 'z = f(x, y)（回したもの）', 'z = f(x, y) のリーマン面']) check(isGraphSurface(k), false)
check(liftBase(-5, 5), 0)
check(liftBase(2, 8), 2)
check(liftBase(-8, -2), -2)
check(liftBase(0, 3), 0)

// 拡大に使う値: 0 は 10⁻³ で止める（法線が 0 にならないように）、無し・NaN は 1、範囲の外は収める
check(liftScale(0), 1e-3)
check(liftScale(0.25), 0.25)
check(liftScale(undefined), 1)
check(liftScale(NaN), 1)
check(liftScale(2), 1)
check(liftScale(-1), 1e-3)

// 高さの色の範囲（D7）: 縦の表示範囲に入る高さだけの最小〜最大（3 つずつの 3 つ目が高さ）
const pts = [0, 0, -1.5, 1, 0, 0.5, 2, 0, 40, 3, 0, -9, 4, 0, NaN]
check(heightRange(pts, -5, 5), [-1.5, 0.5])
// 発散型は 0 を真ん中に ±最大
check(heightRange(pts, -5, 5, true), [-1.5, 1.5])
// 入る値が無い・1 点だけなら null（縦の表示範囲を使う）
check(heightRange(pts, 100, 200), null)
check(heightRange([0, 0, 2], -5, 5), null)
check(heightRange([0, 0, 0], -5, 5, true), null)
// stride・offset を変えて読む（2D の塗り分けの格子の値も 3 つ目）
check(heightRange([1, 2, 3, 4], -10, 10, false, 1, 0), [1, 4])

// 2D の塗り分け: 描いた値の範囲。飛び抜けた値は抑え、値の無い所は数えない
check(fitRange([1, 2, NaN, 0.5, Infinity], 1, 0), [0.5, 2])
check(fitRange([3, 3, 3], 1, 0), null)
check(fitRange([], 1, 0), null)
const pole = Array.from({ length: 1001 }, (_, k) => (k === 500 ? 1e6 : k / 1000))
const fitted = fitRange(pole, 1, 0)!
check(fitted[0] === 0 && fitted[1] > 1 && fitted[1] < 6, true)
// ほとんどの所が 0 の細い帯は、0〜1 のまま
check(fitRange(Array.from({ length: 1000 }, (_, k) => (k === 7 ? 1 : 0)), 1, 0), [0, 1])

console.log('lift.test.ts: ok')
