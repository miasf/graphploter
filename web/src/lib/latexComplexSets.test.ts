// 複素数の集合（文書 26 の SN19）: 入力欄の LaTeX から計算エンジンに届く文（保存した行と、新しく打った行）と、
// 「複素数として読む」のボタンの書き換え。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { readAsComplex } from './views/complexSet.ts'
import { SAMPLES } from './samples/views/complexSets.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw
const bare = (s: string) => s.replace(/\s+/g, '')

/** [LaTeX, 保存した行の文, 新しく打った行の文（同じなら省く）]。空白は除いて比べる */
const TEXTS: [string, string, string?][] = [
  [r`\left\{z\in\mathbb{C}\mid z^4=1\right\}`, '⦃z∣(z∈ℂ)∧(z^(4)=1)⦄'],
  [r`\left\{z\in\mathbb{C}\mid\left|z-1\right|<\left|z+1\right|\right\}`, '⦃z∣(z∈ℂ)∧(abs(z-1)<abs(z+1))⦄'],
  [r`\left\{z\in\mathbb{C}\mid\operatorname{Re}\left(z^2\right)>0\right\}`, '⦃z∣(z∈ℂ)∧(Re(z^(2))>0)⦄'],
  [r`\left\{z\in\mathbb{C}\mid\Im z>0,\ \Re z>0\right\}`, '⦃z∣(z∈ℂ)∧(Imz>0,Rez>0)⦄'],
  [r`\left\{z\in\mathbb{C}:\left|z-i\right|\le1\right\}`, '⦃z∣(z∈ℂ)∧(abs(z-i)<=1)⦄'],
  [r`\left\{z\in\mathbb{C}\mid0<\arg z<\frac{\pi}{4}\right\}`, '⦃z∣(z∈ℂ)∧(0<argz<((pi)/(4)))⦄'],
  [r`\left\{z\in\mathbb{C}\mid z\overline{z}\le2\right\}`, '⦃z∣(z∈ℂ)∧(zconj(z)<=2)⦄'],
  [r`\left\{\zeta\in\mathbb{C}\mid\zeta^3=1\right\}`, '⦃{zeta}∣({zeta}∈ℂ)∧({zeta}^(3)=1)⦄'],
  [r`\left\{\zeta\in\mathbb{C}\mid\zeta\left(\zeta-1\right)=0\right\}`, '⦃{zeta}∣({zeta}∈ℂ)∧(zeta({zeta}-1)=0)⦄'],
  // 括弧の続く ζ は関数の書き方のまま届く（計算エンジンが、集合の要素の名前なら積と読む）
  [r`y=\zeta\left(x\right)`, 'y=zeta(x)'],
  [r`y=\zeta^2\left(x\right)`, 'y=zeta^(2)(x)'],
  [r`A=\left\{w\in\mathbb{C}\mid\left|w\right|<1\right\}`, 'A=⦃w∣(w∈ℂ)∧(abs(w)<1)⦄'],
  [r`\left\{z\in\mathbb{C}\setminus\left\{0,1\right\}\mid\left|z\right|<2\right\}`, '⦃z∣(z∈ℂ∖⦃0,1⦄)∧(abs(z)<2)⦄'],
  [r`1+i\in\left\{z\in\mathbb{C}\mid\left|z\right|\le1\right\}`, '1+i∈⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄'],
  [r`\left\{z^2\mid z\in A\right\}`, '⦃z^(2)∣z∈A⦄'],
  [r`\left\{1+i,2,-i\right\}`, '(1+i,2,-i)', '⦃1+i,2,-i⦄'],
  // 書き方の違う ℂ と、集合を動く ∀・∃（文書 34 の NS4。core/tests/set_complex_statements.rs の文）
  [r`\left\{a+bi\mid a,b\in\mathbb{R}\right\}`, '⦃a+bi∣a,b∈ℝ⦄'],
  [r`\left\{e^w\mid w\in\mathbb{C}\right\}\cup\left\{0\right\}`, '⦃e^(w)∣w∈ℂ⦄∪⦃0⦄'],
  [r`\bigcup_{n\ge1}\left\{z\in\mathbb{C}\mid\left|z\right|\le n\right\}`, '@bigcup(n;n>=1)⦃z∣(z∈ℂ)∧(abs(z)<=n)⦄'],
  [r`A=\mathbb{R}+i\mathbb{R}`, 'A=ℝ+iℝ'],
  [r`\forall z,w\in A,\ zw\in A`, '@forall(z∈A)@forall(w∈A)zw∈A'],
  [r`\exists z\in A,\ z^2=-1`, '@exists(z∈A)z^(2)=-1'],
]
for (const [latex, saved, typed] of TEXTS) {
  check(`${latex}（保存した行）`, bare(latexToText(latex)), saved)
  check(`${latex}（新しい行）`, bare(latexToSetText(latex)), typed ?? saved)
}

