// 線型代数・ベクトル・幾何の公式の行（core/tests/data/linear_rules.tsv）: 計算エンジンのテスト（core/tests/linear_rules.rs）が読む
// linear_rules.txt と同じ文に変換されることと、上の行の条件が画面で渡ること（views/matrixPremises.ts）
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('linear_rules.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const texts = read('linear_rules.txt').filter((l) => l)
check('行の数', texts.length, rows.length)
rows.forEach(([, latex], k) => check(latex, latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; '), texts[k]))

const given = (latex: string, values: string[] = []) => {
  const all = latex.split(';;').map((l) => latexToSetText(l))
  return premiseRowsFor(all, all.length - 1, new Set(values)).join(',')
}
for (const [latex, want, values] of [
  // 行列
  [R`A^2=A;;(E-A)^2=E-A`, '0'],
  [R`A^2=A;;A^n=A`, '0'],
  [R`AB=BA;;(A+B)^2=A^2+2AB+B^2`, '0'],
  [R`P^{-1}AP=D;;A^n=PD^nP^{-1}`, '0'],
  [R`Av=\lambda v;;A^nv=\lambda^nv`, '0'],
  [R`A^\top=A;;A\vec u=\lambda\vec u;;A\vec v=\mu\vec v;;\lambda\ne\mu;;\vec u\cdot\vec v=0`, '0,1,2,3'],
  [R`\vec x\cdot\vec y=0;;A^\top=A;;\operatorname{tr}(A^2)\ge0`, '1'],
  // ベクトル・三角形
  [R`|\vec a|=2;;|\vec b|=3;;\vec a\cdot\vec b=1;;|\vec a+\vec b|=\sqrt{15}`, '0,1,2'],
  [R`\overrightarrow{OM}=\frac{\overrightarrow{OA}+\overrightarrow{OB}}2;;\overrightarrow{AM}=\overrightarrow{MB}`, '0'],
  [R`S=\frac12bc\sin A;;a=2R\sin A;;S=\frac{abc}{4R}`, '0,1'],
  [R`S=rs;;s=\frac{a+b+c}2;;S=\frac12r(a+b+c)`, '0,1'],
  [R`U\cap V=\{0\};;\dim(U+V)=\dim U+\dim V`, '0'],
  // 範囲の行が無いと、a=b は偽になる
  [R`a^2=b^2;;a>0;;b>0;;a=b`, '0,1,2'],
  [R`a>0;;b>0;;ab=4;;a+b\ge4`, '0,1,2'],
  // 言葉の条件
  [R`A\text{ は対称行列};;(A^2)^\top=A^2`, '0'],
  [R`A\text{ は正則};;AB=O;;B=O`, '0,1'],
  // 文字のつながらない行・値の決まった文字・図の行・数だけの行は渡さない
  [R`A^2=A;;\operatorname{tr}(BC)=\operatorname{tr}(CB)`, ''],
  [R`|\vec a|=r;;|\vec a+\vec b|=3`, '', ['r']],
  [R`x^2+y^2=1;;y=\sqrt{1-x^2}`, ''],
  [R`A=\{1,2\};;B=A`, ''],
  [R`f(x)=\sin x;;\sin a=\frac12`, ''],
] as [string, string, string[]?][]) check(latex, given(latex, values), want)

if (failures > 0) throw new Error(`${failures} 個`)
console.log('latexLinearRules: ok')
