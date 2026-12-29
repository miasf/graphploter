// パラメータの平面と小窓（文書 18 の PP1。paramPane.ts）: 出す場所・小窓を出す点・束ねた文字・位置・矢印の本数のテスト。実行: npm test
import { boundNames, paneArrowCount, paneBox, paneClosed, paneHost, paneKind, paneLabel, paneLabelNames, paneNameTop, panePending, paneReady, paneSettingsRow, panePressAction, paneRangeFilled, pressHit, paneRangeOf, paneResolution, placeOf, placeWhy, planeAxisNames, savedPane, savedPlace, PANE_MARGIN, type PaneRange } from './paramPane.ts'
import type { Handle } from './dragPoints'
import type { PlotItem } from './types'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

/** テスト用の行（使う所だけ） */
function row(id: number, patch: Partial<PlotItem> = {}): PlotItem {
  return { id, latex: '', visible: true, usedParams: [], params: [], ranges: {}, ...patch } as unknown as PlotItem
}
const free = (params: string[]): Handle => ({ kind: 'free', params, at: [0, 0, 0], jacobian: [1, 0, 0, 1, 0, 0], values: params.map(() => 0) })
const along = (param: string): Handle => ({ kind: 'along', param, at: [0, 0, 0], curve: new Float64Array() })
const fixed = (params: string[]): Handle => ({ kind: 'fixed', params, at: [0, 0, 0] })

// ---- 種類: 2.5 の表の PP1・PP4 の道（今の計算エンジンの種類の文で確かめた）----
for (const k of ['y = f(x)', 'x = f(y)', 'r = f(θ)', '媒介変数表示の曲線', '点', '点 × 2', '点（不等式で切り取り）', '陰関数の曲線', '不等式の領域（2D）', '数列の階段図（50 回の反復）', '数列の点', '数列の軌道（複素平面）', '分岐図（6409 点）', 'ベクトル場 · 360 本の矢印', '常微分方程式の解曲線'])
  check(`出せる種類: ${k}`, paneKind(k), true)
// PP4: 流れの絵の画像の層（LIC・FTLE・吸引域）・脱出時間の図・z = f(x, y) の値の塗り分け
for (const k of [
  'LIC（筋の長さ 20）とベクトル場 · 原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1）',
  'LIC（筋の長さ 20）とベクトル場 · 60 本の矢印',
  'FTLE（近似。格子の幅で差分。T = 10・前向き 最大 0.406）と常微分方程式の解曲線',
  '吸引域（2 つの収束先:  (−1, 0)・(1, 0) の近く。T = 50）と常微分方程式の解曲線',
  '脱出時間（u の漸化式・300 回まで・次数 2）',
  '脱出時間（u の漸化式・30 回まで・次数なし）（GPU に移せない関数を使うので、粗い画像で描きます）',
  'z の値で塗り分け',
])
  check(`出せる種類（PP4）: ${k}`, paneKind(k), true)
for (const k of [undefined, '', 'z = f(x, y)', 'z = f(x, y) の切り口（f = 0）', 'w の値で断面を塗り分け（30 枚）', 'F の定義（z = F(x, y)）', 'j の定義（数列の点）', '3 変数の関数', '3 変数の関数の断面の値', '複素平面の点', '等角写像 w = z²（格子 17 + 17 本）',
  // 3 次元の場・3 つの状態の断面の流れの絵（本体の切り口の位置に結び付いている）・確かめていないフラクタル
  'LIC（3 次元の場の断面。筋の長さ 20）とベクトル場', 'FTLE（3 次元の断面。近似。格子の幅で差分。T = 10）と常微分方程式の解曲線', '吸引域（3 次元の断面。2 つの収束先:  …）と常微分方程式の解曲線',
  'ニュートン法（f の根・50 回まで）', '反復の写像（g・40 回まで）'])
  check(`出せない種類: ${k}`, paneKind(k), false)
// PP8: 文書 14 の線形写像の行（2×2 だけ）と 2 次形式の行（LX10）。3 次元の行列・x, y を表示していないときは 2D 表示で描かないので本体
for (const k of ['線形写像 x ↦ A x（2×2）', '線形写像 x ↦ AB x（2×2）', '線形写像 x ↦ A⁻¹A x（2×2）', '2 次形式 · 楕円（半軸 1, 0.57735） · 固有値 1, 3', '2 次形式 · 境界: 双曲線（…） · 固有値 2, −1'])
  check(`出せる種類（PP8）: ${k}`, paneKind(k), true)
