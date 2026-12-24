// 2 変数のフーリエ変換・ラドン変換（文書 30 の DF9）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。
// 実行: npm test -- planeTransformView。数の正しさは core/tests/view_plane_transform.rs。ここは、⚙ を出す行・小窓でつまんだ値・サンプルが描けることを見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/planeTransform.ts'
import { hasFeature } from './views/features.ts'
import { dragged, grabOf, paint, PASSES, passShape, phaseColor, rounded, sinogramPoint, valueAt, type PassShape } from './views/planePane.ts'
import { readScene, type SceneData } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
}

// 1. ⚙ を出す行
const row = (latex: string, kind: string, more: object = {}) => ({ latex, kind, ...more }) as unknown as Parameters<typeof hasFeature>[0]
for (const [r, want] of [
  [row('z=x+y', 'z = f(x, y)'), true],
  [row('f(x,y)=x+y', 'f の定義（z = f(x, y)）'), true],
  [row('z=xy', 'z の値で塗り分け'), true],
  [row('f(x,y)=xy', 'f の定義（z の値で塗り分け）'), true],
  [row(String.raw`x^2+y^2\le1`, '不等式の領域'), true],
  [row(String.raw`A=\left\{(x,y)\mid x^2+y^2\le1\right\}`, 'A の定義'), true],
  [row('y=x^2', 'y = f(x)'), false],
  [row('x^2+y^2=1', '陰関数の曲線'), false],
  [row('a=1', 'パラメータ', { param: {} }), false],
  [row('z=x+y', 'z = f(x, y)', { error: 'だめ' }), false],
  // 値だけの行は、3D では種類の文が z = f(x, y)（高さが値の平面）
  [row('1+1', 'z = f(x, y)', { value: { re: 2, im: 0 } as never }), false],
  // もう入れてある行は、種類の文が変わっても消えない
  [row('y=x^2', 'y = f(x)', { view: { pfMode: 'fourier' } }), true],
] as const) check(`${r.latex} の ⚙`, hasFeature(r, 'plane_transform'), want)

// 2. 小窓でつまんだ所と、書く値
const shape = (kind: PassShape['kind'], more: Partial<PassShape> = {}): PassShape => ({ kind, r: 2, q: 1, a: 0, w: 0.5, u: 1, v: 0, ...more })
check('全部', grabOf(shape(''), 1, 1), null)
check('円', [grabOf(shape('low'), 0, 0), dragged(shape('low'), 'pfR', 3, 4, 0.1)], ['pfR', { pfR: 5 }])
check('輪の近いほうの縁', [grabOf(shape('ring'), 1.2, 0), grabOf(shape('ring'), 0, -1.9)], ['pfQ', 'pfR'])
check('輪の内と外は追い越さない', [dragged(shape('ring'), 'pfQ', 3, 0, 0.1), dragged(shape('ring'), 'pfR', 0.5, 0, 0.1)], [{ pfQ: 2 }, { pfR: 1 }])
check('帯の縁と真ん中', [grabOf(shape('strip'), 3, 0.45), grabOf(shape('strip'), 3, 0.05)], ['pfW', 'pfA'])
check('帯の幅と向き', [dragged(shape('strip'), 'pfW', 3, -0.7, 0.1), dragged(shape('strip'), 'pfA', -1, -1, 0.1), dragged(shape('strip'), 'pfA', -1, 0, 0.1)], [{ pfW: 0.7 }, { pfA: 45 }, { pfA: 0 }])
check('点を置く・反対側の縁', [grabOf(shape('spot', { r: 0.2 }), 0, 1), dragged(shape('spot'), 'at', 0.123, -0.456, 0.1), grabOf(shape('spot', { r: 0.2 }), -1.2, 0), dragged(shape('spot', { r: 0.2 }), 'pfR', -1.5, 0, 0.1)], ['at', { pfU: 0.12, pfV: -0.46 }, 'pfR', { pfP: 0.5 }])
check('丸め', [rounded(0.123456, 0.01), rounded(123.456, 10), rounded(-0.0001, 0.1)], [0.123, 123, 0])
check('同じ直線', [sinogramPoint(30, 1), sinogramPoint(210, 1), sinogramPoint(-150, 1), sinogramPoint(180, 0.5)], [[30, 1], [30, -1], [30, -1], [0, -0.5]])
check('覚えさせた値', passShape({ view: { pfPass: 'low' }, scene: { keep: { pfR: '0.7' } } as unknown as SceneData }).r, 0.7)
check('知らない形は全部', passShape({ view: { pfPass: 'x' }, scene: undefined }).kind, '')
check('選択肢', PASSES.map((p) => p[0]), ['', 'low', 'high', 'ring', 'strip', 'spot'])
// 位相の色: 1 周で元に戻り、反対の向きは違う色
const far = (a: readonly number[], b: readonly number[]) => Math.hypot(...a.map((v, k) => v - b[k]))
if (far(phaseColor(-Math.PI), phaseColor(Math.PI)) > 1e-9 || far(phaseColor(0), phaseColor(Math.PI)) < 0.5) throw new Error('位相の色')

