// 0・1 の関数の 4 つの展開（views/truthForms.ts）: 欄を出す行の見分け・選んだマスの読み書き。
// WASM があれば、サンプルと打った行を画面と同じ手順（LaTeX → 計算エンジンの文 → 絵）で通し、選び方を替えても下の文の行の数が同じことを見る。
// 数の正しさは core/tests/truth_forms.rs。実行: npm test -- truthFormsView
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/truthForms.ts'
import type { PlotItem } from './types.ts'
import { readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'
import { hasTruthForms, isOpenTable, pickCell, TRUTH_SHOWS, TRUTH_SIDES, truthState } from './views/truthForms.ts'

function check(name: string, got: unknown, want: unknown): void {
  const [a, b] = [JSON.stringify(got), JSON.stringify(want)]
  if (a !== b) throw new Error(`${name}: ${a}（答え ${b}）`)
}

const R = String.raw
const cases = (head: string, ...rows: string[]) => `${head}=${R`\begin{cases}`}${rows.join('\\\\')}${R`\end{cases}`}`

// 場合分けの行: 値が 0・1 か、0・1 の演算の式
check('0・1 の場合分け', isOpenTable(cases(R`f\left(x,y\right)`, '1&x+y=2', '0&x+y=0')), true)
check('演算の値', isOpenTable(cases('g(p,q)', R`p\lor q&p+q<2`)), true)
check('文字の値は、条件が 0・1 のとき', isOpenTable(cases('f(x,y)', 'y&x=1')), true)
check('ふつうの場合分け', isOpenTable(cases('f(x,y)', 'xy&x>0', '0&x\\le0')), false)
check('文字の値で、ふつうの条件', isOpenTable(cases('f(x,y)', 'x&x>y', 'y&x\\le y')), false)
check('1 変数', isOpenTable(cases('f(x)', '1&x>0', '0&x\\le0')), false)

const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
check('入れた行は、誤りでも戻せる', hasTruthForms(row('f(x,y)=x+y', { view: { tf: true }, error: '…' })), true)
check('ふつうの関数', hasTruthForms(row('f(x,y)=x+y')), false)
check('スライダー', hasTruthForms(row('a=1', { param: { name: 'a', re: 1, im: 0 } })), false)
check('選んだマス', [pickCell(1, 6), pickCell(3, 0)], [{ tfpick: 25 }, { tfpick: 3 }])

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('truthFormsView: WASM が無いので、絵の確かめを飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const box = new Float64Array([-0.4, 6.1, -1.6, 2.9, -3, 3])
  const draw = (latexes: string[], sliders: Record<string, number>, view: ViewSettings | undefined, flat = true) => {
    const texts = latexes.map((l) => latexToText(l))
    api.definitions(texts.join('\n'))
    api.view_settings(viewRequest(view, []))
    const r = api.plot(
      texts[texts.length - 1], box, 60, 40, '', none, Object.keys(sliders).join(','), new Float64Array(Object.values(sliders).flatMap((v) => [v, 0])), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, flat, 1, flat, 0,
    )
    return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
  }
  let shown = 0
  const counts = new Set<number>()
  const rows: { latexes: string[]; sliders: Record<string, number> }[] = [
    ...Object.values(SAMPLES).flat().flatMap((s) => {
      const knobs = s.items.filter((i) => i.param).map((i) => i.param!)
      const latexes = s.items.filter((i) => !i.param).map((i) => i.latex)
      return Array.from({ length: 2 ** knobs.length }, (_, k) => ({ latexes, sliders: Object.fromEntries(knobs.map((name, j) => [name, (k >> j) & 1])) }))
    }),
    { latexes: [R`f\left(x,y\right)=x\Rightarrow y`], sliders: {} },
    { latexes: [R`f\left(x,y,z,w\right)=\left(x\land y\right)\oplus\left(z\land w\right)`], sliders: {} },
    { latexes: [R`h\left(p,q\right)=p\lor q`, R`\operatorname{walsh}\left(h\right)`], sliders: {} },
    { latexes: [cases(R`f\left(x,y\right)`, '1&x+y=2', '0&x+y=0')], sliders: {} },
  ]
  for (const { latexes, sliders } of rows) {
    for (const [tfshow] of TRUTH_SHOWS) {
      for (const [tfside] of TRUTH_SIDES) {
        for (const flat of [true, false]) {
          const { kind, scene } = draw(latexes, sliders, { tf: true, tfshow, tfside, tfpick: 6 }, flat)
          if (scene?.feature !== 'truth_forms') throw new Error(`${latexes.join(' ; ')}: ${kind}（${scene?.notes.join(' / ')}）`)
          counts.add(scene.notes.length)
          const state = truthState(row(latexes[latexes.length - 1], { scene }))
          check('選んだマス', [state?.form, state?.term], [2, 1])
          if (!state || state.rows !== 2 ** state.variables.length) throw new Error(`項の数 ${state?.rows}・変数 ${state?.variables}`)
          shown++
        }
      }
    }
  }
  check('下の文の行の数', [...counts], [10])
  // 欄は、入れる前の行にも出る
  for (const latexes of [[R`f\left(x,y\right)=x\lor y`], [R`f\left(x,y\right)=x\lor y`, R`\operatorname{walsh}\left(f\right)`], [R`f\left(x,y\right)=x\lor y`, R`\operatorname{cube}\left(f\right)`]]) {
    const { kind, scene } = draw(latexes, {}, undefined)
    check(`欄の出る行 ${latexes[latexes.length - 1]}`, hasTruthForms(row(latexes[latexes.length - 1], { kind, scene: scene ?? undefined })), true)
  }
  const d = draw([R`f\left(x,y\right)=x\lor y`, R`\frac{\partial f}{\partial x}`], {}, undefined)
  check('微分の行には出さない', hasTruthForms(row(R`\frac{\partial f}{\partial x}`, { kind: d.kind, scene: d.scene ?? undefined })), false)
  console.log(`truthFormsView: 絵 ${shown} 枚`)
}
console.log('truthFormsView: ok')
