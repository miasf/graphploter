// 2 重積分の薄切り（文書 12 の IV7）の、断面積 A(x) の小さなグラフの計算（MiniGraph.svelte が描く）。
// 点の位置・折れ線・塗り（下の端 a から今の x₀ まで = 途中までの積分）を、画素の座標で作る。

/** 断面積を求める点の数（x の範囲を 64 等分した 65 点） */
export const SECTION_POINTS = 65

/** x の範囲 [a, b] を n − 1 等分した n 点（a > b なら a から b へ下がる並び） */
export function sectionXs(a: number, b: number, n = SECTION_POINTS): number[] {
  return Array.from({ length: n }, (_, k) => (k === n - 1 ? b : a + ((b - a) * k) / (n - 1)))
}

/** 値の分かっている点の間を 1 次式で補った、x での値（範囲の外・両隣のどちらかが無ければ null） */
export function sectionAt(xs: number[], ys: (number | null)[], x: number): number | null {
  for (let k = 0; k + 1 < xs.length; k++) {
    const [x0, x1] = [xs[k], xs[k + 1]]
    if ((x - x0) * (x - x1) > 0) continue
    const [y0, y1] = [ys[k], ys[k + 1]]
    if (y0 === null || y1 === null) return null
    return x1 === x0 ? y0 : y0 + ((y1 - y0) * (x - x0)) / (x1 - x0)
  }
  return null
}

/**
 * 塗りの面積: xs[0]（下の端 a）から at までの、折れ線の下の符号付きの面積（台形の和。at の所は 1 次式で補う）。
 * x が下がる並び（a > b）なら負の向きに足す（∫_a^{x₀} と同じ符号）。値の無い点をはさむ区間は足さない
 */
export function fillArea(xs: number[], ys: (number | null)[], at: number): number {
  const dir = xs[xs.length - 1] >= xs[0] ? 1 : -1
  let sum = 0
  for (let k = 0; k + 1 < xs.length; k++) {
    const [x0, y0] = [xs[k], ys[k]]
    if (dir * (at - x0) <= 0) break
    if (y0 === null) continue
    const end = dir * (at - xs[k + 1]) >= 0 ? xs[k + 1] : at
    const y1 = end === xs[k + 1] ? ys[k + 1] : sectionAt(xs, ys, end)
    if (y1 === null) continue
    sum += 0.5 * (y0 + y1) * (end - x0)
  }
  return sum
}

export interface MiniGraphShapes {
  /** 折れ線（値の無い点で切る）の SVG の path */
  line: string
  /** 下の端から at までの塗りの path（値 0 の線との間） */
  fill: string
  /** 今の x₀ の縦の線の x（画素）と、点の位置（値が無ければ null） */
  atX: number
  marker: { x: number; y: number } | null
  /** 値 0 の横の線の y（画素） */
  zeroY: number
  /** 縦の範囲（ys の最小〜最大に 0 を含めたもの） */
  lo: number
  hi: number
}

/**
 * 小さなグラフの図形（幅 w・高さ h の画素。pad は上下の余白）。横は xs の最小〜最大、縦は ys の最小〜最大に 0 を含めた範囲。
 * atValue は今の x₀ での値（別に求めた正しい値。無ければ折れ線から補う）
 */
export function miniGraphShapes(xs: number[], ys: (number | null)[], at: number, w: number, h: number, pad = 4, atValue?: number | null): MiniGraphShapes {
  const xlo = Math.min(xs[0], xs[xs.length - 1])
  const xhi = Math.max(xs[0], xs[xs.length - 1])
  const known = ys.filter((y): y is number => y !== null && Number.isFinite(y))
  if (atValue !== undefined && atValue !== null && Number.isFinite(atValue)) known.push(atValue)
  let lo = Math.min(0, ...known)
  let hi = Math.max(0, ...known)
  if (hi - lo < 1e-12) [lo, hi] = [lo - 1, hi + 1]
  const px = (x: number) => (xhi > xlo ? ((x - xlo) / (xhi - xlo)) * w : w / 2)
  const py = (y: number) => pad + (1 - (y - lo) / (hi - lo)) * (h - 2 * pad)
  const f = (v: number) => v.toFixed(2)
  let line = ''
  let pen = false
  xs.forEach((x, k) => {
    const y = ys[k]
    if (y === null || !Number.isFinite(y)) {
      pen = false
      return
    }
    line += `${pen ? 'L' : 'M'}${f(px(x))},${f(py(y))}`
    pen = true
  })
  // 塗り: 下の端から at まで、値のある続きごとに 0 の線との間を閉じる
  const zeroY = py(0)
  const dir = xs[xs.length - 1] >= xs[0] ? 1 : -1
  const pieces: [number, number][][] = []
  let cur: [number, number][] = []
  const close = () => {
    if (cur.length > 1) pieces.push(cur)
    cur = []
  }
  for (let k = 0; k < xs.length; k++) {
    const x = xs[k]
    const y = ys[k]
    if (dir * (x - at) > 0) {
      const ya = atValue ?? sectionAt(xs, ys, at)
      if (cur.length > 0 && ya !== null && ya !== undefined && Number.isFinite(ya)) cur.push([at, ya])
      break
    }
    if (y === null || !Number.isFinite(y)) {
      close()
      continue
    }
    cur.push([x, y])
  }
  close()
  const fill = pieces.map((p) => `M${f(px(p[0][0]))},${f(zeroY)}` + p.map(([x, y]) => `L${f(px(x))},${f(py(y))}`).join('') + `L${f(px(p[p.length - 1][0]))},${f(zeroY)}Z`).join('')
  const ya = atValue !== undefined && atValue !== null && Number.isFinite(atValue) ? atValue : sectionAt(xs, ys, at)
  return { line, fill, atX: px(at), marker: ya === null ? null : { x: px(at), y: py(ya) }, zeroY, lo, hi }
}
