// 点の名前・図形の名前の行（2026-12-09 の AB2c。調べた表は「略した書き方の調査」の J6・J6'、決めごとは Q7・Q10）。実行: npm test
import { isPointRow, latexToText, namedFigureLatex, setRegions } from './latex.ts'
import { splitDefinitions } from './abbrevRows.ts'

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

// ---- Q7: 立体の名前の点 \mathrm{A}(1,2) は点の定義 A=(1,2) ----
same('Q7 A(1,2)', raw`\mathrm{A}\left(1,2\right)`, raw`A=\left(1,2\right)`)
same('Q7 括弧だけ', raw`\mathrm{A}(1,2)`, raw`A=(1,2)`)
same('Q7 空白', raw`\mathrm{A}\left(1,\ 2\right)`, raw`A=\left(1,2\right)`)
same('Q7 括弧の無い \\mathrm A', raw`\mathrm A(1,2)`, raw`A=(1,2)`)
same('Q7 空間の点', raw`\mathrm{B}\left(1,2,3\right)`, raw`B=\left(1,2,3\right)`)
same('Q7 添字', raw`\mathrm{P}_1\left(3,4\right)`, raw`P_1=\left(3,4\right)`)
same('Q7 添字（波括弧）', raw`\mathrm{P}_{12}\left(3,4\right)`, raw`P_{12}=\left(3,4\right)`)
same('Q7 添字（書体の中）', raw`\mathrm{P_1}\left(3,4\right)`, raw`P_1=\left(3,4\right)`)
same('Q7 文字の座標', raw`\mathrm{P}\left(x_0,y_0\right)`, raw`P=\left(x_0,y_0\right)`)
same('Q7 媒介変数の点', raw`\mathrm{P}\left(\cos t,\sin t\right)`, raw`P=\left(\cos t,\sin t\right)`)
same('Q7 \\textrm', raw`\textrm{A}(1,2)`, raw`A=(1,2)`)
check('Q7 名前の表示は A', text(raw`\mathrm{A}\left(1,2\right)`), 'A=(1,2)')
check('Q7 動く点 P(x, y) は誤り', text(raw`\mathrm{P}\left(x,y\right)`).startsWith('誤り: 点 P の座標に x, y（表示中の座標）は使えません'), true)
// 点にしないもの（今までどおり）
check('斜体の A(1,2) は関数の呼び出し', text(raw`A\left(1,2\right)`), 'A(1,2)')
check('斜体の f(1,2)', text(raw`f(1,2)`), 'f(1,2)')
check('小文字の \\mathrm{d}', namedFigureLatex(raw`\mathrm{d}(1,2)`), null)
check('成分 1 つ', namedFigureLatex(raw`\mathrm{A}(1)`), null)
check('括弧が 2 つ', namedFigureLatex(raw`\mathrm{A}(1,2)(3,4)`), null)
check('行の一部', namedFigureLatex(raw`\mathrm{A}(1,2)+1`), null)
check('\\operatorname は関数', namedFigureLatex(raw`\operatorname{A}(1,2)`), null)
check('点の定義 A=(1,2)（今まで）', text(raw`A=\left(1,2\right)`), 'A=(1,2)')
// 立体の名前に添字を付けた点は、ほかの行でも同じ名前 P_1
check('P₁ ∈ C', text(raw`\mathrm{P}_1\in C`), 'P_1∈C')
check('P₁ ∈ C（書体の中の添字）', text(raw`\mathrm{P_1}\in C`), 'P_1∈C')
check('nCr は今まで', text(raw`{}_5\mathrm{C}_2`), 'nCr(5,2)')
check('nPr は今まで', text(raw`{}_5\mathrm{P}_2`), 'nPr(5,2)')
// 1 行に並べた点は、1 行に 1 つずつに分ける（Q1 と同じボタン）
check('点の行か', [isPointRow(raw`\mathrm{A}(1,2)`), isPointRow(raw`A(1,2)`), isPointRow(raw`\mathrm{P}(x,y)`)], [true, false, false])
check('並べた点を分ける', splitDefinitions(raw`\mathrm{A}\left(1,2\right),\ \mathrm{B}\left(3,4\right)`), {
  lines: [raw`\mathrm{A}\left(1,2\right)`, raw`\mathrm{B}\left(3,4\right)`],
  message: '点の定義は、1 行に 1 つだけ書いてください（「A(1,2)」と「B(3,4)」の 2 行に分けられます）',
})
check('関数の呼び出しの並びは分けない', splitDefinitions(raw`A(1,2),B(3,4)`), null)

