// 座標系（計画 9 章）: 用意した座標系と、移行のスライダーで位置を混ぜる計算。
// 計算エンジンは、図形を座標の値の空間で作り、頂点ごとに座標系で移した先 T(q) を別の配列で返す。
// 画面側は s（0〜1）で (1 − s) q + s T(q) と混ぜる。s を動かしても式は計算し直さない。

import type { AutoCoordKind, CoordPreset, CoordSystem } from './types'
import { statementName } from './params.ts'

/** 用意した座標系の、式（LaTeX。変数は x, y, z）と作る範囲 */
export const COORD_PRESETS: Record<
  CoordPreset,
  { name: string; map: CoordSystem['map']; ranges: CoordSystem['ranges']; names: [string, string, string]; note: string; follow?: FollowKind[] }
> = {
  cylinder: {
    name: '円柱座標',
    follow: ['radius', 'fixed', 'linear'],
    map: ['r\\cos\\theta', 'r\\sin\\theta', 'z'],
    ranges: [['0', '5'], ['0', '2\\pi'], ['-5', '5']],
    names: ['r', 'theta', 'z'],
    note: '半径 r（x と書いてもよい）、角度 θ（y）、高さ z。2D 表示では極座標',
  },
  sphere: {
    name: '球座標',
    follow: ['radius', 'fixed', 'fixed'],
    map: ['r\\sin\\theta\\cos\\varphi', 'r\\sin\\theta\\sin\\varphi', 'r\\cos\\theta'],
    ranges: [['0', '5'], ['0', '\\pi'], ['0', '2\\pi']],
    names: ['r', 'theta', 'phi'],
    note: '半径 r（x と書いてもよい）、z 軸からの角 θ（y）、xy 平面での角 φ（z）',
  },
  ellipticCylinder: {
    name: '楕円柱座標',
    follow: ['fixed', 'fixed', 'linear'],
    map: ['\\cosh\\mu\\cos\\nu', '\\sinh\\mu\\sin\\nu', 'z'],
    ranges: [['0', '2'], ['0', '2\\pi'], ['-5', '5']],
    names: ['mu', 'nu', 'z'],
    note: 'μ = 一定は楕円、ν = 一定は双曲線（焦点はどちらも (±1, 0)）。2D 表示では楕円座標',
  },
  parabolicCylinder: {
    name: '放物柱座標',
    follow: ['fixed', 'fixed', 'linear'],
    map: ['\\frac{\\sigma^2-\\tau^2}{2}', '\\sigma\\tau', 'z'],
    ranges: [['-3', '3'], ['0', '3'], ['-5', '5']],
    names: ['sigma', 'tau', 'z'],
    note: 'σ = 一定・τ = 一定は、向かい合う放物線（焦点は原点）。2D 表示では放物線座標',
  },
  bipolar: {
    name: '双極座標',
    follow: ['fixed', 'fixed', 'linear'],
    map: ['\\frac{\\sinh\\tau}{\\cosh\\tau-\\cos\\sigma}', '\\frac{\\sin\\sigma}{\\cosh\\tau-\\cos\\sigma}', 'z'],
    ranges: [['0', '2\\pi'], ['-3', '3'], ['-5', '5']],
    names: ['sigma', 'tau', 'z'],
    note: 'τ = 一定は 2 つの焦点 (±1, 0) のどちらかを囲む円（アポロニウスの円）、σ = 一定は 2 つの焦点を通る円。σ = τ = 0 は無限遠に飛ぶ',
  },
  logPolar: {
    name: '対数極座標',
    follow: ['fixed', 'fixed', 'linear'],
    map: ['e^{\\rho}\\cos\\theta', 'e^{\\rho}\\sin\\theta', 'z'],
    ranges: [['-2', '1.5'], ['0', '2\\pi'], ['-5', '5']],
    names: ['rho', 'theta', 'z'],
    note: 'r = e^ρ。等間隔の ρ が、外へ行くほど広がる同心円になる（角度を保つ写像。らせん ρ = θ/5 は等角らせん）',
  },
  parabolic: {
    name: '放物線座標',
    map: ['\\sigma\\tau\\cos\\varphi', '\\sigma\\tau\\sin\\varphi', '\\frac{\\tau^2-\\sigma^2}{2}'],
    ranges: [['0', '2.5'], ['0', '2.5'], ['0', '2\\pi']],
    names: ['sigma', 'tau', 'phi'],
    note: 'σ = 一定は下向き、τ = 一定は上向きの放物面（焦点は原点）。φ は z 軸の周りの角',
  },
  prolate: {
    name: '長球座標',
    map: ['\\sinh\\mu\\sin\\nu\\cos\\varphi', '\\sinh\\mu\\sin\\nu\\sin\\varphi', '\\cosh\\mu\\cos\\nu'],
    ranges: [['0', '1.5'], ['0', '\\pi'], ['0', '2\\pi']],
    names: ['mu', 'nu', 'phi'],
    note: 'μ = 一定はラグビーボール形の回転楕円体、ν = 一定は 2 枚の双曲面（焦点は (0, 0, ±1)）',
  },
  oblate: {
    name: '扁球座標',
    map: ['\\cosh\\mu\\cos\\nu\\cos\\varphi', '\\cosh\\mu\\cos\\nu\\sin\\varphi', '\\sinh\\mu\\sin\\nu'],
    ranges: [['0', '1.5'], ['-\\frac{\\pi}{2}', '\\frac{\\pi}{2}'], ['0', '2\\pi']],
    names: ['mu', 'nu', 'phi'],
    note: 'μ = 一定は扁平な回転楕円体、ν = 一定は 1 枚の双曲面（焦点は半径 1 の円）',
  },
  toroidal: {
    name: 'トーラス座標',
    map: ['\\frac{\\sinh\\tau\\cos\\varphi}{\\cosh\\tau-\\cos\\sigma}', '\\frac{\\sinh\\tau\\sin\\varphi}{\\cosh\\tau-\\cos\\sigma}', '\\frac{\\sin\\sigma}{\\cosh\\tau-\\cos\\sigma}'],
    ranges: [['-\\pi', '\\pi'], ['0.3', '3'], ['0', '2\\pi']],
    names: ['sigma', 'tau', 'phi'],
    note: 'τ = 一定は入れ子になったトーラス（τ が大きいほど細い。中心の円は半径 1）、σ = 一定は球の一部',
  },
  twist: {
    name: 'ねじれ座標',
    follow: ['linear', 'linear', 'linear'],
    map: ['x\\cos\\frac{z}{2}-y\\sin\\frac{z}{2}', 'x\\sin\\frac{z}{2}+y\\cos\\frac{z}{2}', 'z'],
    ranges: [['-3', '3'], ['-3', '3'], ['-5', '5']],
    names: ['x', 'y', 'z'],
    note: '高さ z に比例して xy 平面が回る（z が 1 増えると 1/2 ラジアン）。平面 x = 1 がねじれた面に、まっすぐな線がらせんになる',
  },
  custom: {
    name: '自作の座標系',
    follow: ['linear', 'linear', 'linear'],
    map: ['x', 'y', 'z'],
    ranges: [['-5', '5'], ['-5', '5'], ['-5', '5']],
    names: ['x', 'y', 'z'],
    note: 'x, y, z の式を 3 つ書きます。パラメータも使えます',
  },
}

