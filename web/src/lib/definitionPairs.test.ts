// 独自の関数と定義の対の表（views/definitionPairs.ts。文書 33 の TS6・TS7）のテスト。実行: npm test -- definitionPairs
//
// 1. 「定義を開く」の書き替え（LaTeX → LaTeX）
// 2. 表の形・README に全部の名前があるか
// 3. 計算エンジンの側のテストが使う文 core/tests/data/definition_pairs.txt が今の変換と同じか。違ったら落ちるので、作り直す:
//      PAIRS_WRITE=1 npm test -- definitionPairs
// 4. WASM で、値の対の短い行・定義の行が答え（手計算）と同じで、少し違う定義の行は違うこと
// @ts-ignore node の型を入れていない
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { pairReadings, rowText } from './views/lineMark.ts'
import { definitionRows, mayOpen, openDefinition, PAIRS, sheetOf, shortRows, type Example } from './views/definitionPairs.ts'

// @ts-ignore node の型を入れていない
const env = process.env as Record<string, string | undefined>
const R = String.raw
const failures: string[] = []
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) failures.push(`${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

// ---- 1. 書き替え ----
/** 開いた行（足した行 ;; 行）。開けなければ「開けない: 理由」、命令が無ければ null */
const opened = (latex: string, rows: string[] = []) => {
  const got = openDefinition(latex, sheetOf(rows))
  return got === null ? null : 'problem' in got ? `開けない: ${got.problem}` : [...got.rows, got.latex].join(';;')
}
const A23 = R`A=\begin{pmatrix}1&0&2\\0&1&1\end{pmatrix}`
const A32 = R`A=\begin{pmatrix}1&0\\1&1\\1&2\end{pmatrix}`
const cases: [string, string[], string | null][] = [
  // 指示書の 10 個
  [R`A^{+}b`, [A32], R`\operatorname{argmin}_{v\in\mathbb{R}^{2}}\left\lVert Av-b\right\rVert`],
  [R`\operatorname{cond}(A)`, [A32], R`\frac{\max_{\left\lVert v\right\rVert=1}\left\lVert Av\right\rVert}{\min_{\left\lVert v\right\rVert=1}\left\lVert Av\right\rVert}`],
  [R`\operatorname{mid}(A,B)`, [], R`\frac{A+B}{2}`],
  [R`\operatorname{mid}((0,0),(4,2))`, [], R`\frac{(0,0)+(4,2)}{2}`],
  [R`\operatorname{foot}\left(P,A,B\right)`, [], R`A+\frac{\left(P-A\right)\cdot\left(B-A\right)}{\left(B-A\right)\cdot\left(B-A\right)}\left(B-A\right)`],
  [R`\operatorname{dist}(A,B)`, [], R`\left\lVert A-B\right\rVert`],
  [R`y=\operatorname{interp}(P)`, ['P=[(0,1),(1,2)]'], R`X=\left[P_{1}\cdot\left(1,0\right),P_{2}\cdot\left(1,0\right)\right];;Y=\left[P_{1}\cdot\left(0,1\right),P_{2}\cdot\left(0,1\right)\right];;y=\sum_{i=1}^{2}Y_{i}\prod_{\substack{1\le j\le 2\\j\ne i}}\frac{x-X_{j}}{X_{i}-X_{j}}`],
  [R`\operatorname{totient}(n)`, ['n=12'], R`\#\left\{k\in\left\{1,\dots,n\right\}\mid\gcd\left(k,n\right)=1\right\}`],
  [R`2\operatorname{mid}(A,B)+C`, [], R`2\frac{A+B}{2}+C`],
  // 列の数は行列から。名前をたどる・動かす文字は使われていない字
  ['A^+b', [A23], R`\operatorname{argmin}_{v\in\mathbb{R}^{3}}\left\lVert Av-b\right\rVert`],
  ['B^+c', [A23, 'B=A', 'v=(1,2)', 'u=3'], R`\operatorname{argmin}_{w\in\mathbb{R}^{3}}\left\lVert Bw-c\right\rVert`],
  ['A^+b', [], '開けない: 行列の列の数が、行からは分かりません'],
  // 引数の式: 差・積の相手だけに、かっこ
  [R`\operatorname{dist}(P,Q+R)`, [], R`\left\lVert P-\left(Q+R\right)\right\rVert`],
  [R`\operatorname{mid}(P+Q,2R)`, [], R`\frac{P+Q+2R}{2}`],
  [R`\operatorname{centroid}((1,2),(3,4),\operatorname{mid}(A,B))`, [], R`\frac{(1,2)+(3,4)+\operatorname{mid}(A,B)}{3}`],
  // 式の一部: 前後を見て、要るときだけ、かっこ
  [R`\operatorname{mid}(A,B)^2`, [], R`\left(\frac{A+B}{2}\right)^2`],
  [R`2\operatorname{foot}(P,A,B)-P`, [], R`2\left(A+\frac{\left(P-A\right)\cdot\left(B-A\right)}{\left(B-A\right)\cdot\left(B-A\right)}\left(B-A\right)\right)-P`],
  [R`\operatorname{gcd}(4,6)x`, [], R`\left(\max\left\{d\in\mathbb{N}\mid d\mid 4\land d\mid 6\right\}\right)x`],
  // 数のすぐ後の分数は、帯分数に読まれるので、かっこ
  [R`2\operatorname{mean}(L)`, ['L=[1,2,4]'], R`2\left(\frac{1}{3}\sum_{i=1}^{3}L_{i}\right)`],
  // 名前の無い並びには、名前の行を足す
  [R`y=\operatorname{std}([1,2,4])`, ['L=[5,6]'], R`Q=[1,2,4];;y=\sqrt{\frac{1}{3}\sum_{i=1}^{3}\left(Q_{i}-\operatorname{mean}\left(Q\right)\right)^{2}}`],
  // 同じ命令が 2 つなら、初めの 1 つだけ
  [R`\operatorname{mid}(A,B)+\operatorname{mid}(B,C)`, [], R`\frac{A+B}{2}+\operatorname{mid}(B,C)`],
  [R`\operatorname{mid}(\operatorname{mid}(A,B),C)`, [], R`\frac{\operatorname{mid}(A,B)+C}{2}`],
  // 集合になる定義は、行にそれだけのとき
  [R`p=\operatorname{circumcenter}(A,B,C)`, ['p=3'], R`p=\left\{q\in\mathbb{R}^{2}\mid\left\lVert q-A\right\rVert=\left\lVert q-B\right\rVert=\left\lVert q-C\right\rVert\right\}`],
  [R`\operatorname{circumcenter}(A,B,C)+D`, [], '開けない: この命令の定義は集合なので、行にこの命令だけを書いたときに開けます'],
  // 開けないときの理由
  [R`\operatorname{std}(L)`, [], '開けない: 並びの個数が、行からは分かりません（L=[1,2,4] のように書いた並びで開けます）'],
  [R`\operatorname{std}(L)`, [R`L=[1,2,\dots,9]`], '開けない: 並びの個数が、行からは分かりません（L=[1,2,4] のように書いた並びで開けます）'],
  [R`\operatorname{meet}(A,B,C,D)`, ['A=(0,0,0)'], '開けない: 平面の点で開けます'],
  [R`\sup S`, [R`S=\{(x,y)\mid x<y\}`], '開けない: 平面の集合では、まだ開けません（数直線の集合で開けます）'],
  // 似ているが、集合・行列の命令でないもの。命令の無い行
  [R`\overline{z}`, ['z=2+i'], null],
  [R`x^{\circ}`, [], null],
  [R`\partial f`, ['f(x)=x'], null],
  [R`y=x^2`, [], null],
  [R`y=\sin x`, [], null],
  [R`\sup_{n}a_n`, [], null],
  [R`x^{2+}`, [], null],
  ['', [], null],
]
for (const [latex, rows, want] of cases) {
  check(latex, opened(latex, rows), want)
  if (want !== null) check(`${latex}（ボタンを出すか）`, mayOpen(latex), true)
}
check('ふつうの行には出さない', ['y=x^2', R`y=\sin x+\frac{1}{x}`, '', 'x^2+y^2=1'].map(mayOpen), [false, false, false, false])
// a がスライダーなら、命令は a をその値のままにして b だけを決める。a が別の定義の名前なら、決める字を替える
const fit = R`y=\operatorname{fit}(P,ax+b)`
check('fit: a はスライダー', opened(fit, ['P=[(0,1),(1,2)]', 'a=2'])?.split(';;').slice(2), [R`\operatorname{argmin}_{b\in\mathbb{R}}\sum_{i=1}^{2}\left(aX_{i}+b-Y_{i}\right)^{2}`, R`y=a\left(x-\operatorname{mean}\left(X\right)\right)+\operatorname{mean}\left(Y\right)`])
check('fit: a は別の定義', opened(fit, ['P=[(0,1),(1,2)]', 'a=(1,2)'])?.split(';;')[2], R`\operatorname{argmin}_{\left(p,b\right)\in\mathbb{R}^{2}}\sum_{i=1}^{2}\left(pX_{i}+b-Y_{i}\right)^{2}`)

