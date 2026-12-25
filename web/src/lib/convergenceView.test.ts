// 誤差の図と傾き（文書 30 の DF5）の画面の側: ⚙ を出す行・図の目盛りと線・つまみ・サンプル（画面の文 → 計算エンジンの絵）
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/convergence.ts'
import { errorDots, errorScale, fitSegment, frameOfWidth, guideSegment, hasRules, isApproximation, nextPoint, powerTick, snapped, toggled } from './views/convergence.ts'
import { readScene, type SceneErrors } from './views/scene.ts'
import { viewRequest } from './views/settings.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)} → 期待 ${JSON.stringify(want)}`)
}
const R = String.raw
const row = (latex: string, kind = '', view?: Record<string, boolean>) => ({ latex, kind, error: null, param: undefined, view }) as unknown as Parameters<typeof isApproximation>[0]

// 1. ⚙ を出す行
const NUMBER = 'z = 定数（2D では塗らない）'
for (const [latex, kind, want] of [
  [R`\frac{f\left(1+h\right)-f\left(1\right)}{h}`, NUMBER, true],
  [R`D\left(h\right)=\frac{e^h-1}{h}`, 'D の定義（y = D(x)）', true],
  [R`y=\frac{\sin x}{x}`, 'y = f(x)', true],
  [R`a_n=\frac{1}{n}`, 'a の定義（数列の点）', true],
  [R`\sum_{k=1}^{\infty}\frac{1}{k^2}`, NUMBER, true],
  [R`\int_0^1x^2dx`, '積分の値', true],
  [R`\lim_{h\to0}\frac{e^h-1}{h}`, '極限 ≈ 1', true],
  [R`R\left(f,\Delta,\zeta\right)`, 'リーマン和', true],
  [R`\operatorname{orbit}\left(G,1,8\right)`, 'ニュートン法の歩み（8 歩）', true],
  [R`\operatorname{descent}\left(f,\left(4,1\right),0.1,20\right)`, '勾配降下の歩み（20 歩）', true],
  // 出さない行
  ['y=x^2', 'y = f(x)', false],
  ['f(x)=x^2', 'f の定義（y = f(x)）', false],
  ['3', NUMBER, false],
  [R`\sin\left(2\right)`, NUMBER, false],
  ['x^2+y^2=1', '陰関数の曲線', false],
  ['z=x+y', 'z = f(x, y)', false],
  [R`S=\left\{1,2\right\}`, 'S の定義（2 個の点）', false],
  // 真か偽かの文・標本で描いた値や道・無い極限（近づく先の値が無い）
  [R`\int_1^{\infty}\frac1{x^2}\,dx=1`, '成り立つ（真）', false],
  [R`\int_0^1x\,dx=1`, '成り立たない（偽）（左 1/2、右 1）', false],
  [R`\int_0^T2W_t\,dW_t`, '伊藤積分の値 −1.235（標本 1 本目）', false],
  [R`\int_0^tW_s\,dW_s`, '時刻 t までの積分の道（t = 0〜8.6）', false],
  [R`y=\frac{X}{2}x`, 'y = f(x)（標本 100 個の曲線）', false],
  [R`\lim_{x\to0}\frac1x`, '極限なし（左右で違う）', false],
  [R`\lambda\left(\left\{\frac1k\mid k\in\mathbb{N}\right\}\right)`, NUMBER, false],
  [R`\ln\frac{\delta}{2}`, NUMBER, true],
] as const) check(latex, isApproximation(row(latex, kind)), want)
check('乱数の曲線（種類の文が関数と同じ）', isApproximation({ ...row(R`y=\frac{X}{2}x`, 'y = f(x)'), scene: { feature: 'random' } } as unknown as Parameters<typeof isApproximation>[0]), false)
check('同じ形で乱数の無い曲線', isApproximation(row(R`y=\frac{a}{2}x`, 'y = f(x)')), true)
check('入れた後は、いつも出す', isApproximation(row('y=x^2', 'y = f(x)', { err: true })), true)
check('決まりを選べる行', [R`\int_0^1x^2dx`, R`I=\int_0^1x^2dx`, 'a_n=n'].map((latex) => hasRules({ latex, kind: '' })), [true, true, false])

