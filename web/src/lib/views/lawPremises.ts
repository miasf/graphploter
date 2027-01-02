// 写像・変分・楕円関数の公式の行に、その前提の行を渡す（premiseRows.ts から呼ぶ。読む側は core の textbook/fixed_points.rs・
// derivatives/variations.rs・textbook/wp_laws.rs）。どれも名前を決める行ではないので、定義としては渡らない
//
// | 行 | 渡す上の行 |
// |---|---|
// | \exists x\in D,\ f(x)=x・\deg f=(-1)^{n+1} | f:D\to D\text{ は連続}・f:S^n\to S^n・f(0)=1（同じ名前の写像） |
// | \left.\frac d{d\varepsilon}J[y+\varepsilon\eta]\right|_{\varepsilon=0}=… | \eta(a)=\eta(b)=0 |
// | \frac{\partial F}{\partial y'}・\frac{\delta J}{\delta y} | F=F(x,y,y')・F=\sqrt{1+y'^2}・J[y]=\int…・y=ax+b |
// | y^2=4x^3-g_2x-g_3・e_1+e_2+e_3=0 | x=\wp(z)・e_1=\wp(\omega_1/2) |
// | \left(\frac{dy}{du}\right)^2=(1-y^2)(1-k^2y^2) | y=\operatorname{sn}u |
// | [K:\mathbb Q]=3（K=\mathbb Q(\theta) の下） | \theta=\sqrt[3]{2}（極座標の曲線とも読める行） |
// | N_{K/\mathbb Q}(1-\zeta_5)=5・|G|=8 | K=\mathbb Q(\zeta_5)・G=\operatorname{Gal}(K/\mathbb Q) |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))

