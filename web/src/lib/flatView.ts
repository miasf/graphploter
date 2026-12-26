/**
 * 2D 表示の「画面の範囲」「計算する範囲」「作り直す条件」「目盛り」「拡大の限度」。
 * three.js・画面に依存しない関数だけ（文書 10 の VW0）。
 */
import type { Domain } from './types'

export type Rect = { x0: number; x1: number; y0: number; y1: number }

/** 計算する範囲は画面の範囲の何倍の幅・高さか（D11） */
export const VIEW_MARGIN = 1.5

/** 注視点 (cx, cy)・画面の高さの半分 halfH（平面の座標）・縦横比から、画面に映っている長方形 */
export function visibleRect(cx: number, cy: number, halfH: number, aspect: number): Rect {
  const halfW = halfH * aspect
  return { x0: cx - halfW, x1: cx + halfW, y0: cy - halfH, y1: cy + halfH }
}

/**
 * 計算する範囲。中心は画面と同じで margin 倍に広げ、端を「画面の幅の 1/64 以下」の格子（2 のべき）に外向きに丸める
 * （少しずつ違う範囲で依頼が増えないように。丸めても画面の範囲は必ず含まれる）。
 */
export function computeRect(view: Rect, margin = VIEW_MARGIN): Rect {
  const vw = view.x1 - view.x0
  const vh = view.y1 - view.y0
  const w = vw * margin
  const h = vh * margin
  const cx = (view.x0 + view.x1) / 2
  const cy = (view.y0 + view.y1) / 2
  // 格子は 2 のべきにして、足し算の誤差で端が 1 ビットずれないようにする（幅の 1/128〜1/64）
  const pow2 = (x: number) => (x > 0 && Number.isFinite(x) ? 2 ** Math.floor(Math.log2(x)) : 0)
  const cellX = pow2(vw / 64)
  const cellY = pow2(vh / 64)
  const down = (v: number, cell: number) => (cell > 0 ? Math.floor(v / cell) * cell : v)
  const up = (v: number, cell: number) => (cell > 0 ? Math.ceil(v / cell) * cell : v)
  return {
    x0: Math.min(down(cx - w / 2, cellX), view.x0),
    x1: Math.max(up(cx + w / 2, cellX), view.x1),
    y0: Math.min(down(cy - h / 2, cellY), view.y0),
    y1: Math.max(up(cy + h / 2, cellY), view.y1),
  }
}

/**
 * 動かしている間に作り直すか: 画面が計算した範囲からはみ出した、または計算した範囲が画面の 3 倍を超えて広い（拡大で粗くなった）。
 * 縦だけの拡大（縦の倍率）でも粗くなるので、幅と高さを別々に見る
 */
export function needsRecompute(view: Rect, computed: Rect | null): boolean {
  if (!computed) return true
  const inside = view.x0 >= computed.x0 && view.x1 <= computed.x1 && view.y0 >= computed.y0 && view.y1 <= computed.y1
  const wide = (c0: number, c1: number, v0: number, v1: number) => c1 - c0 > 3 * (v1 - v0) * (1 + 1e-9)
  return !inside || wide(computed.x0, computed.x1, view.x0, view.x1) || wide(computed.y0, computed.y1, view.y0, view.y1)
}

/**
 * 止まったときに細かく作り直すか: 最後の依頼が粗かった、画面の中心が計算した範囲の中心から
 * 画面の大きさの 15 % 以上ずれた、幅か高さの比が VIEW_MARGIN から 2 割以上ずれた、のどれか。
 */
export function needsRefine(view: Rect, computed: Rect | null, lastWasCoarse: boolean): boolean {
  if (!computed || lastWasCoarse) return true
  const vw = view.x1 - view.x0
  const vh = view.y1 - view.y0
  const dx = Math.abs((view.x0 + view.x1) / 2 - (computed.x0 + computed.x1) / 2)
  const dy = Math.abs((view.y0 + view.y1) / 2 - (computed.y0 + computed.y1) / 2)
  if (dx >= 0.15 * vw - 1e-12 * vw || dy >= 0.15 * vh - 1e-12 * vh) return true
  const off = (computed: number, shown: number) => Math.abs(computed / shown / VIEW_MARGIN - 1) >= 0.2
  return off(computed.x1 - computed.x0, vw) || off(computed.y1 - computed.y0, vh)
}

