// 対称群の文字・三角形・u+iv・集合の個数の行を、条件として計算側に渡す（views/sightRows.ts。読む側は core/src/first_sight）
import { latexToText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'
import { isSightRow } from './views/sightRows.ts'

const R = String.raw
for (const [rows, want, values] of [
  [[R`\sigma,\tau\in S_3`, R`\sigma\tau=\tau\sigma`], '0'],
  [[R`\sigma,\tau\in S_n`, R`\sigma^2=e`, R`(\sigma\tau)^2=\sigma^2\tau^2`], '0,1'],
  [[R`\triangle ABC`, R`a^2=b^2+c^2-2bc\cos A`], '0'],
  [[R`\triangle ABC`, R`a^2=b^2+c^2-2bc\cos A`], '', ['a']],
  [[R`\triangle ABC`, R`y=x^2`], ''],
  [[R`f(z)=z^2`, R`f(x+iy)=u+iv`, R`\frac{\partial u}{\partial x}=\frac{\partial v}{\partial y}`], '1'],
  [[R`|A|=30`, R`|B|=25`, R`|A\cap B|=10`, R`|A\cup B|=45`], '0,1,2'],
  [[R`x+y=4`, R`x^3+y^3=52`], ''],
] as [string[], string, string[]?][]) {
  const texts = rows.map((r) => latexToText(r))
  const got = premiseRowsFor(texts, rows.length - 1, new Set(values ?? [])).join(',')
  if (got !== want) throw new Error(`${rows.join(' ; ')}（${texts.join(' ; ')}）: ${got} → ${want}`)
}
for (const [latex, want] of [[R`\sigma\in S_4`, true], [R`\triangle ABC`, true], [R`|A|=3`, true], [R`x\in S`, false], [R`|a|=3`, false], [R`x^2+y^2=1`, false]] as const) {
  if (isSightRow(latexToText(latex)) !== want) throw new Error(`${latex}: ${latexToText(latex)}`)
}
console.log('sightRows: ok')