/**
 * 座標の範囲を、表示範囲に合わせる仕方。linear: 表示範囲の同じ軸の最小〜最大、radius: 0〜その軸の端の大きいほう（半径）、
 * fixed: 合わせない（角度など。書いた範囲のまま）
 */
export type FollowKind = 'linear' | 'radius' | 'fixed'

/** 用意した座標系で、表示範囲に合わせる座標（作ったときの初期値） */
export function presetFollow(preset: CoordPreset): [boolean, boolean, boolean] {
  const f = COORD_PRESETS[preset].follow ?? ['fixed', 'fixed', 'fixed']
  return [0, 1, 2].map((k) => f[k] !== 'fixed') as [boolean, boolean, boolean]
}

/** 数を LaTeX の範囲の欄に書く形（余計な桁を落とす） */
const num = (v: number) => String(Math.round(v * 1e6) / 1e6)

/**
 * 描くときに使う範囲: follow の座標は表示範囲（lo・hi はその軸の最小・最大）に合わせ、それ以外は書いた範囲のまま。
 * 半径の座標（円柱・球座標の r）は 0〜端の大きいほう
 */
export function effectiveRanges(sys: CoordSystem, axes: [number, number][]): CoordSystem['ranges'] {
  const kinds = COORD_PRESETS[sys.preset].follow ?? ['linear', 'linear', 'linear']
  return sys.ranges.map((r, k) => {
    if (!sys.follow?.[k]) return [...r]
    const [lo, hi] = axes[k]
    return kinds[k] === 'radius' ? ['0', num(Math.max(Math.abs(lo), Math.abs(hi)))] : [num(lo), num(hi)]
  }) as CoordSystem['ranges']
}

/**
 * 座標の名前を、計算エンジンの名前にする（θ・\theta → theta、φ・\varphi → phi、ρ → rho、σ・τ・μ・ν も同じ。前後の空白は取る）。
 * 空なら null（その座標は x, y, z のまま）
 */
export function engineName(s: string): string | null {
  const t = s.trim().replace(/^\\/, '')
  if (t === '') return null
  if (['θ', 'ϑ', 'theta', 'vartheta'].includes(t)) return 'theta'
  if (['φ', 'ϕ', 'phi', 'varphi'].includes(t)) return 'phi'
  if (['ρ', 'rho', 'varrho'].includes(t)) return 'rho'
  if (['σ', 'sigma', 'varsigma'].includes(t)) return 'sigma'
  if (['τ', 'tau'].includes(t)) return 'tau'
  if (['μ', 'mu'].includes(t)) return 'mu'
  if (['ν', 'nu'].includes(t)) return 'nu'
  return t
}

/** 1 つの名前として読むギリシャ文字（計算エンジンの名前 → 画面に出す文字） */
export const GREEK_NAMES: Record<string, string> = { theta: 'θ', phi: 'φ', rho: 'ρ', sigma: 'σ', tau: 'τ', mu: 'μ', nu: 'ν' }

/** 計算エンジンの名前を、画面に出す名前にする（theta → θ） */
export function prettyCoordName(s: string): string {
  return GREEK_NAMES[s] ?? s
}

/**
 * 位置を混ぜる: (1 − s) q + s T(q)。s = 0 なら q そのもの（新しい配列にはしない）、s = 1 なら target そのもの。
 * NaN（線の切れ目）はそのまま残る（どちらかが NaN なら NaN）
 */
export function mixPositions(q: Float32Array, target: Float32Array, s: number): Float32Array {
  if (s <= 0 || target.length !== q.length) return q
  if (s >= 1) return target
  const out = new Float32Array(q.length)
  for (let k = 0; k < q.length; k++) out[k] = q[k] + s * (target[k] - q[k])
  return out
}

/**
 * 三角形から頂点の法線を作る（三角形の面積の重みで足して、長さ 1 にする）。
 * 2 つの法線を混ぜると途中の s で正しくないので、混ぜた後の位置から計算し直す。面積 0 の三角形は自然に効かない
 */
