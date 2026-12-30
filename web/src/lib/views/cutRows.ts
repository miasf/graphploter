// 複素数の座標が 2 つ以上ある式を調べる行（読む側は core/src/views/complex_cuts.rs と braids/circuits.rs）に、計算エンジンへ一緒に渡す行。
// 定義と読まれない行だけ（関数・点・集合・行列の定義は、もう定義として渡っている）:
//
// - 閉路に沿った根の置換 Mon(γ₁)・σ_{γ₁} の行には、根を追う方程式 w^3-3w=z・動く文字の範囲 0≤t≤2π・道 γ(t)=…・置換の名前 σ₁=σ_{γ₁}・
//   基本群の宣言 ρ:π₁(…)→S₃ の行
// - 続けた根 W(2π) の行には、方程式 W(t)^2=γ(t) と始めの値 W(0)=1 の行
// - 別の行の文字の残る複素数の集合 {w∈ℂ ∣ w²=z} の行には、その文字の値の行 z=4（並びの上でも下でも）
//
// complexRows.ts の complexRowsFor から呼ぶ

import { perText } from '../perText.ts'

/** 閉路に沿った根の置換を書いた行か */
const LOOPED = /\{(?:Mon|mon|Monodromy|monodromy)\}|\{sigma\}_\(\{gamma\}|\{sigma_gamma\}/
/** 道の行 γ(t)=…・γ_1(t)=… */
const PATH = /^\s*\{gamma\}(?:_\d+)?\s*\(\s*\w+\s*\)\s*=/
/** 置換に付けた名前の行 σ₁=σ_{γ₁} の名前 */
const NAMED = /^\s*(\{\w+\}(?:_\d+)?|[A-Za-z](?:_\d+)?)\s*=\s*(.+)$/
/** 基本群から対称群への準同型の宣言 */
const DECLARED = /^\s*(\{\w+\}|[a-z]+)\s*:\s*\{pi\}_1\(.*→\s*S_/
/** 範囲だけの行 */
const RANGE = /^[^=∈⦃∣]*<=?\s*(?:[A-Za-z]|\{\w+\}|theta|phi|tau)\s*<=?[^=∈⦃∣]*$|^\s*(?:[A-Za-z]|\{\w+\}|theta|phi|tau)\s*∈\s*\[[^⦃∣]*\]\s*$/
/** 文字 2 つの多項式の方程式（命令・集合・論理の無い、累乗か積のある等式） */
const RELATION = /^[a-z\d\s.+\-*^()/]+=[a-z\d\s.+\-*^()/]+$/
/** 値の行 z=4・w=1+i・w=a+bi・θ=π/2（座標の文字は使わない。θ=π/2 は、図としては偏角の半直線） */
const VALUE = /^\s*([xyzwuvts]|theta|phi)\s*=([^=<>≠∈∉⦃⦄∣,;@⟦∧∨'\n]+)$/
/** 続けた根の方程式 W(t)^2=γ(t) の、根の名前 */
const LIFTED = /(?<![A-Za-z{@_])([A-Za-z])\([a-z]\)\^\(\d+\)/
/** 値の条件 W(0)=1 の名前 */
const START = /^\s*([A-Za-z])\([^()=]*\)\s*=[^=]+$/

const relation = perText((r: string) => RELATION.test(r) && r.includes('^') && !/^\s*[a-z]\s*\([a-z, ]*\)\s*=/.test(r) && !/(?<![a-z])[xy](?![a-z])/.test(r) && new Set([...r.replace(/(?:sin|cos|exp|sqrt|pi|theta|phi|tau)/g, ' ').matchAll(/[a-z]/g)].map((m) => m[0]).filter((c) => c !== 'i' && c !== 'e')).size >= 2)
const looped = perText((r: string) => LOOPED.test(r))
const valueOf = perText((r: string): string | null => {
  const m = VALUE.exec(r)
  return m && !/[xyzwuvts]/.test(m[2].replace(/sqrt|sin|cos|tan|exp|theta|phi|tau|\{\w+\}/g, ' ')) ? m[1] : null
})
const liftOf = perText((r: string): string | null => (r.includes('=') && !/[⦃∣∈<>@']/.test(r) && !/^\s*[A-Za-z]\([a-z]\)\s*=/.test(r) ? (LIFTED.exec(r)?.[1] ?? null) : null))

/** 名前 `name`（`{sigma}_1`・`rho`）を使うか */
const bare = (t: string) => t.replaceAll(/[\s{}]/g, '')
const uses = (r: string, name: string) => bare(r).includes(bare(name))

/** 集合の条件で決まっていない文字 */
const LETTERS = perText((r: string): Set<string> => {
  const out = new Set<string>()
  if (!r.includes('ℂ')) return out
  for (const m of r.matchAll(/⦃([^⦃⦄∣]*)∣([^⦃⦄]*)⦄/g)) {
    const own = m[1].trim()
    const cond = m[2].replace(/@\w+|\{\w+\}|(?:sin|cos|exp|sqrt|abs|conj|pi|theta|phi)(?![a-z])/g, ' ')
    for (const c of cond.matchAll(/[xyzwuvts]/g)) if (c[0] !== own && !own.includes(',')) out.add(c[0])
  }
  return out
})

/** 閉路の置換を使う行か（置換に付けた名前・宣言した準同型を使う行も） */
function readsLoops(rows: readonly (string | null)[], own: string): boolean {
  if (looped(own)) return true
  return rows.some((r) => {
    if (r === null || r === own) return false
    const name = looped(r) ? NAMED.exec(r)?.[1] : DECLARED.exec(r)?.[1]
    return name !== undefined && !LOOPED.test(name) && uses(own, name)
  })
}

/** 行 `at` に渡す行の番号 */
export function cutRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const out: number[] = []
  if (rows.some((r) => r !== null && (looped(r) || DECLARED.test(r))) && readsLoops(rows, own)) {
    rows.forEach((r, k) => {
      if (r === null || k === at) return
      if (relation(r) || PATH.test(r) || RANGE.test(r) || DECLARED.test(r) || (looped(r) && NAMED.test(r) && !LOOPED.test(NAMED.exec(r)![1]))) out.push(k)
    })
  }
  const free = LETTERS(own)
  if (free.size > 0) {
    rows.forEach((r, k) => {
      if (r === null || k === at) return
      const v = valueOf(r)
      if (v !== null && free.has(v) && !out.includes(k)) out.push(k)
    })
  }
  // 複素数の集合・交わりの行に、θ の値の行（θ は、P={(e^{iθ}s,e^{iθ}t)} のような別の行の中でもよい）
  if (/[ℂ∩]|⦃.*i (?:theta|phi)/.test(own)) {
    rows.forEach((r, k) => {
      const v = r === null || k === at ? null : valueOf(r)
      if (v !== null && v.length > 1 && !out.includes(k) && rows.some((s, j) => s !== null && j !== k && /[⦃(]/.test(s) && new RegExp(`(?<![A-Za-z{])${v}(?![A-Za-z}])`).test(s))) out.push(k)
    })
  }
  // 続けた根: 方程式と始めの値
  const lifts = new Set(rows.map((r) => (r === null ? null : liftOf(r))).filter((n) => n !== null))
  const called = [...lifts].filter((n) => new RegExp(String.raw`(?<![A-Za-z{@_])${n}\s*\(`).test(own))
  if (called.length > 0) {
    rows.forEach((r, k) => {
      if (r === null || k === at || out.includes(k)) return
      const n = liftOf(r) ?? START.exec(r)?.[1]
      if ((n !== undefined && called.includes(n)) || RANGE.test(r)) out.push(k)
    })
  }
  return out.sort((a, b) => a - b)
}

/** ほかの行の読み方を決めうる行か（変わったら、使う行を計算し直す） */
export const isCutRow = perText((r: string) => valueOf(r) !== null || relation(r) || PATH.test(r) || RANGE.test(r) || DECLARED.test(r) || looped(r) || liftOf(r) !== null || START.test(r))
