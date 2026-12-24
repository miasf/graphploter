// 足し算でない積分の書き方の読みと、行の名前（文書 41 の CG8）。計算は core/tests/nonadditive.rs。実行: npm test -- nonadditive
import { latexToSetText, latexToText } from './latex.ts'
import { setTableNames } from './setTables.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const neat = (t: string) => t.replace(/\s+/g, ' ').trim()

for (const [latex, want] of [
  // 集合関数の行
  [raw`\nu(A)=\lambda(A)^2`, 'nu (A)= {lambda} (A)^(2)'],
  [raw`\nu\left(A\right)=\left|A\right|^{2}`, 'nu (A)= abs(A)^(2)'],
  [raw`\nu(A)=\lambda(A)(2-\lambda(A)),\ A\subseteq[0,1]`, 'nu (A)= {lambda} (A)(2- {lambda} (A)), A⊆[0,1]'],
  [raw`\nu(\varnothing)=0,\ \nu(\{1\})=0.3,\ \nu(\{1,2\})=1`, 'nu (∅)=0, nu (⦃1⦄) =0.3, nu (⦃1,2⦄) =1'],
  // 短い書き方
  [raw`(C)\int_{[0,1]}x\,d\nu`, '(C) @lebint([0,1]; nu)(x)'],
  [raw`(C)\!\int_{\left[0,1\right]}x\,d\nu`, '(C) @lebint([0,1]; nu)(x)'],
  [raw`\left(C\right)\int_Xf\,d\nu`, '(C) @lebint(X; nu)(f)'],
  [raw`(C)\int f\,d\nu`, '(C) @lebint(ℝ; nu)(f)'],
  [raw`(C)\int_0^1x\,\nu(dx)`, '(C) @lebint([0,1]; nu; x)(x)'],
  [raw`(S)\int_{\{1,2\}}f\,d\nu`, '(S) @lebint(⦃1,2⦄; nu)(f)'],
  // 定義どおりの行
  [raw`\int_0^\infty\nu(\{x\in[0,1]\mid x\ge t\})\,dt`, '@int(t,0,∞)(nu (⦃x∣(x∈[0,1])∧(x>=t)⦄))'],
  [raw`\sup_{t\ge0}\min(t,\nu(\{f\ge t\}))`, '@sup(t∈[0,∞)) min (t,nu (⦃f>=t⦄) )'],
] as [string, string][]) {
  check(latex, neat(latexToText(latex)), want)
  // 新しく打った行も同じ文
  check(`${latex}（新しい行）`, neat(latexToSetText(latex)), want)
}

// 行が決める名前（直したとき、使う行が計算し直される）
for (const [latex, want] of [
  [raw`\nu(A)=\lambda(A)^2`, 'nu'],
  [raw`\nu(A)=\left|A\right|^2`, 'nu'],
  [raw`\mu_1(B)=\sqrt{\lambda(B)}`, 'mu1'],
  [raw`\nu(A)=g(P(A))`, 'nu'],
  [raw`\nu(A)=P_X(A)^2`, 'nu'],
  // 行列の文は違う
  [raw`\chi_A(A)=O`, null],
  // 使うだけの行は、名前を決めない
  [raw`(C)\int_{[0,1]}x\,d\nu`, null],
  [raw`\nu([0,1])`, null],
] as [string, string | null][]) {
  check(`${latex} の名前`, viewDefinitionName(neat(latexToText(latex))), want)
}

// 表の行は、1 行に並べても分けても ν の行。1 つだけの行・0 だけの行・式で決めた ν の値を確かめる行は、文
const names = (...rows: string[]) => setTableNames(rows.map((r) => neat(latexToText(r))), new Set(['c']))
check('1 行の表', names(raw`\nu(\varnothing)=0,\ \nu(\{1\})=0.3,\ \nu(\{1,2\})=1`, raw`(C)\int f\,d\nu`), ['nu', null])
check('分けた表', names(raw`\nu(\{1\})=0.3`, 'y=x', raw`\nu(\{2\})=a`, raw`\nu_1(\{2\})=3`), ['nu', null, 'nu', null])
check('1 つだけ', names(raw`\mu(\{1\})=1`), [null])
check('0 だけ', names(raw`\mu(\{1\})=0`, raw`\mu(\{2\})=0`), [null, null])
check('式の行がある', names(raw`\nu(A)=\left|A\right|^2`, raw`\nu(\{1\})=1,\ \nu(\{1,2\})=4`), [null, null])
check('区間の混じった行', names(raw`\mu(\{1\})=1,\ \mu([0,1])=2`), [null])

if (failures) throw new Error(`${failures} 個の食い違い`)
