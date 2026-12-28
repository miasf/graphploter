// 媒介変数の範囲だけの行を、別の行の曲線・曲面に掛ける（spanRows.ts）。実行: npm test
import { spanConditions } from './latex.ts'
import { resolveSpans, restoredSpanBound, savedSpanBound, spansIn, type SpanBound, type SpanSource } from './spanRows.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const raw = String.raw

/** `#` で始まる行はメモ、`$a` はスライダー */
const list = (rows: string[], bound: Map<number, SpanBound> = new Map()): SpanSource[] =>
  rows.map((t, id) => (t.startsWith('#') ? { id, latex: null, note: t.slice(1) } : t.startsWith('$') ? { id, latex: null } : { id, latex: t, bound: bound.get(id) }))
const run = (...rows: string[]) => {
  const sliders = rows.filter((r) => r.startsWith('$')).map((r) => r.slice(1))
  return resolveSpans(list(rows), (n) => sliders.includes(n))
}
/** 図の行ごとの範囲 */
const ranges = (...rows: string[]) => [...run(...rows).uses].map(([id, u]) => [id, u.ranges])
const source = (...rows: string[]) => [...run(...rows).uses.values()].map((u) => u.source?.replace(/\s/g, ''))
const says = (...rows: string[]) => [...run(...rows).rows.values()].map((r) => r.info ?? `誤り: ${r.error}`)

const P = 'P(u,v)=(u,v,uv)'
const U = raw`0\le u\le2`
const V = raw`-1\le v\le1`

// ---- 範囲だけの行の読み ----
check('1 つの名前', spansIn(U), [{ name: 'u', lo: '0', hi: '2', strict: [false, false] }])
check('大きい方から', spansIn(raw`2>s\ge0`), [{ name: 's', lo: '0', hi: '2', strict: [false, true] }])
check('並べた名前', spansIn(raw`0\le u,v\le1`)?.map((s) => s.name), ['u', 'v'])
check('入れ子', spansIn(raw`0\le v\le u\le1`)?.map((s) => [s.name, s.lo, s.hi]), [['v', '0', 'u'], ['u', '0', '1']])
check('直積', spansIn(raw`(s,\theta)\in[0,2]\times[0,\pi]`)?.map((s) => [s.name, s.lo, s.hi]), [['s', '0', '2'], ['\\theta', '0', '\\pi']])
check('直積（\\left と開いた端）', spansIn(raw`\left(a,b\right)\in\left(0,1\right]\times\left[-1,2\right)`)?.map((s) => [s.name, s.lo, s.hi, s.strict]), [['a', '0', '1', [true, false]], ['b', '-1', '2', [false, true]]])
check('累乗', [raw`(u,v)\in[0,1]^2`, raw`(u,v,t)\in[0,1]^{3}`, raw`(u,v,t)\in[0,1]^2\times[2,3]`].map((r) => spansIn(r)?.map((s) => s.hi)), [['1', '1'], ['1', '1', '1'], ['1', '1', '3']])
check('区間', spansIn(raw`u\in[0,1]`)?.length, 1)
for (const r of [raw`0\le x\le1`, raw`(x,y)\in[0,1]^2`, raw`u\ge0`, raw`n\in\mathbb N`, raw`(m,n)\in\mathbb Z^2`, raw`(u,v)\in[0,1]`, raw`(u,v)\in[0,1]^3`, raw`u^2+v^2\le1`, raw`(1,2)\in[0,3]^2`, raw`(u,v)\in A\times B`, P, 'u=1', raw`0\le e\le1`])
  check(`範囲の行でない: ${r}`, spansIn(r), null)
check('条件の行の読みは変わらない', spanConditions(raw`a>0`), [{ parts: ['a', '0'], rels: ['>'] }])

// ---- 図に掛ける ----
check('曲面', ranges(P, U, V), [[0, { u: ['0', '2'], v: ['-1', '1'] }]])
check('順番によらない', ranges(U, V, P), [[2, { u: ['0', '2'], v: ['-1', '1'] }]])
check('片方だけ', ranges(P, U), [[0, { u: ['0', '2'] }]])
check('行の文はそのまま', source(P, U, V), [undefined])
check('媒介変数 3 つ・4 成分', ranges(raw`(u,v,t,u-v+t)`, U, V, raw`0\le t\le1`), [[0, { u: ['0', '2'], v: ['-1', '1'], t: ['0', '1'] }]])
check('名前の付いた 3 つ', ranges(raw`F(p,q,s)=(p,q,s,p-q+s)`, raw`(p,q,s)\in[0,1]^3`), [[0, { u: ['0', '1'], v: ['0', '1'], t: ['0', '1'] }]])
check('曲線', ranges(raw`C(t)=(\cos t,\sin t)`, raw`0\le t\le\pi`), [[0, { t: ['0', raw`\pi`] }]])
check('名前の違う引数', ranges(raw`(s,\theta)\in[0,2]\times[0,\pi]`, raw`Q(s,\theta)=(s\cos\theta,s\sin\theta)`), [[1, { u: ['0', '2'], v: ['0', raw`\pi`] }]])
check('極座標の名前も、引数なら', ranges(raw`Q(r,\theta)=(r\cos\theta,r\sin\theta)`, raw`0\le r\le2`, raw`0\le\theta\le\pi`)[0]?.[1], { u: ['0', '2'], v: ['0', raw`\pi`] })
check('組だけの行の名前', [ranges(raw`(a,b,ab)`, raw`0\le a,b\le1`), source(raw`(a,b,ab)`, raw`0\le a,b\le1`)], [[[0, { u: ['0', '1'], v: ['0', '1'] }]], ['(u,v,uv)']])
check('端にスライダー', ranges('$a', P, raw`0\le u\le a`), [[1, { u: ['0', 'a'] }]])
check('複素数の曲線', ranges(raw`\gamma(t)=2e^{it}`, raw`0\le t\le\pi`), [[0, { t: ['0', raw`\pi`] }]])
check('呼び出しの行にも', ranges(P, U, 'P(u,v)'), [[0, { u: ['0', '2'] }], [2, { u: ['0', '2'] }]])

