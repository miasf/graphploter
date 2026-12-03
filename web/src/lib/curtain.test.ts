// 線積分の幕（文書 12 の IV4）: 節の列から幕を作り、長さを変えずに広げる計算の物差し。
// 節はテストの中で式から作る（計算エンジンは呼ばない。続きの並び方は core/tests/integral_views.rs で確かめた形をまねる）
import { buildCurtain, curtainLayout, curtainMesh, unrollTarget, type Curtain, type UnrollTarget, type V3 } from './curtain.ts'

function check(name: string, ok: boolean, detail: unknown = '') {
  if (!ok) throw new Error(`${name}: ${typeof detail === 'string' ? detail : JSON.stringify(detail)}`)
}
const close = (name: string, a: number, b: number, tol: number) => check(name, Math.abs(a - b) <= tol, `${a}（正しくは ${b}、差 ${Math.abs(a - b)}）`)

/** 曲線 r(u)（u ∈ [a, b] を n 節）と高さ h(u) の節（位置 3 つずつ・高さ） */
function nodes(r: (u: number) => V3, h: (u: number) => number, a: number, b: number, n: number) {
  const pts: number[] = []
  const hs: number[] = []
  for (let k = 0; k < n; k++) {
    const u = a + ((b - a) * k) / (n - 1)
    pts.push(...r(u))
    hs.push(h(u))
  }
  return { pts, hs }
}

/**
 * 節の列を、端を重ねた m 本の続きに分けて NaN で区切る（計算エンジンの値の色の曲線と同じ形）。
 * reversed なら続きの中を逆向きに並べる（計算エンジンは、続きごとに u の大きいほうから並べて返す）。skip は、その続きの始まりを何節か飛ばす（離れた所）
 */
function split(pts: number[], hs: number[], m: number, reversed: boolean, skip?: { at: number; count: number }) {
  const n = hs.length
  const P: number[] = []
  const H: number[] = []
  for (let i = 0; i < m; i++) {
    let lo = Math.round(((n - 1) * i) / m)
    const hi = Math.round(((n - 1) * (i + 1)) / m)
    if (skip && skip.at === i) lo += skip.count
    const idx: number[] = []
    for (let k = lo; k <= hi; k++) idx.push(k)
    if (reversed) idx.reverse()
    if (i > 0) {
      P.push(NaN, NaN, NaN)
      H.push(NaN)
    }
    for (const k of idx) {
      P.push(pts[3 * k], pts[3 * k + 1], pts[3 * k + 2])
      H.push(hs[k])
    }
  }
  return { P, H }
}

const Z: V3 = [0, 0, 1]
const dist = (a: ArrayLike<number>, i: number, b: ArrayLike<number>, j: number) =>
  Math.hypot(a[3 * i] - b[3 * j], a[3 * i + 1] - b[3 * j + 1], a[3 * i + 2] - b[3 * j + 2])
const sub = (a: ArrayLike<number>, i: number, b: ArrayLike<number>, j: number): V3 => [a[3 * i] - b[3 * j], a[3 * i + 1] - b[3 * j + 1], a[3 * i + 2] - b[3 * j + 2]]
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const len = (a: V3) => Math.hypot(a[0], a[1], a[2])

/** 走りごとの区間の長さ（Curtain が覚えている ℓ_k を、走りの順に全部） */
const segLengths = (c: Curtain) => c.runs.flatMap((r) => Array.from(r.l))

/**
 * 組み立てた幕（倍精度の配置）の、区間の長さ（走りの順）と、三角形の面積の和（符号付き: 四角形の高さの符号）。
 * 三角形は curtainMesh の頂点番号（2k が節 k の底、2k + 1 が上）を使う
 */
