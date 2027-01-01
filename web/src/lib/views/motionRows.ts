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
// | \nabla\cdot\mathbf E=-\Delta V | \mathbf E=-\nabla V（太字の量を決める行） |
// | v^2-v_0^2=2ax | v=v_0+at・x=v_0t+\frac12at^2 |
//
// 微分方程式を並べた系（x'=y と y'=-x）は、どちらも図の行なので、まとめた式・決めた量の微分を言う行にだけ渡す

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const NABLA = /@(?:grad|div|rot|curl|lap)(?![a-z])/
const SLOPE = /'|@diff\(|∂/
/** 偏微分の添字 u_t・u_{xx} */
const PARTIAL = /[A-Za-z}]_\([xyzt]+\)/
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
  return s.split('=').length === 2 && (SLOPE.test(s) || NABLA.test(source) || PARTIAL.test(s) && !/[,∧]/.test(s) || /^\{?omega\}?\^\(2\)=/.test(s)) && !OTHER.test(s) && !/^(?:[A-Za-z]|\{\w+\})(?:\([^()]*\))?=/.test(s)
})

/** 条件として渡すことのある行か */
export const isMotionRow = (source: string | null): boolean => source !== null && !source.includes('\n') && (coordinate(source) || bracketRule(source) || border(source) || condition(source))

/** 条件を使う等式の種類 */
const asks = perText((source): 'slope' | 'bracket' | 'field' | 'integral' | null => {
  const s = tight(source)
  if (!s.includes('=')) return null
  if (s.includes('@intset(')) return /[∪∩∖⇒⇔]/.test(s) ? null : 'integral'
  if (/^[^∣∈]*⦃[^∣∈]*,[^∣∈]*⦄[^∣∈]*$/.test(s) && !bracketRule(source)) return /\(⦃|[∪∩∖∅↦⟂ℝℤ∨∧]/.test(s) ? null : 'bracket'
  if (OTHER.test(s) || s.includes('⦃')) return null
  if (NABLA.test(source)) return 'field'
  return SLOPE.test(s) || /(?:\w|\})_\((?:[xyztr]|theta|phi|rho)+\)|u_theta/.test(s) ? 'slope' : null
})

/** 名前を決める行の名前と右辺 */
const defined = perText((source): { name: string; by: string } | null => {
  const m = /^([A-Za-z](?:_\d+|_\([a-z]\))?|\{\w+\}|theta|phi|psi|rho|omega)(?:\([^()]*\))?=([^=]+)$/.exec(tight(source))
  return m === null ? null : { name: m[1].replace(/[{}()]/g, ''), by: m[2] }
})

/** 文字 v の導関数が書いてあるか（v'・v_x・\frac{dv}{dt}） */
const slopeOf = (source: string, v: string) => new RegExp(`(?<![{_@])${v}(?:'|_\\()|(?:@diff\\([^()]*\\)|∂|\\(d)\\(?${v}(?![a-z_])`).test(tight(source))

