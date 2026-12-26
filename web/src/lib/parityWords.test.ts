// 奇数・偶数の条件の言葉（parityWords.ts）。実行: npm test
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const text = (latex: string) => {
  try {
    return latexToText(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}

// ---- 奇数・偶数 ----
const odd = (v: string) => `mod(${v},2)=1`
const even = (v: string) => `mod(${v},2)=0`
for (const [latex, want] of [
  [raw`f(i)=\begin{cases}i\bmod7&i\text{ odd}\\0&i\text{ even}\end{cases}`, `f(i)=@cases(i%%7,${odd('i')};0,${even('i')})`],
  [raw`f(n)=\begin{cases}1&n\text{ is odd}\\0&n\text{ is even}\end{cases}`, `f(n)=@cases(1,${odd('n')};0,${even('n')})`],
  [raw`f(n)=\begin{cases}1&n\text{ は奇数}\\0&n\text{ は偶数}\end{cases}`, `f(n)=@cases(1,${odd('n')};0,${even('n')})`],
  [raw`f(n)=\begin{cases}1&n\text{ が奇数のとき}\\0&\text{otherwise}\end{cases}`, `f(n)=@cases(1,${odd('n')};0)`],
  [raw`f(k)=\begin{cases}1&k:\text{odd}\\0&k:\text{even}\end{cases}`, `f(k)=@cases(1,${odd('k')};0,${even('k')})`],
  [raw`f(k)=\begin{cases}1&\text{if }k\text{ is odd}\\0&\text{if }k\text{ is even}\end{cases}`, `f(k)=@cases(1,${odd('k')};0,${even('k')})`],
  [raw`f(k)=\begin{cases}1&\text{if k is odd}\\0&\text{k が偶数}\end{cases}`, `f(k)=@cases(1,${odd('k')};0,${even('k')})`],
  [raw`f(m,n)=\begin{cases}1&m+n\text{ odd}\\0&m+n\text{ even}\end{cases}`, `f(m,n)=@cases(1,${odd('m+n')};0,${even('m+n')})`],
  [raw`f(n)=\begin{cases}1&n>2,\ n\text{ odd}\\0&\text{otherwise}\end{cases}`, `f(n)=@cases(1,n>2,${odd('n')};0)`],
  [raw`\sum_{n\text{ odd}}\frac{1}{n^2}`, '@sumset(n;n>=1,mod(n,2)=1)((1)/(n^(2)))'],
  [raw`\sum_{k=1,\,k\text{ 奇数}}^{9}k`, '@sumset(k;1<=k<=9,mod(k,2)=1)k'],
] as const) check(latex, text(latex).replace(/@sumset\(n;\s*/, '@sumset(n;'), want)
// 直さない所: 何が奇数か決まらない・添字の言葉・ほかの言葉
for (const latex of [raw`f(n)=\begin{cases}1&n=3\text{ odd}\\0&n<0\end{cases}`, raw`a_{\text{odd}}`, raw`f(n)=\begin{cases}1&n\text{ prime}\\0&n<0\end{cases}`, raw`\text{odd}`]) check(`直さない ${latex}`, text(latex).includes('mod('), false)

if (failures > 0) {
  console.log(`${failures} 件の NG`)
  process.exit(1)
}
console.log('parityWords: OK')
