// 閉じた形式・完全な形式・ド・ラームのコホモロジーの書き方（文書 39 の WF8）: LaTeX → 計算エンジンの文。計算は core/tests/closed_forms.rs
import { latexToSetText, latexToText } from './latex.ts'

const R = String.raw
const failures: string[] = []
const plain = (s: string) => s.replace(/\s+/g, '')
const read = (latex: string, f: (s: string) => string) => {
  try {
    return plain(f(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}

for (const [latex, want] of [
  [R`\omega は閉形式`, '{omega}は閉形式'],
  [R`\omega\text{ は完全形式}`, '{omega}は完全形式'],
  [R`\omega\text{ は閉じているが完全でない}`, '{omega}は閉じているが完全でない'],
  [R`\omega\text{ は }M\text{ 上で完全形式}`, '{omega}はM上で完全形式'],
  [R`\omega\text{ is exact on }M`, '{omega}isexactonM'],
  [R`\omega\in\ker d`, '{omega}∈@kerd'],
  [R`\omega\in\operatorname{im}d`, '{omega}∈Imd'],
  [R`\omega\notin\operatorname{im}\,d`, '{omega}∉Imd'],
  [R`\exists\eta\ (\omega=d\eta)`, '@exists({eta}){omega}=d{eta}'],
  [R`\neg\exists\eta\,(\omega=d\eta)`, '¬@exists({eta}){omega}=d{eta}'],
  [R`\exists\eta\in\Omega^0(M)\ (\omega=d\eta)`, '@exists({eta}∈{Omega}^(0))(M)({omega}=d{eta})'],
  // 定義のままの ker/im
  [R`\omega\in\ker(d:\Omega^1(M)\to\Omega^2(M))`, '{omega}∈@ker((d;1;M))'],
  [R`\omega\in\operatorname{im}\left(d\colon\Omega^{0}\left(M\right)\to\Omega^{1}\left(M\right)\right)`, '{omega}∈Im((d;0;M))'],
  [R`\dim\left(\ker(d:\Omega^1(M)\to\Omega^2(M))/\operatorname{im}(d:\Omega^0(M)\to\Omega^1(M))\right)`, '@dim(@ker((d;1;M))/Im((d;0;M)))'],
  // コホモロジー
  [R`\dim H^1_{\mathrm{dR}}(M)`, '@dimH_(dR)^(1)(M)'],
  [R`\dim H_{\mathrm{dR}}^1\left(M\right)`, '@dimH_(dR)^(1)(M)'],
  [R`\dim H^1_{dR}(\mathbb{R}^2\setminus\{(0,0)\})`, '@dimH_(dR)^(1)(ℝ^(2)∖⦃(0,0)⦄)'],
  [R`H^1_{\mathrm{dR}}(M)\cong\mathbb{R}^2`, 'H_(dR)^(1)(M)≅ℝ^(2)'],
]) {
  for (const f of [latexToText, latexToSetText]) {
    const got = read(latex, f)
    if (got !== want) failures.push(`${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}

// 次数や範囲の合わない写像は、外微分と読まない
for (const latex of [R`\omega\in\ker(d:\Omega^1(M)\to\Omega^3(M))`, R`\omega\in\ker(d:\Omega^1(M)\to\Omega^2(N))`, R`\ker(f:\Omega^1(M)\to\Omega^2(M))`]) {
  const got = read(latex, latexToText)
  if (!got.startsWith('誤り')) failures.push(`${latex}\n    結果: ${got}\n    期待: 誤り`)
}

if (failures.length > 0) throw new Error(`${failures.length} 件失敗\n${failures.join('\n')}`)
console.log('ok latexClosedForms')
