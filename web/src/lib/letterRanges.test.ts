// letterRanges.ts のテスト（文字の範囲だけの行を、使う行に渡す）。実行: npm test
import { declarationsFor, resolveDeclarations } from './declarations.ts'
import { latexToText } from './latex.ts'
import { rangedLetters, rangeLines } from './letterRanges.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw
const letters = (latex: string) => rangedLetters(latexToText(latex))

check('ε > 0', letters(r`\varepsilon>0`), ['{varepsilon}'])
check('a > 0', letters('a>0'), ['a'])
check('Re s > 1', letters(r`\Re s>1`), ['s'])
check('Re(s) > 1', letters(r`\operatorname{Re}(s)>1`), ['s'])
check('|q| < 1', letters(r`\left|q\right|<1`), ['q'])
check('0 < p ≤ 1/2', letters(r`0<p\le\frac{1}{2}`), ['p'])
check('a, b > 0', letters('a,b>0'), ['a', 'b'])
check('a > 0, b > 1', letters('a>0,b>1'), ['a', 'b'])
check('a ≠ 0', letters(r`a\ne0`), ['a'])
check('σ < √2π', letters(r`\sigma<\sqrt{2\pi}`), ['sigma'])
check('0 < a < b', letters('0<a<b'), ['a', 'b'])
check('Im τ > 0', letters(r`\Im\tau>0`), ['tau'])
check('a ∈ ℝ, a > 0', letters(r`a\in\mathbb{R},\ a>0`), ['a'])
{
  const rows = [r`p,q\in\mathbb H`, 'pq=qp', r`u\in\mathbb H,\ |u|=1`, 'uv=vu', 'ab=ba'].map(latexToText)
  check('四元数の宣言は、並べた文字・条件つきでも使う行に渡す', rangeLines(rows).map((l) => l.length), [0, 1, 0, 1, 0])
}
for (const no of ['x>0', 'r>1', r`\theta>0`, 'a=1', 'a+b>0', 'a^2>1', 'a+1<b', r`a\in\mathbb{R}`, r`a>0\Rightarrow b>0`, r`\sqrt{a^2}=a,\ a>0`, r`\left\{a\mid a>0\right\}`, 'f(x)>0', 'x+y<1', r`\forall a>0,\ a>0`]) check(`範囲の行でない ${no}`, letters(no), [])

const lines = (...rows: string[]) => rangeLines(rows.map(latexToText))
check('使う行にだけ渡す', lines('a>0', r`\sqrt{a^2}=a`, r`\sqrt{b^2}=b`, 'a<2', 'y=x'), [[], ['a>0', 'a<2'], [], [], []])
check('名前の中の字は使わない', lines('a>0', r`\tan 1>0`, r`\alpha=1`), [[], [], []])
check('U の大きさ', lines(r`U\in\mathbb{R}^{4\times2}`, r`U^\top U=I`), [['U^(T)U=I'], ['U∈ℝ^(4×2)']])
check('範囲の行が無ければ空', lines('y=x', 'z=x+y'), [[], []])

// 宣言の行と一緒に
const used = (...rows: string[]) => {
  const map = declarationsFor(rows.map((t, id) => ({ id, text: latexToText(t) })))
  return rows.map((_, id) => map.get(id) ?? [])
}
check('宣言と範囲', used(r`\left(z,w\right)\in\mathbb{C}^2`, 'a>0', 'zw=a'), [['(z,w)∈ℂ^(2)'], ['(z,w)∈ℂ^(2)'], ['(z,w)∈ℂ^(2)', 'a>0']])
check('範囲だけの行は、宣言として数えない', resolveDeclarations([{ id: 1, text: 'a>0' }]).bound.size, 0)

if (failures > 0) throw new Error(`letterRanges: ${failures} 個の失敗`)
console.log('letterRanges: ok')
