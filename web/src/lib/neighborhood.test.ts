// ⚙「ε と δ」（文書 30 の DF3）の画面の側: 行の見分け・ε の棒の目盛り・サンプル
import { epsOf, slideOf, neighborhoodKind, RANGE_ENDS, EPS_MIN, EPS_MAX } from './views/neighborhoodRow.ts'
import { hasFeature } from './views/features.ts'
import { SAMPLES } from './samples/views/neighborhood.ts'
import { latexToText } from './latex.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const R = String.raw
const row = (latex: string, kind = '') => ({ latex, kind, scene: undefined, error: null, param: undefined }) as unknown as Parameters<typeof neighborhoodKind>[0]

// 行の見分け
for (const [latex, kind, want] of [
  [R`\lim_{x\to2}x^2`, '', 'limit'],
  [R`\lim_{x\to0^+}\sqrt{x}`, '', 'limit'],
  [R`\lim_{x\to-\infty}e^x`, '', 'limit'],
  [R`\lim_{h\to0}\frac{\sin h}{h}`, '', 'limit'],
  [R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y}{x^2+y^2}`, '', 'limit'],
  [R`\lim_{n\to\infty}\frac{1}{n}`, '', 'sequence'],
  [R`a_n=\frac{1}{n}`, 'a の定義（数列の点）', 'sequence'],
  [R`a_n\to2`, '', 'sequence'],
  [R`x^n\to0`, '', 'family'],
  [R`f_n\left(x\right)\to0`, '', 'family'],
  [R`f_n\rightrightarrows f`, '', 'family'],
  [R`y=x^2`, 'y = f(x)', 'curve'],
  [R`f\left(x\right)=x^2`, 'f の定義（y = f(x)）', 'curve'],
  [R`z=x^2+y^2`, 'z = f(x, y)', 'surface'],
  // 出さない行
  [R`\lim_{\left|\Delta\right|\to0}R\left(f,\Delta\right)`, '', null],
  [R`\lim_{x^2+y^2\to0}\frac{xy}{x^2+y^2}`, '', null],
  [R`f:A\to B`, '', null],
  [R`x\mapsto x^2`, '', null],
  [R`x^2+y^2=1`, '陰関数の曲線', null],
  [R`\left(1,2\right)`, '点', null],
] as const) check(neighborhoodKind(row(latex, kind)), want, latex)
check(neighborhoodKind({ ...row('a=2'), param: { name: 'a' } as never }), null, 'スライダー')

// ⚙ を入れる前（ほかの機能の絵・絵の無い行）も後も出る
const item = (latex: string, feature?: string) => ({ ...row(latex, 'y = f(x)'), scene: feature ? { feature } : undefined }) as unknown as Parameters<typeof hasFeature>[0]
check([undefined, 'neighborhood', 'signal'].map((f) => hasFeature(item('y=x^2', f), 'neighborhood')), [true, true, true], '出す行')
check(hasFeature(item(R`\left(1,2\right)`), 'neighborhood'), true, '種類の文で決まる')

// 棒の目盛り: 端・真ん中・行って戻る
check([epsOf(0), epsOf(1), epsOf(0.5)], [EPS_MIN, EPS_MAX, 0.1], '目盛り')
for (const e of [0.001, 0.02, 0.5, 3, 10]) check(epsOf(slideOf(e)), e, `ε = ${e}`)
check([slideOf(0), slideOf(-1), slideOf(1e9)], [0, 0, 1], '範囲の外')
check(new Set(RANGE_ENDS.map((r) => r[0])).size, 9, '区間の形')

// サンプル: 2 つ以上の欄に、合わせて 3 つ。どれも動かせるスライダーがあり、⚙ が入っている
const all = Object.values(SAMPLES).flat()
check([Object.keys(SAMPLES).length >= 2, all.length, Object.keys(SAMPLES).includes('極限')], [true, 3, true], 'サンプル')
for (const s of all) {
  check(s.items.some((i) => i.param) && s.items.some((i) => i.options?.view?.nbhd === true), true, s.label)
  for (const i of s.items) if (!i.param) latexToText(i.latex)
}

console.log('neighborhood ok')
