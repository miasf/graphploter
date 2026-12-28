// 記号 * に演算を決めた行 a*b=… があるときだけ、シートの * をその演算と読む（文書 43）。\cdot はいつも掛け算
import { definesStar, latexToSetText, setRegions, setStarOperation } from './latex.ts'

const R = String.raw
let failures = 0
const same = (name: string, got: unknown, want: unknown) => {
  if (got === want) return
  failures++
  console.error(`${name}: ${got}（期待 ${want}）`)
}
const text = (latex: string) => latexToSetText(latex).replace(/\s+/g, '')

// 演算を決める行
for (const row of ['a*b=a-b', 'x*y=x+y+xy', R`a*b=\max(a,b)`, R`*:A\times A\to A`]) same(row, definesStar(['y=x', row]), true)
// 決めていない行: 等式・掛け算・1 つの文字だけ・\cdot
for (const row of ['x*y=1', 'a*b=c', 'a*b=a', 'a*a=a', 'y=a*b', R`a\cdot b=a-b`, R`(f*g)(x)`]) same(row, definesStar([row]), false)

const assoc = '(a*b)*c=a*(b*c)'
const before = text(assoc)
same('決めていないとき', before, '(a*b)*c=a*(b*c)')
setStarOperation(true)
same('決めたとき', text(assoc), '(a⊛b)⊛c=a⊛(b⊛c)')
same(R`\cdot は掛け算のまま`, text(R`y=a\cdot b`), 'y=a*b')
same('複素共役の印は演算でない', text('z^*').includes('⊛'), false)
same('双対の印は演算でない', text('z^{*}').includes('⊛'), false)
setStarOperation(false)
same('外すと元に戻る', text(assoc), before)

// 範囲の欄を書き換えたら、覚えた変換も新しい範囲で
const area = R`y=\iint_{D}1\,dA`
setRegions({ D: R`\left[0,1\right]\times\left[0,1\right]` })
const small = text(area)
setRegions({ D: R`\left[0,2\right]\times\left[0,3\right]` })
same('範囲を変えた後', text(area) !== small, true)
setRegions({})

// 量化の範囲の後に空白だけで続く、区間の包含
same('∃r>0 の後の区間', text(R`\exists r>0\ (x-r,x+r)\subseteq A`).startsWith('@exists(r∈(0,∞))'), true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexStar.test.ts: ok')
