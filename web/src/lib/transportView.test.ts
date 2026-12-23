// 時間で変わる流れと、運ばれる領域（文書 30 の DF7）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- transportView
// 数の正しさは core/tests/view_transport.rs。ここは、書き方ごとに同じ場と読まれること・⚙ を出す行・サンプルの行が、スライダーの範囲の全部で描けることを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/transport.ts'
import type { PlotItem } from './types'
import { hasFeature } from './views/features.ts'
import { FLOW_DISK } from './views/flowRow.ts'
import { part, readScene } from './views/scene.ts'
import { savedViewSettings, viewRequest, type ViewSettings } from './views/settings.ts'

// 1. ⚙ を出す行（種類の文は計算エンジンのもの）
const shown = (latex: string, kind: string, more: object = {}) => hasFeature({ latex, kind, ...more } as unknown as PlotItem, 'transport')
const rows: [string, string, boolean][] = [
  [String.raw`\left(-y,x\right)`, 'ベクトル場', true],
  [String.raw`F\left(x,y\right)=\left(y,-x\right)`, 'F の定義（ベクトル場）', true],
  [String.raw`F\left(x,y,t\right)=\left(1,\cos t\right)`, 'F の定義（立体 F(u, v, t)）', true],
  [String.raw`\vec{F}\left(x,y,t\right)=\left(y,t\right)`, 'F⃗ の定義（立体 F(u, v, t)）', true],
  [String.raw`S\left(u,v,t\right)=\left(u,v,t\right)`, 'S の定義（立体 S(u, v, t)）', false],
  [String.raw`x'=y,y'=-x`, '常微分方程式の解曲線', true],
  [String.raw`\dot{x}=y,\ \dot{y}=-x`, '常微分方程式の解曲線', true],
  [String.raw`\frac{dx}{dt}=y,\frac{dy}{dt}=-x`, '常微分方程式の解曲線', true],
  [String.raw`y''=-y`, '常微分方程式の解曲線', false],
  [String.raw`y'=x+y`, '常微分方程式の解曲線', false],
  [String.raw`\left(1,\cos t\right)`, '媒介変数表示の曲線', false],
  ['y=x^2', 'y = f(x)', false],
]
for (const [latex, kind, want] of rows) if (shown(latex, kind) !== want) throw new Error(`${latex}: ⚙ が ${want ? '出ない' : '出る'}`)
if (!shown('(x,t)', '', { error: '誤り', view: { flow: true } })) throw new Error('⚙ を入れた行が誤りになると、⚙ が消える')

for (const item of Object.values(SAMPLES).flat().flatMap((s) => s.items)) {
  const view = item.options?.view
  if (view && JSON.stringify(savedViewSettings(view)) !== JSON.stringify(view)) throw new Error(`${item.latex}: 保存で変わる`)
}

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('transportView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const read = (latex: string) => (latex.includes('=') && /^[A-Z]=/.test(latex) ? latexToSetText(latex) : latexToText(latex))
  /** 終わるまで同じ頼みを出した絵（画面と同じ） */
  const draw = (lines: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}) => {
    const texts = lines.map(read)
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    for (let round = 0; round < 400; round++) {
      api.definitions(texts.join('\n'))
      api.view_settings(viewRequest(view, []))
      const r = api.plot(
        texts[k], new Float64Array([-4, 4, -3, 3, -4, 4]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
        new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
      )
      if (r.unfinished() === '') return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
    }
    throw new Error(`${lines[k]}: 計算が終わらない`)
  }

  // 2. サンプル: スライダーの下端・初めの値・上端で描ける
  for (const sample of Object.values(SAMPLES).flat()) {
    const params = sample.items.filter((i) => i.param)
    const lines = sample.items.filter((i) => !i.param)
    const k = lines.findIndex((i) => i.options?.view)
    const start = Object.fromEntries(params.map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const tries = [start, ...params.flatMap((i) => [i.options!.slider!.min, i.options!.slider!.max].map((v) => ({ ...start, [i.param!]: v })))]
    for (const sliders of tries) {
      const from = performance.now()
      const { kind, scene } = draw(lines.map((i) => i.latex), k, lines[k].options!.view, sliders)
      if (scene?.feature !== 'transport' || !scene.frames) throw new Error(`${lines[k].latex} ${JSON.stringify(sliders)}: ${kind} ${scene?.notes}`)
      if (scene.notes.some((n) => /ありません|止まりました|発散します/.test(n))) throw new Error(`${lines[k].latex}: ${scene.notes}`)
      const ms = performance.now() - from
      console.log(`  ${JSON.stringify(sliders)} ${Math.round(ms)} ms: ${scene.notes[0]}`)
      if (ms > 6000) throw new Error(`${sample.label}: ${ms} ms`)
    }
  }

  // 3. 同じ場のいろいろな書き方は、同じ道になる
  const view = { flow: true, flowx: 1, flowy: 0, flowto: 4 }
  const path = (latex: string) => {
    const { kind, scene } = draw([latex], 0, view)
    const l = scene?.lines.find((l) => l.name.includes('粒子の道'))
    if (!scene || !l) throw new Error(`${latex}: ${kind} ${scene?.notes}`)
    return part(scene, l).join()
  }
  const plain = path(String.raw`\left(y,-x+\cos t\right)`)
  for (const other of [
    String.raw`F\left(x,y,t\right)=\left(y,-x+\cos t\right)`,
    String.raw`\vec{F}\left(x,y,t\right)=\left(y,\cos\left(t\right)-x\right)`,
    String.raw`\mathbf{F}(t,x,y)=(y,-x+\cos t)`,
    String.raw`x'=y,y'=-x+\cos t`,
    String.raw`\dot{x}=y,\ \dot{y}=-x+\cos t`,
    String.raw`\frac{dx}{dt}=y,\frac{dy}{dt}=-x+\cos t`,
  ]) {
    const a = path(other).split(',').map(Number)
    const b = plain.split(',').map(Number)
    if (a.length !== b.length || a.some((v, i) => Math.abs(v - b[i]) > 1e-5)) throw new Error(`${other}: 道が違う`)
  }

  // 4. 運ぶ領域: 打った行の集合を選べる。選択肢は計算エンジンが答える
  const { scene } = draw([String.raw`\left(x,-y\right)`, String.raw`B=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`], 0, { flowset: 'B', flowto: 1 })
  if (!scene?.graphs.some((g) => g.title.includes('面積'))) throw new Error(`集合 B を運べない: ${scene?.notes}`)
  if (!draw([String.raw`\left(x,-y\right)`], 0, { flowset: FLOW_DISK }).scene?.handles.length) throw new Error('丸い領域をつまめない')
}
console.log('transportView: OK')
