// 自分で決めた演算の宣言の変換と、行の名前（文書 43 の OP1〜OP3）。計算の答えは core/tests/operations.rs
import { latexToSetText, latexToText } from './latex.ts'
import { operationDefinition } from './operationText.ts'

let failures = 0
const R = String.raw
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const read = (latex: string, of = latexToSetText) => {
  try {
    return flat(of(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const row = (latex: string, want: string, name: string | null) => {
  for (const convert of [latexToSetText, latexToText]) check(latex, read(latex, convert), want)
  check(`${latex} の名前`, operationDefinition(want), name)
}

// 同じ演算の、いろいろな宣言
row(R`x\star y=x+y+xy`, 'x⋆y=x+y+xy', '⋆')
row(R`x\star y:=x+y+xy`, 'x⋆y=x+y+xy', '⋆')
row(R`x\star y=x+y+xy\quad(x,y\in\mathbb{R})`, 'x⋆y=x+y+xy, x,y∈ℝ', '⋆')
row(R`\forall x,y\in\mathbb{R}\ x\star y=x+y+xy`, '@forall(x) @forall(y) x⋆y=x+y+xy', '⋆')
row(R`\star\left(x,y\right)=x+y+xy`, '⋆(x,y)=x+y+xy', '⋆')
row(R`\star:\mathbb{R}\times\mathbb{R}\to\mathbb{R},\ (x,y)\mapsto x+y+xy`, '@op(⋆;ℝ×ℝ;ℝ)x⋆y=x+y+xy', '⋆')
row(R`\star\colon\mathbb{R}\times\mathbb{R}\to\mathbb{R},\ x\star y=x+y+xy`, '@op(⋆;ℝ×ℝ;ℝ)x⋆y=x+y+xy', '⋆')
row(R`\star:\mathbb{R}\times\mathbb{R}\rightarrow\mathbb{R},\ \star(x,y)=x+y+xy`, '@op(⋆;ℝ×ℝ;ℝ)x⋆y=x+y+xy', '⋆')
row(R`\star:\mathbb{R}\times\mathbb{R}\to\mathbb{R}`, '@op(⋆;ℝ×ℝ;ℝ)', '⋆')
// 台の名前・ほかの記号
row(R`\star_G:G\times G\to G,\ (x,y)\mapsto x+y`, '@op(⋆_(G);G×G;G)x⋆_(G)y=x+y', 'G⋆')
row(R`a+_Kb=a+b+1`, 'a+_(K)b=a+b+1', 'K+')
row(R`x\bullet y=x+2y`, 'x•y=x+2y', '•')
row(R`x\diamond y=x+2y`, 'x⋄y=x+2y', '⋄')
row(R`x\ominus y=x+2y`, 'x⊖y=x+2y', '⊖')
row(R`x\operatorname{op}y=x+2y`, 'x {op} y=x+2y', 'op')
row(R`a^{\ast}=1-a`, 'a^(∗)=1-a', '∗')
row(R`A\star B=AB-BA`, 'A⋆B=AB-BA', '⋆')
row(R`(a,b)\star(c,d)=(ac,ad+b)`, '(a,b)⋆(c,d)=(ac,ad+b)', '⋆')
// 宣言でない行
row(R`x\star y=y\star x`, 'x⋆y=y⋆x', null)
row(R`x\star x=3`, 'x⋆x=3', null)
row(R`x\oplus y=1`, 'x⊕y=1', null)
row(R`A\triangle B=B\setminus A`, 'A△B=B∖A', null)
row(R`\forall x,y\in\mathbb{R}\ x\oplus y=x+y-2xy`, '@forall(x) @forall(y) x⊕y=x+y-2xy', null)
// 台が開区間なら、波括弧の並びと区別する印の空白（計算エンジンは、印の無い (0,1) を {0,1} と読む）
check('開区間の台', read(R`M=\left(\left(-1,1\right),\star\right)`), 'M=(( -1,1),⋆)')
check('並べた台', read(R`M=\left(\left\{-1,1\right\},\star\right)`), 'M=(⦃-1,1⦄,⋆)')
check('点の組は変えない', read(R`M=\left(\left(0,1\right),\left(2,3\right)\right)`), 'M=((0,1),(2,3))')
check('書き方の案内', read(R`\star:\mathbb{R}\times\mathbb{R}\to\mathbb{R},\ x`).includes('演算の宣言は'), true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexOperations: ok')
