/**
 * 描画の方法（計画 docs/plan-hard-tasks.md 12 章の G7）: 式の ⚙ の「自動・メッシュ・画素ごと（GPU）」から、
 * GPU の描き方（2D の画素ごとの曲線・領域、3D の光線）を使うかを決める。
 *
 * 自動: G0 の判断のとおり、デスクトップ・ノート PC では GPU の描き方、スマートフォン（タッチが主の端末）ではメッシュ。
 * スマートフォンで GPU の描き方を既定にするかは、実機で G5 の材質を測ってから決める。
 * URL の ?gpu2d=0・?gpu3d=0 は、式の設定によらず使わない（比べるため）
 */
import type { RenderMode } from './types'

// 見た目を設定するたびに呼ばれる（再生中は毎コマ）ので、メディアクエリと URL の読み取りは 1 回だけにする。
// MediaQueryList の matches は、端末の状態が変わればその時の値を返す
const coarse = typeof matchMedia === 'undefined' ? null : matchMedia('(pointer: coarse)')
const urlOff = (() => {
  if (typeof location === 'undefined') return { '2d': false, '3d': false }
  const q = new URLSearchParams(location.search)
  return { '2d': q.get('gpu2d') === '0', '3d': q.get('gpu3d') === '0' }
})()

/** この端末で、自動のときに GPU の描き方を使うか（古い決まり。O2 で decideAuto に替えて消す） */
export function gpuByDefault(): boolean {
  return legacyGpuByDefault(coarse !== null && coarse.matches)
}

/** 古い決まり: タッチが主の端末（pointer: coarse）ならメッシュ（O1 のテストで、新しい決まりとの違いを確かめるため） */
export function legacyGpuByDefault(coarsePointer: boolean): boolean {
  return !coarsePointer
}

// ---- 自動の判定（docs/plan-performance.md の O1。決めごと D1〜D3 は plan-auto-render.md 3 章） ----

/** 止まっているときの 1 コマの目安（D2） */
export const FRAME_BUDGET_MS = 50
/** 3D の打ち切りの割合の上限 */
export const ABORT_LIMIT = 0.15

/** 画面に出す前に測った、この端末・この式の数 */
export type GpuProbe = {
  webgl2: boolean
  /** WEBGL_debug_renderer_info の UNMASKED_RENDERER_WEBGL（取れなければ null） */
  renderer: string | null
  /** 1 画素あたりの時間 c（ms。測れなければ null） */
  perPixelMs: number | null
  /** 画面の画素数 N（画素密度込み） */
  pixels: number
  /** 3D だけ。2D は null */
  abortRatio: number | null
}
/** 判定の結果。reason はメッシュにしたときだけ（画素ごとなら空） */
export type AutoChoice = { gpu: boolean; reason: string; frameMs: number | null }

/** 描画がソフトウェア（GPU を使わない）か。名前が取れない（null）ときは「分からない」で、ソフトウェア扱いにしない */
export function isSoftwareRenderer(name: string | null): boolean {
  return name !== null && /swiftshader|llvmpipe|softpipe|basic render|microsoft basic|software rasterizer/i.test(name)
}

/**
 * 1 画素あたりの時間 c = (min t_large − min t_small) / (N_large − N_small)（大きさの違う 2 回の差で、描画の呼び出しなどの決まった時間を消す）。
 * 差が 0 以下（測りの粒度より速い）なら、上から抑えた値 min t_large / N_large。時間が全部 0 なら 0。測った時間が無ければ null
 */
export function perPixelCost(small: { px: number; ms: number[] }, large: { px: number; ms: number[] }): number | null {
  if (small.ms.length === 0 || large.ms.length === 0 || large.px <= 0) return null
  const ts = Math.min(...small.ms)
  const tl = Math.min(...large.ms)
  if (ts === 0 && tl === 0) return 0
  const diff = tl - ts
  if (diff > 0 && large.px > small.px) return diff / (large.px - small.px)
  return tl / large.px
}

/** 自動のときの描き方（D1 の順: WebGL2 が無い → ソフトウェア → 見積もり T が目安を超える → 3D の打ち切り → 画素ごと） */
export function decideAuto(p: GpuProbe, kind: '2d' | '3d'): AutoChoice {
  const mesh = (reason: string, frameMs: number | null = null): AutoChoice => ({ gpu: false, reason, frameMs })
  if (!p.webgl2) return mesh('この端末では WebGL2 が使えないので、メッシュで描いています')
  if (isSoftwareRenderer(p.renderer)) {
    return mesh(`この端末は GPU を使わずに描いているので（${p.renderer}）、メッシュで描いています（画素ごと（GPU）を選ぶと使えます）`)
  }
  const frameMs = p.perPixelMs === null ? null : p.perPixelMs * p.pixels
  if (frameMs !== null && frameMs > FRAME_BUDGET_MS) {
    return mesh(
      `この端末では画素ごとの描き方が重いので（見積もり 1 コマ ${Math.round(frameMs)} ms）、メッシュで描いています（画素ごと（GPU）を選ぶと使えます）`,
      frameMs,
    )
  }
  if (kind === '3d' && p.abortRatio !== null && p.abortRatio > ABORT_LIMIT) {
    // 今の checkAborts（Viewer.ts）と同じ文
    return mesh(`値の飛ぶ所などが細かすぎて、画素ごとの描き方では詰めきれません（打ち切り ${Math.round(p.abortRatio * 100)} %）`, frameMs)
  }
  return { gpu: true, reason: '', frameMs }
}

/** URL で GPU の描き方を止めているか（kind は '2d' か '3d'） */
function disabledByUrl(kind: '2d' | '3d'): boolean {
  return urlOff[kind]
}

/** 式の描画の方法 mode で、GPU の描き方を使うか（式が GPU に移せるかは、呼び出し側が別に確かめる） */
export function wantGpu(mode: RenderMode | undefined, kind: '2d' | '3d'): boolean {
  if (disabledByUrl(kind)) return false
  const m = mode ?? 'auto'
  if (m === 'mesh') return false
  if (m === 'gpu') return true
  return gpuByDefault()
}
