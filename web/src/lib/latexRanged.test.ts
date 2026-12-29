// 不等式で書いた範囲の読み（文書 33 の TS2）: 内包の縦棒の左 {δ>0 ∣ …}、名前を並べた ∀x,y (…)、区切りの無い ∀n≥N |…|<ε
import { latexToSetText, latexToText } from './latex.ts'

const R = String.raw
let failures = 0

function check(latex: string, want: string) {
  // 新しく打った行の文と、保存した行の文
  for (const [name, read] of [['set', latexToSetText], ['text', latexToText]] as const) {
    let got: string
    try {
      got = read(latex).replace(/\s+/g, '')
    } catch (e) {
      got = `誤り ${(e as Error).message}`
    }
    if (got === want.replace(/\s+/g, '')) continue
    failures++
    console.log(`NG ${name} ${latex}\n   今: ${got}\n   正: ${want}`)
  }
}

check(R`\left\{\delta>0\mid2\delta<1\right\}`, '⦃{delta}∣({delta}>0)∧(2{delta}<1)⦄')
check(R`\left\{d>0\mid d^2<2\right\}`, '⦃d∣(d>0)∧(d^(2)<2)⦄')
check(R`\left\{0<d\le1\mid d^2<2\right\}`, '⦃d∣(0<d<=1)∧(d^(2)<2)⦄')
check(R`\left\{0<d\mid d^2<2\right\}`, '⦃d∣(0<d)∧(d^(2)<2)⦄')
check(R`\left\{h\ne0\mid h^2<1\right\}`, '⦃h∣(h≠0)∧(h^(2)<1)⦄')
// 番号の文字は整数（∀n≥3 と同じ決まり）
check(R`\left\{n\ge3\mid n^2<50\right\}`, '⦃n∣(n∈ℤ)∧(n>=3)∧(n^(2)<50)⦄')
check(R`\left\{1\le k\le9\mid k^2<50\right\}`, '⦃k∣(k∈ℤ)∧(1<=k<=9)∧(k^(2)<50)⦄')
// 両側が名前なら、条件に出るほう
check(R`\left\{a<x\mid x^2<9\right\}`, '⦃x∣(a<x)∧(x^(2)<9)⦄')
check(R`\left\{x<a\mid x^2<9\right\}`, '⦃x∣(x<a)∧(x^(2)<9)⦄')
check(R`\left\{\delta_1>0\mid\delta_1<2\right\}`, '⦃{delta}_1∣({delta}_1>0)∧({delta}_1<2)⦄')
check(R`A=\left\{d>0\mid\forall x\,\left(\left|x\right|<d\Rightarrow x<1\right)\right\}`, 'A=⦃d∣(d>0)∧(@forall(x)abs(x)<d⇒x<1)⦄')
// 今までの形はそのまま
check(R`\left\{x\mid x>0\right\}`, '⦃x∣x>0⦄')
check(R`\left\{x\in\mathbb{R}\mid x>0\right\}`, '⦃x∣(x∈ℝ)∧(x>0)⦄')
check(R`\left\{x^2\mid x>0\right\}`, '⦃x^(2)∣x>0⦄')
check(R`\left\{\left(x,y\right)\mid x>y\right\}`, '⦃(x,y)∣x>y⦄')

// 名前の並びの後ろの括弧が文なら、最後の名前も変数
check(R`\forall x,y\ \left(x^2+y^2\le1\Rightarrow x+y\le1\right)`, '@forall(x)@forall(y)x^(2)+y^(2)<=1⇒x+y<=1')
// 広い空白の前の、並びの最後の名前も変数（b·a ではない）。行の終わりの (∀…) は、前に書いたのと同じ
check(R`\forall a,b\ a+b=b+a`, '@forall(a)@forall(b)a+b=b+a')
check(R`\exists i,j,k\quad T_{ijk}=6`, '@exists(i∈ℤ)@exists(j∈ℤ)@exists(k∈ℤ)T_(ijk)=6')
check(R`T_{ijk}=T_{jik}\quad\left(\forall i,j,k\right)`, '@forall(i∈ℤ)@forall(j∈ℤ)@forall(k∈ℤ)T_(ijk)=T_(jik)')
check(R`\exists y,\ x=y^2`, '@exists(y)x=y^(2)')
check(R`\exists a,b\left(a+b=1\land ab=\frac14\right)`, '@exists(a)@exists(b)a+b=1∧ab=((1)/(4))')
// 積の括弧は本文
check(R`\exists y,x\left(y+1\right)=1`, '@exists(y)x(y+1)=1')

// 区切り無しで続く絶対値の文
// 比例の定数は実数、番号として使う文字は整数
check(R`\exists k>0,\ x=ky`, '@exists(k∈(0,∞))x=ky')
check(R`\exists k>0,\ x=2^k`, '@exists(k∈ℤ∩(0,∞))x=2^(k)')
check(R`\exists m>0,\ a_m=0`, '@exists(m∈ℤ∩(0,∞))a_(m)=0')
check(R`\exists k>0,\ f\left(k\right)=0`, '@exists(k∈ℤ∩(0,∞))f(k)=0')
check(R`\exists n>0,\ x=ny`, '@exists(n∈ℤ∩(0,∞))x=ny')
check(R`\forall k>0,\ x<ky`, '@forall(k∈ℤ∩(0,∞))x<ky')
check(R`\exists N\ \forall n\ge N\ \left|\frac{1}{n}\right|<\varepsilon`, '@exists(N∈ℤ)@forall(n∈ℤ∩[N,∞))abs(((1)/(n)))<{varepsilon}')
check(R`\forall n>N\left|a_n-L\right|<\varepsilon`, '@forall(n∈ℤ∩(N,∞))abs(a_(n)-L)<{varepsilon}')
check(R`\forall x>1\ x^2>1`, '@forall(x∈(1,∞))x^(2)>1')
// 端の中の絶対値はそのまま
check(R`\forall x>\left|a\right|,\ x>0`, '@forall(x∈(abs(a),∞))x>0')
check(R`\forall x>2\left|a\right|\ \left(x>0\right)`, '@forall(x∈(2abs(a),∞))x>0')

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexRanged.test.ts: ok')
