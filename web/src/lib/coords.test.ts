// coords.ts のテスト。実行: npm test
import { autoCoord, autoRadius, coordConstantName, defaultAngleRange, metricRow, nonCoordUses, linearCoordLabel, linearCoordRequest, mapCoordLabel, mixPositions, restoredMapCoord, savedMapRow, vertexNormals, weldGroups, weldNormals } from './coords.ts'
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
/** 小数を丸めて比べる（法線の √2 など） */
const round = (v: ArrayLike<number>) => Array.from(v, (x) => Math.round(x * 1e6) / 1e6)

// mixPositions: s = 0 で q、s = 1 で target、途中は 1 次式。NaN の区切りを保つ
{
  const q = new Float32Array([0, 0, 0, NaN, NaN, NaN, 1, 2, 3])
  const t = new Float32Array([2, 4, 6, NaN, NaN, NaN, 3, 2, 1])
  check('s = 0 は q そのもの', mixPositions(q, t, 0) === q, true)
  check('s = 1 は target そのもの', mixPositions(q, t, 1) === t, true)
  const m = mixPositions(q, t, 0.5)
  check('s = 0.5 の 1 点目', Array.from(m.subarray(0, 3)), [1, 2, 3])
  check('NaN の区切りを保つ', Array.from(m.subarray(3, 6)).every((v) => Number.isNaN(v)), true)
  check('s = 0.5 の 3 点目', Array.from(m.subarray(6, 9)), [2, 2, 2])
  check('target が無い（座標系なし）なら q', mixPositions(q, new Float32Array(0), 0.5) === q, true)
}

// vertexNormals: xy 平面の正方形（2 つの三角形）は、全部の頂点で (0, 0, 1)
{
  const pos = new Float32Array([0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0])
  const n = vertexNormals(pos, new Uint32Array([0, 1, 2, 0, 2, 3]))
  check('平面の法線', round(n), [0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1])
}

// weldGroups / weldNormals: 同じ位置の 2 頂点（継ぎ目）の法線を、足し合わせてそろえる
{
  const target = new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 2, 0, 1])
  const g = weldGroups(target, new Uint32Array([0, 1, 2, 3, 4, 2]))
  check('継ぎ目の組', Array.from(g), [1, 3, -1])
  const normals = new Float32Array([0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1])
  weldNormals(normals, g)
  const s = Math.round(Math.SQRT1_2 * 1e6) / 1e6
  check('そろえた法線', round(normals), [0, 0, 1, s, s, 0, 0, 0, 1, s, s, 0, 0, 0, 1])
}