// ---- 掛けない ----
check('スライダーの u は条件の行', run('$u', P, U).uses.size, 0)
check('座標の範囲は領域', ranges(P, raw`0\le x\le1`), [])
check('整数の条件', ranges(raw`P(n,v)=(n,v)`, raw`n\in\mathbb N`), [])
check('図が無ければ今までどおり', [...run(U, 'y=x^2').rows], [])
check('数の値の関数', ranges('f(u,v)=u+v', U), [])
check('数の式', ranges('u+v', U), [])
check('使わない名前の入った行', ranges(P, raw`0\le u\le1,\ 0\le k\le1`), [])
check('自分の行に範囲のある図', ranges(raw`(\cos t,\sin t)\ (0\le t\le1)`, raw`0\le t\le\pi`), [])
check('写像・微分方程式', ranges(raw`z\mapsto z^2`, raw`x'=y,\ y'=-t`, raw`0\le t\le1`), [])
check('f(x,y) の座標', ranges('F(x,y)=(x,y,xy)', raw`0\le x\le1`), [])
check('1 つ選ぶ行と、選んだ点', ranges(raw`f(x)=x^3-3x`, raw`c\in[0,2]`, raw`(c,f(c))`), [])
check('1 文字の ∈ でも、引数なら範囲', ranges(raw`P(c)=(c,c^2)`, raw`c\in[0,2]`), [[0, { t: ['0', '2'] }]])
check('max の , は組でない', ranges(raw`\max(u,v)`, U), [])

// ---- 端が別の媒介変数 ----
check('三角形', [ranges(P, U, raw`0\le v\le u`), source(P, U, raw`0\le v\le u`)], [[[0, { u: ['0', '2'], v: ['0', '1'] }]], ['@at(P(u,v),v,@cases((0)+((u)-(0))*v,(0)<=(u)))']])
check('入れ子の 1 行', ranges(P, raw`0\le v\le u\le1`), [[0, { u: ['0', '1'], v: ['0', '1'] }]])
check('逆向き・名前の付け替え', source(raw`Q(s,m)=(s,m)`, raw`0\le m\le3`, raw`m\le s\le 2m`), ['@at(Q(u,v),u,@cases((v)+((2v)-(v))*u,(v)<=(2v)))'])
check('3 つの入れ子は、外側に頼る方から', source(raw`(u,v,t)`, raw`0\le t\le v\le u\le1`)[0]?.replace(/@cases\(.*?\)\)\)/g, 'C'), '@at(@at((u,v,t),t,C,v,C')
check('定義の名前が残る', run(P, U, raw`0\le v\le u`).uses.get(0)?.def?.name, 'P')
check('決まらない端', [says(P, raw`0\le u\le v`, raw`0\le v\le u`).every((s) => s.startsWith('誤り: ') && s.includes('端が互いを使っている')), ranges(P, raw`0\le u\le v`, raw`0\le v\le u`)], [true, []])

// ---- 説明 ----
check('1 つの図', says(P, U), ['u の範囲（P(u, v) に掛けています）'])
const R = 'R(u,v)=(u,v,1)'
check('両方', says(P, R, U), ['u の範囲（P(u, v) と R(u, v) の両方に掛けています）'])
check('図ごとの範囲（図から書く）', [ranges(P, U, R, raw`3\le u\le4`), says(P, U, R, raw`3\le u\le4`)[0]], [[[0, { u: ['0', '2'] }], [2, { u: ['3', '4'] }]], 'u の範囲（P(u, v) に掛けています。R(u, v) には掛けていません（近い範囲の行だけを使います））'])
check('図ごとの範囲（範囲から書く）', ranges(U, V, P, raw`3\le u\le4`, raw`5\le v\le6`, R), [[2, { u: ['0', '2'], v: ['-1', '1'] }], [5, { u: ['3', '4'], v: ['5', '6'] }]])
check('図の説明', run(P, U, raw`0\le v<\frac{\pi}{2}`).uses.get(0)?.told, '範囲の行 0 ≤ u ≤ 2、0 ≤ v < π/2 の中だけ')

