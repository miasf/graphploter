// テイラー展開の「見せるもの」の ⚙ と、多重指数・δ のべきの読み（文は core/src/derivatives/repeated.rs・core/src/extrema/claims.rs が受ける）。実行: npm test
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/expansion.ts'
import { isExpansionRow, isPowersRow, monomialName, monomials, pickDegree, pickShow, SHOWS, variableCount, writtenOrder } from './views/expansion.ts'
import { hasFeature } from './views/features.ts'

const R = String.raw
let failures = 0
function check(got: unknown, want: unknown, name: string) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG ${name}\n   結果: ${JSON.stringify(got)}\n   期待: ${JSON.stringify(want)}`)
}
const row = (latex: string) => ({ latex, kind: '', error: null, param: undefined }) as unknown as Parameters<typeof hasFeature>[0]

// ---- 行の見分け: [式, ⚙ を出すか, 別の関数の冪か, 変数の数, 書いた次数] ----
for (const [latex, shown, powers, count, order] of [
  [R`z=\operatorname{Taylor}\left(f,\left(x,y\right),\left(0,0\right),3\right)`, true, false, 2, 3],
  [R`z=\operatorname{Taylor}\left(f,\left(x,y\right),\left(a,b\right),N\right)`, true, false, 2, null],
  [R`y=\operatorname{taylor}(\sin x,x,0,5)`, true, false, 1, 5],
  [R`y=\operatorname{Taylor}\left(x,e^{x},0,5\right)`, true, true, 1, 5],
  [R`z=\operatorname{Taylor}\left(f,\left(x,y\right),\left(0,0\right),3,3\right)`, false, false, 2, 3],
  [R`z=\operatorname{Taylor}\left(f,\left(x,y\right),\left(0,0\right),\left(2,1\right)\right)`, false, false, 2, null],
  [R`z=\sum_{k=0}^{3}\frac{1}{k!}D^{k}f\left(0,0\right)\left[\left(x,y\right),\dots,\left(x,y\right)\right]`, true, false, 2, 3],
  [R`z=\sum_{\left|\alpha\right|\le 4}\frac{\partial^{\alpha}f\left(0,0\right)}{\alpha!}\left(x,y\right)^{\alpha}`, true, false, 2, 4],
  [R`y=\sum_{k=0}^{N}\frac{f^{\left(k\right)}\left(0\right)}{k!}x^k`, true, false, 1, null],
] as const) {
  const r = row(latex)
  check([isExpansionRow(r), isPowersRow(r), variableCount(r), writtenOrder(r)], [shown, powers, count, order], latex)
  check(hasFeature(r, 'expansion'), shown, `⚙: ${latex}`)
}
for (const latex of [R`z=x^2+y^2`, R`y=\sum_{n=1}^{5}\frac{x^n}{n}`, R`T\left(x\right)=\operatorname{Taylor}\left(f,x,0,3\right)`, R`2\operatorname{Taylor}\left(f,x,0,3\right)`]) check(isExpansionRow(row(latex)), false, latex)
check(isExpansionRow({ ...row('N=3'), param: {} } as never), false, 'スライダー')

// ---- 混合項 ----
check(monomials(3, 2), ['3,0', '2,1', '1,2', '0,3'], '3 次の混合項')
check(monomials(2, 3).length, 6, '3 変数の 2 次は 6 個')
check(['2,1', '1,1', '0,3', '0,0'].map((m) => monomialName(m)), ['x²y', 'xy', 'y³', '1'], '名前')
check(pickDegree(2), { exk: 2, exshow: 'term' }, '次数を変えると、混合項は外れる')
check([pickShow('term', 2, undefined), pickShow('term', 2, 3), pickShow('', 2, 3)], [{ exshow: 'term', exk: 2 }, { exshow: 'term' }, {}], '1 項を初めて選ぶと、次数も書く')
check(SHOWS.map((s) => s[0]), ['whole', 'term', '', 'gap'], '見せるもの')

// ---- 読み ----
for (const [latex, text] of [
  [R`x^2+y^2<\delta^2`, 'x^(2)+y^(2)<{delta}^(2)'],
  [R`\sum_{|\alpha|\le3}\frac{D^\alpha f(0,0)}{\alpha!}(x,y)^\alpha`, '@multisum({alpha},0,3)((D^({alpha})f(0,0))/({alpha}!))(x,y)^({alpha})'],
  [R`\sum_{\left|\beta\right|=2}\frac{\partial^{\beta}f(a)}{\beta!}h^{\beta}`, '@multisum({beta},2,2)((∂^({beta})f(a))/({beta}!))h^({beta})'],
  [R`\sum_{|\alpha|=0}^{N}\frac{\partial^{\alpha}f(a)}{\alpha!}h^{\alpha}`, '@multisum({alpha},0,N)((∂^({alpha})f(a))/({alpha}!))h^({alpha})'],
  [R`\sum_{|\alpha|<4}\frac{\partial^{\alpha}f(a)}{\alpha!}h^{\alpha}`, '@multisum({alpha},0,(4)-1)((∂^({alpha})f(a))/({alpha}!))h^({alpha})'],
] as const) check(latexToText(latex).replace(/\s+/g, ''), text, latex)

// ---- サンプルの全部の行が読める ----
for (const s of Object.values(SAMPLES).flat()) for (const i of s.items) {
  try {
    latexToText(i.latex)
  } catch (e) {
    failures++
    console.log(`NG サンプル「${s.label}」の ${i.latex}: ${(e as Error).message}`)
  }
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('expansion.test.ts: ok')