// autoCoord: θ・φ・ρ を使う式は、自動で極座標・円柱座標・球座標
{
  const kind = (latex: string, flat = false, defined: string[] = []) => autoCoord(latexToText(latex), flat, new Set(defined))?.kind ?? null
  check('2D の r = θ は極座標', kind('r=\\theta', true), 'polar')
  check('3D の r = θ は円柱座標', kind('r=\\theta'), 'cylinder')
  check('3D の z = r cos θ は円柱座標', kind('z=r\\cos\\theta'), 'cylinder')
  check('量化した r は座標ではない', kind('\\exists r>0\\,\\forall q\\in\\mathbb{R}\\left(\\left|q\\right|<r\\right)'), null)
  check('⋂ で動く r は座標ではない', [kind('\\bigcap_{r>0}\\bigcup_{0<t<r}A_t', true), kind('\\bigcup_{r>0}\\bigcap_{0<t<r}A_t=\\left[0,1\\right]', true)], [null, null])
  check('φ があれば球座標', kind('r=1+\\frac{\\sin(3\\theta)\\sin(4\\phi)}{4}'), 'sphere')
  check('ρ だけでも球座標', kind('\\rho=2'), 'sphere')
  check('偏微分の等式は主張（ヤコビアン）', kind('\\frac{\\partial x}{\\partial r}\\frac{\\partial y}{\\partial\\theta}-\\frac{\\partial x}{\\partial\\theta}\\frac{\\partial y}{\\partial r}=r', true), null)
  check('偏微分の等式は主張（ラプラシアン）', kind('\\frac{\\partial^2u}{\\partial r^2}+\\frac1{r^2}\\frac{\\partial^2u}{\\partial\\theta^2}=0', true), null)
  check('短い書き方の偏微分も主張', [kind('x_ry_\\theta-x_\\theta y_r=r', true), kind('\\det\\begin{pmatrix}x_r&x_\\theta\\\\y_r&y_\\theta\\end{pmatrix}=r'), kind('x_{\\theta\\theta}=-x(r,\\theta)', true)], [null, null, null])
  check('x(r,θ) の等式も主張', kind('x(r,\\theta)^2+y(r,\\theta)^2=r^2', true), null)
  check('ヤコビ行列式の等式も主張', kind('\\det DT(r,\\theta)=r', true), null)
  check('決めた関数の偏微分も', [kind('u_r^2+\\frac1{r^2}u_\\theta^2=1', true, ['u']), kind('u_{rr}+\\frac1ru_r=0', true, ['u'])], [null, null])
  check('微分した値の面は図のまま', kind('z=\\frac{\\partial}{\\partial r}(r^2\\cos\\theta)'), 'cylinder')
  check('ρ のときの名前', autoCoord(latexToText('\\rho=\\phi'), false, new Set())?.names, ['rho', 'theta', 'phi'])
  check('2D の φ は対象外', kind('r=\\phi', true), null)
  check('θ が無ければ対象外', kind('z=x+y'), null)
  check('r だけの式も', kind('z=\\sin r'), 'cylinder')
  check('2D の r = 2 は円', kind('r=2', true), 'polar')
  check('x と一緒の r はスライダーかもしれない', kind('z=rx'), null)
  check('r がパラメータなら対象外', kind('z=\\sin r', false, ['r']), null)
  check('θ がパラメータなら対象外', kind('r=\\theta', false, ['theta']), null)
  check('関数の定義は対象外', kind('f(\\theta)=\\sin\\theta'), null)
  check('組は対象外', kind('(\\cos\\theta,\\sin\\theta)'), null)
  check('不等式も', kind('r\\le 2\\cos\\theta', true), 'polar')
  // #282: 集合の書き方の中で範囲の条件に出る r・θ は媒介変数の領域（束縛されていない r・θ は今のまま）
  const polarSet = '\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid 0\\le r\\le 1,0\\le\\theta\\le 3\\pi\\right\\}'
  check('集合の書き方の r・θ は媒介変数', [kind(polarSet, true), kind(polarSet)], [null, null])
  check('定義の右辺でも', kind(`D=${polarSet}`, true), null)
  check('∈ の範囲・∧ でつないだ条件も', [kind('\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid r\\in\\left[0,1\\right]\\land 0\\le\\theta\\le\\pi\\right\\}', true)], [null])
  check('r だけ束縛されていても', kind('\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid 0\\le r\\le 1\\right\\}', true), null)
  check('集合の上の積分も', kind(`\\iint_{${polarSet}}1\\,dA`, true), null)
  check('組が (x, y) の集合の r・θ は極座標', kind('\\left\\{\\left(x,y\\right)\\mid r\\le 2\\cos\\theta\\right\\}', true), 'polar')
}

