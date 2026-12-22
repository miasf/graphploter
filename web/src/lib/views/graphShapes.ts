// 式の下の小さなグラフ（文書 25 の Scene.graphs）の図形: 何本かの折れ線・対数の目盛り・今の位置の線と点。
// 画素の座標の SVG の path を作るだけ（three.js・画面を使わない。テストする）。1 本だけの断面積のグラフは今の sectionGraph.ts のまま

export interface GraphShapes {
  /** 折れ線（値の無い点・対数で書けない点で切る）の path。系列の順 */
  lines: string[]
  /** 値 0 の横の線（範囲に入らなければ null） */
  zeroY: number | null
  /** 横・縦の範囲（もとの値。書けるものが無ければ null） */
  x: [number, number] | null
  y: [number, number] | null
  /** もとの値 → 画素（書けない値は null） */
  px: (x: number) => number | null
  py: (y: number) => number | null
}

/** 目盛りの上の位置（対数なら log10。書けない値は NaN） */
const on = (v: number, log: boolean) => (log ? (v > 0 ? Math.log10(v) : NaN) : v)

function extent(lists: ArrayLike<number>[], log: boolean): [number, number] | null {
  let lo = Infinity
  let hi = -Infinity
  for (const l of lists) {
    for (let k = 0; k < l.length; k++) {
      const v = on(l[k], log)
      if (v < lo && v > -Infinity) lo = v
      if (v > hi && v < Infinity) hi = v
    }
  }
  return hi >= lo ? [lo, hi] : null
}

/** 横 xs・縦 series の折れ線の図形（幅 w・高さ h の画素。pad は上下の余白、side は左右の余白） */
export function graphShapes(xs: ArrayLike<number>, series: ArrayLike<number>[], log: readonly [boolean, boolean], w: number, h: number, pad = 6, side = 3): GraphShapes {
  const x = extent([xs], log[0])
  let y = extent(series, log[1])
  if (x && x[0] === x[1]) [x[0], x[1]] = [x[0] - 1, x[1] + 1]
  if (y) {
    // 0 が近ければ（値の幅の半分まで）範囲に入れる。離れていれば値の所だけを大きく見せる
    const span = y[1] - y[0]
    if (!log[1]) y = [y[0] > 0 && y[0] <= 0.5 * span ? 0 : y[0], y[1] < 0 && -y[1] <= 0.5 * span ? 0 : y[1]]
    // ほぼ一定の量（保存量など。値の 0.2 % も変わらない）は、水平に見えるように範囲を広げる（計算の誤差を大きな変化に見せない）
    if (!(y[1] - y[0] > (log[1] ? 1e-12 : 0.002) * Math.max(Math.abs(y[0]), Math.abs(y[1])))) {
      const m = log[1] ? 0.5 : Math.abs(y[0]) * 0.5 || 1
      y = [y[0] - m, y[1] + m]
    }
  }
  const px = (v: number): number | null => {
    const t = on(v, log[0])
    return x && Number.isFinite(t) ? side + ((t - x[0]) / (x[1] - x[0])) * (w - 2 * side) : null
  }
  const py = (v: number): number | null => {
    const t = on(v, log[1])
    return y && Number.isFinite(t) ? pad + (1 - (t - y[0]) / (y[1] - y[0])) * (h - 2 * pad) : null
  }
  const lines = series.map((ys) => path(xs, ys, px, py, w))
  const back = (r: [number, number] | null, l: boolean): [number, number] | null => r && (l ? [10 ** r[0], 10 ** r[1]] : r)
  const zero = !log[1] && y && y[0] <= 0 && y[1] >= 0 ? py(0) : null
  return { lines, zeroY: zero, x: back(x, log[0]), y: back(y, log[1]), px, py }
}

/** 1 本目 a と 2 本目 b の間を塗る path（値の広がりの帯）。どちらかの値が無い所で切る */
export function bandPath(shapes: GraphShapes, xs: ArrayLike<number>, a: ArrayLike<number>, b: ArrayLike<number>): string {
  const f = (v: number) => String(Math.round(v * 100) / 100)
  let out = ''
  let top: string[] = []
  let bottom: string[] = []
  const flush = () => {
    if (top.length > 1) out += `M${top.join('L')}L${bottom.reverse().join('L')}Z`
    top = []
    bottom = []
  }
  for (let k = 0; k < Math.min(xs.length, a.length, b.length); k++) {
    const [x, p, q] = [shapes.px(xs[k]), shapes.py(a[k]), shapes.py(b[k])]
    if (x === null || p === null || q === null) flush()
    else {
      top.push(`${f(x)},${f(p)}`)
      bottom.push(`${f(x)},${f(q)}`)
    }
  }
  flush()
  return out
}

/** 折れ線の path。点が画素よりずっと多いときは、画素ごとの最小・最大だけをつなぐ（見た目は同じで、文字列が短い） */
function path(xs: ArrayLike<number>, ys: ArrayLike<number>, px: (v: number) => number | null, py: (v: number) => number | null, w: number): string {
  const n = Math.min(xs.length, ys.length)
  const f = (v: number) => String(Math.round(v * 100) / 100)
  const dense = n > 4 * Math.max(w, 1)
  let out = ''
  let pen = false
  /** 溜めている画素の列: x・最初・最小・最大・最後の y */
  let col: { x: number; first: number; lo: number; hi: number; last: number } | null = null
  const flush = () => {
    if (!col) return
    out += `${pen ? 'L' : 'M'}${f(col.x)},${f(col.first)}`
    for (const v of col.lo !== col.hi ? [col.lo, col.hi, col.last] : []) out += `L${f(col.x)},${f(v)}`
    pen = true
    col = null
  }
  for (let k = 0; k < n; k++) {
    const x = px(xs[k])
    const y = py(ys[k])
    if (x === null || y === null) {
      flush()
      // 1 点だけの続きも、短い線で見えるように
      if (pen && /M[^ML]*$/.test(out)) out += 'h0.01'
      pen = false
      continue
    }
    if (dense) {
      const at = Math.round(x)
      if (col && col.x === at) {
        col.lo = Math.min(col.lo, y)
        col.hi = Math.max(col.hi, y)
        col.last = y
        continue
      }
      flush()
      col = { x: at, first: y, lo: y, hi: y, last: y }
      continue
    }
    out += `${pen ? 'L' : 'M'}${f(x)},${f(y)}`
    pen = true
  }
  flush()
  if (pen && /M[^ML]*$/.test(out)) out += 'h0.01'
  return out
}

/** 横の位置 at での、折れ線の値（隣の 2 点の間は直線。範囲の外・値の無い所は null）。xs は小さい順か大きい順 */
export function valueAt(xs: ArrayLike<number>, ys: ArrayLike<number>, at: number): number | null {
  for (let k = 0; k < xs.length; k++) {
    if (xs[k] === at) return Number.isFinite(ys[k]) ? ys[k] : null
    if (k + 1 < xs.length && (xs[k] - at) * (xs[k + 1] - at) < 0) {
      const t = (at - xs[k]) / (xs[k + 1] - xs[k])
      const v = ys[k] + t * (ys[k + 1] - ys[k])
      return Number.isFinite(v) ? v : null
    }
  }
  return null
}

/** 時刻（段の番号）v にいちばん近いコマ */
export function nearestFrame(times: ArrayLike<number>, v: number): number {
  let best = 0
  for (let k = 1; k < times.length; k++) if (Math.abs(times[k] - v) < Math.abs(times[best] - v)) best = k
  return best
}
