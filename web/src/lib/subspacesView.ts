// 行列の部分空間・最小二乗・直交化の ⚙（文書 30 の DF4）と掃き出し（文書 37 の LN3）・同値な条件の表（LN8）を、どの行に出すか。計算エンジンの側は core/src/views/subspaces.rs・elimination.rs・conditions.rs
import type { PlotItem } from './types'

/** ⚙「行列の見せ方」の値（`item.view.linalg`。無ければ、ふつうの図） */
export type MatrixView = 'four' | 'qr' | 'fit' | 'norm' | 'elim' | 'equiv'

/** 見せ方の鍵 */
export const MATRIX_VIEW = 'linalg'

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param'> & { view?: PlotItem['view'] }

const bare = (latex: string) => latex.replace(/\\lbrack\s*/g, '[').replace(/\\rbrack\s*/g, ']').replace(/\\(?:left|right|,|;|!|:)(?![a-zA-Z])/g, '').replace(/\s+/g, ' ').trim()
const NAME = String.raw`(?:(?:[A-Za-z]|\\[a-zA-Z]+|\\(?:vec|mathbf|mathbb)\{?[A-Za-z]\}?)(?:_\{?\w+\}?)?=)?`
const MATRIX = /\\begin\{[pb]matrix\}/
/** 成分が座標だけの縦の並び（方程式 A(x; y) = b の未知のベクトル） */
const UNKNOWN = /\\begin\{[pb]matrix\} ?x ?\\\\ ?y(?: ?\\\\ ?z)? ?\\end\{[pb]matrix\} ?=/

/** 行で選べる見せ方（無ければ空。⚙ の項目を出さない） */
export function matrixViews(item: Row): MatrixView[] {
  const text = bare(item.latex)
  const swept = item.scene?.feature === 'elimination'
  const chosen = item.scene?.feature === 'subspaces' || swept || (item.scene?.feature === 'conditions' && !fixedConditions(item))
  if (item.param !== undefined || fixedElimination(item) || fixedConditions(item)) return []
  if (UNKNOWN.test(text)) return ['fit', 'elim']
  if (isMatrixEquation(item) || isLinearSystem(item)) return ['elim']
  // 点の並び P = [(1,1),(2,0)]・グラム・シュミット
  if (new RegExp(`^${NAME}\\[\\(.*\\)\\]$`).test(text) || /^\\operatorname\{gramschmidt\}/.test(text)) return ['qr']
  // ほかの機能の行（商・表など）には出さない
  if (item.error || (item.scene && !chosen)) return kept(item)
  // 行列の定義・行列だけの行（種類の文は計算エンジンの「列ベクトル」。2・3 行でない行列の定義は、文に出ない）
  const matrix = /列ベクトル/.test(item.kind ?? '') && !/^det/.test(item.kind ?? '')
  const defined = new RegExp(`^${NAME}\\\\begin\\{[pb]matrix\\}`).test(text) && MATRIX.test(text) && /&/.test(text) && !/の集合|線形写像/.test(item.kind ?? '')
  const shown = chosen && /部分空間|直交化|作用素ノルムと条件数|の掃き出し|同値な 8 つの条件|可逆の条件/.test(item.kind ?? '')
  if (matrix || defined || shown) return ['four', 'qr', 'norm', 'elim', 'equiv']
  // 作用素ノルム・条件数の行（文書 33 の TS3）: 専用の名前でも、定義 sup_{‖v‖=1} ‖Av‖ でも、計算エンジンが見つけて空の絵を重ねる。
  // Ax = b と、ベクトルを渡す関数の定義 f(v) = Av は違う
  return chosen && !/x *= *b|^[^（]+ の定義（(?:行列|ベクトル)を渡して使います）/.test(item.kind ?? '') ? ['norm'] : kept(item)
}

/** 絵を入れたまま誤りになった行（スライダーで逆行列が無くなった ‖A‖‖A⁻¹‖ など）でも、切れるように出しておく */
const kept = (item: Row): MatrixView[] => {
  const v = item.view?.[MATRIX_VIEW]
  return v === 'norm' || v === 'elim' || v === 'equiv' ? [v] : []
}

/** 今の図が方程式 Ax = b の図か */
export function isEquationFigure(item: Row): boolean {
  return item.scene?.feature === 'subspaces' && /x = b/.test(item.kind ?? '')
}

/** 見せ方を選ばなくても、いつも掃き出しの図になる行か: 右に並べた [A∣b]・分解の行 PA = LU・plu(A) */
export function fixedElimination(item: Row): boolean {
  return item.scene?.feature === 'elimination' && (/^\[.*\\mid/.test(bare(item.latex)) || /分解|^成り立/.test(item.kind ?? ''))
}

/** 見せ方を選ばなくても、いつも条件の答えになる行か: A は可逆・A⁻¹ ∈ ℤ²ˣ² */
export function fixedConditions(item: Row): boolean {
  return item.scene?.feature === 'conditions' && /^(?:成り立|決められ)/.test(item.kind ?? '')
}

/** 右辺のある行（連立方程式）か: Ax = b・1 次式の連立・[A∣b] */
export const isAugmented = (item: Row): boolean => isMatrixEquation(item) || isLinearSystem(item) || UNKNOWN.test(bare(item.latex)) || /\\mid/.test(item.latex)

/** 決めていないベクトル x の方程式 Ax = b の行か（今の図が解の図か、掃き出しの図） */
function isMatrixEquation(item: Row): boolean {
  if (item.error || !/(?:x|\\(?:vec|mathbf)\{x\}) ?=[^=]+$/.test(bare(item.latex))) return false
  return isEquationFigure(item) || item.scene?.feature === 'elimination'
}

/** 1 次式だけの連立 x + 2y = 3, 2x − y = 1 の行か */
export function isLinearSystem(item: Row): boolean {
  if (item.error || (item.scene && item.scene.feature !== 'elimination')) return false
  const text = bare(item.latex).replace(/\\frac/g, '').replace(/\\(?:begin|end)\{(?:cases|aligned|array)\}|\\cdot/g, '')
  if ((text.match(/=/g) ?? []).length < 2 || !/^連立方程式|の掃き出し/.test(item.kind ?? '')) return false
  // べき・関数・座標どうしの積・行列があれば、1 次式でない（違っていても、計算エンジンが今までの図を描く）
  return !/[\^()[\]<>]|\\[a-zA-Z]+|[xyz] ?[xyz]/.test(text.replace(/\\\\/g, ','))
}
