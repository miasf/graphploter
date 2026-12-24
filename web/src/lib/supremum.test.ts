// ⚙「上限の証拠」（文書 33 の TS1）の画面の側: 行の見分け・サンプル
import { supremumKind } from './views/supremumRow.ts'
import { hasFeature } from './views/features.ts'
import { neighborhoodKind } from './views/neighborhoodRow.ts'
import { SAMPLES } from './samples/views/supremum.ts'
import { latexToText } from './latex.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const R = String.raw
const row = (latex: string) => ({ latex, kind: '', scene: undefined, error: null, param: undefined }) as unknown as Parameters<typeof hasFeature>[0]

for (const [latex, want] of [
  [R`\sup S`, 'up'],
  [R`\sup\left(S\right)`, 'up'],
  [R`b=\sup S`, 'up'],
  [R`b_1=\sup A_1`, 'up'],
  [R`\beta=\max S`, 'up'],
  [R`\inf\left\{x\mid x^2<2\right\}`, 'down'],
  [R`m=\min\left\{x\mid x\ge0\right\}`, 'down'],
  [R`\sup\left(S\cup T\right)`, 'up'],
  [R`\max\left\{1,3,2\right\}`, 'up'],
  [R`\min\left\{b\mid\forall s\in S,\ s\le b\right\}`, null],
  [R`\sup_{x\in\left[0,1\right]}x^2`, 'up'],
  [R`\inf_{n\in\mathbb{N}}\frac{1}{n}`, 'down'],
  [R`\left(\forall s\in S,\ s\le b\right)\land\left(\forall\varepsilon>0,\ \exists s\in S,\ s>b-\varepsilon\right)`, 'statement'],
  [R`\forall\varepsilon>0\ \exists s\in S\ b-\varepsilon<s`, 'statement'],
  [R`\forall d>0,\ \exists s\in S,\ s+d>b`, 'statement'],
  // 出さない行
  [R`y=\sup S`, null],
  [R`\sup S+1`, null],
  [R`\sup S=1`, null],
  [R`\max\left(x,y\right)`, null],
  [R`z=\max\left(a,b\right)`, null],
  [R`f\left(x\right)=\sup S`, null],
  [R`\forall\varepsilon>0,\ \exists\delta>0,\ \forall x,\ \left|x\right|<\delta\Rightarrow x^2<\varepsilon`, null],
  [R`\forall\varepsilon>0,\ \exists n\in\mathbb{N},\ \left|a_n-L\right|<\varepsilon`, null],
  [R`\supset`, null],
  [R`S\subset T`, null],
] as const) {
  // 上界の中の最小は、∀ が集合の中にある
  const expected = latex.startsWith(R`\min\left\{b\mid\forall`) ? 'down' : want
  check(supremumKind(row(latex)), expected, latex)
  check(hasFeature(row(latex), 'supremum'), expected !== null, latex)
}
check(supremumKind({ ...row('b=1'), param: { name: 'b' } } as never), null, 'スライダー')
// ε と δ の ⚙ とは重ならない
check([R`\sup S`, R`\sup_{x\in\left[0,1\right]}x^2`].map((l) => neighborhoodKind(row(l) as never)), [null, null], 'ε と δ')

// 集合を直に書いた形
for (const [latex, want] of [
  [R`\sup\left[0,1\right)`, '@supof([0,1))'],
  [R`b=\inf\left(0,1\right]`, 'b= @infof((0,1])'],
  [R`\sup\left(0,1\right)`, '@supof((0,1))'],
  [R`\sup\mathbb{Z}`, '@supof(ℤ)'],
  [R`\min\operatorname{ub}\left(S\right)`, '@minof(@ub(S))'],
  [R`\min\left(\operatorname{ub}\left(S\right)\right)`, '@minof(@ub(S))'],
  [R`\max\operatorname{lb}\left(S\right)`, '@maxof(@lb(S))'],
  // 前と同じ
  [R`\sup\left(S\cup T\right)`, '@supof(S∪T)'],
  [R`\max\left(a,b\right)`, 'max (a,b)'],
  [R`\sup S+1`, '@supof(S) +1'],
] as const) check(latexToText(latex).trim(), want, latex)

// サンプル: 動かせるスライダーがあり、⚙ が入っている。定義だけの行を並べたものがある
const all = Object.values(SAMPLES).flat()
check(all.length, 3, 'サンプルの数')
for (const s of all) {
  check(s.items.some((i) => i.param) && s.items.some((i) => i.options?.view?.supev === true), true, s.label)
  for (const i of s.items) {
    if (i.param) check(/^[wxyztr]$/.test(i.param), false, i.param)
    else latexToText(i.latex)
    if (i.options?.view?.supev) check(supremumKind(row(i.latex)) !== null, true, i.latex)
  }
}
check(all.some((s) => s.items.some((i) => i.latex === R`\sup S`) && s.items.some((i) => i.latex.includes(R`\forall\varepsilon`))), true, '命令と定義の対')

console.log('supremum ok')