function measure(c: Curtain, mu: number, target: UnrollTarget | null, flat = false, upTo = 1) {
  const lay = curtainLayout(c, mu, target, flat, upTo)
  const mesh = curtainMesh(c, mu, target, flat, upTo)
  const lengths: number[] = []
  let o = 0
  for (const n of lay.counts) {
    for (let k = o; k < o + n - 1; k++) lengths.push(dist(lay.bottom, k + 1, lay.bottom, k))
    o += n
  }
  const vert = (v: number) => (v % 2 === 0 ? { a: lay.bottom, i: v / 2 } : { a: lay.top, i: (v - 1) / 2 })
  let area = 0
  for (let t = 0; t < mesh.indices.length; t += 3) {
    const [p, q, r] = [vert(mesh.indices[t]), vert(mesh.indices[t + 1]), vert(mesh.indices[t + 2])]
    const A = 0.5 * len(cross(sub(q.a, q.i, p.a, p.i), sub(r.a, r.i, p.a, p.i)))
    // 三角形の高さの符号（頂点のうち高さが 0 でないもの）
    const hs = [p, q, r].map((x) => lay.h[x.i])
    const sign = hs.some((h) => h < 0) ? -1 : 1
    area += sign * A
  }
  return { lay, mesh, lengths, area }
}

// ---- 半円（節 1,538 個・h = cos²u + sin u）----
const semi = nodes((u) => [Math.cos(u), Math.sin(u), 0], (u) => Math.cos(u) ** 2 + Math.sin(u), 0, Math.PI, 1538)

// つなぐ: 154 本の続き（端を重ねる）に分けて渡すと、走りが 1 本（続きの中が逆向きでも）。向きは u の小さいほうから
for (const reversed of [false, true]) {
  const { P, H } = split(semi.pts, semi.hs, 154, reversed)
  const c = buildCurtain(P, H, Z)
  check(`半円の走りの数（逆向き ${reversed}）`, c.runs.length === 1, c.runs.length)
  const r = c.runs[0]
  check(`半円の節の数（重なった端は 1 つ。逆向き ${reversed}）`, r.h.length === 1538, r.h.length)
  check(`半円の始点は u = 0（逆向き ${reversed}）`, r.base[0] === 1 && r.base[1] === 0, Array.from(r.base.slice(0, 3)))
  close(`半円の長さ（逆向き ${reversed}）`, c.length, Math.PI, 1e-5)
  close(`半円の面積（逆向き ${reversed}）`, c.area, Math.PI / 2 + 2, 1e-5)
  // 途中に離れた所を 1 つ入れると 2 本
  const g = split(semi.pts, semi.hs, 154, reversed, { at: 77, count: 3 })
  check(`離れた所で 2 本（逆向き ${reversed}）`, buildCurtain(g.P, g.H, Z).runs.length === 2, buildCurtain(g.P, g.H, Z).runs.length)
  // 最後の続きだけが離れた走り（続き 1 本だけの走り）も、ほかの走りと同じ向き（u の小さいほうから。x = cos u が減る向き）
  const lone = buildCurtain(...(() => { const s = split(semi.pts, semi.hs, 154, reversed, { at: 153, count: 2 }); return [s.P, s.H] as const })(), Z)
  const r2 = lone.runs[1]
  check(`続き 1 本の走りの向き（逆向き ${reversed}）`, lone.runs.length === 2 && r2.base[0] > r2.base[3 * (r2.h.length - 1)], lone.runs.map((r) => r.base[0]))
}
// 計算エンジンの値は点ごとに 3 つずつ（1 つ目が値）: stride で読む
{
  const { P, H } = split(semi.pts, semi.hs, 154, true)
  const H3 = H.flatMap((h) => [h, 0, 0])
  const c = buildCurtain(new Float32Array(P), new Float32Array(H3), Z, 3)
  check('値を 3 つずつ読む', c.runs.length === 1 && c.runs[0].h.length === 1538, c.runs.map((r) => r.h.length))
  close('値を 3 つずつ読んだ面積', c.area, Math.PI / 2 + 2, 1e-5)
}

const semiC = buildCurtain(...(() => { const s = split(semi.pts, semi.hs, 154, true); return [s.P, s.H] as const })(), Z)
const L = semiC.length
const axis: UnrollTarget = { origin: [0, 0, 0], dir: [1, 0, 0] }

// どの μ でも（3D）: 区間の長さが ℓ_k のまま（10⁻¹² L）、三角形の面積の和（符号付き）が area のまま（10⁻⁹）
for (const target of [axis, null, { origin: [0.5, -2, 0], dir: [1, 1, 0] } as UnrollTarget]) {
  for (const mu of [0, 0.25, 0.5, 0.75, 1]) {
    const m = measure(semiC, mu, target)
    const want = segLengths(semiC)
    check(`区間の数（μ = ${mu}）`, m.lengths.length === want.length, [m.lengths.length, want.length])
    const worst = Math.max(...m.lengths.map((l, k) => Math.abs(l - want[k])))
    check(`区間の長さ（μ = ${mu}、${target ? JSON.stringify(target.dir) : 'null'}）`, worst <= 1e-12 * L, worst)
    close(`三角形の面積の和（μ = ${mu}、${target ? JSON.stringify(target.dir) : 'null'}）`, m.area, semiC.area, 1e-9)
  }
}

