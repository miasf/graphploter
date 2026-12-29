// テンソルを決める行の左辺の名前と、同じ名前の 2 つ目の行の見分け（計算エンジンの core/src/tensors.rs）。
//
// T=u⊗v⊗w の下の T_{ijk}=u_iv_jw_k は、T をもう一度決める行でなく、成り立つかを確かめる等式。どちらの行が上かは画面しか知らないので、
// 下の行を定義として渡さない（渡すと、上の行の方が等式になり、図が消える）

export interface TensorHead {
  name: string
  /** 右辺の後ろに番号の範囲がある（場所を分けて決める行かもしれない） */
  ranged: boolean
}

const NAME = String.raw`([A-Za-z]|\{\w+\})`
/** T=u⊗v⊗w・T=v^(⊗3)・C={einsum}(…)・S={Sym}(T) */
const WHOLE = new RegExp(String.raw`^${NAME}(?:_(\d+))?\s*=(?!=)([^=<>≤≥≠∈∣⇔]+)$`)
/** 断面 T_(::1)=A・T_(1,:,:)=A */
const SLICE = new RegExp(String.raw`^${NAME}_\((?=[^()]*[:*])(?=[^()]*\d)(?![^()]*\d\s*\*\s*\d)[:*,\s\d]+\)\s*=(?!=)`)
/** 成分の行 T_(ijk)=…（番号 2 つ以上の文字だけ） */
const LETTERS = new RegExp(String.raw`^${NAME}_\(((?:\s*(?:theta|phi|rho|sigma|tau|mu|nu|psi|[A-Za-z]|\{\w+\})\s*,?)+)\)\s*=(?!=)(.+)$`, 's')

const plain = (name: string) => name.replace(/[{}]/g, '')

/** ⊗・einsum・Sym・Alt・断面で決める行の名前（計算の前から分かる） */
export function tensorName(source: string): string | null {
  // einsum の "ij,jk->ik" の > を、不等号と見ない
  const text = source.trim().replace(/"[^"]*"/g, '')
  const slice = SLICE.exec(text)
  if (slice) return plain(slice[1])
  const whole = WHOLE.exec(text)
  if (!whole || /^[xyzwd]$/.test(whole[1]) || !/⊗|^\s*\{(?:einsum|Sym|Alt)\}/.test(whole[3])) return null
  return plain(whole[1]) + (whole[2] ?? '')
}

/** テンソルの全部の成分を決められる行 `T=…`・`T_(ijk)=…` の左辺。右辺が自分を使う行（漸化式・T_{ijk}=T_{jik}）は除く */
export function tensorHead(source: string): TensorHead | null {
  const text = source.trim()
  const letters = LETTERS.exec(text)
  if (!letters) {
    const name = SLICE.test(text) ? null : tensorName(text)
    return name === null ? null : { name, ranged: false }
  }
  const [, name, index, body] = letters
  const list = index.match(/theta|phi|rho|sigma|tau|mu|nu|psi|\{\w+\}|[A-Za-z]/g) ?? []
  if (list.length < 2 || new Set(list).size !== list.length || list.some((v) => /^[xyzwtuvd]$/.test(v)) || /^[xyzwd]$/.test(name)) return null
  const own = name.replace(/[{}]/g, '\\$&')
  if (new RegExp(`(?<![A-Za-z{])${own}(?![A-Za-z}])`).test(body)) return null
  let depth = 0
  const ranged = [...body].some((c) => {
    depth += '([{⦃⟦'.includes(c) ? 1 : ')]}⦄⟧'.includes(c) ? -1 : 0
    return depth === 0 && c === ','
  })
  return { name: plain(name), ranged }
}
