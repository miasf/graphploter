// 式だけを空のシートに貼った行の読み（文書 33 の TI12）: ⚙ の範囲の代わりに式に書いた範囲・初期値の並び・y(x) の書き方。
// サンプルの式ではなく、自分の例。全部のサンプルの比べは scripts/paste-check.mjs。実行: npm test
import { latexToSetText, latexToText, paramRangeRow, withParamRanges } from './latex.ts'
import { fieldsFromRow, givenConditions, looseCondition, odeConditions } from './odeConditions.ts'
import { isSingleSet, rowText, withLineMark } from './views/lineMark.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const bare = (s: string) => s.replace(/\s+/g, '')
/** 新しく打った行・保存した行の文 */
const typed = (latex: string) => bare(latexToSetText(latex))
const saved = (latex: string) => bare(latexToText(latex))
const row = (latex: string) => {
  const r = paramRangeRow(latex)
  return r && { body: bare(latexToText(r.body)), ranges: r.ranges }
}

// ---- 初期値の並び: 新しく打った行でも、保存した行と同じ並び ----
for (const latex of [
  raw`y'=2-y,\ y\left(0\right)=\left\{-1,4\right\}`,
  raw`\frac{dy}{dx}=xy,\ y(1)=\{1,2,3\}`,
  raw`u''+4u=0,\ u(0)=\{1,2\},\ u'(0)=\{0,1\}`,
  raw`\begin{cases}\dot x=-y\\\dot y=x\\x(0)=\{1,3\}\\y(0)=0\end{cases}`,
]) {
  check(`初期値の並び ${latex}`, typed(latex), saved(latex))
  check(`波括弧が残らない ${latex}`, /[⦃⦄]|fracpart/.test(typed(latex)), false)
}
check('1 つだけの並びは小数部分ではない', [typed(raw`y'=y,\ y(0)=\{3\}`), saved(raw`y'=y,\ y(0)=\{3\}`)], ["y'=y,y(0)=(3)", "y'=y,y(0)=(3)"])
check('方程式の無い行の波括弧は集合', typed(raw`g(1)=\{1,2\}`), 'g(1)=⦃1,2⦄')
check('方程式の右辺の波括弧は変えない', typed(raw`y'=\{x\}`), saved(raw`y'=\{x\}`))

// ---- 別の行を初期条件と読むのは、点が決まった値のときだけ ----
const given = (rows: [string, string[]?][]) => [...givenConditions(rows.map(([latex, states], id) => ({ id, latex, states })))].map(([id, g]) => [id, g.latex])
check('平衡点の曲線 y(2-y)=c は条件でない', given([[raw`y'=y(2-y)-c`, ['y']], [raw`y\left(2-y\right)=c`]]), [])
check('解の候補 y(x)=e^{-x} は条件でない', given([["y'=-y", ['y']], ['y(x)=e^{-x}']]), [])
check('時刻の関数 x(t) も', given([["x'=y,y'=-x", ['x', 'y']], [raw`x(t)=\cos t`]]), [])
check('ほかの状態を含む点も', given([["N'=NP,P'=-P", ['N', 'P']], ['N(P)=1']]), [])
check('点がスライダー・添字の付いた名前なら条件', [given([["y'=y", ['y']], ['y(a)=2']]), given([["y'=y", ['y']], ['y(x_0)=2']]), given([["y'=y", ['y']], [raw`y(x_{0})=2`]])], [[[0, 'y(a)=2']], [[0, 'y(x_0)=2']], [[0, raw`y(x_{0})=2`]]])
check("方程式 y'(x)=2x は、方程式の無い条件ではない", [looseCondition("y'(x)=2x"), looseCondition("y'(1)=2")], [null, ['y']])