// μ = 0 の底の頂点は入力の節そのもの（差 0）。上の頂点は底 + h e。Float32 の形も入力の節と同じ値
{
  const lay = curtainLayout(semiC, 0, axis, false)
  let worst = 0
  for (let k = 0; k < 1538; k++) worst = Math.max(worst, dist(lay.bottom, k, semi.pts, k))
  check('μ = 0 の底は入力の節', worst === 0, worst)
  const mesh = curtainMesh(semiC, 0, axis, false)
  const f32 = new Float32Array(semi.pts)
  let w32 = 0
  for (let k = 0; k < 1538; k++) w32 = Math.max(w32, Math.abs(mesh.positions[6 * k] - f32[3 * k]) + Math.abs(mesh.positions[6 * k + 1] - f32[3 * k + 1]))
  check('μ = 0 の Float32 の底', w32 === 0, w32)
  let top = 0
  for (let k = 0; k < 1538; k++) top = Math.max(top, Math.abs(lay.top[3 * k + 2] - semi.hs[k]), Math.abs(lay.top[3 * k] - lay.bottom[3 * k]))
  check('μ = 0 の上は底 + h e', top < 1e-15, top)
  // 格子用の座標: 底 (s, 0, 0)、上 (s, 1, h)
  const r = semiC.runs[0]
  check('格子用の座標', mesh.gridCoords[6 * 100] === Math.fround(r.s[100]) && mesh.gridCoords[6 * 100 + 4] === 1 && mesh.gridCoords[6 * 100 + 5] === Math.fround(r.h[100]) && mesh.gridCoords[6 * 100 + 2] === 0, Array.from(mesh.gridCoords.slice(600, 606)))
  // 縁の線: 上の縁と底の縁（節ごと）
  check('縁の線の点の数', mesh.top.length === 3 * 1538 && mesh.bottom.length === 3 * 1538, [mesh.top.length, mesh.bottom.length])
  check('三角形の数は節の数の 2 倍ほど', mesh.indices.length === 3 * 2 * 1537, mesh.indices.length / 3)
}

// μ = 1: 底の頂点が全部 p* + s_k d*（10⁻⁹）、上の頂点がそこから h_k e
for (const target of [axis, { origin: [-1, 2, 0], dir: [1, 1, 0] } as UnrollTarget]) {
  const lay = curtainLayout(semiC, 1, target, false)
  const d = target.dir
  const dn = Math.hypot(d[0], d[1], d[2])
  const r = semiC.runs[0]
  let worst = 0
  let topWorst = 0
  for (let k = 0; k < r.s.length; k++) {
    for (let a = 0; a < 3; a++) {
      worst = Math.max(worst, Math.abs(lay.bottom[3 * k + a] - (target.origin[a] + (r.s[k] * d[a]) / dn)))
      topWorst = Math.max(topWorst, Math.abs(lay.top[3 * k + a] - lay.bottom[3 * k + a] - r.h[k] * Z[a]))
    }
  }
  check(`μ = 1 の底は p* + s d*（${JSON.stringify(d)}）`, worst <= 1e-9, worst)
  check(`μ = 1 の上は底 + h e（${JSON.stringify(d)}）`, topWorst <= 1e-12, topWorst)
}