// ---- 2. 表の形 ----
const readme: string = readFileSync(new URL('../../../README.md', import.meta.url), 'utf8')
for (const p of PAIRS) {
  if (p.state === 'まだ' && !p.why) failures.push(`${p.name}: 「まだ」の理由が無い`)
  if (p.state === '通る' && p.examples.length === 0 && !p.tests) failures.push(`${p.name}: 「通る」なのに例もテストも無い`)
  if (p.state === '通る') p.examples.forEach((e) => !e.wrong && failures.push(`${p.name}: 違う答えになる例が無い（${e.short}）`))
  if (!readme.includes(`| ${p.name} |`)) failures.push(`${p.name}: README の対の表に無い（| ${p.name} | の行）`)
}
check('名前は 1 つずつ', PAIRS.length, new Set(PAIRS.map((p) => p.name)).size)

// ---- 3. 計算エンジンの側へ渡す文 ----
/** 新しく打った行の、計算エンジンの文（数 2 つの組は、使われ方で点か区間か。画面と同じ） */
const texts = (rows: string[]) => {
  const items = rows.map((latex, id) => ({ id, latex, view: { line: true } }))
  const read = pairReadings(items)
  return items.map((it) => rowText(it.latex, { line: true, ...(read.get(it.id) ? { read: 'used' } : {}) }))
}
const text = (rows: string[]) => texts(rows).map((t) => t.replace(/\s+/g, ' ').trim()).join('␞')
const point = (v: number | readonly number[] | string) => (Array.isArray(v) ? v.join(',') : String(v))
const wrongRows = (e: Example) => [...(e.rows ? e.rows.split(';;') : []), ...(e.wrong ?? '').split(';;')]
const lines = PAIRS.flatMap((p) => p.examples.map((e) => [p.name, p.by, p.state, e.near ?? 1e-9, e.want.map(point).join(' '), (e.out ?? []).map(point).join(' '), text(shortRows(e)), text(definitionRows(e)), e.wrong ? text(wrongRows(e)) : ''].join('\t')))
const data = new URL('../../../core/tests/data/definition_pairs.txt', import.meta.url)
if (env.PAIRS_WRITE) writeFileSync(data, lines.join('\n') + '\n')
else if ((readFileSync(data, 'utf8') as string).replaceAll('\r', '') !== lines.join('\n') + '\n') failures.push('core/tests/data/definition_pairs.txt が今の表と違う（PAIRS_WRITE=1 npm test -- definitionPairs で作り直す）')

