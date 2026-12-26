// 1 本の直線の上で、関係 g(t) = 0・< 0・≤ 0・> 0・≥ 0 が成り立つ t の全部（影の 1 点の上にある、隠れた座標の値。文書 44 の CN13）。
//
// 決まり:
//   - 残差が小さいことを、根がある証拠にしない。符号が変わる根には、その区間が連続（滑らかな式で表せた）なこと、
//     接する根には、一番 0 に近い値が「その点の計算の丸めの大きさ」に収まることを要る
//   - 根が同じかどうかは、丸めの大きさだけで決める（表示の桁・探した幅との比では決めない）
//   - 無限大になる所・値の無い所は、先に区切る。どの関係でも解に入れない
//   - 決められない所は「未確定」として返す
//
// 方法: 区間ごとに 17 点から多項式を作り、表せなければ（尖り・飛び・無限大）区切って詰める。表せたら、係数で「根が無い」「単調」「凸」のどれかになるまで区切る

/** たくさんの t での値。値の無い所は NaN か ±∞ */
export type Line = (ts: readonly number[]) => number[]
export type Op = '=' | '<' | '≤' | '>' | '≥'

export interface FiberPoint {
  t: number
  /** t の誤差の大きさ */
  err: number
  /** 根の重複度（飛びの所などで、ちょうど値が合っただけなら 1） */
  order: number
}
export interface FiberEnd {
  t: number
  err: number
  /** 端を含むか。決められなければ null */
  closed: boolean | null
  /** 探した範囲の端で切れただけ */
  cut: boolean
}
export interface Fiber {
  points: FiberPoint[]
  spans: { from: FiberEnd; to: FiberEnd }[]
  /** 解があるかないか決められなかった区間 */
  unsure: [number, number][]
  /** 区切った所（無限大になる・値が飛ぶ・値のある範囲の端） */
  breaks: { t: number; kind: 'pole' | 'jump' | 'edge' }[]
  /** 解の無いときの言い分け。nowhere: どの t にも無い、range: 探した範囲には無い、unseen: 見つからなかっただけ */
  none: 'nowhere' | 'range' | 'unseen' | null
}

const EPS = 2 ** -52
const N = 16
const NODES = Array.from({ length: N + 1 }, (_, j) => Math.cos((Math.PI * j) / N))
const CHECKS = [-0.83, -0.37, 0.09, 0.51, 0.93]

/** n + 1 個の節点（NODES と同じ並び）の値 → チェビシェフの係数 */
function chebyshev(y: readonly number[], n = N): number[] {
  return Array.from({ length: n + 1 }, (_, k) => {
    let s = 0
    for (let j = 0; j <= n; j++) s += (j === 0 || j === n ? 0.5 : 1) * y[j] * Math.cos((Math.PI * ((j * k) % (2 * n))) / n)
    return (s * (k === 0 || k === n ? 1 : 2)) / n
  })
}
function clenshaw(c: readonly number[], x: number): number {
  let [a, b] = [0, 0]
  for (let k = c.length - 1; k > 0; k--) [a, b] = [2 * x * a - b + c[k], a]
  return x * a - b + c[0]
}
const derivative = (c: readonly number[]): number[] => {
  const d = Array(Math.max(1, c.length - 1)).fill(0)
  for (let k = c.length - 1; k >= 1; k--) d[k - 1] = (d[k + 1] ?? 0) + 2 * k * c[k]
  d[0] /= 2
  return d
}
/** チェビシェフの係数 → x の何乗かの係数 */
function powers(c: readonly number[]): number[] {
  const n = c.length
  const out = Array(n).fill(0)
  let [before, now] = [[1], [0, 1]]
  for (let k = 0; k < n; k++) {
    const T = k === 0 ? before : now
    T.forEach((v, j) => (out[j] += c[k] * v))
    if (k > 0) {
      const next = Array(k + 2).fill(0)
      now.forEach((v, j) => (next[j + 1] += 2 * v))
      before.forEach((v, j) => (next[j] -= v))
      ;[before, now] = [now, next]
    }
  }
  return out
}
const rest = (c: readonly number[], from: number) => c.slice(from).reduce((s, v) => s + Math.abs(v), 0)
/** 係数だけで、−1〜1 で 0 にならないと言えるか */
const away = (c: readonly number[], err: number) => Math.abs(c[0]) - rest(c, 1) > err

