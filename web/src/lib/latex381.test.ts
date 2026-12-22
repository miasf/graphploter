// 読み方の小さな不具合（#381）の LaTeX の側。計算エンジンの側は core/tests/reading_381.rs
import { latexToText, paramRangeRow, withParamRanges } from './latex.ts'

const cases: [string, string][] = [
  // 1: k_N は 1 つの名前のまま渡す（数列 k があれば、計算エンジンが項に読む）
  [String.raw`y=k_Nx`, 'y= {k_N} x'],
  // 2: 範囲の波括弧の中の絶対値
  [String.raw`y=x^2\left\{\left|x\right|\le1\right\}`, 'y=x^(2), abs(x)<=1'],
  [String.raw`y=x^2\{|x|\le1\}`, 'y=x^(2), abs(x)<=1'],
  [String.raw`y=x^2\{1\le|x|\}`, 'y=x^(2), 1<= abs(x)'],
  [String.raw`y=x^2\{|x-1|+|x|\le3\}`, 'y=x^(2), abs(x-1)+ abs(x)<=3'],
  [String.raw`y=x^2\left\{-1\le x\le1\right\}`, 'y=x^(2), -1<=x<=1'],
  // 3: 媒介変数の曲線の後ろの波括弧は、丸括弧の範囲と同じ
  [String.raw`(t^2,(1-t)^2)\left\{0\le t\le1\right\}`, '⦃(t^(2),(1-t)^(2))∣0<=t<=1⦄'],
  [String.raw`\left(u,v,uv\right)\{0\le u\le1\}\{0\le v\le2\}`, '⦃(u,v,uv)∣0<=u<=1,0<=v<=2⦄'],
  // 5: 有限集合の指示関数
  [String.raw`y=\mathbf 1_{\{0\}}(x)`, 'y= @indicator( @cases(1, x=0; 0) )'],
  [String.raw`y=\mathbf 1_{\{1,2\}}(x)`, 'y= @indicator( @cases(1, x=1∨x=2; 0) )'],
  [String.raw`z=\mathbf 1_{\{(0,0)\}}(x,y)`, 'z= @indicator( @cases(1, (x,y)∈⦃(0,0)⦄; 0) )'],
  // 条件の添字・区間・集合の名前は今までどおり
  [String.raw`y=\mathbf 1_{\{x>0\}}`, 'y= @indicator( @cases(1, x>0; 0) )'],
  [String.raw`y=\mathbf 1_{[0,1)}(x)`, 'y= @indicator( @cases(1, 0<=x<1; 0) )'],
  // 6: 点を入れた偏微分の略記は、そのまま渡す
  [String.raw`y=f_x(a_n,b_n)`, 'y=f_(x)(a_(n),b_(n))'],
]

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
for (const [latex, want] of cases) {
  let got: string
  try {
    got = latexToText(latex)
  } catch (e) {
    got = `誤り: ${(e as Error).message}`
  }
  check(latex, got, want)
}
// 集合の内包（縦棒の ∣）は、範囲の波括弧に読まない
for (const latex of [String.raw`\{x|x>0\}`, String.raw`S=\{(x,y)||x|\le1\}`, String.raw`\left\{\left(x,y\right)\mid\left|x\right|\le1\right\}`]) {
  check(latex, /∣/.test(latexToText(latex)), true)
}
// 3 の範囲の欄: 丸括弧で書いた行と同じ欄が出て、欄を変えると丸括弧の形に書き直す
const brace = String.raw`(t^2,(1-t)^2)\left\{0\le t\le1\right\}`
check('範囲の欄', paramRangeRow(brace), paramRangeRow(String.raw`(t^2,(1-t)^2)\left(0\le t\le1\right)`))
check('範囲の欄がある', paramRangeRow(brace)?.ranges, { t: ['0', '1'] })
check('欄を変えた行', withParamRanges(brace, { t: ['0', '2'] }), String.raw`(t^2,(1-t)^2)\left(0\le t\le 2\right)`)
if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latex381.test.ts: ok')
