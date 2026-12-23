// 文書 30 の DF2・DF5・DF7・DF9・DF11・DF12 の見方が、互いの行を奪わないこと: 6 本のサンプルの全部の行を計算エンジンに通し、
// 行を引き受けた機能（絵の見出し）と、⚙ の出る新しい見方の組を、決めた答えと比べる。node --experimental-strip-types で流す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES as CHAIN } from './samples/views/chain.ts'
import { SAMPLES as CONVERGENCE } from './samples/views/convergence.ts'
import { SAMPLES as JOINT } from './samples/views/joint.ts'
import { SAMPLES as PLANE_TRANSFORM } from './samples/views/planeTransform.ts'
import { SAMPLES as TRANSPORT } from './samples/views/transport.ts'
import { SAMPLES as TRIPLE_SLICES } from './samples/views/tripleSlices.ts'
import type { PlotItem } from './types.ts'
import { hasFeature } from './views/features.ts'
import { readScene } from './views/scene.ts'
import { viewRequest } from './views/settings.ts'

const NEW = ['joint', 'bands', 'convergence', 'transport', 'plane_transform', 'chain', 'tripleslices'] as const

/** 行ごとの答え: 「引き受けた機能: ⚙ の出る新しい見方」。機能の絵が無い行は - */
const WANT: Record<string, string[][]> = {
  // 乱数の組・ばらつく曲線は、乱数の行のまま重ねる
  JOINT: [['random:', 'random:', 'random: joint', '-:'], ['random:', 'random: bands convergence', '-:'], ['random:', 'random: joint', '-:']],
  // 誤差の図は、今までの行（値・リーマン和・数列）の絵に重ねる
  CONVERGENCE: [
    ['-: convergence', 'convergence: convergence plane_transform', '-: convergence', '-: convergence', '-: convergence'],
    ['-: convergence', 'partition:', 'riemann: convergence'],
    ['convergence: convergence', '-: convergence', '-:', '-:', '-:'],
  ],
  TRANSPORT: [['transport: transport'], ['transport: transport'], ['-: plane_transform', 'transport: transport']],
  PLANE_TRANSFORM: [['plane_transform: plane_transform'], ['plane_transform: plane_transform'], ['plane_transform: plane_transform']],
  CHAIN: [['chain: chain'], ['chain: chain'], ['chain: chain']],
  // 3 つの断面は、画面だけの機能（本体の絵は今までのまま）
  TRIPLE_SLICES: [['-: tripleslices'], ['-: tripleslices'], ['-: tripleslices']],
}

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('distinctViews: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  let failures = 0
  for (const [name, samples] of Object.entries({ JOINT, CONVERGENCE, TRANSPORT, PLANE_TRANSFORM, CHAIN, TRIPLE_SLICES })) {
    const got = Object.values(samples).flat().map((sample) => {
      const sliders = sample.items.filter((i) => i.param)
      const rows = sample.items.filter((i) => !i.param)
      const texts = rows.map((i) => latexToText(i.latex))
      const values = new Float64Array(sliders.flatMap((i) => [Number(i.latex.split('=')[1]), 0]))
      return rows.map((item, k) => {
        const view = item.options?.view
        for (let turn = 0; turn < 200; turn++) {
          api.definitions(texts.join('\n'))
          api.view_settings(viewRequest(view, []))
          const r = api.plot(
            texts[k], new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 40, '', none, sliders.map((i) => i.param).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
            new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, sample.flat === true, 1, true, 0,
          )
          if (r.unfinished) continue
          const scene = readScene(r.scene_head(), () => r.take_scene_data())
          const row = { latex: item.latex, kind: r.kind, view, scene } as unknown as PlotItem
          return `${scene?.feature || '-'}: ${NEW.filter((f) => hasFeature(row, f)).join(' ')}`.trim()
        }
        throw new Error(`${item.latex}: 終わらない`)
      })
    })
    if (JSON.stringify(got) !== JSON.stringify(WANT[name])) {
      failures++
      console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(WANT[name])}`)
    }
  }
  if (failures > 0) throw new Error(`distinctViews: ${failures} 件が違います`)
  console.log('distinctViews: すべて成功')
}
