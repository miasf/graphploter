// 言葉で書いた ∀・∃ の文（quantifierWords.ts）: 記号で書いた行と同じ式になること、ほかの文をそのまま残すこと
import { latexToSetText, paramConditions } from './latex.ts'
import { numberWords, quantifierWords, sharedConditions } from './quantifierWords.ts'

const R = String.raw
let failed = 0
const check = (name: string, got: string, want: string) => {
  if (got === want) return
  failed += 1
  console.error(`✗ ${name}\n  得た: ${got}\n  期待: ${want}`)
}
/** 言葉の行と記号の行が、同じ式になる */
const same = (words: string, symbols: string) => check(words, latexToSetText(words).replace(/\s+/g, ' '), latexToSetText(symbols).replace(/\s+/g, ' '))
/** 書き直さない */
const kept = (latex: string) => check(`そのまま: ${latex}`, quantifierWords(latex), latex)

same(R`\text{任意の }x\in\mathbb R\text{ に対して }x^2\ge0`, R`\forall x\in\mathbb R,\ x^2\ge0`)
same(R`任意のx\in\mathbb Rに対してx^2\ge0`, R`\forall x\in\mathbb R,\ x^2\ge0`)
same(R`\text{任意の実数 }x,y\text{ に対して }x^2+y^2\ge2xy`, R`\forall x,y\in\mathbb R,\ x^2+y^2\ge2xy`)
same(R`\text{ある有理数 }x\text{ が存在して }x^2=2`, R`\exists x\in\mathbb Q,\ x^2=2`)
same(R`\text{任意の素数 }p\text{ に対して }p\ge2`, R`\forall p\in\mathbb P,\ p\ge2`)
same(R`\exists x\in\mathbb R\text{ で }x^2=2`, R`\exists x\in\mathbb R,\ x^2=2`)
same(R`x^2=2\text{ を満たす }x\in\mathbb Q\text{ が存在する}`, R`\exists x\in\mathbb Q\ (x^2=2)`)
same(R`x^2=-1\text{ となる実数 }x\text{ は存在しない}`, R`\nexists x\in\mathbb R\ (x^2=-1)`)
same(R`\forall x\in\mathbb R\ \text{s.t.}\ x>1,\ x^2>1`, R`\forall x\in\mathbb R\ (x>1),\ x^2>1`)
same(R`x^2\ge0\text{ for all }x\in\mathbb R`, R`\forall x\in\mathbb R\ (x^2\ge0)`)
same(R`\text{for every real number }x,\ x^2\ge0`, R`\forall x\in\mathbb R,\ x^2\ge0`)
same(R`\text{there exists }x\in\mathbb R\text{ such that }x^2=2`, R`\exists x\in\mathbb R,\ x^2=2`)
same(R`\forall x\in\mathbb R\ (x>1\text{ ならば }x^2>x)`, R`\forall x\in\mathbb R\ (x>1\Rightarrow x^2>x)`)
same(R`x^2=1\text{ と }x=1\text{ は同値}`, R`x^2=1\iff x=1`)
// ∀ と ∃ の順は、書いたとおり（入れ替わると意味が変わる）
same(R`\text{任意の }x\in\mathbb R\text{ に対して、ある }y\in\mathbb R\text{ が存在して }y>x`, R`\forall x\in\mathbb R,\ \exists y\in\mathbb R,\ y>x`)
same(R`\text{ある }y\in\mathbb R\text{ が存在して、任意の }x\in\mathbb R\text{ に対して }y>x`, R`\exists y\in\mathbb R,\ \forall x\in\mathbb R,\ y>x`)
same(R`\text{任意の }\varepsilon>0\text{ に対して、ある }N\in\mathbb N\text{ が存在して、任意の }n\ge N\text{ に対して }\frac1n<\varepsilon`, R`\forall\varepsilon>0,\ \exists N\in\mathbb N,\ \forall n\ge N,\ \frac1n<\varepsilon`)

