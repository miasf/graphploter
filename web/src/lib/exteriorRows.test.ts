// @ts-ignore node の型を入れていない
import { existsSync, readFileSync } from 'node:fs'
// 外積代数の行（文書 40）: LaTeX → 計算エンジンの文と、ほかの行から使う行の名前
import { latexToSetText, latexToText } from './latex.ts'
import { dualNames, exteriorContext, exteriorNames, usesDual } from './exteriorRows.ts'
import { SAMPLES } from './samples/views/exterior.ts'

const R = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const plain = (s: string) => s.replace(/\s+/g, '')

for (const [latex, want] of [
  [R`I=\left\langle v\otimes v\mid v\in V\right\rangle`, 'I={ideal}(v⊗v∣v∈V)'],
  [R`I=\langle u\otimes v-v\otimes u\mid u,v\in V\rangle`, 'I={ideal}(u⊗v-v⊗u∣u,v∈V)'],
  // テンソルの内積は、イデアルではない
  [R`T(u,v)=\langle T,u\otimes v\rangle`, 'T(u,v)=@dot(T,u⊗v)'],
  [R`\langle u\otimes v,v\otimes u\rangle`, '@dot(u⊗v,v⊗u)'],
  [R`\Lambda(V)=T(V)/\langle v\otimes v\mid v\in V\rangle`, '{Lambda}(V)=T(V)/{ideal}(v⊗v∣v∈V)'],
  [R`E=K\langle e_1,e_2\rangle/(e_i^2,\ e_ie_j+e_je_i)`, 'E={freealgebra}(e_1,e_2)/{ideal}(e_(i)^(2),e_(i)e_(j)+e_(j)e_(i))'],
  [R`T(V)=\bigoplus_{r\ge0}V^{\otimes r}`, 'T(V)=@bigoplus(r,0,∞)V^(⊗r)'],
  [R`D=\{a\mid\forall z\in\Lambda^nV,\ (\Lambda^nT)z=az\}`, 'D=⦃a∣@forall(z∈{Lambda}^(n)V)({Lambda}^(n)T)z=az⦄'],
  [R`\Lambda^2T=5\,\mathrm{id}_{\Lambda^2V}`, '{Lambda}^(2)T=5{id}'],
  [R`\bigwedge V^*=\bigoplus_{k=0}^{m}\bigwedge^kV^*`, '{Lambda}V^(∗)=@bigoplus(k,0,m)@wedgepow(k)V^(∗)'],
  // 途中の次数（EA3）
  [R`\operatorname{Pf}(A)^2=\det A`, '{Pf}(A)^(2)=@detA'],
  [R`\mathrm{Pf}(A)^2=\det A`, '{Pf}(A)^(2)=@detA'],
  [R`\exists u,v\in V,\ \xi=u\wedge v`, '@exists(u∈V)@exists(v∈V){xi}=u∧v'],
  [R`\forall\xi\in\Lambda^3\left(\mathbb R^4\right),\ \exists u\in V,\ \xi=u\wedge\xi`, '@forall({xi}∈{Lambda}^(3)(ℝ^(4)))@exists(u∈V){xi}=u∧{xi}'],
  [R`\exists\omega\in\Lambda^2V,\ \eta\wedge\omega=0`, '@exists({omega}∈{Lambda}^(2)V){eta}∧{omega}=0'],
  [R`f:V\times V\to\mathbb R`, '@mapdecl(f;V,V;1)'],
  [R`f\colon V\times\mathbb R^2\to\mathbb R`, '@mapdecl(f;V,2;1)'],
  [R`e^i(e_j)=\delta_{ij}`, 'e^(i)(e_(j))=@cdiff(ij)'],
  // 今までの読みは変わらない
  [R`\left\langle u,v\right\rangle`, '@dot(u,v)'],
  [R`\bigwedge_{i=1}^{3}A_i`, '@bigcap(i;1<=i<=3)A_(i)'],
  [R`\bigoplus_{i=1}^{3}A_i`, '@bigoplus(i,1,3)A_(i)'],
  [R`\forall a\in\left[0,1\right],\ x<a`, '@forall(a,0,1)x<a'],
  [R`\operatorname{Pf}\int_{-1}^{1}\frac{1}{x^2}dx`, '@fpint(x,-1,1)(((1)/(x^(2))))'],
  [R`\mathrm{Pf}\int_{-1}^{1}\frac{1}{x^2}dx`, '@fpint(x,-1,1)(((1)/(x^(2))))'],
  [R`f:K\to L`, 'f:K→L'],
] as const) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（新しい行）`, plain(latexToSetText(latex)), want)
}

const names = (rows: string[], taken: string[] = []) => exteriorNames(rows.map((r) => latexToText(r)), new Set(taken))
check('倍率の行', names([R`T(x)=Ax`, R`T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2`, R`D(T)=ad-bc`], ['A']), [null, 'D', null])
check('行列の倍率', names([R`Ae_1\wedge Ae_2\wedge Ae_3=V(A)\,e_1\wedge e_2\wedge e_3`], ['A']), ['V'])
check('2 行目からは等式', names([R`Ae_1\wedge Ae_2=D(A)\,e_1\wedge e_2`, R`Ae_2\wedge Ae_1=-D(A)\,e_1\wedge e_2`], ['A']), ['D', null])
check('交代な写像の確かめ', names([R`\overline f(u\wedge v)=f(u,v)`]), [null])
check('ふつうの関数', names([R`D(a)=2a`, R`T(e_1)\wedge T(e_2)=D(T)\,e_1\wedge e_2`]), [null, null])
check('行き先', names([R`T(e_1)=3e_1+e_2`, R`T(e_2)=e_1+2e_2`]), ['T', 'T'])
check('誘導する写像', names([R`g(u\wedge v)=f(u,v)`]), ['g'])
check('積の決まり', names([R`e_i^2=0`, R`e_ie_j=-e_je_i`]), ['e', 'e'])
check('元と空間', names([R`\xi=2e_1\wedge e_3-e_2\wedge e_5`, R`V=\mathbb F_2^3`, R`I=\langle v\otimes v\mid v\in V\rangle`, R`E=T(V)/I`]), ['xi', 'V', 'I', 'E'])
check('行列になる値', names([R`\eta=e_1\wedge e_2`, R`B=\Lambda^2A`, R`C=A^{[2]}`, R`\operatorname{rank}B=3`], ['A']), ['eta', 'B', 'C', null])
check('双対の基底', names([R`e^i(e_j)=\delta_{ij}`, R`\alpha=2e^1-e^3`, R`y=e^2x`]), ['e', 'alpha', null])
check('双対の基底の行が無い一覧', names([R`e_1\wedge e_2=0`, R`\alpha=2e^1-e^3`]), [null, null])
// 基本のベクトルで決めた名前どうしの外積も、u の行を外積の一覧として読ませる
const context = (rows: string[]) => exteriorContext(rows.map((r) => latexToText(r)))
check('e で書いた u の外積', context([R`u=3e_1+e_2`, R`v=(1,2)`, R`u\wedge v`]), 'u∧v')
check('名前の付いた外積', context([R`u=3e_1+e_2`, R`v=e_1`, R`W=u\wedge v`]), 'W=u∧v')
check('外積の無い一覧', context([R`u=3e_1+e_2`, R`v=(1,2)`]), null)
check('数のベクトルだけ', context([R`u=(3,1)`, R`v=(1,2)`, R`u\wedge v`]), null)
check('論理の一覧', context([R`a=e_1`, R`p\wedge q`, R`x>0\wedge y>0`]), null)

// 行の順によらない: 双対の基底の決まり・V^*・α(e_1)・α∧β のどれかがあれば、α=2e^1-e^3 は双対の元（数の 2e−e³ のスライダーでない）
const duals = (rows: string[]) => dualNames(rows.map((r) => latexToText(r)))
const ALPHA = R`\alpha=2e^1-e^3`
for (const [name, rows, want] of [
  ['決まりが先', [R`e^i(e_j)=\delta_{ij}`, ALPHA], ['alpha']],
  ['決まりが後', [ALPHA, R`V=\mathbb R^3`, R`e^i(e_j)=\delta^i_j`], ['alpha']],
  ['太字', [ALPHA, R`\mathbf e^i(\mathbf e_j)=\delta_{ij}`], ['alpha']],
  ['内積の書き方', [ALPHA, R`\left\langle e^i,e_j\right\rangle=\delta_{ij}`], ['alpha']],
  ['双対の空間の元', [ALPHA, R`\alpha\in V^*`], ['alpha']],
  ['1 行で', [R`\omega=2e^1-e^3\in V^*`], ['omega']],
  ['基底に使う', [ALPHA, R`\alpha(e_1)`], ['alpha']],
  ['2 つの外積', [ALPHA, R`\beta=e^2`, R`\alpha\wedge\beta`], ['alpha', 'beta']],
  ['証拠が無い', [ALPHA, R`y=\alpha x`], null],
  ['ふつうの外積', [R`a=e^2`, R`e_1\wedge e_2`, R`\xi=e_1\wedge e_3`], null],
  ['e の無い一覧', [R`p\wedge q`, R`u=(1,2)`], null],
  ['片方だけ', [R`a=e^2`, R`p=1`, R`a\wedge p`], null],
] as const) check(`双対の元（${name}）`, duals([...rows]), want)
check('双対の元の行の名前', names([ALPHA, R`\alpha(e_1)`]), ['alpha', null])
check('決まりを渡す行', [ALPHA, R`\alpha(e_1)`, R`y=e^2x`, R`y=x`].map((r) => usesDual(latexToText(r), ['alpha'])), [true, true, false, false])
check('論理の値の関数', names([R`f(x)=x\wedge x`, R`h(t)=x(t)\wedge b(t)`]), [null, null])
check('4 次元の空間', names([R`V=\mathbb R^4`, R`e_1\wedge e_2\in\Lambda^2V`]), ['V', null])
check('次元が文字の空間', names([R`V=\mathbb R^n`, R`\dim\Lambda^kV=\binom nk`]), ['V', null])
check('外積の無い 4 次元', names([R`A=\mathbb R^4`, R`(1,2,3,4)\in A`, R`x>0\wedge y>0`, R`p\wedge q`]), [null, null, null, null])
check('ちがう行', names([R`p\wedge q`, R`x>0\wedge y>0`, R`u\wedge v=5`, R`e_1\wedge e_2=-e_2\wedge e_1`, R`y=e^x`, R`\xi\wedge\xi=0`]), [null, null, null, null, null, null])

// 行列式のサンプル 2 個: 絵を出すのは外積の行だけで、等式の行（D(T)=ad-bc・D(A)=det A）は何も描かない
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('exteriorRows: WASM が無いので、絵は飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const samples = SAMPLES['ベクトル・行列'].filter((s) => /行列式/.test(s.label) && s.items.some((i) => /D\\left\([AT]\\right\)=/.test(i.latex)))
  check('サンプルの数', samples.length, 2)
  for (const s of samples) {
    const flat = 'flat' in s && s.flat === true
    const sliders = s.items.filter((i) => 'param' in i && i.param)
    const rows = s.items.filter((i) => !sliders.includes(i)).map((i) => latexToText(i.latex))
    const names = sliders.map((i) => (i as { param: string }).param)
    const values = sliders.flatMap((i) => [Number(i.latex.split('=')[1]), 0])
    const drawn = rows.map((row) => {
      api.definitions(rows.join('\n'))
      const r = api.plot(row, new Float64Array([-15, 15, -15, 15, -15, 15]), 60, 24, '', none, names.join(','), new Float64Array(values), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, flat, 1, false, 0)
      return { row, mesh: r.take_positions().length, scene: r.take_scene_data().length }
    })
    const equations = drawn.filter((d) => /^D\([AT]\)=/.test(plain(d.row)))
    check(`${s.label.slice(0, 12)}: 等式の行`, equations.map((d) => [d.mesh, d.scene]), [[0, 0]])
    const wedge = drawn.find((d) => d.row.includes('∧'))!
    check(`${s.label.slice(0, 12)}: 外積の行`, [wedge.mesh, wedge.scene > 0], [0, true])
  }
}
