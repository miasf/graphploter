// 有限和の展開を 1 項ずつ見る（core/src/views/partial_sums.rs）の、行の見分けと、係数の図の寸法。部品を使わない計算だけ（テストする）。
import type { PlotItem } from '../types'
import { part, type SceneData, type SceneImage } from './scene.ts'

/** 本体に描くものの鍵（item.view）。空なら、展開として見ていない */
export const EXPAND = 'exMode'

/** 本体の図の選び方（どれも、同じ行の同じ位置に描く） */
export const EXPAND_MODES: readonly (readonly [string, string])[] = [
  ['sum', '足した所まで'],
  ['term', '選んだ 1 項'],
  ['of', '元の式'],
  ['rest', '元の式 − 足した所まで'],
]

/** 2 つの番号の、足す範囲の形 */
export const EXPAND_SHAPES: readonly (readonly [string, string])[] = [
  ['', '四角 |k| ≤ N, |l| ≤ N'],
  ['disc', '円 k² + l² ≤ N²'],
  ['diamond', 'ひし形 |k| + |l| ≤ N'],
]

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param' | 'value'> & { view?: PlotItem['view'] }

/** 番号の有限和で描いた曲線・曲面の行か（⚙ を入れる前から出す） */
export function isPartialSum(item: Row): boolean {
  if (item.param) return false
  if (item.view?.[EXPAND]) return true
  if (item.error || item.value) return false
  if (!/^(?:.* の定義（)?(?:[yz] (?:= [^（）]*\(|の値で塗り分)|媒介変数表示の(?:曲線|曲面)|曲線|曲面)/.test(item.kind ?? '')) return false
  const text = item.latex.replace(/\\(?:left|right|displaystyle|limits)(?![a-zA-Z])|\\[,;! ]/g, '').replace(/(\\[a-zA-Z]+)\s+(?=[a-zA-Z])/g, '$1{}').replace(/\s+/g, '')
  // z = S_N(x, y): 右辺が、番号の付いた部分和の名前だけ
  if (/^[yz]=[A-Za-z]_(?:\w|\{\w+\})\(x(?:,y)?\)$/.test(text)) return true
  const sum = /\\sum_(?:\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}|\w=\w)(?:\^(?:\{([^{}]*(?:\{[^{}]*\}[^{}]*)*)\}|(\\?\w+)))?/.exec(text)
  if (!sum || /\\infty/.test(sum[0])) return false
  // 積分・極限の中の和ではなく、項に座標か媒介変数がある
  const before = text.slice(0, sum.index)
  const body = text.slice(sum.index + sum[0].length).replace(/\\[a-zA-Z]+/g, ' ')
  return !/\\(?:int|lim|iint|oint)(?![a-z])/.test(before) && /[xytuvr]/.test(body)
}

/** 展開の絵の、名前の図 1 枚と、その数 */
export function layer(scene: SceneData | null | undefined, name: string): { image: SceneImage; data: Float32Array } | null {
  const image = scene?.images?.find((m) => m.name === name)
  return image && scene ? { image, data: part(scene, image) } : null
}

export const PLOT_HEIGHT = 132

/** 番号 (k, l) のマス。番号 1 つなら棒 */
export interface Cell {
  k: number
  l: number
  /** 画素（左上と大きさ） */
  x: number
  y: number
  w: number
  h: number
  /** 係数の大きさか重みの、最大との比（0〜1。決まらなければ NaN） */
  share: number
  value: number
  inside: boolean
}

/** 番号 2 つの図: 正方形に近いマスを、幅 `width`・高さ PLOT_HEIGHT の枠の真ん中に */
export function latticeCells(image: SceneImage, data: Float32Array, inside: Float32Array | null, width: number): Cell[] {
  const size = Math.min(width / image.w, PLOT_HEIGHT / image.h)
  const wide = Math.min(size * 1.8, width / image.w)
  const [left, top] = [(width - wide * image.w) / 2, (PLOT_HEIGHT - size * image.h) / 2]
  const most = image.range[1] || 1
  return Array.from({ length: image.w * image.h }, (_, j) => {
    const [a, b] = [j % image.w, Math.floor(j / image.w)]
    return {
      k: Math.round(image.rect[0] + 0.5) + a,
      l: Math.round(image.rect[2] + 0.5) + b,
      x: left + a * wide,
      y: top + (image.h - 1 - b) * size,
      w: wide,
      h: size,
      share: Math.abs(data[j]) / most,
      value: data[j],
      inside: inside ? inside[j] > 0.5 : true,
    }
  })
}

/** 番号 1 つの図: 0 の線から上下に伸びる棒 */
export function bars(image: SceneImage, data: Float32Array, inside: Float32Array | null, width: number): { cells: Cell[]; zero: number } {
  const most = Math.max(Math.abs(image.range[0]), Math.abs(image.range[1])) || 1
  const signed = data.some((v) => v < 0)
  const pad = 6
  const zero = signed ? PLOT_HEIGHT / 2 : PLOT_HEIGHT - pad
  const reach = signed ? PLOT_HEIGHT / 2 - pad : PLOT_HEIGHT - 2 * pad
  const w = width / image.w
  return {
    zero,
    cells: Array.from(data, (value, j) => {
      const share = value / most
      const h = Number.isFinite(share) ? Math.abs(share) * reach : 0
      return { k: Math.round(image.rect[0] + 0.5) + j, l: 0, x: j * w, y: share < 0 ? zero : zero - h, w, h, share: Math.abs(share), value, inside: inside ? inside[j] > 0.5 : true }
    }),
  }
}
