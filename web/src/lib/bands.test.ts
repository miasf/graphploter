import { bandStep, bandValue, bandEdges, bandT } from './bands.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function near(actual: number, expected: number) {
  if (!(Math.abs(actual - expected) < 1e-12)) throw new Error(`${actual} → expected ${expected}`)
}

// 完了の条件（文書 12 の IV2）: きりの良い段の幅
check(bandStep(-5, 5, 8), 1)
check(bandStep(0, 1.25, 8), 0.2)
check(bandStep(-1.25, 1.25, 8), 0.25)
check(bandStep(0, 300, 8), 50)
// 段の真ん中の値（0 は境なので、0 は 0〜0.25 の段の真ん中に入る）
near(bandValue(0.3, 0.25), 0.375)
near(bandValue(-0.3, 0.25), -0.375)
near(bandValue(0, 0.25), 0.125)
// 境の一覧: 0 を含む 11 個
const edges = bandEdges(-1.25, 1.25, 0.25)
check(edges.length, 11)
check(edges.includes(0), true)
check(edges, [-1.25, -1, -0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75, 1, 1.25])

// そのほか: 小さい・大きい範囲、空の範囲、なめらか（0）
check(bandStep(-0.01, 0.01, 8), 0.0025)
check(bandStep(0, 1e6, 8), 100000)
check(bandStep(1, 1, 8), 0)
// ほぼ一定の値: 幅が丸め誤差ほどの範囲でも終わり、境は無い（2027-01-01。一様な流れの行で画面が止まった）
for (const [lo, hi] of [[1, 1 + 2 ** -52], [-3, -3 + 2 ** -51], [1e9, 1e9 + 2 ** -23]]) check(bandEdges(lo, hi, bandStep(lo, hi, 8)), [])
check(bandEdges(1, 1.0001, bandStep(1, 1.0001, 4)).length, 5)
check(bandStep(0, 1, 0), 0)
check(bandValue(0.3, 0), 0.3)
check(bandEdges(0, 1, 0), [])
// 端が倍数でない範囲は、中に入る倍数だけ（丸め誤差の無い値）
check(bandEdges(-1.37, 1.37, 0.25), [-1.25, -1, -0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75, 1, 1.25])
check(bandEdges(0.05, 0.71, 0.1), [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7])
// 対数の目盛りの N 等分
near(bandT(0.3, 4), 0.375)
near(bandT(0, 8), 1 / 16)
check(bandT(0.3, 0), 0.3)
// 段の数を変えると、幅がきりの良い値の間で変わる（±5 の範囲: 4 段 → 2.5、16 段 → 0.5）
check(bandStep(-5, 5, 4), 2.5)
check(bandStep(-5, 5, 16), 0.5)

console.log('bands.ts: すべて成功')
