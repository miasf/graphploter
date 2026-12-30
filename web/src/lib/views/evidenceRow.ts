// ⚙「証拠・反例」（文書 33 の TS2・文書 31 の LF5）を出す行の見分け。画面を使わない計算だけ（テストする）。
// 文の形（近づく・番号・2 点・不等式・集合・平面）を読むのは計算エンジン（core/src/views/evidence/shape.rs）
import type { PlotItem } from '../types'
import type { SceneKnob } from './scene.ts'
import { supremumKind } from './supremumRow.ts'

/** 文を調べた行（文書 31）の答え */
export const STATEMENT_KIND = /^(成り立つ（真）|成り立たない（偽）|真か偽か、|調べた \d+ 個の値では|調べた点では|見えている範囲では成り立つ)/

type Row = Pick<PlotItem, 'latex' | 'kind' | 'error' | 'param'>

/** 名前だけの文（Cont(f, 2)・P(3) ∧ ¬Q(2)）: 関係の記号が無く、名前の後ろに括弧がある */
function isNamed(latex: string): boolean {
  return /(?:\\(?:operatorname|mathrm)\{[A-Za-z]+\}|[A-Z])\s*(?:\\left)?\(/.test(latex) || /^\s*(?:\\lnot|\\neg)?\s*(?:\\(?:operatorname|mathrm)\{[A-Za-z]+\}|[A-Z])\s*$/.test(latex)
}

/** ⚙ を出す行か。答えの文は ⚙ の前後で変わらないので、入れる前と後で変わらない */
export function isEvidenceRow(item: Row): boolean {
  if (item.param || item.error || !STATEMENT_KIND.test(item.kind ?? '')) return false
  // 上限の定義の文は、⚙「上限の証拠」が同じことを見せる
  if (supremumKind(item) !== null) return false
  return /\\(?:forall|exists|nexists)(?![a-zA-Z])/.test(item.latex) || isNamed(item.latex)
}

/** 計算エンジンが読み取った名前と値（無ければ、その項目は出さない） */
export function knobOf(item: Pick<PlotItem, 'scene'>, key: string): SceneKnob | undefined {
  return item.scene?.feature === 'evidence' ? item.scene.knobs?.find((k) => k.key === key) : undefined
}
