// ほかの行で範囲つきに決めた経路 C(t)=(…), a≤t≤b の上の線積分の図と、定義の後ろに書いた範囲（x∈[0,1]・(0≤t≤1)）の読み
import { integralDisplay, latexToText, pathSetDefinition, setPathSets, setRegions, setSheetSets, sheetSetDefinition } from './latex.ts'
import { definedPaths, pathOfRange } from './views/quotientRows.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw
const text = (latex: string) => latexToText(latex).replace(/\s+/g, '')
const view = (latex: string) => {
  const d = integralDisplay(latex)
  return d === null ? null : 'error' in d ? d.error : { latex: d.latex, partial: d.partial, curtain: d.curtain, note: d.note }
}
setRegions({})

// ---- 定義の後ろの範囲は、どの書き方でも同じ ----
const square = 'f(x)=@cases(x^(2),0<=x<=1)'
for (const row of [raw`f(x)=x^2,\ 0\le x\le1`, raw`f(x)=x^2,\ x\in[0,1]`, raw`f(x)=x^2\quad(0\le x\le1)`, raw`f(x)=x^2\quad(x\in[0,1])`, raw`f(x)=x^2\quad x\in[0,1]`]) check(row, text(row), square)
check('開いた端', text(raw`f(x)=x^2,\ x\in(0,1]`), 'f(x)=@cases(x^(2),0<x<=1)')
check('端が ∞', text(raw`f(x)=\sqrt x,\ x\in[0,\infty)`), 'f(x)=@cases(sqrt(x),x∈[0,∞))')
check('名前の集合', text(raw`f(x)=x^2,\ x\in A`), 'f(x)=@cases(x^(2),x∈A)')
const parabola = 'C(t)=(@cases(t,0<=t<=1),@cases(t^(2),0<=t<=1))'
for (const row of [raw`C(t)=(t,t^2),\ 0\le t\le1`, raw`C(t)=(t,t^2),\ t\in[0,1]`, raw`C(t)=(t,t^2)\ (0\le t\le1)`, raw`C(t)=(t,t^2)\quad t\in[0,1]`]) check(row, text(row), parabola)
check('範囲の無い定義は、そのまま', [text(raw`f(x)=x^2`), text(raw`C(t)=(t,t^2)`)], ['f(x)=x^(2)', 'C(t)=(t,t^(2))'])

// ---- 範囲つきの経路の行 ----
const set = (row: string, ranges?: string[]) => pathSetDefinition(row, ranges)?.set.replace(/\\left|\\right|\s/g, '')
check('後ろの範囲', set(raw`C(t)=(t,t^2),\ 0\le t\le b`), raw`\{(t,t^2)\mid0\let\leb\}`)
check('半開区間', set(raw`\gamma(s)=(\cos s,\sin s)\quad s\in[0,\pi)`), raw`\{(\coss,\sins)\mid0\les<\pi\}`)
check('範囲だけの行', set(raw`C(t)=(t,t^2)`, [raw`0\le s\le3`, raw`0\le t\le2`]), raw`\{(t,t^2)\mid0\let\le2\}`)
for (const row of [raw`C(t)=(t,t^2)`, raw`p(t)=t^2,\ 0\le t\le1`, raw`F(x,y)=(x,y)`, raw`A=(1,2)`, 'y=x']) check(`経路でない ${row}`, pathSetDefinition(row), null)

