// classText.ts と、latex.ts の同値類の書き方 [a]_R のテスト（文書 13 の QT0）。実行: npm test
import { classPaintHint, classText, readClassInfo } from './classText.ts'
import { latexToText } from './latex.ts'
import { quotientColor } from './rasterColor.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
function throws(name: string, f: () => unknown, part: string) {
  try {
    f()
    failures++
    console.log(`NG  ${name}: 誤りにならない`)
  } catch (e) {
    if (!String(e).includes(part)) {
      failures++
      console.log(`NG  ${name}: ${String(e)}`)
    }
  }
}

// ---- 書き方（latex.ts）: 下付きが関係の記号・1 文字の名前で、上付きが無ければ @class ----
check('[a]_∼', latexToText(String.raw`[a]_{\sim}`), '@class(a,∼)')
check('\\left[0.3\\right]_∼', latexToText(String.raw`\left[0.3\right]_{\sim}`), '@class(0.3,∼)')
check('\\left[a\\right]_{R}', latexToText(String.raw`\left[a\right]_{R}`), '@class(a,R)')
check('[a]_R', latexToText(String.raw`[a]_R`), '@class(a,R)')
check('平面の点', latexToText(String.raw`\left[\left(a,b\right)\right]_{\sim}`), '@class((a,b),∼)')
check('≤', latexToText(String.raw`[a]_{\le}`), '@class(a,≤)')
check('≼', latexToText(String.raw`[a]_{\preceq}`), '@class(a,≼)')
check('定義の行', latexToText(String.raw`C=[a]_{\sim}`), 'C= @class(a,∼)')
check('所属', latexToText(String.raw`x\in[a]_{\sim}`), 'x∈ @class(a,∼)')
// 評価の角括弧・リストは今のまま
check('評価の角括弧', latexToText(String.raw`[x^3]_0^2`), '@evaldiff(x^(3),0,2)')
check('評価の角括弧（left）', latexToText(String.raw`\left[x^2\right]_{x=0}^{x=1}`).includes('@evaldiff('), true)
check('リスト', latexToText(String.raw`[a]`).includes('@class'), false)
throws('下端だけの数', () => latexToText(String.raw`[x^2]_0`), '下端と上端')

// ---- 情報の行 ----
// x ∼ y ⇔ x − y ∈ ℤ、a = 0.3、画面 [−5, 5]
const pts = Array.from({ length: 10 }, (_, k) => 0.3 + k - 5)
const sim = [1, 1, 0.3, -5, 5, pts.length, ...pts, 0, 2]
const c = readClassInfo(sim)
check('読む', [c?.status, c?.a, c?.points.length, c?.paint], [1, [0.3], 10, 2])
check('短い', readClassInfo([]), null)
check('a に近い 8 個と左右の …', classText(sim), '[0.3] = {…, −3.7, −2.7, −1.7, −0.7, 0.3, 1.3, 2.3, 3.3, …}（画面の x の範囲 [−5, 5] の中に 10 個）')
check('8 個以下は全部', classText([1, 1, 0.3, -2, 2, 4, -1.7, -0.7, 0.3, 1.3, 0, 2]), '[0.3] = {−1.7, −0.7, 0.3, 1.3}（画面の x の範囲 [−2, 2] の中に 4 個）')
check('同値関係でない', classText([2, 1, 0.3, -5, 5, 0, 1, 0.3, 5, 0]), '[0.3] = [0.3, 5]（画面の x の範囲 [−5, 5] の中）（同値関係でないので類ではありません）')
check('反例が無いだけ', classText([3, 1, 0.3, -5, 5, 0, 1, -5, 5, 0]), '[0.3] = [−5, 5]（画面の x の範囲 [−5, 5] の中）（同値関係とは証明できていないので、類とは限りません）')
check('調べ切れていない', classText([4, 1, 9, -5, 5, 0, 0, 0]), '[9] は画面の x の範囲 [−5, 5] の中に点がありません（同値関係かを確かめ切れていないので、類とは限りません）')
check('点が無い', classText([1, 1, 9, -5, 5, 0, 0, 0]), '[9] は画面の x の範囲 [−5, 5] の中に点がありません')
check('平面は文を出さない', classText([1, 2, 1, 1, -5, 5, 0, 0, 1]), null)
check('⚙ の説明（周期）', classPaintHint(2).includes('色相の輪'), true)
check('⚙ の説明（値）', classPaintHint(1).includes('u の値'), true)
check('⚙ の説明（無し）', classPaintHint(0), '')

// ---- 塗り分けの色（rasterColor.ts の quotientColor）----
const round = (c: number[]) => c.map((v) => Math.round(v * 1e6) / 1e6)
check('周期: u と u + 1 は同じ色', round(quotientColor(Math.cos(0.3 * 2 * Math.PI), Math.sin(0.3 * 2 * Math.PI))), round(quotientColor(Math.cos(1.3 * 2 * Math.PI), Math.sin(1.3 * 2 * Math.PI))))
check('周期: 違う u は違う色', JSON.stringify(round(quotientColor(1, 0))) !== JSON.stringify(round(quotientColor(-1, 0))), true)
check('値の形は不透明', quotientColor(0.5, NaN)[3], 1)
check('値が無い所は透明', quotientColor(NaN, NaN), [0, 0, 0, 0])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('classText.ts: すべて成功')
