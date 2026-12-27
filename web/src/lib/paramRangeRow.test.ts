// 範囲の欄で描く媒介変数の行（2026-12-09 の AB3）: `(\cos t,\sin t)\ (0\le t\le\pi)` は、行を書いたまま、
// 本体を普通の媒介変数の曲線（範囲は行の範囲の欄）として描く。欄を手で変えたら、行の後ろの括弧も書き直す。実行: npm test
import { latexToText, paramRangeRow, withParamRanges } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const row = (latex: string) => {
  const r = paramRangeRow(latex)
  return r && { body: latexToText(r.body).replace(/\s+/g, ''), ranges: r.ranges, written: r.written }
}

// カンマの後ろに範囲を書いた定義: 文は書いた行のまま、範囲だけを欄に写す（前は欄が 0〜2π のままで、t < 0 が描かれなかった）
const comma = raw`\gamma(t)=(t,t^2),\ -10^6\le t\le10^6`
check('カンマの範囲', paramRangeRow(comma) && { body: paramRangeRow(comma)!.body, ranges: paramRangeRow(comma)!.ranges }, { body: comma, ranges: { t: ['-10^6', '10^6'] } })
check('カンマの範囲を欄で変える', withParamRanges(comma, { t: ['-1', '2'] }), raw`\gamma(t)=(t,t^2),\ -1\le t\le 2`)
check('曲面のカンマの範囲', paramRangeRow(raw`S(u,v)=(u,v,uv),\ -1\le u\le1,\ 0<v<2`)?.ranges, { u: ['-1', '1'], v: ['0', '2'] })
check('端に引数のある範囲は写さない', paramRangeRow(raw`S(u,v)=(u,v,uv),\ 0\le u\le1,\ 0\le v\le u`), null)
check('数の関数の範囲は写さない', paramRangeRow(raw`f(t)=t^2,\ 0\le t\le1`), null)

