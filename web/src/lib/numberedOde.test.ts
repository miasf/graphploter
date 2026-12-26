// 番号の付いた連立の微分方程式の、LaTeX の読み（\dot x_i）と、行の見分け（views/numberedOde.ts）。実行: npm test
import { latexToSetText, latexToText, paramRangeRow } from './latex.ts'
import { numberedOdeNames } from './views/numberedOde.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const bare = (s: string) => s.replace(/\s+/g, '')
const read = (latex: string) => {
  try {
    const [a, b] = [bare(latexToText(latex)), bare(latexToSetText(latex))]
    return a === b ? a : [a, b]
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}

// ---- 点の導関数: 添字は点の後ろにも中にも ----
for (const [latex, want] of [
  [raw`\dot x_i=-i\,x_i`, "x_(i)'=-ix_(i)"],
  [raw`\dot{x}_i=-ix_i`, "x_(i)'=-ix_(i)"],
  [raw`\dot{x_i}=-ix_i`, "x_(i)'=-ix_(i)"],
  [raw`\ddot{x}_{i+1}=x_i`, "x_(i+1)''=x_(i)"],
  [raw`\dot x_1=x_2`, "x_1'=x_2"],
  [raw`\dot\theta_i=\omega_i`, "{theta}_(i)'={omega}_(i)"],
  [raw`\dot x_i(0)=0`, "x_(i)'(0)=0"],
  [raw`\frac{dx_i(t)}{dt}=-x_i(t)`, '@diff(t)x_(i)(t)=-x_(i)(t)'],
  [raw`\frac{d^2x_i}{dt^2}=-x_i`, '@diff(t,2)x_(i)=-x_(i)'],
  // 今までの書き方は変わらない
  [raw`\dot x=y`, "x'=y"],
  [raw`\ddot{q}=-q`, "q''=-q"],
  [raw`0.\dot{3}`, '0.conj(3)'],
  // 名前でないものは、今までどおり断る
  [raw`\dot{xy}=1`, '誤り: \\dot{ } の中には、文字を 1 つ書いてください'],
  [raw`\dot{x+1}=1`, '誤り: \\dot{ } の中には、文字を 1 つ書いてください'],
] as const) check(latex, read(latex), want)

// ---- 時間の範囲は、範囲の欄に移さない（ほかの行へ渡す文と同じにする） ----
check('番号つきの連立の時間の範囲', paramRangeRow(raw`\dot x_i=-i\,x_i,\quad 0\le t\le6`), null)
check('今までの行の時間の範囲', paramRangeRow(raw`\dot x=y,\ \dot y=-x,\ 0\le t\le6`) !== null, true)

// ---- 行の見分け ----
const names = (rows: string[]) => numberedOdeNames(rows.map((r) => latexToText(r)))
check('端のつながった連立', names([raw`\dot x_i=x_{i+1}-x_{i-1},\quad i=1,\ldots,n`, raw`x_0=x_n,\ x_{n+1}=x_1`, raw`x(0)=e_1`, raw`x_2(1)`, raw`y=x^2`]), ['x', 'x', 'x', null, null])
check('ばねの列', names([raw`x_0=x_{n+1}=0`, raw`\ddot x_i=x_{i+1}-2x_i+x_{i-1}`, raw`x_i(0)=\sin\frac{\pi i}{n+1}`, raw`\dot x_i(0)=0`]), ['x', 'x', 'x', 'x'])
check('分数の微分・ギリシャ文字', names([raw`\frac{d\theta_j}{dt}=-\theta_j`, raw`\theta_j(0)=j`, raw`\theta=2`]), ['theta', 'theta', null])
check('ベクトルの太字', names([raw`x_i'=-x_i`, raw`\mathbf{x}(0)=\mathbf{e}_1`]), ['x', 'x'])
check('1 行に 2 つの名前', names([raw`\dot x_i=y_i,\ \dot y_i=-x_i`, raw`y_i(0)=0`, raw`z_1=3`]), ['x', 'y', null])
check('ほかの時刻の値は、確かめる行', names([raw`\dot x_i=-x_i`, raw`x_i(0)=1`, raw`x_2(1)=0.2`, raw`x_2(0)=1`]), ['x', 'x', null, 'x'])
check('解の式の主張・関数の定義は別', names([raw`\dot x_i=-x_i`, raw`x_i(t)=e^{-t}`, raw`x=2`, raw`f(x)=x^2`]), ['x', null, null, null])
// 番号の文字の付いた式が無ければ、どの行も今までどおり
check('番号つきの式が無い', names([raw`x_0=x_1`, raw`x_1'=x_2,\ x_2'=-x_1`, raw`x'=y,\ y'=-x`, raw`a_{n+1}=2a_n`]), [null, null, null, null])

if (failures > 0) {
  console.log(`${failures} 件の不一致`)
  process.exit(1)
}
console.log('番号つきの連立: すべて一致')
