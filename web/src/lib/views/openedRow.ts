// 足してしまった番号 k を開いて見る（計算エンジンは core/src/views/opened.rs。鍵の意味もそこの表）: どの行にボタンと ⚙ を出すかと、欄の値の読み書き。
// ボタンを出すかは、式の形だけで決める（計算の結果で出入りすると、下の欄が動く。docs/ui-layout.md）
import type { PlotItem } from '../types'
import { writtenMatrix } from '../chainView.ts'
import type { ViewValue } from './panels'

type Row = Pick<PlotItem, 'latex' | 'param' | 'scene' | 'kind'> & { view?: PlotItem['view'] }

const tidy = (latex: string) => latex.replace(/\\(?:left|right|,|;|!|:|cdot|displaystyle)(?![a-zA-Z])/g, '').replace(/\\(?:operatorname|mathrm|mathbf|boldsymbol)\*?\{(\w+)\}/g, '$1').replace(/\s+/g, '')

/** 番号 1 つでまとめる記号（\sum_{k=1}^{n}・\max_k・\bigvee_k …）。積分や極限の下の t∈[0,1]・x\to0 は番号ではない */
const FOLDED = /\\(?:sum|prod|max|min|bigvee|bigwedge)(?:\\limits)?_(?:([a-zA-Z])|\{([^{}]*(?:\{[^{}]*\}[^{}]*)*)\})/g
const INDEX = /^[a-zA-Z](?:=[^,]*|\\in(?:\\\{.*|\\varnothing|\\emptyset|\\mathbb\{[NZ]\}.*)|\\ne.*)?$|\\(?:le|leq|lt)[a-zA-Z]\\(?:le|leq|lt)|\\le(?:q)?\s*[a-zA-Z]\\le/

/** 番号でまとめる式がある行か */
export function hasFold(latex: string): boolean {
  return [...tidy(latex).matchAll(FOLDED)].some((m) => m[1] !== undefined || INDEX.test(m[2]))
}

const NAME = String.raw`(?:[A-Z]|\\(?:vec|Lambda|Sigma)(?:\{[a-zA-Z]\})?)(?:_\d)?(?:\^\{?\d\}?)?`
/** 行列の名前を並べた積 AB・A^2・(AB)_{12}・Au・C=AB（値が行列かは、種類の文で見る） */
const PRODUCT = new RegExp(String.raw`^(?:[A-Za-z](?:_\d)?=)?(?:\((?:${NAME}){2,}\)_\{?\d,?\d\}?|(?:${NAME}){2,}|[A-Z]\^\{?[2-9]\}?|(?:${NAME})+[a-z]|[a-z](?:${NAME})+)$`)

/** 行列（か、その成分）の積だけの行か */
export function isMatrixProduct(item: Row): boolean {
  const latex = tidy(item.latex)
  if (!PRODUCT.test(latex)) return false
  return /_\{?\d,?\d\}?$/.test(latex) || /行列|列ベクトル|行ベクトル/.test(item.kind ?? '')
}

/** 「番号ごとに開く」のボタンと ⚙ を出す行か。もう開いた行は、誤りでも閉じられるように出す */
export function isOpenable(item: Row): boolean {
  if (item.param !== undefined) return false
  return item.view?.opensum === true || hasFold(item.latex) || isMatrixProduct(item)
}

/** 数だけを書いた表の行か（もとの A・B は分からないので開けない。⚙ にそう書く） */
export const isPlainTable = (item: Row): boolean => item.param === undefined && (item.scene?.feature === 'elimination' || item.scene === undefined || item.scene === null || item.scene.feature === 'subspaces') && writtenMatrix(item.latex) !== null

/** ボタンを押したときの書き換え。閉じるときは置き場所も忘れる（次に開いたときの表示範囲に合わせる） */
export const toggled = (item: Row): Record<string, ViewValue | undefined> => (item.view?.opensum === true ? { opensum: undefined, opframe: undefined } : { opensum: true })

/** 計算エンジンが知らせた、図の大きさと今の値 */
export interface Sizes {
  rows: number
  cols: number
  /** 1 つ目の番号 */
  base: [number, number]
  /** 見ている成分（番号） */
  at: [number, number]
  count: number
  letter: string
  /** 表 2 枚に分かれるか・道の図か */
  tables: boolean
  paths: boolean
  /** 足し方と掛け方を選べるか・今の見方 */
  way: string | null
  /** 終わりの無い和か */
  cut: boolean
  /** 棒の右の端の値 */
  scale: number
  /** 式に残った変数: 鍵・名前・値 */
  free: { key: string; name: string; value: number }[]
}

export function sizesOf(item: Row): Sizes | null {
  if (item.scene?.feature !== 'opened') return null
  const knobs = item.scene.knobs ?? []
  const get = (key: string) => knobs.find((k) => k.key === key)
  const num = (key: string) => get(key)?.value ?? 0
  const [rows, cols, cell] = [num('oprows') || 1, num('opcols') || 1, num('opcell')]
  const base: [number, number] = [num('oprow0'), num('opcol0')]
  return {
    rows,
    cols,
    base,
    at: [base[0] + Math.floor(cell / cols), base[1] + (cell % cols)],
    count: num('opcount'),
    letter: get('opcount')?.name ?? 'k',
    tables: num('optables') === 1,
    paths: get('optables')?.name === 'paths',
    way: num('opway') === 1 ? (get('opway')?.name ?? null) : null,
    cut: num('opcut') === 1,
    scale: num('opscale'),
    free: knobs.filter((k) => /^opat\d$/.test(k.key)).map((k) => ({ key: k.key, name: k.name, value: k.value })),
  }
}

const within = (v: number, lo: number, n: number) => Math.min(Math.max(Math.round(v), lo), lo + n - 1)

/** 成分 (i, j) を見る書き換え（番号。範囲の外なら端） */
export function seeCell(s: Sizes, i: number, j: number): Record<string, ViewValue> {
  return { opcell: (within(i, s.base[0], s.rows) - s.base[0]) * s.cols + within(j, s.base[1], s.cols) - s.base[1] }
}

/** 足し方と掛け方（core/src/views/opened/ways.rs の Way） */
export const WAYS: readonly { key: string; name: string }[] = [
  { key: 'reach', name: '届くか（かつ・または）' },
  { key: 'count', name: '何通りか（積・和）' },
  { key: 'chance', name: '確率（積・和）' },
  { key: 'best', name: '一番起きやすい道（積・最大）' },
  { key: 'cheap', name: '一番安い道（和・最小）' },
]
