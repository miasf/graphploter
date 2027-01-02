// 記号の読み方を決める行を、その記号を使う下の行に渡す（読む側は core/src/meanings.rs）。どれも定義の行としては渡らない
//
// | 下の行 | 渡す行 |
// |---|---|
// | e^(2)=1/4・i+j=7・pi+1=5 | e=1/2・i=3・pi=4（定数と同じ字の数） |
// | a+a'=5・f(x^(∗))=4 | a'=3・x^(∗)=2（印の付いた別の名前） |
// | A∩A'=∅・1∈conj(A) | A'=⦃5,6⦄・conj(A)=U∖A |
// | f^(2)(3)=5 | f^(2)=f∘f・f^(2)(x)=f(f(x)) |
// | a∣bc⇒a∣c・[m,n]=mn | (a,b)=1・(m,n)=1 |
// | E[XY]=E[X]E[Y]・P(A∩B)=P(A)P(B) | X,Y は独立・A,B は排反 |
// | phi (ab)=phi (a)phi (b)・T(u+v)=T(u)+T(v) | {phi}:G→H は準同型・T:V→W は線型写像 |
// | abs(2A)=8abs(A)・(u,v)=conj((v,u)) | A は 3 次正方行列・V は内積空間 |

import { perText } from '../perText.ts'

const tight = perText((s) => s.replace(/\s+/g, ''))
const WORDS = /は(?:互いに)?(?:独立|排反|互いに素)|は(?:\d+次の?|n次の?)?正方行列|は(?:\S*?)(?:準同型|同型|線型写像|線形写像|線型変換|線形変換)|は(?:\S*?)(?:内積空間|ベクトル空間|線形空間|線型空間|ヒルベルト空間)|は位相空間|は距離(?:関数)?$/

type Mark = Readonly<{ uses: (row: string) => boolean }>
const has = (row: string, name: string) => new RegExp(String.raw`(?<![A-Za-z{@_])${name.replace(/[{}()^*∗]/g, '\\$&')}(?![A-Za-z}])`).test(row)

/** 読み方を決める行なら、その記号を使う行かを見分ける関数 */
const mark = perText((source): Mark | null => {
  const s = tight(source)
  if (source.includes('\n')) return null
  // 定数・関数と同じ字の数
  const constant = /^(e|i|pi|\{Gamma\})=(?!.*(?:lim|@sum|@int))[-\d.()/*^sqrt]+$/.exec(s)
  if (constant !== null) return { uses: (r) => has(r, constant[1] === '{Gamma}' ? 'gamma' : constant[1]) }
  // 印の付いた名前
  const marked = /^([A-Za-z]'|[A-Za-z]\^\(∗\)|conj\([A-Z]\))=(.+)$/.exec(s)
  if (marked !== null && !/[=<>'∂]|@|∗|conj/.test(marked[2]) && (/^[-\d.()/*,^sqrt]+$/.test(marked[2]) || /[⦃∖]/.test(marked[2]) || /^⟦[^⟦]*⟧$/.test(marked[2]))) return { uses: (r) => tight(r).includes(marked[1]) }
  // 合成の累乗
  const power = /^([a-zA-Z])\^\((?:2|n|n\+1)\)(?:\(x\))?=(.+)$/.exec(s)
  if (power !== null && (power[2].includes('∘') || power[2].includes(`${power[1]}(${power[1]}`))) return { uses: (r) => tight(r).includes(`${power[1]}^(`) }
  // 最大公約数・最小公倍数の条件
  const pair = /^[([]([a-z]),([a-z])[)\]]=(?:\d+|[a-z])$/.exec(s)
  if (pair !== null) return { uses: (r) => has(r, pair[1]) || has(r, pair[2]) }
  const word = WORDS.exec(s)
  if (word !== null) {
    const names = s.slice(0, word.index).split(':')[0].split(/[,、と]/).map((n) => n.replace(/確率変数|事象/g, '')).filter(Boolean)
    // 空間の行は、その元の宣言 u,v∈V を通して使う
    if (/空間/.test(s)) return { uses: () => true }
    return { uses: (r) => names.some((n) => has(r, n) || has(r, n.replace(/[{}]/g, ''))) }
  }
  return null
})

export const isMeaningPremise = (source: string): boolean => mark(source) !== null

/** 行 `at` に渡す、上の行の番号 */
export function meaningPremisesFor(rows: (string | null)[], at: number): number[] {
  const own = rows[at]
  if (own === null || own === undefined) return []
  const out: number[] = []
  for (let k = 0; k < at; k++) {
    const r = rows[k]
    if (r === null || r === own) continue
    if (mark(r)?.uses(own)) out.push(k)
  }
  return out
}
