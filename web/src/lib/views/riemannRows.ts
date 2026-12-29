// リーマン和（文書 28 の RL4）の画面側の決まり: 「∫ 積分を描く」の近似を 3 行にする・厳密値を今までどおり出す行か
import { latexToText, type RiemannMethod, type RiemannView } from '../latex.ts'
import type { SceneHead } from './scene.ts'

/** 足す行 1 つ（式と ⚙ の値） */
export interface SumRow {
  latex: string
  view?: Record<string, string>
  /** 足すときに図を隠しておくか（柱・小片を隠す、関数の面や分割の刻み） */
  hide?: boolean
}

const PICK: Partial<Record<RiemannMethod, string>> = { left: 'left', mid: 'middle', right: 'right' }

/** 使っていない名前（計算エンジンの名前と LaTeX の組の、先にあるもの） */
function unused(names: readonly [string, string][], taken: ReadonlySet<string>): string {
  return (names.find((n) => !taken.has(n[0])) ?? names[names.length - 1])[1]
}

/**
 * 積分の近似（左端・中点・右端）を、分割・代表点・リーマン和の 3 行にする。Δ・ζ がもう使われていれば、別の名前にする。
 * 台形則・シンプソン則（代表点の和でない）と、端の向きが逆の積分は null
 */
export function sumRows(view: RiemannView, method: RiemannMethod, taken: readonly string[]): SumRow[] | null {
  const pick = PICK[method]
  if (!pick || !view.parts) return null
  const names = new Set(taken)
  const deltas = Array.from({ length: names.size + 1 }, (_, k): [string, string] => [`Delta${k + 1}`, k < 9 ? `\\Delta_${k + 1}` : `\\Delta_{${k + 1}}`])
  const delta = unused([['Delta', '\\Delta'], ...deltas], names)
  const tag = unused([['zeta', '\\zeta'], ['xi', '\\xi'], ['eta', '\\eta'], ['tau', '\\tau'], ['sigma', '\\sigma']], names)
  const { lo, hi, body } = view.parts
  return [
    { latex: `${delta}=\\operatorname{partition}\\left(\\left[${lo},${hi}\\right],${view.n}\\right)` },
    // Δ が 2 つ以上あると x_k は名前がちょうど Δ の分割の点なので、選び方だけが R の分割に使われる（計算エンジンの Choices::on）
    { latex: `${tag}_k\\in\\left[x_{k-1},x_k\\right]`, view: { pick } },
    { latex: `R\\left(${body},${delta},${tag}\\right)` },
  ]
}

/**
 * 分割・代表点・リーマン和の行にできる積分か: 領域・曲線・曲面の上の積分と、2 重以上の累次積分（1 変数の定積分は「近似」の欄の [`sumRows`]）。
 * 行を作るのは計算エンジン（`askView('sumrows', '番号;使っている名前')`。core/src/views/riemann/pieces/rows.rs）で、できない形なら理由を返す
 */
export function regionSum(latex: string): boolean {
  if (!latex.includes('int')) return false
  try {
    const text = latexToText(latex)
    return text.includes('@intset(') || /@int\((?:[^()]|\([^()]*\))*\)\s*\(\s*@int\(/.test(text)
  } catch {
    return false
  }
}

/** 計算エンジンの答え（`{"rows":[{"latex","pick","hide"}],"note"}`）を、足す行と知らせに */
export function engineRows(head: Record<string, unknown>): { rows: SumRow[]; note: string } {
  const rows = (Array.isArray(head.rows) ? head.rows : []) as { latex: string; pick?: string; hide?: boolean }[]
  return { rows: rows.map((r) => ({ latex: r.latex, ...(r.pick ? { view: { pick: r.pick } } : {}), ...(r.hide ? { hide: true } : {}) })), note: typeof head.note === 'string' ? head.note : '' }
}

/**
 * 機能の絵を重ねた行でも、厳密値を今までどおり頼むか: 本来の形で書いたふつうの Σ・極限の行（分割・番号つきの名前を使わない）だけ。
 * 分割・代表点の ⚙ は厳密値の Worker に届かないので、それを使う行の厳密値は計算エンジンの注（本来の形）に出る
 */
export function keepsExact(scene: Pick<SceneHead, 'feature' | 'over'>, source: string): boolean {
  // 上積分・全変動・量が近づく極限などの値は、厳密値の道も計算できる（core/src/views/darboux.rs の exact_form・netlimit/exact.rs）
  if (scene.feature === 'netlimit' || scene.feature === 'darboux') return true
  // 大きさが文字の行列の det・階数・逆行列は、n の式が答え（core/src/family.rs の report。文書 37 の LN2）
  if (scene.feature === 'matrix_family') return true
  // 行列の行: 決めていない文字の固有多項式 χ_A(λ) と、級数・極限で書いた e^{tA}（core/src/views/matrix_values.rs）。e^{tA} だけの行の行列も
  if (scene.feature === 'matrix_values') return true
  // 不定積分 x²/2 + C と、積分定数の残る値 2 + C。等式・∈ の行は真偽だけ（右辺を x の方程式として解いた、食い違う 2 つ目の答えを出さない）
  if (scene.feature === 'antiderivatives') return !/[=∈<>≤≥]/.test(source.replace(/⦃[^⦄]*⦄/g, ''))
  // ベクトルの微分方程式の解 r(t)=(cos t, sin t) と、解の値（core/src/vector_ode.rs。文 source は、書いた式のまま）
  if (scene.feature === 'states') return /['′]|@diff\(|\(\(d/.test(source) && (/\{vec_|⟦/.test(source) || /=\s*\([^()]*(?:\([^()]*\)[^()]*)*,/.test(source))
  // 番号ごとの項に開いた行も、値は元の行と同じ（core/src/views/opened.rs）
  if (scene.feature === 'opened') return true
  if (scene.feature === 'canonical') return /^\s*(?:e\^\(|exp\b)/.test(source)
  // μ(A)・∫_A f dμ の行に重ねた絵（core/src/views/measure.rs の exact_form）。測度の定義・a.e. の行（重ねた絵ではない）には、値が無い
  if (scene.feature === 'measure') return scene.over
  // 乱数の平均・分散・共分散の値（core/src/views/random/closed.rs の exact_form）。宣言・分布の絵の行には値が無い
  if (scene.feature === 'random') return !source.includes('∼') && /(?:^|[^A-Za-z_{@])[EV]\s*[[(]|\{(?:Var|Cov|Corr|vec_[EV])\}|(?:sigma|rho)\s*(?:\^\(2\))?\s*\(|@(?:mean|var|prob)/.test(source)
  return scene.feature === 'riemann' && scene.over && !/\{Delta\}|_\(|\{partition\}|@choice|@nodes/.test(source)
}