// ---- 円（1 周）: μ = 0.5 で、となり合う 3 節の外接円の半径が元の 2 倍 ----
/** 3 点の外接円の半径 */
function circumradius(a: ArrayLike<number>, i: number, j: number, k: number) {
  const x = dist(a, i, a, j)
  const y = dist(a, j, a, k)
  const z = dist(a, k, a, i)
  const s = len(cross(sub(a, j, a, i), sub(a, k, a, i))) / 2
  return (x * y * z) / (4 * s)
}
/** 区間ごとの向きの変わり（平面 xy の中の、となりの区間との角度の差。(−π, π]） */
function turns(a: ArrayLike<number>, n: number) {
  const out: number[] = []
  for (let k = 1; k + 1 < n; k++) {
    const t0 = Math.atan2(a[3 * k + 1] - a[3 * k - 2], a[3 * k] - a[3 * k - 3])
    const t1 = Math.atan2(a[3 * k + 4] - a[3 * k + 1], a[3 * k + 3] - a[3 * k])
    let d = (t1 - t0) % (2 * Math.PI)
    if (d > Math.PI) d -= 2 * Math.PI
    if (d <= -Math.PI) d += 2 * Math.PI
    out.push(d)
  }
  return out
}
for (const start of [0, Math.PI / 2, Math.PI]) {
  // start = π/2 は左向きに始まる円、π は下向き（atan2 の ±π をまたぐ所が途中にある）
  const circ = nodes((u) => [Math.cos(u), Math.sin(u), 0], () => 1, start, start + 2 * Math.PI, 2001)
  const { P, H } = split(circ.pts, circ.hs, 200, true)
  const c = buildCurtain(P, H, Z)
  check(`円の走りは 1 本（始まり ${start}）`, c.runs.length === 1 && c.runs[0].h.length === 2001, c.runs.map((r) => r.h.length))
  close(`円の長さ（始まり ${start}）`, c.length, 2 * Math.PI, 1e-5)
  const lay = curtainLayout(c, 0.5, axis, false)
  let worst = 0
  for (let k = 0; k + 2 < 2001; k += 7) worst = Math.max(worst, Math.abs(circumradius(lay.bottom, k, k + 1, k + 2) - 2))
  check(`円の μ = 0.5 の半径は 2 倍（始まり ${start}）`, worst <= 1e-3, worst)
  // 幕が途中で 1 回転しない: となりの区間との角度の差が、どこでも元の半分（atan2 の ±π で 2π 飛ばない）
  const t0 = turns(curtainLayout(c, 0, axis, false).bottom, 2001)
  const t1 = turns(lay.bottom, 2001)
  const jump = Math.max(...t1.map((t, k) => Math.abs(t - 0.5 * t0[k])))
  check(`円の μ = 0.5 の曲がりは元の半分（始まり ${start}）`, jump <= 1e-9, jump)
  // 全体の向きの変わり（巻き戻した角度の和）も半分（2π → π）
  const total = t1.reduce((a, b) => a + b, 0)
  close(`円の μ = 0.5 の向きの変わりの和（始まり ${start}）`, total, Math.PI * (2000 - 1) / 2000, 1e-6)
}

// 折れ線 (u, |u|): 角（90°）が μ で 90°(1 − μ)
{
  const v = nodes((u) => [u, Math.abs(u), 0], () => 1, -1, 1, 201)
  const c = buildCurtain(v.pts, v.hs, Z)
  check('折れ線の長さ', Math.abs(c.length - 2 * Math.SQRT2) < 1e-12, c.length)
  for (const mu of [0, 0.25, 0.5, 0.75, 1]) {
    const lay = curtainLayout(c, mu, axis, false)
    const t = turns(lay.bottom, 201)
    // 角は節 100（u = 0）の所だけ
    close(`折れ線の角（μ = ${mu}）`, t[99], (Math.PI / 2) * (1 - mu), 1e-12)
    check(`折れ線の角のほかはまっすぐ（μ = ${mu}）`, t.every((x, k) => k === 99 || Math.abs(x) < 1e-12), t.filter((x, k) => k !== 99 && Math.abs(x) >= 1e-12))
  }
}

// ちょうど左向きの線分（atan2 が ±π）: 符号付きの 0 によらず、+π の側へそろえて開く（μ = 0.5 で下向き）
for (const y of [0, -0]) {
  const line = { pts: [0, y, 0, -1, y, 0, -2, y, 0], hs: [1, 1, 1] }
  const lay = curtainLayout(buildCurtain(line.pts, line.hs, Z), 0.5, axis, false)
  const dx = lay.bottom[3] - lay.bottom[0]
  const dy = lay.bottom[4] - lay.bottom[1]
  check(`左向きの線分は下へ開く（y = ${Object.is(y, -0) ? '−0' : '0'}）`, Math.abs(dx) < 1e-12 && Math.abs(dy + 1) < 1e-12, [dx, dy])
}

