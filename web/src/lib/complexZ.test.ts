// latex.ts の complexZLatex のテスト（文書 6 の Z6: ⚙「z を複素数 x + iy として読む」）。実行: npm test
import { complexZLatex, integralDisplay, latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw
// joinToks は命令の後に空白を入れる（\frac {1}）。空白を除いて比べる
const n = (s: string | null) => (s === null ? null : s.replace(/ /g, ''))

// z を {\left(x+iy\right)} に置き換え、全体を z = \left(…\right) で包む（Z4 の下敷きと同じ形）
check('1/(1+z²)', n(complexZLatex(r`\frac{1}{1+z^2}`)), r`z=\left(\frac{1}{1+{\left(x+iy\right)}^2}\right)`)
check('√(z²−1)', n(complexZLatex(r`\sqrt{z^2-1}`)), r`z=\left(\sqrt{{\left(x+iy\right)}^2-1}\right)`)
// e^z の上付きが 1 字分にならない（波括弧で囲む）
check('e^z', n(complexZLatex(r`e^z`)), r`z=\left(e^{\left(x+iy\right)}\right)`)
check('積（括弧の並び）', n(complexZLatex(r`\left(z+1\right)\left(z-1\right)`)), r`z=\left(\left({\left(x+iy\right)}+1\right)\left({\left(x+iy\right)}-1\right)\right)`)
check('和はよい', n(complexZLatex(r`\sum_{n=0}^{10}z^n`)) !== null, true)
check('パラメータはそのまま', n(complexZLatex(r`\frac{1}{z-a}`)), r`z=\left(\frac{1}{{\left(x+iy\right)}-a}\right)`)
// 添字の付いた名前 z_1 は z ではない
check('z_1 は残す', n(complexZLatex(r`z_1+z`)), r`z=\left(z_1+{\left(x+iy\right)}\right)`)
check('空白は落とす', n(complexZLatex(r`z\,+\,1`)), r`z=\left({\left(x+iy\right)}+1\right)`)

// 効かない行（null）
check('z を使わない', n(complexZLatex(r`\sin x`)), null)
check('z だけの添字', n(complexZLatex(r`z_1^2`)), null)
check('3 変数の関数', n(complexZLatex(r`x^2+y^2+z^2`)), null)
check('x も使う', n(complexZLatex(r`z+x`)), null)
check('等式', n(complexZLatex(r`z=x^2`)), null)
check('定義', n(complexZLatex(r`f\left(z\right)=z^2`)), null)
check('不等式', n(complexZLatex(r`z<1`)), null)
check('組', n(complexZLatex(r`\left(z,1\right)`)), null)
check('リストの外の ,', n(complexZLatex(r`z,z^2`)), null)
check('積分', n(complexZLatex(r`\oint_{\left|z\right|=2}\frac{1}{z}\,dz`)), null)
check('写像', n(complexZLatex(r`z\mapsto z^2`)), null)
check('集合', n(complexZLatex(r`\left\{z\mid z>0\right\}`)), null)
check('空', complexZLatex(''), null)
check('書いている途中', n(complexZLatex(r`\frac{1}{`)), null)

// 書き換えた式は計算エンジン用の式に直せる
check('変換できる', latexToText(complexZLatex(r`\frac{1}{1+z^2}`)!), 'z=(((1)/(1+((x+iy))^(2))))')

// Z4 の下敷き（同じ置き換えを使う）は今までどおり
const v = integralDisplay(r`\oint_{\left|z\right|=2}\frac{1}{1+z^2}\,dz`)
check('Z4 の下敷き', n(v && 'latex' in v ? v.latex : null), r`z=\left(\frac{1}{1+{\left(x+iy\right)}^2}\right)`)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('complexZ: すべて成功')