function middle(v: readonly number[]): number {
  const s = v.filter(Number.isFinite).map(Math.abs).sort((a, b) => a - b)
  return s[s.length >> 1] ?? 0
}

/** t の回りの丸めの大きさの既定: 式の項の大きさを、0 から t までの値で見積もる */
export const defaultGrain = (g: Line) => (t: number) => 4 * middle(g(SPOTS.map((c) => c * t)))
/** 0〜1 の、大きさを見積もる所。きりのよい分数にすると、sin(4πt) のような式で全部が零点に当たり、大きさを 0 と見てしまう */
export const SPOTS = [0, 0.2371, 0.4693, 0.7319, 0.9187]

const holds = (op: Op, sign: number) => (op === '=' ? sign === 0 : op === '<' ? sign < 0 : op === '≤' ? sign <= 0 : op === '>' ? sign > 0 : sign >= 0)

interface Piece {
  a: number
  b: number
  depth: number
}
interface Root extends FiberPoint {
  /** この中に、ほかの根が無いと分かっている幅 */
  clear: [number, number]
}
interface Mark {
  t: number
  err: number
  /** その点の値の符号。値が無ければ NaN、決められなければ null */
  sign: number | null
  kind: 'root' | 'pole' | 'jump' | 'edge' | 'end'
  order: number
}

/**
 * g の関係 op が成り立つ t の全部（lo ≤ t ≤ hi）。
 * termsAt(t) は、その点で式の項がどのくらいの大きさか（丸めは、その ε 倍ほど）
 */