// ---- 符号: 直線の上の h = sin 20u（0 ≤ u ≤ 3）----
{
  const w = nodes((u) => [u, 0, 0], (u) => Math.sin(20 * u), 0, 3, 1230)
  const c = buildCurtain(w.pts, w.hs, Z)
  const r = c.runs[0]
  let mixed = 0
  for (let k = 0; k + 1 < r.h.length; k++) if (r.h[k] * r.h[k + 1] < 0) mixed++
  check('正と負が混ざる四角形は 0 個', mixed === 0, mixed)
  // 変わり目（u = kπ/20、k = 1〜19）に h = 0 の節を足した
  check('h = 0 の節を足した', r.h.length === 1230 + 19, r.h.length)
  close('sin 20u の面積', c.area, (1 - Math.cos(60)) / 20, 1e-4)
  const m = measure(c, 0.5, axis)
  close('sin 20u の三角形の面積の和（μ = 0.5）', m.area, c.area, 1e-9)
  // 足した節は、もとの折れ線の上（長さは変わらない）
  close('sin 20u の長さ', c.length, 3, 1e-12)
}

// ---- 2 本の走り: μ = 1 で、2 本目の底が 1 本目の長さの所から始まる。upTo = 0.5 の底の長さが L/2 ----
{
  const a = nodes((u) => [Math.cos(u), Math.sin(u), 0], (u) => 1 + u, 0, Math.PI / 2, 300)
  const b = nodes((u) => [u, -2, 0], () => -0.5, 1, 3, 50)
  const P = [...a.pts, NaN, NaN, NaN, ...b.pts]
  const H = [...a.hs, NaN, ...b.hs]
  const c = buildCurtain(P, H, Z)
  check('2 本の走り', c.runs.length === 2, c.runs.length)
  const L1 = c.runs[0].s[c.runs[0].s.length - 1]
  close('2 本の走りの長さ', c.length, L1 + 2, 1e-12)
  const lay = curtainLayout(c, 1, axis, false)
  check('走りごとの節の数', lay.counts.length === 2 && lay.counts[0] === 300 && lay.counts[1] === 50, lay.counts)
  close('2 本目の始まり（μ = 1）', lay.bottom[3 * 300], L1, 1e-9)
  close('2 本目の始まりの y（μ = 1）', lay.bottom[3 * 300 + 1], 0, 1e-12)
  close('2 本目の終わり（μ = 1）', lay.bottom[3 * 349], c.length, 1e-9)
  // 縁の線は走りの間を NaN で区切る
  const mesh = curtainMesh(c, 1, axis, false)
  check('縁の線の区切り', mesh.top.length === 3 * 351 && Number.isNaN(mesh.top[3 * 300]) && Number.isNaN(mesh.bottom[3 * 300]), mesh.top.length)
  for (const mu of [0, 0.5, 1]) {
    for (const upTo of [0.5, 0.25, 0.9]) {
      const m = measure(c, mu, axis, false, upTo)
      const total = m.lengths.reduce((x, y) => x + y, 0)
      close(`upTo = ${upTo} の底の長さ（μ = ${mu}）`, total, upTo * c.length, 1e-9)
    }
  }
  // upTo の切り口の節の高さは 1 次式（1 本目の途中: h = 1 + u。1 本目は単位円の弧で、弧長 ≈ u）
  const quarter = curtainLayout(c, 0, axis, false, 0.25)
  check('upTo = 0.25 は 1 本目の途中まで', quarter.counts.length === 1, quarter.counts)
  const n = quarter.counts[0]
  const uCut = 0.25 * c.length
  close('upTo の切り口の高さ', quarter.h[n - 1], 1 + uCut, 1e-5)
  close('upTo の切り口の位置', quarter.bottom[3 * (n - 1)], Math.cos(uCut), 1e-5)
  // upTo = 0.5 は 2 本目の途中まで（2 本目は u = 1 + (L/2 − L1) で切る）
  const half = curtainLayout(c, 0, axis, false, 0.5)
  check('upTo = 0.5 は 2 本目の途中まで', half.counts.length === 2 && half.counts[0] === 300 && half.counts[1] < 50, half.counts)
  close('upTo = 0.5 の切り口', half.bottom[3 * (300 + half.counts[1] - 1)], 1 + (0.5 * c.length - L1), 1e-12)
  check('upTo = 0 は何も無い', curtainLayout(c, 0, axis, false, 0).counts.length === 0 && curtainMesh(c, 0.5, axis, false, 0).indices.length === 0, '')
  // 2D（flat）: μ = 0 は上の頂点が底と同じ、μ = 1 は横の軸の上の (s, h)
  const f0 = curtainLayout(c, 0, axis, true)
  check('flat の μ = 0 は上 = 底', f0.top.every((v, k) => v === f0.bottom[k]), '')
  const f1 = curtainLayout(c, 1, axis, true)
  let fw = 0
  for (let k = 0; k < 350; k++) fw = Math.max(fw, Math.abs(f1.top[3 * k] - f1.bottom[3 * k]), Math.abs(f1.top[3 * k + 1] - f1.bottom[3 * k + 1] - f1.h[k]))
  check('flat の μ = 1 は (s, h)', fw <= 1e-9, fw)
  // flat の法線は e
  const fm = curtainMesh(c, 0.5, axis, true)
  check('flat の法線は e', fm.normals.every((v, k) => v === (k % 3 === 2 ? 1 : 0)), '')
}

