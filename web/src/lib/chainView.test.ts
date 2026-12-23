// 確率の推移（マルコフ連鎖。文書 30 の DF11）: ⚙ を出す行・欄の値・式の読み方・キー・サンプル。node --experimental-strip-types で流す
import { clearedPlaces, evenStart, isChainRow, startOf, stateCount, stateNames, writtenMatrix } from './chainView.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/chain.ts'
import { hasFeature } from './views/features.ts'
import { VIEW_KEYS } from './views/viewNames.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const row = (latex: string, more: object = {}) => ({ latex, kind: '', visible: true, ...more }) as unknown as PlotItem
const P2 = R`P=\begin{pmatrix}0.9&0.1\\0.5&0.5\end{pmatrix}`

// 1. 書いた行列の大きさと、⚙ を出す行
const sizes: [string, [number, number] | null][] = [
  [P2, [2, 2]],
  [R`P = \begin{bmatrix} 1 & 0 \\ 0 & 1 \\ \end{bmatrix}`, [2, 2]],
  [R`\begin{pmatrix}1&2&3\\4&5&6\end{pmatrix}`, [2, 3]],
  [R`P=\begin{pmatrix}\frac{1}{2}&\frac12\\1&0\end{pmatrix}`, [2, 2]],
  [R`P_1=\begin{pmatrix}1&0\\0&1\end{pmatrix}`, [2, 2]],
  [R`P=\begin{pmatrix}1&0\\0\end{pmatrix}`, null],
  [R`\begin{pmatrix}1&0\\0&1\end{pmatrix}\begin{pmatrix}1&0\\0&1\end{pmatrix}`, null],
  ['y=x^2', null],
]
for (const [latex, want] of sizes) check(`大きさ ${latex}`, writtenMatrix(latex), want)
check('2×2 の行', isChainRow(row(P2, { kind: 'P の定義（列ベクトル）' })), true)
check('行列の誤りの行にも（7×7 など）', isChainRow(row(P2, { error: '行列は 6×6 まで' })), true)
check('2×3 の行', isChainRow(row(R`\begin{pmatrix}1&2&3\\4&5&6\end{pmatrix}`)), false)
check('P^2 の行', isChainRow(row('P^2', { kind: '行列の列ベクトル' })), true)
check('det の行', isChainRow(row(R`\det P`, { kind: 'det = 3（列ベクトルが張る平行四辺形）' })), false)
check('スライダー・曲線', [isChainRow(row('a=1', { param: 'a' })), isChainRow(row('y=x^2', { kind: 'y = f(x)' }))], [false, false])
const drawn = row('P^2', { view: { chain: true, mcnames: '晴れ、 雨' }, scene: { feature: 'chain', handles: [1, 2, 3] } })
check('入れた行には出し続ける', [hasFeature(drawn, 'chain'), hasFeature(drawn, 'subspaces')], [true, false])
check('入れる前は、部分空間の ⚙ と並ぶ', hasFeature(row(P2, { kind: 'P の定義（列ベクトル）' }), 'subspaces'), true)

// 2. 欄の値
check('状態の名前', [stateCount(drawn), stateNames(drawn)], [3, ['晴れ', '雨', '3']])
check('初めの分布', ['', '2', '(1/2,1/2)', 's'].map((mcinit) => startOf(row(P2, { view: { mcinit } }))), [0, 2, 'expr', 'expr'])
check('同じ割合', latexToText(evenStart(2)).replace(/ /g, ''), '(((1)/(2)),((1)/(2)))')
check('丸を戻す', Object.keys(clearedPlaces({ mcx0: 1, mcy0: 2, mcx12: 3, mcn: 4, mcinit: 1 })), ['mcx0', 'mcy0', 'mcx12'])

// 3. 式の読み方（計算エンジンの文）。新しく打った行（集合の印つき）も同じ
const texts: [string, string][] = [
  [R`\operatorname{stationary}\left(P\right)`, '{stationary} (P)'],
  [R`\operatorname{absorb}\left(P\right)`, '{absorb} (P)'],
  [R`\left(1,0\right)P^3`, '(1,0)P^(3)'],
  [P2, 'P= ⟦0.9,0.1;0.5,0.5⟧'],
]
for (const [latex, want] of texts) check(latex, [latexToText(latex).trim(), latexToSetText(latex).trim()], [want, want])

// 4. キー: stationary の長押しに残り
const key = VIEW_KEYS.find((k) => k.label === 'stationary')
check('キー', key?.variants?.map((v) => v.label), ['absorb', 'absorbtime', '(1,0)Pⁿ'])

// 5. サンプル: 3 個、座標の名前のスライダーを使わない、動かせるものがある。図の行には推移の図の ⚙ が出る
const samples = Object.values(SAMPLES).flat()
check('数', samples.length, 3)
for (const s of samples) {
  const params = s.items.filter((i) => i.param !== undefined).map((i) => i.param!)
  check(`${s.label.slice(0, 12)} のスライダー`, params.length > 0 && !params.some((p) => 'wxyztr'.includes(p)), true)
  check(`${s.label.slice(0, 12)} の図`, s.items.some((i) => writtenMatrix(i.latex) && isChainRow(row(i.latex))), true)
}

if (failures > 0) throw Error(`${failures} 件が違います`)
console.log('chainView: OK')