export type ViewTicks = {
  /** 主線の間隔（1・2・5 × 10ⁿ） */
  step: number
  /** 補助線の間隔（主線の 5 等分。2 × 10ⁿ のときは 4 等分） */
  minor: number
  major: number[]
  minorLines: number[]
}

/**
 * 目盛り: 画面の約 100 px に主線 1 本。主線は間隔の整数倍（足し算をくり返さず、整数 × 間隔で作る）。
 * 数字の文字は axisTickText を使う。
 */
export function viewTicks(min: number, max: number, px: number): ViewTicks {
  const empty: ViewTicks = { step: 0, minor: 0, major: [], minorLines: [] }
  const width = max - min
  if (!(width > 0) || !Number.isFinite(width) || !(px > 0)) return empty
  const raw = width / (px / 100)
  let mag = 10 ** Math.floor(Math.log10(raw))
  if (raw / mag >= 10) mag *= 10 // 対数の丸め誤差
  if (raw / mag < 1) mag /= 10
  const norm = raw / mag
  const lead = norm < 1.5 ? 1 : norm < 3.5 ? 2 : norm < 7.5 ? 5 : 10
  const step = lead * mag
  if (!(step > 0) || !Number.isFinite(step)) return empty
  const divisions = lead === 2 ? 4 : 5
  const minor = step / divisions

  return { step, minor, ...tickLines(min, max, step, divisions) }
}

/**
 * [min, max] の中の主線（step の整数倍）と補助線（step / divisions の整数倍で、主線でないもの）。
 * 足し算をくり返さず、整数 × 間隔で作る（2D の枠は、画面より広い範囲に同じ間隔で引くのに使う。VW1）
 */
export function tickLines(min: number, max: number, step: number, divisions: number): { major: number[]; minorLines: number[] } {
  const major: number[] = []
  const minorLines: number[] = []
  if (!(step > 0) || !Number.isFinite(step) || !(divisions >= 1)) return { major, minorLines }
  const minor = step / divisions
  const eps = step * 1e-9
  const MAX = 400
  const first = Math.ceil((min - eps) / minor)
  for (let k = first, n = 0; n < MAX * divisions; k++, n++) {
    const value = k * minor
    if (value > max + eps) break
    // k が負のとき % も負になる（-5 % 5 は -0 で、=== 0 は真）
    if (k % divisions === 0) major.push((k / divisions) * step)
    else minorLines.push(value)
  }
  return { major, minorLines }
}

/**
 * 軸の横に置く数字の中心の座標（D13）。軸 axis の side 側（-1: 下・左、1: 上・右）に gap px 離して置き、
 * 軸が画面の外（数字がはみ出す）なら、画面の端から inset px 内側に張り付ける。
 * lo・hi は画面の範囲（その向きの平面の座標）、px はその向きの画素の数、size は数字のその向きの大きさ（px）
 */
export function besideAxis(axis: number, lo: number, hi: number, px: number, size: number, side: -1 | 1, gap = 4, inset = 8): number {
  const pix = (hi - lo) / px
  const want = axis + side * (gap + size / 2) * pix
  const min = lo + (inset + size / 2) * pix
  const max = hi - (inset + size / 2) * pix
  if (!(min <= max)) return (lo + hi) / 2
  return Math.min(max, Math.max(min, want))
}

/** `?view2d=0` なら、2D 表示を前の動き（設定の表示範囲の長方形に付いた目盛り・外枠）に戻す（比べる用。D16） */
export function view2dEnabled(search = typeof location !== 'undefined' ? location.search : ''): boolean {
  return new URLSearchParams(search).get('view2d') !== '0'
}