// ---- 4. 値（WASM）----
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('definitionPairs: WASM が無いので、値は飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  /** 最後の行の値（数・組の成分・ただ 1 つの点）。無ければ誤りの文 */
  const answer = (rows: string[]): number[] | string => {
    try {
      const lines = texts(rows)
      const row = lines.pop()!
      const names: string[] = []
      const values: number[] = []
      const defs = lines.filter((t) => {
        const m = /^\s*(\w+)\s*=\s*(-?[\d.]+)\s*$/.exec(t)
        if (m) (names.push(m[1].replace('_', '')), values.push(Number(m[2]), 0))
        return !m
      })
      api.definitions(defs.join('\n'))
      api.view_settings('line=true')
      const r = api.plot(row, new Float64Array([-5, 5, -5, 5, -5, 5]), 150, 40, 't', new Float64Array([0, 5]), names.join(','), new Float64Array(values), '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3), new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0)
      const v = Array.from(r.values().slice(5)).filter((_, k) => k % 2 === 0)
      return v.length > 0 ? v : r.kind
    } catch (e) {
      return `誤り: ${(e as Error).message ?? e}`
    }
  }
  const same = (got: number[] | string, want: readonly number[], near: number) => typeof got !== 'string' && got.length === want.length && got.every((v, k) => Math.abs(v - want[k]) <= near * Math.max(1, Math.abs(want[k])))
  let compared = 0
  for (const p of PAIRS.filter((p) => p.by === '値' && p.state === '通る')) {
    for (const e of p.examples) {
      const want = e.want as readonly number[]
      const [short, long, wrong] = [answer(shortRows(e)), answer(definitionRows(e)), answer(wrongRows(e))]
      // 集合・上限の行は、値が文で届く（点の座標は core の側で比べる）
      if (typeof short !== 'string' && !same(short, want, e.near ?? 1e-9)) failures.push(`${p.name}: 短い行 ${e.short} = ${short}（答え ${want}）`)
      if (typeof long !== 'string' && !same(long, want, e.near ?? 1e-9)) failures.push(`${p.name}: 定義の行 ${definitionRows(e).at(-1)} = ${long}（答え ${want}）`)
      if (same(wrong, want, e.near ?? 1e-9)) failures.push(`${p.name}: 違う定義 ${e.wrong} も同じ答え ${wrong}`)
      for (const [side, got] of [['短い', short], ['定義', long]] as const) if (typeof got === 'string' && got.startsWith('誤り')) failures.push(`${p.name}: ${side}の行が${got}（${side === '短い' ? e.short : definitionRows(e).join(';;')}）`)
      if (typeof short !== 'string' && typeof long !== 'string') compared++
    }
  }
  if (compared < 60) failures.push(`WASM で両方の値を比べた例が ${compared} 個しか無い`)
  console.log(`definitionPairs: 両方の値を比べた例 ${compared} 個`)
}

for (const f of failures) console.log(`NG  ${f}`)
if (failures.length > 0) throw new Error(`${failures.length} 件失敗`)
console.log('definitionPairs.test.ts: ok')