export function solveFiber(g: Line, lo: number, hi: number, op: Op, termsAt: (t: number) => number = defaultGrain(g), more = true): Fiber {
  const grain = (t: number) => EPS * termsAt(t)
  const atom = (a: number, b: number) => 8 * EPS * Math.max(Math.abs(a), Math.abs(b), 1e-280)
  const roots: Root[] = []
  const unsure: [number, number][] = []
  const leaves: Piece[] = []
  let typical = 0
  let polynomial: number[] | null = null

  // ---- 1 つの根を詰める ----
  /** 符号の変わる、連続な区間 */
  function bracket(a: number, b: number, ya: number, yb: number): Root {
    let [p, q] = [a, b]
    const s = Math.sign(ya)
    for (let r = 0; r < 14 && q - p > atom(p, q) / 4; r++) {
      const ts = Array.from({ length: 31 }, (_, k) => p + ((q - p) * (k + 1)) / 32)
      const ys = g(ts)
      const zero = ys.indexOf(0)
      if (zero >= 0) { p = q = ts[zero]; break }
      const k = ys.findIndex((y) => Math.sign(y) !== s)
      ;[p, q] = k < 0 ? [ts[30], q] : [k === 0 ? p : ts[k - 1], ts[k]]
    }
    // 0 の根は、何度区切っても幅が値より小さくならない
    if (p < 0 && q > 0 && g([0])[0] === 0) p = q = 0
    const t = (p + q) / 2
    const d = Math.min((b - a) * 1e-3, Math.max(t - a, b - t))
    const [u, v] = g([Math.max(a, t - d), Math.min(b, t + d)])
    const slope = Math.abs(v - u) / (Math.min(b, t + d) - Math.max(a, t - d)) || Math.abs(yb - ya) / (b - a)
    return { t, err: (2 * grain(t)) / slope + 4 * EPS * Math.abs(t) + (q - p) / 2, order: 1, clear: [a, b] }
  }

  /** 凸（か凹）な区間 a〜b の、頂点の近くの根。c は区間の係数 */
  function vertex(a: number, b: number, ya: number, yb: number, c: readonly number[]) {
    const d = derivative(c)
    let [p, q] = [-1, 1]
    const up = Math.sign(clenshaw(d, 1))
    if (Math.sign(clenshaw(d, -1)) === up) return ends()
    for (let k = 0; k < 40; k++) {
      const m = (p + q) / 2
      if (Math.sign(clenshaw(d, m)) === up) q = m
      else p = m
    }
    let t = (a + b) / 2 + (((p + q) / 2) * (b - a)) / 2
    let R = (b - a) / 8
    const n = 8
    for (let r = 0; r < 14; r++) {
      const ys = g(Array.from({ length: n + 1 }, (_, j) => t + R * Math.cos((Math.PI * j) / n)))
      const c = chebyshev(ys, n)
      const w = powers(c)
      const top = Math.max(...ys.map(Math.abs))
      if (!Number.isFinite(top)) return void unsure.push([a, b])
      if (top === 0) return touch(0)
      const bend = w[2]
      const shift = Math.max(-1, Math.min(1, -w[1] / (2 * bend)))
      const low = clenshawPowers(w, shift)
      t += shift * R
      const own = grain(t)
      // 滑らかな式なら 0 に近いはずの、高い次数の残り: 式の途中の大きな数の引き算の丸めは、ここに見える
      const fit = 16 * EPS * top + 4 * rest(c, n - 1)
      const noise = own + fit
      if (Math.abs(low) > 64 * noise && Math.abs(shift) < 0.9) {
        if (Math.sign(low) === Math.sign(bend)) return
        if (Math.sign(ya) !== Math.sign(low)) roots.push(bracket(a, t, ya, low))
        if (Math.sign(yb) !== Math.sign(low)) roots.push(bracket(t, b, low, yb))
        return
      }
      // 窓の値の丸めより、式そのものの丸めのほうが大きければ、これ以上は狭めても分からない
      if (own >= fit || R <= atom(t, t) || Math.abs(bend) <= 1e3 * noise) {
        if (Math.abs(low) <= 2 * noise) return touch(Math.sqrt((2 * noise) / Math.abs(bend)) * R)
        return void unsure.push([t - R, t + R])
      }
      if (r > 0 && Math.abs(t) <= R && g([0])[0] === 0) {
        t = 0
        return touch(0)
      }
      R = Math.max(R * Math.min(0.1, Math.max(1e-5, 32 * Math.sqrt(noise / Math.abs(bend)))), atom(t, t) / 2)
    }
    unsure.push([t - R, t + R])
    function touch(err: number) {
      // きりのよい所が誤差の中にあれば（0 など）、その点の値で確かめる
      if (Math.abs(t) <= err && Math.abs(g([0])[0]) <= 8 * grain(0) + 8 * grain(t)) t = 0
      roots.push({ t, err: err + 4 * EPS * Math.abs(t), order: 2, clear: [a, b] })
    }
    function ends() {
      if (ya * yb < 0) roots.push(bracket(a, b, ya, yb))
    }
  }
  function clenshawPowers(w: readonly number[], x: number) {
    return w.reduceRight((s, v) => s * x + v, 0)
  }

  /** 区間の端 e の値が丸めの大きさしかない: 端が根。重複度と、ほかの根が無い幅（区間の側だけ）を返す。端の回りがずっと 0 なら 'flat' */
  function endRoot(e: number, other: number): number | 'flat' | null {
    let R = (other - e) / 4
    const n = 8
    for (let r = 0; r < 14; r++, R /= 16) {
      const ys = g(Array.from({ length: n + 1 }, (_, j) => e + (R * (1 + Math.cos((Math.PI * j) / n))) / 2))
      const top = Math.max(...ys.map(Math.abs))
      if (!Number.isFinite(top)) return null
      if (top === 0) return 'flat'
      // x = 0 が e になる、0〜1 の係数
      const w = shifted(powers(chebyshev(ys, n)))
      // e そのものの丸めが、傾きで値に広がった分も（sin(4πt) の t = 2 の値は、0 でなく 10⁻¹⁵ ほど）
      const own = grain(e) + (EPS * Math.abs(e) * top) / Math.abs(R)
      const noise = 8 * own + 1e5 * EPS * top
      const m = w.findIndex((v) => Math.abs(v) > noise)
      if (m <= 0) { if (m === 0) return null; continue }
      if (Math.abs(w[m]) <= 2 * rest(w, m + 1)) continue
      // 根に近い側に、丸めに隠れた別の根があり得る幅
      const hide = Math.pow(noise / Math.abs(w[m]), 1 / m) * Math.abs(R)
      const known = roots.find((x) => x.t === e)
      if (known) known.order = Math.max(known.order, m)
      else roots.push({ t: e, err: m === 1 ? (8 * own * Math.abs(R)) / Math.abs(w[1]) : hide, order: m, clear: [Math.min(e, e + R), Math.max(e, e + R)] })
      return e + R
    }
    return null
  }
  /** p(x)（−1〜1）→ q(s) = p(2s − 1) の係数 */
  function shifted(w: readonly number[]): number[] {
    let out: number[] = [0]
    for (let k = w.length - 1; k >= 0; k--) {
      const next = Array(out.length + 1).fill(0)
      out.forEach((v, j) => { next[j] -= v; next[j + 1] += 2 * v })
      next[0] += w[k]
      out = next
    }
    return out
  }

  /** 3 重以上の根: 真ん中 t の回りで、m 番目の係数だけが効き、低い係数が丸めの大きさ */
  function cluster(t: number, R: number): Root | null {
    const n = 8
    for (let r = 0; r < 7; r++) {
      const ys = g(Array.from({ length: n + 1 }, (_, j) => t + R * Math.cos((Math.PI * j) / n)))
      const top = Math.max(...ys.map(Math.abs))
      if (!Number.isFinite(top) || top === 0) return null
      const w = powers(chebyshev(ys, n))
      const big = Math.max(...w.map(Math.abs))
      const m = w.findLastIndex((v) => Math.abs(v) > 0.3 * big)
      if (m < 3) return null
      const shift = -w[m - 1] / (m * w[m])
      if (Math.abs(shift) > 0.6) return null
      t += shift * R
      if (Math.abs(shift) > 1e-7 + (4 * EPS * Math.abs(t)) / R) continue
      const noise = 64 * (grain(t) + 1e3 * EPS * top)
      if (Math.abs(w[m]) <= 2 * (rest(w, 0) - Math.abs(w[m])) || w.slice(0, m - 1).some((v) => Math.abs(v) > noise)) return null
      return { t, err: Math.pow(noise / Math.abs(w[m]), 1 / m) * R, order: m, clear: [t - R, t + R] }
    }
    return null
  }

  // ---- 区切りながら調べる ----
  let now: Piece[] = [{ a: lo, b: hi, depth: 0 }]
  let spent = 0
  for (let level = 0; now.length > 0; level++) {
    const next: Piece[] = []
    const ys = g(now.flatMap((s) => [...NODES, ...CHECKS].map((x) => (x === 1 ? s.b : x === -1 ? s.a : (s.a + s.b) / 2 + (x * (s.b - s.a)) / 2))))
    spent += ys.length
    if (level === 0) typical = middle(ys)
    now.forEach((s, i) => {
      const y = ys.slice(i * (N + 1 + CHECKS.length), (i + 1) * (N + 1 + CHECKS.length))
      const { a, b, depth } = s
      const split = () => {
        const m = depth === 0 && a < 0 && b > 0 ? 0 : a + 0.4871 * (b - a)
        next.push({ a, b: m, depth: depth + 1 }, { a: m, b, depth: depth + 1 })
      }
      if (roots.some((r) => r.clear[0] <= a && r.clear[1] >= b)) return
      const tiny = b - a <= Math.max(200 * atom(a, b), (hi - lo) * 2 ** -48)
      if (y.every((v) => !Number.isFinite(v))) return
      const top = Math.max(...y.map(Math.abs))
      const c = chebyshev(y)
      const spread = Math.max(...y) - Math.min(...y)
      // 値の丸めと、t の丸めが傾きで広がった分（無限大になる所の近くで効く）
      const blur = (32 * EPS * Math.max(Math.abs(a), Math.abs(b))) / (b - a)
      // 広げすぎると、飛びも無限大も「丸めのせい」に見えてしまう。飛びの残りは 0.1 ほどなので、その手前まで
      const err = 1e-13 * top + 32 * EPS * typical + Math.min(blur, 0.02) * spread
      const smooth = Number.isFinite(top) && rest(c, N - 3) <= err && CHECKS.every((x, k) => Math.abs(clenshaw(c, x) - y[N + 1 + k]) <= 8 * err)
      if (!smooth) return void (tiny ? leaves.push(s) : split())
      if (level === 0 && rest(c, 11) <= err) polynomial = c
      if (top === 0 || away(c, err)) return
      const [yb, ya] = [y[0], y[N]]
      const d = derivative(c)
      // 端が根
      for (const [e, o, v, x] of [[a, b, ya, -1], [b, a, yb, 1]]) {
        const slope = (2 * Math.abs(clenshaw(d, x))) / (b - a)
        if (Math.abs(v) > 1e-9 * top || Math.abs(v) > 8 * (grain(e) + EPS * Math.abs(e) * slope)) continue
        const from = tiny ? null : endRoot(e, o)
        if (from === null) return void (tiny ? leaves.push(s) : unsure.push([a, b]))
        // 平らな所の続き（max(0, |t| − 1/2) など）: 少しずつ削っても進まないので、平らでなくなる所まで半分にしていく
        if (from === 'flat') return void split()
        next.push(e === a ? { a: from, b, depth: depth + 1 } : { a, b: from, depth: depth + 1 })
        return
      }
      if (away(d, err * N * N)) {
        if (ya * yb < 0) roots.push(bracket(a, b, ya, yb))
        return
      }
      if (away(derivative(d), err * N ** 4)) return vertex(a, b, ya, yb, c)
      if (depth % 4 === 3 || tiny) {
        const r = cluster((a + b) / 2, 2 * (b - a))
        if (r) {
          if (!roots.some((x) => Math.abs(x.t - r.t) <= x.err + r.err)) roots.push(r)
          // 外にはみ出した分は、ほかの区間が調べる
          if (r.clear[0] > a) next.push({ a, b: r.clear[0], depth: depth + 1 })
          if (r.clear[1] < b) next.push({ a: r.clear[1], b, depth: depth + 1 })
          return
        }
      }
      if (tiny) leaves.push(s)
      // 全部が丸めの大きさ: 狭めても、もう分からない
      else if (top <= 2 * err) unsure.push([a, b])
      else split()
    })
    if (next.length > 600 || spent > 100000) {
      for (const s of next) unsure.push([s.a, s.b])
      break
    }
    now = next
  }

  // ---- 滑らかでない所 ----
  const marks: Mark[] = []
  leaves.sort((a, b) => a.a - b.a)
  const groups: [number, number][] = []
  for (const s of leaves) {
    const last = groups[groups.length - 1]
    if (last && s.a - last[1] <= 4 * (s.b - s.a)) last[1] = s.b
    else groups.push([s.a, s.b])
  }
  for (const [a, b] of groups) corner(a, b)
  function corner(a: number, b: number) {
    const W = b - a
    // すぐ隣の区間が、丸めの大きさの値を見て言ったことは使わない
    const beside = (p: number, q: number) => p >= a - 64 * W && q <= b + 64 * W
    for (const list of [roots, unsure] as unknown[][]) for (let k = list.length - 1; k >= 0; k--) {
      const s = list[k] as Root | [number, number]
      if (Array.isArray(s) ? beside(s[0], s[1]) : beside(s.t, s.t)) list.splice(k, 1)
    }
    // 区間の中の、きりのよい値（飛びや端は、その点の値で決まる）
    const mid = (a + b) / 2
    const cand = simplest(a - W, b + W)
    const far = [1, 2, 3, 4].map((k) => W * 8 ** k)
    const [L, R] = [far.map((d) => a - d), far.map((d) => b + d)]
    const all = g([...L, ...R, cand])
    const [l, r, at] = [all.slice(0, 4), all.slice(4, 8), all[8]]
    const known = Number.isFinite(at)
    const t = cand
    const err = W
    const blank = (v: number[]) => v.every((x) => !Number.isFinite(x))
    const grows = (v: number[]) => {
      const s = [0, 1, 2].map((k) => Math.abs(v[k] - v[k + 1]))
      return !v.every(Number.isFinite) ? !blank(v) : s[0] > 64 * EPS * (Math.abs(v[0]) + typical) && s[0] >= 0.7 * s[1] && s[1] >= 0.7 * s[2]
    }
    const [left, right] = [t - far[0] < lo ? [] : l, t + far[0] > hi ? [] : r]
    if ((left.length > 0 && grows(l)) || (right.length > 0 && grows(r))) return void marks.push({ t, err, sign: NaN, kind: 'pole', order: 0 })
    const [noL, noR] = [left.length === 0 || blank(l), right.length === 0 || blank(r)]
    if (noL && noR) return
    if (noL || noR) return void marks.push({ t, err, sign: known ? Math.sign(at) : null, kind: 'edge', order: 0 })
    const gap = Math.abs(l[0] - r[0])
    const own = grain(t)
    if (gap > 2 * (Math.abs(l[0] - l[1]) + Math.abs(r[0] - r[1])) + 64 * own) return void marks.push({ t, err, sign: known ? Math.sign(at) : null, kind: 'jump', order: 0 })
    // 続いている（尖り）
    if (l[0] * r[0] < 0) return void roots.push({ t, err, order: 1, clear: [a, b] })
    // 両側の直線の交点の高さ
    const [sl, sr] = [(l[0] - l[1]) / (far[1] - far[0]), (r[1] - r[0]) / (far[1] - far[0])]
    const x = (r[0] - l[0] + sl * L[0] - sr * R[0]) / (sl - sr)
    const v = l[0] + sl * (x - L[0])
    const noise = own + EPS * (Math.abs(l[1]) + Math.abs(r[1])) * 64 + EPS * Math.abs(t) * (Math.abs(sl) + Math.abs(sr))
    if (known && at === 0) roots.push({ t, err: 0, order: 2, clear: [a, b] })
    else if (Math.abs(v) <= 8 * noise) roots.push({ t: Number.isFinite(x) ? x : mid, err, order: 2, clear: [a, b] })
    else if (!(Math.abs(v) > 64 * noise)) unsure.push([a, b])
  }

  // ---- まとめる ----
  // 未確定の区間は、つながったものを 1 つに
  unsure.sort((a, b) => a[0] - b[0])
  const doubt: [number, number][] = []
  for (const u of unsure) {
    const last = doubt[doubt.length - 1]
    if (last && u[0] <= last[1] + 4 * EPS * Math.abs(last[1])) last[1] = Math.max(last[1], u[1])
    else doubt.push([Math.max(lo, u[0]), Math.min(hi, u[1])])
  }
  // 離れて見れば 1 つの重根と言えるもの
  for (let k = doubt.length - 1; k >= 0; k--) {
    const [a, b] = doubt[k]
    const r = [8, 64].map((m) => cluster((a + b) / 2, m * (b - a))).find((r) => r && a >= r.clear[0] && b <= r.clear[1])
    if (!r) continue
    const [p, q] = [Math.min(a, r.t - r.err), Math.max(b, r.t + r.err)]
    for (let j = roots.length - 1; j >= 0; j--) if (roots[j].t >= p && roots[j].t <= q) roots.splice(j, 1)
    roots.push({ ...r, err: Math.max(r.t - p, q - r.t) })
    doubt.splice(k, 1)
  }
  roots.sort((a, b) => a.t - b.t)
  for (const r of roots) {
    const last = marks.find((m) => m.kind === 'root' && Math.abs(m.t - r.t) <= Math.min(m.err, r.err))
    if (last) last.order = Math.max(last.order, r.order)
    else if (r.t >= lo && r.t <= hi) marks.push({ t: r.t, err: r.err, sign: 0, kind: 'root', order: r.order })
  }
  marks.sort((a, b) => a.t - b.t)
  const [yLo, yHi] = g([lo, hi])
  const stops: Mark[] = [
    ...(marks.some((m) => m.t === lo) ? [] : [{ t: lo, err: 0, sign: Math.sign(yLo), kind: 'end', order: 0 } as Mark]),
    ...marks.filter((m) => !doubt.some((u) => m.t > u[0] && m.t < u[1])),
    ...doubt.flatMap((u) => u.map((t): Mark => ({ t, err: 0, sign: null, kind: 'end', order: 0 }))).filter((m) => m.t > lo && m.t < hi),
    ...(marks.some((m) => m.t === hi) ? [] : [{ t: hi, err: 0, sign: Math.sign(yHi), kind: 'end', order: 0 } as Mark]),
  ].sort((a, b) => a.t - b.t)
  const between = stops.slice(1).map((s, k) => [0.21, 0.5, 0.83].map((x) => stops[k].t + (s.t - stops[k].t) * x))
  const signs = g(between.flat())
  const inside = between.map((ts, k): boolean => {
    if (doubt.some((u) => ts[1] > u[0] && ts[1] < u[1])) return false
    const three = signs.slice(3 * k, 3 * k + 3).map(Math.sign)
    if (three.some(Number.isNaN)) return false
    if (new Set(three).size > 1) {
      doubt.push([stops[k].t, stops[k + 1].t])
      return false
    }
    return holds(op, three[0])
  })
  const points: FiberPoint[] = []
  const spans: Fiber['spans'] = []
  stops.forEach((s, k) => {
    const own = s.sign === null ? null : !Number.isNaN(s.sign) && holds(op, s.sign)
    const [before, after] = [k > 0 && inside[k - 1], k < inside.length && inside[k]]
    const cut = (k === 0 || k === stops.length - 1) && s.kind === 'end'
    const end: FiberEnd = { t: s.t, err: s.err, closed: own, cut }
    if (before && !(own && after)) spans[spans.length - 1].to = end
    if (after && !(own && before)) spans.push({ from: end, to: end })
    if (own && !before && !after) points.push({ t: s.t, err: s.err, order: Math.max(1, s.order) })
    if (s.sign === null && !before && !after && s.kind !== 'end') doubt.push([s.t - s.err, s.t + s.err])
  })
  let none: Fiber['none'] = null
  if (points.length + spans.length + doubt.length === 0) {
    none = polynomial ? 'range' : 'unseen'
    // 多項式なら、根のあり得る幅の全部を見れば、どこにも無いと言える
    if (polynomial && more) {
      const w = powers(polynomial)
      const top = Math.max(...w.map(Math.abs))
      while (w.length > 1 && Math.abs(w[w.length - 1]) <= 1e-9 * top) w.pop()
      const far = 2 * (1 + Math.max(0, ...w.slice(0, -1).map((v) => Math.abs(v / w[w.length - 1]))))
      const [m, h] = [(lo + hi) / 2, ((hi - lo) / 2) * far]
      const whole = far < 1e6 ? solveFiber(g, m - h, m + h, op, termsAt, false) : null
      if (whole && whole.none === 'range') none = 'nowhere'
    }
  }
  return { points, spans, unsure: doubt, breaks: marks.flatMap((m) => (m.kind === 'pole' || m.kind === 'jump' || m.kind === 'edge' ? [{ t: m.t, kind: m.kind }] : [])), none }
}

/** a〜b の中の、一番きりのよい数（分母の小さい分数。連分数） */
export function simplest(a: number, b: number): number {
  if (a <= 0 && b >= 0) return 0
  if (b < 0) return -simplest(-b, -a)
  // a = [n0; n1, …] を b と同じ間だけたどる
  let [p0, q0, p1, q1] = [0, 1, 1, 0]
  let [x, y] = [a, b]
  for (let k = 0; k < 40; k++) {
    const n = Math.floor(x)
    if (n < Math.floor(y) || x === n) {
      const m = x === n ? n : n + 1
      return (m * p1 + p0) / (m * q1 + q0)
    }
    ;[p0, q0, p1, q1] = [p1, q1, n * p1 + p0, n * q1 + q0]
    ;[x, y] = [1 / (y - n), 1 / (x - n)]
  }
  return (a + b) / 2
}
