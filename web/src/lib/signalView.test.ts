// 畳み込みとスペクトル（文書 25 の FV8）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- signalView
// 数の正しさは core/tests/view_signal.rs。ここは、サンプルの行が全部描けて、種類の文・注が届くことと、積のままの書き方、× のキーの候補を見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/signal.ts'
import { readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'

// × のキー（数・変数のキーボードの両方が TIMES_KEY を使う）の長押しの候補に ∗ と ∧ がある。mathSetup.ts は画面が無いと読み込めないので、文で見る
const setup = readFileSync(new URL('./mathSetup.ts', import.meta.url), 'utf8') as string
const times = /const TIMES_KEY = \{[\s\S]*?\n\}/.exec(setup.replaceAll('\r', ''))?.[0] ?? ''
if (setup.split('TIMES_KEY').length !== 4 || /latex: '\\\\cdot', label: '×'/.test(setup.replaceAll('\r', '').replace(times, ''))) throw new Error('× のキーは、数と変数の 2 つのキーボードで TIMES_KEY を使う')
if (!/variants: \[.*'\\\\wedge'.*\{ latex: '\\\\ast', label: '∗' \}/.test(times) || !times.includes('畳み込み ∗')) throw new Error(`× のキーの候補に ∧ か ∗ が無い: ${times}`)

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('signalView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}, box = [-5, 5, -5, 5]) => {
    const texts = rows.map(latexToText)
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    // 「計算中」の間は、画面と同じく同じ頼みを続けて出す（定義は 1 回の計算だけに効くので、毎回渡す）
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

  // 1. サンプル: 畳み込みの行には動く窓（消していなければ）、スペクトルの行には絵。1 つ 3 秒以内
  let seen = 0
  for (const sample of Object.values(SAMPLES).flat()) {
    const from = performance.now()
    const sliders = Object.fromEntries(sample.items.filter((i) => i.param).map((i) => [i.param!, Number(i.latex.split('=')[1])]))
    const rows = sample.items.filter((i) => !i.param)
    rows.forEach((item, k) => {
      const { kind, scene } = draw(rows.map((i) => i.latex), k, item.options?.view, sliders, sample.view?.xy)
      if (!/spectrum|\\ast/.test(item.latex)) return
      seen++
      if (scene?.feature !== 'signal') throw new Error(`${item.latex}: 信号の絵でない（${kind}）`)
      if (/\\ast/.test(item.latex) && (!kind.includes('は畳み込み') || !!scene.frames === (item.options?.view?.sweep === false))) throw new Error(`${item.latex}: ${kind}`)
      console.log(`  ${[kind, ...(scene?.notes ?? [])].join(' · ')}`)
    })
    const ms = performance.now() - from
    console.log(`  （${ms.toFixed(0)} ms）${sample.label.split(' — ')[0]}`)
    if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
  }
  if (seen < 6) throw new Error(`信号のサンプルの行が ${seen} 個`)

  // 2. 積のままの書き方（LaTeX から）
  const F = [String.raw`f(x)=x+1`, String.raw`g(x)=2x`]
  for (const [latex, product] of [
    [String.raw`y=2\ast x`, true], [String.raw`y=f(x)\ast g(x)`, true], [String.raw`y=\left(f\cdot g\right)\left(x\right)`, false],
  ] as [string, boolean][]) {
    const { kind } = draw([...F, latex], 2)
    if (kind.includes('は畳み込み') || kind.includes('∗ は積と読みました') !== product) throw new Error(`${latex}: ${kind}`)
  }

  // 3. 書き間違いは、直し方の分かる誤り
  for (const [rows, want] of [
    [[...F, String.raw`y=\left(f\ast g\right)\left(x\right)`], '収束しません'],
    // 貼り付けた関数の間の * は畳み込み（打った * は \cdot になるので、積のまま）
    [[...F, String.raw`y=\left(f*g\right)\left(x\right)`], '収束しません'],
    [[String.raw`\operatorname{spectrum}(Q)`], 'Q(x) = … の行を足して'],
  ] as [string[], string][]) {
    let message = ''
    try {
      draw(rows, rows.length - 1)
    } catch (e) {
      message = (e as Error).message
    }
    if (!message.includes(want)) throw new Error(`${rows.at(-1)}: 「${message}」に「${want}」が無い`)
  }
  // 名前の無い指示関数どうしの畳み込みは、定義の積分として描ける
  draw([String.raw`y=\left(\mathbf{1}_{\left[0,2\right]}\ast\mathbf{1}_{\left[0,1\right]}\right)\left(x\right)`], 0)
  console.log('signalView: すべて成功')
}