for (const k of ['線形写像 x ↦ A x（3×3）（3×3 の線形写像は 3D 表示で描きます）', '線形写像 x ↦ A x（2×3）（2×3 の線形写像は 3D 表示で描きます）', '線形写像 x ↦ A x（2×2）（線形写像の図は、x, y, z を表示しているときに描けます）', '線形写像 x ↦ A x（2×2）（縦 0 の平面）'])
  check(`出せない種類（PP8）: ${k}`, paneKind(k), false)

// ---- 小窓を出す点・束ねた文字 ----
const handles = new Map<number, Handle[]>([
  [1, [free(['p', 'q'])]],
  [2, [along('r')]],
  [3, [fixed(['p', 'q'])]],
  [4, [free(['p', 'q'])]],
])
const handlesOf = (id: number) => handles.get(id) ?? []
const point = row(1, { pane: { on: true } })
check('入れた点の行', paneHost([row(9), point], handlesOf)?.id, 1)
check('入れていない点の行は出さない', paneHost([row(1)], handlesOf), undefined)
check('隠した点の行は出さない', paneHost([row(1, { pane: { on: true }, visible: false })], handlesOf), undefined)
check('誤りのある点の行は出さない', paneHost([row(1, { pane: { on: true }, error: 'x' })], handlesOf), undefined)
check('動かせない点（fixed だけ）は出さない', paneHost([row(3, { pane: { on: true } })], handlesOf), undefined)
check('入れた行の最初の 1 つ（D5）', paneHost([row(2, { pane: { on: true } }), row(4, { pane: { on: true } })], handlesOf)?.id, 2)
check('束ねた文字: (p, q)', boundNames(handlesOf(1)), ['p', 'q'])
check('束ねた文字: (r, 0)', boundNames(handlesOf(2)), ['r'])
check('束ねた文字: 動かせない点は数えない', boundNames(handlesOf(3)), [])
check('束ねた文字: 重なりなし', boundNames([free(['a', 'b']), along('b'), along('c')]), ['a', 'b', 'c'])

// ---- 出す場所（placeOf の表）----
const bound = ['p', 'q']
const kindOk = 'ベクトル場 · 360 本の矢印'
const kindNo = '3 変数の関数'
for (const uses of [true, false])
  for (const place of [undefined, 'pane', 'main'] as const)
    for (const ok of [true, false]) {
      const it = row(5, { kind: ok ? kindOk : kindNo, usedParams: uses ? ['q', 'c'] : ['c'], place })
      // 出せない種類はいつも本体。出せる種類は、place があればそれ、無ければ束ねた文字を使うかで決める
      const want = !ok ? 'main' : place ?? (uses ? 'pane' : 'main')
      check(`出す場所: 使う ${uses}・${place ?? '自動'}・種類 ${ok ? '出せる' : '出せない'}`, placeOf(it, point, bound), want)
    }
