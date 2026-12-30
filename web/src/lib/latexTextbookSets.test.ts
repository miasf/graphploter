// 教科書の集合の作り方（文書 34 の NS6・NS7）の書き方が、計算エンジン（core/src/textbook.rs。テストは core/tests/textbook_*.rs）の
// 読む文になること。実行: npm test -- latexTextbookSets
import { latexToSetText, latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const bare = (text: string) => text.replace(/\s+/g, '')
const R = String.raw

// 保存した行の文・新しく打った行の文（同じなら省く）
for (const [latex, saved, typed] of [
  // 終わりの無い列挙。… の書き方はどれでも同じ
  [R`\{1,2,3,\dots\}`, '⦃1,2,3,…⦄'],
  [R`\left\{1,2,3,\ldots\right\}`, '⦃1,2,3,…⦄'],
  [R`A=\{1,2,3,\cdots\}`, 'A=⦃1,2,3,…⦄', 'A=(⦃1,2,3,…⦄)'],
  [R`A=\left\lbrace1,2,3,…\right\rbrace`, 'A=⦃1,2,3,…⦄', 'A=(⦃1,2,3,…⦄)'],
  [R`\{\dots,-1,0,1,\dots\}`, '⦃…,-1,0,1,…⦄'],
  [R`\{\dots,3,4,5\}`, '⦃…,3,4,5⦄'],
  [R`\{0,\pm1,\pm2,\dots\}`, '⦃0,±1,±2,…⦄'],
  [R`\{\frac12,\frac32,\frac52,\dots\}`, '⦃((1)/(2)),((3)/(2)),((5)/(2)),…⦄'],
  [R`7\in\{1,2,3,\dots\}`, '7∈⦃1,2,3,…⦄'],
  [R`\forall n\in\{0,1,2,\dots\},\ n\ge0`, '@forall(n∈⦃0,1,2,…⦄)n>=0'],
  // 関係の記号 ≈・≅・≃ と、下付きの類
  [R`(a,b)\cong(c,d)\iff ad=bc`, '(a,b)≅(c,d)⇔ad=bc'],
  [R`(a,b)\simeq(c,d)`, '(a,b)≃(c,d)'],
  [R`[(1,2)]_{\approx}=[(3,6)]_\approx`, '@class((1,2),≈)=@class((3,6),≈)'],
  [R`[(1,3)]=[(2,4)]`, '@gauss((1,3))=@gauss((2,4))'],
  // 合同の左辺は、⇔・⇒ より前へは広がらない
  [R`a\sim b\iff a\equiv b\pmod{3}`, 'a∼b⇔mod((a)-(b),3)=0'],
  [R`x\equiv1\pmod4\Rightarrow x\equiv1\pmod2`, 'mod((x)-(1),4)=0⇒mod((x)-(1),2)=0'],
  // 引数を組で書いた関数と、プライムの付いた文字を動かす ∀
  [R`M((a,b),(c,d))=(ac+bd,ad+bc)`, 'M((a,b),(c,d))=(ac+bd,ad+bc)'],
  [R`M\left(\left(1,3\right),\left(2,5\right)\right)`, 'M((1,3),(2,5))'],
  [R`\forall a,b,a',b'\in\mathbb N,\ a+b'=b+a'`, '@forall(a∈ℕ)@forall(b∈ℕ)@forall({aʹ}∈ℕ)@forall({bʹ}∈ℕ)a+{bʹ}=b+{aʹ}'],
  [R`\forall a,a^{\prime}\in\mathbb N,\ a=a^\prime`, '@forall(a∈ℕ)@forall({aʹ}∈ℕ)a={aʹ}'],
  // f'' は関数の微分で、∀ で動かす文字 f'' ではない
  [R`\forall x\ f''(x)=-f(x)`, `@forall(x)f''(x)=-f(x)`],
  [R`\forall t\ g'\left(t\right)=0`, `@forall(t)g'(t)=0`],
  [R`\exists x'\in A,\ x'>x_1`, '@exists({xʹ}∈A){xʹ}>x_1'],
  [R`\forall x\in\mathbb R,\ f'(x)>0`, "@forall(x)f'(x)>0"],
  // 括弧で囲った量化の頭
  [R`(\forall x\in A)(\exists y\in A)(x<y)`, '@forall(x∈A)@exists(y∈A)x<y'],
  [R`\left(\forall x\in A\right)\left(x>0\right)`, '@forall(x∈A)x>0'],
  // 多項式の剰余環
  [R`R=\mathbb R[X]/(X^2+1)`, 'R=ℝ@gauss(X)/(X^(2)+1)'],
  [R`R=\mathbb{Q}\left[x\right]/\left\langle x^3-2\right\rangle`, 'R=ℚ@gauss(x)/(x^(3)-2)'],
  [R`[X]^2=[-1]`, '@gauss(X)^(2)=@gauss(-1)'],
  // 始めの元と閉じている演算
  [R`\bigcap\{K\subseteq\mathbb R\mid1\in K,\ \forall x,y\in K\,(x-y\in K)\}`, '@capof⦃K⊆ℝ∣1∈K,@forall(x∈K)@forall(y∈K)x-y∈K⦄'],
  // 数列の関係
  [R`(a_n)\sim(b_n)\iff\lim_{n\to\infty}(a_n-b_n)=0`, '(a_(n))∼(b_(n))⇔@lim(n,∞)(a_(n)-b_(n))=0'],
  [R`(a_n)\in\mathbb Q^{\mathbb N}`, '(a_(n))∈ℚ^(ℕ)'],
  // 終わりのある並びは今までどおり
  [R`A=\{1,2,\dots,5\}`, 'A=⦃1,2,3,4,5⦄', 'A=(⦃1,2,3,4,5⦄)'],
  [R`A_n=\{1,2,\dots,n\}`, 'A_(n)=⦃j∣(j∈ℤ)∧(1<=j<=n)⦄'],
] as const) {
  check(`保存 ${latex}`, bare(latexToText(latex)), saved)
  check(`新しい ${latex}`, bare(latexToSetText(latex)), typed ?? saved)
}

// ほかの行に渡す定義の行の名前（計算する前・隠した行でも分かるように）
for (const [latex, name] of [
  [R`M((a,b),(c,d))=(ac+bd,ad+bc)`, 'M'],
  [R`S(k,(a,b))=(ka,kb)`, 'S'],
  [R`(a_n)\sim(b_n)\iff\lim_{n\to\infty}(a_n-b_n)=0`, '∼'],
  [R`S=\mathbb Q^{\mathbb N}`, 'S'],
  [R`R=\mathbb R[X]/(X^2+1)`, 'R'],
  [R`M((1,3),(2,5))`, null],
  [R`M((1,3),(2,5))=(17,11)`, null],
  [R`(a_n)\sim(b_n)`, null],
  [R`[X]^2=[-1]`, null],
] as const) {
  check(`名前 ${latex}`, viewDefinitionName(latexToSetText(latex)), name)
}

if (failures > 0) throw new Error(`${failures} 件が違う`)
console.log('ok')
