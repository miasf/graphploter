// 欠測 \mathrm{NA}（計算エンジンの `core/src/missing.rs`・`core/tests/missing.rs`）: 記号 {NA} にする。NA と続けて打った文字は N·A のまま。
// 実行: node --experimental-strip-types src/lib/latexMissing.test.ts
import { latexToText } from './latex.ts'

let failures = 0
const squeeze = (t: string) => t.replace(/\s+/g, '')
function check(latex: string, want: string) {
  const got = squeeze(latexToText(latex))
  if (got === want) return
  failures++
  console.error(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
}

check(String.raw`L=[5,\mathrm{NA},7]`, 'L=[5,{NA},7]')
check(String.raw`L=[5,\text{NA},7]`, 'L=[5,{NA},7]')
check(String.raw`p=(2,\operatorname{NA})`, 'p=(2,{NA})')
check(String.raw`b_i=\begin{cases}i^2&i\text{ odd}\\\mathrm{NA}&i\text{ even}\end{cases}`, 'b_(i)=@cases(i^(2),mod(i,2)=1;{NA},mod(i,2)=0)')
// 続けて打った文字・ほかの名前は今までどおり
check(String.raw`NA`, 'NA')
check(String.raw`\mathrm{rad}`, '1')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexMissing.test.ts: すべて成功')
