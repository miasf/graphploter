// 2 つの量の点の図の見方・分位の帯（文書 30 の DF2）を、画面と同じ手順（LaTeX → 計算エンジンの文 → WASM → 絵）で通すテスト。実行: npm test -- jointView
// 数の正しさは core/tests/view_joint.rs。ここは、⚙ を出す行・欄に出す端の値・サンプル（スライダーの範囲の全部）を見る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/joint.ts'
import type { PlotItem } from './types.ts'
import { hasFeature } from './views/features.ts'
import { isPointsLatex, pickedEnd } from './views/jointRow.ts'
import { readScene } from './views/scene.ts'
import { viewRequest, type ViewSettings } from './views/settings.ts'

function check(actual: unknown, expected: unknown, name: string) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const R = String.raw

// 1. 点の並びの書き方
const points = ['P=[(0,1),(1,2),(3,4)]', R`P=\left[\left(0,1\right),\left(1,f(2)\right)\right]`, R`\left\{(1,2),(3,4)\right\}`, R`\left\{(k,k^2)\mid k\in\left\{1,2,3\right\}\right\}`, R`A_1=\left\{(m,n)\mid m,n\in\mathbb{Z},m^2+n^2\le9\right\}`]
const other = ['L=[1,2,4]', '[(1,2,3),(4,5,6)]', R`\left\{(x,y)\mid x^2+y^2<1\right\}`, 'y=x^2', '(1,2)', R`\left\{1,2\right\}`, '[0,1]']
check([points.map(isPointsLatex), other.map(isPointsLatex)], [points.map(() => true), other.map(() => false)], '点の並び')

const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('jointView: WASM が無いので飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view?: ViewSettings, sliders: Record<string, number> = {}, text = latexToText, range = [-5, 5, -5, 5]) => {
    const texts = rows.map(text)
    api.definitions(texts.join('\n'))
    api.view_settings(viewRequest(view, []))
    const values = new Float64Array(Object.values(sliders).flatMap((v) => [v, 0]))
    const r = api.plot(
      texts[k], new Float64Array([...range, -5, 5]), 60, 40, '', none, Object.keys(sliders).join(','), values, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
    )
    return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
  }
  const shown = (item: object) => (['joint', 'bands'] as const).filter((f) => hasFeature(item as PlotItem, f))

  // 2. ⚙ を出す行（新しく打った行の文と、保存した行の文の両方で）。選んだ後も同じ
  const rows = [
    R`X,W\sim N\left(0,1\right)`, R`\left(X,W\right)`, R`Z=\left(X,XW\right)`, 'P=[(0,1),(1,2),(3,4)]', 'y=Xx+W', R`f\left(x\right)=\sin\left(x+X\right)`,
    'Y=X^2', 'y=x^2', 'L=[1,2,4]', R`\left(X,W,X+W\right)`, R`y=P\left(X\le x\right)`,
  ]
  const want = [[], ['joint'], ['joint'], ['joint'], ['bands'], ['bands'], [], [], [], [], []]
  for (const text of [latexToText, latexToSetText]) {
    rows.forEach((latex, k) => {
      const plain = draw(rows, k, undefined, {}, text)
      check(shown({ latex, ...plain }), want[k], `${latex}（${plain.kind}）の ⚙`)
      if (want[k].length === 0) return
      const view: ViewSettings = want[k][0] === 'joint' ? { jointSides: 'bars', jointTiles: 'hex', jointPick: 'x' } : { bands: true }
      const got = draw(rows, k, view, {}, text)
      check(shown({ latex, view, ...got }), want[k], `${latex}: 選んだ後の ⚙`)
      check((got.scene?.fills.length ?? 0) > 0, true, `${latex}: 塗り`)
    })
  }

  // 3. データの組: 選ぶ前は全部の組み合わせの点、選ぶと同じ番号どうしの点の図。スライダー 2 つの点 (A, B) には出さない
  const pair = R`\left(L,M\right)`
  const lists = ['L=[1,2,3]', 'M=[2,4,7]', pair]
  check(shown({ latex: pair, ...draw(lists, 2) }), ['joint'], '選ぶ前のデータの組')
  check(shown({ latex: R`\left(A,B\right)`, ...draw([R`\left(A,B\right)`], 0, undefined, { A: 1, B: 2 }) }), [], 'スライダーの点')
  const got = draw(lists, 2, { jointPick: 'x', jointFrom: 2, jointTo: 3 })
  check([got.scene?.feature, got.scene?.over, got.kind.startsWith('点 × 3')], ['joint', true, true], 'データの組')
  check(got.scene?.notes.some((n) => n.includes('2 個') && n.includes('平均 5.5')), true, '選んだ平均')
  // 分布を比べる見せ方を選んだ行には出さない
  check(shown({ latex: pair, kind: '', scene: null, view: { show: 'violin' } }), [], '分布の比較')

  // 4. 欄に出す端の値: はじめは計算エンジンが決めた所、書けばその値
  const auto = { latex: pair, ...draw(lists, 2, { jointPick: 'y' }), view: { jointPick: 'y' } } as unknown as PlotItem
  check([pickedEnd(auto, 'jointFrom') > 2, pickedEnd(auto, 'jointTo') <= 7, pickedEnd(auto, 'jointFrom') < pickedEnd(auto, 'jointTo')], [true, true, true], '端のはじめの値')
  check(pickedEnd({ ...auto, view: { jointFrom: 0 } } as PlotItem, 'jointFrom'), 0, '書いた端')

  // 5. サンプル: スライダーの端と真ん中と始めの値で誤りが無く、1 つ 3 秒以内
  for (const sample of Object.values(SAMPLES).flat()) {
    const param = sample.items.find((i) => i.param)!
    const { min, max } = param.options!.slider! as { min: number; max: number }
    const others = sample.items.filter((i) => !i.param)
    for (const v of [min, (min + max) / 2, max, Number(param.latex.split('=')[1])]) {
      const from = performance.now()
      others.forEach((item, k) => {
        const { kind, scene } = draw(others.map((i) => i.latex), k, item.options?.view, { [param.param!]: v }, latexToText, sample.view!.xy)
        if (item.options?.view && !scene?.fills.some((l) => l.n > 0)) throw new Error(`${item.latex}: 塗りが無い（${kind}）`)
        if (v === min) console.log(`  ${[kind, ...(scene?.notes ?? [])].join(' · ')}`)
      })
      const ms = performance.now() - from
      if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
    }
  }
}
console.log('jointView: すべて成功')
