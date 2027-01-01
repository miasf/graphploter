// 整数・素数・群・グラフの文に渡す条件の行（views/givenRows.ts）。計算エンジンの側は core/tests/number_algebra.rs
import { latexToText } from './latex.ts'
import { isSubgroupRow } from './views/givenRows.ts'
import { isPremiseRow, premiseRowsFor } from './views/premiseRows.ts'

const R = String.raw
for (const [rows, want, values] of [
  // 素数・整数
  [[R`p\in\mathbb P`, R`a^p\equiv a\pmod p`], '0'],
  [[R`p\text{ は素数}`, R`a^p\equiv a\pmod p`], '0'],
  [[R`p\text{ は奇素数}`, R`\left(\frac{-1}p\right)=(-1)^{\frac{p-1}2}`], '0'],
  [[R`p\in\mathbb P`, R`\gcd(a,p)=1`, R`a^{p-1}\equiv1\pmod p`], '0,1'],
  [[R`p\in\mathbb P`, R`p>2`, R`p\nmid a`, R`a^{p-1}\equiv1\pmod p`], '0,1,2'],
  [[R`p\in\mathbb P`, R`0<k<p`, R`\binom pk\equiv0\pmod p`], '0,1'],
  [[R`a\equiv b\pmod n`, R`a^2\equiv b^2\pmod n`], '0'],
  [[R`\gcd(a,n)=1`, R`a^{\varphi(n)}\equiv1\pmod n`], '0'],
  [[R`p\in\mathbb P`, R`q\in\mathbb P`, R`\varphi(p)=p-1`], '0'],
  [[R`p\in\mathbb P`, R`\varphi(p)=p-1`], '', ['p']],
  // 群
  [[R`a,b\in G`, R`(ab)^{-1}=b^{-1}a^{-1}`], '0'],
  [[R`a,b\in G`, R`ab=ba`, R`(ab)^n=a^nb^n`], '0,1'],
  [[R`G\text{ はアーベル群}`, R`a,b\in G`, R`(ab)^2=a^2b^2`], '0,1'],
  [[R`G=S_3`, R`a,b\in G`, R`ab=ba`], '1'],
  [[R`H\le G`, R`|H|\mid|G|`], '0'],
  [[R`H\le G`, R`[G:H]=2`, R`H\trianglelefteq G`], '0,1'],
  [[R`f\colon G\to K`, R`|G|=|\ker f||\operatorname{im}f|`], '0'],
  // 番号つきの項・数論の関数
  [[R`a_n=ar^{n-1}`, R`r\neq1`, R`\sum_{k=1}^na_k=\frac{a(1-r^n)}{1-r}`], '0,1'],
  [[R`a_{n+1}=pa_n+q`, R`\alpha=p\alpha+q`, R`a_{n+1}-\alpha=p(a_n-\alpha)`], '0,1'],
  [[R`\gcd(m,n)=1`, R`\varphi(mn)=\varphi(m)\varphi(n)`], '0'],
  [[R`n\text{ は奇数}`, R`n^2\equiv1\pmod8`], '0'],
  [[R`m,n\text{ は奇数}`, R`m+n\text{ は偶数}`], '0'],
  [[R`a\mid b`, R`b\mid a`, R`|a|=|b|`], '0,1'],
  [[R`n\in\mathbb N`, R`n^2+n+41\in\mathbb P`], '0'],
  [[R`p\in\mathbb P`, R`\mathbb Z/p\mathbb Z\text{ は体}`], '0'],
  [[R`a,b\in\mathbb F_p`, R`(a+b)^p=a^p+b^p`], '0'],
  [[R`a+b\sqrt2=0`, R`a,b\in\mathbb Q`, R`a=0\land b=0`], '0,1'],
  // 環・元の位数
  [[R`R\text{ は可換環}`, R`a,b\in R`, R`(a+b)^2=a^2+2ab+b^2`], '0,1'],
  [[R`R=\mathbb Z/6\mathbb Z`, R`a,b\in R`, R`(a+b)^2=a^2+2ab+b^2`], '1'],
  [[R`a\in G`, R`\operatorname{ord}(a)=6`, R`\operatorname{ord}(a^2)=3`], '0,1'],
  [[R`R\text{ は環}`, R`a,b\in R`], '0'],
  [[R`F_{n+1}F_{n-1}-F_n^2=(-1)^n`, R`m,n\text{ は奇数}`, R`m+n\text{ は偶数}`], '1'],
  // グラフ
  [[R`T\text{ は木}`, R`|E|=|V|-1`], '0'],
  // つながらない行・ほかの種類の行
  [[R`p\in\mathbb P`, R`y=x^2`], ''],
  [[R`p\in\mathbb P`, R`a+b=3`], ''],
  [[R`a>0`, R`y=ax`], ''],
  [[R`a\equiv2\pmod3`, R`y=ax`], ''],
] as [string[], string, string[]?][]) {
  const texts = rows.map((r) => latexToText(r))
  const got = premiseRowsFor(texts, rows.length - 1, new Set(values ?? [])).join(',')
  if (got !== want) throw new Error(`${rows.join(' ; ')}（${texts.join(' ; ')}）: ${got} → ${want}`)
}
for (const [latex, want] of [[R`p\in\mathbb P`, true], [R`a,b\in G`, true], [R`H\le G`, true], [R`G=S_3`, false], [R`x\in A`, true], [R`x^2+y^2=1`, false]] as const) {
  if (isPremiseRow(latexToText(latex)) !== want) throw new Error(`${latex}: ${latexToText(latex)}`)
}
for (const [latex, want] of [[R`H\le G`, true], [R`H\le K\le G`, true], [R`a\le b`, false], [R`x\le G`, false]] as const) {
  if (isSubgroupRow(latexToText(latex)) !== want) throw new Error(`部分群の行 ${latex}`)
}
console.log('givenRows: ok')
