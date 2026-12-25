// 多変数の極限の「自分の経路」（issue 127）のテスト。実行: npm test
import { latexToText } from './latex.ts'
import { withOwnPaths } from './multiLimitText.ts'
import { hasFeature } from './views/features.ts'
import { isManyLimit, isPairLimit, ownPathsDiffer, pathsOf, putPaths } from './views/approachPaths.ts'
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

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('approach.ts: すべて成功')