// ---- 番号つきの名前・ベクトルの箱（spanIndices.ts） ----
const T = '(u_1,u_2,u_1u_2)'
const box2 = [[1, { u: ['-1', '1'], v: ['-1', '1'] }]]
check('u₁, u₂ の組の箱', ranges(raw`(u_1,u_2)\in[-1,1]^2`, T), box2)
check('ベクトルの箱', ranges(raw`u\in[-1,1]^{2}`, raw`(u_{1},u_{2},u_{1}u_{2})`), box2)
check('係数の文字に続く u₁', source(raw`u\in[-1,1]^2`, '(u_1,u_2,ku_1u_2+au_1^2)'), ['(u,v,kuv+au^(2))'])
check('命令の中の字は番号つきの名前でない', source(raw`u\in[-1,1]^2`, raw`(u_1,u_2,\nu_1u_2)`), ['(u,v,{nu}_1v)'])
check('違う区間の直積', ranges(raw`u\in[0,1]\times[0,\pi]`, T), [[1, { u: ['0', '1'], v: ['0', raw`\pi`] }]])
check('1 つずつの範囲', ranges(raw`0\le u_1\le1`, raw`0\le u_2\le2`, 'P(u_1,u_2)=(u_1,u_2,1)'), [[2, { u: ['0', '1'], v: ['0', '2'] }]])
check('計算エンジンへ渡す文は u, v', source(raw`u\in[-1,1]^2`, T), ['(u,v,uv)'])
check('説明は元の名前', [says(raw`u\in[-1,1]^2`, T), run(raw`u\in[-1,1]^2`, T).uses.get(1)?.told], [['u₁, u₂ の範囲（組 (u₁, u₂ の式) に掛けています）'], '範囲の行 −1 ≤ u₁ ≤ 1、−1 ≤ u₂ ≤ 1 の中だけ'])
check('番号つきの定義の名前は、そのまま', run('f_1(u,v)=(u,v,uv)', raw`0\le u\le v`, raw`0\le v\le s_1`).uses.get(0)?.def?.name, 'f1')
check('成分を使わない箱は、今までどおり図', says(raw`u\in[-1,1]^2`, P), [])
check('u₁ がスライダーなら掛けない', ranges('$u1', '$u2', raw`(u_1,u_2)\in[-1,1]^2`, T), [])
const kept = run(raw`u\in[-1,1]^2`, T).bound.get(1)
check('覚えは元の行の文', kept, { u_1: { text: raw`u\in[-1,1]^2`, row: 0 }, u_2: { text: raw`u\in[-1,1]^2`, row: 0 } })

// ---- まとまり ----
check('自分のまとまり', ranges('#a', P, U, '#b', R, raw`3\le u\le4`), [[1, { u: ['0', '2'] }], [4, { u: ['3', '4'] }]])
check('無ければ上のまとまり', [ranges('#a', P, U, '#b', R), run('#a', P, U, '#b', R).uses.get(4)?.told], [[[1, { u: ['0', '2'] }], [4, { u: ['0', '2'] }]], '範囲の行 0 ≤ u ≤ 2 の中だけ（「a」のまとまり）'])
check('上に無ければ下', ranges(P, '#b', U), [[0, { u: ['0', '2'] }]])

const history = (...steps: string[][]) => {
  let bound = new Map<number, SpanBound>()
  let last = resolveSpans([], () => false)
  for (const rows of steps) {
    last = resolveSpans(list(rows, bound), () => false)
    bound = last.bound
  }
  return last
}
const both = ['#a', P, U, '#b', R, raw`3\le u\le4`]
const gone = ['#a', P, '', '#b', R, raw`3\le u\le4`]
check('消したら、ほかのまとまりへ移らない', [[...history(both, gone).uses.keys()], history(both, gone).lost.get(1)?.includes('無くなった')], [[4], true])
check('戻すと同じ', [...history(both, gone, both).uses], [...history(both).uses])
check('同じ行を書き換えたら付いていく', history([P, U], [P, raw`0\le u\le`], [P, raw`0\le u\le5`]).uses.get(0)?.ranges, { u: ['0', '5'] })
check('1 つだけの範囲を消すと、元の範囲', [history([P, U], [P, '']).uses.size, history([P, U], [P, '']).lost.size], [0, 0])
const saved = JSON.parse(JSON.stringify(savedSpanBound(history(both, gone).bound.get(1))))
check('保存して開いても移らない', resolveSpans(list(gone, new Map([[1, restoredSpanBound(saved)!]])), () => false).uses.has(1), false)
check('壊れた覚え', [restoredSpanBound(3), restoredSpanBound({ u: 5 }), restoredSpanBound({ u: raw`0\le v\le1` }), restoredSpanBound({})], [undefined, undefined, undefined, undefined])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('spanRows: すべて成功')
