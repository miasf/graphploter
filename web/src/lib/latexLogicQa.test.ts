// 検算 qa6（集合・論理・整数）で見つかった、読めなかった書き方: 合同でない ≢、最大・最小の下の 2 行の条件
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const R = String.raw
const check = (latex: string, want: string) => {
  for (const f of [latexToSetText, latexToText]) {
    let got: string
    try {
      got = f(latex).replace(/\s+/g, ' ').trim()
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    if (got === want) continue
    failures++
    console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}

check(R`32\not\equiv19\pmod{13}`, 'mod((32)-(19),13)≠0')
check(R`32\equiv19\pmod{13}`, 'mod((32)-(19),13)=0')
check(R`\forall x\in\mathbb Z\left(x^2\not\equiv2\pmod 3\right)`, '@forall(x∈ℤ) mod((x^(2))-(2),3)≠0')
check(R`\sum_{\substack{1\le i\le4\\i\not\equiv0\pmod2}}i`, '@sumset(i; 1<=i<=4,mod((i)-(0),2)≠0) i')
check(R`\min_{\substack{1\le i,j\le4\\i\mid j}}\frac ij`, '@min(i,j; 1<=i<=4,1<=j<=4,i∣j) ((i)/(j))')
check(R`\max_{\substack{1\le i\le4\\i\ne2}}i`, '@max(i; 1<=i<=4,i≠2) i')
check(R`\max_{\substack{1\le j,k\le3\\jk\text{ は偶数}}}(j+k)`, '@max(j,k; 1<=j<=3,1<=k<=3, mod (jk,2)=0) (j+k)')
check(R`\min_{1\le j,k\le3}jk`, '@min(j,k; 1<=j<=3,1<=k<=3) jk')
// 素数の言葉（関数の名前 isprime はそのまま）
check(R`\left|\{x\in\{1,2,3\}\mid x\text{ は素数}\}\right|`, 'abs( ⦃x∣(x∈⦃1,2,3⦄)∧(isprime (x)=1)⦄ )')
check(R`\{n\in\mathbb N\mid n\text{ is prime}\land n<9\}`, '⦃n∣(n∈ℕ)∧(isprime (n)=1∧n<9)⦄')
check(R`2\operatorname{isprime}(q)+1`, '2 isprime (q)+1')
// 1 行の条件は今までどおり
check(R`\max_{1\le i\le4,\ i\ne2}i`, '@max(i; 1<=i<=4,i≠2) i')
check(R`\sup_{\substack{x\in A\\x\ne1}}x`, latexToText(R`\sup_{x\in A,\ x\ne1}x`).replace(/\s+/g, ' ').trim())

if (failures > 0) throw new Error(`${failures} 個失敗`)
console.log('latexLogicQa: すべて成功')