// ---- 後ろに書いた範囲 ----
check('解く時間（括弧）', row(raw`x'=y,\ y'=-x\ \left(0\le t\le12\right)`), { body: "x'=y,y'=-x", ranges: { t: ['0', '12'] } })
check('解く時間（カンマ）', row(raw`x'=y,\ y'=-x,\ 0\le t\le T`), { body: "x'=y,y'=-x", ranges: { t: ['0', 'T'] } })
check('解く時間（∈）', row(raw`\ddot x+x=0,\ t\in[0,9]`), { body: "x''+x=0", ranges: { t: ['0', '9'] } })
check('解く時間（場合の括弧）', row(raw`\begin{cases}\dot x=y\\\dot y=-x\end{cases}\ (0\le t\le5)`), { body: "x'=y,y'=-x", ranges: { t: ['0', '5'] } })
check('続けて書いた文字の積の後', row(raw`x'=-kx,\ y'=kx-my\ (0\le t\le5)`)?.ranges, { t: ['0', '5'] })
check('間に書いた条件と一緒に', row(raw`x'=y,\ y'=-x\ (0\le t\le5),\ x(0)=2`), { body: "x'=y,y'=-x,x(0)=2", ranges: { t: ['0', '5'] } })
check('独立変数が x の式の t の範囲は読まない', row(raw`y'=x-y\ (0\le t\le5)`), null)
check('初期値の欄に範囲が混ざらない', odeConditions(raw`x'=y,\ y'=-x,\ x(0)=1,\ y(0)=2\ (0\le t\le5)`).map((c) => c.value), ['1', '2'])
check('欄に写す', fieldsFromRow(raw`x'=y,\ y'=-x,\ x(0)=1,\ y(0)=2\ (0\le t\le5)`, ['x', 'y'], undefined), { init: ['1', '2'], t0: '0' })
check('欄を変えたら行も', withParamRanges(raw`x'=y,\ y'=-x,\ 0\le t\le5`, { t: ['0', '8'] }), raw`x'=y,\ y'=-x\ \left(0\le t\le 8\right)`)

check('曲線の定義', row(raw`\sigma(t)=(t,t^3)\ (-1\le t\le2)`), { body: 'sigma(t)=(t,t^(3))', ranges: { t: ['-1', '2'] } })
check('曲線の定義の文は、ほかの行が使う範囲も持つ', [typed(raw`\eta(s)=(s,2s)\ (0\le s\le3)`), saved(raw`\eta(s)=(s,2s)\ (0\le s\le3)`)], Array(2).fill('{eta}(s)=(@cases(s,0<=s<=3),@cases(2s,0<=s<=3))'))
check('引数の名前は変えず、範囲は順番の欄に', row(raw`M(p,q)=(p,q,pq)\ (0\le p\le1,\ 0\le q\le2)`), { body: 'M(p,q)=(p,q,pq)', ranges: { u: ['0', '1'], v: ['0', '2'] } })
check('端が引数による範囲は読まない', row(raw`M(p,q)=(p,q,pq)\ (0\le p\le q,\ 0\le q\le2)`), null)

check('点を返す関数の値', row(raw`C(s)+wC'(s)\ (0\le w\le1)`), { body: "C(s)+tC'(s)", ranges: { t: ['0', '1'] } })
check('面を返す関数の値', row(raw`M(a,q)\ (0\le q\le3)`), { body: 'M(a,t)', ranges: { t: ['0', '3'] } })
check('複素数の値', row(raw`\frac{1}{2+it}\ (0\le t\le6)`), { body: '((1)/(2+it))', ranges: { t: ['0', '6'] } })
check('積分の変数は媒介変数でない', row(raw`(t,\int_0^t e^{-u^2}du)\ (-2\le t\le2)`)?.ranges, { t: ['-2', '2'] })
check('付け替え先が積分の変数なら読まない', row(raw`(s,\int_0^s e^{-t^2}dt)\ (0\le s\le2)`), null)
check('命令の名前の字は媒介変数でない', [row(raw`(t,\operatorname{round}(t))\ (0\le t\le4)`), row(raw`(s,\operatorname{sinc}(s))\ (0\le s\le4)`)?.body], [{ body: '(t,round(t))', ranges: { t: ['0', '4'] } }, '(t,sinc(t))'])
check('写像の範囲', row(raw`z\mapsto z^2\ (-1\le\operatorname{Re}z\le1,\ 0\le\operatorname{Im}(z)\le2)`), { body: '@conformal(z^(2))', ranges: { re: ['-1', '1'], im: ['0', '2'] } })
check('写像の極座標の範囲', row(raw`z\mapsto z^2\ (0\le r\le1,\ 0\le\theta\le\frac{\pi}{2})`), { body: '@conformal(z^(2))', ranges: { r: ['0', '1'], theta: ['0', raw`\frac {\pi }{2}`] } })
check('絶対値と偏角で書いた範囲', row(raw`z\mapsto\frac1z\ (1\le\left|z\right|\le2,\ 0\le\arg z\le\pi)`), { body: '@conformal(((1)/(z)))', ranges: { r: ['1', '2'], theta: ['0', raw`\pi`] } })
check('角を書かなければ 1 周', row(raw`z\mapsto z^3\ (0\le|z|\le2)`), { body: '@conformal(z^(3))', ranges: { r: ['0', '2'], theta: [raw`-\pi`, raw`\pi`] } })
check('直交座標と極座標は混ぜない', row(raw`z\mapsto z^2\ (0\le r\le1,\ 0\le\operatorname{Im}z\le1)`), null)
check('4 つの媒介変数', row(raw`(t_1\cos t_2,t_1\sin t_2,t_3,t_3t_4)\ (0\le t_1\le1,\ 0\le t_2\le\pi,\ -1\le t_3\le1,\ 0<t_4<2)`)?.ranges, { t1: ['0', '1'], t2: ['0', raw`\pi`], t3: ['-1', '1'], t4: ['0', '2'] })
check('名前だけの組は今までどおり領域', row(raw`(t_1,t_2,t_3,t_4)\ (0\le t_1\le1,0\le t_2\le1,0\le t_3\le1,0\le t_4\le1)`), null)
check('座標の式の条件は今までどおり', [row(raw`x+y\ (0\le x\le1)`), row(raw`y=ax\ (0\le a\le1)`)], [null, null])

