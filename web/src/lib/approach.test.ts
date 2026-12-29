// 多変数の極限の「自分の経路」（issue 127）のテスト。実行: npm test
import { latexToText } from './latex.ts'
import { withOwnPaths } from './multiLimitText.ts'
import { hasFeature } from './views/features.ts'
import { hasSlope, inPathTable, isManyLimit, isPairLimit, ownPathsDiffer, pathLatex, pathNotes, pathsOf, putPaths, slopePath, usualPaths } from './views/approachPaths.ts'
import { viewRequest } from './views/settings.ts'
import { SAMPLES } from './samples/views/approach.ts'

const R = String.raw
let failures = 0
function check(got: unknown, want: unknown, name: string) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG ${name}\n   結果: ${JSON.stringify(got)}\n   期待: ${JSON.stringify(want)}`)
}
const row = (latex: string) => ({ latex, kind: '', error: null, param: undefined }) as unknown as Parameters<typeof hasFeature>[0]

for (const [latex, many, pair] of [
  [R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{xy}{x^2+y^2}`, true, true],
  [R`\lim_{(u, v) \to (1, 2)} u v`, true, true],
  [R`\lim_{\left(x_1,x_2\right)\rightarrow\left(0,0\right)}x_1`, true, true],
  [R`\lim_{\left(x,y,z\right)\to\left(0,0,0\right)}xyz`, true, false],
  [R`\lim_{x,y\to0}xy`, true, true],
  [R`\lim_{\mathbf{x}\to\left(0,0\right)}f\left(\mathbf{x}\right)`, true, true],
  [R`\lim_{x\to0}\frac{\sin x}{x}`, false, false],
  [R`\lim_{n\to\infty}\frac{1}{n}`, false, false],
  [R`\lim_{x^2+y^2\to0}xy`, false, false],
  [R`z=xy`, false, false],
  [R`2\lim_{\left(x,y\right)\to\left(0,0\right)}xy`, false, false],
] as const) {
  check(isManyLimit(row(latex)), many, latex)
  check(isPairLimit(row(latex)), pair, `2 変数: ${latex}`)
  check(hasFeature(row(latex), 'approach'), many, `⚙: ${latex}`)
}

// 欄の並びと ⚙ の値を行き来する。読めない欄・空の欄があっても、番号はずれない
const list = [R`\left(t,t^2\right)`, '', R`y=mx`]
const { patch, unread } = putPaths(list, latexToText)
check(patch.paths?.split(';;').length, 3, '番号を保つ')
check(patch.paths?.split(';;')[0].replace(/\s/g, ''), '(t,t^(2))', '経路の文')
check(unread, [], '読めた')
check(pathsOf(patch as never), list, '欄に戻る')
const bad = putPaths(['A', 'B'], (l) => { if (l === 'A') throw new Error('x'); return l })
check([bad.patch.paths, bad.unread], [';;B', [0]], '読めない欄は空で送る')
check(putPaths([], latexToText).patch, { paths: undefined, 'panel.paths': undefined }, '全部消すと、⚙ の値も消える')
check(pathsOf(putPaths([''], latexToText).patch as never), [''], '足したばかりの空の欄')
check(pathsOf(undefined), [], '経路なし')
check(pathsOf({ paths: '(t,t);;y=x' }), ['(t,t)', 'y=x'], '文だけの保存')
// 計算エンジンへは文だけを送る
check(viewRequest({ paths: '(t,t)', 'panel.paths': 'L' }, []), 'paths=(t,t)', '送る文')

// 決まった経路の結論と食い違わせない
const s = { headline: 'どの経路でも 0 に近づいて見えます', reason: null, notes: ['a', 'b'], exists: true }
check(withOwnPaths(s, true).headline, '極限は存在しません', '自分の経路で違う値')
check(withOwnPaths(s, true).exists, false, '自分の経路で違う値')
check(withOwnPaths(s, false), s, '違わない')
const proved = { ...s, headline: '極限は存在します（証明つき）' }
check(withOwnPaths(proved, true), proved, '証明は変えない')
check(ownPathsDiffer({ scene: { notes: ['極限なし: …'] } } as never), true, '注の頭')
check(ownPathsDiffer({ scene: { notes: ['置いた経路 1 本では'] } } as never), false, '注の頭（そろった）')

// サンプルの、送る文と欄の LaTeX が同じ経路か
for (const it of SAMPLES['極限'].flatMap((x) => x.items)) {
  const view = it.options?.view
  if (typeof view?.paths !== 'string') continue
  const again = putPaths(pathsOf(view), latexToText).patch.paths
  check(again?.replace(/\s/g, ''), view.paths.replace(/\s/g, ''), 'サンプルの経路')
}

