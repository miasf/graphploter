// 成分の多い組の値は、間を … にして表示する（8192 成分の値で、数式の表示が例外になっていた）
import { MOST_PARTS, outerParts, shortened } from './longLatex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const row = (n: number, f: (k: number) => string = String) => Array.from({ length: n }, (_, k) => f(k + 1)).join(',')

check('成分', outerParts(raw`\left(\frac{1}{2},(3,4),\{5,6\},f(x,y)\right)`)?.parts, [raw`\frac{1}{2}`, '(3,4)', raw`\{5,6\}`, 'f(x,y)'])
check('組でない', [outerParts('(a,b)(c,d)'), outerParts('a+b'), outerParts(raw`\sqrt{2}`)], [null, null, null])
check('60 個までは全部', shortened(`(${row(MOST_PARTS, (k) => `x_{${k}}`)})`), null)
check('61 個', shortened(`(${row(61)})`), { latex: raw`(1,2,3,4,5,6,7,8,9,10,11,12,\ldots,60,61)`, count: 61 })
const long = shortened(raw`\left(${row(8192, () => raw`\frac{\sqrt{2}}{128}`)}\right)`)
check('8192 個', [long?.count, (long?.latex.length ?? 0) < 400, long?.latex.startsWith(raw`\left(\frac{\sqrt{2}}{128},`), long?.latex.endsWith(raw`,\frac{\sqrt{2}}{128}\right)`)], [8192, true, true, true])
check('長い和は、組ではない', shortened(row(100).replaceAll(',', '+')), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('longLatex: すべて成功')
