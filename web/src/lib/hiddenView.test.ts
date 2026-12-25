// 「断面 w = 0.6」「影」の文（hiddenView.ts）
import { hiddenViewText, type HiddenViewInput } from './hiddenView.ts'

const base: HiddenViewInput = { dims: 4, axes: [0, 1, 2], slice: [0, 0, 0, 0.6], ranged: [], kind: '陰関数', parameters: 0, cut: false, many: false }
let failed = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`✗ ${what}\n  今: ${JSON.stringify(got)}\n  答え: ${JSON.stringify(want)}`)
}
const say = (v: Partial<HiddenViewInput>) => hiddenViewText({ ...base, ...v })

check('陰関数は断面', say({}), '断面 w = 0.6')
check('不等式も断面', say({ kind: '不等式の領域（2 本）', slice: [0, 0, 0, -1.25] }), '断面 w = −1.25')
check('5 次元は 2 つとも', say({ dims: 5, slice: [0, 0, 0, 0.5, -0] }), '断面 w = 0.5, w₂ = 0')
check('軸を入れ替えたら、隠れた座標の名前', say({ axes: [0, 1, 3], slice: [9, 9, 0.25, 9] }), '断面 z = 0.25')
check('媒介変数の図形は影', say({ kind: '媒介変数表示の多変数の図形（4 変数）', parameters: 4 }), '影（w の向きにつぶした形）')
check('⚙ の断面にした媒介変数の図形', say({ kind: '媒介変数表示の多変数の図形（4 変数）', parameters: 4, cut: true }), '断面 w = 0.6')
check('名前を付けた曲線', say({ kind: 'p の定義（曲線 p(t)）', parameters: 1 }), '影（w の向きにつぶした形）')
check('名前を付けた領域', say({ kind: 'A の定義（不等式の領域）' }), '断面 w = 0.6')
check('点の並び', say({ kind: '有限集合（8 個。4 次元の点の影）' }), '影（w の向きにつぶした形）')
check('6 次元の影', say({ dims: 6, kind: '点' }), '影（w・w₂・w₃ の向きにつぶした形）')
check('範囲で重ねる', say({ dims: 5, slice: [0, 0, 0, 0, 0.5], ranged: [3] }), 'w の範囲で重ねた影（w₂ = 0.5 の断面）')
check('何枚も', say({ many: true }), '断面を重ねた図（w を動かした切り口）')
// 書かない行
check('3 次元の表示', say({ dims: 3, slice: [0, 0, 0] }), null)
check('図の無い行', say({ kind: '成り立つ（真）' }), null)
check('行列', say({ kind: '4×4 の行列' }), null)
check('まだ計算していない行', say({ kind: undefined }), null)
if (failed) throw new Error(`${failed} 件が違う`)
console.log('hiddenView: ok')
