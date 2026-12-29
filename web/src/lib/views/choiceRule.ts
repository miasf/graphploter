// 選んだ元（代表点）の「取り方」の並び（文書 28 の 2.3）: 式の下のボタンと ⚙ の両方が使う。鍵は item.view の pick（core/src/views/choice.rs の Rule と同じ）
import type { PlotItem } from '../types'
import type { SceneAction } from './scene'

export interface ChoiceRule {
  key: string
  /** ボタンの文 */
  label: string
  /** 今どうなっているかの文（each は「各小区間の」か「集合の」） */
  now: (each: string, view: Record<string, unknown>) => string
}

const number = (v: unknown, usual: number) => (Number.isFinite(Number(v ?? usual)) ? Number(v ?? usual) : usual)
const best = (word: string) => (_: string, view: Record<string, unknown>) =>
  String(view.by ?? '').trim() ? `${view.by} が${word}の所` : `⚙ で関数を書くと、その${word}の所`

/** いつも出すボタン */
export const MAIN_RULES: ChoiceRule[] = [
  { key: 'left', label: '左端', now: (each) => `${each}左の端` },
  { key: 'middle', label: '真ん中', now: (each) => `${each}真ん中` },
  { key: 'right', label: '右端', now: (each) => `${each}右の端` },
  { key: 'random', label: '乱数', now: () => 'ランダムな点（もう一度押すと選び直す）' },
  { key: 'hand', label: '手で動かす', now: () => '図の点をつかんで動かせます（初めは真ん中）' },
  { key: 'own', label: '自分で決める', now: () => '別の行に書いた式のとおり（まだ書いていなければ、上の説明のように書いてください）' },
  { key: 'any', label: '任意', now: () => '1 つに決めず、すべての取り方の範囲を見る' },
]

/** 「ほか」にまとめる取り方 */
export const OTHER_RULES: ChoiceRule[] = [
  { key: 'share', label: '割合 θ', now: (_, view) => `左端から θ = ${number(view.share, 0.5)} の所（⚙ で変える）` },
  { key: 'max', label: '関数が最大', now: best('最大') },
  { key: 'min', label: '関数が最小', now: best('最小') },
  { key: 'rational', label: '有理数から', now: () => '有理数の点' },
  { key: 'irrational', label: '無理数から', now: () => '無理数の点' },
]

/** 今の取り方（決めていなければ「手で動かす」） */
export function currentRule(item: Pick<PlotItem, 'view'>): ChoiceRule {
  const pick = String(item.view?.pick ?? '')
  return [...MAIN_RULES, ...OTHER_RULES].find((r) => r.key === pick) ?? MAIN_RULES.find((r) => r.key === 'hand')!
}

/** 別の行の式で決まっているか（計算エンジンは「自分で決める」だけを送る。ボタンの選び方より、式が勝つ） */
export const definedElsewhere = (rules: SceneAction[]): boolean => rules.length === 1 && 'set' in rules[0] && rules[0].set[1] === 'own'
export const DEFINED_NOW = '今は「自分で決める」: 別の行の式のとおり（その行を消すと、ほかの取り方も選べます）'

/** 取り方のボタンか（計算エンジンの送る並びから外して、まとめて出す） */
export const isRuleAction = (a: SceneAction): boolean => 'set' in a && (a.set[0] === 'pick' || (a.set[0] === 'seed' && a.label === '乱数'))

/** ボタンを押したときに書き換える値。乱数をもう一度押したら引き直す */
export function chooseRule(item: Pick<PlotItem, 'view'>, key: string): Record<string, string | number> {
  if (key === 'random' && currentRule(item).key === 'random') return { seed: number(item.view?.seed, 1) + 1 }
  return { pick: key }
}

/** 今の取り方の 1 行 */
export function ruleNow(item: Pick<PlotItem, 'view'>, numbered: boolean): string {
  const r = currentRule(item)
  return `今は「${r.label}」: ${r.now(numbered ? '各小区間の' : '集合の', (item.view ?? {}) as Record<string, unknown>)}`
}
