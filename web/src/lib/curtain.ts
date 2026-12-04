// 線積分の幕（文書 12 の IV4・2.4）: 値の色の曲線の節の列（位置と値）から帯の形の幕を作り、長さを変えずに広げる。
// 画面にも計算エンジンにも依らない計算（Viewer.ts が使う）。
//
// 幕: 底の頂点 B_k（曲線の節）、上の頂点 B_k + h_k e（e は幕を立てる向きの単位ベクトル。曲線が乗っている平面 Π に垂直）。
// 広げる（μ ∈ [0, 1]。0 が元の幕、1 がまっすぐ）: 区間 k の長さ ℓ_k はそのままに、Π の中の向きの角度 θ_k を (1 − μ) θ_k + μ θ* にして、
// 始点から順に足していく（P_{k+1} = P_k + ℓ_k (cos θ d₁ + sin θ d₂)）。e ⊥ Π なので、どの μ でも四角形の面積 ½(h_k + h_{k+1}) ℓ_k は
// 変わらない（動いている間ずっと、幕の面積 = 積分の値）。曲がりは (1 − μ) 倍になる（円は半径 1/(1 − μ) 倍の弧になりながら開く）。

export type V3 = [number, number, number]

/** 幕の 1 本の走り（つながった節の列） */
export interface CurtainRun {
  /** 底の節の位置（3K 個） */
  base: Float64Array
  /** 節ごとの高さ（K 個） */
  h: Float64Array
  /** 走りの始点からの折れ線の長さの累積（K 個。s[0] = 0） */
  s: Float64Array
  /** 区間ごとの長さ ℓ_k（K − 1 個） */
  l: Float64Array
  /** 区間ごとの、平面 Π の中の向きの角度（d₁ から d₂ の向きに測り、前の区間から続けて巻き戻したもの。K − 1 個） */
  theta: Float64Array
}

/** 節の列から作った幕 */
export interface Curtain {
  /** 走り（曲線の続く所ごと。離れた所・値の無い所で分かれる） */
  runs: CurtainRun[]
  /** 幕を立てる向き（単位ベクトル） */
  e: V3
  /** 平面 Π（法線 e）の中の直交する単位ベクトル（d₂ = e × d₁） */
  d1: V3
  d2: V3
  /** 折れ線の長さの合計（全部の走り） */
  length: number
  /** 幕の面積（符号付き）Σ ½(h_k + h_{k+1}) ℓ_k。積分の値と比べられる */
  area: number
}

/** 広げた先（D10）: 軸の始点 p* と向き d*（Π に射影して長さ 1 にして使う） */
export interface UnrollTarget {
  origin: V3
  dir: V3
}

/** 幕の節の配置（倍精度）。節 k の底と上の点・弧長（走りをつないだ通しの値）・高さ */
export interface CurtainLayout {
  bottom: Float64Array
  top: Float64Array
  s: Float64Array
  h: Float64Array
  /** 節ごとの法線（3D は面の向き d̂ × e、flat は e） */
  normals: Float64Array
  /** 走りごとの節の数（upTo で切った後） */
  counts: number[]
}

/** 幕のメッシュ（頂点 2k が節 k の底、2k + 1 が上） */
export interface CurtainMesh {
  positions: Float32Array
  normals: Float32Array
  indices: Uint32Array
  /** 格子用の座標 (s, 0 か 1, 高さ)（底は (s, 0, 0)、上は (s, 1, h)）: s の格子線が弧長の目盛り、高さの格子線が等高線になり、高さの色がそのまま効く */
  gridCoords: Float32Array
  /** 上の縁・底の縁の線（節ごとの点。走りの間は NaN） */
  top: Float32Array
  bottom: Float32Array
}

const TAU = 2 * Math.PI

/** 角度を (−π, π] に直す（ちょうど ±π は +π にそろえる。6 章） */
export function wrapAngle(x: number): number {
  let y = x % TAU
  if (y > Math.PI) y -= TAU
  else if (y <= -Math.PI) y += TAU
  return y
}

const dot = (a: ArrayLike<number>, b: ArrayLike<number>) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
function unit(a: V3): V3 | null {
  const n = Math.hypot(a[0], a[1], a[2])
  return n > 0 && Number.isFinite(n) ? [a[0] / n, a[1] / n, a[2] / n] : null
}

