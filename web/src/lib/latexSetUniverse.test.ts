// 集合だけで作る世界（文書 31 の LF7）の書き方が、計算エンジン（core/src/views/set_of_sets/。テストは core/tests/set_universe.rs）の
// 読む文になること。実行: npm test -- latexSetUniverse
import { latexToSetText, latexToText } from './latex.ts'

let failures = 0
const R = String.raw
const run = (read: (latex: string) => string, latex: string) => {
  try {
    return read(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const check = (latex: string, want: string, read = latexToSetText) => {
  const got = run(read, latex)
  if (got === want) return
  failures++
  console.log(`NG  ${latex}\n    結果: ${got}\n    期待: ${want}`)
}

// 中身の ⊆ は、頭の「部分集合を動く」ではない（区切りの書き方 4 通り）
for (const body of [R`\left(y\subseteq x\right)`, R`,y\subseteq x`, R`:y\subseteq x`, R`\ y\subseteq x`]) {
  check(R`\forall y\in x` + body, '@forall(y∈x)y⊆x')
  check(R`\exists y\in V_3` + body, '@exists(y∈V_3)y⊆x')
}
check(R`\forall x\in M\,\exists p\in M\,\forall z\in M\left(z\in p\Leftrightarrow z\subseteq x\right)`, '@forall(x∈M)@exists(p∈M)@forall(z∈M)z∈p⇔z⊆x')
check(R`T\left(x\right):\Leftrightarrow\forall y\in x\left(y\subseteq x\right)`, 'T(x):⇔@forall(y∈x)y⊆x')
// 部分集合を動く ∀s⊆X は、冪集合の元を動く
check(R`\forall s\subseteq x\left(s\in M\right)`, '@forall(s∈{cal_P}(x))s∈M')
check(R`\exists s\subset V_3,s\in M`, '@exists(s∈{cal_P}(V_3))s∈M')
check(R`\forall x\in M\,\forall s,u\subseteq x\left(s=u\right)`, '@forall(x∈M)@forall(s∈{cal_P}(x))@forall(u∈{cal_P}(x))s=u')
check(R`\forall s\subseteq A\cup B\left(s\in M\right)`, '@forall(s∈{cal_P}(A∪B))s∈M')
// 真部分集合・⊇・言葉の条件は、今までどおり断る
for (const head of [R`\forall s\subsetneq x\left(s\in M\right)`, R`\forall s\supseteq x\left(s\in M\right)`, R`\forall C\subset P\,(\text{chain}),\exists u\in P`]) {
  check(head, '誤り: 部分集合を動く ∀・∃ は確かめられません')
}
// 集合としての数
check(R`0=\varnothing`, '0=∅')
check(R`1=\{0\}`, '1=⦃0⦄')
check(R`3=\left\{2\right\}`, '3=⦃2⦄')
check(R`3=\{0,1,2\}`, '3=⦃0,1,2⦄')
check(R`n+1=\{n\}`, 'n+1=⦃n⦄')
check(R`n+1=n\cup\{n\}`, 'n+1=n∪⦃n⦄')
check(R`\forall x\in3\left(x\subseteq3\right)`, '@forall(x∈3)x⊆3')
check(R`\exists x\in12,x=0`, '@exists(x∈12)x=0')
// 小数部分の式と、保存した行は今までどおり
check(R`0.5=\{2.5\}`, '0.5=@fracpart(2.5)')
check(R`0=\{3\}`, '0=@fracpart(3)')
check(R`x+1=\{x\}`, 'x+1=@fracpart(x)')
check(R`n+1=\{m\}`, 'n+1=@fracpart(m)')
check(R`1=\{0\}`, '1=@fracpart(0)', latexToText)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('latexSetUniverse.test.ts: ok')