// 「複素数として読む」: ℂ を足した式
const READ: [string, string | null][] = [
  [r`\left\{z\mid z^4=1\right\}`, r`\left\{z\in\mathbb{C}\mid z^4=1\right\}`],
  [r`\left\{z\mid\left|z-1\right|<2\right\}`, r`\left\{z\in\mathbb{C}\mid \left|z-1\right|<2\right\}`],
  [r`\{w:|w|<1\}`, r`\{w\in\mathbb{C}\mid |w|<1\}`],
  [r`\left\{\zeta\mid\zeta^3=1\right\}`, r`\left\{\zeta\in\mathbb{C}\mid \zeta^3=1\right\}`],
  [r`\left\{z^2\mid\left|z-1\right|\le1\right\}`, r`\left\{z^2\mid z\in\mathbb{C},\ \left|z-1\right|\le1\right\}`],
  [r`A=\left\{z\mid z\ne0\right\}`, r`A=\left\{z\in\mathbb{C}\mid z\ne0\right\}`],
  [r`\left\{z\mid z^2=1\right\}\cup\left\{w\mid\left|w\right|=2\right\}`, r`\left\{z\in\mathbb{C}\mid z^2=1\right\}\cup\left\{w\in\mathbb{C}\mid \left|w\right|=2\right\}`],
  // もう ℂ がある・実数と決めている・別の座標がある・空間の点・集合でない・書きかけ
  [r`\left\{z\in\mathbb{C}\mid z^4=1\right\}`, null],
  [r`\left\{z\mid0<z\le1\right\}`, null],
  [r`\left\{z\mid z<1\right\}`, null],
  [r`\left\{z\mid z\in\left[0,1\right],\ z\ne\frac12\right\}`, null],
  [r`\left\{z\mid z=x^2+y^2\right\}`, null],
  [r`\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1\right\}`, null],
  [r`\left\{\left(z,w\right)\mid z^2+w^2=1\right\}`, null],
  [r`\left\{x\mid x^4=1\right\}`, null],
  [r`\left\{z=c\mid0\le c\le1\right\}`, null],
  [r`\left|z\right|<1`, null],
  [r`\left\{z\mid\right\}`, null],
  [r`\left\{z\in S\mid z^2=1\right\}`, null],
  // 条件の側で「ほかの集合の要素」と決めている（命令の後ろの空白があっても）
  [r`\left\{z^2\mid z\in S\right\}`, null],
  [r`\left\{z\mid0\le z\right\}`, null],
  [r`\left\{z\mid z\ne0\land z\in S\right\}`, null],
]
for (const [latex, want] of READ) check(`${latex} のボタン`, readAsComplex(latex)?.latex ?? null, want)

// 書き換えた式も、計算エンジンの文に直せて、もうボタンは出ない
for (const [latex, want] of READ) {
  if (!want) continue
  check(`${latex} を書き換えた文`, bare(latexToText(want)).includes('∈ℂ'), true)
  check(`${latex} を書き換えた後`, readAsComplex(want), null)
}

// サンプル: スライダーの名前の決まり・動かせるものがある・全部の式が文に直せる
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 3)
for (const s of samples) {
  const names = s.items.flatMap((i) => (i.param ? [i.param] : []))
  check(`${s.label}: 動かせるもの`, names.length > 0 && names.includes(s.play ?? ''), true)
  check(`${s.label}: スライダーの名前`, names.filter((n) => 'wxyztr'.includes(n)), [])
  for (const i of s.items) check(`${i.latex} の文`, latexToText(i.latex) !== '', true)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexComplexSets: すべて成功')
