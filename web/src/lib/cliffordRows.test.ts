// @ts-ignore node の型を入れていない
import { existsSync, readFileSync } from 'node:fs'
// クリフォード代数の行（文書 40 の EA6）: 行ごとの名前と、サンプルの行が計算エンジンで読めること
import { latexToSetText, latexToText } from './latex.ts'
import { cliffordNames, cliffordRules } from './cliffordRows.ts'
import { SAMPLES } from './samples/views/clifford.ts'

const R = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const plain = (s: string) => s.replace(/\s+/g, '')

// 新しく打った行も、保存した行と同じ文で届く
for (const [latex, want] of [
  [R`e_1^2=1,\ e_2^2=1,\ e_1e_2=-e_2e_1`, 'e_1^(2)=1,e_2^(2)=1,e_1e_2=-e_2e_1'],
  [R`v^2=g\left(v,v\right)`, 'v^(2)=g(v,v)'],
  [R`\forall v\in V,\ v^2=-g(v,v)`, '@forall(v∈V)v^(2)=-g(v,v)'],
  [R`\operatorname{Cl}\left(V,g\right)=T\left(V\right)/\left\langle v\otimes v-g\left(v,v\right)\right\rangle`, '@cl(V,g)=T(V)/{ideal}(v⊗v-g(v,v))'],
  [R`Rv\tilde{R}`, 'Rv{tilde_R}'],
  [R`Rv\widetilde{R}`, 'Rv{tilde_R}'],
  [R`-nvn^{-1}`, '-nvn^(-1)'],
  [R`i^2=j^2=k^2=ijk=-1`, 'i^(2)=j^(2)=k^(2)=ijk=-1'],
  [R`\gamma_\mu\gamma_\nu+\gamma_\nu\gamma_\mu=2g_{\mu\nu}`, '{gamma_mu}{gamma_nu}+{gamma_nu}{gamma_mu}=2g_(munu)'],
  [R`\dim\operatorname{Cl}(\mathbb R^3)=8`, '@dim@cl(ℝ^(3))=8'],
] as const) {
  check(latex, plain(latexToText(latex)), want)
  check(`${latex}（新しい行）`, plain(latexToSetText(latex)), want)
}

const names = (rows: string[], taken: string[] = []) => cliffordNames(rows.map((r) => latexToText(r)), new Set(taken))
check('生成元の決まり', names([R`e_1^2=1`, R`e_1e_2=-e_2e_1`, R`R=2+e_1e_2`, R`q=Rv\tilde R`, R`v=(1,2)`], ['v']), ['e', 'e', 'R', 'q', null])
check('2 行目は等式', names([R`v^2=g(v,v)`, R`q=-nvn^{-1}`, R`q=Rv\tilde R`]), ['Cl', 'q', null])
check('番号の文字', names([R`e_ie_j+e_je_i=2\delta_{ij}`, R`e_i^2=1`]), ['e', 'e'])
check('v² の決まり', names([R`v^2=g(v,v)`, R`w=-nvn^{-1}`, R`uv=g(u,v)+u\wedge v`, R`y=x^2`]), ['Cl', 'w', null, null])
check('∀ のある決まり', names([R`\forall v\in V,\ v^2=-g(v,v)`, R`V=\mathbb R^3`]), ['Cl', null])
check('商', names([R`\operatorname{Cl}(V,g)=T(V)/\langle v\otimes v-g(v,v)\rangle`]), ['Cl'])
check('名前のある商', names([R`C=T(V)/\langle v\otimes v-g(v,v)\mid v\in V\rangle`]), ['C'])
check('四元数', names([R`i^2=j^2=k^2=ijk=-1`, R`ij=k`]), ['i', null])
check('γ', names([R`\gamma_\mu\gamma_\nu+\gamma_\nu\gamma_\mu=2g_{\mu\nu}`, R`g=\operatorname{diag}(1,-1,-1,-1)`, R`\gamma_0^2=1`]), ['gamma', 'g', 'gamma'])
// 決まりの行が無い一覧
check('外積代数の商', names([R`\Lambda(V)=T(V)/\langle v\otimes v\mid v\in V\rangle`, R`I=\langle v\otimes v\mid v\in V\rangle`]), [null, null])
check('ふつうの行', names([R`y=x^2`, R`x^2+y^2=1`, R`a_1=2`, R`i^2=-1`, R`uv=5`, R`f(x)=x^2`, R`x^2=f(x)+1`, R`R=e^2`, R`p\wedge q`]), Array(9).fill(null))
check('決まりの文', cliffordRules([R`y=x`, R`v^2=g(v,v)`].map((r) => latexToText(r))), latexToText('v^2=g(v,v)'))

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('cliffordRows: WASM が無いので、サンプルは飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const samples = SAMPLES['ベクトル・行列'].filter((s) => cliffordRules(s.items.map((i) => latexToText(i.latex))) !== null)
  check('サンプルの数', samples.length, 3)
  for (const s of samples) {
    const sliders = s.items.filter((i) => 'param' in i && i.param)
    const rows = s.items.filter((i) => !sliders.includes(i)).map((i) => latexToText(i.latex))
    const params = sliders.map((i) => (i as { param: string }).param)
    const slider = (i: (typeof sliders)[number]) => (i.options as { slider: { min: number; max: number } }).slider
    // スライダーの範囲の全部で、誤りが無く、確かめの行がいつも真
    for (const at of [null, 0, 0.13, 0.5, 0.77, 1]) {
      const values = sliders.flatMap((i) => [at === null ? Number(i.latex.split('=')[1]) : slider(i).min + at * (slider(i).max - slider(i).min), 0])
      for (const row of rows) {
        api.definitions(rows.join('\n'))
        const r = api.plot(row, new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 24, '', none, params.join(','), new Float64Array(values), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, false, 0)
        if (/成り立たない|決められません/.test(r.kind)) throw new Error(`${s.label.slice(0, 12)}: ${row}（${values}）: ${r.kind}`)
      }
    }
  }
}
