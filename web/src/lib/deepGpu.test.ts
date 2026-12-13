// 深い拡大の GPU の層（文書 3 の K3・K4）の、描き直すか続けるかの判定のテスト。実行: npm test
import { PLAIN_PROGRESSIVE_ITER, coversRect, plainComputeSource, previewPixelMap, rectOf, verticalCrop, zoomingIn, type PixelMap } from './deepGpu.ts'
import { fractalTex, wantsProgressive, type FractalInfo } from './fractalMaterial.ts'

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
check('上にドラッグして画面を縮める間は続ける', verticalCrop(old, map(0, 0, 0.01, 200, 75)), true)
check('下に広げたら不足分を描く', verticalCrop(old, map(0, 0, 0.01, 200, 120)), false)
check('縮めても範囲外なら描き直す', verticalCrop(old, map(0, 0.4, 0.01, 200, 75)), false)
check('倍率が変わったら切り抜かない', verticalCrop(old, map(0, 0, 0.008, 200, 75)), false)
check('投影の丸め誤差は許す', verticalCrop(old, { ...map(0, 0, 0.01, 200, 90), dx: [0.01, 1e-23], dy: [0, 0.010000002] }), true)
const full = map(-0.75, 0.125, 1 / 1024, 1920, 1080)
const preview = previewPixelMap(full)
check('操作中はフラクタルの計算画素数だけを減らす', [preview.w, preview.h], [480, 270])
const bounds = (m: PixelMap) => {
  const r = rectOf(m)
  return [r.x0, r.y0, r.x0 + r.w * r.sx, r.y0 + r.h * r.sy]
}
check('粗い計算画像も同じ表示範囲を覆う', bounds(preview), bounds(full))
check('下描きが現在の表示範囲を全部覆う', coversRect(rectOf(preview), rectOf(full)), true)
check('パンで新しく見えた縦方向の領域には下描きが必要', coversRect(rectOf(preview), rectOf({ ...full, q0: [-0.75, 0.25] })), false)
check('小窓も最大で半分の画素幅で計算する', previewPixelMap(old).w, 100)
check('最小の表示範囲でも計算画像を持つ', previewPixelMap(map(0, 0, 1, 1, 1)).w, 1)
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

// ふつうの画面の回数の多い脱出時間の図は少しずつ描く（文書 8 の区切り。1 コマで回し切ると GPU の時間切れ）
const esc = (maxIter: number, extra: Partial<FractalInfo> = {}): FractalInfo => ({ glsl: 'vec2 fStart(vec2 q){return q;}', maxIter, radius: 256, degree: 2, params: [], values: [], ...extra })
check('N が閾値以上なら少しずつ', wantsProgressive(esc(PLAIN_PROGRESSIVE_ITER), true, PLAIN_PROGRESSIVE_ITER), true)
check('N が閾値より小さければ今までどおり', wantsProgressive(esc(PLAIN_PROGRESSIVE_ITER - 1), true, PLAIN_PROGRESSIVE_ITER), false)
check('浮動小数点のテクスチャに描けなければ今までどおり', wantsProgressive(esc(1e7), false, PLAIN_PROGRESSIVE_ITER), false)
check('ニュートン法の図は今までどおり', wantsProgressive(esc(1e7, { kind: 'newton' }), true, PLAIN_PROGRESSIVE_ITER), false)
check('GLSL の無い図（予備の画像）は今までどおり', wantsProgressive(esc(1e7, { glsl: '' }), true, PLAIN_PROGRESSIVE_ITER), false)
check('少しずつ描く図は ν の画像を塗る材質', fractalTex(esc(1e7, { progressive: true })), true)
// 描き方の GLSL: 計算エンジンの GLSL を入れ、回数は 16 ビットずつ 2 つに分けて持つ（f32 で 2^24 を超えても数えられる）
check('描き方に計算エンジンの GLSL が入る', plainComputeSource('// RULE').includes('// RULE'), true)
check('回数は分けて持つ', plainComputeSource('').includes('int(B.y) + int(B.z) * 65536'), true)
// ジュリア集合の小窓（組 B2）: z₀ = q・規則の c は uJulia。ふつうの図には入れない
check('ジュリア集合: 印が入る', plainComputeSource('// RULE', true).includes('#define F_JULIA 1\n// RULE'), true)
check('ジュリア集合: ふつうの図には印が無い', plainComputeSource('// RULE').includes('#define F_JULIA'), false)
check('ジュリア集合: c の uniform', plainComputeSource('', true).includes('uniform vec2 uJulia;'), true)

if (failed > 0) throw new Error(`deepGpu.test.ts: ${failed} 件が失敗`)
console.log('deepGpu.test.ts: 拡大の途中は計算を続ける・3 倍・はみ出し・縮小・移動では描き直す')