// 文書 21 の D14（RD10）: 座標の名前を左辺にした定数の行は、ほかの見えている行がその名前を座標でない意味で使っていればパラメータ
{
  const t = (latex: string) => latexToText(latex)
  /** 行 own の自動の座標系（others はほかの見えている行） */
  const kindWith = (own: string, others: string[], flat = false, added = false) => {
    const non = new Set<string>()
    for (const o of others) for (const n of nonCoordUses(t(o))) non.add(n)
    return autoCoord(t(own), flat, new Set(), non, added)?.kind ?? null
  }
  check('座標の名前の定数の行', [coordConstantName(t('r=0.5')), coordConstantName(t('\\phi=\\frac{1+\\sqrt5}{2}')), coordConstantName(t('\\rho=a'))], ['r', 'phi', 'rho'])
  check('座標を使う右辺は定数の行でない', [coordConstantName(t('r=1+\\cos\\theta')), coordConstantName(t('r=\\theta')), coordConstantName(t('z=0.5')), coordConstantName(t('r\\le 2'))], [null, null, null, null])
  check('行 r=2 だけなら今どおり円', kindWith('r=2', [], true), 'polar')
  check('r=2 とそれを使う x^2+y^2=r^2 ならパラメータ', kindWith('r=2', ['x^2+y^2=r^2'], true), null)
  check('3D の r=0.5 と球・円柱の連立（598）', kindWith('r=0.5', ['x^2+y^2+z^2=1,x^2+y^2=r^2']), null)
  check('φ の定数と x, y, z の式（800）', kindWith('\\phi=\\frac{1+\\sqrt5}{2}', ['4(\\phi^2x^2-y^2)(\\phi^2y^2-z^2)(\\phi^2z^2-x^2)=(1+2\\phi)(x^2+y^2+z^2-1)^2']), null)
  check('z = … + r sin x の r（942）', kindWith('r=1', ['z=2xy+2\\pi r\\sin x\\cos y']), null)
  check('ほかの行が座標として使うなら円柱のまま', kindWith('r=1', ['z=r\\cos\\theta']), 'cylinder')
  check('極座標の曲線と並べた r=2 は円のまま', kindWith('r=2', ['r=1+\\cos\\theta'], true), 'polar')
  check('ほかの行が座標でない θ を使えば θ もパラメータ', kindWith('\\theta=1', ['y=\\theta x'], true), null)
  check('組の成分の r はパラメータ', kindWith('r=2', ['(r\\cos t,r\\sin t)'], true), null)
  check('続けて書いた rx・arx の r もパラメータ', [kindWith('r=1.5', ['y=rx'], true), kindWith('r=1.5', ['y=arx+1']), kindWith('\\theta=1', ['y=2\\theta x'], true)], [null, null, null])
  check('続けて書いた座標のある右辺は定数の行でない', coordConstantName(t('r=xy')), null)
  // 関係の無い点の式（#385 の 2）
  check('複素数の曲線 re^{it} の r はパラメータ', [kindWith('r=1.5', ['re^{it}'], true), kindWith('r=1.5', ['re^{it}\\ (0\\le t\\le\\pi)'], true), kindWith('r=1.5', ['1+re^{i\\theta}'], true)], [null, null, null])
  check('点の式でない行・積分の中の r は数えない', [kindWith('r=2', ['r^2'], true), kindWith('r=2', ['\\int_0^1re^{it}dr'], true), kindWith('r=2', ['\\arctan t'], true)], ['polar', 'polar', 'polar'])
  check('範囲の括弧で束縛した r は数えない', kindWith('r=2', ['(r\\cos t,r\\sin t,t)\\ (0\\le r\\le 1,\\ 0\\le t\\le\\pi)']), 'cylinder')
  check('関数の定義の引数の θ は数えない', kindWith('\\theta=1', ['f(\\theta)=\\theta x'], true), 'polar')
  check('z と φ は球座標で座標でない', [...nonCoordUses(t('z=\\phi'))], ['phi'])
  check('z と θ は円柱座標の座標', [...nonCoordUses(t('z=\\theta'))], [])
  check('「スライダーを追加」で足した r=1 はいつもパラメータ', kindWith('r=1', [], false, true), null)
  check('足した行の印は定数の行だけに効く', kindWith('r=1+\\cos\\theta', [], true, true), 'polar')
  check('ほかの行の印は定数でない行に効かない', kindWith('r=1+\\cos\\theta', ['y=rx'], true), 'polar')
}

// defaultAngleRange: θ が三角関数の中だけなら 0〜2π、外にもあれば 0〜12π
{
  const r = (latex: string) => defaultAngleRange(latexToText(latex), 'theta')[1]
  check('らせん', r('r=\\theta'), '12\\pi')
  check('等角らせん', r('r=e^{\\frac{\\theta}{5}}'), '12\\pi')
  check('バラ曲線', r('r=\\cos(2\\theta)'), '2\\pi')
  check('括弧なしの三角関数', r('r=1+\\cos\\theta'), '2\\pi')
  check('入れ子の括弧', r('r=\\sin(2(\\theta+1))'), '2\\pi')
  check('三角関数の外にもある', r('r=\\theta\\sin\\theta'), '12\\pi')
  check('φ は 0〜π', defaultAngleRange('r = phi', 'phi'), ['0', '\\pi'])
}