/**
 * 平面 Π（法線 e）の中の直交する単位ベクトル d₁, d₂。e が縦の軸なら d₁ = x̂・d₂ = ŷ。そうでなければ d₁ は x̂ を Π に射影して長さ 1 にしたもの
 * （つぶれるなら ŷ から）、d₂ = e × d₁
 */
export function planeBasis(e: V3): [V3, V3] {
  const from = (a: V3) => unit([a[0] - e[0] * dot(a, e), a[1] - e[1] * dot(a, e), a[2] - e[2] * dot(a, e)])
  const d1 = (Math.hypot(e[1], e[2]) > 1e-6 ? from([1, 0, 0]) : null) ?? from([0, 1, 0]) ?? [1, 0, 0]
  return [d1, cross(e, d1)]
}

/**
 * 値の色の曲線の節の列から幕を作る。points は位置（3 つずつ。続きの間に NaN）、values は節ごとの値（stride おき。計算エンジンの
 * complexValues は 3 つずつの 1 つ目）。
 * - 続きをつなぐ: 端が同じ点（距離が全体の長さの 10⁻⁶ 倍以下）の続きを、1 本の走りにする。計算エンジンは続きを u の順に並べるが、続きの中は
 *   u の大きいほうから並べて返す（core/tests/integral_views.rs で確かめた）ので、端は前後どちら向きでもつなぐ。つないだ向きの多いほうで
 *   走りの向きを決める（続きの順 = 媒介変数の小さいほうから）。続き 1 本だけの走りは、全体で多かった向きにそろえる
 * - 同じ点が続く節は 1 つにする。高さの符号が変わる区間には、1 次式で求めた h = 0 の節を足す（1 つの四角形に正と負が混ざらない。
 *   足した節は折れ線の上なので、長さも台形の面積の和も変わらない）
 */
export function buildCurtain(points: ArrayLike<number>, values: ArrayLike<number>, e: V3, stride = 1): Curtain {
  const ev = unit(e) ?? [0, 0, 1]
  const [d1, d2] = planeBasis(ev)
  const K = Math.floor(points.length / 3)
  // 続き（位置と値が有限な節の列）
  const seqs: number[][] = []
  let cur: number[] = []
  for (let k = 0; k < K; k++) {
    const ok = Number.isFinite(points[3 * k]) && Number.isFinite(points[3 * k + 1]) && Number.isFinite(points[3 * k + 2]) && Number.isFinite(values[k * stride])
    if (ok) cur.push(k)
    else if (cur.length > 0) {
      seqs.push(cur)
      cur = []
    }
  }
  if (cur.length > 0) seqs.push(cur)
  const dist = (a: number, b: number) => Math.hypot(points[3 * a] - points[3 * b], points[3 * a + 1] - points[3 * b + 1], points[3 * a + 2] - points[3 * b + 2])
  let total = 0
  for (const q of seqs) for (let i = 1; i < q.length; i++) total += dist(q[i - 1], q[i])
  const tol = 1e-6 * total
  const near = (a: number, b: number) => dist(a, b) <= tol

  // つなぐ: 走りは head（逆順に積む。先頭へ足した節）と tail（末尾へ足した節）。走りの節の順は head を逆にして tail を続けたもの
  type Chain = { head: number[]; tail: number[]; app: number; pre: number; lastPre: boolean }
  const chains: Chain[] = []
  const first = (c: Chain) => (c.head.length > 0 ? c.head[c.head.length - 1] : c.tail[0])
  const last = (c: Chain) => (c.tail.length > 0 ? c.tail[c.tail.length - 1] : c.head[0])
  for (const q of seqs) {
    const c = chains[chains.length - 1]
    const a = q[0]
    const b = q[q.length - 1]
    const append = () => {
      if (near(last(c), a)) c.tail.push(...q)
      else if (near(last(c), b)) for (let i = q.length - 1; i >= 0; i--) c.tail.push(q[i])
      else return false
      c.app++
      c.lastPre = false
      return true
    }
    const prepend = () => {
      if (near(first(c), b)) for (let i = q.length - 1; i >= 0; i--) c.head.push(q[i])
      else if (near(first(c), a)) c.head.push(...q)
      else return false
      c.pre++
      c.lastPre = true
      return true
    }
    // 閉じた曲線の最後の続きは両方の端に合うので、それまで足してきた側を先に試す
    if (c && (c.lastPre ? prepend() || append() : append() || prepend())) continue
    chains.push({ head: [], tail: [...q], app: 0, pre: 0, lastPre: false })
  }
  const votes = chains.reduce((n, c) => n + c.pre - c.app, 0)

  const runs: CurtainRun[] = []
  let length = 0
  let area = 0
  for (const c of chains) {
    const order = [...c.head.reverse(), ...c.tail]
    if (c.pre > c.app || (c.pre === c.app && votes > 0)) order.reverse()
    // 同じ点が続く節は 1 つに
    const pos: number[] = []
    const hs: number[] = []
    let prev = -1
    for (const k of order) {
      if (prev >= 0 && near(prev, k)) continue
      pos.push(points[3 * k], points[3 * k + 1], points[3 * k + 2])
      hs.push(values[k * stride])
      prev = k
    }
    // 高さの符号が変わる区間に h = 0 の節を足す
    const P: number[] = [pos[0], pos[1], pos[2]]
    const H: number[] = [hs[0]]
    for (let i = 1; i < hs.length; i++) {
      const h0 = hs[i - 1]
      const h1 = hs[i]
      if (h0 * h1 < 0) {
        const f = h0 / (h0 - h1)
        for (let a = 0; a < 3; a++) P.push(pos[3 * (i - 1) + a] + f * (pos[3 * i + a] - pos[3 * (i - 1) + a]))
        H.push(0)
      }
      P.push(pos[3 * i], pos[3 * i + 1], pos[3 * i + 2])
      H.push(h1)
    }
    const n = H.length
    if (n < 2) continue
    const run: CurtainRun = {
      base: new Float64Array(P),
      h: new Float64Array(H),
      s: new Float64Array(n),
      l: new Float64Array(n - 1),
      theta: new Float64Array(n - 1),
    }
    let t = 0
    for (let k = 0; k + 1 < n; k++) {
      const dx = P[3 * k + 3] - P[3 * k]
      const dy = P[3 * k + 4] - P[3 * k + 1]
      const dz = P[3 * k + 5] - P[3 * k + 2]
      const l = Math.hypot(dx, dy, dz)
      run.l[k] = l
      run.s[k + 1] = run.s[k] + l
      area += 0.5 * (H[k] + H[k + 1]) * l
      // 平面 Π の中の向き。前の区間から (−π, π] の差で足して、±π をまたいでも飛ばない
      const raw = Math.atan2(dx * d2[0] + dy * d2[1] + dz * d2[2], dx * d1[0] + dy * d1[1] + dz * d1[2])
      t = k === 0 ? wrapAngle(raw) : t + wrapAngle(raw - t)
      run.theta[k] = t
    }
    length += run.s[n - 1]
    runs.push(run)
  }
  return { runs, e: ev, d1, d2, length, area }
}

