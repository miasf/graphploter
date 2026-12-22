// 平面の上の時間発展（文書 25 の FV15）のサンプルとキーを、LaTeX から計算エンジンまで通す: どの行も誤りが無く、スライダーの両端でも解け、
// ▶ のコマが届き、作業の切れ目をはさんで最後まで終わる。数の正しさは core/tests/view_evolve2.rs。WASM を作っていなければ飛ばす（CI は先に作る）
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/evolve2.ts'
import { frameCount, frameOf, readScene } from './views/scene.ts'
import { gridNormals, gridTriangles } from './views/sceneGeometry.ts'
import { VIEW_KEYS } from './views/viewNames.ts'

// 格子の面: 三角形の数と、平らな面・傾いた面の向き
{
  const tri = gridTriangles(3, 2)
  if (tri.join() !== '0,1,4,0,4,3,1,2,5,1,5,4') throw new Error(`格子の三角形: ${tri.join()}`)
  // z = 2x の面の向きは (−2, 0, 1)/√5
  const p = new Float32Array([0, 1, 2].flatMap((j) => [0, 1, 2].flatMap((i) => [i, j, 2 * i])))
  const out = new Float32Array(p.length)
  gridNormals(p, 3, 3, out)
  for (let k = 0; k < 9; k++) {
    const want = [-2, 0, 1].map((v) => v / Math.sqrt(5))
    if (want.some((v, j) => Math.abs(out[3 * k + j] - v) > 1e-6)) throw new Error(`面の向き: ${out.slice(3 * k, 3 * k + 3).join()}`)
  }
}

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('evolve2: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)

  /** 最後まで解いた絵（誤りなら止まる） */
  const solve = (name: string, rows: string[], source: string, params: [string, number][], flat: boolean, coarse: boolean) => {
    let asked = 0
    let slowest = 0
    let total = 0
    let shown = 0
    for (;;) {
      const start = Date.now()
      api.definitions(rows.join('\n'))
      const r = api.plot(
        source, new Float64Array([-10, 10, -10, 10, -10, 10]), 60, 40, '', none, params.map((p) => p[0]).join(','), new Float64Array(params.flatMap((p) => [p[1], 0])),
        '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, flat, 1, coarse, 0,
      )
      const scene = readScene(r.scene_head(), () => r.take_scene_data())
      const left = r.unfinished
      const ms = Date.now() - start
      asked++
      total += ms
      slowest = Math.max(slowest, ms)
      if (!scene || scene.problem) throw new Error(`${name}: ${scene?.problem ?? '絵が無い'}`)
      if (shown === 0 && frameCount(scene) === 241) shown = total
      if (left && asked < 400) continue
      if (left) throw new Error(`終わらない: ${name}（${left}）`)
      const track = scene.frames?.tracks[0]
      if (!track || frameCount(scene) !== 241) throw new Error(`コマの数が違う: ${name}（${frameCount(scene)}。${scene.notes.join(' · ')}）`)
      const [first, last] = [frameOf(scene, track, 0), frameOf(scene, track, 240)]
      if (![...first, ...last].every(Number.isFinite) || first.every((v: number, k: number) => v === last[k])) throw new Error(`動いていない: ${name}`)
      return { scene, line: `${name} 初めの全部のコマ ${shown} ms・確かめまで ${total} ms（${asked} 回・1 回の最大 ${slowest} ms） ${scene.notes.join(' · ')}` }
    }
  }

  const samples = Object.values(SAMPLES).flat()
  if (samples.length !== 3) throw new Error('サンプルが 3 つ無い')
  for (const s of samples) {
    const sliders = s.items.filter((i) => i.param)
    const rows = s.items.filter((i) => !i.param).map((i) => latexToText(i.latex))
    const source = rows.find((r) => /_\(t+\)/.test(r))
    if (!source || sliders.length === 0) throw new Error(`時間発展の行かスライダーが無い: ${s.label}`)
    const own = sliders.map((p): [string, number] => [p.param!, Number(p.latex.split('=')[1])])
    const { scene, line } = solve(s.label.slice(0, 14), rows, source, own, s.flat !== false, false)
    if (scene.keep.x0 !== undefined) throw new Error(`範囲が行に書いていない: ${s.label}`)
    if (s.flat === false ? scene.fills[0]?.grid?.[0] !== 130 : scene.cells?.w !== 128) throw new Error(`絵の形が違う: ${s.label}`)
    console.log(line)
    // スライダーの両端でも（動かしている間の粗い計算で）
    for (const p of sliders) {
      const { min, max } = p.options!.slider!
      for (const v of [min, max]) solve(`${s.label.slice(0, 14)} ${p.param} = ${v}`, rows, source, own.map(([n, w]) => [n, n === p.param ? v : w]), true, true)
    }
  }

  // キー（長押しの候補も）で入る式は、そのまま描ける
  const inserts = VIEW_KEYS.filter((k) => k.group === '時間発展').flatMap((k) => [k, ...(k.variants ?? [])])
  const plane = inserts.filter((k) => k.insert.includes('x,y,0'))
  if (plane.length < 3) throw new Error('平面の上のキーが足りない')
  for (const k of plane) {
    const source = latexToText(k.insert)
    const { scene } = solve(k.label, [source], source, [], true, true)
    if (!scene.cells) throw new Error(`塗りでない: ${k.label}`)
  }
  console.log('evolve2: すべて成功')
}
