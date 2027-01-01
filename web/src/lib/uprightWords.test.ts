// 立体の名前 \mathrm{rot} と、名前の真下の範囲 \underset{z=0}{\mathrm{Res}}（kc35）
import { latexToSetText, latexToText } from './latex.ts'
import { uprightWords } from './uprightWords.ts'

let bad = 0
function check(name: string, got: string, want: string) {
  if (got.replace(/\s+/g, '') === want.replace(/\s+/g, '')) return
  bad++
  console.error(`✗ ${name}\n  得た値: ${got}\n  正しい値: ${want}`)
}

// \mathrm と \operatorname で同じ文になる
for (const row of ['rot}\\boldsymbol{F}', 'div}(f\\boldsymbol{A})', 'grad}f', 'div}\\,\\mathrm{rot}\\boldsymbol{A}=0', 'ord}(\\sigma)', 'supp}f', 'diam}(A)', 'Res}(f,0)', 'deg}f', 'sup}A', 'Ker}f', 'Cov}(X,Y)']) {
  for (const to of [latexToText, latexToSetText]) check(`\\mathrm{${row}`, to(`\\mathrm{${row}`), to(`\\operatorname{${row}`))
}
check('回転', latexToSetText('\\mathrm{rot}\\boldsymbol{F}'), '@rot {vec_F}')
check('次元定理', latexToSetText('\\dim\\mathrm{Ker}f+\\dim\\mathrm{Im}f=5'), '@dim @ker f+ @dim Im f=5')
// 演算子でない立体は変えない
for (const row of ['\\int_0^1x\\,\\mathrm{d}x', '\\mathrm{P}(1,2)', '17\\ \\mathrm{div}\\ 5', 'x=3\\,\\mathrm{m}', '\\mathrm{e}^{x}', '\\mathrm{rank}A', '\\underset{H_0}{\\gtrless}']) check(`そのまま ${row}`, uprightWords(row), row)
// 名前の真下の範囲
for (const row of ['\\underset{z=0}{\\mathrm{Res}}\\frac{1}{z}', '\\underset{z=0}{\\operatorname{Res}}\\frac{1}{z}', '\\mathop{\\mathrm{Res}}\\limits_{z=0}\\frac{1}{z}', '\\mathop{\\mathrm{Res}}_{z=0}\\frac{1}{z}']) check(row, latexToSetText(row), latexToSetText('\\operatorname{Res}_{z=0}\\frac{1}{z}'))
check('\\underset の極限', latexToSetText('\\underset{x\\to 0}{\\lim}\\frac{\\sin x}{x}'), latexToSetText('\\lim_{x\\to 0}\\frac{\\sin x}{x}'))

if (bad) throw new Error(`${bad} 件失敗`)
console.log('uprightWords: 全部通過')
