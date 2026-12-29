// べき級数の収束円と部分和（文書 33 の TS4）の ⚙ を出す行の見分け。画面を使わない計算だけ（テストする）。
// 絵・判定は計算エンジン（core/src/views/disc.rs）
import type { PlotItem } from '../types'

/** 入り切りの鍵（item.view） */
export const DISC_ON = 'pscircle'
/** 項の数の既定（core と同じ） */
export const DISC_TERMS = 8

/** 見る所（item.view.psplane。空は自動: 文字が z・w・ζ か、式に i があれば複素平面） */
export const PLACES: readonly (readonly [string, string])[] = [
  ['', '自動（z・w・ζ は複素平面）'],
  ['complex', '複素平面'],
  ['real', '数直線'],
]

/** 数直線の見方で描く曲線（item.view.psdraw。空は両方） */
export const DRAWS: readonly (readonly [string, string])[] = [
  ['', '和と部分和を重ねる'],
  ['sum', '和だけ（収束する範囲）'],
  ['partial', '部分和 S_N だけ（どこでも）'],
]

type Row = Pick<PlotItem, 'latex' | 'kind' | 'param'> & { view?: PlotItem['view']; scene?: PlotItem['scene'] }

/** 入れた行の絵が、複素平面の見方か（まだ計算していなければ、複素平面とみなす） */
export function onPlane(item: Row): boolean {
  if (item.view?.psplane === 'complex') return true
  // 数直線の見方の絵には、部分和の曲線がある
  if (item.view?.psplane === 'real' && item.view?.psdraw) return false
  return item.scene?.feature ? !item.scene.lines.some((l) => l.name === '部分和 S_N' || l.name === '収束する区間') : !/^\s*y\s*=/.test(item.latex)
}

/** 番号のべき（`x^n`・`\left(z-1\right)^{2n+1}`・`x^{n!}`）があるか。`2^n`・`(-1)^n`・`n^n` は数えない */
function hasPower(body: string, k: string): boolean {
  const plain = body.replace(/\(-?\d+\)\^(?:\{[^{}]*\}|\w)/g, ' ')
  const power = new RegExp(`([A-Za-z]|\\\\zeta|\\)|\\||\\})\\^(?:${k}|\\{[^{}]*${k}(?:[^{}]|\\{[^{}]*\\})*\\})`, 'g')
  return [...plain.matchAll(power)].some((m) => m[1] !== k)
}

/** べき級数の行か（⚙ を入れる前から出す。誤りの行・集合の行にも） */
export function isPowerSeries(item: Row): boolean {
  if (item.param) return false
  if (item.view?.[DISC_ON] === true) return true
  const text = item.latex.replace(/\\(?:left|right|displaystyle|limits)(?![a-zA-Z])|\\[,;! ]|\s+/g, '')
  // 1 + x + x² + ⋯ は、計算エンジンが級数と読んだとき
  if (/\\(?:cdots|ldots|dots)(?![a-z])/.test(text)) return /Σ の収束する範囲は/.test(item.kind ?? '')
  // Σ の下に番号だけ（計算エンジンは 0 か 1 から ∞ までと読む。core/src/textbook/unranged.rs）。添字 a_n のある式・縮約は数えない
  const bare = /\\sum_(?:\{([A-Za-z])\}|([A-Za-z]))(?!\^)/.exec(text)
  if (bare) {
    const rest = text.slice(bare.index + bare[0].length)
    return !rest.includes('_') && hasPower(rest, bare[1] ?? bare[2])
  }
  const sum = /\\sum_(?:\{([A-Za-z])=[^{}]*\}|([A-Za-z])=\w)\^(?:\{\\infty\}|\\infty|\{?[A-Z]\}?)/.exec(text)
  if (!sum) return false
  // 上の端が N なら、N → ∞ の極限
  if (!/\\infty\}?$/.test(sum[0]) && !/\\lim_\{[A-Z]\\(?:to|rightarrow)\\infty\}\\sum/.test(text)) return false
  return hasPower(text.slice(sum.index + sum[0].length), sum[1] ?? sum[2])
}