check('小窓を出す点が無ければ本体', placeOf(row(5, { kind: kindOk, usedParams: ['p'] }), undefined, bound), 'main')
check('点の行そのものは本体（文字を使っていても）', placeOf(row(1, { kind: '点', usedParams: ['p', 'q'], pane: { on: true } }), point, bound), 'main')
check('点の行そのものは小窓を選んでも本体', placeOf(row(1, { kind: '点', usedParams: ['p', 'q'], place: 'pane' }), point, bound), 'main')
check('パラメータの行は本体', placeOf(row(6, { kind: 'パラメータ', usedParams: ['p'], param: { name: 'c', re: 1, im: 0 }, place: 'pane' }), point, bound), 'main')
check('定義の行は本体', placeOf(row(7, { kind: 'y = f(x)', usedParams: ['p'], def: 'f', place: 'pane' }), point, bound), 'main')
check('積分の図の行は本体', placeOf(row(8, { kind: 'y = f(x)', usedParams: ['p'], integralOf: 5 }), point, bound), 'main')
check('種類がまだ分からない行は本体', placeOf(row(9, { usedParams: ['p'], place: 'pane' }), point, bound), 'main')
// 文字を使うほかの点の行 (p + 1, q)（文書 18 の区切りで種類の文を「点」にした後も、前と同じく小窓）
check('ほかの点の行は小窓', placeOf(row(14, { kind: '点', usedParams: ['p', 'q'] }), point, bound), 'pane')
check('媒介変数の名前で使う（params）', placeOf(row(10, { kind: '媒介変数表示の曲線', params: ['q'] }), point, bound), 'pane')
check('流れの絵（LIC）は小窓（PP4）', placeOf(row(11, { kind: 'LIC（筋の長さ 20）とベクトル場', usedParams: ['p'], field: { draw: 'lic' } }), point, bound), 'pane')
check('吸引域は小窓（PP4）', placeOf(row(12, { kind: '吸引域（2 つの収束先:  …。T = 50）と常微分方程式の解曲線', usedParams: ['p'], basin: {} as PlotItem['basin'] }), point, bound), 'pane')
check('3 次元の断面の LIC は本体', placeOf(row(13, { kind: 'LIC（3 次元の場の断面。筋の長さ 20）とベクトル場', usedParams: ['p'], field: { draw: 'lic' } }), point, bound), 'main')
check('脱出時間の図は小窓（PP4。定義の行を通して文字を使う）', placeOf(row(14, { kind: '脱出時間（u の漸化式・300 回まで・次数 2）', usedParams: ['p', 'q'] }), point, bound), 'pane')
check('脱出時間の図でも文字を使わなければ本体', placeOf(row(15, { kind: '脱出時間（z の漸化式・300 回まで・次数 2）', usedParams: [] }), point, bound), 'main')
// 理由の 1 行
check('理由: 使うため', placeWhy(row(5, { kind: kindOk, usedParams: ['q', 'c'] }), point, bound).why, '今は小窓（q を使うため）')
check('理由: 使わないため', placeWhy(row(5, { kind: kindOk, usedParams: ['c'] }), point, bound).why, '今は本体（p, q を使わないため）')
check('理由: 選んだ', placeWhy(row(5, { kind: kindOk, place: 'pane' }), point, bound).why, '今は小窓（「表示する場所」で小窓を選んだため）')
check('理由: 出せない種類', placeWhy(row(5, { kind: kindNo, usedParams: ['p'] }), point, bound).why, 'この種類の行は小窓に出せません')
check('理由: 小窓が無ければ空', placeWhy(row(5, { kind: kindOk, usedParams: ['p'] }), undefined, bound).why, '')
// PP8: 線形写像の行を座標系にした式（写される式）は、自動なら写像の行に付いていく（文字を使わなくても小窓・使っても本体）。選んだ場所が先
check('写される式: 写像の行が小窓', placeWhy(row(16, { kind: '陰関数の曲線' }), point, bound, 'pane'), { place: 'pane', why: '今は小窓（座標系の線形写像の行が小窓にあるため）' })
check('写される式: 写像の行が本体', placeWhy(row(16, { kind: '陰関数の曲線', usedParams: ['p'] }), point, bound, 'main'), { place: 'main', why: '今は本体（座標系の線形写像の行が本体にあるため）' })
check('写される式: 選んだ場所が先', placeOf(row(16, { kind: '陰関数の曲線', place: 'main' }), point, bound, 'pane'), 'main')
check('写される式: 出せない種類は本体', placeOf(row(16, { kind: '3 変数の関数' }), point, bound, 'pane'), 'main')
check('線形写像の行は文字を使えば小窓', placeOf(row(17, { kind: '線形写像 x ↦ A x（2×2）', usedParams: ['p'] }), point, bound), 'pane')

