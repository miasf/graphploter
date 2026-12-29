// setText.ts のテスト（文書 11 の PT0・PT1）。実行: npm test
import { accumulationText, ACCUMULATION_NOTE, componentsText, isSetRow, probeText, setText, SET_TEXT_NOTE } from './setText.ts'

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
check('閉集合', setText([2, 6.2832, 6.2832, 0, 0, 0, 0, 0], paint), ['閉集合（境界をすべて含む）', `境界の長さ 6.283（うち集合に入る分 6.283）${N}`])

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

// ---- PT1: 点を調べる（MeshResult.set_probe の並び: [x, y, z, ε, 距離の種類, 位置, 距離, 入るか, 次元, 近似か]）
const probe = (x: number, y: number, eps: number, metric: number, place: number, dist: number, member: number, dims = 2, approx = 0, z = 0) => [
  x, y, z, eps, metric, place, dist, member, dims, approx,
]
// 内点: ε が距離以下なら球がまるごと V の中、大きければ V でない点も含む
check('内点・ε が小さい', probeText(probe(0.5, 0.5, 0.2, 2, 0, 0.29289, 1)), [
  'p = (0.5, 0.5) は内点（集合に入る）。境界までの距離 0.2929（ε ≤ 0.2929 なら B(p, ε) ⊂ V）',
  '今の ε = 0.2: B(p, ε) ⊂ V',
])
check('内点・ε が大きい', probeText(probe(0.5, 0.5, 0.5, 2, 0, 0.29289, 1))[1], '今の ε = 0.5: B(p, ε) は V でない点も含む（ε が境界までの距離より大きい）')
check('内点・d∞', probeText(probe(0.5, 0.5, 0.1, 0, 0, 0.20711, 1)), [
  'p = (0.5, 0.5) は内点（集合に入る）。境界までの距離（d∞） 0.2071（ε ≤ 0.2071 なら B(p, ε) ⊂ V）',
  '今の ε = 0.1（d∞）: B(p, ε) ⊂ V',
])
check('内点・境界が無い', probeText(probe(1, 0, 0.5, 2, 0, Infinity, 1)), ['p = (1, 0) は内点（集合に入る）。表示範囲の中に境界は無い', '今の ε = 0.5: B(p, ε) ⊂ V'])
// 境界点: 入る・入らない
check('境界点・入る', probeText(probe(1, 0, 0.5, 2, 1, 0, 1)), [
  'p = (1, 0) は境界点（集合に入る）。どんなに小さい ε でも、B(p, ε) は V の点と V でない点を含む',
  '今の ε = 0.5: B(p, ε) は V の点と V でない点を含む',
])
check('境界点・入らない', probeText(probe(0, 0, 0.01, 1, 1, 0, 0))[0], 'p = (0, 0) は境界点（集合に入らない）。どんなに小さい ε でも、B(p, ε) は V の点と V でない点を含む')
// 外点
check('外点・交わらない', probeText(probe(2, 0, 0.5, 2, 2, 1, 0)), [
  'p = (2, 0) は外点（集合に入らない）。境界までの距離 1（ε ≤ 1 なら B(p, ε) は V と交わらない）',
  '今の ε = 0.5: B(p, ε) は V と交わらない',
])
check('外点・ε が大きい', probeText(probe(2, 0, 1.5, 2, 2, 1, 0))[1], '今の ε = 1.5: B(p, ε) は V の点も含む（ε が境界までの距離より大きい）')
// 3D（面のメッシュの頂点までの距離は近似）
check('3D の内点', probeText(probe(0, 0, 0.5, 2, 0, 0.99812, 1, 3, 1))[0], 'p = (0, 0, 0) は内点（集合に入る）。境界までの距離 約 0.9981（境界の面のメッシュの頂点まで。近似）（ε ≤ 0.9981 なら B(p, ε) ⊂ V）')
check('結果なし', probeText(undefined), [])
check('短い並び', probeText([1, 2, 3]), [])
// setText に足す: 判定の文の後ろに点の文、注は最後に 1 回。3D（set_info なし）は点の文だけ
check('setText と点の文', setText([2, 6.2832, 6.2832, 0, 0, 0, 0, 0], { paint: false, isSetRow: true, probe: probe(2, 0, 0.5, 2, 2, 1, 0) }), [
  '閉集合（境界をすべて含む）',
  'p = (2, 0) は外点（集合に入らない）。境界までの距離 1（ε ≤ 1 なら B(p, ε) は V と交わらない）',
  `今の ε = 0.5: B(p, ε) は V と交わらない${N}`,
])
check('ふつうの不等式の行でも点の文は出す', setText(ring, { paint: false, isSetRow: false, probe: probe(1, 0, 0.5, 2, 1, 0, 1) }).length, 2)
check('3D は点の文だけ', setText(undefined, { paint: false, isSetRow: false, probe: probe(0, 0, 0.5, 2, 1, 0, 0, 3, 1) }), [
  'p = (0, 0, 0) は境界点（集合に入らない）。どんなに小さい ε でも、B(p, ε) は V の点と V でない点を含む',
  `今の ε = 0.5: B(p, ε) は V の点と V でない点を含む${N}`,
])

