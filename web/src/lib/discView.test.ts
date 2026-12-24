// べき級数の収束円（文書 33 の TS4）の画面の側: ⚙ を出す行・「〜が収束」の文・サンプル（画面の文 → 計算エンジンの絵）
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/disc.ts'
import { isPowerSeries, onPlane } from './views/disc.ts'
import { readScene } from './views/scene.ts'
import { viewRequest } from './views/settings.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)} → 期待 ${JSON.stringify(want)}`)
}
const R = String.raw
const row = (latex: string, kind = '', view?: Record<string, boolean | string>) => ({ latex, kind, param: undefined, view }) as unknown as Parameters<typeof isPowerSeries>[0]

// 1. ⚙ を出す行
for (const [latex, want] of [
  [R`y=\sum_{n=1}^{\infty}\frac{x^n}{n}`, true],
  [R`\sum_{n=1}^{\infty}\frac{z^n}{n}`, true],
  [R`f\left(z\right)=\sum_{k=0}^\infty a_k\left(z-1-i\right)^k`, true],
  [R`\sum_{n=0}^{\infty}\frac{\left(-1\right)^n}{n!}x^{2n+1}`, true],
  [R`\sum_{n=1}^{\infty}\frac{z^{n^2}}{n}`, true],
  [R`y=\sum_{n=0}^{\infty}\left(\frac{x}{2}\right)^n`, true],
  [R`\left\{x\mid\sum_{n=1}^{\infty}a_nx^n\text{ が収束}\right\}`, true],
  [R`y=\lim_{N\to\infty}\sum_{n=0}^{N}x^n`, true],
  // 出さない行
  [R`\sum_{n=1}^{\infty}\frac{1}{n^2}`, false],
  [R`\sum_{n=0}^{\infty}\frac{\left(-1\right)^n}{2^n}`, false],
  [R`y=\sum_{n=1}^{\infty}\frac{\sin nx}{n}`, false],
  [R`y=\sum_{n=0}^{5}x^n`, false],
  ['y=x^2', false],
] as const) check(latex, isPowerSeries(row(latex)), want)
check('… で書いた級数', [isPowerSeries(row(R`y=1+x+x^2+\cdots`, 'y = f(x)（Σ の収束する範囲は −1 < x < 1。閉じた形の和で描いています）')), isPowerSeries(row(R`1+2+\cdots+n`))], [true, false])
check('入れた後は、いつも出す', isPowerSeries(row('w=f(z)', '', { pscircle: true })), true)
check('スライダーの行には出さない', isPowerSeries({ ...row(R`S=\sum_{n=1}^{\infty}\frac{x^n}{n}`), param: { name: 'S' } as never }), false)
check('見る所', [onPlane(row(R`\sum z^n`)), onPlane(row('y=x')), onPlane(row('y=x', '', { psplane: 'complex' }))], [true, false, true])

// 2. 「〜が収束」は、保存した行の文でも打った行の文でも、そのまま計算エンジンへ届く
for (const words of ['が収束', 'が収束する', 'converges']) {
  for (const text of [latexToText, latexToSetText]) {
    const got = text(R`\left\{x\mid\sum_{n=1}^{\infty}\frac{x^n}{n}\text{ ${words}}\right\}`)
    check(words, got.startsWith('⦃x∣') && got.endsWith(`${words}⦄`), true)
  }
}

// 3. サンプル: 数の欄をスライダーの値にして、計算エンジンの絵を読む
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('discView: WASM が無いので、絵は飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  for (const sample of Object.values(SAMPLES).flat()) {
    const params = sample.items.filter((i) => i.param)
    const lines = sample.items.filter((i) => !i.param).map((i) => latexToText(i.latex))
    const main = sample.items.find((i) => i.options?.view?.pscircle)!
    const slider = params[0].options!.slider!
    const names = params.map((p) => p.param!).join(',')
    // スライダーの範囲の両端と真ん中で、誤りが無い
    for (const v of [slider.min, Number(params[0].latex.split('=')[1]), slider.max]) {
      const key = Object.keys(main.options!.fieldExprs!)[0].replace('view.', '')
      const xy = sample.view!.xy!
      api.definitions(lines.join('\n'))
      api.view_settings(viewRequest({ ...main.options!.view, [key]: v }, []))
      const r = api.plot(latexToText(main.latex), new Float64Array([...xy, -2, 2]), 60, 40, '', none, names, new Float64Array([v, 0]), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0)
      const scene = readScene(r.scene_head(), () => r.take_scene_data())!
      check(`${sample.label} の絵`, [scene.feature, scene.problem ?? null, (scene.frames?.times.length ?? 0) > 5, scene.notes.length > 1], ['disc', null, true, true])
      const names2 = scene.lines.map((l) => l.name)
      check(`${sample.label} の線`, names2.some((n) => n.startsWith('収束円') || n === '収束する区間'), true)
    }
  }
}
console.log('discView ok')
