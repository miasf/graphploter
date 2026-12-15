// 線形写像の行（文書 14 `docs/plan-linear-maps.md` の LX2）の行列式の文と色: 今の s の det K(s)（面積の倍率・裏返し・潰れている）、
// 途中で潰れる所、裏返っている間の単位正方形の塗りの色。three.js を使わない純粋な関数（テストは linearText.test.ts）。
// keyAt が段ごとの道（まっすぐ・回転として。LX9）を見るので、どちらの道でも同じ関数で出る
import { collapseOnPath, det3, keyAt, stagePath, type Keys } from './linearKeys.ts'

/** 今の s の鍵の行列式 det K(s)（n = 2 なら右下が 1 なので、左上の 2×2 の行列式と同じ値） */
export function detAt(keys: Keys, s: number): number {
  return det3(keyAt(keys, s))
}

/** 成分の最大の絶対値 */
function maxAbs(K: ArrayLike<number>): number {
  let m = 0
  for (let i = 0; i < 9; i++) m = Math.max(m, Math.abs(K[i]))
  return m
}

/**
 * 潰れているとみなす行列式の大きさ: 10⁻⁹ max(1, ‖K‖_max)ⁿ（2×2 は計画の 2 乗。3×3 は次元をそろえて 3 乗。LX9 の turn_of と同じ許し）。
 * 2×2 の鍵は右下が 1 なので、‖K‖_max は 1 以上の部分だけ効く
 */
function collapsedBound(keys: Keys, K: ArrayLike<number>): number {
  return 1e-9 * Math.max(1, maxAbs(K)) ** keys.n
}

const SUP = '⁰¹²³⁴⁵⁶⁷⁸⁹'

/** 正方でない行列（3×2・2×3。LX6）か: 鍵の行列式は写す図の面積・体積の倍率でない（途中の行列式は出さない） */
export function nonSquare(keys: Keys): boolean {
  return !!keys.size && keys.size[0] !== keys.size[1]
}

/** 倍率の言葉: 3×3 の鍵（空間を写す。LX6）は体積、2×2 は面積 */
function measure(keys: Keys): string {
  return keys.n === 3 ? '体積' : '面積'
}

/** 有効 3 桁（整数に近ければ整数。0.001 より小さければ 1.2×10⁻⁵ の形。負の符号は −） */
export function sig3(v: number): string {
  const r = Math.round(v)
  if (Math.abs(v - r) <= 1e-9 * Math.max(1, Math.abs(v))) return r === 0 ? '0' : String(r).replace('-', '−')
  const a = Math.abs(v)
  let s: string
  if (a < 1e-3 || a >= 1e6) {
    const e = Math.floor(Math.log10(a))
    let m = Number((a / 10 ** e).toPrecision(3))
    let k = e
    if (m >= 10) {
      m /= 10
      k += 1
    }
    const exp = String(k).replace('-', '⁻').replace(/\d/g, (d) => SUP[Number(d)])
    s = `${m}×10${exp}`
    if (v < 0) s = '−' + s
  } else s = String(Number(v.toPrecision(3))).replace('-', '−')
  return s
}

/**
 * 式の下の動く 1 行（LX2 の 1）:「s = 0.50: det = 1.75（面積 1.75 倍）」「s = 0.75: det = −0.5（面積 0.5 倍・裏返し）」「s = 0.50: 潰れている（面積 0）」。
 * |det K(s)| ≤ 10⁻⁹ max(1, ‖K‖_max)ⁿ なら潰れている。s が最後（段の数）で finalText（計算エンジンの止まった文の行列式の値「= 3」「≈ 0」。
 * `det_text` の言い切り方）があれば、その値を使う。collapse は使わない（印と文は linearCollapseText）が、呼び出しの形を計画（2.6）とそろえる
 */
export function linearLine(keys: Keys, s: number, collapse: readonly number[], finalText = ''): string {
  void collapse
  // 正方でない行列（LX6）: 途中の行列式は出さない（3×2 の面積の倍率は止まった文）
  if (nonSquare(keys)) return ''
  const unit = measure(keys)
  const v = Number.isNaN(s) ? keys.k : Math.min(keys.k, Math.max(0, s))
  const K = keyAt(keys, v)
  const d = det3(K)
  const head = `s = ${v.toFixed(2)}: `
  const value = v === keys.k ? finalText.trim() : ''
  if (value.startsWith('≈')) return `${head}det ${value}（潰れているかもしれない。0 かどうかは丸め誤差より小さい）`
  if (value === '= 0' || (!value && Math.abs(d) <= collapsedBound(keys, K))) return `${head}潰れている（${unit} 0）`
  const shown = value || `= ${sig3(d)}`
  const area = sig3(Math.abs(d))
  return `${head}det ${shown}（${unit} ${area} 倍${d < 0 ? '・裏返し' : ''}）`
}

