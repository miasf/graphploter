// 時間と周波数の図・自己相関（文書 30 の DF8）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- timeFrequencyView
// 数の正しさは core/tests/view_time_frequency.rs。ここは、サンプルが描けること・どの行に ⚙ が出るか・画面が読む見出し・窓の幅の棒を見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/timeFrequency.ts'
import { hasFeature, signalKind } from './views/features.ts'
import { readScene, type SceneData } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'
import { stepOfWidth, WIDTH_STEPS, widthOfStep } from './views/timeFrequency.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
}

// 1. 窓の幅の棒: どの刻みも往復で同じ位置に戻り、右ほど広い。端の外は端に寄せる
for (let k = 0; k <= WIDTH_STEPS; k++) {
  check(`棒 ${k}`, stepOfWidth(widthOfStep(k)), k)
  if (k > 0 && widthOfStep(k) <= widthOfStep(k - 1)) throw new Error(`棒 ${k} の幅が増えない`)
}
check('幅 1・2・外', [widthOfStep(stepOfWidth(1)), widthOfStep(stepOfWidth(2)), stepOfWidth(1e9), stepOfWidth(0)], [1, 2, WIDTH_STEPS, 0])

// 2. ⚙ を出す行
const row = (latex: string, kind: string, more: object = {}) => ({ latex, kind, ...more }) as unknown as Parameters<typeof signalKind>[0]
const random = { scene: { feature: 'random' } }
for (const [r, want] of [
  [row('y=x', 'y = f(x)'), 'function'],
  [row('f(x)=x', 'f の定義（y = f(x)）'), 'function'],
  [row('a_n=n', 'a の定義（数列の点）'), 'terms'],
  [row('L=[1,2]', 'L の定義（数の並び（2 個））', { scene: { feature: 'data' } }), 'terms'],
  [row(String.raw`X_k\sim N(0,1)`, 'X の定義（N(0, 1)（標本 1,000 個））', random), 'terms'],
  [row(String.raw`X_{k}\sim N(0,1)`, 'X の定義（N(0, 1)（標本 1,000 個））', random), 'terms'],
  [row(String.raw`X\sim N(0,1)`, 'X の定義（N(0, 1)（標本 1,000 個））', random), null],
  [row('(t,t^2)', '媒介変数表示の曲線'), 'curve'],
  [row(String.raw`\gamma(t)=(t,t^2)`, 'γ の定義（曲線 gamma(t)）'), 'curve'],
  [row('(u,v,uv)', '媒介変数表示の曲面'), null],
  [row('x^2+y^2=1', '陰関数の曲線'), null],
  [row('y=x', 'y = f(x)', { error: 'だめ' }), null],
] as const) {
  check(r.latex, signalKind(r), want)
  check(`${r.latex} の ⚙`, hasFeature(r, 'timefreq'), want !== null)
}

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('timeFrequencyView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}, box = [-5, 5, -5, 5]): { kind: string; scene: SceneData | null } => {
    const texts = rows.map(latexToText)
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    // 「計算中」の間は、画面と同じく同じ頼みを続けて出す
    for (;;) {
      api.definitions(texts.join('\n'))
      api.view_settings(viewRequest(view, []))
      const r = api.plot(
        texts[k], new Float64Array([...box, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
        new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
      )
      if (!r.unfinished) return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
    }
  }

  // 3. サンプル: 色の図か相関のグラフが出る。1 つ 3 秒以内
  for (const sample of Object.values(SAMPLES).flat()) {
    const sliders = Object.fromEntries(sample.items.filter((i) => i.param || /^a_0=/.test(i.latex)).map((i) => [i.latex.split('=')[0].replace('_', ''), Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    const from = performance.now()
    let seen = 0
    rows.forEach((item, k) => {
      const view = item.options?.view
      const { kind, scene } = draw(rows.map((i) => i.latex), k, view, sliders, sample.view?.xy)
      if (!view) return
      seen++
      if (!scene || (view.tfMap ? !scene.cells || scene.graphs.length !== 2 : scene.graphs.length === 0)) throw new Error(`${item.latex}: 図が無い（${kind} ${scene?.notes.join(' / ')}）`)
      console.log(`  ${[kind, ...scene.notes].join(' · ')}`)
    })
    const ms = performance.now() - from
    console.log(`  （${ms.toFixed(0)} ms）${sample.label.split(' — ')[0]}`)
    if (seen === 0) throw new Error(`${sample.label}: この機能を使う行が無い`)
    if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
  }

  // 4. 画面が読む見出し: 値の範囲・たたいたときの書き込み先・確かさのチャンネル・つかめる点
  const { scene } = draw([String.raw`y=\sin\left(8\pi x\right)`], 0, { tfMap: 'stft', tfWidth: 2 }, {}, [0, 10, 0, 8])
  const cells = scene!.cells!
  check('見出し', [cells.kind, cells.channels, cells.range, cells.pick, cells.rect, cells.n], ['value', 2, [-60, 0], ['tfT', 'tfF'], [0, 10, 0, 8], 2 * cells.w * cells.h])
  check('つかめる点', scene!.handles[0].write, [{ setting: 'tfT' }, { setting: 'tfF' }, null])
  check('覚える幅', scene!.keep.tfWidth, '2')
  // 音の標本の頼みでは、色の図を作らない（波の値だけ）
  api.definitions('')
  api.view_settings(viewRequest({ tfMap: 'stft' }, []))
  const asked = api.view_ask('samples', '0,1,5', latexToText(String.raw`y=\sin\left(\frac{\pi}{2}x\right)`), '', none)
  check('音の標本', [...asked.take_data()].map((v: number) => Math.round(1000 * v)), [0, 383, 707, 924, 1000])
  console.log('timeFrequencyView: すべて成功')
}
