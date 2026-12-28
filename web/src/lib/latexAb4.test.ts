// 略した書き方の続き（2026-12-09 の AB4。debug-log の「区切りの質問の決定」の (4)(5)(6)）。実行: npm test
// (4) 行の |x|, |y| ≤ 1 は式ごとの範囲（読み替えは計算エンジン。ここでは、画面側が名前ごとに開かずにそのまま渡すこと）
// (5) シートの行で定義した集合 C: x^2+y^2=1 の名前は、範囲の欄を隠し、積分の分類にその集合を使う
// (6) 積分する式を書かない ∮_C ds・∬_D dA・∭_V dV・∫_0^1 dx は、被積分関数 1 を書いたものと同じ
import { integralDisplay, integralKinds, latexToSetText, latexToText, regionFieldEmpty, regionsUsed, riemannDisplay, setRegions, setSheetSets, sheetSetDefinition, withSheetSets } from './latex.ts'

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

// ---- (4) 行の |x|, |y| ≤ 1 ----
check('|x|,|y|≤1 の行', text(raw`\left|x\right|,\left|y\right|\le1`), 'abs(x),abs(y)<=1')
check('裸の |x|,|y|≤1', text(raw`|x|,|y|\le1`), 'abs(x),abs(y)<=1')
check('∬ の範囲', text(raw`\iint_{\left|x\right|,\left|y\right|\le1}x^2\,dA`), '@intset((x,y),abs(x),abs(y)<=1;{d_A})(x^(2))')
// 今までの形は変わらない
check('−1≤x,y≤1', text(raw`-1\le x,y\le1`), text(raw`-1\le x\le1,-1\le y\le1`))

// ---- (6) 積分する式を書かない積分は 1 ----
setRegions({})
same('∮_C ds', raw`\oint_C ds`, raw`\oint_C 1\,ds`)
same('∮_{C} ds', raw`\oint_{C}ds`, raw`\oint_C 1\,ds`)
same('∮_C \\mathrm{d}s', raw`\oint_C\mathrm{d}s`, raw`\oint_C 1\,ds`)
same('∫_C ds', raw`\int_C ds`, raw`\int_C 1\,ds`)
same('∬_D dA', raw`\iint_D dA`, raw`\iint_D 1\,dA`)
same('∬_D dx dy', raw`\iint_D dx\,dy`, raw`\iint_D 1\,dx\,dy`)
same('∭_V dV', raw`\iiint_V dV`, raw`\iiint_V 1\,dV`)
same('∯_S dS', raw`\oiint_S dS`, raw`\oiint_S 1\,dS`)
same('∫_0^1 dx', raw`\int_0^1 dx`, raw`\int_0^1 1\,dx`)
same('累次積分の内側', raw`\int_0^1\int_0^x dy\,dx`, raw`\int_0^1\int_0^x 1\,dy\,dx`)
same('和の項', raw`\int_0^1 dx+\int_0^2 x\,dx`, raw`\int_0^1 1\,dx+\int_0^2 x\,dx`)
same('等式の左辺', raw`\oint_C ds=2\pi`, raw`\oint_C 1\,ds=2\pi`)
same('括弧の中', raw`2\left(\oint_C ds\right)`, raw`2\left(\oint_C 1\,ds\right)`)
same('分数の中', raw`\frac{\iint_D x\,dA}{\iint_D dA}`, raw`\frac{\iint_D x\,dA}{\iint_D 1\,dA}`)
same('欄の集合', raw`\int_{\left\{\left(\cos t,\sin t\right)\mid0\le t\le\pi\right\}}ds`, raw`\int_{\left\{\left(\cos t,\sin t\right)\mid0\le t\le\pi\right\}}1\,ds`)
// 今までの形は変わらない
check('∮_C 1 ds（今まで）', text(raw`\oint_C 1\,ds`), '@intset((x,y),(x,y)∈C;{d_s})(1)')
check('∮|dz|（今まで）', text(raw`\oint_C|dz|`), '@intset(C;{absd_z})(1)')
check('先頭の d（今まで）', text(raw`\int_0^1 dx\,x^2`), '@int(x,0,1)(x^(2))')
// 先頭の + は中身に入れない（∫ dx を 1 と読むのに揃える）。− は今までどおり中身
check('∫_0^2 dx+1', text(raw`\int_0^2 dx+1`), text(raw`\int_0^2 1\,dx+1`))
check('∫_0^2 dx-x', text(raw`\int_0^2 dx-x`), '@int(x,0,2)(-x)')
check('∫ dx ∫ dy+1', text(raw`\int_0^1 dx\int_0^1 dy+1`), '@int(x,0,1)(@int(y,0,1)(1))+1')
// 何を積分するかが分からない形は、今までどおり誤り（後ろの式を 1 に掛けない）
check('∬ dx dy f', text(raw`\iint_D dx\,dy\,x^2`).startsWith('誤り'), true)
check('ベクトルの d r', text(raw`\oint_C d\mathbf{r}`).startsWith('誤り'), true)
// 「∫ 積分を描く」の図・近似も、1 を書いたときと同じ
setRegions({ C: raw`\left\{\left(\cos t,\sin t\right)\mid0\le t\le2\pi\right\}`, D: raw`\left\{\left(x,y\right)\mid x^2+y^2<1\right\}` })
const view = (latex: string) => JSON.stringify(integralDisplay(latex, 1, 1, false, false, undefined, 0, undefined, [-5, 5], 'f'))
check('図 ∮_C ds', view(raw`\oint_C ds`), view(raw`\oint_C 1\,ds`))
check('図 ∬_D dA', view(raw`\iint_D dA`), view(raw`\iint_D 1\,dA`))
check('図 ∫_0^1 dx', view(raw`\int_0^1 dx`), view(raw`\int_0^1 1\,dx`))
check('図は誤りでない', 'error' in JSON.parse(view(raw`\oint_C ds`)), false)
check('近似 ∫_0^1 dx', riemannDisplay(raw`\int_0^1 dx`, 'mid', 4), riemannDisplay(raw`\int_0^1 1\,dx`, 'mid', 4))
check('分類 ∮_C ds', integralKinds(raw`\oint_C ds`), integralKinds(raw`\oint_C 1\,ds`))
setRegions({})