// ---- もう 1 つの図（文書 25 の FV14a）: 点の行が無くても、「小窓」を選んだ行があれば小窓に出す ----
const noPoint = (it: PlotItem) => placeOf(it, undefined, [])
const area = row(21, { latex: 'y=x^2', kind: 'y = f(x)', place: 'pane' })
const spot = row(22, { latex: '(s,s^2)', kind: '点', usedParams: ['s'], place: 'pane' })
const ball = row(23, { latex: 'x^2+y^2=s', kind: '陰関数の曲線', usedParams: ['s'] })
check('点なし: 小窓を選んだ行は小窓', placeWhy(area, undefined, []), { place: 'pane', why: '今は小窓（「表示する場所」で小窓を選んだため）' })
check('点なし: 点の行も、小窓を選べば小窓', noPoint(spot), 'pane')
check('点なし: 選んでいない行は、同じ文字を使っていても本体', noPoint(ball), 'main')
check('点なし: 本体を選んだ行は本体', noPoint(row(24, { kind: 'y = f(x)', place: 'main' })), 'main')
check('点なし: 出せない種類は本体と、その理由', placeWhy(row(25, { kind: kindNo, place: 'pane' }), undefined, []), { place: 'main', why: 'この種類の行は小窓に出せません' })
check('点なし: 種類がまだ分からない行は本体', noPoint(row(26, { place: 'pane' })), 'main')
check('点なし: パラメータ・定義・範囲・積分の図の行は本体', [
  row(27, { kind: 'y = f(x)', place: 'pane', param: { name: 's', re: 1, im: 0 } }),
  row(27, { kind: 'y = f(x)', place: 'pane', def: 'f' }),
  row(27, { kind: 'y = f(x)', place: 'pane', regionName: 'D' }),
  row(27, { kind: 'y = f(x)', place: 'pane', integralOf: 3 }),
].map(noPoint), ['main', 'main', 'main', 'main'])
check('点なし: 写される式は、小窓の線形写像の行に付いていく', placeOf(row(28, { kind: '陰関数の曲線' }), undefined, [], 'pane'), 'pane')
check('点なし: フォルダの中の行も同じ', noPoint({ ...area, folder: 2 }), 'pane')
// 点の ⚙ を切った（× で閉じた）: 「小窓」を選んだ行だけで小窓を開き直さない
check('点の ⚙ を切ってある間は本体', placeWhy(area, undefined, [], undefined, { closed: true }), { place: 'main', why: '今は本体（点の ⚙ の小窓のチェックが切ってあるため）' })
check('切ってあっても、選んでいない行の理由は空', placeWhy(ball, undefined, [], undefined, { closed: true }), { place: 'main', why: '' })
check('点の ⚙ を切った', paneClosed([row(1, { pane: { on: false } }), area], handlesOf), true)
check('一度も入れていない点・入れた点・点の無い図は、切ったのではない', [[row(1), area], [row(1, { pane: { on: true } }), area], [area]].map((l) => paneClosed(l, handlesOf)), [false, false, false])
check('切った点の行を隠した・消した・動かせなくなったら、切ったのではない（選んだ行で開く）', [
  [row(1, { pane: { on: false }, visible: false }), area],
  [area],
  [row(3, { pane: { on: false } }), area],
].map((l) => paneClosed(l, handlesOf)), [false, false, false])
// 点の行を後から足す・消す: 足せば束ねた文字の振り分け、消せば選んだ行だけ
const cased = [area, spot, ball]
check('点の行を足す前', cased.map(noPoint), ['pane', 'pane', 'main'])
check('点の行を足した後', cased.map((it) => placeOf(it, row(2, { pane: { on: true } }), ['s'])), ['pane', 'pane', 'pane'])
// 開いた直後: 点の行の計算が届くまで、選んだ行だけでは開かない（点の行の範囲・大きさで開く）
check('点の行を待つ', panePending([area, row(1, { latex: '(p,q)', pane: { on: true } })]), true)
check('待たない: 計算が届いた・誤り・隠した・空・点の設定が無い', [
  { kind: '点' }, { error: 'x' }, { visible: false }, { latex: '' }, { pane: undefined },
].map((p) => panePending([area, row(1, { latex: '(p,q)', pane: { on: true }, ...p } as Partial<PlotItem>)])), [false, false, false, false, false])
// 3D 表示（FV14a の (2)）: 出す場所は 2D と同じ。種類は、2D として頼んだ結果（kind2d。今の式のもの）で見る
const v3 = { view3d: true }
const in3d = (it: PlotItem, host?: PlotItem, b: string[] = [], mapIn?: 'pane' | 'main') => placeOf(it, host, b, mapIn, v3)
const seen = (kind: string, latex = 'L') => ({ latex, kind2d: { latex, kind } })
check('3D: 小窓を選んだ行は、種類が分からないうちから小窓（本体に描かず、2D として頼んで決める）', placeWhy(row(40, { latex: 'y=x^2', place: 'pane' }), undefined, [], undefined, v3), { place: 'pane', why: '今は小窓（「表示する場所」で小窓を選んだため）' })
check('3D: 3D の種類の文は見ない（陰関数の曲面でも、2D では曲線）', in3d(row(40, { ...seen('陰関数の曲線'), kind: '陰関数の曲面', place: 'pane' })), 'pane')
check('3D: 2D として頼んだら小窓に出せない種類だった行は本体', placeWhy(row(40, { ...seen(kindNo), kind: '陰関数の曲線', place: 'pane' }), undefined, [], undefined, v3), { place: 'main', why: 'この種類の行は小窓に出せません' })
check('3D: 式を書き換えたら、もう 1 回 2D で頼んで決める', in3d(row(40, { latex: 'y=x', kind2d: { latex: '3 変数', kind: kindNo }, place: 'pane' })), 'pane')
check('3D: 選んでいない行は本体（種類が分からなくても頼み直さない）', [in3d(row(41)), in3d(row(41, { ...seen('y = f(x)') })), in3d(row(41, { place: 'main' }))], ['main', 'main', 'main'])
check('3D: パラメータ・定義の行は、小窓を選んであっても本体', [in3d(row(42, { place: 'pane', def: 'f' })), in3d(row(42, { place: 'pane', param: { name: 's', re: 0, im: 0 } }))], ['main', 'main'])
check('3D: 点の ⚙ を切ってある間は本体', placeOf(row(40, { latex: 'y=x', place: 'pane' }), undefined, [], undefined, { ...v3, closed: true }), 'main')
// 2D ⇄ 3D を切り替えても、点の行があるときの振り分け（placeOf の表）は同じ
for (const uses of [true, false])
  for (const place of [undefined, 'pane', 'main'] as const)
    for (const kind of [kindOk, kindNo]) {
      const it = row(43, { ...seen(kind), kind, usedParams: uses ? ['q'] : [], place })
      check(`3D と 2D で同じ: 使う ${uses}・${place ?? '自動'}・${kind}`, in3d(it, point, bound), placeOf(it, point, bound))
    }
