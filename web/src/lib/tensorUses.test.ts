// テンソルを使う題材の書き方の変換（core/src/views/tensor_uses.rs が読む文）と、行が決める名前
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/tensorUses.ts'
import { VIEW_KEYS } from './views/viewNames.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  failures++
}
const text = (latex: string) => latexToText(latex).replace(/\s+/g, '')

for (const [latex, want] of [
  // ケットは 0 から数える番号。単位ベクトルの番号は 1 から
  [R`|01\rangle`, 'e_1⊗e_2'],
  [R`\frac{1}{\sqrt{2}}\left(\left|00\right\rangle+\left|11\right\rangle\right)`, '((1)/(sqrt(2)))(e_1⊗e_1+e_2⊗e_2)'],
  [R`|0\rangle|1\rangle|2\rangle`, 'e_1⊗e_2⊗e_3'],
  // 文字のケットは、その名前のベクトル。並べれば積
  [R`|\psi\rangle=\frac{1}{\sqrt{2}}(|00\rangle+|11\rangle)`, 'psi=((1)/(sqrt(2)))(e_1⊗e_1+e_2⊗e_2)'],
  [R`\left|a\right\rangle\left|0\right\rangle`, 'a⊗e_1'],
  // 番号のプライム
  [R`\sum_{i'=1}^{2}M_{i'j}`, "@sum(i',1,2)M_(i'j)"],
  [R`\sum_{j'}M_{ij'}`, "@sumset(j';⊤)M_(ij')"],
  // 最大・最小、応力・ひずみの成分は 1 つの名前
  [R`\tau_{\max}=3`, '{tau_max}=3'],
  [R`x_{\text{min}}+1`, '{x_min}+1'],
  [R`\sigma_{x}-\sigma_{y}`, '{sigma_x}-{sigma_y}'],
  [R`\tau_{xy}^2`, '{tau_xy}^(2)'],
  // 固有値・偏微分・差分・数列の番号は、今までどおり
  [R`\lambda_{\max}(A)`, '{lambda}_(max)(A)'],
  [R`\sigma_{\max}\left(A\right)`, '{sigma}_(max)(A)'],
  [R`\psi_{xx}`, '{psi}_(xx)'],
  [R`u_{xx}`, 'u_(xx)'],
  [R`\delta_xf`, '@cdiff(x)f'],
  [R`\sigma_n`, '{sigma}_(n)'],
  [R`\left|x\right|`, 'abs(x)'],
] as const) check(latex, text(latex), want)

// 内積の角括弧は、ケットに直さない
check('内積', text(R`\langle u,v\rangle`).includes('⊗'), false)

// サンプルとキーの式が、どれも変換できる
for (const s of Object.values(SAMPLES).flat()) for (const it of s.items) text(it.latex)
const keys = VIEW_KEYS.filter((k) => k.group === 'テンソル').flatMap((k) => [k, ...(k.variants ?? [])])
check('キーの数', keys.length >= 8, true)
for (const k of keys) text(k.insert.replaceAll('#?', 'A'))

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('ok tensorUses')