// autoRadius: 表示範囲の箱が全部入る半径
{
  check('負の半径も', autoRadius('polar', [[-3, 3], [-4, 4], [-1, 1]], true), ['-5', '5'])
  check('負の半径は曲線だけ', autoRadius('polar', [[-3, 3], [-4, 4], [-1, 1]]), ['0', '5'])
  const signed = (latex: string, flat = true) => autoCoord(latexToText(latex), flat, new Set())?.signedRadius
  check('リマソンは負の半径も', signed('r=1+2\\cos\\theta'), true)
  check('不等式は負の半径なし', signed('r\\le 2+\\cos\\theta'), false)
  check('z = f(r, θ) は負の半径なし', signed('z=r\\cos\\theta', false), false)
  // 後ろに書いた角度の範囲は、曲線の式ではない（前は内側の輪が落ちた）。書いた範囲を作る範囲にする（前は既定の 0〜2π と重なる所だけ）
  check('範囲つきのリマソンも', signed('r=1+2\\cos\\theta,\\ 0\\le\\theta\\le2\\pi'), true)
  check('r の条件があれば負の半径なし', signed('r=1+2\\cos\\theta,\\ r\\ge0'), false)
  const written = (latex: string, flat = true) => {
    const w = autoCoord(latexToText(latex), flat, new Set())?.written ?? {}
    return Object.entries(w).map(([n, { lo, hi }]) => `${lo ?? ''}<${n}<${hi ?? ''}`.replace(/\s/g, '')).join(' ')
  }
  check('負の角から', written('r=6\\cos\\theta,\\ -\\frac{\\pi}{2}\\le\\theta\\le\\frac{\\pi}{2}'), '-((pi)/(2))<theta<((pi)/(2))')
  check('括弧で添えた範囲', written('r=\\theta\\ (0\\le\\theta\\le16\\pi)'), '0<theta<16pi')
  check('大きいほうから', written('r=\\theta,\\ 4\\pi\\ge\\theta>1'), '1<theta<4pi')
  check('区間で', written('r=\\theta,\\ \\theta\\in[\\pi,3\\pi]'), 'pi<theta<3pi')
  check('片側だけ', written('r=\\theta,\\ \\theta\\ge-\\pi'), '-pi<theta<')
  check('端の無い側は既定', written('r=e^{\\theta},\\ -\\infty<\\theta<\\pi'), '<theta<pi')
  check('端に座標', written('r=1,\\ 0\\le\\theta\\le z', false), '0<theta<')
  check('球座標の 2 つの角', written('r=2,\\ 0\\le\\phi\\le\\frac{\\pi}{3},\\ -1\\le\\theta\\le1', false), '0<phi<((pi)/(3)) -1<theta<1')
  check('領域は少し広げて切る', written('r\\le6\\cos\\theta,\\ -\\frac{\\pi}{2}\\le\\theta\\le\\frac{\\pi}{2}'), '(-((pi)/(2)))-0.05<theta<(((pi)/(2)))+0.05')
  check('1 周の領域は広げない', [written('r\\le2,\\ 0\\le\\theta\\le2\\pi'), written('r\\le2,\\ -\\pi\\le\\theta\\le\\pi')], ['0<theta<2pi', '-pi<theta<pi'])
  check('範囲が無ければ無し', written('r=\\theta'), '')
  check('円柱座標は xy 平面', autoRadius('cylinder', [[-3, 3], [-4, 4], [-9, 9]]), ['0', '5'])
  check('球座標は 3 つの座標', autoRadius('sphere', [[-2, 2], [-3, 3], [-6, 6]]), ['0', '7'])
}

// 写像の行を座標系として使う（文書 4 の C2）: 一覧の名前と、保存・読み込みでの行の覚え方
{
  check('写像の行の名前', mapCoordLabel('等角写像 w = z^2（格子 17 + 17 本）（等角でない点: z = 0（角が 2 倍））'), '写像: z ↦ z^2')
  check('極の格子の名前', mapCoordLabel('等角写像 w = e^(z)（極の格子 9 + 9 本）（縦 0 の平面）'), '写像: z ↦ e^(z)')
  check('写像の行でない', mapCoordLabel('陰関数'), null)
  // 保存して読み直すと、同じ行を選んだまま（読み込みでは id が振り直される）
  const before = [{ id: 7 }, { id: 3 }, { id: 12 }]
  const row = savedMapRow(before, 12)
  check('保存は並びの位置', row, 2)
  const after = [{ id: 1 }, { id: 2 }, { id: 3 }]
  check('読み込みで id に戻す', restoredMapCoord(after, row), 3)
  check('消えた行は保存しない', savedMapRow(before, 99), undefined)
  check('選んでいない', savedMapRow(before, undefined), undefined)
  check('古いデータ（欄が無い）', restoredMapCoord(after, undefined), undefined)
  check('壊れた位置', restoredMapCoord(after, 5), undefined)
}