check('3D: 点の行そのものは本体', in3d(row(1, { ...seen('点'), usedParams: ['p', 'q'], place: 'pane' }), point, bound), 'main')
check('3D: 写される式は写像の行に付いていく', [in3d(row(44), undefined, [], 'pane'), in3d(row(44, { usedParams: ['p'] }), point, bound, 'main')], ['pane', 'main'])
// 小窓の枠を見せるか: 点の行が無い 3D では、小窓に出せると分かった行が 1 つ届くまで隠しておく（出せない種類を選んだとき、枠が一瞬出て消えないように）
check('枠: 3D で種類が分かるまで隠す', [paneReady([row(45, { latex: 'y=x', place: 'pane' })], v3), paneReady([row(45, { ...seen('y = f(x)') })], v3), paneReady([row(45, { latex: 'y=x^2', kind2d: { latex: 'y=x', kind: 'y = f(x)' } })], v3)], [false, true, true])
check('枠: 2D では種類が分かった行だけが小窓なので、いつも見せる', paneReady([area], {}), true)
// 範囲・大きさの欄を持つ行: 書いてある最初の行、無ければ見えている最初の行。行の順を替えても・隠しても、書いた範囲のまま
const pick = (l: PlotItem[]) => paneSettingsRow(l, (it) => noPoint(it) === 'pane')?.id
const ranged = { ...spot, pane: { range: ['0', '1', '0', '1'] as PaneRange } }
check('欄の行: 最初の行', pick([ball, area, spot]), 21)
check('欄の行: 最初の行が隠れていれば次', pick([{ ...area, visible: false }, spot]), 22)
check('欄の行: 範囲を書いた行が先', pick([area, ranged]), 22)
check('欄の行: 順を替えても範囲を書いた行', pick([ranged, area]), 22)
check('欄の行: 範囲を書いた行を隠しても、小窓の範囲は変わらない', pick([area, { ...ranged, visible: false }]), 22)
check('欄の行: 見えている行に範囲があればそれが先（隠した前のサンプルの範囲を使わない）', pick([{ ...ranged, visible: false }, { ...area, pane: { size: 'm' as const } }]), 21)
check('欄の行: 別のフォルダの隠した行の範囲は使わない', pick([{ ...ranged, visible: false, folder: 1 }, { ...area, folder: 2 }]), 21)
check('欄の行: 大きさだけでも', pick([area, { ...spot, pane: { size: 'm' as const } }]), 22)
check('欄の行: 小窓の行を消した・全部隠したら無い（小窓を閉じる）', [pick([ball]), pick([{ ...area, visible: false }, { ...ranged, visible: false }]), pick([])], [undefined, undefined, undefined])
// 値の札: 小窓の行が使うスライダー（2 つまで。3 つ以上は札に収まらないので出さない）
check('札の文字: 使うスライダー', paneLabelNames([area, spot], ['a', 's']), ['s'])
check('札の文字: スライダーでない文字（媒介変数など）は出さない', paneLabelNames([row(30, { usedParams: ['s'], params: ['t'] })], ['s']), ['s'])
check('札の文字: 2 つはスライダーの順', paneLabelNames([row(30, { usedParams: ['b'] }), row(31, { usedParams: ['a', 'b'] })], ['a', 'b']), ['a', 'b'])
check('札の文字: 3 つ以上・0 は出さない', [paneLabelNames([row(30, { usedParams: ['a', 'b', 'c'] })], ['a', 'b', 'c']), paneLabelNames([area], ['a'])], [[], []])

