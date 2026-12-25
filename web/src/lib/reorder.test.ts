// reorder.ts のテスト（#271）。実行: npm test
import { dropPosition, folderSpan, orderOf, placeBlock, placeItem, restoreOrder, sameOrder, stepFolder, stepItem, type DropRow } from './reorder.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

type It = { id: string; folder?: number }
/** 'a b 1:c 1:d 1:e f' のような書き方から並びを作る（n: はフォルダ n の中） */
function make(s: string): It[] {
  return s.split(' ').map((w) => {
    const m = /^(\d+):(\w+)$/.exec(w)
    return m ? { id: m[2], folder: Number(m[1]) } : { id: w }
  })
}
const show = (list: readonly It[] | null) => (list ? list.map((it) => (it.folder ? `${it.folder}:${it.id}` : it.id)).join(' ') : null)
const by = (list: It[], id: string) => list.find((it) => it.id === id)!

/** フォルダ fid を、残りの位置 p へドラッグした並び */
function dragFolder(s: string, fid: number, p: number): string | null {
  const list = make(s)
  const [a, b] = folderSpan(list, fid)!
  return show(placeBlock([...list.slice(0, a), ...list.slice(b)], list.slice(a, b), p))
}
/** 式 id を、残りの位置 p へドラッグした並び */
function dragItem(s: string, id: string, p: number): string | null {
  const list = make(s)
  const item = by(list, id)
  const r = placeItem(
    list.filter((it) => it !== item),
    item,
    p,
    item.folder,
  )
  item.folder = r.folder
  return show(r.list)
}

// フォルダごと動かす（式 3 本。中の順番と所属が保たれる）
const base = 'a 1:c 1:d 1:e b 2:f 2:g h'
check('フォルダを先頭へ', dragFolder(base, 1, 0), '1:c 1:d 1:e a b 2:f 2:g h')
check('フォルダを外の式の間へ', dragFolder(base, 1, 2), 'a b 1:c 1:d 1:e 2:f 2:g h')
check('フォルダを別のフォルダの後ろへ', dragFolder(base, 1, 4), 'a b 2:f 2:g 1:c 1:d 1:e h')
check('フォルダを最後へ', dragFolder(base, 1, 5), 'a b 2:f 2:g h 1:c 1:d 1:e')
check('別のフォルダの中に落とすと近い端へ（前）', dragFolder('a 2:f 2:g 2:h 2:i 1:c 1:d', 1, 2), 'a 1:c 1:d 2:f 2:g 2:h 2:i')
check('別のフォルダの中に落とすと近い端へ（後ろ）', dragFolder('a 2:f 2:g 2:h 2:i 1:c 1:d', 1, 4), 'a 2:f 2:g 2:h 2:i 1:c 1:d')
check('元の位置', dragFolder(base, 1, 1), base)

// 式のドラッグ（今までの決まり: 同じフォルダの式の間に入るとフォルダに入る）
check('式をフォルダの式の間へ', dragItem(base, 'h', 2), 'a 1:c 1:h 1:d 1:e b 2:f 2:g')
check('フォルダの式を外へ', dragItem(base, 'd', 6), 'a 1:c 1:e b 2:f 2:g d h')
check('フォルダの端の隣は元のフォルダのまま', dragItem(base, 'c', 3), 'a 1:d 1:e 1:c b 2:f 2:g h')
check('元の位置へ戻すと元どおり', dragItem(base, 'c', 1), base)
check('2 つのフォルダの間はどちらにも入らない', dragItem(base, 'a', 4), '1:c 1:d 1:e b a 2:f 2:g h')

// ドラッグの位置: 上端・下端が、ほかの行の真ん中を越えたら入れ替わる
const rows: DropRow[] = [
  { top: 0, bottom: 40, before: 0, after: 1 },
  { top: 40, bottom: 80, before: 1, after: 2 },
  // ここに動かすもの（80〜200。高さ 120 のフォルダ）
  { top: 200, bottom: 240, before: 2, after: 3 },
]
check('動かさない', dropPosition(rows, 80, 200, 80, 3), 2)
check('上へ: 上端が上の行の真ん中を越えない', dropPosition(rows, 61, 181, 80, 3), 2)
check('上へ: 上端が上の行の真ん中を越えた', dropPosition(rows, 59, 179, 80, 3), 1)
check('上へ: 一番上', dropPosition(rows, -30, 90, 80, 3), 0)
check('下へ: 下端が下の行の真ん中を越えない', dropPosition(rows, 99, 219, 80, 3), 2)
check('下へ: 下端が下の行の真ん中を越えた', dropPosition(rows, 101, 221, 80, 3), 3)

