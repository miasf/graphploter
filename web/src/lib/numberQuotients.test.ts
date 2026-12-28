// 数の集合の商の書き方（numberQuotients.ts）が、計算エンジン（core/src/views/quotient/sheet.rs。テストは core/tests/number_quotients.rs）の読む文になること。
// 実行: npm test -- numberQuotients
import { latexToSetText } from './latex.ts'
import { settlesClasses } from './numberQuotients.ts'
import { isCompanionRow } from './views/quotientRows.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (got !== want) {
    failures++
    console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
  }
}
const bare = (t: string) => t.replace(/\s+/g, '')
const R = String.raw

for (const [latex, want] of [
  // 写像の宣言と規則
  [R`f:\mathbb Z/7\mathbb Z\to\mathbb Z/7\mathbb Z,\ f([a])=[5a]`, '@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])'],
  [R`f\colon\mathbb{R}/\mathbb{Z}\to\mathbb{R}/\mathbb{Z},\ \left[a\right]\mapsto\left[5a\right]`, '@quotmap(f;ℝ/ℤ;ℝ/ℤ;[a];[5a])'],
  [R`F:\mathbb R^2/\mathbb Z^2\to\mathbb R,\ F\left(\left[x,y\right]\right)=x`, '@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];x)'],
  [R`\varphi:\mathbb R/\mathbb Z\to S^1,\ \varphi([t])=e^{2\pi it}`, '@quotmap(phi;ℝ/ℤ;S^(1);[t];e^(2piit))'],
  [R`f:\mathbb C/(z\sim-z)\to\mathbb C,\ f([z])=z^2`, '@quotmap(f;ℂ/(z∼-z);ℂ;[z];z^(2))'],
  [R`f:\mathbb Z\to\mathbb Z/6\mathbb Z,\ n\mapsto[n]`, '@quotmap(f;ℤ;ℤ/6ℤ;n;[n])'],
  [R`f:T\to T,\ f([x])=[3x]`, '@quotmap(f;T;T;[x];[3x])'],
  // 今までの道のまま: 有限の群の矢印・ベクトル空間の商・宣言だけ
  [R`f:\mathbb Z/6\mathbb Z\to\mathbb Z/4\mathbb Z,\ x\mapsto2x`, '@arrowf=⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/4ℤ)∧(y=2x)⦄'],
  [R`f:\mathbb Z/6\mathbb Z\to\mathbb Z/4\mathbb Z`, '@groupmap(f;ℤ/6ℤ;ℤ/4ℤ)'],
  [R`f:\mathbb{R}^{2}/W\to\mathbb{R},\ \left[\left(x,y\right)\right]\mapsto x-y`, '@spacemap(f;ℝ^(2)/W;ℝ;x,y;x-y)'],
  [R`f:\mathbb R\to(-1,1),\ f(x)=\tanh x`, '@arrowf=⦃(x,y)∣((x,y)∈ℝ×(-1,1))∧(y=tanhx)⦄'],
  // ギリシャ文字の名前
  [R`\varphi:\mathbb R\to(-1,1),\ \varphi(x)=\tanh x`, '@arrow{phi}=⦃(x,y)∣((x,y)∈ℝ×(-1,1))∧(y=tanhx)⦄'],
  // 式の中の、下付きの商のある類
  [R`8[\frac38]_{\mathbb Q/\mathbb Z}=[0]_{\mathbb Q/\mathbb Z}`, '8[((3)/(8))]_(ℚ/ℤ)=[0]_(ℚ/ℤ)'],
  [R`\operatorname{ord}\left(\left[\frac38\right]_{\mathbb{Q}/\mathbb{Z}}\right)=8`, '{ord}([((3)/(8))]_(ℚ/ℤ))=8'],
  [R`[3]_{12}+[10]_{12}=[1]_{12}`, '[3]_(12)+[10]_(12)=[1]_(12)'],
  [R`\{[\frac{3n}{7}]_{\mathbb R/\mathbb Z}\mid n\in\mathbb N\}`, '⦃[((3n)/(7))]_(ℝ/ℤ)∣n∈ℕ⦄'],
  [R`[3]_7^2=[2]_7`, '[3]_(7)^(2)=[2]_(7)'],
  [R`\forall a\in\mathbb Z\ [a]_2=[0]_2\lor[a]_2=[1]_2`, '@forall(a∈ℤ)[a]_(2)=[0]_(2)∨[a]_(2)=[1]_(2)'],
  [R`[3]_{12}`, '[3]_(12)'],
  [R`[\frac{6}{2}]_{12}`, '[((6)/(2))]_(12)'],
  // 評価の角括弧・関係の類は、そのまま
  [R`[x^2]_0^1`, bare(latexToSetText(R`\left[x^2\right]_{0}^{1}`))],
  [R`[a]_{\sim}`, '@class(a,∼)'],
  [R`[\frac14]_{\mathbb R/\mathbb Z}`, '[((1)/(4))]_(ℝ/ℤ)'],
  // 生成・射影直線
  [R`\langle6,10,15\rangle_{\mathbb Z}=\mathbb Z`, '@zspan(6,10,15)=ℤ'],
  [R`\left\langle4,6\right\rangle_{\mathbb{Z}}`, '@zspan(4,6)'],
  [R`\langle4,6\rangle=2\mathbb Z`, '@dot(4,6)=2ℤ'],
  [R`\mathbb{CP}^1`, 'ℂP^(1)'],
  [R`\mathbb P^1(\mathbb C)`, 'ℂP^(1)'],
] as const)
  check(latex, bare(latexToSetText(latex)), want)

// 文字の式だけに下の端 1 つは、評価の角括弧の書き忘れとして断る
for (const latex of [R`[x^2]_{3}`, R`[x^2]_0`]) {
  let told = ''
  try {
    latexToSetText(latex)
  } catch (e) {
    told = (e as Error).message
  }
  check(`${latex} の案内`, told.includes('上端'), true)
}

check('写像の名前', viewDefinitionName(latexToSetText(R`\varphi:\mathbb R/\mathbb Z\to S^1,\ \varphi([t])=e^{2\pi it}`)), 'phi')

// ほかの行の読み方を決める行
for (const [latex, want] of [
  [R`\mathbb Q/\mathbb Z`, true],
  [R`\mathbb C^\times/(z\sim3z)`, true],
  [R`F([x,y])=\sin2\pi x`, true],
  [R`[(a,b)]+[(c,d)]=[(a+c,b+d)]`, true],
  [R`[(1,3)]=[(4,6)]`, false],
  [R`y=x/2`, false],
  [R`[\frac14]_{\mathbb R/\mathbb Z}`, false],
] as const) {
  check(`${latex} を渡すか`, settlesClasses(latexToSetText(latex)), want)
  if (want) check(`${latex} は決める行`, isCompanionRow(latexToSetText(latex)), true)
}

if (failures > 0) throw Error(`${failures} 個の失敗`)
console.log('numberQuotients: すべて成功')
