// 図が空のときの文（emptyFigure.ts）。実行: npm test -- emptyFigure
import { emptyReason, REGION_EMPTY, surfaceSizeText, withoutEmptyNote } from './emptyFigure.ts'
import { withoutSectionNote } from './hiddenView.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const nothing = { positions: new Float32Array(), indices: new Uint32Array() }
const face = { positions: new Float32Array(9), indices: new Uint32Array([0, 1, 2]) }

for (const [kind, want] of [
  ['陰関数（集合が空です。どの点でも成り立ちません）', '空（成り立つ点が 1 つもありません）'],
  ['不等式の領域（2 本）（表示範囲の外にあります。(10, 0, -1.5) の近く）', '表示範囲の外にあります（(10, 0, -1.5) の近く）'],
  ['陰関数（表示範囲の中にはありません）', '表示範囲の中にはありません'],
  ['不等式の領域（1 点 (0, 0, 0) だけ）', '1 点 (0, 0, 0) だけ'],
  ['陰関数（描ける所が見つかりません。空とは言い切れません）', '描ける所が見つかりません（空とは限りません）'],
] as const) {
  check(kind, surfaceSizeText(kind, nothing), want)
  // 種類の文には残さない（同じことを 2 度書かない）
  check(`${kind} の種類`, withoutEmptyNote(kind), kind.startsWith('陰') ? '陰関数' : kind.startsWith('不等式の領域（2') ? '不等式の領域（2 本）' : '不等式の領域')
}
// 線の行（2D の tanh(9x) = 1）の大きさの欄にも、同じ理由を出す
check('線の空', emptyReason('陰関数の曲線（集合が空です。どの点でも成り立ちません）'), '空（成り立つ点が 1 つもありません）')
check('理由の無い線', emptyReason('陰関数の曲線'), '')
// 理由が分からないときは、空と言わない
check('分からない', surfaceSizeText('z = f(x, y)', nothing), 'この表示範囲では、描ける所が見つかりません（空とは限りません）')
// 箱の端のふただけがある立体は、箱いっぱい（解の無い式には、ふたも無い）
const cap = { positions: new Float32Array(9), normals: new Float32Array(9), indices: new Uint32Array([0, 1, 2]) }
check('箱いっぱい', surfaceSizeText('範囲で重ねた立体', nothing, false, cap), '表示範囲の全体に広がっています（中に境の面は見つかりません）')
check('ふたも無い', surfaceSizeText('範囲で重ねた立体', nothing), 'この表示範囲では、描ける所が見つかりません（空とは限りません）')
// 初めから図の無い行には、何も足さない
for (const kind of ['a の定義', 'y を t で決めた関数（y(t)・y′(t) の形で使います。曲線は、成分を並べた (x(t), y(t)) の行で描けます）', '平面の点どうしの関係（4 次元なので描きません。[a] や上の集合を描くか、4 次元の図形として見るには次元を 4 にしてください）', 'A の定義（値が 2×2 の行列の関数）']) {
  check(kind, surfaceSizeText(kind, nothing), '')
}
check('切り取り', surfaceSizeText('x = f(y, z)（不等式で切り取り） × 2', nothing), '条件を満たす所が、今の表示範囲（と断面の値）に見つかりません（空とは限りません）')
check('不等式', surfaceSizeText('不等式の領域（3 本）', nothing), 'この表示範囲では、描ける所が見つかりません（空とは限りません）')
check('空間の全体', surfaceSizeText('陰関数（恒等式: 定義される所の全体）', nothing), '空間の全体なので、塗りません')
// 断面の様子は「断面 w = 1」の行に続けて出る
for (const kind of ['陰関数（この断面は、表示範囲の中では空です）', '陰関数（この断面は 1 点 (0, 0, 0) だけ）', '陰関数（この断面の点は見つかりません。空とは言い切れません）']) {
  check(kind, surfaceSizeText(kind, nothing), '')
  check(`${kind} の種類`, withoutEmptyNote(withoutSectionNote(kind)), '陰関数')
}
// 媒介変数の図形の断面は、わけが種類の文にある（「空です」の後に「空とは限りません」と続けない）
for (const why of ['w = 3.2 の断面は空です。この図形の w は −1〜3', 'w = 1 の断面は、表示範囲の外です。この図形の w は 0〜2']) {
  check(why, surfaceSizeText(`媒介変数表示の立体 · w の断面（${why}）`, nothing), '')
}
// 線・画素ごとの式を描いていれば、三角形の数を書かない。面があれば今までどおり
check('線だけ', surfaceSizeText('陰関数', { ...nothing, outline: new Float32Array(6) }), '')
check('面', surfaceSizeText('陰関数', face), '1 個の三角形')
check('面のある図の種類', withoutEmptyNote('不等式の領域（2 本）'), '不等式の領域（2 本）')

if (failures > 0) throw new Error(`${failures} 件失敗`)
check('表示範囲の形で切ったら空', surfaceSizeText('陰関数', { ...nothing, positions: new Float32Array(9) }, true), REGION_EMPTY)
check('点の行は数えない', surfaceSizeText('点', { ...nothing, positions: new Float32Array(9) }, true), '')
console.log('OK emptyFigure')