// キーボード（Alt+↑↓）・メニューの「上へ」「下へ」
const open = () => false
const step = (s: string, id: string, dir: -1 | 1, collapsed = open) => {
  const list = make(s)
  return show(stepItem(list, by(list, id), dir, collapsed))
}
check('式を上へ', step('a b c', 'b', -1), 'b a c')
check('一番上の式は動かない', step('a b c', 'a', -1), null)
check('一番下の式は動かない', step('a b c', 'c', 1), null)
check('フォルダの中で上へ', step('a 1:c 1:d', 'd', -1), 'a 1:d 1:c')
check('フォルダの一番上からは外へ出る', step('a 1:c 1:d', 'c', -1), 'a c 1:d')
check('フォルダの一番下からは外へ出る', step('1:c 1:d a', 'd', 1), '1:c d a')
check('開いたフォルダの下端に入る', step('1:c 1:d a', 'a', -1), '1:c 1:d 1:a')
check('開いたフォルダの上端に入る', step('a 1:c 1:d', 'a', 1), '1:a 1:c 1:d')
check('折りたたんだフォルダは飛び越える（上）', step('1:c 1:d a', 'a', -1, () => true), 'a 1:c 1:d')
check('折りたたんだフォルダは飛び越える（下）', step('a 1:c 1:d b', 'a', 1, () => true), '1:c 1:d a b')
check('フォルダを上へ（外の式）', show(stepFolder(make('a b 1:c 1:d'), 1, -1)), 'a 1:c 1:d b')
check('フォルダを下へ（別のフォルダを飛び越える）', show(stepFolder(make('1:c 1:d 2:e 2:f a'), 1, 1)), '2:e 2:f 1:c 1:d a')
check('フォルダを上へ（別のフォルダを飛び越える）', show(stepFolder(make('a 2:e 2:f 1:c 1:d'), 1, -1)), 'a 1:c 1:d 2:e 2:f')
check('一番上のフォルダは上へ動かない', show(stepFolder(make('1:c a'), 1, -1)), null)
check('一番下のフォルダは下へ動かない', show(stepFolder(make('a 1:c'), 1, 1)), null)
// 上へ・下へを往復すると元に戻る（外の式とフォルダ）
{
  const list = make('a 1:c 1:d b')
  const up = stepFolder(list, 1, 1)!
  check('フォルダの往復', show(stepFolder(up, 1, -1)), 'a 1:c 1:d b')
}

// 「移動を戻す」: 番号で覚えた並びへ戻す
{
  const row = (id: number, folder?: number) => ({ id, folder })
  const text = (l: readonly { id: number; folder?: number }[]) => l.map((r) => (r.folder ? `${r.folder}:${r.id}` : `${r.id}`)).join(' ')
  const list = [row(1), row(2, 7), row(3, 7), row(4)]
  const before = orderOf(list)
  const moved = stepFolder(list, 7, 1)!
  check('動かした', text(moved), '1 4 7:2 7:3')
  check('並びが変わった', sameOrder(before, orderOf(moved)), false)
  check('戻す', text(restoreOrder(moved, before, () => true)), '1 7:2 7:3 4')
  // フォルダから出した式は、フォルダへ戻る
  const out = stepItem([row(1), row(2, 7), row(3, 7), row(4)], row(9), 1, () => false)
  check('無い式は動かない', out, null)
  const l2 = [row(1), row(2, 7), row(3, 7), row(4)]
  const b2 = orderOf(l2)
  const m2 = stepItem(l2, l2[2], 1, () => false)!
  check('フォルダから出た', text(m2), '1 7:2 3 4')
  check('フォルダだけの違いも、違う並び', sameOrder(b2, orderOf(m2)), false)
  check('フォルダへ戻る', text(restoreOrder(m2, b2, () => true)), '1 7:2 7:3 4')
  check('消えたフォルダへは戻さない', text(restoreOrder(m2, b2, () => false)), '1 2 3 4')
  // 覚えた後で消した式は飛ばし、足した式は隣に残す
  check('消した式・足した式', text(restoreOrder([row(8), row(4), row(9), row(1)], b2, () => true)), '8 1 4 9')
  check('同じ並び', sameOrder(b2, b2), true)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('reorder.ts: すべて成功')