// ---- (5) シートの行で定義した集合の名前 ----
check('C: の行', sheetSetDefinition(raw`C:x^2+y^2=1`), { name: 'C', set: raw`\left \{\left (x,y\right )\mid x^2+y^2=1\right \}` })
check('C\\colon の行', sheetSetDefinition(raw`C\colon x^2+y^2=1`)?.name, 'C')
check('C_1: の行', sheetSetDefinition(raw`C_1: y=x^2`)?.name, 'C_1')
check('D = {…} の行', sheetSetDefinition(raw`D=\left\{\left(x,y\right)\mid x^2+y^2<1\right\}`)?.name, 'D')
// 区間で書いた数直線の集合（文書 28 の RL5）
for (const set of [raw`\left[0,1\right]\cup\left[2,3\right]`, raw`(0,1]`, raw`[0,\infty)`, raw`\left[0,1\right]\setminus\mathbb{Q}`, raw`\left[0,1\right]`]) {
  check(`A=${set}`, sheetSetDefinition(`A=${set}`)?.name, 'A')
}
for (const row of [raw`A=(0,1)`, raw`A=[0,0.3,1]`, raw`A=(1,2)+(3,4)`, raw`a=2(x+1)`]) check(`集合でない ${row}`, sheetSetDefinition(row), null)
check('点の行は集合でない', sheetSetDefinition(raw`\mathrm{A}(1,2)`), null)
// 単位円周 S^1・単位球面 S^2 の標準の記号
check('S = S^2 の行', sheetSetDefinition('S=S^2'), { name: 'S', set: raw`\left\{\left(x,y,z\right)\mid x^2+y^2+z^2=1\right\}` })
check('C = 𝕊^1 の行', sheetSetDefinition(raw`C=\mathbb{S}^1`)?.name, 'C')
check('S^3 は図の範囲にしない', sheetSetDefinition('X=S^3'), null)
check('∬_{S^2}', latexToText(raw`\iint_{S^2}z^2\,dS`), '@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {d_S})(z^(2))')
check('複素積分の S^1', latexToText(raw`\oint_{S^1}\frac{dz}{z}`), '@intset((z),abs(z)=1; {d_z})(((1)/(z)))')
check('パラメータの行', sheetSetDefinition('C=2'), null)
// 体の拡大・行列の群を動く文
check('∀u∈ℚ(√2)', latexToSetText(raw`\forall u,v\in\mathbb{Q}(\sqrt2),\ uv=vu`).replace(/\s+/g, ''), '@forall(u∈ℚ(sqrt(2)))@forall(v∈ℚ(sqrt(2)))uv=vu')
check('∀u∈ℤ[i]', latexToSetText(raw`\forall u\in\mathbb{Z}[i],\ u=u`).replace(/\s+/g, ''), '@forall(u∈ℤ@gauss(i))u=u')
check('ℚ の後ろの括弧は中身', latexToSetText(raw`\forall a\in\mathbb{Q}(a^2\ne2)`).replace(/\s+/g, ''), '@forall(a∈ℚ)a^(2)≠2')
check('∃P∈GL_2', latexToSetText(raw`\exists P\in GL_2(\mathbb{R}),\ AP=PB`).replace(/\s+/g, ''), '@exists(P∈M_2(ℝ))(@detP≠0)∧(AP=PB)')
check('∀P∈SL_2', latexToSetText(raw`\forall P\in\mathrm{SL}_2(\mathbb R),\ \det P=1`).replace(/\s+/g, ''), '@forall(P∈M_2(ℝ))(@detP=1)⇒(@detP=1)')
// 写像を全部動かした値の組。写像そのものを並べる集合は、矢印のまま
check('{(f(a),f(b)) | f:X→Y}', latexToSetText(raw`\{(f(a),f(b))\mid f:X\to Y\}`).replace(/\s+/g, ''), '⦃(f(a),f(b))∣(f∈Y^(X))⦄')
check('{f(1) | f:{1,2}→[0,1], 条件}', latexToSetText(raw`\{f(1)\mid f:\{1,2\}\to[0,1],f(1)<f(2)\}`).replace(/\s+/g, ''), '⦃f(1)∣(f∈([0,1])^(⦃1,2⦄))∧(f(1)<f(2))⦄')
check('{f | f:X→Y}', latexToSetText(raw`\{f\mid f:X\to Y\}`).replace(/\s+/g, ''), '⦃f∣(f:X→Y)⦄')
check('関数の定義', sheetSetDefinition('f(x)=x^2'), null)
check('ふつうの式', sheetSetDefinition('y=x'), null)
check('欄が空', regionFieldEmpty(''), true)
check('欄が雛形', regionFieldEmpty(raw`\left\{\left(\placeholder{}\right)\mid\placeholder{}\right\}`), true)
check('欄に範囲', regionFieldEmpty(raw`\left\{\left(x,y\right)\mid x^2+y^2=4\right\}`), false)
const sheet = { C: sheetSetDefinition(raw`C:x^2+y^2=1`)!.set }
// 欄が空なら、シートの集合で分類する（前は「C の範囲（下の欄）がまだ空です」）
const kind = integralKinds(raw`\oint_C ds`, withSheetSets({ C: '' }, sheet))[0]
check('分類は弧長の線積分', kind.kind, 'スカラー場の線積分（弧長についての線積分）')
check('「まだ空です」と言わない', kind.region.includes('まだ空'), false)
// シートに定義が無ければ今まで（欄を出し「まだ空です」）
check('定義が無い名前', integralKinds(raw`\oint_C ds`, withSheetSets({ C: '' }, {}))[0].region.includes('まだ空'), true)
// 欄に書いてあれば欄が優先
check('欄が優先', withSheetSets({ C: raw`\left\{\left(x,y\right)\mid x^2+y^2=4\right\}` }, sheet).C, raw`\left\{\left(x,y\right)\mid x^2+y^2=4\right\}`)
// 値の道は変わらない（欄が空の名前は、計算エンジンがシートの定義を引く集合 (x,y) ∈ C のまま）
setSheetSets(sheet)
check('値の道', text(raw`\oint_C ds`), '@intset((x,y),(x,y)∈C;{d_s})(1)')
check('範囲の名前は C のまま', regionsUsed(raw`\oint_C ds`).map((r) => r.name), ['C'])
// ∂D の図（欄を隠した名前）は、シートの集合を使う（前は「D の範囲を、下の欄に書いてください」）
setSheetSets({ D: sheetSetDefinition(raw`D: x^2+y^2\le1`)!.set })
check('∂D の図', 'error' in JSON.parse(view(raw`\oint_{\partial D}-y\,dx+x\,dy`)), false)
setSheetSets({})
check('∂D の図（定義なし）', JSON.parse(view(raw`\oint_{\partial D}-y\,dx+x\,dy`)).error, 'D の範囲を、下の欄に書いてください')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexAb4: すべて成功')
