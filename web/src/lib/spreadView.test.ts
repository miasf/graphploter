// 分布の見せ方（文書 30 の DF1）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- spreadView
// 数の正しさは core/tests/view_spread.rs。ここは、段の並べ方・⚙ を出す行・キーの式・サンプル（スライダーの範囲の全部）を見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/spread.ts'
import type { PlotItem } from './types.ts'
import { hasFeature } from './views/features.ts'
import { readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'
import { isDataLatex, laneCount, laneStarts, SPREAD_SHOWS } from './views/spreadLanes.ts'
import { VIEW_KEYS } from './views/viewNames.ts'

function check(actual: unknown, expected: unknown, name: string) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

// 1. 段: 上の行の高さの合計。組の行は成分の数だけ。段に描かない行は数えない
check(['X', String.raw`\left(X,Y\right)`, '(L,f(1,2),A)', '(a,b)+(c,d)', String.raw`X\sim N\left(0,1\right)`].map(laneCount), [1, 2, 3, 1, 1], '成分の数')
const row = (id: number, latex: string, view?: ViewSettings) => ({ id, latex, view })
check(
  [...laneStarts([row(1, 'X', { show: 'box' }), row(2, 'Y', { show: 'smooth' }), row(3, '(X,Y)', { show: 'violin', tall: 2 }), row(4, 'Z'), row(5, 'L', { show: 'rain', tall: 0 }), row(6, 'M', { show: 'box' })])],
  [[1, 0], [3, 1], [5, 5], [6, 6]],
  '段の始まり',
)

// データの行の書き方
const data = ['L=[1,2,4]', String.raw`A=\left\{1,2,5\right\}`, String.raw`\left\{a_n\mid1\le n\le20\right\}`, String.raw`B=\left\{k^2\mid k\in\mathbb{Z},0\le k\le9\right\}`, String.raw`\left(L,M\right)`, String.raw`\left\{k^2\mid k\in\left\{1,2,3\right\}\right\}`]
const other = ['[0,1]', 'P=[(0,1),(1,2),(3,4)]', String.raw`\left\{x\mid0<x<1\right\}`, String.raw`\left\{(1,2),(3,4)\right\}`, 'y=x^2', String.raw`(1,2)`, String.raw`\left\{(x,y)\mid x^2+y^2<1\right\}`, String.raw`f(x)=\left\{x,1\right\}`]
check([data.map(isDataLatex), other.map(isDataLatex)], [data.map(() => true), other.map(() => false)], 'データの行')

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('spreadView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}, text = latexToText) => {
    const texts = rows.map(text)
    api.definitions(texts.join('\n'))
    api.view_settings(viewRequest(view, []))
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    const r = api.plot(
      texts[k], new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
    )
    return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
  }

  // 2. ⚙ を出す行: 乱数の行は random、データの行は spread。関係の無い行には出さない。選んだ後も同じ欄のまま
  const rows = [String.raw`X\sim N\left(0,1\right)`, 'L=[1,2,4]', String.raw`A=\left\{1,2,5\right\}`, String.raw`b_n=\frac{1}{n}`, 'y=x^2', String.raw`Y=X^2`, String.raw`\left(1,2\right)`, String.raw`\left\{1,2,5\right\}`]
  const want = ['random', 'spread', 'spread', 'spread', null, 'random', null, 'spread']
  for (const text of [latexToText, latexToSetText]) {
    rows.forEach((latex, k) => {
      // 丸括弧で届く保存した行の {1,2,5} は、今までどおり点（集合と読むのは新しく打った行）
      if (k === 7 && text === latexToText) return
      for (const view of want[k] === null ? [undefined] : [undefined, { show: 'box' }]) {
        const got = draw(rows, k, view, {}, text)
        const item = { latex, view, kind: got.kind, scene: got.scene } as unknown as PlotItem
        const shown = (['random', 'spread'] as const).filter((f) => hasFeature(item, f))
        check(shown, want[k] === null ? [] : [want[k]], `${latex}（${got.kind}）の ⚙`)
        if (view && want[k] && !got.scene?.notes.some((n) => n.includes('四分位'))) throw new Error(`${latex}: 箱ひげの注が無い（${got.kind}）`)
      }
    })
  }

  // 乱数とデータの組は、選ぶ前（誤りの行）も後も spread の欄。乱数だけの組は random
  {
    const pair = String.raw`\left(X,L\right)`
    const shown = (item: object) => (['random', 'spread'] as const).filter((f) => hasFeature(item as PlotItem, f))
    check(shown({ latex: pair, error: '誤り', kind: '', scene: null }), ['spread'], '選ぶ前の組')
    for (const [latex, feature] of [[pair, 'spread'], [String.raw`\left(X,Y\right)`, 'random']]) {
      const got = draw([rows[0], rows[1], rows[5], latex], 3, { show: 'violin' })
      check(shown({ latex, view: { show: 'violin' }, ...got }), [feature], `${latex} の ⚙`)
    }
  }

  // 3. どの見せ方も、乱数・並び・組で描ける
  for (const [show] of SPREAD_SHOWS) {
    for (const [k, latex] of [String.raw`\left(X,L\right)`, String.raw`X`, 'L', String.raw`\left(L,A\right)`].entries()) {
      const { scene } = draw([...rows.slice(0, 3), latex], 3, { show })
      if (!scene || scene.lines.length + scene.points.length === 0) throw new Error(`${latex} を ${show} で描けない（${k}）`)
    }
  }

  // 4. キーの式: 空欄に 0.9 を入れて描ける
  const keys = VIEW_KEYS.flatMap((k) => [k, ...(k.variants ?? [])]).filter((k) => /\\operatorname\{(quantile|median|iqr|ecdf|std)\}/.test(k.insert))
  check(keys.length, 5, 'キーの数')
  for (const k of keys) draw([rows[0], k.insert.replaceAll('#?', '0.9')], 1)

  // 5. サンプル: スライダーの端と真ん中で誤りが無く、1 つ 3 秒以内
  for (const sample of Object.values(SAMPLES).flat()) {
    const slider = sample.items.find((i) => i.param)!
    const { min, max } = slider.options!.slider! as { min: number; max: number }
    const others = sample.items.filter((i) => !i.param)
    for (const v of [min, Math.round((min + max) / 2), max]) {
      const from = performance.now()
      others.forEach((item, k) => {
        const { kind, scene } = draw(others.map((i) => i.latex), k, item.options?.view, { [slider.param!]: v })
        if (item.options?.view && !scene) throw new Error(`${item.latex}: 絵が無い（${kind}）`)
        if (v === min) console.log(`  ${[kind, ...(scene?.notes ?? [])].join(' · ')}`)
      })
      const ms = performance.now() - from
      if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
    }
  }
}
console.log('spreadView: すべて成功')
