// 平面の点の図形（文書 25 の FV12）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- planeView
// 数の正しさは core/tests/view_plane.rs と core/fieldnum/src/plane.rs。ここは、サンプルの行がスライダーの動く範囲の全部で描けること、
// キーで入る式がそのまま描けること、⚙ の値が届くことを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/plane.ts'
import { readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'
import { VIEW_KEYS } from './views/viewNames.ts'

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('planeView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const read = { typed: latexToSetText, before: latexToText }
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}, how: keyof typeof read = 'before') => {
    const texts = rows.map(read[how])
    api.definitions(texts.join('\n'))
    api.view_settings(viewRequest(view, []))
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    const r = api.plot(
      texts[k], new Float64Array([-6, 6, -4, 4, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
    )
    return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
  }
  const expect = (ok: boolean, what: string) => {
    if (!ok) throw new Error(what)
  }

  // 1. サンプル: スライダー 1 つずつを端から端まで動かして、どの行も描ける
  let commands = 0
  for (const sample of Object.values(SAMPLES).flat()) {
    const params = sample.items.filter((i) => i.param)
    const start = Object.fromEntries(params.map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    for (const p of params) {
      const { min, max } = p.options!.slider as { min: number; max: number }
      for (let n = 0; n <= 40; n++) {
        const sliders = { ...start, [p.param!]: Number((min + ((max - min) * n) / 40).toFixed(4)) }
        rows.forEach((item, k) => {
          const { kind, scene } = draw(rows.map((i) => i.latex), k, item.options?.view, sliders)
          if (!/^\\operatorname\{(hull|delaunay|voronoi)\}/.test(item.latex)) return
          commands++
          expect(scene?.feature === 'data' && !scene.over && scene.notes.length > 0 && scene.lines.length > 0, `${item.latex}: 絵が無い（${kind}）`)
        })
      }
    }
  }
  expect(commands === 7 * 41, `命令の行が ${commands} 回`)

  // 2. キーで入る式の空欄に P を入れると、そのまま描ける（新しく打った行の形でも）
  const P = String.raw`P=\left[\left(0,0\right),\left(4,0\right),\left(0,3\right),\left(1,1\right)\right]`
  for (const name of ['hull', 'delaunay', 'voronoi']) {
    const key = VIEW_KEYS.find((k) => k.label === name)!
    for (const how of ['before', 'typed'] as const) {
      const { scene, kind } = draw([P, key.insert.replace('#?', 'P')], 1, undefined, {}, how)
      expect(scene?.feature === 'data' && scene.points[0].count === 4, `${name}（${how}）: ${kind}`)
    }
  }

  // 3. 波括弧で書いた点・乱数の組・集合としての凸包
  for (const how of ['before', 'typed'] as const) {
    expect(/頂点 3 個/.test(draw([String.raw`P=\{(0,0),(4,0),(0,3)\}`, String.raw`\operatorname{hull}(P)`], 1, undefined, {}, how).kind), `波括弧（${how}）`)
    expect(/A の定義.*頂点 3 個/.test(draw([P, String.raw`A=\operatorname{hull}(P)`], 1, undefined, {}, how).kind), `名前（${how}）`)
    const area = draw([P, String.raw`\operatorname{area}(\operatorname{hull}(P))`], 1, undefined, {}, how)
    expect(/6/.test(area.kind), `面積（${how}）: ${area.kind}`)
    draw([P, String.raw`(1,1)\in\operatorname{hull}(P)`], 1, undefined, {}, how)
  }
  const cloud = draw([String.raw`X\sim N(0,1)`, String.raw`Y\sim N(0,1)`, String.raw`\operatorname{voronoi}((X,Y))`], 2, { n: 50 })
  expect(/50 個/.test(cloud.kind), cloud.kind)

  // 4. ⚙: 外接円・最小全域木・色なし
  const layers = (name: string, view?: ViewSettings) => draw([P, String.raw`\operatorname{${name}}(P)`], 1, view).scene!
  expect(layers('delaunay').lines.length === 1 && layers('delaunay', { circles: true, tree: true }).lines.length === 3, '外接円と最小全域木')
  expect(layers('delaunay', { triangle: 0 }).fills.length === 2, 'たたいた三角形')
  expect(layers('voronoi').fills.length === 1 && layers('voronoi', { colors: false }).fills.length === 0, '色なし')
  expect(layers('hull', { points: false }).points.length === 1, '使った点')
  console.log('planeView: すべて成功')
}
