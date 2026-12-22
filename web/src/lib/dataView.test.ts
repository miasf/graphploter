// データの点と当てはめ（文書 25 の FV2）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- dataView
// 数の正しさは core/tests/view_data.rs。ここは、サンプルの行が全部描けて、種類の文・注・ボタンが届くことと、書き間違いが誤りになることを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { missingParams } from './params.ts'
import { pointsFromTable, withPoint } from './pointInput.ts'
import { SAMPLES } from './samples/views/data.ts'
import { part, readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('dataView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}, flat = true) => {
    const texts = rows.map(latexToText)
    api.definitions(texts.join('\n'))
    api.view_settings(viewRequest(view, []))
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    const r = api.plot(
      texts[k], new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, flat, 1, flat, 0,
    )
    return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
  }
  const failure = (rows: string[], sliders: Record<string, number> = {}) => {
    try {
      draw(rows, rows.length - 1, undefined, sliders)
    } catch (e) {
      return String(e)
    }
    throw new Error(`${rows.at(-1)}: 誤りになるはず`)
  }

  // 1. サンプル: 当てはめ・補間の行は注が付き、ほかの行も誤りにならない。1 つ 3 秒以内
  let commands = 0
  for (const sample of Object.values(SAMPLES).flat()) {
    const from = performance.now()
    const sliders = Object.fromEntries(sample.items.filter((i) => i.param).map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    rows.forEach((item, k) => {
      const { kind, scene } = draw(rows.map((i) => i.latex), k, item.options?.view, sliders, sample.flat === true)
      if (!/operatorname\{(fit|interp|spline|bezier)\}/.test(item.latex)) return
      commands++
      if (scene?.feature !== 'data' || !scene.over || scene.notes.length === 0) throw new Error(`${item.latex}: 注が無い（${kind}）`)
      console.log(`  ${[kind, ...(scene?.notes ?? [])].join(' · ')}`)
    })
    const ms = performance.now() - from
    console.log(`  ${sample.label.slice(0, 20)}: ${ms.toFixed(0)} ms`)
    if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
  }
  if (commands < 6) throw new Error(`命令の行が ${commands} 個`)

  // 2. 残差の線と、決まった値のスライダー。残差の線は (0, 1) から (0, 0.9) まで
  const P = 'P=[(0,1),(1,2),(3,2),(4,5)]'
  const { scene } = draw([P, String.raw`f(x)=\operatorname{fit}(P,ax+b)`], 1)
  const line = [...part(scene!, scene!.lines[0])].slice(0, 6).map((v) => v.toFixed(3))
  if (line.join() !== '0.000,1.000,0.000,0.000,0.900,0.000') throw new Error(`残差の線 ${line}`)
  const rows = scene!.actions.flatMap((a) => ('rows' in a ? a.rows : []))
  if (rows.join() !== 'a=0.8,b=0.9') throw new Error(`スライダーの行 ${rows}`)
  // ボタンで足す行は、スライダーとして読める文（ギリシャ文字・添字）
  const greek = draw([P, String.raw`f(x)=\operatorname{fit}(P,\alpha x+\beta_1)`], 1).scene!.actions.flatMap((a) => ('rows' in a ? a.rows : []))
  if (greek.join() !== String.raw`\alpha=0.8,\beta_{1}=0.9`) throw new Error(`スライダーの行 ${greek}`)
  // つかめる点は、行の中の数の番号
  const handles = draw([P], 0).scene!.handles
  if (handles.length !== 4 || JSON.stringify(handles[2].write) !== '[{"number":4},{"number":5},null]') throw new Error(`つかめる点 ${JSON.stringify(handles)}`)

  // 3. 貼った表・足した点が、そのまま当てはめに使える
  const pasted = withPoint(`Q=${pointsFromTable('x\ty\n０\t１\n1\t3\n')}`, [2, 5])!
  const exact = draw([pasted, String.raw`f(x)=\operatorname{fit}(Q,ax+b)`], 1).scene!
  if (exact.notes[0] !== 'a = 2、b = 1' || !exact.notes[1].includes('どの点も式の上')) throw new Error(`貼った表 ${exact.notes}`)

  // 点 1 つの並び（空の並びに初めの点を足した所）も、点の並びの行
  const one = draw([withPoint('P=[]', [1, 2])!], 0).kind
  if (!one.startsWith('P の定義')) throw new Error(`点 1 つの並び ${one}`)

  // 4. 決める文字はスライダーの提案にならず、書き間違いは直し方の分かる誤りになる
  for (const [bad, want, names] of [
    [[String.raw`f(x)=\operatorname{fit}(P,ax+b)`], '点の並び P がありません', []],
    [['P=[(0,1),(1,c)]', String.raw`f(x)=\operatorname{fit}(P,ax+b)`], 'P の 2 番目の点', ['c']],
    [['P=[(0,1)]', String.raw`f(x)=\operatorname{fit}(P,ax+b)`], '点が足りません: a, b の 2 個', []],
    [['P=[(1,1),(1,2),(2,0)]', String.raw`g(x)=\operatorname{spline}(P)`], 'x = 1 の点が 2 つ', []],
    [[P, String.raw`f(x)=\operatorname{fit}(P)`], 'fit(P, ax + b) の形', []],
    [[P, String.raw`f(x)=\operatorname{fit}(P,ay+b)`], '文字にそろえて', []],
    [['L=[1,2,4]', 'L_5'], '5 番目はありません', []],
  ] as [string[], string, string[]][]) {
    const message = failure(bad)
    if (!message.includes(want)) throw new Error(`${bad.at(-1)}: ${message}`)
    if (missingParams(message).join() !== names.join()) throw new Error(`${bad.at(-1)}: スライダーの提案 ${missingParams(message)}`)
  }
  console.log('dataView: OK')
}
