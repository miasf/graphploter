// 同じ文字に重ねた条件 ∀a>0, a≠1 は、範囲を狭める（latex.ts の sameLetterRange）。後ろに文が続かなければ、その条件が文
import { latexToText } from './latex.ts'

const R = String.raw
const tight = (s: string | null) => (s ?? '').replace(/\s+/g, '')
for (const [latex, want] of [
  [R`\forall a>0,a\ne1\ \forall b>0\ a^{\log_ab}=b`, '@forall(a∈(0,∞)∖⦃1⦄)@forall(b∈(0,∞))a^(@logbase(a)b)=b'],
  [R`\forall a>0\ (a\ne1)\ \log_aa=1`, '@forall(a∈(0,∞)∖⦃1⦄)@logbase(a)a=1'],
  [R`\forall a,b>0,a\ne1\ a^{\log_ab}=b`, '@forall(a∈(0,∞)∖⦃1⦄)@forall(b∈(0,∞))a^(@logbase(a)b)=b'],
  [R`\forall x\ne0,x\ne1\ x(x-1)\ne0`, '@forall(x∈ℝ∖⦃0⦄∖⦃1⦄)x(x-1)≠0'],
  [R`\forall n\in\mathbb Z,n\ne0\ n^2\ge1`, '@forall(n∈ℤ∖⦃0⦄)n^(2)>=1'],
  [R`\forall x>0,x<1\ x^2<x`, '@forall(x∈(0,1))x^(2)<x'],
  [R`\exists x>0,x\ne1,\ x^2=x`, '@exists(x∈(0,∞)∖⦃1⦄)x^(2)=x'],
  // 条件そのものが文
  [R`\forall x>0,\ x\ne0`, '@forall(x∈(0,∞))x≠0'],
  [R`\forall x>0,\ x>-1\Rightarrow x^2>0`, '@forall(x∈(0,∞))x>-1⇒x^(2)>0'],
  [R`\forall x>0,\ x<1\lor x\ge1`, '@forall(x∈(0,∞))x<1∨x>=1'],
  [R`(\forall x\in\mathbb R,\ x\le3)\land 1<2`, '(@forall(x)x<=3)∧1<2'],
  [R`\forall a>0\ (a+1)^2>1`, '@forall(a∈(0,∞))(a+1)^(2)>1'],
] as const) {
  const got = tight(latexToText(latex))
  if (got !== want) throw new Error(`${latex}: ${got} → ${want}`)
}
console.log('narrowedRange: ok')
