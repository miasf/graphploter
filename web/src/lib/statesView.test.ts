// 名前の自由な系（文書 25 の FV7）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- statesView
// 数の正しさは core/tests/view_states.rs。ここは、書き方ごとに同じ系と読まれること・サンプルの行が全部描けること・書き間違いが誤りになることを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/states.ts'
import { part, readScene, type SceneData } from './views/scene.ts'

import { savedViewSettings, viewRequest, type ViewSettings } from './views/settings.ts'

/** 種類の文と注を 1 行に（画面は別々に出す） */
const said = (kind: string, scene: SceneData | null) => [kind, ...(scene?.notes ?? [])].join(' · ')

// 1. ⚙ の式: 欄の LaTeX を変換したものが、計算エンジンに送る文（サンプルに書いたもの）と同じ。保存しても残る
for (const item of Object.values(SAMPLES).flat().flatMap((s) => s.items)) {
  const view = item.options?.view
  for (const key of ['axes', 'watch']) {
    if (view?.[key] !== undefined && latexToText(String(view[`${key}Latex`])).trim() !== view[key]) throw new Error(`${item.latex}: ${key} が ${view[key]} と違う`)
  }
  if (view && JSON.stringify(savedViewSettings(view)) !== JSON.stringify(view)) throw new Error(`${item.latex}: 保存で変わる`)
}

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('statesView: WASM が無いので飛ばした（npm run wasm -- --fast）')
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

  // 2. サンプル: 系の行は系の絵、ほかの行も誤りにならない。1 つ 3 秒以内
  let systems = 0
  for (const sample of Object.values(SAMPLES).flat()) {
    const from = performance.now()
    const sliders = Object.fromEntries(sample.items.filter((i) => i.param).map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    rows.forEach((item, k) => {
      const { kind, scene } = draw(rows.map((i) => i.latex), k, item.options?.view, sliders)
      if (!item.latex.includes("'")) return
      systems++
      // 状態が 1 つの系（頭打ちになる増え方）には、保存する量が無い
      const one = /状態 [^,]*（/.test(said(kind, scene))
      if (scene?.feature !== 'states' || !scene.frames || scene.graphs.length < (one ? 1 : 2) || (!one && !said(kind, scene).includes('は保存'))) throw new Error(`${item.latex}: ${said(kind, scene)}`)
      console.log(`  ${said(kind, scene)}`)
    })
    const ms = performance.now() - from
    if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
  }
  if (systems < 5) throw new Error(`系のサンプルが ${systems} 個`)

  // 3. 同じ系のいろいろな書き方（点を重ねた記号・分数の形・\prime・cases・\left(）は、同じ線になる
  const line = (latex: string) => {
    const { kind, scene } = draw([latex], 0)
    if (scene?.feature !== 'states') throw new Error(`${latex}: ${kind}`)
    return part(scene, scene.lines[0]).join()
  }
  const plain = line(String.raw`q'=p,p'=-\sin q,q(0)=1,p(0)=0`)
  for (const other of [
    String.raw`\dot{q}=p,\ \dot{p}=-\sin q,\ q\left(0\right)=1,\ p\left(0\right)=0`,
    String.raw`\frac{dq}{dt}=p,\frac{dp}{dt}=-\sin\left(q\right),q(0)=1,p(0)=0`,
    String.raw`q^{\prime}=p,p^{\prime}=-\sin q,q(0)=1,p(0)=0`,
    String.raw`\begin{cases}q'=p\\p'=-\sin q\\q(0)=1\\p(0)=0\end{cases}`,
    String.raw`\ddot{q}=-\sin q,q(0)=1,q'(0)=0`,
    String.raw`\frac{d^2q}{dt^2}=-\sin q,q(0)=1,q'(0)=0`,
  ]) {
    if (line(other) !== plain) throw new Error(`${other}: 線が違う`)
  }

  // 4. 書き間違いは、直し方の分かる誤り
  for (const [rows, want] of [
    [[String.raw`q'=p,p=-\sin q`], '導関数の式'],
    [[String.raw`\theta'=\omega,\omega'=-\frac{g}{L}\sin\theta`], "変数 'g' はここでは使えません"],
    [["q'=p,p'=-q", 'y=qx'], '微分方程式の行の状態です'],
  ] as [string[], string][]) {
    let message = ''
    try {
      draw(rows, rows.length - 1)
    } catch (e) {
      message = (e as Error).message
    }
    if (!message.includes(want)) throw new Error(`${rows.at(-1)}: 「${message}」に「${want}」が無い`)
  }
  console.log('statesView: すべて成功')
}
