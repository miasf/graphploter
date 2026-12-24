// ⚙「作図の途中」（文書 33 の TS5）の画面の側: 行の見分け・サンプル
import { isConstructRow } from './views/constructRow.ts'
import { hasFeature } from './views/features.ts'
import { SAMPLES } from './samples/views/construct.ts'
import { latexToText } from './latex.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const R = String.raw
const row = (latex: string, kind: string, more: object = {}) => ({ latex, kind, scene: undefined, error: null, param: undefined, ...more }) as unknown as Parameters<typeof hasFeature>[0]

for (const [latex, kind, want] of [
  [R`M\left(M\left(A,B\right),C\right)`, '点', true],
  [R`P=\frac{A+B}{2}`, 'P の定義（ベクトル）', true],
  [R`\operatorname{mid}\left(A,B\right)`, '点', true],
  [R`\frac{u\cdot v}{v\cdot v}v`, '点', true],
  [R`\left(\frac{A_1+B_1}{2},\frac{A_2+B_2}{2}\right)`, '点', true],
  [R`m\left(\left(0,0\right),\left(2,4\right)\right)`, '点', true],
  [R`\operatorname{locus}\left(M,t\right)`, '軌跡（t を動かした点 M の曲線）', true],
  // 途中の点が無い行・点でない行
  [R`A=\left(1,2\right)`, 'A の定義（ベクトル）', false],
  [R`\left(a,\frac{b}{2}\right)`, '点', false],
  [R`\left[\left(0,0\right),\left(1,1\right)\right]`, '点 × 2', false],
  [R`P=\left\{\left(0,0\right)\right\}`, '点の列の像集合', false],
  [R`y=x^2`, 'y = f(x)', false],
] as const) {
  check(isConstructRow(row(latex, kind)), want, latex)
  check(hasFeature(row(latex, kind), 'construct'), want, latex)
}
// 入れたスイッチは、値が無くなって誤りになっても残る
check(isConstructRow(row(R`\operatorname{meet}(A,B,C,D)`, '', { error: '平行', view: { build: true } })), true)
check(isConstructRow(row(R`\operatorname{meet}(A,B,C,D)`, '', { error: '平行' })), false)

// サンプル: 定義だけで書いた行と、専用の名前の行の両方がある
const rows = Object.values(SAMPLES).flat().flatMap((s) => s.items)
rows.forEach((it) => latexToText(it.latex))
const built = rows.filter((it) => it.options?.view?.build === true).map((it) => it.latex)
check(built.some((l) => l.includes('operatorname{mid}')) && built.some((l) => !l.includes('operatorname')), true, 'サンプルの対')
