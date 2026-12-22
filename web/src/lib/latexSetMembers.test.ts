// 番号・点ごとの集合（文書 26 の SN16）の LaTeX が、計算エンジンの文（core/tests/set_indexed.rs の式）になる。
// 今までの読みの文（保存した行）と、新しく打った行の文（latexToSetText）の両方。定義の行の名前も。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { definitionKey, sequenceDefinitionName } from './params.ts'
import { CALC_PAGES } from './calcKeys.ts'
import { SAMPLES } from './samples/views/setFamily.ts'
import { viewDefinitionName } from './views/viewNames.ts'
import { isSingleSet } from './views/lineMark.ts'

let failures = 0
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, ' ').trim()
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
function same(what: string, got: unknown, want: unknown) {
  if (got === want) return
  failures++
  console.log(`NG  ${what}\n    結果: ${got}\n    期待: ${want}`)
}
/** 保存した行の文と、新しい行の文（省くと同じ） */
function check(latex: string, saved: string, typed = saved) {
  same(`${latex}（保存した行）`, clean(latexToText, latex), saved)
  same(`${latex}（新しい行）`, clean(latexToSetText, latex), typed)
}
const raw = String.raw

// ---- 定義 ----
check(raw`F_a=\{(x,y)\mid y\ge ax^2\}`, 'F_(a)= ⦃(x,y)∣y>=ax^(2)⦄', 'F_(a)=⦃(x,y)∣y>=ax^(2)⦄')
check(raw`A_n=[0,1/n)`, 'A_(n)=[0,1/n)')
check(raw`F\left(x\right)=\left[0,x\right]`, 'F(x)=[0,x]', 'F(x)=([0,x])')
check(raw`F(x)=[\sin x-h,\sin x+h]`, 'F(x)=[ sin x-h, sin x+h]', 'F(x)=([ sin x-h, sin x+h])')
check(raw`F(a,b)=[a,b]`, 'F(a,b)=[a,b]', 'F(a,b)=([a,b])')
check(raw`F(x)=[0,x)`, 'F(x)=[0,x)')
check(raw`F(a)=\{a,2a\}`, 'F(a)=(a,2a)', 'F(a)=⦃a,2a⦄')
check(raw`S_x=\{y\mid(x,y)\in S\}`, 'S_(x)= ⦃y∣(x,y)∈S⦄', 'S_(x)=⦃y∣(x,y)∈S⦄')
check(raw`S^y=\{x\mid(x,y)\in S\}`, 'S^(y)= ⦃x∣(x,y)∈S⦄', 'S^(y)=⦃x∣(x,y)∈S⦄')

// ---- 族にしない行: 小文字の関数・端が引数を使わない並び・組（曲線）・3 つの並び ----
check(raw`f(x)=[0,x]`, 'f(x)=[0,x]')
check(raw`F(x)=[0,1]`, 'F(x)=[0,1]')
check(raw`F(x)=(0,x)`, 'F(x)=(0,x)')
check(raw`F(x)=[1,x,2]`, 'F(x)=[1,x,2]')
check(raw`F(x)=[(0,x),(1,x)]`, 'F(x)=[(0,x),(1,x)]')
check(raw`F(x)=[\exp 1,2]`, clean(latexToText, raw`F(x)=[\exp 1,2]`))

// ---- 1 つの集合 ----
check('F_2', 'F_2')
check(raw`F_{\frac12}`, 'F_(((1)/(2)))')
check('F_b', 'F_(b)')
check('F(3)', 'F(3)')
check('S_{0.5}', 'S_(0.5)')
check('S^{0.5}', 'S^(0.5)')
check(raw`(1,1)\in F_1`, '(1,1)∈F_1')
check(raw`A\cup F_2`, 'A∪F_2')
check(raw`\bigcup_{a\in[0,1]}F_a`, '@bigcup(a; a∈[0,1]) F_(a)')
check(raw`\bigcup_{n=1}^{\infty}A_n`, '@bigcup(n; 1<=n<=∞) A_(n)')
check(raw`\{(x,y)\mid y\in F(x)\}`, '⦃(x,y)∣y∈F(x)⦄')

// ---- 積分の範囲（前は誤り） ----
check(raw`\int_{F(2)}x\,dx`, '@intset((x,y),(x,y)∈F(2); {d_x})(x)')
check(raw`\iint_{F(2)}xy\,dA`, '@intset((x,y),(x,y)∈F(2); {d_A})(xy)')
check(raw`\int_{S_{0.5}}x\,dx`, '@intset((x,y),(x,y)∈S_(0.5); {d_x})(x)')
check(raw`\int_{S^{0.5}}x\,dx`, '@intset((x,y),(x,y)∈S^(0.5); {d_x})(x)')
// 今までの範囲
check(raw`\int_{A}x\,dx`, '@intset((x,y),(x,y)∈A; {d_x})(x)')
check(raw`\int_{F_1}1\,d\lambda`, '@lebint(F_1; {lambda})(1)')
check(raw`\iint_{[0,1]\times[0,2]}xy\,dA`, clean(latexToText, raw`\iint_{[0,1]\times[0,2]}xy\,dA`))

// ---- 定義の行の名前（隠した行も、ほかの行に渡すため。core/src/views/families.rs の key と同じ） ----
const name = (latex: string) => {
  const text = latexToSetText(latex)
  return sequenceDefinitionName(text) ?? viewDefinitionName(text)
}
same('F_a', name(raw`F_a=\{x\mid x\ge a\}`), 'F')
same('F_{a,b}', name(raw`F_{a,b}=\{x\mid a\le x\le b\}`), 'F')
same('S^y', name(raw`S^y=\{x\mid(x,y)\in S\}`), 'S^y')
same('補集合 A^c は族でない', viewDefinitionName('A^(c)=⦃x∣x>0⦄'), null)
same('S_x は S と別の行', definitionKey('S', 'S_(x)=⦃y∣(x,y)∈S⦄'), 'S')
// 新しい行の印
same('F(x)=[0,x] の印', isSingleSet('F(x)=[0,x]'), true)
same('f(x)=[0,x] の印', isSingleSet('f(x)=[0,x]'), false)

// ---- キー: 集合の頁の長押しに、族の定義と切り口がある ----
const inserts = CALC_PAGES.flatMap((p) => p.rows.flat()).flatMap((k) => ('variants' in k && k.variants ? k.variants.map((v) => (typeof v === 'string' ? v : v.insert)) : []))
for (const start of ['F_a=', String.raw`F\left(x\right)=`, 'S_x=', 'S^y=']) {
  const found = inserts.find((s) => s.startsWith(start))
  same(`キー ${start}`, found !== undefined, true)
  // 空欄を埋めると、族の定義の文になる
  const filled = (found ?? '').replace(/#\?/, '0<x').replace(/#\?/, 'x')
  same(`キー ${start} の文`, /^(?:[FS][_^]\([axy]\)=⦃.*⦄|F\(x\)=\(\[.*\]\))$/.test(clean(latexToSetText, start.includes('left') ? filled.replace('0<x', '0') : filled)), true)
}

// ---- サンプル: 名前に座標・媒介変数を使わないスライダー ----
for (const s of Object.values(SAMPLES).flat()) {
  const params = s.items.flatMap((i) => (i.param ? [i.param] : []))
  same(`${s.label}: 動かせる`, s.play !== undefined && params.includes(s.play), true)
  same(`${s.label}: スライダーの名前`, params.some((p) => /^[wxyztr]$/.test(p)), false)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexSetMembers: すべて成功')