// ---- Q10: 図形の名前 C: x^2+y^2=1 は集合の定義 C=\{(x,y)\mid …\} ----
same('Q10 ℓ: 直線', raw`\ell: y=2x+1`, raw`\ell=\left\{\left(x,y\right)\middle| y=2x+1\right\}`)
same('Q10 空白なし', raw`\ell:y=2x+1`, raw`\ell=\left\{\left(x,y\right)\mid y=2x+1\right\}`)
same('Q10 C: 円', raw`C: x^2+y^2=1`, raw`C=\left\{\left(x,y\right)\mid x^2+y^2=1\right\}`)
same('Q10 \\colon', raw`C\colon x^2+y^2=1`, raw`C=\left\{\left(x,y\right)\mid x^2+y^2=1\right\}`)
same('Q10 l: 小文字', raw`l: y=-x+3`, raw`l=\left\{\left(x,y\right)\mid y=-x+3\right\}`)
same('Q10 添字', raw`C_1: x^2+y^2=4`, raw`C_1=\left\{\left(x,y\right)\mid x^2+y^2=4\right\}`)
same('Q10 空間の図形', raw`S: x^2+y^2+z^2=1`, raw`S=\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1\right\}`)
same('Q10 領域', raw`D: x^2+y^2\le1`, raw`D=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`)
same('Q10 範囲つき', raw`L: y=2x+1,\ 0\le x\le1`, raw`L=\left\{\left(x,y\right)\mid y=2x+1,\ 0\le x\le1\right\}`)
check('Q10 の式', text(raw`C: x^2+y^2=1`), 'C=⦃(x,y)∣x^(2)+y^(2)=1⦄')
// 図形の名前にしないもの（今までどおり）
check('写像の宣言 f: ℝ→ℝ（RL2 の \\to）は図形にしない', namedFigureLatex(raw`f: \mathbb{R}\to\mathbb{R}`), null)
check('写像の宣言 f\\colon A→B も', namedFigureLatex(raw`f\colon A\to B`), null)
check('写像の宣言だけの行は、性質だけで決める写像の大きさ（文書 35 の DT3）', text(raw`f: \mathbb{R}\to\mathbb{R}`), '@mapdecl(f;1;1)')
check('ほかの集合の宣言だけの行は、x ↦ 式 を続ける誤り（RL2）', text(raw`f: \mathbb{Z}\to\mathbb{Z}`), '誤り: 写像の宣言の後に「, x ↦ 式」を続けて書いてください（f: A → B, x ↦ x^2）')
check('写像の書き方 f: x↦x²', text(raw`f\colon x\mapsto x^2`), 'f(x)=x^(2)')
check('写像の書き方（:）', text(raw`f: x\mapsto x^2`), 'f(x)=x^(2)')
check('座標の名前 x:', namedFigureLatex(raw`x: y=1`), null)
check('比 a:b=2:3', namedFigureLatex(raw`a:b=2:3`), null)
check('座標の無い関係', namedFigureLatex(raw`C: 1=1`), null)
check('関係の無い式', namedFigureLatex(raw`C: x^2+y^2`), null)
check('\\ell_1 は（名前として読めないので）読まない', namedFigureLatex(raw`\ell_1: y=x`), null)
check('集合の : は今まで', text(raw`\left\{\left(x,y\right):x>0\right\}`), text(raw`\left\{\left(x,y\right)\mid x>0\right\}`))

// ---- 名前を使う: ∈・∩・範囲の欄が空の ∮_C（シートの行の定義を計算エンジンが引く）----
check('A ∈ C', text(raw`\mathrm{A}\in C`), 'A∈C')
check('C ∩ ℓ', text(raw`\left(x,y\right)\in C\cap\ell`), '(x,y)∈C∩{ell}')
setRegions({})
check('∮_C P dx + Q dy', text(raw`\oint_C -y\,dx+x\,dy`), '(@intset((x,y),(x,y)∈C;{d_x})(-y)+@intset((x,y),(x,y)∈C;{d_y})(x))')
check('∮_C ds', text(raw`\oint_C 1\,ds`), '@intset((x,y),(x,y)∈C;{d_s})(1)')
check('∮_C F·dr', text(raw`\oint_C\mathbf{F}\cdot d\mathbf{r}`), '@intset((x,y),(x,y)∈C;{vec},{d_r})({vec_F})')
check('∬_D dA', text(raw`\iint_D 1\,dA`), '@intset((x,y),(x,y)∈D;{d_A})(1)')
check('∭_V dV', text(raw`\iiint_V 1\,dV`), '@intset((x,y,z),(x,y,z)∈V;{d_V})(1)')
check('∮_∂D', text(raw`\oint_{\partial D} -y\,dx+x\,dy`), '(@intset((x,y),(x,y)∈∂(D);{d_x})(-y)+@intset((x,y),(x,y)∈∂(D);{d_y})(x))')
// 雛形のままの欄も空と同じ
setRegions({ C: raw`\left\{\left(\placeholder{}\right)\mid\placeholder{}\right\}` })
check('雛形のままの欄', text(raw`\oint_C 1\,ds`), '@intset((x,y),(x,y)∈C;{d_s})(1)')
// 欄に書いた範囲は、今までどおり欄の中身
setRegions({ C: raw`\left\{\left(x,y\right)\mid x^2+y^2=4\right\}` })
check('欄の範囲（今まで）', text(raw`\oint_C 1\,ds`), '@intset((x,y),x^(2)+y^(2)=4;{d_s})(1)')
setRegions({})

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexNamed: すべて成功')