// ---- 連結成分（PT2）: [成分, 穴, 端で切れた成分, 小さすぎる部分, 横の升, 縦の升]
check('円板', componentsText([1, 0, 0, 0, 512, 512]), ['連結成分 1 個・穴 0 個（升 512 × 512 で数えた近似）'])
check('円環', componentsText([1, 1, 0, 0, 512, 512]), ['連結成分 1 個・穴 1 個（升 512 × 512 で数えた近似）'])
check('端で切れた成分', componentsText([2, 0, 2, 0, 512, 512]), [
  '連結成分 2 個・穴 0 個（升 512 × 512 で数えた近似）',
  '表示範囲の端で切れている成分 2 個（表示範囲の外でつながっているかもしれません）',
])
check('小さすぎる部分・動かしている間', componentsText([1, 0, 0, 3, 128, 128]), [
  '連結成分 1 個・穴 0 個（升 128 × 128 で数えた近似）',
  '小さすぎて数えていない部分 3 個（升 4 個以下。薄い灰色）',
])
check('9 個以上', componentsText([9, 0, 0, 0, 512, 512])[1], '9 個目からの成分は、同じ薄い灰色で塗っています')
check('結果なし', componentsText(undefined), [])
check('短い並び', componentsText([1, 0]), [])
// setText に足す: 判定の文 → 成分の文 → 点の文の順、注は最後に 1 回。ふつうの不等式の行でも成分の文は出す
check('setText と成分の文', setText([2, 6.2832, 6.2832, 0, 0, 0, 0, 0], { paint: false, isSetRow: true, components: [2, 0, 0, 0, 512, 512] }), [
  '閉集合（境界をすべて含む）',
  `連結成分 2 個・穴 0 個（升 512 × 512 で数えた近似）${N}`,
])
check('成分と点の文', setText(ring, { paint: false, isSetRow: false, components: [1, 1, 0, 0, 512, 512], probe: probe(1, 0, 0.5, 2, 1, 0, 1) }).length, 3)

// ---- 集積点・孤立点と、曲線の閉包（PT3）
const A = ACCUMULATION_NOTE
// {(1/n, 0)}: 集積点 (0, 0) は集合に入らない
check('1/n', accumulationText([1, 1, 2000, 0, 2, 1, 0, 0, 0, 0]), [
  '描いた項 2000 個',
  '集積点: (0, 0)（集合に入らない → 閉集合でない）',
  `孤立点: すべての項${A}`,
])
check('1/n の閉包', accumulationText([2, 1, 2000, 0, 2, 1, 0, 0, 0, 0]), [`閉包 = 項 2000 個 ＋ 集積点 (0, 0)（塗った丸）${A}`])
check('(−1)^n (1 + 1/n)', accumulationText([1, 1, 2000, 0, 2, 2, 1, 0, 0, 0, -1, 0, 0, 0])[1], '集積点: (1, 0)、(-1, 0)（どれも集合に入らない → 閉集合でない）')
check('集積点が集合に入る', accumulationText([1, 1, 2000, 0, 2, 1, 0, 0, 0, 1]).slice(1), ['集積点: (0, 0)（集合に入る → 閉集合）', `孤立点: 集積点以外のすべての項${A}`])
check('遠くへ', accumulationText([1, 2, 2000, 0, 2, 0]), ['描いた項 2000 個', '集積点はありません（項は限りなく遠くへ行きます）', `孤立点: すべての項（閉集合）${A}`])
check('求められない', accumulationText([1, 4, 2000, 0, 2, 0]), ['描いた項 2000 個', `集積点・孤立点を求められません（番号を増やしても、項の範囲が狭まりません）${A}`])
check('一部だけ', accumulationText([1, 5, 2000, 0, 2, 1, 0, 0, 0, 0])[1], `集積点: (0, 0)（集合に入らない → 閉集合でない）。ほかにもあるかは求められません${A}`)
check('有限集合', accumulationText([1, 0, 50, 0, 2, 0]), ['有限集合なので、集積点は無く、すべての点が孤立点（閉集合）'])
check('打ち切った有限集合', accumulationText([1, 0, 2000, 1, 2, 0])[0].includes('項の数'), true)
check('繰り返す', accumulationText([1, 3, 2000, 0, 2, 0])[1], '項は有限個の点を繰り返すので、集積点はありません')
check('閉包で集積点なし', accumulationText([2, 2, 2000, 0, 2, 0]), [`集積点は無いので、閉包は集合そのもの（項 2000 個）${A}`])
// 曲線の閉包
const nan = NaN
check('sin(1/x) の閉包', accumulationText([3, 0, 0, 0, 2, 1, 2, 0, -1, 0, 0, 1, 0]), [
  '閉包は、曲線に線分 {0} × [−1, 1] を足したもの',
  `足した集合は連結だが、曲線の上を通って線分へは行けない（弧状連結でない）${A}`,
])
check('x sin(1/x) の閉包', accumulationText([3, 0, 0, 0, 2, 1, 1, 0, 0, 0, nan, nan, nan]), [`閉包は、曲線に端の点 (0, 0) を足したもの（塗った丸）${A}`])
check('sin(1/x)/x の閉包', accumulationText([3, 0, 0, 0, 2, 1, 3, nan, nan, nan, nan, nan, nan]), [`閉包に加わる部分を求められません（開いた端で、曲線が 1 点にも線分にも縮みません）${A}`])
check('閉じた曲線', accumulationText([3, 0, 0, 0, 2, 0]), [`曲線の端はすべて集合に入るので、閉包は曲線そのもの${A}`])
check('斜めの線分', accumulationText([3, 0, 0, 0, 2, 1, 2, 0, 0, 0, 1, 1, 0])[0], '閉包は、曲線に線分 (0, 0)–(1, 1) を足したもの')
check('結果なし（集積点）', accumulationText(undefined), [])

if (failures > 0) throw new Error(`${failures} 件失敗`)
