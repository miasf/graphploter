/**
 * 手で描いた曲線を点のリストにする（文書 4 `docs/plan-visual-extras.md` の E2）。
 * なぞった点を、線からのずれが `tol` 以内で間引き（ダグラス・ポイカー）、`max` 点までにする。
 * 周転円 `epicycles(P, N, τ)` の γ に使う点のリストの定義の行の LaTeX を作る。
 */

export type Pt = [number, number]

/** 点 p と線分 ab の距離 */
function segmentDistance(p: Pt, a: Pt, b: Pt): number {
  const dx = b[0] - a[0]
  const dy = b[1] - a[1]
  const len2 = dx * dx + dy * dy
  const u = len2 > 0 ? Math.min(1, Math.max(0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2)) : 0
  return Math.hypot(p[0] - (a[0] + u * dx), p[1] - (a[1] + u * dy))
}

/** ダグラス・ポイカー: 線からのずれが tol を超える点だけを残す（両端は残す）。再帰を使わず、スタックで */
function douglasPeucker(points: Pt[], tol: number): boolean[] {
  const keep = new Array<boolean>(points.length).fill(false)
  if (points.length === 0) return keep
  keep[0] = true
  keep[points.length - 1] = true
  const stack: [number, number][] = [[0, points.length - 1]]
  while (stack.length > 0) {
    const [i, j] = stack.pop()!
    let worst = -1
    let at = -1
    for (let k = i + 1; k < j; k++) {
      const d = segmentDistance(points[k], points[i], points[j])
      if (d > worst) {
        worst = d
        at = k
      }
    }
    if (at >= 0 && worst > tol) {
      keep[at] = true
      stack.push([i, at], [at, j])
    }
  }
  return keep
}

/**
 * 点を間引く。まず `tol` で間引き、`max` 点より多ければ、許す幅を広げて（1.5 倍ずつ）もう一度。
 * 同じ点が続く所は 1 つにする
 */
export function simplify(points: Pt[], tol: number, max: number): Pt[] {
  const pts: Pt[] = []
  for (const p of points) {
    if (!Number.isFinite(p[0]) || !Number.isFinite(p[1])) continue
    const q = pts[pts.length - 1]
    if (!q || q[0] !== p[0] || q[1] !== p[1]) pts.push(p)
  }
  if (pts.length <= 2) return pts
  let t = Math.max(tol, 0)
  for (let round = 0; round < 60; round++) {
    const keep = douglasPeucker(pts, t)
    const out = pts.filter((_, k) => keep[k])
    if (out.length <= max) return out
    t = t > 0 ? t * 1.5 : 1e-12
  }
  // ここには来ない（幅を十分広げれば両端だけになる）
  return [pts[0], pts[pts.length - 1]]
}

/** 数を `digits` 桁目（小数点以下）で丸めた文字列（−0 は 0、負は -。末尾の 0 は消す） */
function fixed(v: number, digits: number): string {
  let s = v.toFixed(Math.max(0, Math.min(12, digits)))
  if (s.includes('.')) s = s.replace(/0+$/, '').replace(/\.$/, '')
  if (s === '-0') s = '0'
  return s
}

/** 表示範囲の幅 `span` の 10⁻³ の桁で丸めるときの、小数点以下の桁数 */
export function digitsFor(span: number): number {
  if (!(span > 0) || !Number.isFinite(span)) return 3
  return Math.max(0, Math.ceil(-Math.log10(span * 1e-3)))
}

/** 点のリストの LaTeX `\left[\left(x_1,y_1\right),…\right]` */
export function pointsToLatex(points: Pt[], digits: number): string {
  const items = points.map(([x, y]) => `\\left(${fixed(x, digits)},${fixed(y, digits)}\\right)`)
  return `\\left[${items.join(',')}\\right]`
}

/** 使っていない点のリストの名前 P_1, P_2, …（`used` は定義済みの名前） */
export function freeListName(used: Iterable<string>): string {
  const taken = new Set(used)
  for (let k = 1; ; k++) {
    const name = `P_${k}`
    if (!taken.has(name)) return name
  }
}

/**
 * 周転円の行 `\operatorname{epicycles}\left(γ,N,τ\right)` の γ を `name` に置き換える（周転円の行でなければ null）
 */
export function replaceEpicycleCurve(latex: string, name: string): string | null {
  const head = '\\operatorname{epicycles}\\left('
  const start = latex.indexOf(head)
  if (start < 0) return null
  const from = start + head.length
  let depth = 0
  let k = from
  while (k < latex.length) {
    const rest = latex.slice(k)
    const m = /^\\(left|right)(\\[a-zA-Z]+|\\.|.)/.exec(rest)
    if (m) {
      depth += m[1] === 'left' ? 1 : -1
      if (depth < 0) return null
      k += m[0].length
      continue
    }
    const c = latex[k]
    if (c === '\\') {
      // ほかの命令（\frac・\pi など）と、\{ \} のような 1 文字の命令
      const cmd = /^\\([a-zA-Z]+|.)/.exec(rest)
      k += cmd ? cmd[0].length : 1
      continue
    }
    if (c === '(' || c === '[' || c === '{') depth++
    else if (c === ')' || c === ']' || c === '}') depth--
    else if (c === ',' && depth === 0) return latex.slice(0, from) + name + latex.slice(k)
    if (depth < 0) return null
    k++
  }
  return null
}
