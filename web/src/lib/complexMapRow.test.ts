// 複素関数による写像（views/complexMapRow.ts）: 欄を出す行の見分け・ボタンの書き換え。
// 数の正しさは core/tests/view_complex_map.rs。実行: npm test -- complexMapRow
import { latexToText } from './latex.ts'
import type { PlotItem } from './types'
import { allowed, firstLook, isComplexMapRow, mapRowKind, MODE, NUMBERS, numberOf, putLook } from './views/complexMapRow.ts'

const R = String.raw

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
const kind = (latex: string) => mapRowKind(row(latex))

for (const latex of [
  R`f\left(z\right)=z^2`,
  R`f(z)=\bar z`,
  R`g_1(w)=w+\frac12\overline{w}`,
  R`h\left(\zeta\right)=e^{\zeta}`,
  R`z\mapsto z^2`,
]) check(kind(latex), 'function', latex)

for (const latex of [
  R`f\left(D\right)`,
  R`E=f(D)`,
  R`W_1=g_1\left(\Omega\right)`,
  R`f\left(\left\{z\in\mathbb{C}\mid\left|z\right|\le1\right\}\right)`,
  R`\left\{f\left(z\right)\mid z\in D\right\}`,
  R`\{z^2\mid z\in\mathbb C,\ |z|\le1\}`,
  R`\left\{w\in\mathbb{C}\mid\exists z\in D,\ f\left(z\right)=w\right\}`,
  R`\{w\mid\exists z\in D\ w=f(z)\}`,
]) check(kind(latex), 'image', latex)

// 写像でも像でもない行には出さない
for (const latex of [
  R`f(x)=x^2`,
  R`z=x^2-y^2`,
  R`P(A)`,
  R`E(X)`,
  R`D=\{z\in\mathbb C\mid|z|\le1\}`,
  R`\{z\in\mathbb C\mid z^4=1\}`,
  R`f(D)=D`,
  R`\operatorname{Area}(f(D))`,
  R`f(2)`,
  R`\{(x,x^2)\mid x\in\mathbb R\}`,
  R`\{w\mid\forall z\in D,\ |w-z|\le1\}`,
]) check(kind(latex), null, latex)
check(mapRowKind(row(R`f(z)=z^2`, { param: { name: 'f' } as unknown as PlotItem['param'] })), null, 'スライダーの行')

// ボタン: 初めの見せ方・前に選んだもの・閉じたときに覚えること
check(firstLook(row(R`f(z)=z^2`)), 'bend')
check(firstLook(row(R`f(D)`)), 'sheets')
check(firstLook(row(R`f(D)`, { view: { 'panel.cm': 'checker' } })), 'checker')
check(firstLook(row(R`f(D)`, { view: { 'panel.cm': 'bend' } })), 'sheets', '像の行に、円の像は無い')
check(putLook('checker', 'bend'), { cm: 'checker', 'panel.cm': 'checker' })
check(JSON.stringify(putLook(undefined, 'checker')), JSON.stringify({ cm: undefined, 'panel.cm': 'checker' }))
check(allowed('image', 'bend'), false)
check(allowed('function', 'sheets'), true)

// もう入れた行は、式を書き換えて読めなくなっても閉じられる
check(isComplexMapRow(row('x+1', { view: { [MODE]: 'bend' } })), true)
check(isComplexMapRow(row('x+1')), false)

// 数の欄: ⚙ の値、無ければ計算エンジンの使った既定
const scene = { feature: 'complex_map', knobs: [{ key: 'cmx', name: 'cmx', value: 1, slider: null }] } as unknown as PlotItem['scene']
check(numberOf(row(R`f(z)=z^2`, { scene }), 'cmx'), 1)
check(numberOf(row(R`f(z)=z^2`, { scene, view: { cmx: -2 } }), 'cmx'), -2)
check(numberOf(row(R`f(z)=z^2`), 'cmx'), null)
check(new Set(NUMBERS.map((n) => n.key)).size, NUMBERS.length)

// 角度の文字 θ を数で挟んだ範囲は、θ∈[0,2π] と同じ文
const tight = (latex: string) => latexToText(latex).replace(/ /g, '')
check(tight(R`\max_{0\le\theta\le2\pi}\left|\cos\theta\right|`), tight(R`\max_{\theta\in[0,2\pi]}\left|\cos\theta\right|`))
check(tight(R`\min_{0\le\theta\le2\pi}\left|\cos\theta\right|`).startsWith('@min(theta,0,2pi)'), true)
console.log('complexMapRow: OK')