/**
 * 広げた先（D10・IV5）: inPlane（曲線が座標の平面の上。2D・z = c・y = c・x = c の平面）なら、平面の中の座標軸の上に並べる。
 * z = c・y = c の平面（2D も）は横の軸 x の上に向き x̂、x = c の平面は（x 軸が平面に無いので）y 軸の上に向き ŷ。
 * 始点の並べる軸の座標は、原点が表示範囲に入っていれば 0、入っていなければ小さいほうの端。幕を立てる向きの座標は曲線の平面の高さ
 * （始点の B₀ · e）、残りの座標は 0 を表示範囲に収めた値（z = c の平面なら y、y = c・x = c の平面なら z）。
 * inPlane でない（斜めの平面）・幕を立てる向きが座標軸でない・節が無いなら null（走りごとに、始点の接線の向きに広げる）
 */
export function unrollTarget(c: Curtain, inPlane: boolean, lo: V3, hi: V3): UnrollTarget | null {
  if (!inPlane || c.runs.length === 0) return null
  const k = [0, 1, 2].find((a) => Math.abs(c.e[a]) > 1 - 1e-9)
  if (k === undefined) return null
  // 並べる軸と、残りの座標
  const along = k === 0 ? 1 : 0
  const other = k === 2 ? 1 : 2
  const B = c.runs[0].base
  const origin: V3 = [0, 0, 0]
  origin[along] = lo[along] <= 0 && 0 <= hi[along] ? 0 : lo[along]
  origin[k] = B[k]
  origin[other] = Math.min(hi[other], Math.max(lo[other], 0))
  const dir: V3 = [0, 0, 0]
  dir[along] = 1
  return { origin, dir }
}

/** 走りごとの節の数・切り口（最後の区間の割合）・前の走りの長さの和 */
type Plan = { run: CurtainRun; n: number; frac: number; S: number }[]