export function vertexNormals(pos: Float32Array, idx: Uint32Array): Float32Array {
  const n = new Float32Array(pos.length)
  for (let t = 0; t + 2 < idx.length; t += 3) {
    const a = 3 * idx[t]
    const b = 3 * idx[t + 1]
    const c = 3 * idx[t + 2]
    const ux = pos[b] - pos[a]
    const uy = pos[b + 1] - pos[a + 1]
    const uz = pos[b + 2] - pos[a + 2]
    const vx = pos[c] - pos[a]
    const vy = pos[c + 1] - pos[a + 1]
    const vz = pos[c + 2] - pos[a + 2]
    // 外積（長さが三角形の面積の 2 倍なので、そのまま足すと面積の重みになる）
    const nx = uy * vz - uz * vy
    const ny = uz * vx - ux * vz
    const nz = ux * vy - uy * vx
    if (!Number.isFinite(nx + ny + nz)) continue
    // 3 つの頂点に足す（配列を作って回すと、平らに広げるの ▶ で 1 コマごとに三角形の数だけ配列を作っていた）
    n[a] += nx
    n[a + 1] += ny
    n[a + 2] += nz
    n[b] += nx
    n[b + 1] += ny
    n[b + 2] += nz
    n[c] += nx
    n[c + 1] += ny
    n[c + 2] += nz
  }
  for (let v = 0; v < n.length; v += 3) {
    const x = n[v]
    const y = n[v + 1]
    const z = n[v + 2]
    const len = Math.sqrt(x * x + y * y + z * z)
    if (len > 0) {
      n[v] = x / len
      n[v + 1] = y / len
      n[v + 2] = z / len
    }
  }
  return n
}

/**
 * 移した先の位置が同じ（範囲の大きさの 10⁻⁵ 以内）頂点の組。周期のある座標の継ぎ目（φ = 0 と 2π）では、
 * 同じ点の頂点が別々にあり、法線が合わずに筋が見える。s = 1 のときは、この組ごとに法線を足し合わせてそろえる。
 * 返すのは、組ごとに頂点の番号を並べ、組の終わりに −1 を置いた列
 */
export function weldGroups(target: Float32Array, idx: Uint32Array): Int32Array {
  const used = new Uint8Array(target.length / 3)
  for (const v of idx) used[v] = 1
  let lo = Infinity
  let hi = -Infinity
  for (let k = 0; k < target.length; k++) {
    if (!used[Math.floor(k / 3)] || !Number.isFinite(target[k])) continue
    lo = Math.min(lo, target[k])
    hi = Math.max(hi, target[k])
  }
  if (!(hi > lo)) return new Int32Array(0)
  const cell = (hi - lo) * 1e-5
  const buckets = new Map<string, number[]>()
  for (let v = 0; v < used.length; v++) {
    if (!used[v]) continue
    const key = `${Math.round(target[3 * v] / cell)},${Math.round(target[3 * v + 1] / cell)},${Math.round(target[3 * v + 2] / cell)}`
    const b = buckets.get(key)
    if (b) b.push(v)
    else buckets.set(key, [v])
  }
  const out: number[] = []
  for (const b of buckets.values()) {
    if (b.length < 2) continue
    out.push(...b, -1)
  }
  return Int32Array.from(out)
}

/** [`weldGroups`] の組ごとに、法線を足し合わせて長さ 1 にする（normals を書き換える） */
export function weldNormals(normals: Float32Array, groups: Int32Array) {
  let start = 0
  for (let k = 0; k < groups.length; k++) {
    if (groups[k] >= 0) continue
    let x = 0
    let y = 0
    let z = 0
    for (let j = start; j < k; j++) {
      const v = 3 * groups[j]
      x += normals[v]
      y += normals[v + 1]
      z += normals[v + 2]
    }
    const len = Math.hypot(x, y, z)
    if (len > 0) {
      for (let j = start; j < k; j++) {
        const v = 3 * groups[j]
        normals[v] = x / len
        normals[v + 1] = y / len
        normals[v + 2] = z / len
      }
    }
    start = k + 1
  }
}

// ---- 自動の座標系（座標系を選んでいない式で θ・φ・ρ を使ったとき） ----

/** 計算エンジン用の式の中の名前（英字の並び。θ などの 1 文字も）を、出てくる順に並べる */
function words(text: string): string[] {
  return text.match(/[A-Za-z_]+|[θϑφϕρ]/g) ?? []
}
const ALIAS: Record<string, string> = { θ: 'theta', ϑ: 'theta', vartheta: 'theta', φ: 'phi', ϕ: 'phi', varphi: 'phi', ρ: 'rho', varrho: 'rho' }

const OPEN = '([{⦃'
const CLOSE = ')]}⦄'

/** `text` の `from` から、括弧の深さ 0 で `stops` のどれかが出る位置（無ければ、深さが負になる位置か終わり） */
function topLevel(text: string, from: number, stops: string): number {
  let depth = 0
  for (let i = from; i < text.length; i++) {
    const c = text[i]
    if (depth === 0 && stops.includes(c)) return i
    if (OPEN.includes(c)) depth++
    else if (CLOSE.includes(c) && --depth < 0) return i
  }
  return text.length
}

/**
 * 集合の書き方 `⦃(…)∣条件⦄`（と、その上の積分 `@intset((…), 条件; …)`）の中で束縛されている名前（#282）:
 * 前の組に出て、条件の中で比べる式の片側そのもの（`0<=r<=1`・`theta∈[0, pi]`）になっている名前。
 * これらは媒介変数の領域の媒介変数で、自動の座標系（極座標など）の座標ではない
 */
