// ⚙「証拠・反例」（文書 33 の TS2・文書 31 の LF5）の画面の側: 行の見分け・サンプル
import { isEvidenceRow, knobOf, STATEMENT_KIND } from './views/evidenceRow.ts'
import { hasFeature } from './views/features.ts'
import { neighborhoodKind } from './views/neighborhoodRow.ts'
import { SAMPLES } from './samples/views/evidence.ts'
import { latexToSetText, latexToText } from './latex.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const R = String.raw
type Row = Parameters<typeof hasFeature>[0]
const row = (latex: string, kind = '成り立つ（真）', more = {}) => ({ latex, kind, scene: undefined, error: null, param: undefined, ...more }) as unknown as Row

for (const [latex, want] of [
  [R`\forall x,\ x^2\ge2x-1`, true],
  [R`\exists x,\ x^2=2`, true],
  [R`\nexists x,\ x^2=-1`, true],
  [R`\forall\varepsilon>0,\ \exists\delta>0,\ \forall x,\ 0<\left|x-2\right|<\delta\Rightarrow\left|x^2-4\right|<\varepsilon`, true],
  // 名前を付けた文
  [R`\operatorname{Cont}\left(f,2\right)`, true],
  [R`\mathrm{Open}\left(S\right)`, true],
  [R`P\left(3\right)\land\lnot Q\left(2\right)`, true],
  [R`P`, true],
  // 数の主張・上限の定義（⚙「上限の証拠」が出る）
  [R`1<2`, false],
  [R`\left(\forall s\in S,\ s\le b\right)\land\left(\forall\varepsilon>0,\ \exists s\in S,\ s>b-\varepsilon\right)`, false],
] as const) {
  check(isEvidenceRow(row(latex)), want, latex)
  check(hasFeature(row(latex), 'evidence'), want, latex)
  // 偽・決められない答えでも同じ
  check(isEvidenceRow(row(latex, '成り立たない（偽）。反例: x = 1')), want, latex)
  check(isEvidenceRow(row(latex, '真か偽か、この方法では決められません')), want, latex)
}
// 文の答えでない行（∀ の入った集合・誤り・スライダー）
check(isEvidenceRow(row(R`\left\{a\mid\forall x,\ x^2+a>0\right\}`, '像集合（数直線）')), false, '集合')
check(isEvidenceRow(row(R`\forall x,\ x^2\ge0`, '成り立つ（真）', { error: '誤り' })), false, '誤り')
check(isEvidenceRow(row(R`\forall x,\ x^2\ge0`, '成り立つ（真）', { param: { name: 'a' } })), false, 'スライダー')
check(neighborhoodKind(row(R`\forall x,\ x^2\ge0`) as never), null, 'ε と δ とは重ならない')
for (const k of ['成り立つ（真）。例: x = 1', '調べた 12 個の値では成り立つ（すべてで成り立つかは決められません）']) check(STATEMENT_KIND.test(k), true, k)

// 計算エンジンが読み取った名前と値
const scene = { feature: 'evidence', knobs: [{ key: 'eveps', name: 'h', value: 0.5, slider: null }] }
check(knobOf(row('', '', { scene }) as never, 'eveps')?.name, 'h', '名前')
check(knobOf(row('', '', { scene }) as never, 'evdel'), undefined, '無い項目')
check(knobOf(row('', '', { scene: { ...scene, feature: 'supremum' } }) as never, 'eveps'), undefined, 'ほかの機能の絵')

// サンプル: 動かせるスライダーがあり、⚙ が入っている
const all = Object.values(SAMPLES).flat()
check(all.length, 7, 'サンプルの数')
for (const s of all) {
  check(s.items.some((i) => i.param) && s.items.some((i) => i.options?.view?.evon === true), true, s.label)
  for (const i of s.items) {
    if (i.param) check(/^[wxyztr]$/.test(i.param), false, i.param)
    else [latexToText, latexToSetText].forEach((f) => f(i.latex))
    if (i.options?.view?.evon) check(isEvidenceRow(row(i.latex)), true, i.latex)
  }
}

console.log('evidence ok')
