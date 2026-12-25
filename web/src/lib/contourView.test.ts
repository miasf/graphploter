// 複素積分の図（文書 6 の Z4）のテスト。npm test で実行する
import { complexText, contourAt, contourData, contourDrawing, partialText } from './contourView.ts'

function check(ok: boolean, what: string) {
  if (!ok) throw new Error(what)
}

// 単位円の上の 1/z（計算エンジンの並びを手で作る）: 経路 9 点、途中の値 5 点、特異点 1 つ（0、1 位の極、留数 1、回転数 1）
const n = 9
const path: number[] = []
for (let k = 0; k < n; k++) path.push(Math.cos((2 * Math.PI * k) / (n - 1)), Math.sin((2 * Math.PI * k) / (n - 1)))
const partial: number[] = []
for (let k = 0; k <= 4; k++) {
  const t = (2 * Math.PI * k) / 4
  partial.push(Math.cos(t), Math.sin(t), 0, t)
}
const flat = [1, n, 5, 1, 0, 2 * Math.PI, 1, 0, 2 * Math.PI, ...path, ...partial, 0, 0, 1, 1, 0, 1]
const d = contourData(flat, [0, 0, 1, 0, 1], '2\pi i')
check(d !== undefined, '読める')
check(d!.closed && d!.path.length === n && d!.partial.length === 5 && d!.marks.length === 1, '数')
check(d!.marks[0].order === 1 && d!.marks[0].residue![0] === 1 && d!.marks[0].index === 1, '特異点')
check(d!.theorem![1] === 2 * Math.PI && d!.rows!.length === 1 && d!.rows![0].index === 1 && d!.theoremLatex === '2\pi i', '留数定理')
// 長さが合わない並び・空の並びは読まない
check(contourData(flat.slice(0, -1)) === undefined && contourData([]) === undefined, '形が合わない')
// 表が無い（留数定理の印 0）なら rows も無い
const noTable = [...flat]
noTable[6] = 0
check(contourData(noTable, [0, 0, 1, 0, 1])!.rows === undefined, '表が無い')

// 進み具合: 0 は始点と 0、1 は終点と積分の値、途中は区間の中を直線で補う
const a0 = contourAt(d!, 0)!
check(a0.value[1] === 0 && a0.at[0] === 1, '始め')
const a1 = contourAt(d!, 1)!
check(Math.abs(a1.value[1] - 2 * Math.PI) < 1e-15, '終わり')
const mid = contourAt(d!, 0.375)!
check(Math.abs(mid.value[1] - 0.375 * 2 * Math.PI) < 1e-12 && mid.upto === 1, '途中は補う')

// 描く形: 経路の点、矢じり 4 つ（線分 2 本ずつ）、特異点の × の 2 本、留数と 2πiΣRes の文字、軌跡は今の値まで
const draw = contourDrawing(d!, 0.5, 8)
check(draw.path.length === 3 * n, '経路')
check(draw.arrows.filter((v) => Number.isNaN(v)).length === 3 * 8, '矢じり 4 つ')
check(draw.marks.length === 18, '× の印')
check(draw.labels.some((l) => l.text === 'Res = 1') && draw.labels.some((l) => l.text.startsWith('2πiΣRes = ')), `文字 ${JSON.stringify(draw.labels)}`)
check(draw.trail.length === 3 * 4 && draw.value![1] === Math.PI && draw.now![0] === -1, `軌跡 ${draw.trail}`)
// もう通った所: 始点から今の点まで
check(draw.done.length === draw.trail.length && draw.done[0] === draw.path[0] && draw.done.at(-3) === draw.now![0], '通った所')
// 矢じりは経路の向き（反時計回り）: 1/8 の所 (cos π/4, sin π/4) の先から、後ろ（時計回りの側）へ開く
const tip = [draw.arrows[0], draw.arrows[1]]
const back = [draw.arrows[3] - tip[0], draw.arrows[4] - tip[1]]
check(back[0] * -tip[1] + back[1] * tip[0] < 0, '矢じりの向き')
// 画面で小さい輪（表示範囲 80 の中の半径 1）は、矢じり 2 つで、輪の半径より小さい
const far = contourDrawing(d!, 1, 80)
check(far.arrows.filter((v) => Number.isNaN(v)).length === 3 * 4, '小さい輪の矢じりは 2 つ')
check(Math.hypot(far.arrows[3] - far.arrows[0], far.arrows[4] - far.arrows[1]) < 0.9 && far.marks[3] - far.marks[0] < 1.2, '小さい輪の矢じりと印は、輪より小さい')
// 途中の値が無い（終点が積分の値と合わない）なら、点も軌跡も無い
const none = contourData([1, n, 0, 0, 0, 2 * Math.PI, 0, NaN, NaN, ...path])!
check(contourAt(none, 0.5) === undefined && partialText(none, 0.5) === undefined && contourDrawing(none, 0.5, 8).value === undefined, '途中の値なし')

check(contourDrawing(none, 0.5, 8).done.length === 3 * n, '途中の値が無ければ、経路の全部をはっきり')

// 複素数の文字: 丸めの誤差の小さな部分は書かない
check(complexText([1e-17, 6.283185307179586]) === '6.28319i', complexText([1e-17, 6.283185307179586]))
check(complexText([0, -0.5]) === '−0.5i' && complexText([-3.14159265, 0]) === '−3.14159', complexText([0, -0.5]))
console.log('contourView: ok')
