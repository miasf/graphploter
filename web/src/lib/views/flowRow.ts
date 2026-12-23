// 流れの線・運ばれる領域（文書 30 の DF7）の ⚙ を出す行の見分け。計算エンジンの側は core/src/views/transport.rs の read
import type { PlotItem } from '../types'

/** ⚙「領域を運ぶ」の、集合の名前でない選択肢（つまんで動かせる円板。transport.rs の DISK） */
export const FLOW_DISK = '@'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'> & { view?: PlotItem['view'] }

/** 定義の左辺 `F(x,y,t)=`・`\vec{F}\left(x,y\right)=` の引数が x, y（, z）と t だけか */
function fieldHead(latex: string): boolean {
  const args = /^\s*(?:[A-Za-z]|\\(?:vec|mathbf|boldsymbol|bm)\{[A-Za-z]\})(?:_\{?\w+\}?)?\s*(?:\\left)?\(([^()]*?)(?:\\right)?\)\s*=/.exec(latex)?.[1].split(',').map((a) => a.trim())
  return !!args && args.includes('x') && args.includes('y') && args.every((a) => ['x', 'y', 'z', 't'].includes(a))
}

/** 座標 c の 1 階の微分方程式の書き方があるか */
const rate = (latex: string, c: string) => new RegExp(String.raw`(?:^|[,\s&{])(?:${c}'|${c}\^\{\\prime\}|\\dot\{?\s*${c}\}?|\\frac\{d\s*${c}\}\{d\s*t\})(?:\\left\(t\\right\)|\(t\))?\s*=`).test(latex)

/** 流れの ⚙ を出す行か: ベクトル場・t の入った場・場の定義・x′ = …, y′ = … */
export function isFlowRow(item: Row): boolean {
  if (item.param) return false
  if (item.scene?.feature === 'transport' || item.view?.flow === true || item.view?.flowset) return true
  const kind = item.kind ?? ''
  if (item.error) return false
  if (/^ベクトル場|の定義（ベクトル場/.test(kind)) return true
  // F(x,y,t) = (…) の図は立体。値が組のものだけ
  if (/の定義（立体/.test(kind)) return fieldHead(item.latex)
  return kind.startsWith('常微分方程式の解曲線') && rate(item.latex, 'x') && rate(item.latex, 'y') && !/[xyz](?:''|\^\{\\prime\\prime\})|\\ddot/.test(item.latex)
}
