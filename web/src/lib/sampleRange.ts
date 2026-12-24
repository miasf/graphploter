// サンプルを開いたとき、表示範囲を例に合わせるか、今のままにするか（文書 38 の D9）
import type { SampleView } from './samples.ts'

export interface Screen { xmin: number; xmax: number; ymin: number; ymax: number }
export interface Box extends Screen { zmin: number; zmax: number }

/** 今のままにするのは、例の範囲が画面のこの割合より大きいときだけ（それより小さいと、何の図か見えない） */
const SMALLEST = { flat: 0.35, solid: 0.5 }
/** はみ出しと見なさない、画面の幅に対する割合 */
const SLACK = 0.05

/** 例の決める表示範囲 */
export function sampleBox(view: Pick<SampleView, 'half' | 'xy'>): Box {
  const h = view.half
  const [xmin, xmax, ymin, ymax] = view.xy ?? [-h, h, -h, h]
  return { xmin, xmax, ymin, ymax, zmin: -h, zmax: h }
}

/** 例の範囲 want が、今見えている範囲に収まり、小さくなりすぎないか（2D の画面には縦の範囲 z が無いので見ない） */
export function fitsNow(want: Box, seen: Screen | Box): boolean {
  const spans: [number, number, number, number][] = [[want.xmin, want.xmax, seen.xmin, seen.xmax], [want.ymin, want.ymax, seen.ymin, seen.ymax]]
  if ('zmin' in seen) spans.push([want.zmin, want.zmax, seen.zmin, seen.zmax])
  if (!spans.every(([a, b, lo, hi]) => a >= lo - SLACK * (hi - lo) && b <= hi + SLACK * (hi - lo))) return false
  // 3D の箱はいちばん長い辺で写る大きさが決まる。2D の画面は、入る向きのうち大きいほう
  if ('zmin' in seen) return Math.max(...spans.map(([a, b]) => b - a)) / Math.max(...spans.map(([, , lo, hi]) => hi - lo)) >= SMALLEST.solid
  return Math.max(...spans.map(([a, b, lo, hi]) => (b - a) / (hi - lo))) >= SMALLEST.flat
}
