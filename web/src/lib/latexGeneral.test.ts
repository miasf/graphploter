// 一般の定義の引数（文書 29）: 名前の無い関数・関係だけの引数が、計算エンジンの文になる
import { latexToText } from './latex.ts'

const cases: [string, string][] = [
  [String.raw`T(x\mapsto x+1,3)`, 'T(x↦x+1,3)'],
  [String.raw`T\left((x,y)\mapsto xy,1\right)`, 'T((x,y)↦xy,1)'],
  [String.raw`E(\le,2)`, 'E(<=,2)'],
  [String.raw`E\left(2,\ge\right)`, 'E(2,>=)'],
  // 後ろの括弧の範囲は、今までどおり
  [String.raw`y=x^2(0\le x\le2)`, 'y=x^(2),0<=x<=2'],
]
const bad = cases.map(([tex, want]) => [tex, latexToText(tex).replace(/\s+/g, ''), want]).filter(([, got, want]) => got !== want)
if (bad.length > 0) throw new Error(bad.map((b) => b.join(' → ')).join('\n'))
let failed = ''
try {
  latexToText(String.raw`1+x\mapsto 2`)
} catch (e) {
  failed = (e as Error).message
}
if (failed === '') throw new Error('括弧の外の \\mapsto が通った')
console.log(`一般の定義の引数 ${cases.length + 1} 件`)
