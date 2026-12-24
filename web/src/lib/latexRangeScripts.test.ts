// 範囲を下付きだけに書いた積分・和（2026-12-24 の利用者の頼み）。上の枠が空のままでも、下付きだけの形と同じ文になる
import { latexToSetText, latexToText } from './latex.ts'

let bad = 0
const read = (f: (s: string) => string, s: string) => {
  try {
    return f(s)
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
function same(a: string, b: string) {
  for (const f of [latexToSetText, latexToText]) {
    const [x, y] = [read(f, a), read(f, b)]
    if (x !== y || y.startsWith('誤り')) {
      bad++
      console.error(`${a}\n  ${x}\n${b}\n  ${y}`)
    }
  }
}
function fails(a: string, word: string) {
  const x = read(latexToSetText, a)
  if (!x.startsWith('誤り') || !x.includes(word)) {
    bad++
    console.error(`${a} → ${x}（期待: ${word}）`)
  }
}

// 空の上の枠（キーで入れて、下だけ書いた形）
for (const [head, body] of [
  ['\\int_{\\left[0,1\\right]}', 'x^2\\,dx'],
  ['\\int_{\\left(0,\\infty\\right)}', 'e^{-x}\\,dx'],
  ['\\int_{0\\le x\\le1}', 'x^2\\,dx'],
  ['\\int_{x\\in\\left[0,1\\right]}', 'x^2\\,dx'],
  ['\\int_{\\mathbb R}', 'e^{-x^2}\\,dx'],
  ['\\int_{\\left[0,1\\right]\\cup\\left[2,3\\right]}', 'x\\,dx'],
  ['\\int_{A}', 'x\\,dx\\,dy'],
  ['\\iint_{D}', 'xy\\,dA'],
  ['\\iint_{x^2+y^2\\le4}', 'x^2\\,dx\\,dy'],
  ['\\iiint_{V}', 'z\\,dV'],
  ['\\int_{C_1}', 'x\\,ds'],
  ['\\int_{\\partial D}', 'x\\,dy'],
  ['\\oint_{\\left|z\\right|=2}', '\\frac{1}{z}\\,dz'],
  ['\\sum_{k\\in A}', 'k^2'],
  ['\\sum_{2\\le k\\le6}', 'k^2'],
  ['\\prod_{p\\in A}', 'p'],
  ['\\bigcup_{t\\in\\left[0,1\\right]}', '\\left[t,2\\right]'],
]) {
  for (const top of ['^{}', '^{\\placeholder{}}', '^{ }']) same(`${head}${top}${body}`, `${head}${body}`)
}
// 入れ子の内側だけ・外側だけ
same('\\int_{0}^{1}\\int_{y\\in\\left[0,x\\right]}^{}xy\\,dy\\,dx', '\\int_{0}^{1}\\int_{y\\in\\left[0,x\\right]}xy\\,dy\\,dx')
same('\\int_{0}^{1}\\sum_{k\\in\\left\\{1,2\\right\\}}^{}x^k\\,dx', '\\int_{0}^{1}\\sum_{k\\in\\left\\{1,2\\right\\}}x^k\\,dx')
// 変数の名前つきの端
same('\\int_{x=0}^{1}x^2\\,dx', '\\int_{0}^{1}x^2\\,dx')
same('\\int_{x=0}^{x=1}x^2\\,dx', '\\int_{0}^{1}x^2\\,dx')
same('\\int_{\\theta=0}^{2\\pi}\\cos\\theta\\,d\\theta', '\\int_{0}^{2\\pi}\\cos\\theta\\,d\\theta')
same('\\int_{y=0}^{1}\\int_{x=0}^{y}xy\\,dx\\,dy', '\\int_{0}^{1}\\int_{0}^{y}xy\\,dx\\,dy')
// 2 行の条件
same('\\iint_{\\substack{0\\le x\\le1\\\\0\\le y\\le x}}xy\\,dx\\,dy', '\\iint_{0\\le x\\le1,0\\le y\\le x}xy\\,dx\\,dy')
// 上の端の書き忘れは、下だけで決まると読まない
fails('\\int_{0}^{}x^2\\,dx', '上の端')
fails('\\int_{a}^{\\placeholder{}}x^2\\,dx', '上の端')
fails('\\int_{x=0}^{}x^2\\,dx', '上の端')
fails('\\int_{}^{}x^2\\,dx', '範囲を書いて')
fails('\\sum_{n=1}^{}n', '終わりの値')
fails('\\bigcup_{n=1}^{}\\left[0,n\\right]', '範囲')
fails('\\int_{t=0}^{1}x^2\\,dx', 'そろえて')

if (bad > 0) throw new Error(`${bad} 件が落ちた`)
console.log('latexRangeScripts: 全部通過')
