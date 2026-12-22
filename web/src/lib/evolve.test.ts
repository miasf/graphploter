// 時間発展（文書 25 の FV3）のサンプルを、LaTeX から計算エンジンまで通す: どの行も誤り・ボタン付きの誤りが無く、初めの形と ▶ のコマが届き、
// 作業の切れ目をはさんで最後まで終わる。数の正しさは core/tests/view_evolve.rs。WASM を作っていなければ飛ばす（CI は先に作る）
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/evolve.ts'
import { frameCount, frameOf, readScene } from './views/scene.ts'

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('evolve: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const samples = Object.values(SAMPLES).flat()
  if (samples.length < 3) throw new Error('サンプルが 3 つ無い')
  for (const s of samples) {
    const params = s.items.filter((i) => i.param)
    const rows = s.items.filter((i) => !i.param).map((i) => latexToText(i.latex))
    const names = params.map((p) => p.param!).join(',')
    const values = new Float64Array(params.flatMap((p) => [Number(p.latex.split('=')[1]), 0]))
    const source = rows.find((r) => /_\(t+\)/.test(r))
    if (!source) throw new Error(`時間発展の行が無い: ${s.label}`)
    let asked = 0
    let slowest = 0
    let total = 0
    for (;;) {
      const start = Date.now()
      // 定義は、次の plot 1 回だけに効く
      api.definitions(rows.join('\n'))
      const r = api.plot(
        source, new Float64Array([-10, 10, -10, 10, -10, 10]), 60, 40, '', none, names, values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
        new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
      )
      const scene = readScene(r.scene_head(), () => r.take_scene_data())
      const left = r.unfinished
      const ms = Date.now() - start
      asked++
      total += ms
      slowest = Math.max(slowest, ms)
      if (!scene || scene.problem) throw new Error(`${s.label}: ${scene?.problem ?? '絵が無い'}`)
      if (left && asked < 200) continue
      if (left) throw new Error(`終わらない: ${s.label}（${left}）`)
      const track = scene.frames?.tracks[0]
      if (!track || frameCount(scene) !== 241 || scene.keep.x0 !== undefined) throw new Error(`コマか範囲が違う: ${s.label}`)
      const [first, last] = [frameOf(scene, track, 0), frameOf(scene, track, 240)]
      if (![...first, ...last].every(Number.isFinite) || first.every((v: number, k: number) => v === last[k])) throw new Error(`動いていない: ${s.label}`)
      console.log(`${s.label.slice(0, 16)}… ${total} ms（${asked} 回・1 回の最大 ${slowest} ms） ${[r.kind, ...(scene?.notes ?? [])].join(' · ')}`)
      break
    }
  }
  console.log('evolve: すべて成功')
}
