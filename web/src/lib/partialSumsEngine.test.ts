// 展開のサンプルを、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- partialSumsEngine
// 数の正しさは core/tests/expansions.rs。ここは、どの行も誤りにならず、4 つの図のどれを選んでも図形・注・係数の図が届くことを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/partialSums.ts'
import { EXPAND_MODES, layer } from './views/partialSums.ts'
import { readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('partialSumsEngine: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  let shown = 0
  for (const sample of Object.values(SAMPLES).flat()) {
    const sliders = Object.fromEntries(sample.items.filter((i) => i.param).map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    const texts = rows.map((i) => latexToText(i.latex))
    const half = sample.view?.half ?? 5
    const box = new Float64Array([...(sample.view?.xy ?? [-half, half, -half, half]), -half, half])
    const draw = (k: number, view?: ViewSettings) => {
      api.definitions(texts.join('\n'))
      api.view_settings(viewRequest(view, []))
      const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
      const r = api.plot(
        texts[k], box, 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
        new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, sample.flat === true, 1, sample.flat === true, 0,
      )
      return { kind: r.kind as string, size: r.positions.length, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
    }
    rows.forEach((item, k) => {
      const view = item.options?.view as ViewSettings | undefined
      const from = performance.now()
      draw(k, view)
      if (!view?.exMode) return
      const points = /P_(?:i|\{i,j\})/.test(item.latex)
      for (const [mode, name] of EXPAND_MODES) {
        if (points && (mode === 'of' || mode === 'rest')) continue
        const { kind, size, scene } = draw(k, { ...view, exMode: mode })
        const where = `${sample.label.slice(0, 20)}…「${name}」（${kind}）`
        if (!size) throw new Error(`${where}: 図形が空（${scene?.notes.join(' / ')}）`)
        if (!layer(scene, points ? 'weight' : 'size')) throw new Error(`${where}: 係数の図が無い（${scene?.notes.join(' / ')}）`)
        if (scene!.notes.length !== 3) throw new Error(`${where}: 注が 3 行でない（切り替えで下が揺れる）: ${scene!.notes.join(' / ')}`)
        if (scene!.notes.some((n) => /できません|どの点でも決まりません/.test(n))) throw new Error(`${where}: ${scene!.notes.join(' / ')}`)
        shown++
      }
      console.log(`  ${Math.round(performance.now() - from)} ms ${sample.label.slice(0, 30)}`)
    })
  }
  if (shown !== 4 * 3 + 2 * 3) throw new Error(`見た図が ${shown} 枚`)
  console.log('partialSumsEngine: すべて成功')
}
