// 行列の部分空間・最小二乗・直交化（文書 30 の DF4）: ⚙ を出す行の見分け・式の読み方・キー・サンプル。node --experimental-strip-types で流す
import { latexToText } from './latex.ts'
import { MATRIX_ROWS } from './calcKeys.ts'
import { matrixViews } from './subspacesView.ts'
import { SAMPLES } from './samples/views/subspaces.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const row = (latex: string, kind = '', more: object = {}) => ({ latex, kind, visible: true, ...more }) as unknown as PlotItem
const scene = (feature: string) => ({ scene: { feature } })

// 1. ⚙ を出す行
const rows: [string, string, object, string[]][] = [
  [R`A=\begin{pmatrix}1&2\\2&4\end{pmatrix}`, 'A の定義（列ベクトル）', {}, ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  [R`A=\begin{bmatrix}1 & 2 & 3 & 4\end{bmatrix}`, 'A の定義', {}, ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv', 'spread']],
  ['AB', '行列の列ベクトル', {}, ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  // 図にした後も、同じ行に出る（⚙ で戻せる）
  [R`A=\begin{pmatrix}1&2\\2&4\end{pmatrix}`, 'A の定義（A の 4 つの部分空間（2×2、階数 1））', scene('subspaces'), ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  ['AB', 'AB の 4 つの部分空間（2×2、階数 1）', scene('subspaces'), ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  [R`B=\left[\left(1,1\right),\left(2,0\right)\right]`, 'B の定義', {}, ['qr']],
  [R`\left[\left(1,1\right),\left(2,0\right)\right]`, '点 × 2', {}, ['qr']],
  [R`\operatorname{gramschmidt}\left((1,1),(2,0)\right)`, 'グラム・シュミットの正規直交化', {}, ['qr']],
  [R`A\begin{pmatrix}x\\y\end{pmatrix}=\begin{pmatrix}1\\1\end{pmatrix}`, '', { error: '解がありません' }, ['fit', 'elim']],
  // 作用素ノルム・条件数（文書 33 の TS3）: 計算エンジンが空の絵を重ねた行。書き方は問わない
  [R`\left\|A\right\|`, '‖ ‖ = 3（高さがこの値の平面）', scene('subspaces'), ['norm']],
  [R`\sup_{\left\|v\right\|=1}\left\|Av\right\|`, 'z = f(x, y)', scene('subspaces'), ['norm']],
  [R`N\left(B\right)`, 'z = f(x, y)', scene('subspaces'), ['norm']],
  [R`\kappa\left(M\right)=\left\|M\right\|\left\|M^{-1}\right\|`, 'κ の定義（y = kappa(x)）', scene('subspaces'), ['norm']],
  [R`N\left(A\right)=\sup_{\left\|v\right\|=1}\left\|Av\right\|`, 'N の定義（行列を渡して使います。絵は A の行の行列）', scene('subspaces'), ['norm']],
  // 絵を入れたまま、スライダーで逆行列が無くなった行（切れるように）
  [R`\left\|A\right\|\left\|A^{-1}\right\|`, '', { error: '逆行列がありません', view: { linalg: 'norm' } }, ['norm']],
  // 成分が 4 つ以上の点の並び・集合・行列は、広がりの向きからも（選んだ前後で同じ並び）
  [R`P=\left[\left(1,2,3,4\right),\left(0,1,0,2\right)\right]`, 'P の定義', {}, ['qr', 'spread']],
  [R`P=\left[\left(1,2,3,4\right),\left(0,1,0,2\right)\right]`, 'P の定義（広がりの向きから見た図（2 個の点・4 成分））', scene('principal'), ['qr', 'spread']],
  [R`P=\left\{\left(1,f(2,3),3,\frac{1}{2}\right),\left(0,1,0,2\right)\right\}`, '有限集合（2 個）', {}, ['spread']],
  [R`D=\begin{pmatrix}1&2&3&4\\0&1&0&2\end{pmatrix}`, 'D の定義（広がりの向きから見た図（2 個の点・4 成分））', scene('principal'), ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv', 'spread']],
  ['A^2', '4×4 の行列', {}, ['spread']],
  ['A^2', '広がりの向きから見た図（4 個の点・4 成分）', scene('principal'), ['spread']],
  // 誤りになっても戻せる
  [R`P=\left[\left(1,2,3,q\right)\right]`, '', { error: '変数', view: { linalg: 'spread' } }, ['qr', 'spread']],
  // 3 成分までの点・成分の中のカンマ・数の並び
  [R`P=\left[\left(1,2,3\right),\left(0,1,0\right)\right]`, 'P の定義', {}, ['qr']],
  [R`P=\left[\left(f(1,2),g(3,4)\right)\right]`, 'P の定義', {}, ['qr']],
  [R`S=\left\{1,2,3,4,5\right\}`, '有限集合（5 個）', {}, []],
  [R`L=\left[1,2,3,4\right]`, '数の並び（4 個）', {}, []],
  // 出さない行
  [R`\left\|A\right\|\left\|A^{-1}\right\|`, '', { error: '逆行列がありません' }, []],
  [R`f\left(v\right)=Av`, 'f の定義（ベクトルを渡して使います）', scene('subspaces'), []],
  [R`N\left(M\right)=\sup_{\left\|v\right\|=1}\left\|Mv\right\|`, 'N の定義（行列を渡して使います）', scene('subspaces'), []],
  // 解の図の行には、掃き出しだけ（文書 37 の LN3）
  // 混ぜ方・成分の格子にした後も、同じ並び
  ['uA+vB', '(uA + vB) の混ぜ方（単位円の像）', scene('subspaces'), ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  ['AB', 'AB の成分の格子（2 軸、2×2）', scene('subspaces'), ['four', 'qr', 'norm', 'mix', 'cells', 'elim', 'equiv']],
  ['Ax=b', 'Ax = b の解 x = (1, 1)', scene('subspaces'), ['elim']],
  [R`A\left(x,y\right)`, 'ベクトル場', {}, []],
  [R`\det A`, 'det = 3（列ベクトルが張る平行四辺形。面積は |det|）', {}, []],
  [R`\vec{x}\mapsto A\vec{x}`, '線形写像 x ↦ A x（2×2）', {}, []],
  ['y=x^2', 'y = f(x)', {}, []],
  ['a=1', '', { param: 'a' }, []],
  [R`P=\left[\left(0,1\right),\left(1,2\right)\right]`, '点の並び', scene('data'), ['qr']],
  [R`T=\begin{pmatrix}1&2\\2&4\end{pmatrix}`, '', scene('table'), []],
]
for (const [latex, kind, more, want] of rows) check(`⚙ ${latex}`, matrixViews(row(latex, kind, more)), want)

// 2. 式の読み方（計算エンジンの文）
const texts: [string, string][] = [
  ['A^{+}', 'A^(+)'],
  ['A^+b', 'A^(+)b'],
  [R`\operatorname{pinv}(A)`, '{pinv} (A)'],
  [R`\sigma_{\min}(M)`, '{sigma}_(min)(M)'],
  [R`\sigma_{\max}\left(zI-A\right)`, '{sigma}_(max)(zI-A)'],
  [R`\operatorname{cond}(M)`, '{cond} (M)'],
  [R`\rho(M)`, 'rho (M)'],
  // 正の実数・右からの値は、今までどおり
  [R`\mathbb{R}^+`, '(0,∞)'],
]
for (const [latex, want] of texts) check(latex, latexToText(latex).trim(), want)

// 3. キー: 逆行列の長押しに A⁺、特異値のキーの長押しに残り
const keys = MATRIX_ROWS.flat()
const variants = (label: string) => (keys.find((k) => k.label === label)?.variants ?? []) as readonly string[]
check('A⁺ のキー', variants('A⁻¹'), ['#@^{+}', '#@^{\\ast}'])
check('σ のキー', variants('σₘᵢₙ').map((v) => latexToText(v.replaceAll('#?', 'M')).trim()), ['{sigma}_(max)(M)', '{sigma}_1(M)', '@norm(M)', '{cond} (M)', '@norm(A) @norm(A^(-1))', 'rho (M)', '{sigma}_(min)(zI-A)=0.5', 'Ax=b'])

// 4. サンプル: 6 個、座標の名前のスライダーを使わない、動かせるものがある
const samples = Object.values(SAMPLES).flat()
check('数', samples.length, 6)
for (const s of samples) {
  const params = s.items.filter((i) => i.param !== undefined).map((i) => i.param!)
  check(`${s.label.slice(0, 12)} のスライダー`, params.length > 0 && !params.some((p) => 'wxyztr'.includes(p)), true)
  for (const i of s.items) latexToText(i.latex)
}

if (failures > 0) throw Error(`${failures} 件が違います`)
console.log('subspacesView: OK')
