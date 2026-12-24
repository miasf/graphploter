// 集合の漸化式と、終わりの無い ⋃・⋂（文書 26 の SN17）の画面の側: 届く文・定義の行の名前・キー・サンプルの決まり。
// 絵と所属は core/tests/set_limits.rs（ここの右の列の文で試している）
import { CALC_PAGES } from './calcKeys.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { definitionKey, sequenceDefinitionName } from './params.ts'
import { SAMPLES } from './samples/views/setLimits.ts'
import { isSingleSet } from './views/lineMark.ts'
import { viewDefinitionName } from './views/viewNames.ts'

const raw = String.raw
let failures = 0
function same(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) === JSON.stringify(expected)) return
  failures++
  console.error(`${name}: ${JSON.stringify(actual)} → ${JSON.stringify(expected)} のはず`)
}
const clean = (s: string) => s.replace(/\s+/g, '')
const both = (latex: string, saved: string, fresh = saved) => {
  same(`${latex}（保存した行）`, clean(latexToText(latex)), clean(saved))
  same(`${latex}（新しい行）`, clean(latexToSetText(latex)), clean(fresh))
}

// ---- 届く文 ----
both(raw`C_0=\left[0,1\right]`, 'C_0=[0,1]', 'C_0=⦃x∣x∈([0,1])⦄')
both(raw`C_{n+1}=\frac{1}{3}C_n\cup\left(\frac{2}{3}+\frac{1}{3}C_n\right)`, 'C_(n+1)=((1)/(3))C_(n)∪(((2)/(3))+((1)/(3))C_(n))')
both(raw`C_{n}=aC_{n-1}\cup\left(1-a+aC_{n-1}\right)`, 'C_(n)=aC_(n-1)∪(1-a+aC_(n-1))')
both(raw`C_{n+1}=C_n\setminus\left(\frac{1}{2^{n+1}},\frac{1}{2^n}\right)`, 'C_(n+1)=C_(n)∖(((1)/(2^(n+1))),((1)/(2^(n))))')
both(raw`L_{n+1}=f\left(L_n\right)\cup g\left(L_n\right)`, 'L_(n+1)=f(L_(n))∪g(L_(n))')
both('C_k', 'C_(k)')
both(raw`\bigcap_{n=1}^{\infty}\left\{\left(x,y\right)\mid x^2+y^2\le1+\frac{1}{n}\right\}`, '@bigcap(n;1<=n<=∞)⦃(x,y)∣x^(2)+y^(2)<=1+((1)/(n))⦄')
both(raw`\bigcup_{n\in\mathbb{N}}D_n`, '@bigcup(n;n∈ℕ)D_(n)')
both(raw`\limsup_{n\to\infty}D_n`, '@limsup(n,∞)D_(n)')
// 集合の極限の、ほかの書き方（文書 34）
for (const [latex, text] of [
  [raw`\overline{\lim_{n\to\infty}}A_n`, '@limsup(n,∞)A_(n)'],
  [raw`\underline{\lim_{n\to\infty}}A_n`, '@liminf(n,∞)A_(n)'],
  [raw`\underline{\lim\limits_{n\to\infty}}A_n`, '@liminf(n,∞)A_(n)'],
  [raw`\overline{\lim}_{n\to\infty}A_n`, '@limsup(n,∞)A_(n)'],
  [raw`\lim_{t\downarrow0}A_t`, '@lim(t,0,1)A_(t)'],
  [raw`\lim_{t\to0-}A_t`, '@lim(t,0,-1)A_(t)'],
  [raw`\limsup_{t\to1+}A\left(t\right)`, '@limsup(t,1,1)A(t)'],
  [raw`\bigcap_{r>0}\bigcup_{0<t<r}A_t`, '@bigcap(r;r>0)@bigcup(t;0<t<r)A_(t)'],
  [raw`\bigcap_{r>0}\bigcup_{0<\left|t\right|<r}A_t`, '@bigcap(r;r>0)@bigcup(t;0<abs(t)<r)A_(t)'],
  [raw`\bigcup_{h>0}\bigcap_{\left|s-2\right|<h}A_s`, '@bigcup(h;h>0)@bigcap(s;abs(s-2)<h)A_(s)'],
] as const)
  both(latex, text)
// 極限だけの行は、数直線の集合の行の印が付く（端の開閉と長さを、近似でなく言う）。数の列・等しいかの文には付かない
for (const [latex, marked] of [
  [raw`\lim_{t\to0+}A_t`, true],
  [raw`\limsup_{t\to\frac{1}{2}}A\left(t\right)`, true],
  [raw`S=\liminf_{n\to\infty}A_n`, true],
  [raw`\bigcap_{r>0}\bigcup_{0<\left|t\right|<r}A_t`, true],
  [raw`\lim_{n\to\infty}a_n`, false],
  [raw`\lim_{x\to0}\frac{\sin x}{x}`, false],
  [raw`\lim_{t\to0+}A_t=\left[0,1\right]`, false],
] as const)
  same(`${latex} の印`, isSingleSet(latex), marked)
// 閉包・共役の横線は、そのまま
both(raw`\overline{A}`, 'conj(A)')

// ---- 定義の行の名前（core/src/views/recursion.rs が使ったと数える名前と同じ）----
const name = (latex: string) => {
  const text = latexToSetText(latex)
  return sequenceDefinitionName(text) ?? viewDefinitionName(text)
}
const STEP = raw`C_{n+1}=\frac{1}{3}C_n\cup\left(\frac{2}{3}+\frac{1}{3}C_n\right)`
same('段の行の名前', name(STEP), 'C')
// 隠した行も、ほかの行に渡るように
for (const first of [raw`C_0=\left[0,1\right]`, raw`C_0=\left\{x\mid0\le x\le1\right\}`, raw`C_0=\left\{0,1\right\}`, raw`C_0=\left[0,1\right)`]) same(`${first} の名前`, name(first), 'C0')
same('段の行の鍵', definitionKey('C', latexToSetText(STEP)), 'C')
same('初めの段の行の鍵', definitionKey('C', latexToSetText(raw`C_0=\left[0,1\right]`)), 'C0')

// ---- キー: ⋃・⋂ の長押しに、終わりの無い形と漸化式がある ----
const inserts = CALC_PAGES.flatMap((p) => p.rows.flat()).flatMap((k) => ('variants' in k && k.variants ? k.variants.map((v) => String(v)) : []))
for (const want of [raw`\bigcup_{n=1}^{\infty}#?`, raw`\bigcap_{n=1}^{\infty}#?`, STEP]) same(`キー ${want}`, inserts.includes(want), true)

// ---- サンプル ----
for (const s of Object.values(SAMPLES).flat()) {
  const params = s.items.flatMap((i) => (i.param ? [i.param] : []))
  same(`${s.label}: 動かせる`, s.play !== undefined && params.includes(s.play), true)
  same(`${s.label}: スライダーの名前`, params.some((p) => /^[wxyztr]$/.test(p)), false)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexSetLimits: すべて成功')