// ---- 位置（右下に積む・収まらなければ左下）----
const M = PANE_MARGIN
check('何も無ければ右下', paneBox('s', false, 0, 800), { w: 240, h: 180, right: M, bottom: M })
// SL7 の隅の図（200 px）の上
check('SL7 の隅の図の上', paneBox('s', false, 200 + M, 800), { w: 240, h: 180, right: M, bottom: M + 200 + M })
// SL7 の隅の図と F4 の小窓（180 px）の上
check('SL7 と F4 の上', paneBox('s', false, 200 + M + 180 + M, 800), { w: 240, h: 180, right: M, bottom: M + 200 + M + 180 + M })
check('F4 の小窓だけの上', paneBox('s', false, 180 + M, 800), { w: 240, h: 180, right: M, bottom: M + 180 + M })
// 図の高さが足りなければ左下（ちょうど収まるときは右下）
check('ちょうど収まる', paneBox('s', false, 200 + M, M + 200 + M + 180 + M), { w: 240, h: 180, right: M, bottom: M + 200 + M })
check('収まらなければ左下', paneBox('s', false, 200 + M, M + 200 + M + 180 + M - 1), { w: 240, h: 180, left: M, bottom: M })
check('狭い画面はどれも 160 × 120', paneBox('l', true, 0, 400), { w: 160, h: 120, right: M, bottom: M })
check('大きさ: 中', paneBox('m', false, 0, 800), { w: 360, h: 270, right: M, bottom: M })
check('大きさ: 大', paneBox('l', false, 0, 800), { w: 480, h: 360, right: M, bottom: M })

// ---- 矢印の本数・細かさ・値の札 ----
check('矢印: 本体と同じ画素の間隔（18 × 360 / 1000 = 6.5）', paneArrowCount(undefined, 360, 1000), 6)
check('矢印: 下限 6', paneArrowCount(0, 240, 1000), 6)
check('矢印: 大きい小窓', paneArrowCount(undefined, 480, 800), 11)
check('矢印: ⚙ の本数に従う', paneArrowCount(12, 240, 1000), 12)
check('細かさ 1/2', paneResolution(120, 16), 60)
check('細かさ 1/2 でも下限', paneResolution(20, 16), 16)
check('値の札: 2 つ', paneLabel(['p', 'q'], { p: { re: 1.2, im: 0 }, q: { re: -0.5, im: 0 } }), '(p, q) = (1.20, −0.50)')
check('値の札: 1 つ', paneLabel(['r'], { r: { re: 3.2, im: 0 } }), 'r = 3.20')
check('値の札: −0 を出さない', paneLabel(['r'], { r: { re: -0.001, im: 0 } }), 'r = 0.00')
check('値の札: 見せ方', paneLabel(['j1'], { j1: { re: 0.2, im: 0 } }, (n) => n.replace('1', '₁')), 'j₁ = 0.20')