check('関数の定義域（括弧）', [typed(raw`g(x)=x^3\ (-1\le x\le2)`), typed(raw`g(x)=x^3\{-1\le x\le2\}`)], ['g(x)=@cases(x^(3),-1<=x<=2)', 'g(x)=@cases(x^(3),-1<=x<=2)'])
check('関数の定義域（カンマ）', typed(raw`g(s)=\frac1s,\ s>0`), 'g(s)=@cases(((1)/(s)),s>0)')
check('1 行の場合分けは今までどおり', typed(raw`g(x)=x\ (x\ge0),\ -x\ (x<0)`), saved(raw`g(x)=x\ (x\ge0),\ -x\ (x<0)`))
check('y = … の範囲は今までどおり', typed(raw`y=x^3\ (0\le x\le2)`), 'y=x^(3),0<=x<=2')

// ---- 座標を関数と書いた行 ----
check('y(x) = …', typed(raw`y\left(x\right)=x^3-x`), 'y=x^(3)-x')
check('z(x, y) = …', typed(raw`z(x,y)=xy`), 'z=xy')
check('x(y) = …', typed(raw`x(y)=\cos y`), 'x=cosy')
check('保存した行は今までどおり', saved(raw`y(x)=x^3-x`), 'y(x)=x^(3)-x')
check('両辺に y があれば変えない', typed(raw`y(x)=1+y`), 'y(x)=1+y')
check('値での等式は変えない', [typed(raw`y(2)=4`), typed(raw`y(a)=4`)], ['y(2)=4', 'y(a)=4'])
check('自分の関数は変えない', typed(raw`h(x)=x^3`), 'h(x)=x^(3)')
check("y'(x)・y(x)", typed(raw`y''(x)+4y(x)=0,\ y(0)=1`), "y''+4y=0,y(0)=1")
check('dy/dx と y(x)', typed(raw`\frac{dy}{dx}=1-y(x)`), typed(raw`\frac{dy}{dx}=1-y`))
check("x'(t)・y(t)", typed(raw`x'(t)=-y(t),\ y'(t)=x(t),\ x(0)=1`), "x'=-y,y'=x,x(0)=1")
// y(t)(1-y(t)) を y(1-y)（y に 1-y を入れる）と読ませない
check("y(t)(1-y(t)) は積", typed(raw`y'(t)=y(t)(1-y(t)),\ y(0)=0.5`), "y'=y*(1-y),y(0)=0.5")
check("y(x)(2-y(x)) は積", typed(raw`y'(x)=y(x)(2-y(x))`), "y'=y*(2-y)")
check("∀ の中の y'(t) は、決めた関数の導関数", typed(raw`\forall t\in\mathbb R\ y'(t)=y(t)(1-y(t))`), "@forall(t)y'(t)=y(t)(1-y(t))")

// 打った行には印が付き、印の文で送られる。保存した行（印なし）は今までの文
const view = withLineMark(undefined, '', raw`y(x)=x^3`)
check('印', [isSingleSet(raw`y(x)=x^3`), bare(rowText(raw`y(x)=x^3`, view)), bare(rowText(raw`y(x)=x^3`, undefined))], [true, 'y=x^(3)', 'y(x)=x^(3)'])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexPasted: すべて成功')