/**
 * 2D で画面の範囲で計算し直すか（文書 10 の VW2・VW3）。D16: いつも入で、`?view2d=0` のときだけ切（目盛りと同じ決まり。
 * `?view2d=1` は VW2 の間の入れ方の名残で、入のまま）。切なら計算する範囲は設定の表示範囲のまま（前の動き）
 */
export function view2dRecompute(search = typeof location !== 'undefined' ? location.search : ''): boolean {
  return view2dEnabled(search)
}

/** 拡大・縮小の限度（画面の幅の最小・最大）。頂点が 32 ビットなので、座標の絶対値が大きいほど深くは拡大できない */
export function zoomLimits(view: Rect, px: number): { minWidth: number; maxWidth: number } {
  const big = Math.max(Math.abs(view.x0), Math.abs(view.x1), Math.abs(view.y0), Math.abs(view.y1))
  const minWidth = big > 0 ? Math.max(1e-30, big * 2 ** -23 * 16 * px) : 1e-30
  return { minWidth, maxWidth: 1e30 }
}

// ---- VW2: 画面の範囲で計算し直す ----

/** 最後に画面が動いてから、これだけたったら「止まった」（ms。押している・ホイールのならしの残りがある間は止まらない） */
export const VIEW_SETTLE_MS = 150

const validRect = (r: Rect) => r.x1 > r.x0 && r.y1 > r.y0 && Number.isFinite(r.x0 + r.x1 + r.y0 + r.y1)

/**
 * 画面の範囲の動きを見張る（VW2）。毎コマ update を呼ぶと、知らせるべきコマだけ { view, moving } を返す:
 * 画面の端が 1/100 画素より大きく動いたコマ（moving = true）と、最後の動きから VIEW_SETTLE_MS たち、
 * 押している・ホイールのならしの残りも無くなったとき（moving = false。1 回だけ）。
 * 跳び（視点のリセット・2D への切り替え）は jump で、動きではなく止まった状態として知らせる
 */
export class ViewWatch {
  private last: Rect | null = null
  private moving = false
  private changedAt = -Infinity

  /** view: 今の画面の範囲、px: 画面の横の画素の数、held: 押している・ホイールのならしの残りがある、now: 時刻（ms） */
  update(view: Rect, px: number, held: boolean, now: number): { view: Rect; moving: boolean } | null {
    if (!validRect(view) || !(px > 0)) return null
    const last = this.last
    const tol = ((view.x1 - view.x0) / px) * 0.01
    const changed =
      !last ||
      Math.abs(view.x0 - last.x0) > tol ||
      Math.abs(view.x1 - last.x1) > tol ||
      Math.abs(view.y0 - last.y0) > tol ||
      Math.abs(view.y1 - last.y1) > tol
    if (changed) {
      this.last = { ...view }
      this.moving = true
      this.changedAt = now
      return { view: { ...view }, moving: true }
    }
    if (this.moving && !held && now - this.changedAt >= VIEW_SETTLE_MS) {
      this.moving = false
      this.last = { ...view }
      return { view: { ...view }, moving: false }
    }
    return null
  }

  /** 視点が跳んだ（止まった状態として知らせる） */
  jump(view: Rect): { view: Rect; moving: false } {
    this.last = { ...view }
    this.moving = false
    this.changedAt = -Infinity
    return { view: { ...view }, moving: false }
  }

  /** 画面の座標を置き直した（深い拡大。文書 3 の K1）: 最後に見た画面も同じ式で写す（置き直しを動きと見なさない） */
  remap(map: (r: Rect) => Rect) {
    if (this.last) this.last = map(this.last)
  }

  /** 2D をやめた・切り替えた（次の画面は、前と同じでも知らせる） */
  reset() {
    this.last = null
    this.moving = false
    this.changedAt = -Infinity
  }
}

/** 画面の範囲が変わったときに App が渡す、式ごとの描き方（gpu: 画素ごとに描けている。image: 流れの絵の画像の層） */
export type ViewItem = { id: number; gpu: boolean; image: boolean }