function boundInSets(text: string): Set<string> {
  const bound = new Set<string>()
  const add = (head: string, conds: string) => {
    const inHead = new Set(words(head).map((w) => ALIAS[w] ?? w))
    for (const side of conds.split(/<=|>=|[<>≤≥∈=,;∧∨]/)) {
      const w = side.trim()
      const n = ALIAS[w] ?? w
      if (/^[A-Za-zθϑφϕρ]+$/.test(w) && inHead.has(n)) bound.add(n)
    }
  }
  for (let i = text.indexOf('⦃'); i >= 0; i = text.indexOf('⦃', i + 1)) {
    const bar = topLevel(text, i + 1, '∣')
    if (text[bar] !== '∣') continue
    add(text.slice(i + 1, bar), text.slice(bar + 1, topLevel(text, bar + 1, '')))
  }
  for (let i = text.indexOf('@intset('); i >= 0; i = text.indexOf('@intset(', i + 1)) {
    const start = i + '@intset('.length
    const comma = topLevel(text, start, ',')
    if (text[comma] !== ',') continue
    add(text.slice(start, comma), text.slice(comma + 1, topLevel(text, comma + 1, ';')))
  }
  return bound
}

/** 自動の座標系の座標の名前（計算エンジン用。直交座標の x・y・z は除く） */
const COORD_WORDS = ['r', 'theta', 'phi', 'rho']

/** 続けて書いた文字を 1 文字ずつに分けない名前（関数・定数） */
const LONG_NAME = /^(?:(?:arc|a)?(?:sin|cos|tan|sec|csc|cot)h?|exp|ln|log|sqrt|cbrt|abs|arg|conj|max|min|mod|floor|ceil|sgn|sign|erfc?|gamma|zeta|alpha|beta|delta|epsilon|eta|kappa|lambda|mu|nu|xi|pi|sigma|tau|chi|psi|omega|theta|phi|rho|gcd|lcm|det|tr|dot|rot|div|nCr|nPr|Re|Im)$/

/** 使っている名前（計算エンジンと同じく、続けて書いた文字 `rx`・`it` は 1 文字ずつ。4 文字以上は、名前の命令と見る） */
const letters = (text: string): string[] =>
  words(text).flatMap((w) => (w.length > 3 || LONG_NAME.test(ALIAS[w] ?? w) ? [ALIAS[w] ?? w] : [...w].map((c) => ALIAS[c] ?? c)))

/**
 * 座標の名前（r・θ・φ・ρ）を左辺にした定数の行（`r = 0.5`・`phi = (1+sqrt(5))/2`）なら、その名前（計算エンジン用）。
 * 右辺が座標（x・y・z・r・θ・φ・ρ）を使う・関係が 2 つ以上あるなら null（文書 21 の D14）
 */
export function coordConstantName(text: string): string | null {
  const m = /^\s*([A-Za-zθϑφϕρ]+)\s*=(?!=)(.*)$/s.exec(text)
  if (!m) return null
  const name = ALIAS[m[1]] ?? m[1]
  const rhs = m[2]
  if (!COORD_WORDS.includes(name) || rhs.trim() === '' || /[=<>≤≥≠∈,;∣⦃]/.test(rhs)) return null
  return letters(rhs).some((w) => ['x', 'y', 'z', ...COORD_WORDS].includes(w)) ? null : name
}

/**
 * 関係の無い式 `re^(it)`（範囲つきの `⦃re^(it)∣0<=t<=pi⦄` は ∣ の前）が、曲線の媒介変数 t・u・v か虚数単位と一緒に使う名前（点の式。#385）。
 */
function pointNames(text: string): Set<string> {
  const bar = text.indexOf('∣')
  const t = text.startsWith('⦃') && bar > 0 ? text.slice(1, bar) : text
  if (/[=<>≤≥≠∈∣@⦃]/.test(t)) return new Set()
  const names = new Set(letters(t))
  return ['t', 'u', 'v', 'i'].some((w) => names.has(w)) ? names : new Set()
}

/**
 * 行（計算エンジン用の式）が座標でない意味で使っている座標の名前（r・θ・φ・ρ。文書 21 の D14）。
 * 直交座標と一緒に使う（x・y と。φ・ρ は球座標で z も座標でないので z とも）か、組 (…) の成分に使う名前。
 * 関係の無い式で、曲線の媒介変数 t・u・v か虚数単位と一緒に使う名前も（`re^{it}`・`2e^{i\theta}`。#385）。積分・総和のある行は数えない。
 * 集合の書き方・範囲の括弧で束縛した媒介変数（#282）・関数の定義 f(θ) = … の引数・座標の名前の定数の行そのものは数えない。
 * ほかの行がこの組の名前を左辺にした定数の行（r = 0.5）は、座標系の自動の判定に使わずにパラメータにする
 */
export function nonCoordUses(text: string): Set<string> {
  const out = new Set<string>()
  const t = text.trim()
  if (t === '' || coordConstantName(t)) return out
  const used = new Set(letters(t))
  const bound = boundInSets(t)
  const def = /^[A-Za-z]\w*(_\{?\w+\}?)?\s*\(([^()]*)\)\s*=/.exec(t)
  if (def) for (const w of words(def[2])) bound.add(ALIAS[w] ?? w)
  const tuple = t.startsWith('(')
  // 関数の定義 S(u,v)=Re(e^{-iθ}Φ(u+iv)) は、右辺を同じように見る
  const point = pointNames(def ? t.slice(def[0].length) : t)
  for (const n of COORD_WORDS) {
    if (point.has(n) && !bound.has(n)) out.add(n)
    if (!used.has(n) || bound.has(n)) continue
    const cartesian = used.has('x') || used.has('y') || ((n === 'phi' || n === 'rho') && used.has('z'))
    if (cartesian || tuple) out.add(n)
  }
  return out
}

