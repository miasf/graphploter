// 略した書き方の読み替え（2026-12-08 の AB2a。調べた表は「略した書き方の調査」、決めごとは Q5・Q9・Q11）。実行: npm test
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const text = (latex: string) => {
  try {
    return latexToText(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
/** 略記 a が長い形 b と同じ式になる */
const same = (name: string, a: string, b: string) => check(name, text(a), text(b))

// ---- 極限 ----
// Q5: 名前を並べた x, y → 0 は組の極限 (x, y) → (0, 0)（文書 2 の D8 を改めた）
same('Q5 x,y→0', raw`\lim_{x,y\to0}\frac{xy}{x^2+y^2+1}`, raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{xy}{x^2+y^2+1}`)
check('Q5 x,y→0 の式', text(raw`\lim_{x,y\to0}\frac{xy}{x^2+y^2+1}`), '@mlim((x,y),(0,0))((xy)/(x^(2)+y^(2)+1))')
same('Q5 x,y→(1,2)', raw`\lim_{x,y\to\left(1,2\right)}xy`, raw`\lim_{\left(x,y\right)\to\left(1,2\right)}xy`)
same('Q5 3 変数', raw`\lim_{x,y,z\to0}xyz`, raw`\lim_{(x,y,z)\to(0,0,0)}xyz`)
same('Q5 近づく先が文字', raw`\lim_{x,y\to a}xy`, raw`\lim_{(x,y)\to(a,a)}xy`)
same('Q5 ギリシャの名前', raw`\lim_{\theta,\varphi\to0}\theta\varphi`, raw`\lim_{(\theta,\varphi)\to(0,0)}\theta\varphi`)
same('Q5 縦に並べた形', raw`\lim_{\substack{x,y\to0}}xy`, raw`\lim_{(x,y)\to(0,0)}xy`)
check('Q5 片側は誤り', text(raw`\lim_{x,y\to0^+}xy`), '誤り: 多変数の極限には、片側の向き（⁺・⁻）は付けられません')
check('Q5 矢印で片側は誤り', text(raw`\lim_{x,y\downarrow0}xy`), '誤り: 多変数の極限には、片側の向き（⁺・⁻）は付けられません')
check('Q5 同じ名前', text(raw`\lim_{x,x\to0}x`), '誤り: 多変数の極限の変数が重なっています')
check('Q5 成分の数', text(raw`\lim_{x,y\to\left(0,0,0\right)}xy`).startsWith('誤り: 多変数の極限の変数の数（2）'), true)
check('Q5 4 変数', text(raw`\lim_{x,y,z,w\to0}xyzw`), '誤り: 多変数の極限は、変数 2 つか 3 つで書いてください')
// D8 の残り: x → 0, y → 0（別々に近づける形）は今までどおり誤り
check('D8 x→0, y→0 は誤りのまま', text(raw`\lim_{x\to0,y\to0}xy`), '誤り: 多変数の極限は (x, y) → (a, b) の形で書いてください')
// 1 変数の条件のカンマは今までどおり
check('1 変数の片側の条件', text(raw`\lim_{x\to2,\,2<x}x^2`), '@lim(x,2,1)x^(2)')
check('数列の極限', text(raw`\lim_{k\to\infty,\,k\in\mathbb{N}}\frac{1}{k}`), '@seqlim(k,∞)((1)/(k))')

// Q9: 日本式の片側極限 x → +0・x → −0
check('Q9 x→+0', text(raw`\lim_{x\to+0}\frac{\left|x\right|}{x}`), '@lim(x,0,1)((abs(x))/(x))')
check('Q9 x→−0', text(raw`\lim_{x\to-0}\frac{\left|x\right|}{x}`), '@lim(x,0,-1)((abs(x))/(x))')
same('Q9 x→+0 は 0^+ と同じ', raw`\lim_{x\to+0}\frac{1}{x}`, raw`\lim_{x\to0^+}\frac{1}{x}`)
check('Q9 x→a+0（今まで）', text(raw`\lim_{x\to1+0}x`), '@lim(x,1,1)x')
check('Q9 x→a−0（今まで）', text(raw`\lim_{x\to a-0}x`), '@lim(x,a,-1)x')
check('Q9 x→0+0（今まで）', text(raw`\lim_{x\to0+0}x`), '@lim(x,0,1)x')
check('Q9 +∞ は変えない', text(raw`\lim_{x\to+\infty}\frac{1}{x}`), '@lim(x,+∞)((1)/(x))')
check('Q9 向きの食い違い', text(raw`\lim_{x\to+0}x`.replace('+0', '+0^-')), '誤り: 極限の近づく向きが一致していません')

// ---- Σ・⋃・max・∃ の下の名前の並び ----
check('Σ i,j∈S', text(raw`\sum_{i,j\in\left\lbrace1,2,3\right\rbrace}ij`), '@sumset((i,j);i,j∈⦃1,2,3⦄)ij')
check('Π m,n∈S', text(raw`\prod_{m,n\in\left\lbrace1,2\right\rbrace}\left(m+n\right)`), '@prodset((m,n);m,n∈⦃1,2⦄)(m+n)')
check('⋃ i,j∈S', text(raw`\bigcup_{i,j\in\left\lbrace0,1\right\rbrace}\left\lbrace\left(x,y\right)\middle\vert\left(x-i\right)^2+\left(y-j\right)^2\le0.1\right\rbrace`),
  '@bigcup((i,j);i,j∈⦃0,1⦄)⦃(x,y)∣(x-i)^(2)+(y-j)^(2)<=0.1⦄')
check('Σ 同じ名前は略にしない（今までの誤り）', text(raw`\sum_{i,i\in S}i`).startsWith('誤り: Σ の下に'), true)
check('Σ i,j=1（今まで）', text(raw`\sum_{i,j=1}^{3}ij`), '@sum(i,1,3)@sum(j,1,3)ij')
check('Σ 1≤i<j≤n（今まで。内側の名前はエンジンが全部添字に）', text(raw`\sum_{1\le i<j\le4}ij`), '@sumset(i;1<=i<j<=4)ij')
check('max s,t∈I', text(raw`\max_{s,t\in\left[0,1\right]}\left(s-t\right)`), '@max(s,0,1)@max(t,0,1)(s-t)')
check('min s,t∈I', text(raw`\min_{s,t\in\left[0,1\right]}\left(s+t\right)`), '@min(s,0,1)@min(t,0,1)(s+t)')
check('sup 3 つ', text(raw`\sup_{a,b,c\in\left[0,1\right]}abc`), '@max(a,0,1)@max(b,0,1)@max(c,0,1)abc')
check('max 1 つ（今まで）', text(raw`\max_{t\in\left[0,1\right]}t`), '@max(t,0,1)t')
// 開いた端・無限の範囲（文書 26 の SN13）: 範囲を集合で書いた頭。\inf・\sup は別の名前のまま。閉じた有限の範囲は今までの形
check('min (0,1)', text(raw`\min_{t\in\left(0,1\right)}t`), '@min(t∈(0,1))t')
check('max [0,1)', text(raw`\max_{t\in[0,1)}t`), '@max(t∈[0,1))t')
check('inf (0,1]', text(raw`\inf_{t\in(0,1]}t`), '@inf(t∈(0,1])t')
check('sup (0,1)', text(raw`\sup_{t\in(0,1)}t`), '@sup(t∈(0,1))t')
check('inf [0,1]', text(raw`\inf_{t\in[0,1]}t`), '@min(t,0,1)t')
check('min ℝ', text(raw`\min_{t\in\mathbb{R}}t`), '@min(t∈ℝ)t')
check('min \\mathbb R', text(raw`\min_{t\in\mathbb R}t`), '@min(t∈ℝ)t')
check('sup (-∞,∞)', text(raw`\sup_{t\in\left(-\infty,\infty\right)}t`), '@sup(t∈ℝ)t')
check('min (0,∞)', text(raw`\min_{t\in\left(0,\infty\right)}t`), '@min(t∈(0,∞))t')
check('max [0,∞)', text(raw`\max_{t\in\left[0,\infty\right)}t`), '@max(t∈[0,∞))t')
check('max (-∞,0]', text(raw`\max_{t\in\left(-\infty,0\right]}t`), '@max(t∈(-∞,0])t')
check('min ℝ_{>0}', text(raw`\min_{t\in\mathbb{R}_{>0}}t`), '@min(t∈(0,∞))t')
check('min s,t∈(0,1)', text(raw`\min_{s,t\in\left(0,1\right)}st`), '@min(s∈(0,1))@min(t∈(0,1))st')
check('集合の中', text(raw`\left\{x\mid\min_{t\in\left(0,1\right)}\left(x+t\right)<1\right\}`), '⦃x∣@min(t∈(0,1))(x+t)<1⦄')
check('max 同じ名前は誤り', text(raw`\max_{t,t\in\left[0,1\right]}t`).startsWith('誤り: \\max の下には'), true)
check('∃ a,b∈I', text(raw`\exists a,b\in\left[0,1\right],x=a,y=b^2`), '@exists(a,0,1)@exists(b,0,1)x=a,y=b^(2)')
check('∀ a,b∈I', text(raw`\forall a,b\in\left[0,1\right],x\le a+b`), '@forall(a,0,1)@forall(b,0,1)x<=a+b')
check('∃ a,b∈I と括弧の中身', text(raw`\exists a,b\in\left[0,1\right]\left(x=a\land y=b\right)`), '@exists(a,0,1)@exists(b,0,1)x=a∧y=b')
check('∃ 1 つ（今まで）', text(raw`\exists a\in\left[0,1\right],x=a`), '@exists(a,0,1)x=a')
check('∃ 括弧の中の不等式は後ろの条件にしない', text(raw`\exists a\in\left[0,1\right]\left(x<a\right)`), '@exists(a,0,1)x<a')

// ---- 値の並び（Q11）----
check('Q11 x=1,2', text('x=1,2'), 'x=[1,2]')
check('Q11 x=0,±1', text(raw`x=0,\pm1`), 'x=[0,±1]')
check('Q11 x=1,2,…,5', text(raw`x=1,2,\ldots,5`), 'x=[1,2,…,5]')
check('Q11 式の値', text(raw`x^2+y^2=1,4`), 'x^(2)+y^(2)=[1,4]')
check('Q11 値に π', text(raw`x=0,\frac{\pi}{2},\pi`), 'x=[0,((pi)/(2)),pi]')
check('Q11 集合の n=1,2,3,…', text(raw`\left\lbrace\frac{1}{n}\middle\vert n=1,2,3,\ldots\right\rbrace`), '⦃((1)/(n))∣n∈ℤ,1<=n⦄')
check('Q11 集合の n=1,2,…,10', text(raw`\left\lbrace\frac{1}{n}\middle\vert n=1,2,\ldots,10\right\rbrace`), '⦃((1)/(n))∣n∈ℤ,1<=n<=10⦄')
check('Q11 集合の n=0,1,2', text(raw`\left\lbrace n^2\middle\vert n=0,1,2\right\rbrace`), '⦃n^(2)∣n∈⦃0,1,2⦄⦄')
check('Q11 集合の座標 x=1,2 とほかの条件', text(raw`\left\lbrace\left(x,y\right)\middle\vert x=1,2,0\le y\le1\right\rbrace`), '⦃(x,y)∣x∈⦃1,2⦄,0<=y<=1⦄')
// 「かつ」のまま
check('Q11 x,y=1 は「かつ」のまま', text('x,y=1'), 'x,y=1')
check('Q11 x=1,y=2 は「かつ」のまま', text('x=1,y=2'), 'x=1,y=2')
check('Q11 y=x,x≠0,±1（AB1 の ≠ の並び）', text(raw`y=x,x\ne0,\pm1`), 'y=x,x≠0,±1')
check('Q11 文字の値は並べない', text('y=x,1'), 'y=x,1')
check('Q11 1 ずつでない終わりの無い並びは、今の誤りのまま', text(raw`\left\lbrace\frac{1}{n}\middle\vert n=1,3,5,\ldots\right\rbrace`), '⦃((1)/(n))∣n=1,3,5,…⦄')
check('Q11 リスト（今まで）', text(raw`x=\left\lbrack1,\ldots,5\right\rbrack`), 'x=[1,…,5]')

// ---- 後ろの括弧（J4・H4）・1 行の場合分け（J5）・一般解（J3）----
same('J4 定義域', raw`y=x^2\ \left(0\le x\le2\right)`, raw`y=x^2,0\le x\le2`)
same('J4 空白なし', raw`y=x^2\left(0\le x\le2\right)`, raw`y=x^2,0\le x\le2`)
same('J4 括弧だけ', raw`y=x^2\ (0\le x\le2)`, raw`y=x^2,0\le x\le2`)
same('J4 分数', raw`y=\frac{1}{x}\ \left(x>0\right)`, raw`y=\frac{1}{x},x>0`)
same('J4 関数の定義', raw`f\left(x\right)=x^2\ \left(0\le x\le2\right)`, raw`f\left(x\right)=x^2,0\le x\le2`)
same('J4 ≠', raw`y=\frac{1}{x}\ \left(x\ne0\right)`, raw`y=\frac{1}{x},x\ne0`)
same('J4 文字 1 つの後', raw`y=x\left(x>0\right)`, raw`y=x,x>0`)
same('H4 媒介変数の範囲', raw`\left(\cos t,\sin t\right)\ \left(0\le t\le\pi\right)`, raw`\left\lbrace\left(\cos t,\sin t\right)\middle\vert0\le t\le\pi\right\rbrace`)
same('H4 空間の曲線', raw`\left(\cos t,\sin t,t\right)\ \left(0\le t\le4\pi\right)`, raw`\left\lbrace\left(\cos t,\sin t,t\right)\middle\vert0\le t\le4\pi\right\rbrace`)
check('H4 座標の条件は切り取り', text(raw`\left(\cos t,\sin t\right)\ \left(x>0\right)`), '(cost,sint),x>0')
same('J5 1 行の場合分け', raw`f\left(x\right)=x\ \left(x\ge0\right),\ -x\ \left(x<0\right)`, raw`f\left(x\right)=\begin{cases}x&x\ge0\\-x&x<0\end{cases}`)
check('J5 の式', text(raw`f\left(x\right)=x\ \left(x\ge0\right),\ -x\ \left(x<0\right)`), 'f(x)=@cases(x,x>=0;-x,x<0)')
same('J5 y の行', raw`y=x^2\ \left(x\ge0\right),\ 0\ \left(x<0\right)`, raw`y=\begin{cases}x^2&x\ge0\\0&x<0\end{cases}`)
same('J5 最後はそれ以外', raw`f\left(x\right)=x^2\ \left(x\ge0\right),\ -1\ \left(-1<x<0\right),\ 0`, raw`f\left(x\right)=\begin{cases}x^2&x\ge0\\-1&-1<x<0\\0&\text{otherwise}\end{cases}`)
check('J3 一般解（後ろの括弧）', text(raw`x=\frac{\pi}{2}+k\pi\ \left(k\in\mathbb{Z}\right)`), '⦃(x,y)∣x=((pi)/(2))+kpi,k∈ℤ⦄')
check('J3 一般解（カンマ）', text(raw`x=\frac{\pi}{2}+k\pi,\ k\in\mathbb{Z}`), '⦃(x,y)∣x=((pi)/(2))+kpi,k∈ℤ⦄')
check('J3 曲線の族', text(raw`y=x^n,n\in\mathbb{N}`), '⦃(x,y)∣y=x^(n),n∈ℕ⦄')
check('J3 z を使う行はそのまま', text(raw`z=x+k,k\in\mathbb{Z}`), 'z=x+k,k∈ℤ')
check('J3 座標の ∈ ℤ はそのまま', text(raw`y=x,x\in\mathbb{Z}`), 'y=x,x∈ℤ')
// 後ろの括弧にしないもの
check('括弧: 関数の名前の引数', text(raw`\operatorname{locus}\left(M,t,t\in\mathbb{R}\right)`), '@locus(M,t,t∈ℝ)')
check('括弧: \\neg の後', text(raw`x^2+y^2\le4\land\neg\left(z>1\right)`), 'x^(2)+y^(2)<=4∧¬(z>1)')
check('括弧: 掛け算', text(raw`y=\left(x-1\right)\left(x+1\right)`), 'y=(x-1)(x+1)')
check('括弧: 続けて書いた名前', text('@cases(1,for<0;2)'), '@cases(1,for<0;2)')
check('括弧: 場合分けにならない並び', text(raw`y=x\ \left(x>0\right),\ 1`).startsWith('y=x(x>0),1'), true)

// ---- 記号 ----
check('J8 組合せ', text(raw`{}_5\mathrm{C}_2`), 'nCr(5,2)')
check('J8 順列', text(raw`{}_5\mathrm{P}_2`), 'nPr(5,2)')
check('J8 重複組合せ', text(raw`{}_3\mathrm{H}_2`), 'nCr((3)+(2)-1,2)')
check('J8 斜体', text(raw`{}_5C_2`), 'nCr(5,2)')
check('J8 {} なし', text(raw`_5C_2`), 'nCr(5,2)')
check('J8 文字', text(raw`{}_{n}\mathrm{C}_{r}`), 'nCr(n,r)')
check('J8 式の中', text(raw`y={}_4\mathrm{C}_2x`), 'y=nCr(4,2)x')
check('J11 転置', text(raw`{}^t\!A`), '(A)^(T)')
check('J11 転置（大文字）', text(raw`{}^{T}A`), '(A)^(T)')
check('J11 転置の行列式', text(raw`\det\left({}^tA\right)`), '@det((A)^(T))')
check('添字（今まで）', text('w_{2}'), 'w_2')
check('n 進法', text(raw`1011_{(2)}+12_3`), '11+5')
check('n 進法の小数', text(raw`0.11_{(2)}`), '((3)/(4))')
check('n 進法の桁', text(raw`12_{(2)}`), '誤り: 2 進法の数に使える数字は 0〜1 です')
check('n 進法（丸括弧）', text(raw`(1011)_2+(17)_8`), '(11)+(15)')
check('n 進法（丸括弧の小数）', text(raw`(0.101)_2`), '((5)/(8))')
check('16 進法（丸括弧）', text(raw`(1F)_{16}=\left(FF\right)_{16}`), '(31)=(255)')
check('n 進法でない（下降階乗）', text(raw`(10)_3+(12)_2+(5)_2`), '@falling(10,3)+@falling(12,2)+@falling(5,2)')
check('n 進法でない（文字の後ろ）', text('x_{2}'), 'x_2')
check('添字の誤り（今まで）', text('_2'), '誤り: 添字は文字の後ろに付けてください（例: w₂）')
check('A16 ℝ_{>0}', text(raw`x\in\mathbb{R}_{>0}`), 'x∈(0,∞)')
check('A16 ℝ_{≥0}', text(raw`x\in\mathbb{R}_{\ge0}`), 'x∈[0,∞)')
check('A16 ℝ_{≤−1}', text(raw`x\in\mathbb{R}_{\le-1}`), 'x∈(-∞,-1]')
check('A16 ℝ^+', text(raw`x\in\mathbb{R}^+`), 'x∈(0,∞)')
check('A16 ℝ^{-}', text(raw`x\in\mathbb{R}^{-}`), 'x∈(-∞,0)')
check('A16 ℤ_{≥0}', text(raw`x\in\mathbb{Z}_{\ge0}`), 'x∈(ℤ∩[0,∞))')
check('A16 ℤ^+', text(raw`x\in\mathbb{Z}^+`), 'x∈(ℤ∩(0,∞))')
check('J12 ℕ_0', text(raw`x\in\mathbb{N}_0`), 'x∈(ℤ∩[0,∞))')
check('A16 集合の中', text(raw`\left\lbrace x\middle\vert x\in\mathbb{R}_{>0}\right\rbrace`), '⦃x∣x∈(0,∞)⦄')
check('A16 直積', text(raw`\left(x,y\right)\in\mathbb{Z}_{\ge0}\times\mathbb{Z}_{\ge0}`), '(x,y)∈(ℤ∩[0,∞))×(ℤ∩[0,∞))')
check('B6 ℤ^2', text(raw`\left(x,y\right)\in\mathbb{Z}^2`), '(x,y)∈ℤ×ℤ')
check('B6 ℕ^3', text(raw`\left(x,y,z\right)\in\mathbb{N}^3`), '(x,y,z)∈ℕ×ℕ×ℕ')
check('B6 [0,1]^2（今まで）', text(raw`\left(x,y\right)\in\left[0,1\right]^2`), '(x,y)∈[0,1]×[0,1]')
check('B6 ℝ^2（今まで）', text(raw`\left(x,y\right)\in\mathbb{R}^2`), '(x,y)∈[-∞,∞]×[-∞,∞]')
check('ℝ（今まで）', text(raw`x\in\mathbb{R}`), 'x∈ℝ')

// ---- 直した不具合 ----
check('J13 集合の中の合同式', text(raw`\left\lbrace\left(x,y\right)\middle\vert x\equiv y\pmod{3},0\le x,y\le5\right\rbrace`), '⦃(x,y)∣mod((x)-(y),3)=0,0<=x<=5,0<=y<=5⦄')
check('J13 括弧なしの法', text(raw`\left\lbrace\left(x,y\right)\middle\vert x\equiv y\pmod3,0\le x,y\le5\right\rbrace`), '⦃(x,y)∣mod((x)-(y),3)=0,0<=x<=5,0<=y<=5⦄')
check('J13 = で書いた合同式', text(raw`\arg(zw)=\arg z+\arg w\pmod{2\pi}`).replace(/\s+/g, ''), 'mod((arg(zw))-(argz+argw),2pi)=0')
check('J13 行（今まで）', text(raw`x\equiv1\pmod{3}`), 'mod((x)-(1),3)=0')
check('J13 行と条件', text(raw`x\equiv y\pmod{2},x>0`), 'mod((x)-(y),2)=0,x>0')
check('有限集合の直積', text(raw`\sum_{\left(m,n\right)\in\left\lbrace1,2\right\rbrace\times\left\lbrace1,2\right\rbrace}mn`), '@sumset((m,n);(m,n)∈⦃1,2⦄×⦃1,2⦄)mn')
check('有限集合の直積（\\left なし）', text(raw`\left(x,y\right)\in\{1,2\}\times\{3,4\}`), '(x,y)∈⦃1,2⦄×⦃3,4⦄')
check('組の × は組のまま', text(raw`\left(1,2\right)\times\left(3,4\right)`), '(1,2)×(3,4)')

// ---- 今動いているもの ----
check('0<x,y<1', text(raw`\left\lbrace\left(x,y\right)\middle\vert0<x,y<1\right\rbrace`), '⦃(x,y)∣0<x<1,0<y<1⦄')
check('連鎖', text('0<x<y<1'), '0<x<y<1')
check('等式の連鎖', text('x=y=z'), 'x=y=z')
check('±', text(raw`y=\pm\sqrt{1-x^2}`), 'y=±sqrt(1-x^(2))')
check('sin^{-1}', text(raw`\sin^{-1}x`), 'arcsinx')
check('整数の像', text(raw`\left\lbrace k\pi\middle\vert k\in\mathbb{Z}\right\rbrace`), '⦃kpi∣k∈ℤ⦄')
check('a=1（スライダー）', text('a=1'), 'a=1')
check('点', text(raw`A=\left(1,2\right)`), 'A=(1,2)')
// 波括弧の並びの定義の行は有限集合の印 ⦃…⦄。計算エンジンは式の位置では v=(1,2,3) と同じベクトルに読む（文書 13 の FN0・D2）
check('ベクトルの波括弧', text(raw`v=\left\lbrace1,2,3\right\rbrace`), 'v=⦃1,2,3⦄')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexAbbrev: すべて成功')
