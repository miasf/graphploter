// 確率積分の書き方（文書 41 の CG5）のテスト: 届く文・行の代表の名前・⚙ を出す行・キー。
//   node --experimental-strip-types src/lib/stochasticText.test.ts
// 値・真偽は core/tests/stochastic.rs
import { hasIntegral, latexToText } from './latex.ts'
import { VIEW_KEYS, viewDefinitionName } from './views/viewNames.ts'
import { isEquationRow, isIntegralRow } from './views/sdeRow.ts'

const raw = String.raw
let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}
const text = (latex: string) => latexToText(latex).trim().replace(/\s+/g, ' ')

const texts: [string, string][] = [
  // 時刻の付いた dW_t だけが確率積分。空白・立体の d・波括弧の添字
  [raw`\int_0^1W_t\,dW_t`, '@ito(t,W,0,1)(W_(t))'],
  [raw`\int_0^1W_tdW_t`, '@ito(t,W,0,1)(W_(t))'],
  [raw`\int_{0}^{T}W_{t}\,\mathrm{d}W_{t}`, '@ito(t,W,0,T)(W_(t))'],
  [raw`\int_0^1dW_t`, '@ito(t,W,0,1)(1)'],
  [raw`\int_0^te^{B_s}\,dB_s`, '@ito(s,B,0,t)(e^(B_(s)))'],
  [raw`\int_0^TW_t\circ dW_t`, '@strat(t,W,0,T)(W_(t))'],
  [raw`\int_0^T2W_t\circ\,dW_t+1`, '@strat(t,W,0,T)(2W_(t)) +1'],
  // 入れ子と、和の中の 2 つの積分
  [raw`\int_0^T\int_0^tW_s\,dW_s\,dW_t`, '@ito(t,W,0,T)(@ito(s,W,0,t)(W_(s)))'],
  [raw`\int_0^Tt\,dW_t+\int_0^TW_t\,dt`, '@ito(t,W,0,T)(t) + @int(t,0,T)(W_(t))'],
  [raw`E\left[\left(\int_0^1t\,dW_t\right)^2\right]`, 'E[( @ito(t,W,0,1)(t) )^(2)]'],
  // 2 次変分
  [raw`\left[W\right]_T`, '@class(W,T)'],
  // 数の添字は、作用素の行列の左上 [D]_4 と同じ文（どちらかは計算エンジンが W の行を見て決める）
  [raw`\left[W\right]_1`, '{repr} (W,1)'],
  [raw`[W,B]_2`, '@class(W,B,2)'],
  // 時刻の無い dW は、計算エンジンが W を見て決める
  [raw`\int_0^12W\,dW`, '@int(W,0,1)(2W)'],
  // 今までの読みは変わらない
  [raw`\int_0^1x^2\,dx`, '@int(x,0,1)(x^(2))'],
  [raw`\int_0^1dx`, '@int(x,0,1)(1)'],
  [raw`\int_0^1\int_0^xy\,dy\,dx`, '@int(x,0,1)(@int(y,0,x)(y))'],
  [raw`\left[x^2\right]_0^1`, text(raw`\left[x^2\right]_0^1`)],
  [raw`y=\left(f\circ g\right)\left(x\right)`, 'y=(f∘g)(x)'],
]
for (const [latex, want] of texts) check(latex, text(latex), want)

// 行の代表の名前（その行の種を替えたとき、使う行が計算し直される）
const names: [string, string | null][] = [
  [raw`W_t\sim\operatorname{Brown}`, 'W'],
  [raw`W\sim\operatorname{Brown}`, 'W'],
  [raw`B_t\sim\mathrm{Brown}`, 'B'],
  [raw`W_t,B_t\sim\operatorname{Brown}`, 'W'],
  [raw`\left(W_t,B_t\right)\sim\operatorname{Brown}\left(c\right)`, 'W'],
  [raw`\left(U_t,V_t\right)\sim\operatorname{Wiener}\left(-\frac12\right)`, 'U'],
  [raw`\left(W,B\right)\sim\mathrm{Brown}\left(0.5\right)`, 'W'],
  [raw`\left(W_t,B_t\right)\sim\operatorname{Brown}`, null],
  [raw`X\sim N(0,1)`, 'X'],
  [raw`x\sim y`, null],
]
for (const [latex, want] of names) check(`${latex} の名前`, viewDefinitionName(latexToText(latex).trim()), want)

// ⚙: 宣言の行に種と刻み、積分の行に何本目の道か
check('宣言の行', [raw`W_t\sim\operatorname{Brown}`, raw`W_t,B_t\sim\mathrm{Brown}`, raw`\left(W_t,B_t\right)\sim\operatorname{Brown}\left(c\right)`, raw`X\sim N(0,1)`].map(isEquationRow), [true, true, true, false])
check('積分の行', [raw`\int_0^1W_t\,dW_t`, raw`\int_0^12W\circ dW`, raw`\int_0^1x\,dx`, raw`dX_t=dW_t`].map(isIntegralRow), [true, true, false, false])

// 面積の図・「定積分」の説明を出さない
check('面積の図', [raw`\int_0^1W_t\,dW_t`, raw`\int_0^tt\,dW_t+\int_0^tW_s\,ds`, raw`\int_0^1x\,dx`, raw`\int_0^1x_1\,dx`].map(hasIntegral), [false, false, true, true])

// キーの入れる式
const inserted = VIEW_KEYS.flatMap((k) => [k, ...(k.variants ?? [])].map((v) => v.insert)).filter((i) => /Brown|dW_t|W\\right\]_T/.test(i) && !i.startsWith('d'))
check('キーの数', inserted.length, 6)
check('キーの文', inserted.map((i) => text(i.replaceAll('#?', 't'))), ['W_(t)∼ {Brown}', '@ito(t,W,0,t)(t)', '@strat(t,W,0,t)(t)', '(W_(t),B_(t))∼ {Brown} (0.5)', '@ito(t,W,0,∞)(e^(-t)) ∼N(0,((1)/(2)))', '@class(W,T)'])

if (failed) throw new Error(`${failed} 件失敗`)
console.log('stochasticText: すべて成功')
