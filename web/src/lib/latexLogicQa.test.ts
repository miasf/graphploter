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
// 範囲のすぐ後に、区切り無しで書いた合同式（範囲の一部と読まない）
check(R`\forall x,y\in\mathbb Z\ x^2+y^2\not\equiv3\pmod4`, '@forall(x∈ℤ) @forall(y∈ℤ) mod(( x^(2)+y^(2))-(3),4)≠0')
check(R`\exists x\in\{0,1\}\ x\equiv1\pmod4`, '@exists(x∈⦃0,1⦄) mod(( x)-(1),4)=0')
check(R`\exists x,y\in\{0,1,2\}\ x^2+y^2\equiv1\pmod4`, '@exists(x∈⦃0,1,2⦄) @exists(y∈⦃0,1,2⦄) mod(( x^(2)+y^(2))-(1),4)=0')
check(R`\forall n\ge1\ n^3\equiv n\pmod6`, '@forall(n∈ℤ∩[1,∞)) mod(( n^(3))-(n),6)=0')
check(R`\forall n\ n^3\equiv n\pmod6`, '@forall(n∈ℤ) mod(( n^(3))-(n),6)=0')
// 個数つきの波括弧（項がどれも同じ並び）と、かっこの式の高階の導関数
check(R`\underbrace{1+1+\cdots+1}_{n}=n`, '((n)*(1))=n')
check(R`\underbrace{a\cdot a\cdots a}_{n\text{ 個}}=a^n`, '((a)^(n))=a^(n)')
check(R`\underbrace{99\cdots9}_{3}=999`, '(9*(10^(3)-1)/9)=999')
check(R`\underbrace{1+2+\cdots+n}_{n}=3`, '(1+2+…+n)=3')
check(R`(e^{2x})^{(3)}=8e^{2x}`, "(e^(2x))'''=8e^(2x)")
check(R`\left(\sin x\right)^{(n)}=0`, '@diff(x,n) ( sin x)=0')
check(R`(A+B)^{(2)}`, '(A+B)^((2))')
check(R`\sum_{\substack{1\le i\le4\\i\not\equiv0\pmod2}}i`, '@sumset(i; 1<=i<=4,mod((i)-(0),2)≠0) i')
check(R`\min_{\substack{1\le i,j\le4\\i\mid j}}\frac ij`, '@min(i,j; 1<=i<=4,1<=j<=4,i∣j) ((i)/(j))')
check(R`\max_{\substack{1\le i\le4\\i\ne2}}i`, '@max(i; 1<=i<=4,i≠2) i')
check(R`\max_{\substack{1\le j,k\le3\\jk\text{ は偶数}}}(j+k)`, '@max(j,k; 1<=j<=3,1<=k<=3, mod (jk,2)=0) (j+k)')
check(R`\min_{1\le j,k\le3}jk`, '@min(j,k; 1<=j<=3,1<=k<=3) jk')
// 素数の言葉（関数の名前 isprime はそのまま）
check(R`\left|\{x\in\{1,2,3\}\mid x\text{ は素数}\}\right|`, 'abs( ⦃x∣(x∈⦃1,2,3⦄)∧(isprime (x)=1)⦄ )')
check(R`\{n\in\mathbb N\mid n\text{ is prime}\land n<9\}`, '⦃n∣(n∈ℕ)∧(isprime (n)=1∧n<9)⦄')
check(R`2\operatorname{isprime}(q)+1`, '2 isprime (q)+1')
// その行の束縛された文字の積 mu・pi は、μ・π でない。どちらの文字も束縛されていなければ、打ちかけの名前のまま
check(R`\int_0^vmu\,du`, '@int(u,0,v)(m u)')
check(R`\int_0^1\sin mu\,\mathrm{d}u`, '@int(u,0,1)(sin m u)')
check(R`\sum_{i=1}^3pi`, '@sum(i,1,3) p i')
check(R`\int_0^{2pi}\sin x\,dx`, '@int(x,0,2pi)(sin x)')
check(R`\int_0^1\mu u\,du`, '@int(u,0,1)(mu u)')
// 中身の無い波括弧は空集合。ℝ_+ は ℝ⁺ と同じ
check(R`\varnothing=\{\}`, '∅=∅')
check(R`A=\left\{\,\right\}`, 'A=∅')
check(R`\forall x\in\mathbb R_+\ x>0`, '@forall(x∈(0,∞)) x>0')
check(R`\mathbb Z_{+}=\mathbb N`, '(ℤ∩(0,∞))=ℕ')
// 1 行の条件は今までどおり
check(R`\max_{1\le i\le4,\ i\ne2}i`, '@max(i; 1<=i<=4,i≠2) i')
check(R`\sup_{\substack{x\in A\\x\ne1}}x`, latexToText(R`\sup_{x\in A,\ x\ne1}x`).replace(/\s+/g, ' ').trim())

if (failures > 0) throw new Error(`${failures} 個失敗`)
console.log('latexLogicQa: すべて成功')
