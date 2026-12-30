// 係数が動く方程式 z^4+cz+1=0 の根を追う行（読む側は core/src/views/braids.rs）と、それが使う行。計算エンジンへ一緒に渡す:
//
// - 係数の行 c=3e^{it}・c(t)=3e^{it}（ほかの行の決めた文字を、たどれるだけ）と、道の並び c=\gamma_1*\gamma_2 の γ₁・γ₂
// - 動く文字の範囲だけの行 0≤t≤2π・t∈[0,2π]
// - 使われる側の行（c=…・範囲）には、方程式の行と、それが使う行の全部（「係数 c の動く道」と説明するため）
//
// 関数の定義 c(t)=… は、もう定義として渡っている。ここで渡すのは、定義と読まれない行

import { perText } from '../perText.ts'

const NAME = String.raw`(?:[A-Za-z](?:_?\d+)?|\{\w+\}(?:_\d+)?|theta|phi|tau|sigma|rho|mu|nu|psi)`
/** 名前を決める行 c=…・c(t)=… */
const GIVEN = new RegExp(String.raw`^\s*(${NAME})\s*(?:\(\s*(${NAME})\s*\)\s*)?=([^=]+)$`)
/** 範囲だけの行の文字 */
const RANGE = new RegExp(String.raw`^\s*[^<>=∈∣;⦃,]+[<>]=?\s*(${NAME})\s*[<>]=?[^<>=∈∣;⦃,]+$|^\s*(${NAME})\s*∈\s*\[[^⦃∣\]]*\]\s*$`)
/** 等式でも、別のものと決まっている行（印の行・集合・論理・微分方程式・行列） */
const OTHER = /[⦃⟦'∀∃⇒⇔∧∨≠∼↦\n]|^\s*[@[]/

/** 道の名前だけの積 */
const LOOPS = /^(?:\s*[(]*\s*\{gamma\}(?:_\d+)?\s*[)]*(?:\^\(?-?\d+\)?)?\s*\*?)+$/

const plain = (name: string) => name.replace(/[{}_]/g, '')

/** 文の中の文字（続けて書いた cz は c と z。sin・pi などの組み込みの名前は数えない） */
function letters(text: string): Set<string> {
  const out = new Set<string>()
  const words = text.replace(/@\w+/g, ' ').matchAll(/\{(\w+)\}(?:_(\d+))?|[A-Za-z]+(?:_?\d+)?/g)
  for (const m of words) {
    if (m[1] !== undefined) {
      out.add(m[1] + (m[2] ?? ''))
      continue
    }
    const [, word, digits] = /^([A-Za-z]+)_?(\d*)$/.exec(m[0])!
    if (/^(?:theta|phi|tau|sigma|rho|mu|nu|psi)$/.test(word)) out.add(word + digits)
    else if (!/^(?:sin|cos|tan|exp|ln|log|sqrt|abs|pi|conj|arg|Re|Im|sinh|cosh|tanh)$/.test(word)) {
      const each = [...word]
      each.forEach((c, k) => out.add(k === each.length - 1 ? c + digits : c))
    }
  }
  return out
}

/** 名前を決める行 c=…・c(t)=… の読み（座標・値の行 z=2+3i・y=x^2 は係数の行でない） */
const decides = perText((source: string): RegExpExecArray | null => {
  const m = OTHER.test(source) ? null : GIVEN.exec(source.split(/,(?![^()]*\))/)[0])
  // z=\gamma_1*\gamma_2 は、道の並び
  return m && (!/^(?:[xyzwtei]|w\d+)$/.test(plain(m[1])) || /^[zw]$/.test(plain(m[1])) && m[2] === undefined && LOOPS.test(m[3])) ? m : null
})

/** 方程式の行 P(z,t)=0 の形か（累乗か掛け算のある等式で、座標 x・y を使わない。名前を決める行は除く） */
const equation = (source: string | null) => (source === null ? null : moving(source))
const moving = perText((source: string): string | null => {
  if (OTHER.test(source) || !source.includes('=')) return null
  const first = source.split(/,(?![^()]*\))/)[0]
  if ((first.match(/=/g) ?? []).length !== 1 || /[<>]/.test(first)) return null
  const head = GIVEN.exec(first)
  // z=… は曲面・値の行。f(t)=… は定義
  if (head && (head[2] === undefined || letters(head[3]).has(plain(head[2])))) return null
  const used = letters(first)
  if (used.has('x') || used.has('y') || !/\^\(|\w\s*\(/.test(first)) return null
  return source
})

/** 係数の動く方程式の行かもしれないか */
export const isMovingEquation = (source: string | null): boolean => equation(source) !== null

/** 方程式の行 `at` が使う行の番号。根を追う行でなければ空 */
function helpers(rows: readonly (string | null)[], at: number): number[] {
  const own = equation(rows[at] ?? null)
  if (own === null) return []
  const out = new Set<number>()
  const given = rows.map((r, k) => (r === null || k === at ? null : decides(r)))
  const used = letters(own)
  const queue = [...used]
  for (let j = 0; j < queue.length; j++) {
    given.forEach((g, k) => {
      if (!g || out.has(k) || plain(g[1]) !== queue[j]) return
      out.add(k)
      for (const n of letters(g[3])) if (!used.has(n)) { used.add(n); queue.push(n) }
    })
  }
  let ranged = false
  rows.forEach((r, k) => {
    const m = r === null || k === at ? null : RANGE.exec(r)
    const name = m && plain(m[1] ?? m[2])
    if (name && used.has(name)) {
      out.add(k)
      ranged = true
    }
  })
  // 係数が動く式か: 範囲の行のある文字か、虚数単位と t・θ・s
  if (!ranged && !(used.has('i') && [...used].some((n) => /^(?:t|s|u|theta|phi|tau)$/.test(n)))) return []
  return [...out]
}

/** 行 `at` に渡す、根を追う計算の行の番号 */
export function braidRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  if (equation(own) !== null) return helpers(rows, at)
  if (!isBraidRow(own)) return []
  for (let k = 0; k < rows.length; k++) {
    const of = k === at ? [] : helpers(rows, k)
    if (of.includes(at)) return [k, ...of.filter((j) => j !== at)].sort((a, b) => a - b)
  }
  return []
}

/** 根を追う計算に関わりうる行か（変わったら、使う行を計算し直す） */
export const isBraidRow = (source: string | null): boolean => source !== null && braid(source)
const braid = perText((source) => !OTHER.test(source) && (equation(source) !== null || decides(source) !== null || RANGE.test(source)))
