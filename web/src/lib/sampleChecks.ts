// 組み込み・自分のサンプルに共通のテスト。計算エンジンに渡す文字列を作れること。
import { latexToText } from './latex.ts'
import type { Sample } from './samples'

export function checkSample(sample: Sample) {
  if (!sample.label.trim() || !sample.items.length) throw Error('名前か式のないサンプル')
  for (const row of sample.items) {
    if (!row.latex.trim()) throw Error(sample.label + ' に空の式があります')
    latexToText(row.latex)
  }
}