same(R`x\to0\text{ のとき }\frac{\sin x}x\to1`, R`\frac{\sin x}x\to1\ (x\to0)`)
same(R`x>1\text{ のとき }x^2>1`, R`x>1\Rightarrow x^2>1`)

// 数の性質の言葉
for (const [text, want] of [
  ['sqrt(2) は無理数', 'sqrt(2)∉ℚ'],
  ['((1)/(2)) は無理数である', '((1)/(2))∉ℚ'],
  ['sqrt(2) は有理数ではない', 'sqrt(2)∉ℚ'],
  ['12 は 4 の倍数', '4∣12'],
  ['3 は 10 の約数でない', '3∤10'],
  ['@forall(n∈ℤ) n(n+1) は 2 の倍数', '@forall(n∈ℤ) 2∣n(n+1)'],
  ['@forall(n∈ℤ) (n は 4 の倍数⇒n は 2 の倍数)', '@forall(n∈ℤ) (4∣n⇒2∣n)'],
  ['8 と 15 は互いに素', 'gcd(8,15)=1'],
  ['f は連続', 'f は連続'],
  ['数列 @fracpart(a_(n)) は有界', 'a_(n) は有界'],
  ['集合 A は開集合', 'A は開集合'],
  ['f は [0,1] で 単調増加', 'f は [0,1] で 単調増加'],
]) check(`数の言葉: ${text}`, numberWords(text!), want!)

// 条件の中で、範囲をまとめて書いた文字
for (const [text, want] of [
  ['@forall(x) @forall(y) x,y>0⇒xy>0', '@forall(x) @forall(y) x>0∧y>0⇒xy>0'],
  ['(m,n>=N⇒ abs(m-n)<1)', '(m>=N∧n>=N⇒ abs(m-n)<1)'],
  ['(x,y>0)⇒xy>0', '(x>0∧y>0)⇒xy>0'],
  ['@forall(x) @forall(y) 0<x,y<1⇒xy<1', '@forall(x) @forall(y) 0<x<1∧0<y<1⇒xy<1'],
  ['x,y>0', 'x,y>0'],
  ['f(x,y)>0⇒g(x,y)>0', 'f(x,y)>0⇒g(x,y)>0'],
  ['@forall(x,0,1) x>0⇒x^(2)>0', '@forall(x,0,1) x>0⇒x^(2)>0'],
  ['(x,y)∈A⇒x>0', '(x,y)∈A⇒x>0'],
]) check(`条件: ${text}`, sharedConditions(text!), want!)

for (const row of [
  R`f(x)=\begin{cases}1&x\text{ が有理数}\\0&\text{それ以外}\end{cases}`,
  R`\text{速さ }v=3`,
  R`f\text{ は単射}`,
  R`x\text{ は整数}`,
  R`\text{各点の速さ}`,
  R`\text{with}`,
  R`\{x\mid x>0\text{ かつ }x<3\}`,
  R`y=\sin x`,
]) kept(row)

// 文は、文字の範囲の行と読まない
check('範囲の行でない', JSON.stringify(paramConditions(R`\text{任意の }\varepsilon>0\text{ に対して、ある }\delta>0\text{ が存在して、}0<|x|<\delta\text{ ならば }|x^2|<\varepsilon`)), 'null')
check('範囲の行', String(paramConditions(R`\varepsilon>0`)?.length), '1')

// 記号の ∀ の範囲: 組の ≠、数列の番号
const sent = (latex: string, want: string) => check(latex, latexToSetText(latex), want)
sent(R`\forall(x,y)\ne(0,0)\ x^2+y^2>0`, '@forall((x,y)∈[-∞,∞]×[-∞,∞]∖⦃(0,0)⦄) x^(2)+y^(2)>0')
sent(R`\forall n\ (a_n>0)`, '@forall(n) a_(n)>0')
sent(R`\forall n\ (a_{n+1}>a_n)`, '@forall(n) a_(n+1)>a_(n)')
sent(R`\forall n\ (n^2\ge n)`, '@forall(n∈ℤ) n^(2)>=n')

if (failed) throw new Error(`quantifierWords: ${failed} 件が違います`)
console.log('quantifierWords: ok')
