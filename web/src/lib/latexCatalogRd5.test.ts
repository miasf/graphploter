// 文書 21（docs/plan-catalog-reading.md）の RD5: 数・並び・集合の書き方の「LaTeX → 計算エンジンの文」。
// 意味（値・図）は core/tests/catalog_reading_rd5.rs が、ここの文字列で確かめる。
// 実行: node --experimental-strip-types --no-warnings web/src/lib/latexCatalogRd5.test.ts
import { latexToText, regionsUsed, inlineRegions } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** 誤りなら文、通れば null */
function message(latex: string): string | null {
  try {
    latexToText(latex)
    return null
  } catch (e) {
    return (e as Error).message
  }
}

const cases: [string, string][] = [
  // 循環小数の点（EL7 の上線と同じ文。点はくり返しの最初と最後の数字）
  [String.raw`0.\dot{3}`, '0. conj(3)'],
  [String.raw`0.\dot3`, '0. conj(3)'],
  [String.raw`0.\dot{1}4\dot{2}`, '0. conj(142)'],
  [String.raw`0.\dot{1}\dot{2}`, '0. conj(12)'],
  [String.raw`0.1\dot{6}`, '0.1 conj(6)'],
  [String.raw`1.2\dot{3}`, '1.2 conj(3)'],
  [String.raw`0.\overline{3}`, '0. conj(3)'],
  // 時間の導関数の \dot は今のまま
  [String.raw`\dot{x}=-x`, "x'=-x"],
  // 帯分数（整数のすぐ後ろの、整数どうしの分数）。ほかは今のまま積
  [String.raw`2\frac{1}{3}`, '@mixed(2,1,3)'],
  [String.raw`2\frac13`, '@mixed(2,1,3)'],
  [String.raw`x-2\frac{1}{3}`, 'x- @mixed(2,1,3)'],
  [String.raw`2\frac{x}{3}`, '2((x)/(3))'],
  [String.raw`x^2\frac{1}{3}`, 'x^(2)((1)/(3))'],
  [String.raw`2.5\frac{1}{3}`, '2.5((1)/(3))'],
  [String.raw`a_2\frac{1}{3}`, 'a_2((1)/(3))'],
  // 角の単位 rad
  [String.raw`90^\circ = \frac{\pi}{2}\;\mathrm{rad}`, '90^(°)=((pi)/(2))'],
  [String.raw`\mathrm{rad}`, '1'],
  // 小数部分 \{x\}（中身が 1 つの項のときだけ）
  [String.raw`\{2.7\}`, '@fracpart(2.7)'],
  [String.raw`y=\{x\}`, 'y= @fracpart(x)'],
  [String.raw`y=\left\{2x\right\}`, 'y= @fracpart(2x)'],
  [String.raw`2\{3(x+1)+1\}`, '2(3(x+1)+1)'],
  [String.raw`\{(x+1)(x+2)\}^2`, '((x+1)(x+2))^(2)'],
  [String.raw`\{1,2,3\}`, '(1,2,3)'],
  [String.raw`x\in\{1\}`, 'x∈⦃1⦄'],
  [String.raw`A=\{5\}`, 'A=(5)'],
  // ガウス記号 [x]（式の中の、要素が 1 つの角括弧）
  [String.raw`y=[x]`, 'y= @gauss(x)'],
  [String.raw`y=2[x]+1`, 'y=2 @gauss(x) +1'],
  [String.raw`y=\left[\frac{x}{2}\right]`, 'y= @gauss(((x)/(2)))'],
  [String.raw`[2.7]+1`, '@gauss(2.7) +1'],
  [String.raw`[x]`, '[x]'],
  [String.raw`[1,2,3]`, '[1,2,3]'],
  [String.raw`x\in[0,1]`, 'x∈[0,1]'],
  [String.raw`[x^2]_0^1`, '@evaldiff(x^(2),0,1)'],
  [String.raw`[1;2,2]`, '[1;2,2]'],
  [String.raw`y=2[(x+1)^2+1]`, 'y=2[(x+1)^(2)+1]'],
  [String.raw`y=[x+0.5]`, 'y= @gauss(x+0.5)'],
  [String.raw`\left[x+1\right]^2`, '[x+1]^(2)'],
  [String.raw`f^{-1}[A]`, 'f^(-1)[A]'],
  [String.raw`\sin^{2}\left\lbrace x\right\rbrace`, 'sin ^(2)(x)'],
  // 大きさを指定した括弧は括弧の重ね（ガウス記号・小数部分と読まない）。評価・集合・リストは今のまま
  [String.raw`\bigl\{ 2 \bigl[ x + (y - 1)^2 \bigr] \bigr\}`, '(2(x+(y-1)^(2)))'],
  [String.raw`y=\Bigl[ \sin(x) \Bigr]`, 'y=( sin (x))'],
  [String.raw`\Bigl[t^2+x\Bigr]_{t=1}^{t=x}`, '@evaldiff(t^(2)+x,1,x,t)'],
  [String.raw`\bigl\{(x,y)\bigm| x<1\bigr\}`, '⦃(x,y)∣x<1⦄'],
  [String.raw`x\in\bigl\{1\bigr\}`, 'x∈⦃1⦄'],
  [String.raw`\bigl[1,2\bigr]`, '[1,2]'],
  // 点の並び（計算エンジンが「点 × n」に読む）
  [String.raw`[(0,0,0), (1,1,1), (2,0.5,-1), (3,-1,0.5)]`, '[(0,0,0),(1,1,1),(2,0.5,-1),(3,-1,0.5)]'],
  // 区間の直積 → 点の集合
  [String.raw`Q = [-1, 1] \times [0, 2] \times [-0.5, 1.5]`, 'Q=⦃(x,y,z)∣(x,y,z)∈[-1,1]×[0,2]×[-0.5,1.5]⦄'],
  [String.raw`[0,1]\times[0,2]`, '⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄'],
  [String.raw`(x,y)\in[0,1]\times[0,2]`, '(x,y)∈[0,1]×[0,2]'],
  [String.raw`\{1,2\}\times\{1,2\}`, '(1,2)×(1,2)'],
  // 有限の ⋃・⋂ で区間を組んだ集合（数直線の集合。x ∈ と同じ）
  [
    String.raw`\mathcal{C}_4 = \bigcap_{n=1}^{4} \bigcup_{k=0}^{3^{n-1}-1} \left[ \frac{3k}{3^n}, \frac{3k+1}{3^n} \right]`,
    '{cal_C}_4=⦃x∣@bigcap(n; 1<=n<=4) @bigcup(k; 0<=k<=3^(n-1)-1) (((3k)/(3^(n)))<=x<=((3k+1)/(3^(n))))⦄',
  ],
  [String.raw`\bigcup_{k=0}^{3} [k, k+0.5)`, '⦃x∣@bigcup(k; 0<=k<=3) (k<=x<k+0.5)⦄'],
  [String.raw`\bigcup_{k=1}^{3}\left\{\left(x,y\right)\mid x<k\right\}`, '@bigcup(k; 1<=k<=3) ⦃(x,y)∣x<k⦄'],
  // 1 行だけの cases（& の無いもの）は中身そのまま。2 行・& のあるものは今のまま
  [String.raw`\begin{cases} 1 < x^2 + y^2 < 4 \end{cases}`, '1<x^(2)+y^(2)<4'],
  [String.raw`y=\begin{cases} x & x>0 \\ 0 \end{cases}`, 'y= @cases(x, x>0; 0)'],
  [String.raw`\begin{cases} x^2+y^2<4 \\ y>0 \end{cases}`, 'x^(2)+y^(2)<4,y>0'],
  // 集合の区切りのセミコロン（左が変数・組のときだけ）
  [String.raw`\{x \mid x>0\}`, '⦃x∣x>0⦄'],
  [String.raw`\{x : x>0\}`, '⦃x∣x>0⦄'],
  [String.raw`\{x ; x>0\}`, '⦃x∣x>0⦄'],
  [String.raw`\{(x,y) ; x^2+y^2<1\}`, '⦃(x,y)∣x^(2)+y^(2)<1⦄'],
  // Vmatrix の縦の並びはノルム。行列は今のまま
  [String.raw`\begin{Vmatrix} x \\ y \end{Vmatrix}`, '@norm(⟦x;y⟧)'],
  [String.raw`\begin{Vmatrix} a & b \\ c & d \end{Vmatrix}`, '⟦a,b;c,d⟧'],
  [String.raw`\begin{vmatrix} a & b \\ c & d \end{vmatrix}`, '@det(⟦a,b;c,d⟧)'],
  // 内積 ⟨a, b⟩（D16）と、多様体 V(⟨f₁, f₂⟩) → 連立
  [String.raw`\langle a, b\rangle`, '@dot(a,b)'],
  [String.raw`\left\langle a, b\right\rangle`, '@dot(a,b)'],
  [String.raw`z=\langle (x,y), (1,2)\rangle`, 'z= @dot((x,y),(1,2))'],
  [String.raw`V(\langle x^2 + y^2 - 1, z - x y \rangle)`, 'x^(2)+y^(2)-1=0,z-xy=0'],
  // 引用符の文字列
  [String.raw`\operatorname{lsystem}(\text{"}F\text{"}, \text{"}F=F+F--F+F\text{"}, 60^\circ, 4)`, '@lsystem ("F","F=F+F--F+F",60^(°),4)'],
  [String.raw`\operatorname{lsystem}(\text{"F"}, \text{"F=F+F--F+F"}, 60^\circ, 4)`, '@lsystem ("F","F=F+F--F+F",60^(°),4)'],
  [String.raw`\operatorname{lsystem}(\text{F}, \text{F=F+F--F+F}, 60^\circ, 4)`, '@lsystem ("F","F=F+F--F+F",60^(°),4)'],
  [String.raw`\operatorname{surface}(\text{"}aba^{-1}b^{-1}\text{"})`, '@surface(97,98,-97,-98)'],
  [String.raw`\operatorname{surface}(aba^{-1}b^{-1})`, '@surface(97,98,-97,-98)'],
]
for (const [latex, want] of cases) check(latex, (() => { try { return latexToText(latex) } catch (e) { return `!${(e as Error).message}` } })(), want)

