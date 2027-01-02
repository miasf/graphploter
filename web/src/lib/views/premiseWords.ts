// 条件の行の説明: 下の行の条件に使われている行（|w| < 1・ω³ = 1・a⃗·b⃗ = 0）の真偽の文を、「条件の行」に替える。
// 条件の行は、いつも成り立つ式ではないのが当たり前なので、「偽」とは言わず、成り立たない例だけを添える

export const PREMISE = '条件の行（下の行が、この条件のもとでの真偽を答えます）'

const WAITING = /^(?:成り立たない（偽）。反例: [^·]*（条件 [^·]*）|(?:上の|条件の)[^·]*だけからは決まりません（[^·]*）|真偽は決められません（この形はまだ決められません。集合「[^」]*」を読めません）|真か偽か、この方法では決められません（上の[^·]*）|実数の [^·]*では、上の[^·]*同時には成り立ちません（[^·]*）|成り立たない（偽）(?:（上線[^）]*）)?(?= · |$))/
/** 片側が数だけの条件 a⃗·b⃗=1 の、上の行だけを条件にした反例。a·b = 2 の点も入るので、終わりの「 · 32 ms」まで */
const WAITING_VALUE = /^(?:成り立たない（偽）。上の[^。]*条件にすると、反例があります|いつも成り立つ式ではありません（文字を決める条件の式と読みました）。成り立たない例): .*?(?= · \d+ ms|$)/
/** 上の行だけからは出ない等式 sin β = a/r。主張のこともあるので「偽」は残し、下の行の条件にもなっていることを添える */
const NOT_FROM_ABOVE = /^(成り立たない（偽）。上の[^。]*条件にすると、反例があります: .*?)(?= · \d+ ms|$)/
/** 複素数・文字の範囲 |w| < 1 の「いつでも成り立つ式ではありません（偽）。反例: w = 0.7 + 0.9i」 */
const RANGE = /^いつでも成り立つ(?:式では|文では)(?:ありません|ない)（偽）(?:。(反例: [^·]*?))?(?=\s*(?:·|$))/
/** 1 つの文字（か、その絶対値・実部・虚部）と数を比べる不等式 |w|<1・0<a・Re z>0 の LaTeX */
const ORDER = String.raw`(?:<|>|\\leq?(?![a-z])|\\geq?(?![a-z]))`
const LETTER = String.raw`(?:[a-zA-Z]|\\[a-z]+)`
const CONDITION = new RegExp(
  String.raw`^\s*(?:-?[\d.]+\s*${ORDER}\s*)?(?:(?:\\left)?(?:\||\\lvert)\s*${LETTER}\s*(?:\\right)?(?:\||\\rvert)|(?:\\operatorname\{(?:Re|Im)\}|\\Re|\\Im)\s*(?:\\left)?\(?\s*[a-zA-Z]\s*(?:\\right)?\)?|${LETTER})\s*(?:${ORDER}|\\neq?)\s*-?[\d.]+\s*$`,
)

/** 平均・分散に名前や値を付ける行 E[X]=μ・V[X]=σ²・\operatorname{Cov}(X,Y)=0 の LaTeX */
const MOMENT = /^\s*(?:E|V|\\operatorname\{(?:E|V|Var|Cov)\})\s*(?:\\left)?[[(]\s*[A-Z](?:_\{?\w+\}?)?\s*(?:,\s*[A-Z](?:_\{?\w+\}?)?\s*)?(?:\\right)?[\])]\s*=\s*(?:[a-z]|\\[a-z]+|-?[\d.]+)(?:\s*\^\s*\{?2\}?)?\s*$/

/** 名前の種類だけを決める行のしるし（core/src/declaration_rows/words.rs の ROLE） */
const DECLARED = '（種類を決める行）'

export interface PremiseRow {
  latex: string
  /** 下の行の条件に使われているか */
  premise: boolean
  /** そのうち、単独では「どの値でも」の主張と読まれる行か */
  assumed: boolean
}

/** 説明の文を、行の役目に合わせた文にする */
export function rowWords(text: string, { latex, premise, assumed }: PremiseRow): string {
  // 下に使う行が無い |w| < 1 は、偽の主張ではなく、まだ使われていない条件
  if (!premise) {
    if (!CONDITION.test(latex)) return text
    return text.replace(RANGE, (_, at?: string) => `文字の条件の式（下の行に主張を書くと、この条件のもとでの真偽を答えます）${at ? `。成り立たない例: ${at.replace(/^反例: /, '')}` : ''}`)
  }
  if (text.includes(DECLARED)) return text.replace(DECLARED, `${DECLARED}。下の行の条件に使っています`)
  // 平均・分散の名前を決める行の「どの確率変数でも成り立つわけではありません」は、当たり前なので言わない
  if (MOMENT.test(latex)) return text.replace(/^成り立たない（偽）。どの確率変数でも[^·]*?(?=\s*(?:·|$))/, PREMISE)
  const waited = (/=\s*-?[\d.]+\s*$/.test(latex) ? text.replace(WAITING_VALUE, PREMISE) : text)
    .replace(WAITING, PREMISE)
    .replace(RANGE, (_, at?: string) => (at ? `${PREMISE}。いつも成り立つ式ではありません（${at}）` : PREMISE))
  if (waited === text && NOT_FROM_ABOVE.test(text)) return text.replace(NOT_FROM_ABOVE, '$1。下の行では、この式も条件にしています')
  if (!assumed || waited !== text) return waited
  return text.replace(/^真か偽か、この方法では決められません/, PREMISE)
    .replace(/^[A-Z]・?[^（]{0,12} が数なら成り立ちますが、行列なら成り立つとは限りません（行列での(反例: [^）]*)）。[^·]*/, `${PREMISE}。いつも成り立つ式ではありません（$1） `)
    .replace(/^成り立たない（偽）(?:（[^（）]* のとき）)?。(反例: [^·]*?)(?=\s*(?:·|$))/, `${PREMISE}。いつも成り立つ式ではありません（$1）`)
}

/** 図の無い答え（真偽・条件・決まらない）の説明か。座標系の案内と角度の範囲の欄は、図を描いた行にだけ出す */
export const figurelessKind = (kind: string) => /^(?:成り立|真か偽か|真偽は|調べた(?: \d+ 個の値|点)では|見えている範囲では成り立つ|いつ(?:でも|も)成り立つ|一般には成り立|上の[^。]*だけからは|実数の [^。]*同時には|条件の|文字の条件|[^。]{1,60}（種類を決める行）|.{1,40} の範囲の宣言|.{1,40} についての条件)/.test(kind)