/** upTo（弧長の割合）で切った後の、走りごとの節の数 */
function planOf(c: Curtain, upTo: number): { plan: Plan; N: number } {
  const cut = upTo >= 1 ? Infinity : Math.max(0, upTo) * c.length
  const plan: Plan = []
  let S = 0
  let N = 0
  for (const run of c.runs) {
    if (cut <= S) break
    const K = run.h.length
    const len = run.s[K - 1]
    const local = cut - S
    if (local >= len) plan.push({ run, n: K, frac: 1, S })
    else {
      let k = 0
      while (k + 2 < K && run.s[k + 1] < local) k++
      plan.push({ run, n: k + 2, frac: run.l[k] > 0 ? (local - run.s[k]) / run.l[k] : 0, S })
    }
    N += plan[plan.length - 1].n
    S += len
  }
  return { plan, N }
}

/**
 * 節の配置を書き込む先。節 i の底は pos[stride i …]、上は top[stride i + topOff …]、法線は nrm[stride i …]（dup なら nrm[stride i + 3 …] にも）、
 * 弧長と高さは s[i]・h[i]
 */
interface Dest {
  pos: Float32Array | Float64Array
  top: Float32Array | Float64Array
  nrm: Float32Array | Float64Array
  stride: number
  topOff: number
  dup: boolean
  s: Float64Array
  h: Float64Array
}

/**
 * 幕の節の配置（倍精度）を、広げる割合 mu（0〜1）・広げた先 target・2D 表示か flat・弧長の割合 upTo（0〜1。そこで切る）で求める。
 * - 走り j の始点は (1 − μ) B₀⁽ʲ⁾ + μ (p* + S_j d*)（S_j は前の走りの長さの和）。target が null（座標の平面でない平面・D10）なら、
 *   走りごとに自分の始点と始点の接線の向き（p* = B₀⁽ʲ⁾・θ* = θ₀⁽ʲ⁾）
 * - θ* は始点の向き θ₀ にいちばん近い値にとる（始まりの区間は短い向きに回る。ちょうど逆向きなら +π の側）
 * - μ = 0 は入力の位置をそのまま使う（式を通さない。丸めで動かさない）
 * - flat（2D 表示）: 上の点は P_k + μ h_k n_k（n_k は、となりの 2 区間の向きの平均を Π の中で左へ 90° 回したもの）。μ = 0 は曲線、μ = 1 はグラフの下の面積
 * - upTo: 弧長（全部の走りをつないだ長さ）の割合 upTo までで切り、切り口に 1 次式で求めた節を足す
 */
export function curtainLayout(c: Curtain, mu: number, target: UnrollTarget | null, flat: boolean, upTo = 1): CurtainLayout {
  const { plan, N } = planOf(c, upTo)
  const out: CurtainLayout = {
    bottom: new Float64Array(3 * N),
    top: new Float64Array(3 * N),
    s: new Float64Array(N),
    h: new Float64Array(N),
    normals: new Float64Array(3 * N),
    counts: plan.map((p) => p.n),
  }
  place(c, plan, mu, target, flat, { pos: out.bottom, top: out.top, nrm: out.normals, stride: 3, topOff: 0, dup: false, s: out.s, h: out.h })
  return out
}