/** 鍵の階数（0〜3。成分の大きさに比べて 10⁻⁹ の程度の小行列式は 0 とみなす） */
function keyRank(keys: Keys, K: ArrayLike<number>): number {
  const n = keys.n
  const m = maxAbs(K)
  if (m === 0) return 0
  const idx = n === 2 ? [0, 1] : [0, 1, 2]
  const tol = (p: number) => 1e-9 * m ** p
  if (idx.every((i) => idx.every((j) => Math.abs(K[3 * i + j]) <= tol(1)))) return 0
  // 2×2 の小行列式
  for (const [r0, r1] of pairs(idx)) for (const [c0, c1] of pairs(idx)) if (Math.abs(K[3 * r0 + c0] * K[3 * r1 + c1] - K[3 * r0 + c1] * K[3 * r1 + c0]) > tol(2)) return n === 2 ? 2 : Math.abs(det3(K)) > tol(3) ? 3 : 2
  return 1
}

function pairs(idx: number[]): [number, number][] {
  const out: [number, number][] = []
  for (let a = 0; a < idx.length; a++) for (let b = a + 1; b < idx.length; b++) out.push([idx[a], idx[b]])
  return out
}

/** 移行の途中（最後の s = 段の数を除く）で潰れる s。回転として動かす段の分は除く（LX9。回転として動かす段は潰れない） */
export function collapseMarks(keys: Keys, collapse: readonly number[]): number[] {
  // 3×2（LX6）: 鍵の行列式が 0 でも平面の図は潰れていない（図を写すのは鍵の 2 列だけ）ので、印も文も出さない。
  // 2×3 の鍵は空間の写像そのものなので、途中で潰れる所は意味がある（そのまま出す）
  if (keys.size && keys.size[0] > keys.size[1]) return []
  return collapseOnPath(keys, collapse).filter((s) => s > 1e-9 && s < keys.k - 1e-9)
}

/** s の短い書き方（小数 2 桁まで。0.5 は 0.5） */
function shortS(s: number): string {
  return String(Number(s.toFixed(2)))
}

/**
 * 途中で潰れる所の文（LX2 の 2・4）:「途中の s = 0.33 で 1 度潰れます」「途中の s = 0.5 で 1 点に潰れます」（無ければ空）。
 * 回転として動かせる段をまっすぐ動かしていて潰れるとき（−I・回転を「まっすぐ」にした）は、
 *「（まっすぐ動かすため。動かし方を『回転として』にすると潰れません）」を足す（自動では回転として動くので出ない）
 */
export function linearCollapseText(keys: Keys, collapse: readonly number[]): string {
  const marks = collapseMarks(keys, collapse)
  if (marks.length === 0) return ''
  const where = marks.map(shortS).join(', ')
  const ranks = marks.map((s) => keyRank(keys, keyAt(keys, s)))
  const onto = (r: number) => (r === 0 ? ' 1 点に' : r === 1 && keys.n === 3 ? '直線に' : r === 2 && keys.n === 3 ? '平面に' : '')
  const text =
    marks.length === 1
      ? onto(ranks[0])
        ? `途中の s = ${where} で${onto(ranks[0])}潰れます`
        : `途中の s = ${where} で 1 度潰れます`
      : `途中の s = ${where} で潰れます`
  // 潰れる段のどれかが回転として動かせる（det > 0 なのにまっすぐを選んだ）
  const turnable = marks.some((s) => stagePath({ ...keys, path: 'turn' }, Math.max(1, Math.ceil(s)) - 1) === 'turn')
  return turnable ? `${text}（まっすぐ動かすため。動かし方を『回転として』にすると潰れません）` : text
}

/**
 * 計算エンジンの止まった文（行列式と階数「det A = −1 · …」）から、行列式の値の部分（「= −1」「≈ 0」）を読む。読めなければ空。
 * 段に分けた合成（LX7）の「det(AB) = det A · det B = 2 × 3 = 6」は、因子ごとの値の積の後ろの値。1 段の積は「det(AB) = 6」
 */
export function linearDetValue(texts: readonly string[]): string {
  const t = texts[1] ?? ''
  return (/^det\(.+?\) = det .+? = .+? ([=≈] [^ （·]+)/.exec(t) ?? /^det ?.+? ([=≈] [^ （·]+)/.exec(t))?.[1] ?? ''
}

// ---- 裏返りの色（D4） ----

function hexToRgb(c: string): [number, number, number] | null {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(c.trim())
  if (!m) return null
  const h = m[1].length === 3 ? [...m[1]].map((x) => x + x).join('') : m[1]
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)) as [number, number, number]
}

/** 補色（色相を 180° 回す。明るさと鮮やかさは保つ）。読めない色はそのまま */
export function complementColor(color: string): string {
  const rgb = hexToRgb(color)
  if (!rgb) return color
  // 色相を 180° 回すのは、max + min から各成分を引くのと同じ（HSL の明るさ・鮮やかさは変わらない）
  const sum = Math.max(...rgb) + Math.min(...rgb)
  return '#' + rgb.map((v) => (sum - v).toString(16).padStart(2, '0')).join('')
}

/** 裏返っているか（det K(s) < 0。潰れているとみなす大きさの中は裏返っていない） */
export function isFlipped(keys: Keys, s: number): boolean {
  // 正方でない行列（LX6）には向きの裏返りが無い
  if (nonSquare(keys)) return false
  const K = keyAt(keys, s)
  return det3(K) < -collapsedBound(keys, K)
}

/** 単位正方形の塗りの色（D4）: det K(s) < 0 の間だけ、式の色の補色 */
export function squareFillColor(color: string, keys: Keys, s: number): string {
  return isFlipped(keys, s) ? complementColor(color) : color
}