// ---- ［経路ごとの値］の表（views/PathCompare.svelte） ----
const report = (vars: string[], point: number[], texts: string[], verdict = 'differ', a = 0, b = 1) =>
  ({ vars, point, verdict, a, b, paths: texts.map((text) => ({ text })) }) as unknown as Parameters<typeof usualPaths>[0]
const O = [R`\left(t,0\right)`, R`\left(0,t\right)`, R`\left(t,t\right)`, R`\left(t,t^2\right)`]
check(usualPaths(report(['x', 'y'], [0, 0], ['y = 0（x > 0）', 'y = x（x > 0）'])), O, '軸と斜めで違う: 足すものは無い')
check(usualPaths(report(['x', 'y'], [0, 0], ['y = 0（x > 0）', 'x = ½y²（y < 0）'])), [...O, R`x=\frac12y^2`], '横に開く放物線でだけ違う')
check(usualPaths(report(['x', 'y'], [0, 0], ['y = 0（x > 0）', 'y = −2x（x > 0）'])), [...O, 'y=-2x'], '負の傾き')
check(usualPaths(report(['x', 'y'], [0, 0], ['y = x²（x < 0）'], 'oscillates', 0, -1)), O, '振動する放物線は、もうある')
check(usualPaths(report(['x', 'y'], [0, 0], [], 'looks', -1, -1)), O, 'そろっている')
check(usualPaths(report(['u', 'v'], [1, -2], ['v + 2 = u − 1（u > 1）', 'u − 1 = −(v + 2)²（v > −2）'])),
  [R`\left(1+t,-2\right)`, R`\left(1,-2+t\right)`, R`\left(1+t,-2+t\right)`, R`\left(1+t,-2+t^2\right)`, 'u=1-(v+2)^2'], '点が原点でない')
check(usualPaths(report(['x', 'y', 'z'], [0, 0, 1], ['y = x, z = 1（x > 0）'])).slice(0, 3), [R`\left(t,0,1\right)`, R`\left(0,t,1\right)`, R`\left(0,0,1+t\right)`], '3 変数')
check([pathLatex('x1 = ¼x2³（x2 > 0）', ['x1', 'x2']), pathLatex('r ≈ 0.2（追った山）', ['x', 'y']), pathLatex('y = x, z = 0', ['x', 'y', 'z'])], [R`x_{1}=\frac14x_{2}^3`, null, null], '添字つきの名前・読めない文')
// 表の経路は、全部が計算エンジンへ送れる
for (const p of usualPaths(report(['u', 'v'], [1, -2], ['v + 2 = ½(u − 1)³（u > 1）', 'u − 1 = −(v + 2)²（v > −2）']))) check(putPaths([p], latexToText).unread, [], `読める: ${p}`)
const at0 = { vars: ['x', 'y'], point: [0, 0] }
check(slopePath(at0, new Set()), { name: 'm', latex: R`\left(t,mt\right)` }, '傾き m')
check(slopePath({ vars: ['m', 'k'], point: [2, 0] }, new Set(['a'])), { name: 'c', latex: R`\left(2+t,ct\right)` }, '使っている名前は避ける')
check(slopePath(at0, new Set(['m', 'k', 'a', 'c', 's', 'q', 'p'])), { name: 'm1', latex: R`\left(t,m_{1}t\right)` }, '全部使っている')
check([hasSlope([R`\left(t,mt\right)`], ['m']), hasSlope(['y=mx'], ['m']), hasSlope([R`\left(t,t^2\right)`], ['m']), hasSlope([R`\left(t,\sin t\right)`], ['s'])], [true, true, false, false], '動く経路があるか')
const notes = ['極限なし: 近づき方で値が違います。', '経路 1: $0$', '経路 2: (t, t²) のような t の式の組か、y = x² の形で書いてください', '経路 3: ≈ 0.5', 'ε = 0.5 のとき、使える最大の δ = 1']
check(pathNotes(notes, 4), { values: [{ text: '$0$', drawn: true }, { text: '(t, t²) のような t の式の組か、y = x² の形で書いてください', drawn: false }, { text: '≈ 0.5', drawn: true }, null], verdict: notes[0] }, '注を表に分ける')
check(notes.filter((n) => !inPathTable(n)), [notes[4]], '円板の注は、注の行に残す')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('approach.ts: すべて成功')
