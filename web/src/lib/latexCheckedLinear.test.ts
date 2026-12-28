// 検算の表 core/tests/data/checked_linear.tsv の行が、計算エンジンのテスト（core/tests/checked_linear.rs）の読む
// checked_linear.txt と同じに変換されることと、分子に関数を書いた微分 \frac{\partial S}{\partial u} が後ろの因子まで微分しないこと
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, want: string) => {
  check(`${latex}（新しい行）`, flat(latexToSetText(latex)), want)
  check(`${latex}（保存した行）`, flat(latexToText(latex)), want)
}

// 分子に関数があれば、その関数だけの微分
row(R`\frac{\partial S}{\partial u}\times\frac{\partial S}{\partial v}`, '(@diff(u) S) × @diff(v) S')
row(R`\frac{\partial f}{\partial x}y`, '(@diff(x) f) y')
row(R`\frac{df}{dx}\cdot x`, '(@diff(x) f) *x')
row(R`\frac{df}{dx}\frac{dg}{dx}`, '(@diff(x) f) @diff(x) g')
row(R`\frac{d^2r}{dt^2}\times a`, '(@diff(t,2) r) ×a')
row(R`\frac{dy}{dx}y=x`, '(@diff(x) y) y=x')
row(R`\frac{dy}{dx}(1+x^2)=1`, '(@diff(x) y) (1+x^(2))=1')
// 後ろに因子が無ければ、今までの文のまま
row(R`\frac{\partial f}{\partial x}+y`, '@diff(x) f +y')
row(R`\frac{dy}{dx}=xy`, '@diff(x) y =xy')
row(R`\frac{\partial f}{\partial x}dx`, '@diff(x) f dx')
// 分子が d だけなら、直後の項の全部
row(R`\frac{d}{dx}x\cdot x^2`, '@diff(x) x*x^(2)')

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('checked_linear.tsv').map((l) => l.split('\t'))
const converted = lines('checked_linear.txt')
check('行の数', table.length, converted.length)
for (const [k, r] of table.entries()) check(`${r[0]} 番 ${r[2]}`, r[2].split(';;').map((t) => flat(latexToSetText(t))).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexCheckedLinear.test.ts: ok（文 ${table.length} 個）`)
