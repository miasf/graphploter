// gpuProbe.ts の three.js を使わない部分のテスト（docs/plan-performance.md の O2）。実行: npm test
import { countAborts, mergeProbe, PROBE_ABORT_W, PROBE_LARGE_W, PROBE_SMALL_W, probeSize, type ProbeResult } from './gpuProbe.ts'
import { perPixelCost } from './renderMode.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// 描く範囲: 画面の縦横比のまま、時間は横 192・384 画素、打ち切りは横 192 画素（O2 の前と同じ）
check('大きさ', [PROBE_SMALL_W, PROBE_LARGE_W, PROBE_ABORT_W], [192, 384, 192])
const view = { cssW: 1280, cssH: 720, ratio: 1.5, pixelH: 1080 }
check('小さい描画は横 192 画素・縦は画面の縦横比', probeSize(PROBE_SMALL_W, view), { w: 192, h: 108 })
check('大きい描画は横 384 画素', probeSize(PROBE_LARGE_W, view), { w: 384, h: 216 })
check('画面のほうが小さければ画面の横の画素数', probeSize(PROBE_LARGE_W, { cssW: 100, cssH: 50, ratio: 1, pixelH: 50 }), { w: 100, h: 50 })
check('画素密度も込みで比べる', probeSize(PROBE_LARGE_W, { cssW: 300, cssH: 600, ratio: 2, pixelH: 1200 }), { w: 384, h: 768 })
check('縦長の画面', probeSize(PROBE_SMALL_W, { cssW: 390, cssH: 844, ratio: 2, pixelH: 1688 }), { w: 192, h: 416 })
check('大きさ 0 の画面でも 1 画素', probeSize(PROBE_SMALL_W, { cssW: 0, cssH: 0, ratio: 1, pixelH: 1 }), { w: 1, h: 1 })

// 打ち切りの割合: 画素ごとに (赤 = 打ち切った, 緑 = 描いた)
const pixels = (list: [number, number][]) => {
  const px = new Uint8Array(list.length * 4)
  list.forEach(([r, g], i) => {
    px[i * 4] = r
    px[i * 4 + 1] = g
    px[i * 4 + 3] = 255
  })
  return px
}
const rep = (n: number, v: [number, number]): [number, number][] => Array.from({ length: n }, () => v)
check('描いた 40 画素の中の打ち切り 10 → 25 %', countAborts(pixels([...rep(30, [0, 255]), ...rep(10, [255, 255]), ...rep(50, [255, 0])])), 0.25)
check('描いた画素が 20 未満なら 0（決めない）', countAborts(pixels(rep(19, [255, 255]))), 0)
check('描いた画素がちょうど 20 なら数える', countAborts(pixels(rep(20, [255, 255]))), 1)
check('しきい値 127 より上だけを数える', countAborts(pixels([...rep(20, [127, 128]), ...rep(20, [128, 127])])), 0)

// 測り直したときは、時間を並べて最小を使う（1 回目は GPU の時計が下がっていて遅い）
const first: ProbeResult = { small: { px: 20736, ms: [34.2, 34.5] }, large: { px: 82944, ms: [68.8, 53.0] }, abortRatio: 0.02, totalMs: 215 }
const second: ProbeResult = { small: { px: 20736, ms: [5.1, 4.9] }, large: { px: 82944, ms: [8.6, 9.7] }, abortRatio: null, totalMs: 29 }
const both = mergeProbe(first, second)
check('時間を並べる', [both.small.ms, both.large.ms], [[34.2, 34.5, 5.1, 4.9], [68.8, 53.0, 8.6, 9.7]])
check('打ち切りの割合は 1 回目のもの・かかった時間は合計', [both.abortRatio, both.totalMs], [0.02, 244])
check('1 回目だけなら、そのまま', mergeProbe(null, first), first)
const c = perPixelCost(both.small, both.large)
check('1 画素の時間は全部の回の最小から = (8.6 − 4.9) / (82944 − 20736)', c !== null && Math.abs(c - 3.7 / 62208) < 1e-15, true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('gpuProbe.ts: すべて成功')
