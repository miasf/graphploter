/**
 * 2D 表示の「画面の範囲」「計算する範囲」「作り直す条件」「目盛り」「拡大の限度」。
 * three.js・画面に依存しない関数だけ（文書 10 の VW0）。
 */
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

/** 動かしている間に作り直すか: 画面が計算した範囲からはみ出した、または計算した範囲が画面の 3 倍を超えて広い（拡大で粗くなった） */
export function needsRecompute(view: Rect, computed: Rect | null): boolean {
  if (!computed) return true
  const inside = view.x0 >= computed.x0 && view.x1 <= computed.x1 && view.y0 >= computed.y0 && view.y1 <= computed.y1
  return !inside || computed.x1 - computed.x0 > 3 * (view.x1 - view.x0) * (1 + 1e-9)
}

/**
 * 止まったときに細かく作り直すか: 最後の依頼が粗かった、画面の中心が計算した範囲の中心から
 * 画面の大きさの 15 % 以上ずれた、幅の比が VIEW_MARGIN から 2 割以上ずれた、のどれか。
 */
export function needsRefine(view: Rect, computed: Rect | null, lastWasCoarse: boolean): boolean {
  if (!computed || lastWasCoarse) return true
  const vw = view.x1 - view.x0
  const vh = view.y1 - view.y0
  const dx = Math.abs((view.x0 + view.x1) / 2 - (computed.x0 + computed.x1) / 2)
  const dy = Math.abs((view.y0 + view.y1) / 2 - (computed.y0 + computed.y1) / 2)
  if (dx >= 0.15 * vw - 1e-12 * vw || dy >= 0.15 * vh - 1e-12 * vh) return true
  const ratio = (computed.x1 - computed.x0) / vw
  return Math.abs(ratio / VIEW_MARGIN - 1) >= 0.2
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

/** 拡大・縮小の限度（画面の幅の最小・最大）。頂点が 32 ビットなので、座標の絶対値が大きいほど深くは拡大できない */
export function zoomLimits(view: Rect, px: number): { minWidth: number; maxWidth: number } {
  const big = Math.max(Math.abs(view.x0), Math.abs(view.x1), Math.abs(view.y0), Math.abs(view.y1))
  const minWidth = big > 0 ? Math.max(1e-30, big * 2 ** -23 * 16 * px) : 1e-30
  return { minWidth, maxWidth: 1e30 }
}