// 3. 色を塗る: 画像は上の行から。値の無い所は背景
{
  const image = { name: 'size', w: 2, h: 2, rect: [0, 2, 0, 2] as [number, number, number, number], range: [0, 1] as [number, number], at: 0, n: 4 }
  const scene = { data: new Float32Array([0, 1, NaN, 0]) } as unknown as SceneData
  const out = new Uint8ClampedArray(16)
  paint(scene, image, out, [1, 1, 1])
  check('左上は値が無い', [...out.slice(0, 4)], [255, 255, 255, 255])
  check('右上と左下は同じ色', [...out.slice(4, 8)], [...out.slice(8, 12)])
  check('値', [valueAt(scene, image, 1.5, 0.5), valueAt(scene, image, 3, 0)], [{ value: 1, at: [1.5, 0.5] }, null])
}

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('planeTransformView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}): { kind: string; scene: SceneData | null } => {
    const texts = rows.map(latexToText)
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    // 「計算中」の間は、画面と同じく同じ頼みを続けて出す
    for (;;) {
      api.definitions(texts.join('\n'))
      api.view_settings(viewRequest(view, []))
      const r = api.plot(
        texts[k], new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
        new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
      )
      if (!r.unfinished) return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
    }
  }

  // 4. サンプル: ⚙ が出る行で、小窓の図と本体の図がある。1 つ 3 秒以内。スライダーの両端でも誤りが無い
  for (const sample of Object.values(SAMPLES).flat()) {
    const rows = sample.items.filter((i) => !i.param)
    const from = performance.now()
    const spans = sample.items.filter((i) => i.param).map((i) => ({ name: i.param!, now: Number(i.latex.split('=')[1]), slider: i.options!.slider! }))
    for (const pick of ['now', 'min', 'max'] as const) {
      const sliders = Object.fromEntries(spans.map((s) => [s.name, pick === 'now' ? s.now : s.slider[pick]]))
      rows.forEach((item, k) => {
        const view = { ...item.options?.view }
        for (const [key, latex] of Object.entries(item.options?.fieldExprs ?? {})) view[key.slice(5)] = sliders[latex as string]
        const { kind, scene } = draw(rows.map((i) => i.latex), k, view, sliders)
        if (!scene?.cells || !scene.cells.over || !scene.images?.length || scene.notes.some((n) => n.includes('⚠'))) throw new Error(`${item.latex}: 図が無い（${kind} ${scene?.notes.join(' / ')}）`)
        check(`${item.latex} の ⚙`, hasFeature({ ...row(item.latex, kind), scene } as Parameters<typeof hasFeature>[0], 'plane_transform'), true)
        if (pick === 'now') console.log(`  ${[kind, ...scene.notes].join(' · ')}`)
      })
    }
    const ms = performance.now() - from
    console.log(`  （3 回で ${ms.toFixed(0)} ms）${sample.label.split(' — ')[0]}`)
    if (ms > 9000) throw new Error(`${sample.label}: ${ms} ms`)
  }

  // 5. 画面が読む見出し: 小窓の図の名前・数の場所
  const { scene } = draw([String.raw`\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`], 0, { pfMode: 'fourier', pfH: 4, pfX: 0, pfY: 0 })
  check('小窓の図', scene!.images!.map((m) => m.name), ['size', 'phase'])
  const size = scene!.images![0]
  check('いちばん強い所は 0 dB', Math.abs(valueAt(scene!, size, 0, 0)!.value) < 1e-6, true)
  check('⚙ を切れば何も無い', draw([String.raw`z=xy`], 0).scene, null)
  console.log('planeTransformView: すべて成功')
}
