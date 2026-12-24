// 合同式の連立・集合の直積・くり返しの合成が、画面から計算エンジンへ正しい文で届く（文書 33 の「微分の点での値・連立・行列の直し」）
import { LatexError, latexToSetText, latexToText } from './latex.ts'

let bad = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  bad++
  console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
}
const bare = (s: string) => s.replace(/\s+/g, '')
/** 新しく打った行と保存した行で、同じ文 */
const both = (latex: string, want: string) => {
  check(latex, bare(latexToSetText(latex)), want)
  check(`${latex}（保存した行）`, bare(latexToText(latex)), want)
}
const same = (a: string, b: string) => {
  check(`${a} と ${b}`, bare(latexToSetText(a)), bare(latexToSetText(b)))
  check(`${a} と ${b}（保存した行）`, bare(latexToText(a)), bare(latexToText(b)))
}

// 場合分けの括弧で並べた合同式（前の行まで左辺に入っていた）
const congruences = 'mod((x)-(1),4)=0,mod((x)-(2),5)=0'
both('x\\equiv1\\pmod4,\\ x\\equiv2\\pmod5', congruences)
both('\\begin{cases}x\\equiv1\\pmod4\\\\x\\equiv2\\pmod5\\end{cases}', congruences)
both('\\left\\{\\begin{aligned}x&\\equiv1\\pmod{4}\\\\x&\\equiv2\\pmod{5}\\end{aligned}\\right.', congruences)
both('\\begin{cases}x\\equiv1\\pmod4\\\\y=2\\end{cases}', 'mod((x)-(1),4)=0,y=2')
both('x\\equiv1\\pmod4', 'mod((x)-(1),4)=0')

// 集合の直積
same('\\prod_{i=1}^2\\left[0,1\\right]', '\\left[0,1\\right]\\times\\left[0,1\\right]')
same('\\prod_{i=1}^{2}[0,1)', '[0,1)\\times[0,1)')
same('\\prod_{k=1}^{3}\\left\\{0,1\\right\\}', '\\left\\{0,1\\right\\}\\times\\left\\{0,1\\right\\}\\times\\left\\{0,1\\right\\}')
same('\\prod_{i=1}^{2}\\left[0,i\\right]', '\\left[0,1\\right]\\times\\left[0,2\\right]')
same('A=\\prod_{i=2}^{3}\\left[0,1\\right]', 'A=\\left[0,1\\right]\\times\\left[0,1\\right]')
// 数の積は、今までどおり
both('\\prod_{i=1}^{3}i', '@prod(i,1,3)i')
both('\\prod_{i=1}^{3}\\left(i+1\\right)', '@prod(i,1,3)(i+1)')
both('\\prod_{i=1}^{3}\\left[i+1\\right]', '@prod(i,1,3)[i+1]')
for (const latex of ['\\prod_{i=1}^{n}\\left[0,1\\right]', '\\prod_{i=1}^{4}\\left[0,1\\right]']) {
  let error = ''
  try {
    latexToSetText(latex)
  } catch (e) {
    if (e instanceof LatexError) error = e.message
  }
  check(latex, error.includes('直積'), true)
}

both('f^{\\circ3}\\left(1\\right)', 'f^(∘3)(1)')
both('\\left(\\nabla f\\right)\\left(1,2\\right)', '(@gradf)(1,2)')

if (bad > 0) throw new Error(`${bad} 件が落ちた`)
console.log('latexTextbookPoints: 全部通過')