/** 画像の層（流れの絵）に頼む範囲: 余白なしの画面の範囲（端は計算する範囲と同じ格子に外向きに丸める。2.2） */
export function imageRect(view: Rect): Rect {
  return computeRect(view, 1)
}

/** 止まったときに画像を頼み直すか: 最後が粗い・画面がはみ出した・幅が 2 割以上違う（拡大して止めた） */
function needsImage(view: Rect, last: { rect: Rect; coarse: boolean } | undefined): boolean {
  if (!last || last.coarse) return true
  const r = last.rect
  if (view.x0 < r.x0 || view.x1 > r.x1 || view.y0 < r.y0 || view.y1 > r.y1) return true
  return Math.abs((r.x1 - r.x0) / (view.x1 - view.x0) - 1) >= 0.2
}

/**
 * 2D で計算する範囲 R（2.1・2.2）と、画面が動いたときに頼み直す式を決める（VW2）。
 * 動かしている間は R からはみ出した・拡大で粗くなったときだけ R を作り直して、画素ごとに描けている式・画像の層以外を頼む
 * （2026-12-08 から、細かさは止まっているときと同じ。届くまでは前の形をそのまま動かして見せ、届いたら差し替える。粗い形にしない）。
 * 止まったら、中心や幅が大きくずれたときだけ R を作り直して全部の式を（画素ごとの式は裏のメッシュを）頼む。動かしている間に作り直した R のままなら、
 * 画素ごとの式の裏のメッシュだけを頼む（ふつうの式は動かしている間に細かく頼んである）。
 * 画像の層（流れの絵。重い）は、動かしている間は頼まずに前の画像を残し、止まったら余白なし（画面の範囲）で頼むので、少し動かして止めても頼み直す
 */
export class FlatCompute {
  /** 最後に作った計算する範囲（無ければ null: 2D でない・まだ画面が分からない） */
  computed: Rect | null = null
  /**
   * computed を作ったのが動かしている間だったか（名前は前のまま。2026-12-08 から動かしている間も細かく頼むので、粗くはない）。
   * 止まったら、その R のまま画素ごとの式（裏のメッシュ）を頼む
   */
  lastCoarse = false
  /**
   * computed を作ったときの画面の横の幅（VW3。2D のベクトル場の矢印の間隔を「画面の幅 / 本数」から決める。
   * 依頼のたびの画面の幅でなく R を作ったときの幅なので、R が変わらない間は矢印の間隔も変わらない）
   */
  viewWidth: number | null = null
  /** 画像の層の式ごとの、最後に頼んだ範囲と粗さ */
  private images = new Map<number, { rect: Rect; coarse: boolean }>()

  /**
   * 画面の範囲 view が変わったとき。R を作り直したか（again。止まったときは「動かしている間に作り直した R を、止まって初めて使う」も含む）と、
   * 頼み直す式の番号
   */
  onView(view: Rect, moving: boolean, items: () => ViewItem[]): { again: boolean; ids: number[] } {
    const ids: number[] = []
    if (moving) {
      const again = needsRecompute(view, this.computed)
      if (again) {
        this.remake(view)
        this.lastCoarse = true
        for (const it of items()) if (!it.gpu && !it.image) ids.push(it.id)
      }
      return { again, ids }
    }
    // 止まった: 中心・幅が大きくずれていれば R を作り直して全部の式を頼む
    const movedR = this.lastCoarse
    this.lastCoarse = false
    if (needsRefine(view, this.computed, false)) {
      this.remake(view)
      for (const it of items()) ids.push(it.id)
      return { again: true, ids }
    }
    // 動かしている間に作り直した R のまま: ふつうの式は動かしている間に細かく頼んであるので頼まない（重い陰関数の細かい計算を 2 回にしない）。
    // 画素ごとの式は裏のメッシュを、画像の層は画面の範囲で頼む（どちらも動かしている間は頼んでいない）
    for (const it of items()) if ((movedR && it.gpu) || (it.image && needsImage(view, this.images.get(it.id)))) ids.push(it.id)
    return { again: movedR, ids }
  }

