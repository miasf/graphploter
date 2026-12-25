/**
 * 複素積分の図（文書 6 の Z4）: 計算エンジンの `MeshResult::contour()`・`residues()`・`residue_theorem()` を読み、
 * 経路・向きの矢印・特異点の印と留数・途中までの積分の値の点と軌跡を、描く形（座標の並び）にする。
 * 進み具合を動かしても計算エンジンには頼まない（途中までの値の列は、計算エンジンが一度に作ってある）
 */
import { formatComplex } from './valueText.ts'

export type Complex = [number, number]

/** 図に印を付ける特異点 */
export interface ContourMark {
  at: Complex
  /** 極の位数（極でなければ 0） */
  order: number
  /** 留数（極で、求められたときだけ） */
  residue?: Complex
  /** 回転数（閉じた経路で、決まったときだけ） */
  index?: number
}

/** 留数定理の内訳の 1 行 */
export interface ResidueRow {
  at: Complex
  residue: Complex
  index: number
}

export interface ContourData {
  closed: boolean
  /** 経路の点 [x, y] の並び（積分の向き） */
  path: Complex[]
  /** 途中までの積分: 経路の点と、そこまでの値（最初は値 0、最後は積分の値）。求められなければ空 */
  partial: { at: Complex; value: Complex }[]
  marks: ContourMark[]
  /** 積分の値 */
  value: Complex
  /** 留数定理の和 2πi Σ ind · Res（表を出せるときだけ） */
  theorem?: Complex
  /** 留数定理の内訳（回転数 0 の点は入れない。表を出せるときだけ） */
  rows?: ResidueRow[]
  /** 留数定理の式（LaTeX） */
  theoremLatex?: string
}

/** 計算エンジンの並びを読む（`contour::Report::flatten`・`Theorem::flat`・`Theorem::latex`）。並びが空・形が合わなければ undefined */
export function contourData(flat: ArrayLike<number>, residues: ArrayLike<number> = [], latex = ''): ContourData | undefined {
  if (flat.length < 9) return undefined
  const [closed, n, m, k] = [flat[0], flat[1], flat[2], flat[3]]
  if (flat.length !== 9 + 2 * n + 4 * m + 6 * k) return undefined
  let o = 9
  const path: Complex[] = []
  for (let j = 0; j < n; j++, o += 2) path.push([flat[o], flat[o + 1]])
  const partial: ContourData['partial'] = []
  for (let j = 0; j < m; j++, o += 4) partial.push({ at: [flat[o], flat[o + 1]], value: [flat[o + 2], flat[o + 3]] })
  const marks: ContourMark[] = []
  for (let j = 0; j < k; j++, o += 6) {
    const mark: ContourMark = { at: [flat[o], flat[o + 1]], order: flat[o + 2] }
    if (Number.isFinite(flat[o + 3]) && Number.isFinite(flat[o + 4])) mark.residue = [flat[o + 3], flat[o + 4]]
    if (Number.isFinite(flat[o + 5])) mark.index = flat[o + 5]
    marks.push(mark)
  }
  const data: ContourData = { closed: closed === 1, path, partial, marks, value: [flat[4], flat[5]] }
  if (flat[6] === 1) {
    data.theorem = [flat[7], flat[8]]
    const rows: ResidueRow[] = []
    for (let j = 0; j + 4 < residues.length; j += 5) rows.push({ at: [residues[j], residues[j + 1]], residue: [residues[j + 2], residues[j + 3]], index: residues[j + 4] })
    data.rows = rows
    if (latex) data.theoremLatex = latex
  }
  return data
}

/** 複素数の短い表示（6 桁。大きさの 10⁻¹⁰ 倍より小さい実部・虚部は丸めの誤差として 0 にする） */
export function complexText(z: Complex, digits = 6): string {
  const tiny = 1e-10 * Math.hypot(z[0], z[1])
  const clean = (v: number) => (Math.abs(v) <= tiny ? 0 : v)
  return formatComplex({ re: clean(z[0]), im: clean(z[1]) }, digits)
}

/** 進み具合 p（0〜1）の所の、経路の点と途中までの値（区間の中は直線で補う）。途中の値が無ければ undefined */
export function contourAt(data: ContourData, p: number): { at: Complex; value: Complex; upto: number } | undefined {
  const q = data.partial
  if (q.length < 2) return undefined
  const s = Math.min(1, Math.max(0, p)) * (q.length - 1)
  const j = Math.min(q.length - 2, Math.floor(s))
  const f = s - j
  const mix = (a: Complex, b: Complex): Complex => [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
  return { at: mix(q[j].at, q[j + 1].at), value: mix(q[j].value, q[j + 1].value), upto: j }
}

/** 描く形（座標は [x, y, 0] を続けた並び。NaN の点で線を切る） */
export interface ContourDrawing {
  /** 経路の折れ線 */
  path: number[]
  /** 経路の、もう通った所（始点から今の点まで。途中の値が無ければ経路の全部） */
  done: number[]
  /** 向きの矢じり（線分 2 本ずつ。NaN で切った折れ線） */
  arrows: number[]
  /** 途中までの値の軌跡（0 から今の値まで） */
  trail: number[]
  /** 今の経路の点 γ(s) */
  now?: [number, number, number]
  /** 今の途中までの値 */
  value?: [number, number, number]
  /** 閉じた経路の着く先 2πi Σ ind · Res（留数定理の表があるときだけ） */
  target?: [number, number, number]
  /** 特異点の印（極は × の線分、ほかの特異点も同じ印） */
  marks: number[]
  /** 文字（特異点の留数、着く先の 2πiΣRes） */
  labels: { text: string; at: [number, number, number] }[]
}

/** 経路の点の列の、長さの割合 f の所の点と向き */
function alongPath(path: Complex[], cum: number[], f: number): { p: Complex; d: Complex } {
  const total = cum[cum.length - 1]
  const s = f * total
  let j = 1
  while (j < cum.length - 1 && cum[j] < s) j++
  const seg = cum[j] - cum[j - 1]
  const t = seg > 0 ? (s - cum[j - 1]) / seg : 0
  const a = path[j - 1]
  const b = path[j]
  return { p: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], d: [b[0] - a[0], b[1] - a[1]] }
}