// 3 つの集合の書き方は同じ文（ビットまで同じ図）
check('集合の区切り 3 つ', new Set([String.raw`\{x\mid x>0\}`, String.raw`\{x : x>0\}`, String.raw`\{x ; x>0\}`].map(latexToText)).size, 1)
// 左が式のセミコロンは区切りにしない
check('\\{x+1 ; 2\\}', latexToText(String.raw`\{x+1 ; 2\}`).includes('∣'), false)

// 誤り
// 1 つの ⟨X⟩ は、生成する部分群（文書 42 の ST5）。群の行が無ければ、計算エンジンが読み方を言う
check('⟨X⟩', latexToText(String.raw`\langle X\rangle`).trim(), '@gen(X)')
check('点の後の数字', message(String.raw`0.\dot{1}4\dot{2}8`), '循環小数の点は、くり返す桁の最初と最後の数字に付けてください（0.\\dot{1}4\\dot{2}）')
check('点の間の数字だけ', message(String.raw`0.\dot{1}42`), '循環小数の点は、くり返す桁の最初と最後の数字に付けてください（0.\\dot{1}4\\dot{2}）')
check('\\dot{x} の外の文字', message(String.raw`\dot{2}`), '\\dot{ } の中には、文字を 1 つ書いてください')
check('引用符が閉じない', message(String.raw`\operatorname{lsystem}(\text{"}F, 60^\circ, 4)`), '引用符 \\text{"} が閉じていません')

// 字句の段の誤り（L システムの使えない文字）でも、範囲の欄の計算は投げない（224 の画面の例外）
const bad = String.raw`\operatorname{lsystem}(\text{F\$}, \text{F=F+F}, 60^\circ, 4)`
check('regionsUsed は投げない', (() => { try { return regionsUsed(bad) } catch (e) { return `!${(e as Error).message}` } })(), [])
check('inlineRegions は投げない', (() => { try { return inlineRegions(bad) } catch (e) { return `!${(e as Error).message}` } })(), [])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexCatalogRd5: ok')