// ---- 保存（PP3。savedPane・savedPlace）----
const r01: PaneRange = ['0', '1', '0', '1']
check('保存: 入れた・範囲・中', savedPane({ on: true, range: r01, size: 'm' }), { on: true, range: r01, size: 'm' })
check('保存: 大', savedPane({ on: true, size: 'l' }), { on: true, size: 'l' })
check('保存: 切は残さない', savedPane({ on: false, range: r01, size: 'm' }), undefined)
check('保存: on が無ければ残さない', savedPane({ range: r01 }), undefined)
check('保存: on が真でない値（"true"）は残さない', savedPane({ on: 'true' }), undefined)
check('保存: 無い・壊れた', [savedPane(undefined), savedPane(null), savedPane('x'), savedPane([1])], [undefined, undefined, undefined, undefined])
check('保存: 範囲の一部が空なら範囲は残さない', savedPane({ on: true, range: ['0', '1', '', '1'] }), { on: true })
check('保存: 空白だけの欄も空', savedPane({ on: true, range: ['0', '1', ' ', '1'] }), { on: true })
check('保存: 範囲が 4 つでない', savedPane({ on: true, range: ['0', '1', '0'] }), { on: true })
check('保存: 範囲に文字列でない値', savedPane({ on: true, range: [0, 1, 0, 1] }), { on: true })
check('保存: 読めない式は残さない', savedPane({ on: true, range: ['0', '1', '\\frac{', '1'] }, (r) => !r.some((s) => s.includes('\\frac{'))), { on: true })
check('保存: 読める式は残す', savedPane({ on: true, range: ['-\\pi', '\\pi', '0', '1'] }, () => true), { on: true, range: ['-\\pi', '\\pi', '0', '1'] })
check('保存: 小（既定）は残さない', savedPane({ on: true, size: 's' }), { on: true })
check('保存: 知らない大きさは残さない', savedPane({ on: true, size: 'xl' }), { on: true })
check('保存: 余計な欄（追従・動かした範囲）は落とす', savedPane({ on: true, follow: true, view: [0, 1, 0, 1] }), { on: true })
check('保存: 元の配列を共有しない', savedPane({ on: true, range: r01 })?.range !== r01, true)
// 小窓を選んだ行（文書 25 の FV14a）は、on が無くても範囲・大きさを残す。点の ⚙ を切ったことも、小窓を選んだ行があれば残す（呼ぶ側が keep を渡す）
check('保存: 小窓を選んだ行の範囲と大きさ', savedPane({ range: r01, size: 'm' }, undefined, true), { range: r01, size: 'm' })
check('保存: 小窓を選んだ行で、何も書いていなければ残さない', [savedPane({}, undefined, true), savedPane({ size: 's' }, undefined, true), savedPane({ range: ['', '', '', ''] }, undefined, true)], [undefined, undefined, undefined])
check('保存: 点の ⚙ を切った', savedPane({ on: false, size: 'l' }, undefined, true), { on: false, size: 'l' })
check('保存: 壊れた on は落とす', savedPane({ on: 'yes', size: 'huge' }, undefined, true), undefined)
check('保存: 入れた点は keep によらず同じ', savedPane({ on: true, range: r01, size: 'm' }, undefined, true), { on: true, range: r01, size: 'm' })
check('出す場所', [savedPlace('pane'), savedPlace('main'), savedPlace('auto'), savedPlace(undefined), savedPlace(1)], ['pane', 'main', undefined, undefined, undefined])
check('欄が全部ある', [paneRangeFilled(r01), paneRangeFilled(['0', '1', '0', '']), paneRangeFilled(undefined)], [true, false, false])
check('範囲: 読めた', paneRangeOf([0, 1, -2, 2], ['x', 'y']), { range: [0, 1, -2, 2] })
check('範囲: 横の最小 ≥ 最大', paneRangeOf([1, 1, 0, 1], ['x', 'y']), { error: '小窓の表示範囲: x の最小を最大より小さくしてください' })
check('範囲: 縦の最小 > 最大', paneRangeOf([0, 1, 2, 1], ['x', 'y']), { error: '小窓の表示範囲: y の最小を最大より小さくしてください' })
check('範囲: 有限でない', paneRangeOf([0, Infinity, 0, 1], ['x', 'y']), { error: '小窓の表示範囲: 値が有限ではありません' })

