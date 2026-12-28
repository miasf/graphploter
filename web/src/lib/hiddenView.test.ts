// 「断面 w = 0.6」「影」の文（hiddenView.ts）
import { latexToSetText } from './latex.ts'
import { hiddenViewText, withoutSectionNote, type HiddenViewInput } from './hiddenView.ts'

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
check('動かした座標だけ', say({ dims: 5, slice: [0, 0, 0, 0, 0.5], ranged: [3], many: true }), '断面を重ねた図（w を動かした切り口。w₂ = 0.5）')
// 断面の様子（空・1 点・見つからない）は、同じ行に続ける
const empty = '不等式の領域（この断面は、表示範囲の中では空です）'
check('空', say({ kind: empty }), '断面 w = 0.6 — 空（表示範囲の中）')
check('全部入る', say({ kind: '不等式の領域（この断面は、全部の点が入ります。塗っていません）' }), '断面 w = 0.6 — 全部の点が入る（塗っていません）')
check('表示範囲の外は、空と言わない', say({ kind: '不等式の領域（この断面は、表示範囲の外にあります。(4, 0, 0) の近く）' }), '断面 w = 0.6 — 表示範囲の外')
check('ほかの断面に点がある空', say({ kind: '不等式の領域（この断面は空です）（ほかの断面には点があります）' }), '断面 w = 0.6 — 空（ほかの断面には点があります）')
check('どの断面も空', withoutSectionNote('陰関数（この断面は、表示範囲の中では空です）（どの断面も空です）'), '陰関数')
const placed3 = '媒介変数表示の曲面（宣言 t ∈ ℂ: x = 成分 1, y = 成分 2, z = 成分 3。実 2 つの媒介変数の曲面で、実 3 次元の中にあります）'
check('3 成分の曲面は、6 次元でもつぶしていない', say({ dims: 6, kind: placed3, parameters: 2 }), null)
check('4 成分なら、w だけ', say({ dims: 6, kind: placed3.replace('実 3 次元', '実 4 次元'), parameters: 2 }), '影（w の向きにつぶした形）')
check('値だけで空', say({ kind: '不等式の領域（この断面は空です）' }), '断面 w = 0.6 — 空')
check('1 点', say({ kind: '陰関数（点だけの解）（この断面は 1 点 (0, −0.5, 1) だけ）', slice: [0, 0, 0, 1] }), '断面 w = 1 — 1 点 (0, −0.5, 1) だけ')
check('見つからない', say({ kind: '陰関数（この断面の点は見つかりません。空とは言い切れません）' }), '断面 w = 0.6 — 点が見つからない（空とは限らない）')
check('動かしている間は、前の値での様子を書かない', say({ kind: empty, drawnAt: [0, 0, 0, 3] }), '断面 w = 0.6')
check('計算したときと同じ値', say({ kind: empty, drawnAt: [0, 0, 0, 0.6] }), '断面 w = 0.6 — 空（表示範囲の中）')
const colored = 'p の定義（曲線 p(t)）（色は w の値: 紫 −1 〜 黄 1）'
check('影の色', say({ kind: colored, parameters: 1 }), '影（色は w: 紫 −1 〜 黄 1）')
check('影の色は、種類の文から外す', withoutSectionNote(colored), 'p の定義（曲線 p(t)）')
check('種類の文からは外す', withoutSectionNote(empty), '不等式の領域')
check('曲率の色は、色の帯にあるので外す', withoutSectionNote('陰関数（色はガウス曲率 K: 青 −1.17 〜 白 0 〜 赤 1.17）'), '陰関数')
check('どこでも 0 の曲率は短く', withoutSectionNote('陰関数（色は平均曲率 H: H ≈ 0（95 % の点で |H| ≤ 3.1 × 10⁻⁷））'), '陰関数（H ≈ 0）')
check('ほかの注は残す', withoutSectionNote('陰関数（点だけの解）（この断面は 1 点 (0, 0, 0) だけ）'), '陰関数（点だけの解）')
// 頂点の集合・番号の並びの、計算エンジンの文
const four = Array(4).fill('⦃-1,1⦄').join('×')
check('{±1}^4', latexToSetText(String.raw`\{\pm1\}^4`), four)
check('left・right', latexToSetText(String.raw`\left\{\pm1\right\}^4`), four)
check('{-1,1}^4 と同じ', latexToSetText(String.raw`\{-1,1\}^4`), four)
check('冪が無ければ 2 個の集合', latexToSetText(String.raw`\{\pm1\}`), '⦃±1⦄')
check('番号の並び', latexToSetText(String.raw`\{\pm e_1,\dots,\pm e_4\}`), '⦃±e_1,…,±e_4⦄')
check('番号の最大', latexToSetText(String.raw`\max\{|x_1|,\dots,|x_5|\}\le1`).replace(/\s/g, ''), 'max(abs(x_1),…,abs(x_5))<=1')
// 書かない行
check('3 次元の表示', say({ dims: 3, slice: [0, 0, 0] }), null)
check('図の無い行', say({ kind: '成り立つ（真）' }), null)
check('行列', say({ kind: '4×4 の行列' }), null)
check('まだ計算していない行', say({ kind: undefined }), null)
if (failed) throw new Error(`${failed} 件が違う`)
console.log('hiddenView: ok')