// ---- 図: 名前は、その行の中身を積分記号の下に書いたのと同じ ----
const C = pathSetDefinition(raw`C(t)=(t,t^2),\ 0\le t\le1`)!
const terms = [raw`x\,ds`, raw`\sin(3t)\,ds`, raw`y\,dx+x\,dy`, raw`(y,x)\cdot d\mathbf r`]
for (const body of terms) {
  const direct = view(raw`\int_{\{(t,t^2)\mid 0\le t\le1\}}${body}`)
  setPathSets({ C: C.set })
  check(`∫_C ${body}`, view(raw`\int_C ${body}`), direct)
  check(`∫_C ${body} は幕`, typeof direct === 'object' && !!direct?.curtain, true)
  setPathSets({})
}
// ---- 名前を付けた曲面 S(u,v) も同じ ----
const plane = raw`\{(u,v,3u)\mid0\leu\le1,0\lev\le1\}`
check('曲面: 後ろの範囲', set(raw`S(u,v)=(u,v,3u),\ 0\le u\le1,\ 0\le v\le1`), plane)
check('曲面: まとめた範囲', set(raw`S(u,v)=(u,v,3u)\quad(0\le u,v\le1)`), plane)
check('曲面: 範囲だけの行', set(raw`S(u,v)=(u,v,3u)`, [raw`0\le v\le1`, raw`0\le u\le1`]), plane)
check('曲面: 端がもう 1 つの文字', set(raw`S(u,v)=(u,v,3u)`, [raw`0\le u\le1`, raw`0\le v\le u`]), raw`\{(u,v,3u)\mid0\leu\le1,0\lev\leu\}`)
check('曲面: 範囲が 1 つ足りない', set(raw`S(u,v)=(u,v,3u)`, [raw`0\le u\le1`]), undefined)
const S = pathSetDefinition(raw`S(u,v)=(u,v,3u),\ 0\le u\le1,\ 0\le v\le1`)!
for (const body of [raw`1\,dS`, raw`(0,0,1)\cdot d\mathbf S`]) {
  const direct = view(raw`\iint_{\{(u,v,3u)\mid 0\le u\le1,0\le v\le1\}}${body}`)
  setPathSets({ S: S.set })
  check(`∬_S ${body}`, view(raw`\iint_S ${body}`), direct)
  check(`∬_S ${body} は図になる`, typeof direct === 'object' && direct !== null, true)
  setPathSets({})
}
const overS = [raw`S(u,v)=(u,v,3u)`, raw`\iint_S1\,dS`].map((l) => latexToText(l))
check('ギリシャ文字の経路の名前', definedPaths([latexToText(raw`\gamma(t)=(t,t^2),\ -1\le t\le1`)]).has('\\gamma'), true)
check('曲面の名前', [...definedPaths([overS[0], latexToText(raw`f(u,v)=u+v`)])], ['S'])
check('範囲の行の持ち主', ['0<=u<=1', '0<=u<=1,0<=v<=1', '0<=s<=1', '0<=u<=1,0<=s<=1'].map((r) => pathOfRange(r, overS)), ['S', 'S', null, null])
// 範囲の欄に書いた名前は、欄のほう
setPathSets({ C: C.set })
setRegions({ C: raw`\left\{\left(t,0\right)\mid 0\le t\le2\right\}` })
check('欄が先', view(raw`\int_C x\,ds`), view(raw`\int_{\left\{\left(t,0\right)\mid 0\le t\le2\right\}} x\,ds`))
setRegions({})
setPathSets({})
// シートの集合
setSheetSets({ C: sheetSetDefinition(raw`C:x^2+y^2=1`)!.set })
check('シートの円', view(raw`\oint_C -y\,dx+x\,dy`), view(raw`\oint_{\left\{\left(x,y\right)\mid x^2+y^2=1\right\}} -y\,dx+x\,dy`))
setSheetSets({})

// ---- P dx + Q dy の幕の高さは、接線の成分（面積が積分の値）----
const height = (body: string) => {
  const d = view(raw`\int_{\{(t,t^2)\mid 0\le t\le1\}}${body}`)
  return typeof d === 'object' ? d?.latex.replace(/\\left\s*|\\right\s*|\s/g, '') : d
}
check('y dx', height(raw`y\,dx`), raw`\{(u,u^2,\frac{(.y|_{x=u,y=u^2})(\frac{d}{du}(u))}{|(\frac{d}{du}(u,u^2))|})\mid0\leu\le1\}`)
check('− の項', height(raw`2x\,dx-y^2\,dy`), raw`\{(u,u^2,\frac{((2(u)))(\frac{d}{du}(u))-(((u^2)^2))(\frac{d}{du}(u^2))}{|(\frac{d}{du}(u,u^2))|})\mid0\leu\le1\}`)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('pathPictures: すべて成功')
