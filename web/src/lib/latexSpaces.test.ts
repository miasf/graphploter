// 空間と写像の書き方（文書 37 の LN5）の読み方。答えの表 core/tests/data/spaces_and_maps.tsv の行が、計算エンジンのテスト
// （core/tests/spaces_and_maps.rs）が読む spaces_and_maps.txt と同じに変換されることと、書き方ごとの形
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { spaceDefinition } from './spaceText.ts'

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
// 新しく打った行の文と、保存した行の文の両方で
const row = (latex: string, want: string) => {
  check(`${latex}（新しい行）`, read(latex), want)
  check(`${latex}（保存した行）`, read(latex, latexToText), want)
}

// 多項式の空間（以下・未満、角括弧の書き方、次数の端の位置）
row(R`\mathbb R[t]_{\le 2}`, '{polys} (ℝ,t,2)')
row(R`\mathbb{R}\left[x\right]_{\leqslant n}`, '{polys} (ℝ,x,n)')
row(R`\mathbb{R}\left\lbrack t\right\rbrack_{<4}`, '{polys} (ℝ,t,(4)-1)')
row(R`\mathbb R_{\le 3}[t]`, '{polys} (ℝ,t,3)')
// 係数の体
row(R`\dim_{\mathbb R}\mathbb C^2`, '@dim {scalars} (ℝ)ℂ^(2)')
row(R`\operatorname{span}_{\mathbb F_5}\{(1,2),(3,1)\}`, '{scalars} ( {vec_F}_5) @span((1,2),(3,1))')
// 表現行列・座標
for (const t of [R`[T]_{\mathcal C\leftarrow\mathcal B}`, R`\left[T\right]_{\mathcal{C}\gets\mathcal{B}}`, R`[T]_{\mathcal B}^{\mathcal C}`]) row(t, '{repr} (T, {cal_B} , {cal_C} )')
row(R`[T]_{C\leftarrow B}`, '{repr} (T,B,C)')
row(R`[t^2-1]_{\mathcal B}`, '{repr} (t^(2)-1, {cal_B} )')
row(R`M=[S\circ T]_{\mathcal B}`, 'M= {repr} (S∘T, {cal_B} )')
// 空間の間の写像
row(R`T:\mathbb R^3\to\mathbb R^2,\ (x,y,z)\mapsto(x+y,y-z)`, '@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y-z))')
row(R`T\colon\mathbb R^3\to\mathbb R^2,\ T(x,y,z)=(x+y,y-z)`, '@spacemap(T;ℝ^(3);ℝ^(2);x,y,z;(x+y,y-z))')
row(R`D:\mathbb R[t]_{\le3}\to\mathbb R[t]_{\le2}`, '@spacemap(D;{polys} (ℝ,t,3);{polys} (ℝ,t,2);;)')
// 空間を動く文
row(R`\forall p,q\in\mathbb R[t]_{\le3}\left((p+q)'=p'+q'\right)`, "@spaceall(p,q;{polys} (ℝ,t,3);;(p+q)'=p'+q')")
row(R`\forall p\in V,\ \forall c\in\mathbb R,\ D(cp)=cD(p)`, read(R`\forall p\in V,\ \forall c\in\mathbb R,\ D(cp)=cD(p)`))

// ほかの角括弧・添字・矢印は、今までのまま
row(R`[1,2]`, '[1,2]')
row(R`[x^2]_0^1`, read(R`\left[x^2\right]_0^1`))
row(R`[a]_R`, '@class(a,R)')
row(R`T:\mathbb R^3\to\mathbb R^2`, '@mapdecl(T;3;2)')
// 空間でない集合の間の宣言は、値の入る所を調べる行（文書 42 の ST3）
row(R`f:A\cup B\to\mathbb R`, 'f:A∪B→ℝ')

// 縦のベクトルの引数の矢印・1 文字のベクトルの写像
row(R`T:\mathbb R^2\to\mathbb R,\ \begin{pmatrix}x\\y\end{pmatrix}\mapsto 2x-y`, '@spacemap(T;ℝ^(2);ℝ;x,y;2x-y)')
row(R`T:\mathbb R^2\to\mathbb R^3,\ v\mapsto Av`, '@spacemap(T;ℝ^(2);ℝ^(3);v;Av)')

// 隠した行も、定義の行と分かる
const defines = (latex: string, want: string | null) => check(`${latex} の名前`, spaceDefinition(read(latex)), want)
defines(R`T:\mathbb R^3\to\mathbb R^2,\ (x,y,z)\mapsto(x+y,y-z)`, 'T')
defines(R`\varphi\begin{pmatrix}x\\y\end{pmatrix}=2x-5y`, 'phi')
defines(R`A\begin{pmatrix}x\\y\end{pmatrix}=\begin{pmatrix}1\\2\end{pmatrix}`, null)
defines(R`V=\mathbb R[t]_{\le2}`, 'V')
defines(R`U_1=\ker A`, 'U1')
defines(R`M=[T]_{\mathcal B}`, 'M')
defines(R`x\oplus y=xy`, '⊕')
defines(R`(x,y)\oplus(u,v)=(x+u,y+v)`, '⊕')
defines(R`a\odot x=x^a`, '⊙')
defines(R`x\oplus x=0`, null)
defines(R`a\oplus b=1`, null)
defines(R`y=x^2`, null)

const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const table = lines('spaces_and_maps.tsv').map((l) => l.split('\t'))
const converted = lines('spaces_and_maps.txt')
check('行の数', table.length, converted.length)
for (const [k, r] of table.entries()) check(`${r[0]} 番`, r[2].split(';;').map((t) => read(t)).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))
const count = (t: string) => table.filter((r) => r[3] === t).length
check('真と偽の数がほぼ同じ', Math.abs(count('真') - count('偽')) <= table.length * 0.1, true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`latexSpaces.test.ts: ok（文 ${table.length} 個）`)
