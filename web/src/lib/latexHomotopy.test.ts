// 代数的位相・極限・弱収束の記号（homotopyText.ts）: 入力欄の LaTeX を、計算エンジンの文に
import { latexToSetText, latexToText } from './latex.ts'

const wrong: string[] = []
let cases = 0
const both = (latex: string, want: string) => {
  for (const f of [latexToSetText, latexToText]) {
    cases++
    let got: string
    try {
      got = f(latex).trim()
    } catch (e) {
      got = `誤り: ${(e as Error).message}`
    }
    if (got !== want) wrong.push(`${latex}\n    ${got}\n    は ${want} のはず`)
  }
}

// 否定
both(String.raw`S^1\not\cong S^2`, 'S^(1)≇S^(2)')
both(String.raw`S^1\ncong S^2`, 'S^(1)≇S^(2)')
both(String.raw`X\not\simeq Y`, 'X≄Y')
// 連結和（\#A は、今までどおり個数）
both(String.raw`T^2\#T^2`, 'T^(2)⋕T^(2)')
both(String.raw`\pi_1(T^2\#\mathbb{RP}^2)`, '{pi}_1(T^(2)⋕S^(2)/(x∼-x))')
both(String.raw`\#A=3`, '{count} (A) =3')
// 貼り合わせ・ファイバー積・直和
both(String.raw`D^2\cup_fS^1`, 'D^(2)∪_(f)S^(1)')
both(String.raw`H_1(D^2\cup_{S^1}D^2)`, 'H_1(D^(2)∪_(S^(1))D^(2))')
both(String.raw`\mathbb Z/6\mathbb Z\times_{\mathbb Z/2\mathbb Z}\mathbb Z/4\mathbb Z`, 'ℤ/6ℤ×_(ℤ/2ℤ)ℤ/4ℤ')
both(String.raw`S^1\coprod S^1`, 'S^(1)⨿S^(1)')
// 弱収束・帰納極限
both(String.raw`e_n\rightharpoonup0`, 'e_(n)⇀0')
both(String.raw`\varinjlim_nX_n=[0,1)`, '@colim(n) X_(n)=[0,1)')
both(String.raw`\varinjlim_n\frac1{2^n}\mathbb Z=\mathbb Z[\tfrac12]`, '@colim(n) ((1)/(2^(n)))ℤ=ℤ @gauss(((1)/(2)))')
both(String.raw`\varprojlim_n\mathbb Z/p^n\mathbb Z=\mathbb Z_p`, '@invlim(n) ℤ/p^(n)ℤ=@adic(ℤ,p)')
// 写像の列
both(String.raw`0\to\mathbb Z\xrightarrow{2}\mathbb Z\to\mathbb Z/2\mathbb Z\to0\text{ は完全}`, '@sequence(0;;ℤ;2;ℤ;;ℤ/2ℤ;;0) は完全')
// 極限の矢印は、今までどおり
both(String.raw`f(x)\to1\quad(x\to0)`, '@lim(x,0) (f(x))=1')

if (wrong.length) throw Error(`${wrong.length} / ${cases} 個が違います:\n  ${wrong.join('\n  ')}`)
console.log(`ok: 代数的位相の記号 ${cases} 個`)