/**
 * 描く形を作る。p は進み具合（0〜1。1 なら途中の値の点は終点）、span は表示範囲のいちばん長い辺（矢じり・印の大きさを決める）。
 * 矢じりは経路の長さの 1/8・3/8・5/8・7/8 の所（閉じていない経路は 1/4・1/2・3/4）。画面で小さい輪は、輪が隠れないように
 * 矢じりと印を輪に合わせて小さくし、矢じりは 2 つ（1/4・3/4）
 */
export function contourDrawing(data: ContourData, p: number, span: number): ContourDrawing {
  const out: ContourDrawing = { path: [], done: [], arrows: [], trail: [], marks: [], labels: [] }
  // 輪・弧ごと（切れ目は NaN の点）
  const loops: Complex[][] = [[]]
  for (const z of data.path) {
    if (Number.isFinite(z[0]) && Number.isFinite(z[1])) loops[loops.length - 1].push(z)
    else if (loops[loops.length - 1].length > 0) loops.push([])
  }
  const size = 0.025 * span
  // 小さい輪の長さに合わせた大きさ（見える下限つき）
  const fit = (length: number, part: number) => Math.min(size, Math.max(0.01 * span, part * length))
  let shortest = Infinity
  for (const [k, path] of loops.entries()) {
    if (k > 0 && path.length > 0) out.path.push(NaN, NaN, NaN)
    for (const z of path) out.path.push(z[0], z[1], 0)
    if (path.length < 2) continue
    const cum = [0]
    for (let j = 1; j < path.length; j++) cum.push(cum[j - 1] + Math.hypot(path[j][0] - path[j - 1][0], path[j][1] - path[j - 1][1]))
    const length = cum[cum.length - 1]
    if (length > 0) {
      shortest = Math.min(shortest, length)
      const head = fit(length, 0.06)
      const small = length < 0.15 * span
      const at = small ? [1 / 4, 3 / 4] : data.closed ? [1 / 8, 3 / 8, 5 / 8, 7 / 8] : [1 / 4, 1 / 2, 3 / 4]
      for (const f of at) {
        const { p: c, d } = alongPath(path, cum, f)
        const len = Math.hypot(d[0], d[1])
        if (!(len > 0)) continue
        const u: Complex = [d[0] / len, d[1] / len]
        // 矢じり: 先 c から、後ろ向きに 30° ずつ開いた 2 本
        for (const sgn of [1, -1]) {
          const cs = Math.cos((5 * Math.PI) / 6)
          const sn = sgn * Math.sin((5 * Math.PI) / 6)
          const w: Complex = [u[0] * cs - u[1] * sn, u[0] * sn + u[1] * cs]
          out.arrows.push(c[0], c[1], 0, c[0] + w[0] * head, c[1] + w[1] * head, 0, NaN, NaN, NaN)
        }
      }
    }
  }
  // 特異点: × の印と、留数の文字
  for (const m of data.marks) {
    const [x, y] = m.at
    if (!Number.isFinite(x) || !Number.isFinite(y)) continue
    const h = 0.6 * fit(shortest, 0.06)
    out.marks.push(x - h, y - h, 0, x + h, y + h, 0, NaN, NaN, NaN, x - h, y + h, 0, x + h, y - h, 0, NaN, NaN, NaN)
    const kind = m.order > 0 ? '' : '（極でない特異点）'
    const res = m.residue ? `Res = ${complexText(m.residue, 4)}` : ''
    const text = res || kind ? `${res}${kind}` : ''
    if (text) out.labels.push({ text, at: [x, y, 0] })
  }
  // 途中までの値
  const now = contourAt(data, p)
  if (now) {
    out.now = [now.at[0], now.at[1], 0]
    out.value = [now.value[0], now.value[1], 0]
    for (let j = 0; j <= now.upto; j++) {
      out.trail.push(data.partial[j].value[0], data.partial[j].value[1], 0)
      // 次の輪へ移る所（値は同じで、点だけ飛ぶ）では線を切る
      const [a, b] = [data.partial[j - 1], data.partial[j]]
      if (loops.length > 1 && a && a.value[0] === b.value[0] && a.value[1] === b.value[1] && Math.hypot(a.at[0] - b.at[0], a.at[1] - b.at[1]) > 1e-9 * span) out.done.push(NaN, NaN, NaN)
      out.done.push(data.partial[j].at[0], data.partial[j].at[1], 0)
    }
    out.trail.push(now.value[0], now.value[1], 0)
    out.done.push(now.at[0], now.at[1], 0)
  } else out.done.push(...out.path)
  if (data.theorem && data.closed) {
    out.target = [data.theorem[0], data.theorem[1], 0]
    out.labels.push({ text: `2πiΣRes = ${complexText(data.theorem, 4)}`, at: out.target })
  }
  return out
}

/** 進み具合の所の、途中までの値の説明（値の行に出す。途中の値が無ければ undefined） */
export function partialText(data: ContourData, p: number): string | undefined {
  const now = contourAt(data, p)
  if (!now) return undefined
  return complexText(now.value, 8)
}
