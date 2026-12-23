// 2 つの量の点の図の見方と、ばらつく曲線の分位の帯（文書 30 の DF2。core/src/views/joint.rs・bands.rs）の ⚙ を出す行の見分け。画面を使わない（テストする）
import type { PlotItem } from '../types.ts'
import { isSpreadShow, laneCount } from './spreadLanes.ts'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'> & { view?: PlotItem['view'] }

/** ⚙ の値の鍵（joint.rs と同じ） */
const SWITCHES = ['jointSides', 'jointTiles', 'jointPick'] as const

/** 空白と、括弧の大きさの命令を除いた文 */
const plain = (latex: string) => latex.replace(/\\left|\\right|\\[,;! ]|\s/g, '')

/** 平面の点を並べた行か（名前付きも）: `P=[(0,1),(1,2)]`・`{(1,2),(3,4)}`・`{(k,k²)∣k∈{1,2,3}}`。条件で決める領域 `{(x,y)∣x²+y²<1}` は違う */
export function isPointsLatex(latex: string): boolean {
  const inner = /^(?:\[(.*)\]|\\\{(.*)\\\})$/.exec(plain(latex).replace(/^[A-Za-z](?:_\{?\d+\}?)?=/, ''))
  const body = inner?.[1] ?? inner?.[2]
  if (!body?.startsWith('(')) return false
  const [point, ...conditions] = body.split(/\\mid|\\vert/)
  if (laneCount(conditions.length > 0 ? point : firstPoint(body)) !== 2) return false
  return conditions.length === 0 || (conditions.length === 1 && /\\in(?:\\mathbb\{?[ZN]|\\\{)/.test(conditions[0]))
}

/** 並びの 1 つ目の点 `(a,f(b))` */
function firstPoint(body: string): string {
  let depth = 0
  for (let k = 0; k < body.length; k++) {
    if (body[k] === '(') depth++
    else if (body[k] === ')' && --depth === 0) return body.slice(0, k + 1)
  }
  return ''
}

/** 数の並びの組 `(L,M)` の書き方か（名前 2 つ。⚙ を選ぶまでは、全部の組み合わせの点「点 × 9」） */
const isNamedPair = (latex: string) => /^\([A-Z](?:_\{?\d+\}?)?,[A-Z](?:_\{?\d+\}?)?\)$/.test(plain(latex))

/** 周りの分布・マス目・範囲の ⚙ を出す行か: 乱数の組の点の図・点の並び・データの組。分布を比べる見せ方を選んだ行には出さない */
export function isPairRow(item: Row): boolean {
  if (item.param || isSpreadShow(item.view?.show)) return false
  // もう選んだ行（式を直して誤りになっても、外せるように）
  if (SWITCHES.some((k) => typeof item.view?.[k] === 'string')) return true
  // 乱数の組は、計算エンジンの説明「平均 (0.1, 0.2)、相関 …」で分かる（1 つの量は「平均 0.1」、3 つの組には無い）
  if (item.scene?.feature === 'random') return item.scene.notes?.some((n) => n.startsWith('平均 (')) === true
  if (item.error) return false
  return isNamedPair(item.latex) ? /^点 × /.test(item.kind ?? '') : isPointsLatex(item.latex)
}

/** 分位の帯の ⚙ を出す行か: 乱数の入った曲線 `y = f(x, X)`・`f(x) = …` */
export function isRandomCurve(item: Row): boolean {
  if (item.error || item.param || item.scene?.feature !== 'random' || item.scene.over !== true || !/^(?:.* の定義（)?y = [^（）]*\(x\)/.test(item.kind ?? '')) return false
  // 標本 1 本の値で描いた曲線（注「乱数は標本 1 本目の値」）。確率・分位だけの曲線 y = P(X ≤ x) は、どの標本でも同じなので出さない。
  // E[X] の入った行は書き直した文で描くので、注が付かない
  return item.view?.bands === true || item.scene.notes?.some((n) => n.startsWith('乱数は標本')) === true || /[EV]\}?\[/.test(plain(item.latex))
}

/** 選んだ範囲の端の今の値: ⚙ の値か、計算エンジンが決めたはじめの値（つまむ点の位置） */
export function pickedEnd(item: Row, key: 'jointFrom' | 'jointTo'): number {
  const own = item.view?.[key]
  if (own !== undefined && Number.isFinite(Number(own))) return Number(own)
  for (const h of item.scene?.handles ?? []) {
    const axis = h.write.findIndex((w) => w !== null && 'setting' in w && w.setting === key)
    if (axis >= 0) return Number(h.at[axis].toPrecision(12))
  }
  return 0
}
