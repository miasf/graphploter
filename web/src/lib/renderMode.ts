/**
 * 描画の方法（計画 docs/plan-hard-tasks.md 12 章の G7）: 式の ⚙ の「自動・メッシュ・画素ごと（GPU）」から、
 * GPU の描き方（2D の画素ごとの曲線・領域、3D の光線）を使うかを決める。
 *
 * 自動: 端末とその式の描く速さで決める（docs/plan-performance.md の O1・O2）。GPU の描き方の候補にしておき、
 * Viewer がシェーダーを組み立てた後、画面に出す前に測って decideAuto で決める（遅い・ソフトウェアの描画・打ち切りが多いならメッシュ）。
 * URL の ?gpu2d=0・?gpu3d=0 は、式の設定によらず使わない（比べるため）
 */
import type { RenderMode } from './types'

// 見た目を設定するたびに呼ばれる（再生中は毎コマ）ので、URL の読み取りは 1 回だけにする
const urlOff = (() => {
  if (typeof location === 'undefined') return { '2d': false, '3d': false }
  const q = new URLSearchParams(location.search)
  return { '2d': q.get('gpu2d') === '0', '3d': q.get('gpu3d') === '0' }
})()

// ---- 自動の判定（docs/plan-performance.md の O1。決めごと D1〜D3 は plan-auto-render.md 3 章） ----

/** 止まっているときの 1 コマの目安（D2） */
export const FRAME_BUDGET_MS = 50
/** 見積もりが目安を超えたとき、実際の大きさで描いた 1 コマがこれ以下なら画素ごと（止まっている絵は、変わったときに 1 回描くだけ） */
export const STILL_LIMIT_MS = { '2d': 100, '3d': 250 } as const
/** メッシュに面が 1 つも無い式（接するだけの面・格子より細い形）の上限。メッシュに落とすと、何も見えなくなる */
export const EMPTY_MESH_LIMIT_MS = 400
/** 3D で視点を動かしている間の描き方（光線の回数を減らしたもの）の 1 コマの上限 */
export const MOVING_LIMIT_MS = 100
/** 同じ大きさで測る回数の上限（時間は最小を使う。ほかの仕事と重なった回・GPU の時計が下がっている回を除く） */
export const TRIES_AT_SIZE = 3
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
 * 差が 0 以下（測りの粒度より速い）なら、上から抑えた値 min t_large / N_large。時間がすべて 0 なら 0。測った時間が無ければ null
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

/**
 * 見積もりが遅いと出た式を、実際に大きく描いて確かめるときの次の一手。大きさを 2 倍ずつ上げ、画面いっぱいで上限に収まれば fits。
 * 小さい絵の時間を引き伸ばして「遅い」とは決めない（引き伸ばすと、描き終わりを待つ時間や揺れまで何倍にもなり、軽い式がメッシュに落ちた）。
 * 画面より大きくない絵が、何回描いても上限を超えたときだけ slow。4 倍の画素に進むのは上限に収まった後なので、1 回が長くなりすぎない
 */
export function nextSize(width: number, full: number, ms: number[], limit: number): 'fits' | 'up' | 'again' | 'slow' {
  if (Math.min(...ms) <= limit) return width >= full ? 'fits' : 'up'
  return ms.length < TRIES_AT_SIZE ? 'again' : 'slow'
}

/** 実際の大きさで描いて遅かったときの理由の文 */
export function slowReason(ms: number, moving: boolean): string {
  return `この端末では画素ごとの描き方が重いので（${moving ? '動かしている間の ' : ''}1 コマの実測 ${Math.round(ms)} ms）、メッシュで描いています（画素ごと（GPU）を選ぶと使えます）`
}

/** URL で GPU の描き方を止めているか（kind は '2d' か '3d'） */
function disabledByUrl(kind: '2d' | '3d'): boolean {
  return urlOff[kind]
}

/**
 * 式の描画の方法 mode で、GPU の描き方を候補にするか（式が GPU に移せるかは、呼び出し側が別に確かめる）。
 * 自動は候補にして、Viewer が画面に出す前に測って決める（画素ごと（GPU）を選んだときは測らない）
 */
export function wantGpu(mode: RenderMode | undefined, kind: '2d' | '3d'): boolean {
  if (disabledByUrl(kind)) return false
  return (mode ?? 'auto') !== 'mesh'
}

/** 端末だけで決まる自動の判定（WebGL2 が無い・ソフトウェアの描画ならメッシュ。測る前に決まるので、シェーダーを組み立てない） */
export function deviceAuto(webgl2: boolean, renderer: string | null, kind: '2d' | '3d'): AutoChoice | null {
  const d = decideAuto({ webgl2, renderer, perPixelMs: null, pixels: 0, abortRatio: null }, kind)
  return d.gpu ? null : d
}