/** 計量を決める行（計算エンジン用の式）か: `ds²=dr²+…`・`g=⟦…⟧`・`g=dx²+…`・`g_{ij}=∂_iS·∂_jS`・`g=J^⊤J` */
export function metricRow(text: string): boolean {
  const t = text.trim()
  if (/^ds\^\(2\)\s*=/.test(t)) return true
  const body = /^g\s*(?:\([^()]*\)|_\([a-z ]+\))?\s*=(.*)$/.exec(t)?.[1]
  return body !== undefined && !/∫|@int/.test(body) && /⟦|@diff\(|\^\(T\)|(?:^|[^A-Za-z{_])d\s*(?:[a-z]\b|[a-z]\^|theta|phi|rho)/.test(body)
}

/**
 * 計量の行がある一覧の、計量から決まる量の主張（番号の付いた量 `g_{ij}V^iV^j`・∇・Δ・Γ・曲率 `K=…`・`R=…`）か。
 * 中の r・θ は計量の座標の名前で、極座標の曲線の式ではない（`r=1+cos θ` は今までどおり曲線）
 */
function metricClaim(t: string): boolean {
  if (/[<>≤≥]/.test(t) || /^(?:r|theta|z)\s*=/.test(t)) return false
  if (/@bdiff\(|@backdiff\(|@lap\b|@det\b|\{Gamma\}|\{Ric\}|\{Riem\}|\{(?:tilde|bar|hat)_g\}|\^\(T\)|^⟦\s*\w\s*;/.test(t)) return true
  if (/\bg\s*(?:_\d\d|[_^]\([^()]*\))|\bR\s*(?:_\d\d|_\([^()]*\))/.test(t)) return true
  // V_i V^i: 番号の文字が、名前の上と下に 1 回ずつ
  if ([...t.matchAll(/[A-Za-z}]_\(([a-z])\)/g)].some((m) => t.includes(`^(${m[1]})`))) return true
  return /^[KR]\s*=/.test(t) || /=\s*[KR]$/.test(t)
}

/** 自動の座標系: 座標の名前（計算エンジン用）・写像（変数は x, y, z）・範囲を書く角度 */
export interface AutoCoord {
  kind: AutoCoordKind
  names: [string, string, string]
  map: string
  angles: string[]
  /** 負の半径も描くか（極座標の曲線。リマソン r = 1 + 2cos θ の内側の輪） */
  signedRadius: boolean
  /** 行に書いた角度の範囲 `0 ≤ θ ≤ 6π`（計算エンジン用の式。書いていない端は無し）。作る範囲に使う */
  written: Record<string, { lo?: string; hi?: string }>
}

/**
 * 行をカンマ・∧ で分けて、角度の範囲だけの条件 `-(pi)/(2)<=theta<=(pi)/(2)`・`theta>=0`・`theta∈[0,pi]` と、残りの式に分ける。
 * 範囲を既定（0〜2π など）のままにして条件で切ると、$-\frac\pi2\le\theta\le\frac\pi2$ の円が半分、12π を超えるらせんが途中までになっていた
 */
function angleConditions(text: string): { rest: string[]; written: AutoCoord['written'] } {
  const written: AutoCoord['written'] = {}
  const rest: string[] = []
  const parts: string[] = []
  for (let i = 0; i <= text.length; ) {
    const end = topLevel(text, i, ',;∧')
    parts.push(text.slice(i, end))
    i = end + 1
  }
  const angle = (t: string | undefined) => {
    const w = (t ?? '').trim()
    const n = ALIAS[w] ?? w
    return n === 'theta' || n === 'phi' ? n : null
  }
  // 端は、座標を使わない有限の値だけ
  const end = (t: string) => (t.trim() !== '' && !/[∞]|\binf(?:ty)?\b/.test(t) && !words(t).some((w) => ['x', 'y', 'z', 'r', 'theta', 'phi', 'rho'].includes(ALIAS[w] ?? w)) ? t.trim() : undefined)
  const put = (name: string, lo?: string, hi?: string) => {
    const at = (written[name] ??= {})
    if (lo !== undefined) at.lo ??= lo
    if (hi !== undefined) at.hi ??= hi
  }
  for (const part of parts) {
    const inside = /^\s*([A-Za-zθϑφϕ]+)\s*∈\s*[[(](.*)[\])]\s*$/.exec(part)
    const name = inside && angle(inside[1])
    if (inside && name) {
      const comma = topLevel(inside[2], 0, ',')
      put(name, end(inside[2].slice(0, comma)), end(inside[2].slice(comma + 1)))
      continue
    }
    const sides = part.split(/<=|>=|[<>≤≥]/)
    const rels = part.match(/<=|>=|[<>≤≥]/g) ?? []
    const up = rels.every((r) => /[<≤]/.test(r))
    const down = rels.every((r) => /[>≥]/.test(r))
    const k = sides.findIndex((t) => angle(t))
    const plain = (sides.length === 2 || (sides.length === 3 && k === 1)) && k >= 0 && (up || down) && !sides.some((t) => /[=≠]/.test(t))
    if (!plain) {
      rest.push(part)
      continue
    }
    const before = k > 0 ? end(sides[k - 1]) : undefined
    const after = k + 1 < sides.length ? end(sides[k + 1]) : undefined
    put(angle(sides[k])!, up ? before : after, up ? after : before)
  }
  // 不等式の領域は、作る範囲を条件より少し広げて、端の面を条件で切り出させる。ちょうど 1 周なら、つなぎ目に線を出さないよう広げない
  if (!rest.some((p) => /(^|[^<>])=/.test(p))) {
    for (const at of Object.values(written)) {
      const key = `${at.lo ?? ''}~${at.hi ?? ''}`.replace(/[\s()*]/g, '').replace(/π/g, 'pi')
      if (key === '-pi~pi') continue
      if (at.lo !== undefined && at.lo !== '0') at.lo = `(${at.lo})-0.05`
      if (at.hi !== undefined && !key.endsWith('~2pi')) at.hi = `(${at.hi})+0.05`
    }
  }
  return { rest, written }
}

/**
 * オイラーの関数 $\varphi(n)$（文書 36 の RG3）の φ を、座標の名前に数えない: 引数が整数の式の形（数と n・m・k・d などの文字だけ。
 * 計算エンジンの core/src/arith.rs の `integer_shape` と同じ文字）の `phi (…)` だけがある式から、その `phi` を消す。
 * ほかに裸の φ・θ・ρ があれば、角度なのでそのまま
 */
function withoutTotient(t: string): string {
  let out = ''
  let rest = t
  for (;;) {
    const m = /\bphi\s*\(/.exec(rest)
    if (!m) break
    let depth = 0
    let end = m.index + m[0].length - 1
    for (; end < rest.length; end++) {
      if (rest[end] === '(') depth++
      else if (rest[end] === ')' && --depth === 0) break
    }
    const inner = rest.slice(m.index + m[0].length, end)
    const letters = inner.match(/[A-Za-z]+/g) ?? []
    if (!letters.every((w) => w === 'phi' || w === 'gcd' || w === 'lcm' || /^[nmkdpqNMabcijl]+$/.test(w))) return t
    out += rest.slice(0, m.index)
    rest = rest.slice(m.index + m[0].length - 1)
  }
  out += rest
  return /\b(?:phi|theta|rho)\b|[θφϕρ]/.test(out) ? t : out
}

/**
 * 座標系を選んでいない式（計算エンジン用の式 `text`）が、θ・φ・ρ を自由な変数として使っていれば（または x・y を使わずに r を使っていれば）、
 * 自動で使う座標系を返す。
 * 2D 表示では極座標 (r, θ)。3D では、φ か ρ があれば球座標 (r または ρ, θ, φ)、無ければ円柱座標 (r, θ, z)。
 * 角度の向きは Desmos などと同じく、θ が xy 平面での角（x 軸から）、φ が z 軸からの角。
 * `defined` は、パラメータ・定義の名前（同じ名前があれば自動にしない）。
 * 関係（=・<・≤ など）の無い式・組 (…) の式・関数の定義 f(θ) = … と、
 * 集合の書き方の中で r・θ などが束縛されている（範囲の条件に出る）式（媒介変数の領域。#282）は対象外。
 * `metric` は、一覧に計量の行があるか（[`metricRow`]。計量から決まる量の主張は対象外）。
 * 座標の名前を左辺にした定数の行（r = 0.5）は、ほかの見えている行がその名前を座標でない意味で使っている（`nonCoord`。[`nonCoordUses`]）か、
 * 「スライダーを追加」で足した行（`addedSlider`）ならパラメータ（対象外。文書 21 の D14）
 */
export function autoCoord(text: string, flat: boolean, defined: Set<string>, nonCoord: ReadonlySet<string> = new Set(), addedSlider = false, metric = false): AutoCoord | null {
  const t = text.trim()
  // 文の定義 P(r) :⇔ r > 0（文書 31 の LF4）の r も座標ではない
  if (t === '' || t.startsWith('(') || !/[=<>≤≥]/.test(t) || statementName(t)) return null
  // 番号の付いた座標 x_i と並ぶ r は、原点からの距離（core/src/any_tensor.rs）: ∂_ir=x_i/r・r=√(x_kx_k)・n_i=x_i/r
  if (/@diff\(\s*(?:[i-n]|\{?(?:mu|nu)\}?)\s*\)|(?<![A-Za-z{])x_\(([a-z])\)\s*x_\(\1\)|^[a-z]_\(([a-z])\)\s*=.*(?<![A-Za-z{])x_\(\2\)/.test(t)) return null
  // 剰余環の元に付けた名前 θ=[x]（valueDefs.ts の `classElement`）
  if (/^(?:theta|phi|rho)\s*=\s*@gauss\([^()]*\)$/.test(t)) return null
  // 複素積分の経路 |z|=r の r は、円の半径の文字
  if (/@intset\(\(z\),/.test(t)) return null
  // 微分形式の行 θ=g^{-1}dg・dθ+θ∧θ=0 の θ は、形式の名前か、形式の中の座標（文書 39 の WF7）
  if (!defined.has('d') && /(?:^|[^A-Za-z{_])d\s*(?:[A-Za-z(⟦]|\{)/.test(t) && /∧|⟦|\^\(-1\)|^(?:theta|phi)\s*=/.test(t)) return null
  // 計量の行 ds²=… と、クリストッフェル記号・共変微分の等式の r・θ は、計量の座標の名前（core/src/derivatives/covariant.rs が真偽を答える）
  if (/^ds\^\(2\)\s*=|\{Gamma\}\s*(?:_\d+)?\s*[_^]\(|@bdiff\((?:\{?\w+\}?\s*'|[A-Zijk])|@bdiff\((?:r|theta|phi)\)\s*[A-Zg](?![a-z])/.test(t)) return null
  if (metric && metricClaim(t)) return null
  // 引き戻した計量の行列 J^⊤J=⟦1,0;0,r²⟧ は、行列の等式
  if (/\^\(T\)/.test(t) && t.includes('⟦')) return null
  // r・θ で偏微分した式の等式（ヤコビアン ∂x/∂r ∂y/∂θ − … = r、極座標のラプラシアン = 0）は、曲線の式でなく主張（z = ∂f/∂r・r = … は図）
  if (/@diff\((?:r|theta|phi|rho)\b/.test(t) && !/^\{?\w+\}?\s*=/.test(t) && !/[<>≤≥]/.test(t) && !/@diff\((?:theta|phi)\)\s*(?:r|rho)\b/.test(t)) return null
  // 短い書き方 x_r y_θ − x_θ y_r = r・x(r,θ)²+y(r,θ)² = r² も同じ（x・y・z か、決めた名前の偏微分・2 つ以上の引数の x(…)・det DT(r,θ)）
  if (!/^\{?\w+\}?\s*=/.test(t) && !/[<>≤≥]/.test(t)) {
    const slopes = [...t.matchAll(/(?<![A-Za-z_])\{?([A-Za-z])_(?:\(\s*(?:r|theta|phi|rho)(?:\s*(?:r|theta|phi|rho))*\s*\)|(?:r|theta|phi|rho)\b)/g)].map((m) => m[1])
    if (/@(?:det|tr)\s*\(?\s*(?:D\s*[A-Z]|[JH]_\()/.test(t) || slopes.some((n) => /^[xyz]$/.test(n) || defined.has(n)) || /(?<![A-Za-z_])[xyz]\s*\([^()]*,[^()]*\)/.test(t)) return null
  }
  const own = coordConstantName(t)
  if (own && (addedSlider || nonCoord.has(own))) return null
  // 左辺が f(…) の形（関数の定義）
  if (/^[A-Za-z]\w*(_\{?\w+\}?)?\s*\([^()]*\)\s*=/.test(t)) return null
  const used = new Set(words(withoutTotient(t)).map((w) => ALIAS[w] ?? w))
  // 集合の書き方の中で範囲の条件に出る r・θ などは媒介変数の領域の媒介変数（#282）。束縛されていない r・θ は今のまま
  const bound = boundInSets(t)
  // ∀r>0 … のように量化された r・θ も座標ではない（文書 31 の文の行）
  // 極限 lim_{r→0} の r も（測度の微分 ν((x−r, x+r))/2r など）
  for (const m of t.matchAll(/@(?:forall|exists|unique|limsup|liminf|lim)\(\{?([A-Za-z]+)\}?/g)) bound.add(ALIAS[m[1]] ?? m[1])
  // \bigcap_{r>0}\bigcup_{0<t<r}A_t の r も（集合の極限の定義。文書 34）
  for (const m of t.matchAll(/@(?:bigcup|bigcap)\(\s*\{?([A-Za-z]+)\}?\s*;/g)) bound.add(ALIAS[m[1]] ?? m[1])
  if (['r', 'theta', 'phi', 'rho'].some((n) => bound.has(n))) return null
  const free = (n: string) => used.has(n) && !defined.has(n)
  // r だけの式（z = sin r・r = 2）も、x・y を使っていなければ（r x のようにスライダーの r かもしれない式でなければ）
  // 角度の名前のパラメータを使う式は、座標の名前で上書きしないよう対象外
  if (['theta', 'phi', 'rho'].some((n) => used.has(n) && defined.has(n))) return null
  const onlyR = free('r') && !used.has('x') && !used.has('y')
  // 極限・和の値の等式 lim r^n=0 (|r|<1) の r は、公比などの文字（曲線の式ではない）
  // 等比級数 1+r+r^2+…=1/(1-r)・時刻の関数 r(t) も
  if (onlyR && !used.has('theta') && (/^@(?:lim|sum|prod)\(/.test(t) || t.includes('…') || /(?<![A-Za-z{@_])r'*\s*\(t\)/.test(t))) return null
  if (!free('theta') && !free('phi') && !free('rho') && !onlyR) return null
  // 負の半径は、等式で r と θ だけの式（極座標の曲線と、それを縦に延ばした面）だけ。不等式では r < 0 の所が
  // 全部満たしてしまい、z = f(r, θ) では r < 0 の所に別の面ができる
  // （後ろに書いた角度の範囲 r = 1 + 2cos θ, 0 ≤ θ ≤ 2π は、曲線の式ではないので数えない）
  const { rest, written } = angleConditions(t)
  // 範囲を後ろに書いた θ だけの三角方程式 2cos²θ − cos θ − 1 = 0 (0 ≦ θ < 2π) は、曲線でなく、θ を求める方程式（core/src/first_sight/ranged_equations.rs）
  if (rest.length === 1 && t.includes(',') && !['r', 'x', 'y', 'z', 'phi', 'rho'].some((n) => used.has(n)) && /^[^=<>≤≥]*(?:sin|cos|tan)[^=<>≤≥]*=[^=<>≤≥]+$/.test(rest[0])) return null
  const signedRadius = rest.length > 0 && !rest.some((p) => /[<>≤≥]/.test(p)) && !free('z')
  if (flat) {
    if (free('phi') || free('rho')) return null
    return { kind: 'polar', names: ['r', 'theta', 'z'], map: '(x cos(y), x sin(y), z)', angles: ['theta'], signedRadius, written }
  }
  if (free('phi') || free('rho')) {
    const radius = free('rho') ? 'rho' : 'r'
    const map = '(x sin(z) cos(y), x sin(z) sin(y), x cos(z))'
    return { kind: 'sphere', names: [radius, 'theta', 'phi'], map, angles: ['theta', 'phi'], signedRadius: false, written }
  }
  return { kind: 'cylinder', names: ['r', 'theta', 'z'], map: '(x cos(y), x sin(y), z)', angles: ['theta'], signedRadius, written }
}

/** 自動の座標系の名前（式の説明に出す） */
export const AUTO_COORD_NAMES: Record<AutoCoordKind, string> = { polar: '極座標', cylinder: '円柱座標', sphere: '球座標' }

const TRIG = 'sin|cos|tan|sec|csc|cot'

/**
 * 角度の範囲の初期値（LaTeX）。φ は 0〜π。θ は、式の中で三角関数の中にしか出てこなければ（周期 2π の式。バラ曲線・カージオイドなど）
 * 0〜2π、外にも出てくれば（アルキメデスのらせん r = θ、等角らせん r = e^{θ/5} など）何周も描けるよう 0〜12π
 */
export function defaultAngleRange(text: string, angle: string): [string, string] {
  if (angle === 'phi') return ['0', '\\pi']
  // 三角関数の引数を消していく（内側の括弧から。三角関数のでない括弧は [ ] にして、外側の括弧を次に調べる）
  let s = text.replace(/[θϑ]/g, ' theta ')
  for (let k = 0; k < 100; k++) {
    const next = s
      .replace(new RegExp(`\\b(${TRIG})\\s*(\\^\\s*\\(?[\\d.\\s]*\\)?\\s*)?\\(([^()]*)\\)`, 'g'), ' ')
      .replace(/\(([^()]*)\)/g, '[$1]')
    if (next === s) break
    s = next
  }
  // 括弧の無い引数（cos 2 theta・sin theta）
  s = s.replace(new RegExp(`\\b(${TRIG})\\s*[\\d.\\s*]*\\b(theta|vartheta)\\b`, 'g'), ' ')
  return /\b(theta|vartheta)\b/.test(s) ? ['0', '12\\pi'] : ['0', '2\\pi']
}

/**
 * 自動の座標系で、半径の範囲（表示範囲の箱が全部入る大きさ）。`signed` なら負の半径も（[`AutoCoord`] の signedRadius）。
 * 円柱座標・極座標は xy 平面の、球座標は 3 つの座標の、表示範囲の端の大きいほうから
 */
export function autoRadius(kind: AutoCoordKind, axes: [number, number][], signed = false): [string, string] {
  const m = axes.map(([lo, hi]) => Math.max(Math.abs(lo), Math.abs(hi)))
  const r = Math.hypot(m[0], m[1], kind === 'sphere' ? m[2] : 0)
  return [signed ? num(-r) : '0', num(r)]
}

// ---- 写像の行を座標系として使う（文書 4 の C2・D4） ----

/** 写像の行の説明（計算エンジンの「等角写像 w = z^2（格子 …）」）から、座標系の一覧の名前「写像: z ↦ z^2」。写像の行でなければ null */
export function mapCoordLabel(kind: string | undefined): string | null {
  const m = /^等角写像 w = (.*?)（(?:極の)?格子 \d+ \+ \d+ 本）/.exec(kind ?? '')
  return m ? `写像: z ↦ ${m[1]}` : null
}

/**
 * 線形写像の行（文書 14 の LX5・D7）の、座標系の一覧の名前「線形写像: x ↦ A x」。計算エンジンへ送る式（`@linear(A)`）から作る
 * （説明の文字列は読まない。線形写像の行かどうかは、結果に鍵があるかで画面が決める）。じかに書いた行列 ⟦2,1;1,2⟧ は (2 1; 1 2)。
 * `@linear(…)` の形でなければ null
 */
export function linearCoordLabel(source: string): string | null {
  const m = /^\s*@linear\s*\(([\s\S]*)\)\s*$/.exec(source)
  if (!m || m[1].trim() === '') return null
  const matrix = (body: string) => `(${body.split(';').map((r) => r.split(',').map((s) => s.trim()).join(' ')).join('; ')})`
  const a = m[1].trim().replace(/⟦([^⟦⟧]*)⟧/g, (_, body: string) => matrix(body)).replace(/\bvec_/g, '')
  return `線形写像: x ↦ ${a} x`
}

/**
 * 線形写像の行を選んだ式の依頼の座標系（文書 14 の LX5）: 恒等の座標系 (x, y, z) で、作る範囲は表示範囲（追従）。
 * 行列によらないので、行列を変えても依頼が同じ（計算し直さない）。座標系の道なので、画素ごとの描き方（GPU）を使わずメッシュで作り、
 * 作る範囲の箱で切り、立体の印を立てない（計算エンジンの plot の終わり）
 */
export function linearCoordRequest(axes: [number, number][]): { map: string; ranges: [string, string][]; names: string; linear: true } {
  return { map: '(x, y, z)', ranges: axes.map(([lo, hi]) => [num(lo), num(hi)] as [string, string]), names: '', linear: true }
}

/**
 * 保存するとき: 式が選んでいる写像の行（式の id）を、保存する式の並びの位置にする（式の id は保存しないため）。
 * その行が無ければ undefined
 */
export function savedMapRow(items: readonly { id: number }[], mapCoord: number | undefined): number | undefined {
  if (mapCoord === undefined) return undefined
  const k = items.findIndex((it) => it.id === mapCoord)
  return k < 0 ? undefined : k
}

/** 読み込むとき: 保存した並びの位置を、読み込んだ式の id に戻す（位置が壊れていれば undefined） */
export function restoredMapCoord(items: readonly { id: number }[], row: unknown): number | undefined {
  return typeof row === 'number' && Number.isInteger(row) && row >= 0 && row < items.length ? items[row].id : undefined
}
