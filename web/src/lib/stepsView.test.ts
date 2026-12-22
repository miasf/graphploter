// 反復の歩み（文書 25 の FV4）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- stepsView
// 数の正しさは core/tests/view_steps.rs。ここは、サンプルの行が全部描けて、種類の文・注が届くことと、書き間違いが誤りになることを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/steps.ts'
import { part, readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('stepsView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}) => {
    const texts = rows.map(latexToText)
    api.definitions(texts.join('\n'))
    api.view_settings(viewRequest(view, []))
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    const r = api.plot(
      texts[k], new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
    )
    return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
  }

  // 1. サンプル: 歩みの行は歩みの絵、ほかの行も誤りにならない。1 つ 3 秒以内
  let steps = 0
  for (const sample of Object.values(SAMPLES).flat()) {
    const from = performance.now()
    const sliders = Object.fromEntries(sample.items.filter((i) => i.param).map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    rows.forEach((item, k) => {
      const { kind, scene } = draw(rows.map((i) => i.latex), k, item.options?.view, sliders)
      if (!/operatorname\{(orbit|descent)\}/.test(item.latex)) return
      steps++
      if (scene?.feature !== 'steps' || !scene.frames || scene.graphs.length !== 1) throw new Error(`${item.latex}: 歩みの絵でない（${kind}）`)
      console.log(`  ${[kind, ...(scene?.notes ?? [])].join(' · ')}`)
    })
    const ms = performance.now() - from
    if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
  }
  if (steps < 5) throw new Error(`歩みのサンプルが ${steps} 個`)

  // 2. 初めの点の座標が、そのまま届く（\left( の書き方・スライダー）
  const { scene } = draw([String.raw`G(x,y)=\left(x,y\right)-h\nabla f(x,y)`, 'f(x,y)=x^2+y^2', String.raw`\operatorname{orbit}\left(G,\left(4,1\right),3\right)`], 2, undefined, { h: 0.25 })
  const xs = [...part(scene!, scene!.points[0])].filter((_, i) => i % 3 === 0)
  if (xs.join() !== '4,2,1,0.5') throw new Error(`点 ${xs.join()}`)

  // 3. 書き間違いは、直し方の分かる誤り
  for (const [rows, want] of [
    [[String.raw`\operatorname{orbit}(Q,(4,1),20)`], '写像 Q がありません'],
    [[String.raw`\operatorname{descent}(Q,(4,1),0.1,20)`], '関数 Q がありません'],
    [['f(x,y)=x^2+y^2', String.raw`\operatorname{descent}(f,(4,1),20)`], '歩幅'],
    [['G(x,y)=(y,x)', String.raw`\operatorname{orbit}(G,4,20)`], '引数が 2 個'],
  ] as [string[], string][]) {
    let message = ''
    try {
      draw(rows, rows.length - 1)
    } catch (e) {
      message = (e as Error).message
    }
    if (!message.includes(want)) throw new Error(`${rows.at(-1)}: 「${message}」に「${want}」が無い`)
  }
  console.log('stepsView: すべて成功')
}
