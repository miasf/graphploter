// 経路の積分・総和・総積の残りの書き方（pa1）: 入力欄の LaTeX を、計算エンジンの文に
import { latexToSetText, latexToText } from './latex.ts'

const wrong: string[] = []
let cases = 0
/** 保存した行・新しく打った行の、どちらの文も `want` */
const both = (latex: string, want: string) => {
  for (const [how, read] of [['保存した行', latexToText], ['打った行', latexToSetText]] as const) {
    cases++
    let got: string
    try {
      got = read(latex).trim().replace(/\s+/g, ' ')
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    if (got !== want) wrong.push(`${latex}（${how}）\n    ${got}\n    は ${want} のはず`)
  }
}

// 2 つの経路の上の |dz||dw|
const ARCS = '@intset((z),abs(z)=1; {absd_z})(@intset((w),abs(w)=2; {absd_w})(1))'
both(String.raw`\iint_{\lvert z\rvert=1,\lvert w\rvert=2}\lvert dz\rvert\lvert dw\rvert`, ARCS)
both(String.raw`\iint_{|z|=1,\ |w|=2}|dz|\,|dw|`, ARCS)
both(String.raw`\iint_{\lvert z\rvert=\lvert w\rvert=1}\lvert dz\rvert\lvert dw\rvert`, ARCS.replace('abs(w)=2', 'abs(w)=1'))
both(String.raw`\iint_{\lvert z\rvert=1,\lvert w\rvert=2}\frac{\lvert dz\rvert\lvert dw\rvert}{\lvert w\rvert}`, '@intset((z),abs(z)=1; {absd_z})(@intset((w),abs(w)=2; {absd_w})(((1)/(abs(w)))))')
both(String.raw`\iint_D\lvert dz\rvert\lvert dw\rvert`, '@intset(D; {absd_z},{absd_w})(1)')
both(String.raw`\iint_{\lvert z\rvert=1,\lvert w\rvert=2}\frac{dz\,dw}{zw}`, '@intset((z),abs(z)=1; {d_z})(@intset((w),abs(w)=2; {d_w})(((1)/(zw))))')
// 1 重を重ねた形は、前から同じ
both(String.raw`\oint_{\lvert z\rvert=1}\oint_{\lvert w\rvert=2}\lvert dw\rvert\lvert dz\rvert`, ARCS)

// 条件だけの添字
both(String.raw`\sum_{\substack{i<j\\i+j=6}}ij`, '@sumset((i,j); i<j,i+j=6) ij')
both(String.raw`\sum_{\substack{0\le i<j\\i+j=6}}ij`, '@sumset((i,j); 0<=i<j,i+j=6) ij')
both(String.raw`\sum_{\substack{i<j<k\\i+j+k=9}}ijk`, '@sumset((i,j,k); i<j<k,i+j+k=9) ijk')
// 等式の無い連鎖の端 n は、今までどおり外の文字
both(String.raw`\sum_{1\le i<j\le n}ij`, '@sumset(i; 1<=i<j<=n) ij')
both(String.raw`\sum_{\substack{1\le d\le12\\d\nmid12}}d`, '@sumset(d; 1<=d<=12,d∤12) d')
both(String.raw`5\nmid12`, '5∤12')
both(String.raw`5\not\mid12`, '5∤12')

// 方程式の根の上の和（上の端を書く前の \sum_{z=1} は、今までどおり誤り）
both(String.raw`\sum_{z=1}z`, '誤り: Σ の下に、n ∈ S や 1 ≤ n ≤ 10 のように添字を書いてください')
both(String.raw`\sum_{z^3=8}z`, '@sumset(z; z^(3)=8) z')
both(String.raw`\sum_{z^2+z+1=0}z^2`, '@sumset(z; z^(2)+z+1=0) z^(2)')
both(String.raw`\sum_{\zeta^5=1}\zeta^2`, '@sumset({zeta}; {zeta} ^(5)=1) {zeta} ^(2)')
both(String.raw`\sum_{\substack{z^4=1\\z\ne1}}z`, '@sumset(z; z^(4)=1,z≠1) z')

// 拡張した複素平面の上の写像
both(String.raw`T\colon\widehat{\mathbb C}\to\widehat{\mathbb C},\ T(z)=\frac1z`, 'T(z)=((1)/(z)) @sphere')
both(String.raw`T\colon\mathbb C\cup\{\infty\}\to\mathbb C\cup\{\infty\},\ T(z)=\frac1z`, 'T(z)=((1)/(z)) @sphere')
both(String.raw`T\colon\mathbb C\to\widehat{\mathbb C},\ z\mapsto\frac1z`, 'T(z)=((1)/(z)) @tosphere')
both(String.raw`T\colon\widehat{\mathbb C}\to\widehat{\mathbb C}`, 'T:ℂ∪⦃∞⦄→ℂ∪⦃∞⦄')
both(String.raw`T(z)=\frac1z`, 'T(z)=((1)/(z))')

// 太字にしない F · dS
const FLUX = '@intset((x,y),(x,y)∈S; {vec},{d_S})(F)'
both(String.raw`\iint_SF\cdot dS`, FLUX)
both(String.raw`\iint_SF\cdot n\,dS`, FLUX)
both(String.raw`\iint_SF\cdot d\mathbf S`, FLUX)
both(String.raw`\iint_Sx\,dS`, '@intset((x,y),(x,y)∈S; {d_S})(x)')

if (wrong.length > 0) throw new Error(`${wrong.length} 件違う:\n${wrong.join('\n')}`)
console.log(`latexPathSums: ${cases} 件`)