// ---- 平面 y = 2 の上の曲線（e = (0, 1, 0)）: 幕は y の向きに立つ。広げても長さと面積が変わらない ----
{
  const v = nodes((u) => [Math.cos(u), 2, Math.sin(u)], (u) => 1 + Math.cos(u), 0, Math.PI, 400)
  const c = buildCurtain(v.pts, v.hs, [0, 1, 0])
  const lay = curtainLayout(c, 0, null, false)
  close('y = 2 の幕の上は y の向き', lay.top[3 * 10 + 1] - lay.bottom[3 * 10 + 1], v.hs[10], 1e-15)
  for (const mu of [0.3, 1]) {
    const m = measure(c, mu, { origin: [0, 2, 0], dir: [1, 0, 0] })
    close(`y = 2 の幕の面積（μ = ${mu}）`, m.area, c.area, 1e-9)
    const lay1 = curtainLayout(c, mu, { origin: [0, 2, 0], dir: [1, 0, 0] }, false)
    check(`y = 2 の幕の底は平面の上（μ = ${mu}）`, Array.from({ length: 400 }, (_, k) => lay1.bottom[3 * k + 1]).every((y) => Math.abs(y - 2) < 1e-12), '')
  }
  // 始点の接線の向きに広げる（target が null）: 始点は動かない
  const lay1 = curtainLayout(c, 1, null, false)
  check('target が null なら始点は動かない', dist(lay1.bottom, 0, v.pts, 0) === 0, dist(lay1.bottom, 0, v.pts, 0))
}

