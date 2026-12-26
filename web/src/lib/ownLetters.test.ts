// 組み込みの記号と同じ字の定義・1 行に並べた定義（画面の側。計算は core/tests/own_letters.rs）。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { definedNames } from './manyDefinitions.ts'
import { nameLatex, nameText } from './names.ts'
import { functionDefinitionName } from './params.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const text = (latex: string, convert = latexToText) => {
  try {
    return convert(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}

// ---- 番号・文字の付いた射影 ----
for (const convert of [latexToText, latexToSetText]) {
  check('π₁', text(raw`\pi_1(x,y)=x`, convert), '{pi}_1(x,y)=x')
  check('π₂ の像', text(raw`\pi_{2}\left(A\right)`, convert), '{pi}_2(A)')
  check('π_X', text(raw`\pi_X(x,y)=x`, convert), '{pi_X}(x,y)=x')
  check('番号の無い π は今まで', text(raw`2\pi+\sin\pi`, convert), '2pi+sinpi')
  check('素数の個数は今まで', text(raw`\pi_{\mathbb P}(10)`, convert), 'primepi(10)')
}
check('π₁ の LaTeX', [nameLatex('pi1'), nameLatex('pi_X'), nameLatex('pi')], [raw`\pi_{1}`, raw`\pi_{X}`, raw`\pi`])
check('π₁ の字', [nameText('pi1'), nameText('pi')], ['π₁', 'π'])

// ---- 組み込みの記号と同じ字の定義の名前 ----
for (const [latex, name] of [
  [raw`\pi(x,y)=x`, 'pi'],
  [raw`\pi\left(p,q\right)=p+q`, 'pi'],
  [raw`\Gamma(t)=(\cos t,\sin t)`, 'Gamma'],
  [raw`\zeta(x)=x+1`, 'zeta'],
  [raw`\delta(x,y)=\left|x-y\right|`, 'delta'],
  [raw`e(t)=(\cos t,\sin t)`, 'e'],
  [raw`i(x)=x`, 'i'],
  [raw`\pi_1(x,y)=x`, 'pi1'],
  // 右辺が引数を使わない・自分自身を使う行は、方程式
  [raw`\pi(x)=3`, null],
  [raw`\Gamma(x)=6`, null],
  [raw`\Gamma(x)=x\,\Gamma(x-1)`, null],
  [raw`\zeta(s)=0`, null],
  [raw`\pi(x+1)=x`, null],
] as const) check(`定義の名前 ${latex}`, functionDefinitionName(latexToText(latex)), name)

// ---- 1 行に並べた定義 ----
for (const [latex, names] of [
  [raw`p=0.99,\quad q=0.01`, ['p', 'q']],
  [raw`a=(1,2),\ b=(3,4)`, ['a', 'b']],
  [raw`\alpha=1,\ \beta=2`, ['alpha', 'beta']],
  [raw`f(x)=x^2,\ g(x)=x^3`, ['f', 'g']],
  [raw`\gamma=1,\ \sigma=2`, ['gamma', 'sigma']],
  [raw`\pi(x,y)=x,\ \Gamma(t)=t^2`, ['pi', 'Gamma']],
  [raw`u=(1,2),\ v=(3,4),\ w=(5,6)`, ['u', 'v', 'w']],
  [raw`\pi_1(x,y)=x,\ \pi_2(x,y)=y`, ['pi1', 'pi2']],
  [raw`r_1=1,\ r_2=2,\ r_3=3`, ['r1', 'r2', 'r3']],
  [raw`\mathrm{A}(1,2),\ \mathrm{B}(3,4)`, ['A', 'B']],
  // 並べた定義でない行
  [raw`x=1,\ y=2`, []],
  [raw`a=1`, []],
  [raw`a=1,\ x=2`, []],
  [raw`a=1,\ a=2`, []],
  [raw`y'=x,\ y(0)=1`, []],
  [raw`a_{n+1}=2a_n,\ a_1=1`, []],
  [raw`f(x)=x^2,\ x>0`, []],
  [raw`x=\cos t,\ y=\sin t`, []],
  [raw`u=x+y,\ v=x-y`, []],
  [raw`a=1,\ b<2`, []],
  [raw`f(1)=2,\ f(2)=3`, []],
  [raw`A=\{1,2\}`, []],
] as const) check(`並べた定義 ${latex}`, definedNames(latexToText(latex)), names)
check('並べた点', text(raw`\mathrm{A}(1,2),\ \mathrm{B}(3,4)`), 'A=(1,2),B=(3,4)')

if (failures > 0) {
  console.log(`${failures} 件の NG`)
  process.exit(1)
}
console.log('ownLetters: OK')
