// 深い拡大の GPU の層（文書 3 の K3・K4）の、描き直すか続けるかの判定のテスト。実行: npm test
import { zoomingIn, type PixelMap } from './deepGpu.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

/** 中心 (cx, cy)・1 画素 s の 200 × 100 画素の写し方 */
const map = (cx: number, cy: number, s: number, w = 200, h = 100): PixelMap => ({ q0: [cx, cy], c: [w / 2, h / 2], dx: [s, 0], dy: [0, s], w, h })

const old = map(0, 0, 0.01)
// 拡大の再生・ホイールの拡大: 中心のまま 1.2 倍・2.9 倍は続ける（計算中の画像を伸ばして見せる）
check('1.2 倍の拡大は続ける', zoomingIn(old, map(0, 0, 0.01 / 1.2)), true)
check('2.9 倍の拡大は続ける', zoomingIn(old, map(0, 0, 0.01 / 2.9)), true)
// 3 倍を超えたら描き直す（伸ばした画像が粗すぎる）
check('3.5 倍の拡大は描き直す', zoomingIn(old, map(0, 0, 0.01 / 3.5)), false)
// 縮小・同じ大きさの移動（新しく見えた所がある）は描き直す（K3 のとおり）
check('縮小は描き直す', zoomingIn(old, map(0, 0, 0.012)), false)
check('移動は描き直す', zoomingIn(old, map(0.1, 0, 0.01)), false)
// 拡大しても、計算中の範囲の外にはみ出すなら描き直す
check('はみ出す拡大は描き直す', zoomingIn(old, map(0.9, 0, 0.01 / 1.5)), false)
check('内側の拡大（中心がずれても）は続ける', zoomingIn(old, map(0.3, 0.1, 0.01 / 1.5)), true)
// 画素の数が変わったら描き直す
check('画面の大きさが変わったら描き直す', zoomingIn(old, map(0, 0, 0.01 / 1.2, 300, 100)), false)

if (failed > 0) throw new Error(`deepGpu.test.ts: ${failed} 件が失敗`)
console.log('deepGpu.test.ts: 拡大の途中は計算を続ける・3 倍・はみ出し・縮小・移動では描き直す')