/** 定数・ベクトルの文字だけの関係 \lambda^2+a\lambda+b=0・|\mathbf u|=1 */
const constants = perText((source) => {
  const s = tight(source)
  return s.split('=').length === 2 && !OTHER.test(s) && !SLOPE.test(s) && !NABLA.test(source) && !/[⦃⦄⟦→∼:;,<>≤≥≠⋆∘⊗]|@/.test(s) && /[\^*]|abs\(/.test(s) && ![...names(source)].some((n) => /^[xyzt]$/.test(n))
})

/** 微分の印の無い等式で、上の行の量の関係かもしれないもの（v^2-v_0^2=2ax・\mathbf F\cdot\mathbf v=0） */
const relation = perText((source) => {
  const s = tight(source)
  return s.split('=').length === 2 && !OTHER.test(s) && !/[⦃⟦→∼:;<>≤≥≠⋆∘⊗]|@/.test(s) && defined(source) === null && !/[A-Za-z}]\((?!d_)/.test(s.replace(/(?:sin|cos|tan|sinh|cosh|tanh|ln|log|exp|sqrt|abs)(?=\()/g, '')) && [...names(source)].some((n) => !/^[xyzte]$/.test(n))
})

/** 括弧の外にコンマのある行 x'=y, y'=-x, x(0)=1（系や初めの条件を並べた図の行） */
const listed = perText((source) => {
  let s = tight(source)
  for (let before = ''; before !== s; ) {
    before = s
    s = s.replace(/[({⦃⟦][^(){}⦃⦄⟦⟧]*[)}⦄⟧]/g, '')
  }
  return s.includes(',')
})

/** 文字の式で量を決める行 E=\hbar\omega・F=-\frac{dV}{dr}（グラフの行 y=…・集合・行列・引数のある関数は除く） */
const quantity = perText((source) => /^(?![xyzt]=)(?:[A-Za-z]|\{\w+\}|[a-z]{2,5})=/.test(tight(source)) && !/[⦃⟦[\]ℚℤℝℂℕ;,<>≤≥≠∪∩…]|@(?!diff)/.test(source) && /[A-Za-z].*[A-Za-z]/.test(defined(source)?.by ?? ''))

/** 行 `at` に渡す条件の行の番号 */
export function motionRowsFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null || own.includes('\n')) return []
  // 上で決めた名前の、2 つ目の行 E=\frac{p^2}{2m}（E=\hbar\omega の下）
  const head = defined(own)
  const again = head !== null && quantity(own) && rows.some((r, k) => r !== null && k < at && quantity(r) && defined(r)?.name === head.name)
  // 積分や定数の文字で決めた y の値 y(0)=0
  const point = /^y\([\d.]+\)=/.test(tight(own)) && rows.some((r, k) => r !== null && k < at && defined(r)?.name === 'y' && [...names(defined(r)!.by)].some((n) => !/^[xyzte]$/.test(n)))
  const kind = asks(own) ?? (OTHER.test(tight(own)) ? null : again || point ? 'slope' : relation(own) ? 'relation' : null)
  if (kind === null || listed(own)) return []
  // 名前を決める行でつながる名前
  const reach = new Set(names(own))
  const texts = [own]
  const out = new Set<number>()
  let composed = again || point || /\)'|@diff\([^()]*\)\(/.test(tight(own)) || kind !== 'slope'
  let used = false
  const scalar = (v: string) => /^[xyzt]$/.test(v)
  const link = (r: string, d: ReturnType<typeof defined>) => {
    if (coordinate(r)) return [...names(r)].some((n) => !/^[xyzte]$/.test(n) && reach.has(n))
    // x=A\cos\omega t は、x の導関数か、微分の無い関係の行へ（グラフの行 y=x^2 を、場の式の y に入れない）
    if (d !== null) return reach.has(d.name) && (!scalar(d.name) || d.name !== 't' && (kind === 'relation' ? names(d.by).has('t') : again || point || texts.some((s) => slopeOf(s, d.name))))
    return [...names(r)].some((n) => !/^[xyzte]$/.test(n) && reach.has(n)) || condition(r) && [...'xyz'].some((v) => reach.has(v) && slopeOf(r, v))
  }
  for (let grown = true; grown; ) {
    grown = false
    rows.forEach((r, k) => {
      if (r === null || k === at || out.has(k) || r.includes('\n')) return
      const d = defined(r)
      if (!link(r, d) && !(kind === 'bracket' && bracketRule(r)) && !(kind === 'integral' && border(r))) return
      // 座標の行は、添字か ∂ のある行と、r を使う関係の行だけ
      if (coordinate(r) && !(kind === 'slope' || kind === 'field' || kind === 'relation')) return
      // 微分の無い |a+b|=3 には、|a|=r を渡さない（条件を並べた行かもしれない）
      if (d === null && !isMotionRow(r) && !(constants(r) && kind !== 'relation')) return
      // 条件は、上の行だけ
      if (d === null && k > at) return
      if (d !== null) composed = true
      // x'=y・y'=-x の下の x''=-x
      if (d === null && [...names(r)].some((n) => new RegExp(`(?<![A-Za-z])${n}''`).test(tight(own)) && !new RegExp(`(?<![A-Za-z])${n}''`).test(tight(r)) && slopeOf(r, n))) composed = true
      // u_t+cu_x=0 の下の u_{tt}=c^2u_{xx}
      if (d === null && PARTIAL.test(tight(r)) && /_\([xyzt]{2,}\)/.test(tight(own)) && !/_\([xyzt]{2,}\)/.test(tight(r))) composed = true
      // |\mathbf u|=1 の下の \mathbf u\cdot\mathbf u'=0
      if (d === null && constants(r) && r.includes('{vec_')) composed = true
      if (d === null || /'|@|∂|\{vec_/.test(r)) used = true
      out.add(k)
      texts.push(r)
      names(r).forEach((n) => reach.add(n))
      grown = true
    })
  }
  // 微分の無い関係の行は、ベクトルの式で決めた量か、時刻・座標の式で決めた 2 つ以上の量があるときだけ
  if (kind === 'relation' && !(own.includes('{vec_') && used) && [...out].filter((k) => coordinate(rows[k]!) || names(defined(rows[k]!)?.by ?? '').has('t')).length < 2) return []
  return composed ? [...out].sort((a, b) => a - b) : []
}