  /** 計算する範囲 R を画面 view に合わせて作り直す */
  private remake(view: Rect) {
    this.computed = computeRect(view)
    this.viewWidth = view.x1 - view.x0
  }

  /**
   * 式 id の依頼に渡す範囲（横・奥）。ふつうの式は R。画像の層の式は、止まっているとき（粗くないとき）は画面の範囲 view、
   * 動かしている間は R（余白の分も粗く埋めておく）。R が無ければ null（設定の箱で頼む）
   */
  rectFor(id: number, image: boolean, view: Rect | null, coarse: boolean): Rect | null {
    if (!this.computed) return null
    if (!image) return this.computed
    const rect = !coarse && view && validRect(view) ? imageRect(view) : this.computed
    this.images.set(id, { rect, coarse })
    return rect
  }

  /** 式を消した・画像の層でなくなった */
  forget(id: number) {
    this.images.delete(id)
  }

  /** 2D をやめた・切り替えた */
  reset() {
    this.computed = null
    this.lastCoarse = false
    this.viewWidth = null
    this.images.clear()
  }
}

/** 依頼に渡す表示範囲: 横・奥が計算する範囲 r、縦は設定の箱（2.1） */
export function planeDomain(r: Rect, domain: Domain): Domain {
  return { xmin: r.x0, xmax: r.x1, ymin: r.y0, ymax: r.y1, zmin: domain.zmin, zmax: domain.zmax }
}

/**
 * 止まったときの細かさ: 面積で重くなる種類は、計算する範囲が画面の margin 倍なので、細かさも margin 倍（上限 cap）にして、
 * 画面の上での細かさを保つ（2.2・VW2 の 5）。下げはしない
 */
export function marginResolution(n: number, cap: number, margin = VIEW_MARGIN): number {
  return Math.max(n, Math.min(Math.round(n * margin), cap))
}

/**
 * 2D の拡大縮小の倍率（画面の幅に掛ける。1 より小さいと拡大）を、zoomLimits に収める。pivot を中心に拡大する。
 * 逆向きには動かさない（もう限度を越えている所では、その向きには動かさないだけ）
 */
export function clampZoom(view: Rect, factor: number, px: number, pivot: [number, number], limits = zoomLimits): number {
  if (!(factor > 0) || factor === 1 || !validRect(view)) return factor
  const [px0, py0] = pivot
  const after: Rect = {
    x0: px0 + (view.x0 - px0) * factor,
    x1: px0 + (view.x1 - px0) * factor,
    y0: py0 + (view.y0 - py0) * factor,
    y1: py0 + (view.y1 - py0) * factor,
  }
  const { minWidth, maxWidth } = limits(after, px)
  const w = view.x1 - view.x0
  return factor < 1 ? Math.min(1, Math.max(factor, minWidth / w)) : Math.max(1, Math.min(factor, maxWidth / w))
}

/**
 * 押した点 (px, py)（画面の座標）の札（幅 w・高さ h）を置く左上の位置。右上に置き、右に収まらなければ左、上に収まらなければ下。
 * 左右どちらにも収まらない（長い札・点が真ん中）ときは、図（幅 viewW・高さ viewH）の中に収まるように端から pad の所に寄せる
 * （上か下に置くので点は隠さない。#272: 前は左に置いて図の左の端で切れていた）
 */
export function labelSpot(px: number, py: number, w: number, h: number, viewW: number, viewH: number, pad = 4): { x: number; y: number } {
  const gap = 12
  let x = px + gap + w <= viewW - pad ? px + gap : px - gap - w
  if (x < pad) x = Math.max(pad, Math.min(px + gap, viewW - pad - w))
  let y = py - gap - h >= pad ? py - gap - h : py + gap
  if (y + h > viewH - pad) y = Math.max(pad, viewH - pad - h)
  return { x, y }
}
