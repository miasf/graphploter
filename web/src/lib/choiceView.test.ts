// 選んだ元（代表点）の読み（文書 28 の RL1。latex.ts の choiceExtreme・viewNames.ts の名前・つかむ割合）のテスト。実行: npm test -- choiceView
import { latexToSetText, latexToText } from './latex.ts'
import { shareOf } from './dragPoints.ts'
import { viewDefinitionName } from './views/viewNames.ts'
import { SAMPLES } from './samples/views/choice.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const plain = (latex: string) => {
  try {
    return latexToText(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り ${(e as Error).message.slice(0, 12)}`
  }
}

// 1. 計算エンジンに届く文
const texts: [string, string][] = [
  [raw`c\in\left[0,1\right]`, 'c∈[0,1]'],
  [raw`\zeta_k\in\left[x_{k-1},x_k\right]`, '{zeta}_(k)∈[x_(k-1),x_(k)]'],
  [raw`\zeta_k\in\mathbb{Q}\cap\left[x_{k-1},x_k\right]`, '{zeta}_(k)∈ℚ∩[x_(k-1),x_(k)]'],
  // 選び方の全部での上限・下限・最大・最小
  [raw`\sup_{\zeta}\sum_{k=1}^{n}f\left(\zeta_k\right)\Delta x_k`, '@choicesup({zeta})@sum(k,1,n)f({zeta}_(k))@lapx_(k)'],
  [raw`\inf_\zeta R\left(f,\Delta,\zeta\right)`, '@choiceinf({zeta})R(f,{Delta},{zeta})'],
  [raw`\inf_{\Delta}\sup_{\zeta}R\left(f,\Delta,\zeta\right)`, '@infpart@choicesup({zeta})R(f,{Delta},{zeta})'],
  [raw`\sup_{\zeta_k\in\left[x_{k-1},x_k\right]}f\left(\zeta_1\right)`, '@choicesup({zeta}_(k)∈[x_(k-1),x_(k)])f({zeta}_1)'],
  [raw`\max_{c}f\left(c\right)`, '@choicemax(c)f(c)'],
  [raw`\min_{c}\left(c^2-c\right)`, '@choicemin(c)(c^(2)-c)'],
  [raw`\sup_{c\in A}f\left(c\right)`, '@choicesup(c∈A)f(c)'],
  [raw`\max_{c\in\left\{1,2,5\right\}}\left(c^2-6c\right)`, '@choicemax(c∈⦃1,2,5⦄)(c^(2)-6c)'],
  // 直積に開けない箱 [-1,1]^n の上の最大・最小
  [raw`\max_{x\in\left[-1,1\right]^n}a^{\top}x`, '@choicemax(x∈⦃x∣x∈[-1,1]^(n)⦄)a^(T)x'],
  [raw`m\left(b\right)=\min_{x\in[-1,1]^{n}}a^{\top}x`, 'm(b)=@choicemin(x∈⦃x∣x∈[-1,1]^(n)⦄)a^(T)x'],
  [raw`\sup_{x\in[0,3]^{12}}a^{\top}x`, '@choicesup(x∈⦃x∣x∈[0,3]^(12)⦄)a^(T)x'],
  [raw`\inf_{x\in[0,3]^6}a^{\top}x`, '@choiceinf(x∈⦃x∣x∈[0,3]^(6)⦄)a^(T)x'],
  [raw`\max_{x\in[-1,1]^2}a^{\top}x`, '@max(x;x∈[-1,1]×[-1,1])a^(T)x'],
  [raw`\max_{t\in[0,1^n]}t`, '@max(t,0,1^(n))t'],
  // 下付きの無い Σ・Π は、中身の番号の文字で（範囲は、計算エンジンが x の成分の数から決める）
  [raw`\max_{x\in(-1,1)^n}\sum x_i`, '@max(x∈(-1,1)^(n))@sumset(i;⊤)x_(i)'],
  [raw`\prod v_{j}=1`, '@prodset(j;⊤)v_(j)=1'],
  // 今までの読みのまま: 区間・ℝ の上の最大、順序の関係、幅
  [raw`\max_{t\in\left[0,1\right]}t^2`, '@max(t,0,1)t^(2)'],
  [raw`\sup_{t\in\left(0,1\right)}t^2`, '@sup(t∈(0,1))t^(2)'],
  [raw`\inf_{t\in\mathbb{R}}t^2`, '@inf(t∈ℝ)t^(2)'],
  [raw`\sup_{R}S`, '@supof(S,R)'],
  [raw`\sup_{\preceq}S`, '@supof(S,≼)'],
  [raw`\sup S`, '@supof(S)'],
  [raw`\max_k\Delta x_k`, '@mesh(x)'],
]
for (const [latex, want] of texts) check(latex, plain(latex), want)

// 開いた区間の冪は、新しい行だけ点の集合の形に（保存した行の (0,1)^4 は {0,1}^4 かもしれない。ベクトルの冪・3 つ組はそのまま）
const fresh = (latex: string) => latexToSetText(latex).replace(/\s+/g, '')
check('開いた箱', fresh(raw`D=\left(-1,1\right)^2`), 'D=⦃x∣x∈(-1,1)^(2)⦄')
check('開いた箱（文字の次元）', fresh(raw`D=(-1,1)^n`), 'D=⦃x∣x∈(-1,1)^(n)⦄')
check('小文字の名前', fresh(raw`a=(1,2)^2`), 'a=(1,2)^(2)')
check('3 つ組', fresh(raw`D=(1,2,3)^2`), 'D=(1,2,3)^(2)')
check('保存した行', plain(raw`D=(-1,1)^2`), 'D=(-1,1)^(2)')

// 2. 計算の前の、行が決める名前（計算エンジンの claim と同じ。座標の名前・関係の続く行・商は決めない）
const names: [string, string | null][] = [
  [raw`c\in\left[0,1\right]`, 'c'],
  [raw`c_1\in\left(0,1\right]\cup\left[2,3\right]`, 'c1'],
  [raw`P\in\left\{\left(x,y\right)\mid x^2+y^2=1\right\}`, 'P'],
  [raw`\zeta_k\in\left[x_{k-1},x_k\right]`, 'zeta'],
  [raw`t_k\in\left[x_{k-1},x_k\right]`, 't'],
  [raw`c\in\mathbb{Q}\cap\left[0,1\right]`, 'c'],
  [raw`x\in\left[0,1\right]`, null],
  [raw`t\in\left[0,1\right]`, null],
  [raw`c\in\left[0,1\right],d\in\left[0,1\right]`, null],
  [raw`n\in2\mathbb{Z}`, null],
  [raw`3\in\left[0,1\right]`, null],
]
for (const [latex, want] of names) check(`名前 ${latex}`, viewDefinitionName(latexToText(latex)), want)

// 3. つかんだ所の割合: 小区間の外へは出ない
check('割合', [shareOf(0.4, 0.3, 0.5).toFixed(9), shareOf(0.9, 0.3, 0.5), shareOf(-1, 0.3, 0.5), shareOf(1, 2, 2)], ['0.500000000', 1, 0, 0])

// 4. サンプルの行が全部読める
for (const s of Object.values(SAMPLES).flat()) for (const it of s.items) check(`${s.label} の ${it.latex}`, plain(it.latex).startsWith('誤り'), false)

if (failures > 0) throw new Error(`${failures} 個の食い違い`)
console.log('選んだ元の読み: 全部一致')
