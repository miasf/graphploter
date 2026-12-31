// 数論の記号と漸近の記法の読み（latex.ts。文書 36 の RG3）と、φ(n) を角度と取り違えないこと（coords.ts）のテスト。実行: npm test -- landau
import { latexToText } from './latex.ts'
import { autoCoord } from './coords.ts'

const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const text = (latex: string) => latexToText(latex).replace(/\s+/g, ' ').trim()

const rows: [string, string][] = [
  // 素数の個数と π·x
  [R`\pi_{\mathbb P}(100)`, 'primepi (100)'],
  [R`y=\pi_{\mathbb{P}}\left(x\right)`, 'y= primepi (x)'],
  [R`\pi(x)`, 'pi (x)'],
  // ルジャンドル・ヤコビの記号は、印を付けたときと、分母を法とする合同式の中だけ
  [R`\left(\frac{3}{7}\right)_{\mathrm{L}}`, 'legendreSymbol (3,7)'],
  [R`\left(\frac{3}{7}\right)_L`, 'legendreSymbol (3,7)'],
  [R`\left(\frac{4}{15}\right)_{J}`, 'jacobiSymbol (4,15)'],
  [R`\left(\frac27\right)_{\mathrm J}+1`, 'jacobiSymbol (2,7)+1'],
  [R`\left(\frac{3}{7}\right)`, '(((3)/(7)))'],
  [R`\left(\frac{3}{7}\right)^2`, '(((3)/(7)))^(2)'],
  [R`\left(\frac{3}{7}\right)\equiv3^3\pmod7`, 'mod(( legendreSymbol (3,7))-(3^(3)),7)=0'],
  [R`\left(\frac{a}{p}\right)\equiv1\pmod{p}`, 'mod(( legendreSymbol (a,p))-(1),p)=0'],
  // 漸近の記法: 向きの書き方
  [R`\sin x=O(x)\ (x\to0)`, '@toward(x,0)sin x=O(x)'],
  [R`\sin x=O\left(x\right)\left(x\to0\right)`, '@toward(x,0)sin x=O(x)'],
  [R`\sin x=x+o(x^2),\ x\to0`, '@toward(x,0)sin x=x+o(x^(2))'],
  [R`\sin x=x+o(x^2)\quad\text{as }x\to0`, '@toward(x,0)sin x=x+o(x^(2))'],
  [R`\sqrt x=o(1)\ (x\to+0)`, '@toward(x,0,1)sqrt(x)=o(1)'],
  [R`f(x)=\Theta(x^2)\ (x\to\infty)`, '@toward(x,∞)f(x)={Theta} (x^(2))'],
  [R`x^3\in\mathcal{O}(x^2)\ (x\to0)`, '@toward(x,0)x^(3)=O(x^(2))'],
  [R`x\ll x^2\ (x\to\infty)`, '@toward(x,∞)@ll((x),(x^(2)))'],
  // Σ・∫ のある主張と、素数の個数の記号（文書 36 の RG9）
  [R`\sum_{n\le x}\frac1n=\ln x+O(1)\ (x\to\infty)`, '@toward(x,∞)@sumset(n; n<=x) ((1)/(n))=ln x+O(1)'],
  [R`\sum_{p\le x}\ln p=x+o(x),\ x\to\infty`, '@toward(x,∞)@sumset(p; p<=x) ln p=x+o(x)'],
  [R`\pi_{\mathbb P}(x)\sim\frac{x}{\ln x}\ (x\to\infty)`, '@asymp(x,∞,(primepi (x)),(((x)/(ln x))))'],
  [R`\pi_{\mathbb P}(x)=O(x)\ (x\to\infty)`, '@toward(x,∞)primepi (x)=O(x)'],
  [R`n\ll n^2`, '@ll((n),(n^(2)))'],
  // 前からある読みは変えない
  [R`\sin x\sim x\quad(x\to0)`, '@asymp(x,0,(sin x),(x))'],
  [R`\sin x\sim x,\ x\to0`, '@asymp(x,0,(sin x),(x))'],
  [R`x\sim y`, 'x∼y'],
  [R`n!=O(n^n)`, 'n!=O(n^(n))'],
  [R`a_n\to a`, '@tends((a_(n)),(a))'],
]
for (const [latex, want] of rows) {
  check(latex, text(latex), want)
}

// 法と分母が違う合同式の分数は、分数のまま
check('分母が法でない', text(R`\left(\frac{6}{3}\right)\equiv2\pmod7`).includes('legendre'), false)

// φ(n) の φ は座標でない。角度の φ・θ があれば、今までどおり
const kind = (latex: string, flat = false) => autoCoord(latexToText(latex), flat, new Set())?.kind ?? null
check('Σφ(d) = 12', kind(R`\sum_{d\mid 12}\varphi(d)=12`), null)
check('y = φ(12)x', kind(R`y=\varphi(12)x`), null)
check('2D の y = φ(12)x', kind(R`y=\varphi(12)x`, true), null)
check('φ(φ(n)) = 2', kind(R`\varphi(\varphi(n))=2`), null)
check('ρ = φ(2)', kind(R`\rho=\varphi(2)`), 'sphere')
check('ρ = φ', kind(R`\rho=\varphi`), 'sphere')
check('z = φ(x)', kind(R`z=\varphi(x)`), 'sphere')

if (failures > 0) throw new Error(`${failures} 件が期待と違う`)
console.log('landau.test.ts: ok')