// 線形写像の行を座標系として使う（文書 14 の LX5）: 一覧の名前は計算エンジンへ送る式から（説明の文字列は読まない）
{
  check('線形写像の行の名前', linearCoordLabel('@linear(A)'), '線形写像: x ↦ A x')
  check('積', linearCoordLabel('@linear(AB)'), '線形写像: x ↦ AB x')
  check('じかに書いた行列', linearCoordLabel('@linear(⟦2,1;1,2⟧)'), '線形写像: x ↦ (2 1; 1 2) x')
  check('ベクトルの名前の印は外す', linearCoordLabel('@linear(vec_M)'), '線形写像: x ↦ M x')
  check('線形写像の行でない', linearCoordLabel('x^2+y^2=1'), null)
  check('等角写像の行でない', linearCoordLabel('@conformal(z^(2))'), null)
  check('中身が空', linearCoordLabel('@linear()'), null)
  // 依頼は恒等の座標系で、作る範囲は表示範囲（行列によらない）
  check('恒等の座標系', linearCoordRequest([[-3, 3], [-2.5, 2.5], [-1, 1]]), { map: '(x, y, z)', ranges: [['-3', '3'], ['-2.5', '2.5'], ['-1', '1']], names: '', linear: true })
}

// 計量の行がある一覧の、計量から決まる量の主張の r・θ は、計量の座標（極座標の曲線の式でない）
{
  const kind = (latex: string, metric = true) => autoCoord(latexToText(latex), true, new Set(), new Set(), false, metric)?.kind ?? null
  const claims = ['g^{22}=\\frac1{r^2}', 'g_{ij}V^iV^j=1+4r^2', 'V_iV^i=r^2+\\theta^2', '\\nabla_1w_2=-\\frac\\theta r', '\\tilde g_{22}=r^2', 'K=\\frac1{r^2}', '\\Delta f=8r\\cos\\theta', 'g^{ij}\\partial_if\\,\\partial_jf=4r^2']
  for (const c of claims) check(`計量の主張 ${c}`, kind(c), null)
  check('行列の等式', kind('J^\\top J=\\begin{pmatrix}1&0\\\\0&r^2\\end{pmatrix}', false), null)
  for (const c of ['r=1+\\cos\\theta', 'r^2=\\cos2\\theta', 'r\\cos\\theta=1']) check(`計量の行があっても曲線 ${c}`, kind(c), 'polar')
  check('計量の行が無ければ、今までどおり', kind('K=\\frac1{r^2}', false), 'polar')
  const metric = (latex: string) => metricRow(latexToText(latex))
  const rows = ['ds^2=dr^2+r^2d\\theta^2', 'g=dr^2+r^2d\\theta^2', 'g=\\begin{pmatrix}1&0\\\\0&r^2\\end{pmatrix}', 'g_{ij}=\\partial_iS\\cdot\\partial_jS', 'g=J^\\top J']
  for (const r of rows) check(`計量の行 ${r}`, metric(r), true)
  for (const r of ['g=9.8', 'g(x)=x^2', 'g(x)=\\int_0^xt\\,dt', 'g=ab+d', 'r=\\cos\\theta']) check(`計量の行でない ${r}`, metric(r), false)
}

// 範囲を後ろに書いた θ だけの三角方程式は、曲線でなく方程式（kc35）
{
  const polar = (latex: string) => autoCoord(latexToText(latex), true, new Set())?.kind ?? null
  check('θ の方程式', polar('2\\cos^2\\theta-\\cos\\theta-1=0\\quad(0\\leqq\\theta<2\\pi)'), null)
  check('範囲付きの曲線', polar('r=1+2\\cos\\theta\\quad(0\\leqq\\theta\\leqq 2\\pi)'), 'polar')
  check('範囲の無い θ の式は今までどおり', polar('\\sin\\theta=\\frac{1}{2}'), 'polar')
  check('半直線', polar('\\theta=\\frac{\\pi}{3}'), 'polar')
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('coords.ts: すべて成功')