// ---- 平面の軸の名前（PP3。D12）----
const lin = (params: string[], jacobian: number[]): Handle => ({ kind: 'free', params, at: [0, 0, 0], jacobian, values: params.map(() => 0) })
check('軸の名前: (p,q)', planeAxisNames(lin(['p', 'q'], [1, 0, 0, 1, 0, 0])), ['p', 'q'])
check('軸の名前: (q,p)（文字の順と軸の順が違う）', planeAxisNames(lin(['p', 'q'], [0, 1, 1, 0, 0, 0])), ['q', 'p'])
check('軸の名前: (r,0) は横だけ', planeAxisNames(lin(['r'], [1, 0, 0])), ['r', null])
check('軸の名前: (0,r) は縦だけ', planeAxisNames(lin(['r'], [0, 1, 0])), [null, 'r'])
check('軸の名前: (a+b,a-b) は両方 null', planeAxisNames(lin(['a', 'b'], [1, 1, 1, -1, 0, 0])), [null, null])
check('軸の名前: (2p,q) の横は null', planeAxisNames(lin(['p', 'q'], [2, 0, 0, 1, 0, 0])), [null, 'q'])
check('軸の名前: (p+q,q) は両方 null（q の列が (1, 1, 0)。横は p だけで決まらない）', planeAxisNames(lin(['p', 'q'], [1, 1, 0, 1, 0, 0])), [null, null])
check('軸の名前: (r,r) は両方 null', planeAxisNames(lin(['r'], [1, 1, 0])), [null, null])
// along: 計算エンジンは文字 1 つの点 (r,0) を along（曲線 [値, x, y, z, …]）で返す
const alongCurve = (param: string, f: (v: number) => [number, number, number]): Handle => ({
  kind: 'along',
  param,
  at: [0, 0, 0],
  curve: Float64Array.from([-2, -1, NaN, 0, 1.5, 3].flatMap((v) => (Number.isNaN(v) ? [NaN, NaN, NaN, NaN] : [v, ...f(v)]))),
})
check('軸の名前: along (r,0) は横だけ', planeAxisNames(alongCurve('r', (v) => [v, 0, 0])), ['r', null])
check('軸の名前: along (0,r) は縦だけ', planeAxisNames(alongCurve('r', (v) => [0, v, 0])), [null, 'r'])
check('軸の名前: along (r,1) も横だけ', planeAxisNames(alongCurve('r', (v) => [v, 1, 0])), ['r', null])
check('軸の名前: along (a,a^2/4) は null', planeAxisNames(alongCurve('a', (v) => [v, (v * v) / 4, 0])), [null, null])
check('軸の名前: along (2r,0) は null', planeAxisNames(alongCurve('r', (v) => [2 * v, 0, 0])), [null, null])
check('軸の名前: along (r,r) は null', planeAxisNames(alongCurve('r', (v) => [v, v, 0])), [null, null])
check('軸の名前: 標本の無い along は null', planeAxisNames(along('r')), [null, null])
check('軸の名前: fixed・無しは null', [planeAxisNames(fixed(['p', 'q'])), planeAxisNames(undefined)], [[null, null], [null, null]])
check('軸の名前: 形の合わないヤコビ行列は null', planeAxisNames(lin(['p', 'q'], [1, 0, 0])), [null, null])

// ---- 平面を押したときの点の操作（PP2）: 指は押した所に固定、マウスは追従 ⇄ 固定（追従中はどこを押しても固定）----
check('押す: 指・固定・何も無い所', panePressAction(false, true, false), 'fix')
check('押す: 指・固定・曲線の上', panePressAction(false, true, true), 'fix')
check('押す: 指・追従中', panePressAction(true, true, false), 'fix')
check('押す: マウス・追従中・何も無い所', panePressAction(true, false, false), 'fix')
check('押す: マウス・追従中・曲線の上', panePressAction(true, false, true), 'fix')
check('押す: マウス・固定・何も無い所', panePressAction(false, false, false), 'follow')
check('押す: マウス・固定・曲線の上', panePressAction(false, false, true), null)
// #279: 当たったかは曲線・点・注目する点だけ。平面を覆う脱出時間の図・2D の面（値の塗り分け・不等式の領域）は何も無い所と同じ
check('当たり: 何も無い', pressHit(null, false), false)
check('当たり: 曲線', pressHit({}, false), true)
check('当たり: 注目する点', pressHit({ poi: 3 }, false), true)
check('当たり: 面の上の注目する点', pressHit({ poi: 3 }, true), true)
check('当たり: 脱出時間の図', pressHit({ fractal: true }, false), false)
check('当たり: 2D の面', pressHit({}, true), false)
check('例 D: 脱出時間の図の上を押すと追従', panePressAction(false, false, pressHit({ fractal: true }, false)), 'follow')

// ---- 小窓の縦の軸の名前（文書 18 の区切りの決めごと 12）: 値の札（上 2 px・高さ 18 px）・狭い画面の「追従」の札（上 22 px・高さ 18 px）の下 ----
check('軸の名前の上端: 広い画面は値の札の下', paneNameTop(false) >= 2 + 18, true)
check('軸の名前の上端: 狭い画面は「追従」の札の下', paneNameTop(true) >= 22 + 18, true)

if (failed > 0) throw new Error(`paramPane: ${failed} 個が違う`)
console.log('paramPane: 全部通った')
