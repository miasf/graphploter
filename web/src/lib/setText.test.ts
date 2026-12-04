// setText.ts のテスト（文書 11 の PT0）。実行: npm test
import { isSetRow, setText, SET_TEXT_NOTE } from './setText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const paint = { paint: true, isSetRow: false }
const N = SET_TEXT_NOTE

// 1. 開集合: 開いた円板
check('開集合', setText([1, 6.2832, 0, 0, 0, 0, 0, 0], paint), ['開集合（境界を含まない）', `境界の長さ 6.283（うち集合に入る分 0）${N}`])

// 2. 閉集合: 閉じた円板
check('閉集合', setText([2, 6.2832, 6.2832, 0, 0, 0, 0, 0], paint), ['閉集合（境界を全部含む）', `境界の長さ 6.283（うち集合に入る分 6.283）${N}`])

// 3. 開でも閉でもない: 円環 1 < r² ≤ 4
check('どちらでもない', setText([3, 18.85, 12.57, 0, 0, 0, 0, 0], paint), [
  '開でも閉でもない（境界の一部だけ含む: 実線の部分）',
  `境界の長さ 18.85（うち集合に入る分 12.57）${N}`,
])

// 4. 開かつ閉: 全体 y² ≥ 0（表示範囲の端で切れている）・空集合
check('全体', setText([0, 0, 0, 0, 0, 0, 0, 1], paint), ['開かつ閉（境界が無い）', `表示範囲の端で切れています（端は境界に数えていません）${N}`])
check('空集合', setText([0, 0, 0, 0, 0, 0, 0, 0], paint), [`開かつ閉（境界が無い）${N}`])

// 5. 白丸・黒丸・内部の無い線・切れ目・端で切れた
check('角を除いた正方形', setText([3, 4, 4, 0, 0, 1, 0, 0], paint), [
  '開でも閉でもない（境界の一部だけ含む: 実線の部分）',
  '境界の長さ 4（うち集合に入る分 4）',
  `白丸 1 個: 集合に入らない点${N}`,
])
check('2 つの円板の和の黒丸', setText([3, 8.37758, 4.18879, 0, 0, 0, 2, 0], paint).at(-1), `黒丸 2 個: 集合に入る点${N}`)
check('薄い円', setText([2, 6.2832, 6.2832, 6.2832, 0, 0, 0, 0], paint).at(-1), `内部の無い線があります（実線だけで、両側は集合の外）${N}`)
check('x ≠ 0 の切れ目', setText([1, 6, 0, 0, 6, 0, 0, 1], paint), [
  '開集合（境界を含まない）',
  '境界の長さ 6（うち集合に入る分 0）',
  '集合から抜いた線があります（破線だけで、両側は集合の中）',
  `表示範囲の端で切れています（端は境界に数えていません）${N}`,
])

// 6. 塗り分けをしない行: 集合の書き方なら 1 行目だけ、ふつうの不等式の行には出さない
const ring = [3, 18.85, 12.57, 0, 0, 0, 0, 0]
check('集合の書き方の行', setText(ring, { paint: false, isSetRow: true }), [`開でも閉でもない（境界の一部だけ含む: 実線の部分）${N}`])
check('ふつうの不等式の行', setText(ring, { paint: false, isSetRow: false }), [])
check('2D の領域でない行', setText(undefined, paint), [])
check('空の並び', setText([], paint), [])
check('知らない判定', setText([7, 0, 0, 0, 0, 0, 0, 0], paint), [])

// isSetRow: 集合の書き方か
for (const s of [
  '\\left\\{\\left(x,y\\right)\\mid x^2+y^2<1\\right\\}',
  '\\{(x,y)\\mid x^2+y^2\\le1\\}',
  'A\\setminus B',
  'A\\cup B',
  '\\left(x,y\\right)\\in A\\setminus B',
  '\\partial A',
  '\\overline{A}',
  'A^{\\circ}',
  '\\operatorname{int}A',
  '\\operatorname{ext}A',
  'A^c',
  'A',
  'S_1',
]) {
  check(`集合の書き方 ${s}`, isSetRow(s), true)
}
for (const s of ['y<x^2', 'x^2+y^2\\le1', '1<x^2+y^2\\le4', 'x\\ne0', 'x^2+y^2<1\\lor x>0', 'y<\\frac{\\partial}{\\partial x}x^2', 'y\\le\\sin\\left(x\\right)', 'y<\\infty']) {
  check(`集合の書き方でない ${s}`, isSetRow(s), false)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
