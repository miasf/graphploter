// 組み込み・自分のサンプルに共通のテスト。計算エンジンに渡す文字列を作れること。
import { booleanLatex, isBooleanNotation, latexToText } from './latex.ts'
import type { Sample, SampleItem } from './samples'

/**
 * サンプルの行を、画面（App.svelte の計算の依頼）と同じ読み方で計算エンジンの文にする。
 * ⚙「ブール代数として読む」の行と、⚙ が無くても自動で読む Σm・ΠM の行は、命令の形（minterms・dontcare）にしてから変換する（文書 9 の BL1）
 */
export function sampleRowText(row: SampleItem): string {
  return latexToText(row.options?.boolean || isBooleanNotation(row.latex) ? booleanLatex(row.latex) : row.latex)
}

export function checkSample(sample: Sample) {
  if (!sample.label.trim() || !sample.items.length) throw Error('名前か式のないサンプル')
  for (const row of sample.items) {
    if (!row.latex.trim()) throw Error(sample.label + ' に空の式があります')
    sampleRowText(row)
  }
}
