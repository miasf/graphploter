// 微分の入った等式に、その条件の行を渡す（読む側は core/src/textbook/motions.rs・boundary_theorems.rs）。名前を決める行ではないので、定義としては渡らない。
// premiseRows.ts の premiseRowsFor から呼ぶ
//
// | 行 | 渡す行 |
// |---|---|
// | \frac{dE}{dt}=0 | m\ddot x=-kx（E=… は定義の行。その式の x・m でつながる） |
// | (ye^{-kx})'=0 | y'=ky |
// | u_r=u_x\cos\theta+u_y\sin\theta | x=r\cos\theta・y=r\sin\theta |
// | \{q,H\}=p/m | \{f,g\}=… の定義の行 |
// | \Delta\mathbf E=… | \nabla\cdot\mathbf E=0 など |
// | \oint_CP\,dx+Q\,dy=… | C=\partial D |
//
// 微分方程式を並べた系（x'=y と y'=-x）は、どちらも図の行なので、まとめた式・決めた量の微分を言う行にだけ渡す

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const NABLA = /@(?:grad|div|rot|curl|lap)(?![a-z])/
const SLOPE = /'|@diff\(|∂/
const OTHER = /[∈∣⟦…∪∩∀∃⇔∨]|@(?:forall|exists|sum|lim|boolean)/

/** 文の中の名前（命令・関数の名前を除く。{vec_E}・omega_0・p_x も 1 つ） */
const names = perText((source): ReadonlySet<string> => {
  const plain = source.replace(/@\w+|\{d_\w+\}|\{vec\}/g, ' ').replace(/(?<![A-Za-z])(?:sinh|cosh|tanh|sin|cos|tan|ln|log|exp|sqrt|abs|sech|pi)(?![a-z])/g, ' ')
  return new Set([...plain.matchAll(/\{\w+\}|(?:alpha|beta|gamma|delta|theta|phi|psi|rho|sigma|omega|mu|nu|tau|lambda|xi|eta|chi)|[A-Za-z](?:_\d+)?/g)].map((m) => m[0].replace(/[{}]/g, '')))
})

/** 座標を式で決めた行 x=r\cos\theta */
const coordinate = perText((source) => /^\s*[xyz]\s*=[^=,]*(?<![A-Za-z])(?:r|theta|phi|rho|s)(?![a-z])/.test(source) && !/^\s*y\s*=[^=]*(?<![A-Za-z])x(?![a-z])/.test(source))
const bracketRule = perText((source) => /^⦃\w+,\w+⦄=.*@diff\(/.test(tight(source)))
const border = perText((source) => /^[A-Za-z]+=∂\(?[A-Z]\)?$/.test(tight(source)))
/** 導関数か ∇ のある等式（y=… のような名前を決める行でない） */
const condition = perText((source) => {
  const s = tight(source)
  return s.split('=').length === 2 && (SLOPE.test(s) || NABLA.test(s) || /^\{?omega\}?\^\(2\)=/.test(s)) && !OTHER.test(s) && !/^(?:[A-Za-z]|\{\w+\})(?:\([^()]*\))?=/.test(s)
})

/** 条件として渡すことのある行か */
export const isMotionRow = (source: string | null): boolean => source !== null && !source.includes('\n') && (coordinate(source) || bracketRule(source) || border(source) || condition(source))

/** 条件を使う等式の種類 */
const asks = perText((source): 'slope' | 'bracket' | 'field' | 'integral' | null => {
  const s = tight(source)
  if (!s.includes('=')) return null
  if (s.includes('@intset(')) return /[∪∩∖⇒⇔]/.test(s) ? null : 'integral'
  if (/^[^∣∈]*⦃[^∣∈]*,[^∣∈]*⦄[^∣∈]*$/.test(s) && !bracketRule(source)) return 'bracket'
  if (OTHER.test(s) || s.includes('⦃')) return null
  if (NABLA.test(s)) return 'field'
  return SLOPE.test(s) || /(?:\w|\})_\((?:[a-z]+)\)|u_theta/.test(s) ? 'slope' : null
})

/** 名前を決める行の名前と右辺 */
const defined = perText((source): { name: string; by: string } | null => {
  const m = /^([A-Za-z](?:_\d+|_\([a-z]\))?|\{\w+\}|theta|phi|psi|rho|omega)(?:\([^()]*\))?=([^=]+)$/.exec(tight(source))
  return m === null ? null : { name: m[1].replace(/[{}()]/g, ''), by: m[2] }
})

/** 行 `at` に渡す条件の行の番号 */
export function motionRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  const kind = asks(own)
  if (kind === null || !rows.some((r, k) => k !== at && isMotionRow(r))) return []
  // 名前を決める行でつながる名前
  const reach = new Set(names(own))
  const out = new Set<number>()
  let composed = /\)'|@diff\([^()]*\)\(/.test(tight(own)) || kind !== 'slope'
  const use = (source: string) => names(source).forEach((n) => reach.add(n))
  for (let grown = true; grown; ) {
    grown = false
    rows.forEach((r, k) => {
      if (r === null || k === at || out.has(k) || r.includes('\n')) return
      const d = defined(r)
      const linked = d !== null && !coordinate(r) ? reach.has(d.name) && !/^[xyzt]$/.test(d.name) : [...names(r)].some((n) => !/^[xyzte]$/.test(n) && reach.has(n)) || condition(r) && [...'xyz'].some((v) => reach.has(v) && new RegExp(`(?<![A-Za-z])${v}'|\\)${v}(?![a-z])`).test(tight(r)))
      if (!linked && !(kind === 'bracket' && bracketRule(r)) && !(kind === 'integral' && border(r))) return
      // 座標の行は、添字か ∂ のある行だけ
      if (coordinate(r) && !(kind === 'slope' || kind === 'field')) return
      if (d === null && !isMotionRow(r)) return
      // 条件は、上の行だけ
      if (d === null && k > at) return
      if (d !== null) composed = true
      out.add(k)
      use(r)
      grown = true
    })
  }
  return composed ? [...out].sort((a, b) => a - b) : []
}
