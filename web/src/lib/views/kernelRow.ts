// 両端の決まった積分方程式の行（core/src/views/kernel.rs）の、式の下の「積分核の図」のボタンと ⚙ の見分け
import type { PlotItem } from '../types'

type Row = Pick<PlotItem, 'kind' | 'scene'> & { view?: PlotItem['view'] }

/** 固有値の式 ∫K(x, y)u(y)dy = μu(x) の行（いつも固有関数の図） */
export const isEigenRow = (item: Row): boolean => item.scene?.feature === 'kernel' && !/積分方程式: |の定義/.test(item.kind ?? '')

/** 解が無い・1 つに決まらない・決められない行 */
export const isOpenRow = (item: Row): boolean => item.scene?.feature === 'kernel' && /積分方程式: /.test(item.kind ?? '')

/** 「積分核の図」のボタンを出す行 */
export const isKernelRow = (item: Row): boolean => item.scene?.feature === 'kernel' && !isEigenRow(item)

/** 今、核の図か */
export const kernelShown = (item: Row): boolean => !!item.view?.ikShow

/** 押したときの ⚙ の値: 前に選んだ図（ikLast）か、選んだ x₀ の 1 行の面積（解の無い行は展開）。もう一度押すと解の図 */
export function kernelToggle(item: Row): Record<string, string | undefined> {
  const now = item.view?.ikShow
  if (now) return { ikShow: undefined, ikLast: String(now) }
  const last = item.view?.ikLast
  const first = isOpenRow(item) ? 'svd' : 'row'
  return { ikShow: typeof last === 'string' && !(isOpenRow(item) && last === 'row') ? last : first, ikLast: undefined }
}
