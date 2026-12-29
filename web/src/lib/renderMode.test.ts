// renderMode.ts の自動の判定のテスト（docs/plan-performance.md の O1・O2）。実行: npm test
import { decideAuto, deviceAuto, EMPTY_MESH_LIMIT_MS, isSoftwareRenderer, MOVING_LIMIT_MS, nextSize, perPixelCost, slowReason, STILL_LIMIT_MS, wantGpu, type GpuProbe } from './renderMode.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
function near(name: string, got: number | null, want: number, rel = 1e-9) {
  if (got === null || Math.abs(got - want) > rel * Math.abs(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
  }
}

/** 速い GPU の端末（Apple M2・1920×1080） */
const fast: GpuProbe = { webgl2: true, renderer: 'ANGLE (Apple, Apple M2)', perPixelMs: 2e-6, pixels: 1920 * 1080, abortRatio: 0 }

// 指の端末でも速ければ画素ごと（O2 の前の古い決まり（pointer: coarse ならメッシュ）では、指の端末はいつもメッシュだった）
check('指の端末でも速ければ画素ごと', decideAuto({ ...fast, pixels: 1170 * 2532 }, '3d').gpu, true)

// 自動は GPU の描き方を候補にして、Viewer が測って決める（メッシュを選べば候補にしない。?gpu2d=0 などは URL が無いので試さない）
check('自動は候補にする', [wantGpu(undefined, '3d'), wantGpu('auto', '2d')], [true, true])
check('画素ごと（GPU）は候補にする', wantGpu('gpu', '3d'), true)
check('メッシュは候補にしない', wantGpu('mesh', '2d'), false)

// 端末だけで決まる判定（測る前。シェーダーを組み立てない）
const swift = 'ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)'
const dev = deviceAuto(true, swift, '3d')
check('SwiftShader は測る前にメッシュ', [dev?.gpu, dev?.reason.startsWith('この端末は GPU を使わずに描いているので（ANGLE (Google, Vulkan 1.3.0 (SwiftShader')], [false, true])
check('WebGL2 が無ければ測る前にメッシュ', deviceAuto(false, null, '2d')?.reason, 'この端末では WebGL2 が使えないので、メッシュで描いています')
check('本物の GPU は測って決める', deviceAuto(true, 'ANGLE (NVIDIA, NVIDIA GeForce RTX 2060 (0x00001F08) Direct3D11 vs_5_0 ps_5_0, D3D11)', '3d'), null)
check('名前が取れなければ測って決める', deviceAuto(true, null, '2d'), null)

// ソフトウェアの描画
for (const name of [
  'ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)))',
  'llvmpipe (LLVM 15.0.7, 256 bits)',
  'Microsoft Basic Render Driver',
]) {
  check(`ソフトウェア: ${name}`, isSoftwareRenderer(name), true)
  const d = decideAuto({ ...fast, renderer: name }, '2d')
  check(`ソフトウェアはメッシュ: ${name}`, [d.gpu, d.reason.includes(name)], [false, true])
}
check('Apple M2 はソフトウェアでない', isSoftwareRenderer('ANGLE (Apple, Apple M2)'), false)
check('名前が取れないときは分からない（ソフトウェア扱いにしない）', isSoftwareRenderer(null), false)
check('名前が取れなくても、速ければ画素ごと', decideAuto({ ...fast, renderer: null }, '3d').gpu, true)
check('名前が取れず遅ければメッシュ', decideAuto({ ...fast, renderer: null, perPixelMs: 1e-4 }, '3d').gpu, false)

// WebGL2 が無い
check('WebGL2 が無ければメッシュ', decideAuto({ ...fast, webgl2: false }, '2d'), {
  gpu: false,
  reason: 'この端末では WebGL2 が使えないので、メッシュで描いています',
  frameMs: null,
})

// 見積もり T = c N と目安 50 ms
const slow = decideAuto({ ...fast, perPixelMs: 2e-5, pixels: 1920 * 1080 * 2 ** 2 }, '3d')
near('T = 2e-5 × 1920 × 1080 × 4', slow.frameMs, 165.888)
check('165.9 ms はメッシュ', slow.gpu, false)
check('理由の文に 166 ms', slow.reason.includes('見積もり 1 コマ 166 ms'), true)
const ok = decideAuto({ ...fast, perPixelMs: 2e-5, pixels: 1920 * 1080 }, '3d')
near('T = 2e-5 × 1920 × 1080', ok.frameMs, 41.472)
check('41.5 ms は画素ごと', [ok.gpu, ok.reason], [true, ''])
check('測れなければ時間では決めない', decideAuto({ ...fast, perPixelMs: null }, '3d').gpu, true)

// 打ち切り（3D だけ）
const aborts = decideAuto({ ...fast, abortRatio: 0.2 }, '3d')
check('3D の打ち切り 20 % はメッシュ', [aborts.gpu, aborts.reason.includes('打ち切り 20 %')], [false, true])
check('3D の打ち切り 15 % ちょうどは画素ごと', decideAuto({ ...fast, abortRatio: 0.15 }, '3d').gpu, true)
check('2D は打ち切りを見ない', decideAuto({ ...fast, abortRatio: 0.9 }, '2d').gpu, true)

// 1 画素あたりの時間
near('perPixelCost: 差から', perPixelCost({ px: 9216, ms: [2.0, 1.8] }, { px: 36864, ms: [5.1, 5.3] }), (5.1 - 1.8) / 27648)
near('perPixelCost: 差が負なら上から抑えた値', perPixelCost({ px: 9216, ms: [0.4, 0.5] }, { px: 36864, ms: [0.3, 0.35] }), 0.3 / 36864)
near('perPixelCost: 差が 0 でも上から抑えた値', perPixelCost({ px: 9216, ms: [0.1] }, { px: 36864, ms: [0.1] }), 0.1 / 36864)
check('perPixelCost: すべて 0 なら 0', perPixelCost({ px: 9216, ms: [0, 0] }, { px: 36864, ms: [0, 0] }), 0)
check('perPixelCost: 測った時間が無ければ null', perPixelCost({ px: 9216, ms: [] }, { px: 36864, ms: [1] }), null)

// 遅いと見積もった式は、実際の大きさまで描いて確かめる（小さい絵の引き伸ばしだけでメッシュに落とさない）
check('画面より小さい絵が上限に収まれば、次の大きさへ', nextSize(768, 1920, [90], 250), 'up')
check('画面いっぱいで収まれば画素ごと', nextSize(1920, 1920, [240], 250), 'fits')
check('画面が小さい端末は 1 回で画面いっぱい', nextSize(780, 780, [60], 250), 'fits')
check('1 回遅いだけでは決めない', nextSize(1920, 1920, [900], 250), 'again')
check('遅い回があっても、最小が収まれば画素ごと', nextSize(1920, 1920, [900, 40], 250), 'fits')
check('小さい絵でも、何回描いても上限を超えればメッシュ', nextSize(768, 1920, [400, 380, 390], 250), 'slow')
check('上限の順: 動かしている間 < 止まっているとき < メッシュに面が無いとき', MOVING_LIMIT_MS < STILL_LIMIT_MS['3d'] && STILL_LIMIT_MS['3d'] < EMPTY_MESH_LIMIT_MS, true)
check('理由は実測の時間', [slowReason(312.4, false).includes('1 コマの実測 312 ms'), slowReason(130, true).includes('動かしている間の')], [true, true])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('renderMode.ts: すべて成功')
