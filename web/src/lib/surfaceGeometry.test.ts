// 曲面の法線・主方向・平行移動（文書 30 の DF6）の画面の側: 出す行・小窓の場所と描く順・つまんだ点の値・サンプル。node --experimental-strip-types で流す
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { hasFeature } from './views/features.ts'
import { isSurfaceRow, paintSphere, slideValue, sphereBox, sphereRow, type Pen } from './views/sphere.ts'
import { readScene, type SceneData } from './views/scene.ts'
import { SAMPLES } from './samples/views/surfaceGeometry.ts'
import { latexToText } from './latex.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const row = (more: object) => ({ latex: 'z=xy', kind: 'z = f(x, y)', visible: true, ...more }) as unknown as PlotItem

// 1. ⚙ を出す行: 計算エンジンが始点の名前を知らせた面だけ
check('面の行', isSurfaceRow(row({ geodesicVars: ['x', 'y'] })), true)
check('曲線の行', isSurfaceRow(row({})), false)
check('誤りの行', isSurfaceRow(row({ geodesicVars: ['x', 'y'], error: '誤り' })), false)
check('⚙ の表', hasFeature(row({ geodesicVars: ['u', 'v'] }), 'surface_geometry'), true)

// 2. 小窓を出す行と場所
const layer = (points: number[], at: number, more: object = {}) => ({ role: 'main', tone: 0, name: '', at, n: points.length, values: null, range: null, palette: 'value', pieces: [], tags: [], pick: '', ...more })
const front = [0, 0, 1, 0.1, 0, 0.99, 0, 0.1, 0.99]
const back = front.map((v, k) => (k % 3 === 2 ? -v : v))
const scene = {
  surface: { names: ['u', 'v'], ranges: [[0, 1], [0, 1]], at: [0, 0], lines: [], points: [layer([0, 0, 1], 0, { name: '1' })], fills: [layer(front, 0), layer(back, 9)] },
  data: new Float32Array([...front, ...back]),
} as unknown as SceneData
const on = row({ view: { normals: true }, scene })
check('いちばん上の見えている行', sphereRow([row({ view: { normals: true }, scene, visible: false }), row({ scene }), on])?.view?.normals, true)
check('絵が届く前', sphereRow([row({ view: { normals: true } })]), undefined)
check('ほかの小窓が無い', sphereBox(false, 0, 800), { size: 208, right: 8, bottom: 8 })
check('ほかの小窓の上', sphereBox(false, 188, 800), { size: 208, right: 8, bottom: 196 })
check('収まらなければ左下', sphereBox(true, 300, 400), { size: 128, left: 8, bottom: 8 })

// 3. 描く順: 裏側をうすく先に、表側を後に
const order: string[] = []
const pen: Pen = {
  fill: (_p, _c, f) => order.push(f ? '表の塗り' : '裏の塗り'),
  line: () => order.push('線'),
  dot: (x, y, _c, f, _r, label) => order.push(`点${label}${f}${x}${y}`),
}
paintSphere(scene, { right: [1, 0, 0], up: [0, 1, 0], back: [0, 0, 1] }, [0, 0, 1], [1, 1, 1], pen)
check('裏 → 表', order, ['裏の塗り', '表の塗り', '点1true00'])

// 4. つまんだ点: 動いた分 × 傾き。端で止まる・つながる向きは回り込む
const slide = (more: object = {}) => ({ slide: 'spot0', value: 3, slope: [0.5, 0, 0] as [number, number, number], range: [0, 4] as [number, number], around: false, ...more })
check('動かす', slideValue(slide(), [1, 0, 0], [2, 5, 5]), 3.5)
check('端で止まる', slideValue(slide({ value: 3.9 }), [0, 0, 0], [1, 0, 0]), 4)
check('回り込む', Number(slideValue(slide({ value: 3.9, around: true }), [0, 0, 0], [1, 0, 0]).toFixed(9)), 0.4)
check('1 回の動きは範囲の 1/4 まで', slideValue(slide({ value: 0 }), [0, 0, 0], [100, 0, 0]), 1)
check('決まらない傾き', slideValue(slide({ slope: [NaN, 0, 0] }), [0, 0, 0], [1, 0, 0]), 3)

// 5. 欄の式は、計算エンジンの読める文になる
check('曲線の式', latexToText(String.raw`\left(\frac{\pi}{3},t\right)`).replace(/\s/g, ''), '(((pi)/(3)),t)')
check('角の並び', latexToText(String.raw`\left(1,0\right),\left(2,0\right),\left(1.5,1\right)`).replace(/\s/g, ''), '(1,0),(2,0),(1.5,1)')

// 6. 計算エンジンの答え（WASM があるとき）: 行 → 絵の見出し
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (existsSync(wasm)) {
  const core = await import('../wasm-core/graph_core.js')
  core.initSync({ module: readFileSync(wasm) })
  for (const [title, list] of Object.entries(SAMPLES)) {
    for (const s of list) {
      const sliders = s.items.filter((it) => it.param)
      const surface = s.items.find((it) => it.options?.view)!
      const half = s.view!.half!
      const values = (which: (it: (typeof sliders)[number]) => number) => Float64Array.from(sliders.flatMap((it) => [which(it), 0]))
      const now = (it: (typeof sliders)[number]) => Number(it.latex.split('=')[1])
      const ends = [now, (it: (typeof sliders)[number]) => it.options!.slider!.min, (it: (typeof sliders)[number]) => it.options!.slider!.max]
      for (const at of ends) {
        core.view_settings(Object.entries(surface.options!.view!).filter(([k]) => !k.startsWith('panel.')).map(([k, v]) => `${k}=${v}`).join('\n'))
        const pole = title === '物理'
        const r = core.plot(
          latexToText(surface.latex), new Float64Array([-half, half, -half, half, -half, half]), 40, 40, 'u,v', new Float64Array(pole ? [0, 2 * Math.PI, -Math.PI / 2, Math.PI / 2] : [0, 2 * Math.PI, 0, 2 * Math.PI]),
          sliders.map((it) => it.param).join(','), values(at), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', new Float64Array(), 16,
          new Float64Array(10), new Float64Array(5), 0, 0, false, false, 1, false, 0,
        )
        const drawn = readScene(r.scene_head(), () => r.take_scene_data())
        const name = `${title}（${sliders.map((it) => `${it.param}=${at(it)}`)}）`
        check(`${name} の絵`, [drawn?.feature, drawn?.over, drawn?.problem], ['surface_geometry', true, null])
        check(`${name} の誤りの文`, drawn?.notes.filter((n) => /決まりません（|矢印を運ぶ:|誤差が大きい|数値では/.test(n)), [])
        if (title === '名前のある曲面') check(`${name} の単位球`, (drawn?.surface?.fills.length ?? 0) > 0 && drawn!.handles.length === 1 && 'slide' in drawn!.handles[0].write[0]!, true)
        if (pole) check(`${name} のコマ`, drawn?.frames?.tracks[0].layer, 'arrows')
        r.free()
      }
    }
  }
} else console.log('WASM が無いので、計算エンジンの答えは飛ばした')

if (failures > 0) throw new Error(`${failures} 件が期待と違う`)
console.log('surfaceGeometry: OK')