/** 節の配置を dest に書き込む（curtainLayout・curtainMesh の中身） */
function place(c: Curtain, plan: Plan, mu: number, target: UnrollTarget | null, flat: boolean, dest: Dest) {
  const m = Math.min(1, Math.max(0, Number.isFinite(mu) ? mu : 0))
  const { e, d1, d2 } = c
  const { pos, top, nrm, stride, topOff, dup } = dest
  // 広げた先の向き（Π に射影した d* の角度）
  const tdir = target ? unit([target.dir[0] - e[0] * dot(target.dir, e), target.dir[1] - e[1] * dot(target.dir, e), target.dir[2] - e[2] * dot(target.dir, e)]) : null
  const thetaTarget = tdir ? Math.atan2(dot(tdir, d2), dot(tdir, d1)) : 0
  let o = 0
  for (const { run, n, frac, S: Sj } of plan) {
    const B = run.base
    const th0 = run.theta[0]
    const tS = tdir ? th0 + wrapAngle(thetaTarget - th0) : th0
    // 始点 P₀ = (1 − μ) B₀ + μ p*
    let px = B[0]
    let py = B[1]
    let pz = B[2]
    if (tdir && m > 0) {
      const cs = Math.cos(tS)
      const sn = Math.sin(tS)
      px = (1 - m) * B[0] + m * (target!.origin[0] + Sj * (cs * d1[0] + sn * d2[0]))
      py = (1 - m) * B[1] + m * (target!.origin[1] + Sj * (cs * d1[1] + sn * d2[1]))
      pz = (1 - m) * B[2] + m * (target!.origin[2] + Sj * (cs * d1[2] + sn * d2[2]))
    }
    // 区間の向き（平面 Π の中の単位ベクトルの d₁・d₂ の成分）。前の区間の向き（cp, sp）と、次の区間の向き（cn, sn）
    let cp = NaN
    let sp = NaN
    for (let k = 0; k < n; k++) {
      const q = stride * (o + k)
      const cutNode = k === n - 1 && frac < 1
      // 底の点
      let bx = px
      let by = py
      let bz = pz
      if (m === 0) {
        if (cutNode) {
          const i = 3 * (k - 1)
          bx = B[i] + frac * (B[i + 3] - B[i])
          by = B[i + 1] + frac * (B[i + 4] - B[i + 1])
          bz = B[i + 2] + frac * (B[i + 5] - B[i + 2])
        } else {
          bx = B[3 * k]
          by = B[3 * k + 1]
          bz = B[3 * k + 2]
        }
      }
      const h = cutNode ? run.h[k - 1] + frac * (run.h[k] - run.h[k - 1]) : run.h[k]
      dest.s[o + k] = Sj + (cutNode ? run.s[k - 1] + frac * run.l[k - 1] : run.s[k])
      dest.h[o + k] = h
      // 次の区間の向き。μ = 0 は節の差から（三角関数を使わない）、μ > 0 は混ぜた角度 (1 − μ) θ_k + μ θ*。
      // 次の底の点は、ここから長さ ℓ_k（切り口なら frac ℓ_k）
      let cn = cp
      let sn = sp
      if (k + 1 < n) {
        if (m === 0) {
          const i = 3 * k
          const dx = B[i + 3] - B[i]
          const dy = B[i + 4] - B[i + 1]
          const dz = B[i + 5] - B[i + 2]
          const a1 = dx * d1[0] + dy * d1[1] + dz * d1[2]
          const a2 = dx * d2[0] + dy * d2[1] + dz * d2[2]
          const r = Math.sqrt(a1 * a1 + a2 * a2)
          if (r > 0) {
            cn = a1 / r
            sn = a2 / r
          } else if (Number.isNaN(cp)) {
            cn = 1
            sn = 0
          }
        } else {
          const T = (1 - m) * run.theta[k] + m * tS
          cn = Math.cos(T)
          sn = Math.sin(T)
          const l = k + 2 === n && frac < 1 ? frac * run.l[k] : run.l[k]
          px += l * (cn * d1[0] + sn * d2[0])
          py += l * (cn * d1[1] + sn * d2[1])
          pz += l * (cn * d1[2] + sn * d2[2])
        }
      }
      // 節の向き: となりの 2 区間の向きの平均（端は 1 つだけ。ちょうど折り返す所は次の区間の向き）
      let ca = cn
      let sa = sn
      if (!Number.isNaN(cp) && k + 1 < n) {
        const ax = cp + cn
        const ay = sp + sn
        const r = Math.sqrt(ax * ax + ay * ay)
        if (r > 1e-9) {
          ca = ax / r
          sa = ay / r
        }
      }
      pos[q] = bx
      pos[q + 1] = by
      pos[q + 2] = bz
      let nx: number, ny: number, nz: number
      if (flat) {
        // 2D 表示: 平面の中で底に垂直な向き（左へ 90°）に μ h
        const w = m * h
        top[q + topOff] = bx + w * (-sa * d1[0] + ca * d2[0])
        top[q + topOff + 1] = by + w * (-sa * d1[1] + ca * d2[1])
        top[q + topOff + 2] = bz + w * (-sa * d1[2] + ca * d2[2])
        nx = e[0]
        ny = e[1]
        nz = e[2]
      } else {
        top[q + topOff] = bx + h * e[0]
        top[q + topOff + 1] = by + h * e[1]
        top[q + topOff + 2] = bz + h * e[2]
        // 面の向き d̂ × e = sin a d₁ − cos a d₂（三角形の向きもこれにそろえる）
        nx = sa * d1[0] - ca * d2[0]
        ny = sa * d1[1] - ca * d2[1]
        nz = sa * d1[2] - ca * d2[2]
      }
      nrm[q] = nx
      nrm[q + 1] = ny
      nrm[q + 2] = nz
      if (dup) {
        nrm[q + 3] = nx
        nrm[q + 4] = ny
        nrm[q + 5] = nz
      }
      cp = cn
      sp = sn
    }
    o += n
  }
}

