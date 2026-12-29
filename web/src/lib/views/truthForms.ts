// 0・1 の関数の 4 つの展開を並べる図（core/src/views/truth_forms.rs。鍵の意味もそこの表）: どの行に欄を出すかと、選んだマスの読み書き。
// 部品を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewValue } from './panels'
import { cubeRow, cubeSize } from '../cubeView.ts'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'> & { view?: PlotItem['view'] }

/** 変数の数の上限（計算エンジンと同じ） */
const MOST = 10

/** 場合分けで書いた、2 変数からの 0・1 の関数か（どの条件にも入らない組が「決めていない行」になる） */
export function isOpenTable(latex: string): boolean {
  // 命令と文字の間の空白（\lor q）は、消すと別の命令になるので {} に替える
  const text = latex.replace(/(\\[a-zA-Z]+)\s+(?=[a-zA-Z])/g, '$1{}').replace(/\\(?:left|right|displaystyle)(?![a-zA-Z])|\\[,;:! ]|\s+/g, '')
  const cases = /^[^=]*\([^()=]+,[^()=]+\)=\\begin\{cases\}(.*)\\end\{cases\}$/.exec(text)
  if (!cases) return false
  // 値が 0・1 か、0・1 の演算の式。文字 1 つの値は、条件が x=1 の形のときだけ（ふつうの場合分けの関数と分ける）
  return cases[1].split('\\\\').filter(Boolean).every((line) => {
    const [value, when = ''] = line.split('&')
    return /^(?:0|1)$/.test(value) || /\\(?:land|lor|oplus|lnot|neg|wedge|vee|Rightarrow)(?![a-zA-Z])/.test(value) || (/^[a-z]$/.test(value) && /^[a-z]=[01](?:(?:,|\\land)[a-z]=[01])*$/.test(when))
  })
}

/** 「4 つの展開」の欄を出す行か（入れる前から出す） */
export function hasTruthForms(item: Row): boolean {
  if (item.param) return false
  if (item.view?.tf === true) return true
  if (item.error) return false
  if (item.scene?.feature === 'cube') return cubeRow(item as PlotItem) === 'function' && cubeSize(item as PlotItem) >= 1 && cubeSize(item as PlotItem) <= MOST
  if (item.scene?.feature === 'walsh') return /^\s*(?:[A-Za-z]\s*=\s*)?\\operatorname\{(?:walsh|mle)\}/.test(item.latex)
  return isOpenTable(item.latex)
}

/** 図の値の選び方（どれも、同じ立方体の同じ頂点に出す） */
export const TRUTH_SHOWS: readonly (readonly [string, string])[] = [
  ['whole', '元の関数'],
  ['term', '選んだ項だけ'],
  ['sum', '選んだ項まで足す'],
  ['without', '選んだ項を除く'],
  ['rest', '元との差（選んだ項まで）'],
]

/** 係数の列 */
export const TRUTH_FORMS: readonly string[] = ['1 つの変数で割る', '⊕ の多項式', '実数の多項式', '±1 の波']

/** 変数でほかに見るもの */
export const TRUTH_SIDES: readonly (readonly [string, string])[] = [
  ['', '割るだけ'],
  ['diff', '微分を重ねる'],
  ['0', '0 に止める'],
  ['1', '1 に止める'],
]

export interface TruthState {
  form: number
  term: number
  /** 項の数（真理値表の行の数） */
  rows: number
  names: string[]
  variables: string[]
}

/** 今の選び方。計算エンジンが絵に付けた名前（knobs）から読む。絵が無ければ null */
export function truthState(item: Row): TruthState | null {
  const knobs = item.scene?.feature === 'truth_forms' ? item.scene.knobs : undefined
  const pick = knobs?.find((k) => k.key === 'tfpick')
  if (!knobs || !pick) return null
  const names = knobs.filter((k) => k.key === 'tfterm').map((k) => k.name)
  return { form: pick.value % 4, term: Math.floor(pick.value / 4), rows: names.length, names, variables: knobs.filter((k) => k.key === 'tfvar').map((k) => k.name) }
}

/** 列と行を選ぶ書き換え */
export const pickCell = (form: number, term: number): Record<string, ViewValue> => ({ tfpick: 4 * term + form })