// 2. 図: h の両対数。誤差 = h（傾き 1）で、10⁻³ は丸め
const e: SceneErrors = {
  across: 'h',
  step: true,
  semi: false,
  own: false,
  range: [0.01, 1],
  now: 0.1,
  truth: [0],
  guides: [1, 2],
  curves: [{ name: '', xs: [1, 0.1, 0.01, 0.001, 0.0001], logs: [0, -1, -2, -2.5, null], levels: [1, 1, 1, 2, 4], range: [0.01, 1], fit: [1, 0], order: 1 }],
}
const s = errorScale(e, frameOfWidth(300))!
const dots = errorDots(e.curves[0], s)
check('点', [dots.length, dots.map((d) => d.level)], [4, [1, 1, 1, 2]])
check('右ほど大きい h・上ほど大きい誤差', [dots[0].x > dots[1].x, dots[0].y < dots[1].y], [true, true])
check('枠の中', dots.every((d) => d.x >= 38 && d.x <= 290 && d.y >= 8 && d.y <= 170), true)
const near = (a: number, b: number) => Math.abs(a - b) < 1e-6
const l = fitSegment(e, e.curves[0], s)!
check('直線は点を通る', [near(l[0], dots[2].x), near(l[1], dots[2].y), near(l[2], dots[0].x), near(l[3], dots[0].y)], [true, true, true, true])
check('目盛りと戻し', near(Math.log10(s.value(s.px(0.05)!)), Math.log10(0.05)), true)
// 傾き 2 の線は、傾き 1 の線の 2 倍急
const steep = [1, 2].map((p) => guideSegment(e, p, s)!).map((g) => (g[3] - g[1]) / (g[2] - g[0]))
check('基準の傾き', [near(steep[1], 2 * steep[0]), steep[0] < 0], [true, true])
check('番号では右下がり', (([, y0, , y1]) => y1 > y0)(guideSegment({ ...e, step: false }, 1, s)!), true)
check('縦だけ対数には出さない', guideSegment({ ...e, semi: true }, 1, s), null)
check('描ける点が無い', errorScale({ ...e, curves: [{ ...e.curves[0], logs: [null, null, null, null, null] }] }, frameOfWidth(300)), null)
// つまみ: いちばん近い点。もう片方を越えない
check('つまみ', [snapped(e.curves[0], s, dots[1].x + 3, 0, 1), snapped(e.curves[0], s, dots[0].x, 0, 0.1), snapped(e.curves[0], s, 0, 1, 0.1)], [0.1, 0.1, 0.1])
check('矢印キー', [nextPoint(e.curves[0], 0.1, 1), nextPoint(e.curves[0], 0.1, -1), nextPoint(e.curves[0], 1, 1)], [1, 0.01, 1])
check('べき', [0, 1, -12, 3].map(powerTick), [{ text: '1' }, { text: '10' }, { text: '10', power: '−12' }, { text: '10', power: '3' }])
check('並びの設定', [toggled('', 'trap', true), toggled('trap', 'left', true, ['left', 'trap']), toggled('left', 'left', false), toggled('A,B', 'A', false)], ['trap', 'left,trap', undefined, 'B'])

// 3. サンプル: 2 つ以上の欄に 3 個。画面の文のまま計算エンジンへ渡して、誤差の図が出る。スライダーの端でも誤りが無い
const all = Object.values(SAMPLES).flat()
check('サンプル', [Object.keys(SAMPLES).length >= 2, all.length, '数値計算と信号' in SAMPLES], [true, 3, true])
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('convergenceView: WASM が無いので、計算エンジンとの確かめは飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const draw = (rows: string[], k: number, view: Record<string, number | string | boolean> | undefined, name: string, value: number) => {
    const texts = rows.map((r) => latexToText(r))
    for (let turn = 0; turn < 200; turn++) {
      api.definitions(texts.join('\n'))
      api.view_settings(viewRequest(view, []))
      const r = api.plot(
        texts[k], new Float64Array([-5, 5, -5, 5, -5, 5]), 60, 40, '', none, name, new Float64Array([value, 0]), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
        new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
      )
      if (!r.unfinished) return { kind: r.kind as string, scene: readScene(r.scene_head(), () => r.take_scene_data()) }
    }
    throw new Error('終わらない')
  }
  for (const sample of all) {
    const p = sample.items.find((i) => i.param)!
    const { min, max } = p.options!.slider!
    const rows = sample.items.filter((i) => !i.param)
    for (const v of [Number(p.latex.split('=')[1]), min, max]) {
      const from = performance.now()
      rows.forEach((item, k) => {
        const view = item.options?.view as Record<string, number | string | boolean> | undefined
        const { kind, scene } = draw(rows.map((i) => i.latex), k, view, p.param as string, v)
        // ⚙ の無い行は、出す行かだけを見る
        if (!view) return
        const errors = scene?.errors
        if (!errors || errors.curves.length < 2) throw new Error(`${item.latex}: 誤差の図が無い（${kind} ${scene?.notes.join(' / ')}）`)
        check('⚙ を出す行', isApproximation(row(item.latex, kind)), true)
        if (v === min) console.log(`  ${scene.notes.join('\n  ')}`)
      })
      const ms = performance.now() - from
      if (ms > 3000) throw new Error(`${sample.label}: ${ms} ms`)
      if (v === min) console.log(`  （${ms.toFixed(0)} ms）${sample.label.split(' — ')[0]}`)
    }
  }
  // 種類の文から決める行: 計算エンジンの本物の文で
  for (const [latex, name] of [[R`\frac{\sin\left(1+h\right)-\sin1}{h}`, 'h'], [R`\int_0^1x^2dx`, 'h'], [R`\lim_{h\to0}\frac{e^h-1}{h}`, 'c'], [R`\sum_{k=1}^{\infty}\frac{1}{k^2}`, 'c'], [R`D\left(h\right)=\frac{e^h-1}{h}`, 'c'], [R`\sum_{k=1}^{n}\frac{1}{k^2}`, 'n'], [R`a_n=\frac{1}{n}`, 'c']] as const) {
    const { kind, scene } = draw([latex], 0, { err: true }, name, 2)
    if (!isApproximation(row(latex, kind))) throw new Error(`${latex}: ⚙ が出ない（${kind}）`)
    if (!scene?.errors) throw new Error(`${latex}: 図が無い（${scene?.notes.join(' / ')}）`)
  }
}
console.log('convergenceView: すべて成功')