/** 弧長と高さの使い回しの入れ物（curtainMesh の中だけで使う） */
let scratch: Float64Array | null = null
/** 切らない（upTo = 1）幕の、格子用の座標と三角形（μ に依らないので、幕ごとに 1 回だけ作る。外では書き換えない） */
const fixedParts = new WeakMap<Curtain, { gridCoords: Float32Array; indices: Uint32Array }>()

/**
 * 幕のメッシュ（頂点 2k が節 k の底、2k + 1 が上。区間ごとに 2 つの三角形）。三角形の向きは高さの符号によらず面の向き（3D は d̂ × e、
 * flat は e）にそろえる（負の所が裏向きに暗くならないように）。μ・target・flat・upTo は curtainLayout と同じ。
 * 切らない幕（upTo = 1）の gridCoords・indices は、同じ幕なら同じ配列を返す（μ に依らない）
 */
export function curtainMesh(c: Curtain, mu: number, target: UnrollTarget | null, flat: boolean, upTo = 1): CurtainMesh {
  const { plan, N } = planOf(c, upTo)
  if (!scratch || scratch.length < 2 * N) scratch = new Float64Array(Math.max(2 * N, 2 * (scratch?.length ?? 0)))
  const sArr = scratch.subarray(0, N)
  const hArr = scratch.subarray(N, 2 * N)
  const positions = new Float32Array(6 * N)
  const normals = new Float32Array(6 * N)
  place(c, plan, mu, target, flat, { pos: positions, top: positions, nrm: normals, stride: 6, topOff: 3, dup: true, s: sArr, h: hArr })
  const runs = plan.length
  // 縁の線（上と底。走りの間は NaN）
  const edge = runs > 0 ? 3 * (N + runs - 1) : 0
  const topLine = new Float32Array(edge)
  const bottomLine = new Float32Array(edge)
  let o = 0
  let w = 0
  for (const { n } of plan) {
    if (o > 0) {
      topLine[w] = topLine[w + 1] = topLine[w + 2] = NaN
      bottomLine[w] = bottomLine[w + 1] = bottomLine[w + 2] = NaN
      w += 3
    }
    for (let k = 0; k < n; k++) {
      const v = 6 * (o + k)
      bottomLine[w] = positions[v]
      bottomLine[w + 1] = positions[v + 1]
      bottomLine[w + 2] = positions[v + 2]
      topLine[w] = positions[v + 3]
      topLine[w + 1] = positions[v + 4]
      topLine[w + 2] = positions[v + 5]
      w += 3
    }
    o += n
  }
  const whole = upTo >= 1
  const cached = whole ? fixedParts.get(c) : undefined
  if (cached && cached.gridCoords.length === 6 * N) return { positions, normals, indices: cached.indices, gridCoords: cached.gridCoords, top: topLine, bottom: bottomLine }
  const gridCoords = new Float32Array(6 * N)
  for (let k = 0; k < N; k++) {
    const v = 6 * k
    gridCoords[v] = gridCoords[v + 3] = sArr[k]
    gridCoords[v + 4] = 1
    gridCoords[v + 5] = hArr[k]
  }
  const indices = new Uint32Array(Math.max(0, 6 * (N - runs)))
  o = 0
  let t = 0
  for (const { n } of plan) {
    for (let k = 0; k + 1 < n; k++) {
      const b0 = 2 * (o + k)
      const t0 = b0 + 1
      const b1 = b0 + 2
      const t1 = b0 + 3
      if (hArr[o + k] + hArr[o + k + 1] >= 0) {
        indices[t++] = b0
        indices[t++] = b1
        indices[t++] = t1
        indices[t++] = b0
        indices[t++] = t1
        indices[t++] = t0
      } else {
        indices[t++] = b0
        indices[t++] = t1
        indices[t++] = b1
        indices[t++] = b0
        indices[t++] = t0
        indices[t++] = t1
      }
    }
    o += n
  }
  if (whole) fixedParts.set(c, { gridCoords, indices })
  return { positions, normals, indices, gridCoords, top: topLine, bottom: bottomLine }
}