// ---- IV5: 広げた先（D10）と、広げ終わった図 ----
{
  const lo: V3 = [-5, -5, -5]
  const hi: V3 = [5, 5, 5]
  // 半円（節 1,538 個・計算エンジンと同じく端を重ねた続きの中を逆向きに並べる）・h = cos²u + sin u
  const f = (u: number) => Math.cos(u) ** 2 + Math.sin(u)
  const v = nodes((u) => [Math.cos(u), Math.sin(u), 0], f, 0, Math.PI, 1538)
  const sp = split(v.pts, v.hs, 154, true)
  const c = buildCurtain(sp.P, sp.H, Z)
  check('半円の走りは 1 本', c.runs.length === 1, c.runs.length)
  const t = unrollTarget(c, true, lo, hi)
  check('広げた先は原点から x の向き', JSON.stringify(t) === JSON.stringify({ origin: [0, 0, 0], dir: [1, 0, 0] }), t)
  check('原点が横の範囲の外なら左の端・y は 0 を範囲に収めた値', JSON.stringify(unrollTarget(c, true, [1, 2, -5], [6, 5, 5])?.origin) === JSON.stringify([1, 2, 0]), unrollTarget(c, true, [1, 2, -5], [6, 5, 5]))
  check('横の軸に平行でない平面は null（始点の接線の向き）', unrollTarget(c, false, lo, hi) === null)
  // μ = 1: 底は x 軸の上の 0 ≤ x ≤ π（y = z = 0）、上は (s, 0, f(s))。1 変数の定積分 ∫_0^π cos²s + sin s ds の 3D の図（(s, 0, 0〜f(s))）と重なる
  const lay = curtainLayout(c, 1, t, false)
  const N = lay.h.length
  let worstBase = 0
  let worstTop = 0
  for (let k = 0; k < N; k++) {
    const s = lay.s[k]
    worstBase = Math.max(worstBase, Math.abs(lay.bottom[3 * k] - s), Math.abs(lay.bottom[3 * k + 1]), Math.abs(lay.bottom[3 * k + 2]))
    // 折れ線の長さ s と弧長 u の差は 10⁻⁶ ほど（節が細かい）なので、f(s) と比べる
    worstTop = Math.max(worstTop, Math.abs(lay.top[3 * k] - s), Math.abs(lay.top[3 * k + 1]), Math.abs(lay.top[3 * k + 2] - f(s)))
  }
  check('半円を広げた底は x 軸の上', worstBase < 1e-9, worstBase)
  check('半円を広げた上は (s, 0, cos²s + sin s)', worstTop < 1e-5, worstTop)
  close('半円を広げた底の終わりは x = π', lay.bottom[3 * (N - 1)], Math.PI, 1e-5)
  // 高さが x = π/2（曲線の点 (0, 1)）で 1
  let mid = 0
  for (let k = 0; k < N; k++) if (Math.abs(lay.bottom[3 * k] - Math.PI / 2) < Math.abs(lay.bottom[3 * mid] - Math.PI / 2)) mid = k
  close('x = π/2 の高さが 1', lay.h[mid], 1, 1e-5)
  check('x = π/2 の節は曲線の点 (0, 1)', Math.hypot(v.pts[3 * 769], v.pts[3 * 769 + 1] - 1) < 2e-3, '')
  close('半円を広げても面積は π/2 + 2', measure(c, 1, t).area, Math.PI / 2 + 2, 1e-5)

  // 2D 表示（D12）: μ = 1 の図は、同じ式の 3D の図を正面から見たもの（(s, h) と (s, 0, h)）。面積が積分の値
  const flat = curtainLayout(c, 1, t, true)
  let worstFlat = 0
  for (let k = 0; k < N; k++) {
    worstFlat = Math.max(worstFlat, Math.abs(flat.bottom[3 * k] - lay.bottom[3 * k]), Math.abs(flat.top[3 * k] - lay.top[3 * k]), Math.abs(flat.top[3 * k + 1] - lay.top[3 * k + 2]), Math.abs(flat.top[3 * k + 2]))
  }
  check('2D の μ = 1 は 3D の図を正面から見た形', worstFlat < 1e-9, worstFlat)
  close('2D の μ = 1 の面積が積分の値', measure(c, 1, t, true).area, Math.PI / 2 + 2, 1e-5)
  // 2D の μ = 0 は曲線そのもの（上の点 = 底の点）
  const flat0 = curtainLayout(c, 0, t, true)
  check('2D の μ = 0 は曲線', flat0.top.every((x, i) => x === flat0.bottom[i]), '')

  // 進み具合 50%: 図の式が 0 ≤ t ≤ π/2 になり、節も半分の曲線のもの。広げると長さ L/2 の図
  const vh = nodes((u) => [Math.cos(u), Math.sin(u), 0], f, 0, Math.PI / 2, 769)
  const ch = buildCurtain(vh.pts, vh.hs, Z)
  const layh = curtainLayout(ch, 1, unrollTarget(ch, true, lo, hi), false)
  close('進み具合 50% を広げた底の終わりは x = π/2', layh.bottom[3 * (layh.h.length - 1)], Math.PI / 2, 1e-5)
}
{
  // 円の F · dr（F = (−y, x)）: 高さは F の接線の向きの成分 = 1。広げると高さ 1 の長方形（0 ≤ x ≤ 2π。±5 の箱からはみ出す）
  const v = nodes((u) => [Math.cos(u), Math.sin(u), 0], () => 1, 0, 2 * Math.PI, 2000)
  const c = buildCurtain(v.pts, v.hs, Z)
  const t = unrollTarget(c, true, [-5, -5, -5], [5, 5, 5])
  const lay = curtainLayout(c, 1, t, false)
  const N = lay.h.length
  let worst = 0
  for (let k = 0; k < N; k++) worst = Math.max(worst, Math.abs(lay.bottom[3 * k + 1]), Math.abs(lay.bottom[3 * k + 2]), Math.abs(lay.top[3 * k + 2] - 1))
  check('円の F · dr を広げると高さ 1 の長方形', worst < 1e-9, worst)
  close('長方形の右の端は x = 2π', lay.bottom[3 * (N - 1)], 2 * Math.PI, 1e-5)
  check('長方形は ±5 の箱からはみ出す（切らない。D11）', lay.bottom[3 * (N - 1)] > 5, lay.bottom[3 * (N - 1)])
}
{
  // 平面の上の空間の曲線: z = 1 の平面は横の軸の上（高さ z = 1）、y = 2 の平面は y = 2 のまま（z は 0 を範囲に収めた値）
  const vz = nodes((u) => [Math.cos(u), Math.sin(u), 1], () => 1, 0, Math.PI, 200)
  const cz = buildCurtain(vz.pts, vz.hs, Z)
  check('z = 1 の平面の広げた先', JSON.stringify(unrollTarget(cz, true, [-5, -5, -5], [5, 5, 5])?.origin) === JSON.stringify([0, 0, 1]), unrollTarget(cz, true, [-5, -5, -5], [5, 5, 5]))
  const vy = nodes((u) => [Math.cos(u), 2, Math.sin(u)], () => 1, 0, Math.PI, 200)
  const cy = buildCurtain(vy.pts, vy.hs, [0, 1, 0])
  check('y = 2 の平面の広げた先', JSON.stringify(unrollTarget(cy, true, [-5, -5, 1], [5, 5, 5])?.origin) === JSON.stringify([0, 2, 1]), unrollTarget(cy, true, [-5, -5, 1], [5, 5, 5]))
  // x = 0 の平面（e = x̂）: x 軸は平面に無いので、y 軸の上に向き ŷ（z は 0 を範囲に収めた値）。広げ終わると底は y 軸の上、上は x の向きに h
  const vx = nodes((u) => [0, Math.cos(u), Math.sin(u)], (u) => 1 + Math.cos(u), 0, Math.PI, 400)
  const cx = buildCurtain(vx.pts, vx.hs, [1, 0, 0])
  const tx = unrollTarget(cx, true, [-5, -5, -5], [5, 5, 5])
  check('x = 0 の平面の広げた先', JSON.stringify(tx) === JSON.stringify({ origin: [0, 0, 0], dir: [0, 1, 0] }), tx)
  const lx = curtainLayout(cx, 1, tx, false)
  let wx = 0
  for (let k = 0; k < lx.h.length; k++) {
    wx = Math.max(wx, Math.abs(lx.bottom[3 * k]), Math.abs(lx.bottom[3 * k + 1] - lx.s[k]), Math.abs(lx.bottom[3 * k + 2]), Math.abs(lx.top[3 * k] - lx.h[k]))
  }
  check('x = 0 の平面の幕は y 軸の上に広がる', wx < 1e-9, wx)
  close('x = 0 の平面の幕を広げても面積は同じ', measure(cx, 1, tx).area, cx.area, 1e-9)
  const cs = buildCurtain(vz.pts, vz.hs, [Math.SQRT1_2, -Math.SQRT1_2, 0])
  check('斜めの平面は null', unrollTarget(cs, true, [-5, -5, -5], [5, 5, 5]) === null)
}

// ---- 時間: 節 2,000 個の curtainMesh が 0.2 ms 以内（node）----
{
  const v = nodes((u) => [Math.cos(u), Math.sin(u), 0], (u) => Math.sin(3 * u), 0, 2 * Math.PI, 2000)
  const c = buildCurtain(v.pts, v.hs, Z)
  for (let i = 0; i < 300; i++) curtainMesh(c, (i % 10) / 10, axis, false)
  // 300 回の真ん中を 3 組とって、いちばん短い組（ほかの作業で PC が忙しいときの揺れを避ける）
  const medians: number[] = []
  for (let round = 0; round < 3; round++) {
    const times: number[] = []
    for (let i = 0; i < 300; i++) {
      const t0 = performance.now()
      curtainMesh(c, (i % 10) / 10, axis, false)
      times.push(performance.now() - t0)
    }
    times.sort((a, b) => a - b)
    medians.push(times[times.length >> 1])
  }
  const med = Math.min(...medians)
  console.log(`curtainMesh（節 2,000 個）: 真ん中 ${med.toFixed(4)} ms`)
  check('節 2,000 個の curtainMesh が 0.2 ms 以内', med <= 0.2, med)
}

console.log('curtain.test.ts: ok')