// ---- 読み取り ----
check('曲線', row(raw`(\cos t,\sin t)\ (0\le t\le\pi)`), { body: '(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } })
check('\\left( \\right) の括弧', row(raw`\left(\cos t,\sin t\right)\ \left(0\le t\le\pi\right)`), { body: '(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } })
const system = raw`\begin{cases}x=\cos t\\y=\sin t\\0\le t\le\pi\end{cases}`
check('範囲も中に並べた連立', row(system), { body: '(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } })
check('連立の範囲を欄で変える', row(withParamRanges(system, { t: ['0', '1'] }) ?? '')?.ranges, { t: ['0', '1'] })
check('x の範囲のある連立は、曲線の範囲でない', row(raw`\begin{cases}y=x^2\\0\le x\le1\end{cases}`), null)
check('曲面（並べた名前の略・付け替え）', row(raw`(s,t,st)\ (0\le s,t\le1)`), { body: '(u,v,uv)', ranges: { u: ['0', '1'], v: ['0', '1'] }, written: { u: 's', v: 't' } })
check('曲面（名前ごと）', row(raw`(u,v,uv)\ (0\le u\le1,\ 0<v<2\pi)`), { body: '(u,v,uv)', ranges: { u: ['0', '1'], v: ['0', '2\\pi'] }, written: { u: 'u', v: 'v' } })
check('ギリシャの名前と ∈', row(raw`(\cos\theta,\sin\theta)\ (\theta\in[0,\pi])`), { body: '(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: '\\theta' } })
check('大きい方から', row(raw`(\cos t,\sin t)\ (\pi\ge t\ge0)`), { body: '(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } })
check('端にスライダー', row(raw`(\cos t,a\sin t)\ (-a\le t\le a)`), { body: '(cost,asint)', ranges: { t: ['-a', 'a'] }, written: { t: 't' } })

// 座標を媒介変数の式で書いた形（教科書の書き方）
const circle = { body: '(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } }
check('座標の組 = 式の組', row(raw`(x,y)=(\cos t,\sin t)\ (0\le t\le\pi)`), circle)
check('\\left の座標の組', row(raw`\left(x,y\right)=\left(\cos t,\sin t\right)\quad\left(0\le t\le\pi\right)`), circle)
check('座標ごとの式', row(raw`x=\cos t,\ y=\sin t\ (0\le t\le\pi)`), circle)
check('波括弧で並べた式', row(raw`\begin{cases}x=\cos t\\y=\sin t\end{cases}\ (0\le t\le\pi)`), circle)
check('θ で', row(raw`x=\cos\theta,\ y=\sin\theta\ (0\le\theta\le\pi)`), { ...circle, written: { t: '\\theta' } })
check('順番が逆でも', row(raw`y=\sin t,\ x=\cos t\ (0\le t\le\pi)`), circle)
check('空間の曲線', row(raw`(x,y,z)=(\cos t,\sin t,t)\ (0\le t\le\pi)`), { ...circle, body: '(cost,sint,t)' })
check('曲面', row(raw`(x,y,z)=(u,v,uv)\ (0\le u,v\le1)`), { body: '(u,v,uv)', ranges: { u: ['0', '1'], v: ['0', '1'] }, written: { u: 'u', v: 'v' } })
check('カンマの後の範囲', row(raw`x=\cos t,\ y=\sin t,\ 0\le t\le\pi`), circle)
check('空きの後の範囲', row(raw`(x,y)=(\cos t,\sin t)\quad t\in[0,\pi]`), circle)
check('組の後のカンマと範囲', row(raw`(\cos t,\sin t),\ 0\le t\le\pi`), circle)
check('波括弧の後の範囲', row(raw`\begin{cases}x=\cos t\\y=\sin t\end{cases}\quad 0\le t\le\pi`), circle)
check('カンマの範囲は、欄を変えると括弧の形に', withParamRanges(raw`x=\cos t,\ y=\sin t,\ 0\le t\le\pi`, { t: ['0', '1'] }), raw`x=\cos t,\ y=\sin t\left(0\le t\le 1\right)`)
check('座標の範囲は、今までどおり', row(raw`(x,y),\ 0\le x\le1`), null)
check('点と不等式は、今までどおり', row(raw`y=x,\ 0\le x\le1`), null)
check('座標を使う連立は、今までどおり', row(raw`x=\cos t,\ y=x\ (0\le t\le\pi)`), null)
check('場合分けは、今までどおり', row(raw`y=\begin{cases}x&x>0\\0&x\le0\end{cases}`), null)

// 組に数を掛けた・足した式、複素数の式（#385 の 3）
check('係数の付いた組', row(raw`2(\cos t,\sin t)\ (0\le t\le\pi)`), { body: '2(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } })
check('中心と半径', row(raw`(1,2)+r\left(\cos\theta,\sin\theta\right)\ (0\le\theta\le\pi)`), { body: '(1,2)+r(cost,sint)', ranges: { t: ['0', '\\pi'] }, written: { t: '\\theta' } })
check('複素数の式', row(raw`re^{it}\ (0\le t\le\pi)`), { body: 're^(it)', ranges: { t: ['0', '\\pi'] }, written: { t: 't' } })
// 値が点・複素数の関数かもしれない式も、範囲の欄で（文書 33 の TI12。前は「= か不等号を付けて」の誤り）。y = … の行は今までどおり
check('関数の値', [raw`f(a,b)\ (0\le a\le1)`, raw`y=2(t,1)\ (0\le t\le1)`].map(row), [{ body: 'f(t,b)', ranges: { t: ['0', '1'] }, written: { t: 'a' } }, null])
check('範囲でない条件は今までどおり', latexToText(raw`2(a,b)\ (a>0)`).replace(/\s+/g, ''), '2(a,b),a>0')

// ---- 範囲の欄にしないもの（今までの集合の読みのまま） ----
check('長方形でない範囲', row(raw`(s,t,st)\ (0\le s\le t)`), null)
check('本体に使っていない媒介変数', row(raw`(t,u)\ (0\le t\le1)`), null)
check('座標の条件', row(raw`y=x^2\ (0\le x\le2)`), null)
check('座標の組', row(raw`(x,y)\ (0\le t\le1)`), null)
check('範囲でない条件', row(raw`(\cos t,\sin t)\ (t\ne0)`), null)
check('整数', row(raw`(t,t^2)\ (t\in\mathbb Z)`), null)
check('括弧の無い行', row(raw`(\cos t,\sin t)`), null)
check('関係が 2 つ以上の並び', row(raw`f(t),g(t)\ (0\le t\le1)`), null)
// 集合の読み（像集合）は変わらない
check('集合の読み', latexToText(raw`(\cos t,\sin t)\ (0\le t\le\pi)`).replace(/\s+/g, ''), '⦃(cost,sint)∣0<=t<=pi⦄')

// ---- 欄を手で変えたときの書き直し ----
check('最大を変える', withParamRanges(raw`(\cos t,\sin t)\ (0\le t\le\pi)`, { t: ['0', raw`2\pi`] }), raw`(\cos t,\sin t)\ (0\le t\le 2\pi)`)
check('\\left( は残す', withParamRanges(raw`\left(\cos t,\sin t\right)\ \left(0\le t\le\pi\right)`, { t: ['-1', raw`\pi`] }), raw`\left(\cos t,\sin t\right)\ \left(-1\le t\le \pi\right)`)
check('並べた略から名前ごとへ', withParamRanges(raw`(s,t,st)\ (0\le s,t\le1)`, { u: ['0', '2'] }), raw`(s,t,st)\ (0\le s\le 2,\ 0\le t\le 1)`)
check('同じ範囲なら並べた略', withParamRanges(raw`(s,t,st)\ (0\le s\le 2,\ 0\le t\le 1)`, { u: ['0', '1'] }), raw`(s,t,st)\ (0\le s,t\le 1)`)
check('座標の組の行も書き直せる', withParamRanges(raw`(x,y)=(\cos t,\sin t)\ (0\le t\le\pi)`, { t: ['0', raw`2\pi`] }), raw`(x,y)=(\cos t,\sin t)\ (0\le t\le 2\pi)`)
check('< は残す・名前は行の名前', withParamRanges(raw`(\cos\theta,\sin\theta)\ (0<\theta<\pi)`, { t: ['0', '1'] }), raw`(\cos\theta,\sin\theta)\ (0<\theta<1)`)
check('書き直した行も同じに読める', row(withParamRanges(raw`(s,t,st)\ (0\le s,t\le1)`, { v: ['-1', '1'] })!), { body: '(u,v,uv)', ranges: { u: ['0', '1'], v: ['-1', '1'] }, written: { u: 's', v: 't' } })
check('範囲の欄の行でなければ書き直さない', withParamRanges(raw`y=x^2\ (0\le x\le2)`, { t: ['0', '1'] }), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('paramRangeRow: すべて成功')
