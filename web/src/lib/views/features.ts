// 分野ごとの見方の機能（文書 25）の名前と、行がどの機能の行かの見分け。⚙ の項目・式の下の欄（panels.ts）を出す行を決める。
// 部品（.svelte）を読み込まないので、テストからも使える
import type { PlotItem } from '../types'
import { VIEW_NAMES } from './viewNames.ts'

/** 機能の名前（core/src/views/ のファイルの名前と同じ。計算エンジンが絵の見出し `feature` に入れて返す）。sound と jumps は画面だけの機能 */
export const VIEW_FEATURES = [
  'random', 'data', 'evolve', 'steps', 'table', 'act', 'states', 'signal', 'frame', 'cells', 'family', 'grid', 'numbers', 'quotient', 'sound', 'jumps',
] as const
export type ViewFeature = (typeof VIEW_FEATURES)[number]

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error'>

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

/** 数列の点の行か */
export function isSequenceRow(item: Row): boolean {
  return !item.error && /（数列の点/.test(item.kind ?? '')
}

/** その機能の ⚙・欄を出す行か */
export function hasFeature(item: Row, feature: ViewFeature): boolean {
  switch (feature) {
    // 音（FV9）: 1 変数の関数の行と、数列の行
    case 'sound':
      return isCurveRow(item) || isSequenceRow(item)
    // 跳びの端の ○●（FV20）: 1 変数の関数の行
    case 'jumps':
      return isCurveRow(item)
    default:
      // 描いた機能は計算エンジンが知らせる。誤りのとき（絵が無い）は、書いてある命令の名前で決める
      return item.scene ? item.scene.feature === feature : named(item.latex).includes(feature)
  }
}
