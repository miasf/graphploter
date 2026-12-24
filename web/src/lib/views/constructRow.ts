// ⚙「作図の途中」（文書 33 の TS5）を出す行の見分け。画面を使わない計算だけ（テストする）。計算エンジンの側は core/src/views/construct.rs
import type { PlotItem } from '../types'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param' | 'view'>

/** 点の計算の行（点を返す関数の呼び出し・点の式・その定義）か、軌跡の行。式の文と種類の文だけで決めるので、⚙ を入れる前と後で変わらない */
export function isConstructRow(item: Row): boolean {
  if (item.param) return false
  // 平行な 2 直線の交点のように、動かしている間だけ値の無い行でも、入れたスイッチは残す
  if (item.view?.build === true) return true
  const kind = item.kind ?? ''
  if (item.error || !/^(?:[^（）]+ の定義（)?(?:(?:点|ベクトル)(?:[（）]|$)|軌跡)/.test(kind)) return false
  if (/軌跡/.test(kind)) return true
  const right = item.latex.replace(/\\(?:left|right)(?![a-zA-Z])|\s+/g, '').replace(/^[^=]*=/, '')
  // 数とスライダーだけの組 (a, 2) は、途中の点が無い。名前・関数の呼び出し・点の成分・組の計算があれば出す
  const numbers = right.replace(/\\[a-zA-Z]+/g, ' ')
  return !/^\(.*\)$/.test(right) || /[A-Z]|[a-z]_|[a-z]\(/.test(numbers)
}
