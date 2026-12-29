// サンプルの説明の文（文書 38 の SG5）。サンプルの題 → 文の表を分野ごとのファイルに置き、開くときに引く。
// サンプルのファイルには書かない（分け直しの担当と同じ行を触らないため）。題を変えたら、この表の題も直す（sampleNotes.test.ts が落ちる）。
//
// 書き方: 3 行・120 字くらいまで。1 行目 = 何の図か、2 行目 = どこを動かすと何が変わるか、3 行目 = なぜか（または確かめ方）。
// 3 行目は、式の後ろの行に分けて置く（3 行を上に置くと、幅 390 の画面で初めの式が外へ出るため）。はじめの 2 行は、幅 390 で 5 行に折れるまで。
// 数・動きは、その例を本当に動かして確かめてから書く。スライダーは「スライダー $a$」と書く（名前がその例にあるかをテストが見る）。
import type { Sample, SampleItem } from '../../samples'
import { sampleNote } from '../../noteText.ts'
import { NOTES as GRAPHS } from './graphs.ts'
import { NOTES as EXPRESSIONS } from './expressions.ts'
import { NOTES as ANALYSIS } from './analysis.ts'
import { NOTES as GEOMETRY } from './geometry.ts'
import { NOTES as EQUATIONS } from './equations.ts'
import { NOTES as APPLIED } from './applied.ts'
import { NOTES as COMPLEX } from './complex.ts'
import { NOTES as DIMENSIONS } from './dimensions.ts'
import { NOTES as DECLARED } from './declared.ts'
import { NOTES as PLAIN } from './plain.ts'
import { NOTES as TITLED } from './titled.ts'

/** 1 つの例の説明: サンプルの題・一番上の文・式の間の文（何番目の式（items の 0 から）の前に置くか → 文） */
export type NoteEntry = readonly [label: string, top: string, before?: Readonly<Record<number, string>>]

/** 分野ごとの表 */
export const NOTE_FIELDS: Readonly<Record<string, readonly NoteEntry[]>> = {
  グラフと座標: GRAPHS,
  式と計算: EXPRESSIONS,
  解析: ANALYSIS,
  幾何と位相: GEOMETRY,
  微分方程式と力学系: EQUATIONS,
  物理と応用: APPLIED,
  複素解析とフラクタル: COMPLEX,
  高次元: DIMENSIONS,
  新しい書き方: DECLARED,
  やさしい説明: PLAIN,
  題の説明: TITLED,
}

const table = new Map(Object.values(NOTE_FIELDS).flatMap((list) => list.map((e) => [e[0], e] as const)))

/**
 * サンプルを開いたとき、式の一番上に置く文（空なら置かない）と、足す行の前に置く文。
 * 表の文は、はじめの 2 行を一番上に、3 行目から後を最後の式の後ろ（`after`）に置く。
 * 一番上の文の順番は、`sample.note` → 表 → 題から作る文。`builtin` でない例（自分のサンプル）は、題が同じでも表を引かない。
 * 例の行の中にメモの行（options.note）があれば、題から作る文は足さない（保存した説明と二重になるため）。
 * `adding` は本当に足す行（すでにあるパラメータは足さない）。足さない行の前の文は、その次に足す行の前へ移す
 */
export function sampleNotes(sample: Sample, builtin: boolean, adding: readonly SampleItem[]): { top: string; before: Map<SampleItem, string>; after: string } {
  const entry = builtin ? table.get(sample.label) : undefined
  const ownRows = sample.items.some((si) => si.options?.note !== undefined)
  const lines = sample.note === undefined ? (entry?.[1].split('\n') ?? []) : []
  const top = sample.note ?? (entry ? lines.slice(0, 2).join('\n') : undefined) ?? (ownRows ? '' : sampleNote(sample.label))
  const before = new Map<SampleItem, string>()
  let waiting: string[] = []
  sample.items.forEach((si, k) => {
    const text = entry?.[2]?.[k]
    if (text) waiting.push(text)
    if (waiting.length === 0 || !adding.includes(si)) return
    before.set(si, waiting.join('\n'))
    waiting = []
  })
  return { top, before, after: lines.slice(2).join('\n') }
}
