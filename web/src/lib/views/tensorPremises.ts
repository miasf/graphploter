// 成分を決めていないテンソル・場・形式の公式の行に、上の行の条件と名前の決め方を渡す（読む側は core/src/any_tensor.rs）。
//
// | 行 | 渡す行 |
// |---|---|
// | S_(ij)A_(ij)=0 | S_(ij)=S_(ji)・A_(ij)=-A_(ji) |
// | {sigma}_(kk)=(3{lambda}+2 mu){varepsilon}_(kk) | {sigma}_(ij)={lambda}{varepsilon}_(kk)@cdiff(ij)+2 mu{varepsilon}_(ij) |
// | dF=0 | F=dA |
// | @diff(i) r=((x_(i))/(r)) | r= sqrt(x_(k)x_(k)) |
// | {alpha}∧{beta}=-{beta}∧{alpha} | {alpha}∈{Omega}^(1)(M)・{beta}∈{Omega}^(1)(M) |
// | B_(ii)=A_(ii) | R_(ik)R_(jk)=@cdiff(ij)・B_(ij)=R_(ik)R_(jl)A_(kl) |
//
// 名前を決める行としては渡らないので（premiseRows.ts と同じ）、公式の行にだけ、名前でつながる上の行を渡す

import { perText } from '../perText.ts'

const LETTER = String.raw`(?:[a-z]|\{?(?:alpha|beta|gamma|delta|kappa|lambda|mu|nu|rho|sigma|tau)\}?|\d)`
/** 番号 2 つ以上の名前・番号の付いた微分・場と形式の演算 */
const MARK = new RegExp(
  [
    String.raw`[_^]\(\s*(?:${LETTER}\s*'?\s*){2,}\)`,
    String.raw`@(?:bdiff|backdiff|cdiff)\(`,
    String.raw`@diff\(\s*(?:[i-n]|\{?(?:alpha|beta|mu|nu|lambda|rho|sigma)\}?)\s*\)`,
    // 4 元ベクトル {p_mu} =m {u_mu}・{u_mu} u^(mu)=-1
    String.raw`\{[a-z]_(?:mu|nu)\}|(?<![A-Za-z])[a-z]\^\(\{?(?:mu|nu)\}?\)`,
    String.raw`\{cal_L\}_\(|\{iota(?:_[A-Z])?\}|\{i_[A-Z]\}|⌟|⊗`,
    // α∧β（ギリシャ文字の名前どうしの ∧ は、形式の外積）
    String.raw`\{?(?:alpha|beta|gamma|omega|eta|theta|sigma|tau)\}?\s*∧\s*\{?(?:alpha|beta|gamma|omega|eta|theta|sigma|tau)\}?`,
    String.raw`(?<![A-Za-z{@_])d\s*(?:\{\w+\}|(?:theta|phi|sigma|tau)(?=\s*(?:=|∧|$))|[A-Z](?![a-z])|\()`,
  ].join('|'),
)
const claim = perText((source) => !/[⦃⟦∈∣<>≤≥≠…\n]/.test(source) && source.includes('=') && MARK.test(source))
/** 原点からの距離を決める行 r=√(x_kx_k)・r²=x_kx_k・x_kx_k=r² */
const distance = /^\s*r\s*(?:\^\(2\))?\s*=\s*(?:sqrt\()?\s*x_\(([a-z])\)\s*x_\(\1\)|^\s*x_\(([a-z])\)\s*x_\(\2\)\s*=\s*r\s*\^\(2\)\s*$/
/** 条件になる行: 公式の形の行・次数の宣言・境界の無い範囲・番号の数字で区別した数 I_1=…・K=… */
// 群の名前 G=S_3 は、番号の付いた数ではない
const premise = perText((source) => !source.includes('\n') && !/^\s*[A-Z]\s*=\s*[A-Z]_\d+\s*$/.test(source) && (claim(source) || /^\s*∂\(?[A-Z]\)?\s*=\s*∅\s*$/.test(source) || /∈\s*\{(?:Omega|Lambda)\}/.test(source) || distance.test(source) || (/^\s*(?:[A-Z](?:_\d)?|\{\w+\}_\d)\s*=[^=⦃⟦[;]+$/.test(source) && /\{\w+\}_\d|@tr|@det|[A-Z]_\d/.test(source))))

/** 行に出る名前（番号の文字と命令の名前は除く） */
const names = perText((source): readonly string[] => {
  const plain = source
    .replace(/[_^]\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)/g, ' ')
    .replace(/@(?:b?diff|backdiff|cdiff)\([^()]*\)/g, ' ')
    .replace(/@[a-z]+|sqrt|abs/g, ' ')
  const out = new Set<string>()
  for (const m of plain.matchAll(/\{(?:vec_)?(\w+)\}|(?<![A-Za-z])(alpha|beta|gamma|delta|lambda|theta|phi|mu|nu|rho|sigma|tau|xi|eta|psi)(?![A-Za-z])|[A-Za-z]/g)) {
    const n = m[1] ?? m[2] ?? m[0]
    if (n !== 'd') out.add(n)
  }
  // 場 X の添えた演算 {cal_L}_(X)・@bdiff(X)
  for (const m of source.matchAll(/(?:\{(?:cal_L|iota)\}_|@bdiff)\(\s*([U-Z])\s*\)/g)) out.add(m[1])
  return [...out]
})

/** ほかの公式の条件になりうる行か */
export const isTensorPremise = (source: string | null) => source !== null && premise(source)

/** 行 `at` に渡す上の行の番号 */
export function tensorPremisesFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  const matrices = (s: string) => /@(?:tr|det)|\^\(\s*T\s*\)/.test(s)
  if (own === null || own.includes('\n') || !own.includes('=') || !(claim(own) || matrices(own) || own.includes('@intset('))) return []
  const need = new Set(names(own))
  const out: number[] = []
  for (let grown = true; grown; ) {
    grown = false
    rows.slice(0, at).forEach((r, k) => {
      if (r === null || out.includes(k) || !(premise(r) || (matrices(r) && /=/.test(r) && !/[⦃⟦[;∈]/.test(r)))) return
      if (!names(r).some((n) => need.has(n)) && !r.includes('∅')) return
      out.push(k)
      names(r).forEach((n) => need.add(n))
      grown = true
    })
  }
  return out.sort((a, b) => a - b)
}
