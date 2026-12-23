// 分野ごとの見方の機能（文書 25）の名前と、行がどの機能の行かの見分け。⚙ の項目・式の下の欄（panels.ts）を出す行を決める。
// 部品（.svelte）を読み込まないので、テストからも使える
import type { PlotItem } from '../types'
import { isMapRow } from '../imagePane.ts'
import { VIEW_NAMES } from './viewNames.ts'

/** 機能の名前（core/src/views/ のファイルの名前と同じ。netlimit は core/src/netlimit.rs。計算エンジンが絵の見出し `feature` に入れて返す）。sound と jumps は画面だけの機能、timefreq はほかの機能の行にも重ねるので行の形で決める */
export const VIEW_FEATURES = [
  'random', 'data', 'evolve', 'steps', 'table', 'act', 'states', 'signal', 'frame', 'cells', 'family', 'grid', 'numbers', 'quotient',
  'partition', 'choice', 'darboux', 'riemann', 'measure', 'netlimit', 'lines', 'imagepane', 'timefreq', 'sound', 'jumps',
] as const
export type ViewFeature = (typeof VIEW_FEATURES)[number]

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'>

/** 命令の名前 `\operatorname{act}` → 機能（誤りの行・まだ計算していない行でも ⚙ を出すため） */
const NAMED = new Map(VIEW_NAMES.map((v) => [v.name, v.feature]))

/** 行に書いてある命令の機能 */
function named(latex: string): ViewFeature[] {
  const found = [...latex.matchAll(/\\operatorname\{([A-Za-z]+)\}/g)].map((m) => NAMED.get(m[1])).filter((f) => f !== undefined)
  return [...new Set(found)]
}

/** 1 変数の関数のグラフの行（`y = …`・`f(x) = …`）か */
export function isCurveRow(item: Row): boolean {
  return !item.error && /^(?:.* の定義（)?y = [^（）]*\(x\)/.test(item.kind ?? '')
}

/** 跳びの端の丸が付く行か: 変数の文字によらない 1 変数の関数のグラフ（`x = f(y)` も）と、定義域を付けたもの（`y = …, 0 < x < 3`） */
function canJump(item: Row): boolean {
  const kind = item.kind ?? ''
  if (item.error) return false
  return /^(?:.* の定義（)?[^ （）]+ = [^ （）]*\([^ ,（）]+\)/.test(kind) || (kind.startsWith('陰関数の曲線（不等式で切り取り') && /^\s*(?:[a-zA-Z]|[a-zA-Z]\\left\([a-z]\\right\)|[a-zA-Z]\([a-z]\))\s*=/.test(item.latex))
}

/** 数列の点の行か */
export function isSequenceRow(item: Row): boolean {
  return !item.error && /（数列の点/.test(item.kind ?? '')
}

/** 番号の付いた乱数の宣言の行（X_k ∼ N(0, 1)）か */
const isIndexedDraw = (item: Row) => item.scene?.feature === 'random' && /^\s*[^=]*_(?:[a-z]|\{[a-z]\})\s*\\sim/.test(item.latex)

/** 時間と周波数の図・自己相関（文書 30 の DF8）の相手の種類: 1 変数の関数・媒介変数の曲線・番号ごとの値。使えない行なら null */
export function signalKind(item: Row): 'function' | 'curve' | 'terms' | null {
  const kind = item.kind ?? ''
  if (item.error || item.param) return null
  if (isCurveRow(item)) return 'function'
  if (isSequenceRow(item) || /数の並び（|数列の軌道（/.test(kind) || isIndexedDraw(item)) return 'terms'
  return /^媒介変数表示の曲線(?!.*×)|の定義（曲線/.test(kind) ? 'curve' : null
}

/** その機能の ⚙・欄を出す行か */
export function hasFeature(item: Row, feature: ViewFeature): boolean {
  switch (feature) {
    // 音（FV9）: 1 変数の関数の行と、数列の行
    case 'sound':
      return isCurveRow(item) || isSequenceRow(item)
    case 'timefreq':
      return signalKind(item) !== null
    // 跳びの端の ○●（FV20）: 1 変数の関数の行（定義域つき・x = g(y) も）
    case 'jumps':
      return canJump(item)
    // 写した先の小窓（FV14b）: 平面から平面への写像の行
    case 'imagepane':
      return isMapRow(item)
    default:
      // 描いた機能は計算エンジンが知らせる。誤りのとき（絵が無い）は、書いてある命令の名前で決める
      return item.scene ? item.scene.feature === feature : named(item.latex).includes(feature)
  }
}