/** 写像の宣言 f:A→B（「は連続」つきも）か、値 f(0)=1 の、写像の名前 */
const map = perText((source): string | null => {
  const s = tight(source)
  return /^([a-zA-Z]):[^↦]*→/.exec(s)?.[1] ?? /^@arrow([a-zA-Z])=⦃/.exec(s)?.[1] ?? /^([a-zA-Z])は連続$/.exec(s)?.[1] ?? /^([f-h])\(-?[\d./()]+\)=-?[\d./()]+$/.exec(s)?.[1] ?? null
})
/** 写像の名前を使う、不動点・写像度の行か */
const aboutMap = (s: string, f: string) => (/^@(?:exists|forall)\(/.test(s) && s.includes(`${f}(`)) || new RegExp(String.raw`(?:@deg|\{deg\})\(?(?:\w∘)*${f}(?![\w(])`).test(s)

const SIDE = /^(\{(?:eta|phi|xi)\}|h|v)\([^()=]+\)=(?:\1\([^()=]+\)=)?0$/
/** 変分の記号のある行か */
const varied = (s: string) => /\{delta\}|∂|@diff\(|_\([a-z]'\)|\w\[/.test(s)
/** 汎関数・被積分関数の行の名前（J[y]=@int…・F=…y'…・F=F(x,y,y')） */
const lagrangian = perText((source): string | null => {
  const s = tight(source)
  return /^([A-Z])(?:[[(][a-z][\])])?=@int(?:set)?\(/.exec(s)?.[1] ?? /^([A-Z])(?:\([a-z',]+\))?=[^=∈<>]*[a-z]'/.exec(s)?.[1] ?? /^([A-Z])=[A-Z][+-][A-Z]$/.exec(s)?.[1] ?? null
})
/** 曲線の行 y=ax+b・y(x)=x^2 */
const curve = (s: string) => /^[a-z](?:\([a-z]\))?=[^=∈<>@]+$/.test(s)
/** ヤコビの楕円関数の行 y=sn u・s=sn u の名前 */
const jacobi = (s: string) => /^([a-z])=[^=]*jacobi[SCD]N/.exec(s)?.[1] ?? null
/** 数体・ガロア群の行 K=ℚ(ζ_5)・G=Gal(K/ℚ) の名前 */
const field = (s: string) => /^([A-Z])=(?:ℚ\(|\{Gal\}\().*\)$/.exec(s)?.[1] ?? null
/** 根号の数だけの行 θ=∛2。極座標の曲線 θ=f(r) とも読めるので、スライダーにならない */
const angle = (s: string) => /^(?:\{?theta\}?)=[-+*\/^().,\d]*(?:(?:sqrt|surd|pi|i)[-+*\/^().,\d]*)+$/.test(s) && /sqrt|surd/.test(s)
/** 体を作る数 θ=∛2（座標の角と同じ字なので、定義として渡らない） */
const generator = (s: string) => /^(theta|phi|rho)=(?:sqrt|surd|[\d(])[^=<>]*$/.exec(s)?.[1] ?? null
const mentions = (s: string, n: string) => new RegExp(`(?<![A-Za-z{])${n}(?![a-z(])|_${n}\\}`).test(s)
const wp = (s: string) => /^(?:[a-z]|e_\d)=[^=]*\{wp\}/.test(s)

export const isLawPremise = (source: string) => {
  const s = tight(source)
  return map(source) !== null || SIDE.test(s) || lagrangian(source) !== null || wp(s) || jacobi(s) !== null || field(s) !== null || angle(s) || generator(s) !== null
}

/** 行 `at` に渡す前提の行の番号（上にある行だけ） */
export function lawPremisesFor(rows: readonly (string | null)[], at: number): number[] {
  const own = rows[at] ?? null
  if (own === null) return []
  const s = tight(own)
  const above = rows.slice(0, at).map((r) => (r === null || r.includes('\n') ? null : r))
  const out = new Set<number>()
  above.forEach((r, k) => {
    if (r === null) return
    const f = map(r)
    if (f !== null && aboutMap(s, f)) out.add(k)
    if (SIDE.test(tight(r)) && s.includes('varepsilon')) out.add(k)
    if (wp(tight(r)) && /g_[23]|e_[123]/.test(s)) out.add(k)
    const j = jacobi(tight(r))
    if (j !== null && mentions(s, j) && (varied(s) || s.includes('jacobi'))) out.add(k)
  })
  // 数体・群の名前は、その右辺の名前まで
  let text = s
  // θ^2∈K の θ と、K=ℚ(θ) の中の θ
  for (let size = -1; size !== text.length; ) {
    size = text.length
    above.forEach((row, k) => {
      const r = row === null ? '' : tight(row)
      const n = field(r) ?? (text !== s ? generator(r) : null)
      if (n === null || out.has(k) || !mentions(text, n)) return
      out.add(k)
      text += ` ${r.slice(r.indexOf('=') + 1)}`
    })
  }
  // 体の行の θ
  if (/ℚ/.test(text) && /theta/.test(text)) above.forEach((r, k) => r !== null && angle(tight(r)) && out.add(k))
  // 変分: 被積分関数・汎関数の行と、その行があるときの曲線の行
  if (varied(s)) {
    const names = above.map((r) => (r === null ? null : lagrangian(r)))
    // L=T-V の T・V の行も
    let all = s
    for (let k = names.length - 1; k >= 0; k--) {
      const n = names[k]
      if (n === null || !new RegExp(`(?<![A-Za-z{_])${n}(?![a-z])`).test(all)) continue
      out.add(k)
      all += ` ${tight(above[k]!).slice(2)}`
    }
    above.forEach((r, k) => r !== null && /^[A-Z]=[^=@]*[a-z]/.test(tight(r)) && all !== s && mentions(all.slice(s.length), tight(r)[0]) && out.add(k))
    if (names.some((n, k) => n !== null && out.has(k)) && /\{delta\}|\w\[/.test(s)) above.forEach((r, k) => r !== null && curve(tight(r)) && !wp(tight(r)) && out.add(k))
  }
  return [...out].sort((a, b) => a - b)
}
