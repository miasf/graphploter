// パラメータの平面と小窓（文書 18 の PP1。paramPane.ts）: 出す場所・小窓を出す点・束ねた文字・位置・矢印の本数のテスト。実行: npm test
import { boundNames, paneArrowCount, paneBox, paneHost, paneKind, paneLabel, paneResolution, placeOf, placeWhy, PANE_MARGIN } from './paramPane.ts'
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
for (const k of ['y = f(x)', 'x = f(y)', 'r = f(θ)', '媒介変数表示の曲線', '陰関数の曲線', '不等式の領域（2D）', '数列の階段図（50 回の反復）', '数列の点', '数列の軌道（複素平面）', '分岐図（6409 点）', 'ベクトル場 · 360 本の矢印', '常微分方程式の解曲線'])
  check(`出せる種類: ${k}`, paneKind(k), true)
// PP4: 流れの絵の画像の層（LIC・FTLE・吸引域）・脱出時間の図・z = f(x, y) の値の塗り分け
for (const k of [
  'LIC（筋の長さ 20）とベクトル場 · 原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1）',
  'LIC（筋の長さ 20）とベクトル場 · 60 本の矢印',
  'FTLE（近似。格子の幅で差分。T = 10・前向き 最大 0.406）と常微分方程式の解曲線',
  '吸引域（2 つの行き先: (−1, 0)・(1, 0) の近く。T = 50）と常微分方程式の解曲線',
  '脱出時間（u の漸化式・300 回まで・次数 2）',
  '脱出時間（u の漸化式・30 回まで・次数なし）（GPU に移せない関数を使うので、粗い画像で描きます）',
  'z の値で塗り分け',
])
  check(`出せる種類（PP4）: ${k}`, paneKind(k), true)
for (const k of [undefined, '', 'z = f(x, y)', 'z = f(x, y) の切り口（f = 0）', 'w の値で断面を塗り分け（30 枚）', 'F の定義（z = F(x, y)）', 'j の定義（数列の点）', '3 変数の関数', '3 変数の関数の断面の値', '複素平面の点', '等角写像 w = z²（格子 17 + 17 本）',
  // 3 次元の場・3 つの状態の断面の流れの絵（本体の切り口の位置に結び付いている）・確かめていないフラクタル
  'LIC（3 次元の場の断面。筋の長さ 20）とベクトル場', 'FTLE（3 次元の断面。近似。格子の幅で差分。T = 10）と常微分方程式の解曲線', '吸引域（3 次元の断面。2 つの行き先: …）と常微分方程式の解曲線',
  'ニュートン法（f の根・50 回まで）', '反復の写像（g・40 回まで）'])
  check(`出せない種類: ${k}`, paneKind(k), false)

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
check('点の行そのものは本体（文字を使っていても）', placeOf(row(1, { kind: '媒介変数表示の曲線', usedParams: ['p', 'q'], pane: { on: true } }), point, bound), 'main')
check('点の行そのものは小窓を選んでも本体', placeOf(row(1, { kind: '媒介変数表示の曲線', usedParams: ['p', 'q'], place: 'pane' }), point, bound), 'main')
check('パラメータの行は本体', placeOf(row(6, { kind: 'パラメータ', usedParams: ['p'], param: { name: 'c', re: 1, im: 0 }, place: 'pane' }), point, bound), 'main')
check('定義の行は本体', placeOf(row(7, { kind: 'y = f(x)', usedParams: ['p'], def: 'f', place: 'pane' }), point, bound), 'main')
check('積分の図の行は本体', placeOf(row(8, { kind: 'y = f(x)', usedParams: ['p'], integralOf: 5 }), point, bound), 'main')
check('種類がまだ分からない行は本体', placeOf(row(9, { usedParams: ['p'], place: 'pane' }), point, bound), 'main')
check('媒介変数の名前で使う（params）', placeOf(row(10, { kind: '媒介変数表示の曲線', params: ['q'] }), point, bound), 'pane')
check('流れの絵（LIC）は小窓（PP4）', placeOf(row(11, { kind: 'LIC（筋の長さ 20）とベクトル場', usedParams: ['p'], field: { draw: 'lic' } }), point, bound), 'pane')
check('吸引域は小窓（PP4）', placeOf(row(12, { kind: '吸引域（2 つの行き先: …。T = 50）と常微分方程式の解曲線', usedParams: ['p'], basin: {} as PlotItem['basin'] }), point, bound), 'pane')
check('3 次元の断面の LIC は本体', placeOf(row(13, { kind: 'LIC（3 次元の場の断面。筋の長さ 20）とベクトル場', usedParams: ['p'], field: { draw: 'lic' } }), point, bound), 'main')
check('脱出時間の図は小窓（PP4。定義の行を通して文字を使う）', placeOf(row(14, { kind: '脱出時間（u の漸化式・300 回まで・次数 2）', usedParams: ['p', 'q'] }), point, bound), 'pane')
check('脱出時間の図でも文字を使わなければ本体', placeOf(row(15, { kind: '脱出時間（z の漸化式・300 回まで・次数 2）', usedParams: [] }), point, bound), 'main')
// 理由の 1 行
check('理由: 使うため', placeWhy(row(5, { kind: kindOk, usedParams: ['q', 'c'] }), point, bound).why, '今は小窓（q を使うため）')
check('理由: 使わないため', placeWhy(row(5, { kind: kindOk, usedParams: ['c'] }), point, bound).why, '今は本体（p, q を使わないため）')
check('理由: 選んだ', placeWhy(row(5, { kind: kindOk, place: 'pane' }), point, bound).why, '今は小窓（出す場所で小窓を選んだため）')
check('理由: 出せない種類', placeWhy(row(5, { kind: kindNo, usedParams: ['p'] }), point, bound).why, 'この種類の行は小窓に出せません')
check('理由: 小窓が無ければ空', placeWhy(row(5, { kind: kindOk, usedParams: ['p'] }), undefined, bound).why, '')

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

if (failed > 0) throw new Error(`paramPane: ${failed} 個が違う`)
console.log('paramPane: 全部通った')
