// 選んだ元（代表点）の取り方: 今どれかが分かること（2026-12-23 の利用者の依頼）
import { chooseRule, currentRule, definedElsewhere, isRuleAction, MAIN_RULES, OTHER_RULES, ruleNow } from './views/choiceRule.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`NG: ${name}\n  期待: ${JSON.stringify(want)}\n  実際: ${JSON.stringify(got)}`)
}
const at = (view?: Record<string, string | number | boolean>) => ({ view })

check('決めていなければ「手で動かす」', currentRule(at()).label, '手で動かす')
check('昔の値 hand も同じ', currentRule(at({ pick: 'hand' })).label, '手で動かす')
check('どの取り方も、今の文に自分の名前が出る', [...MAIN_RULES, ...OTHER_RULES].filter((r) => !ruleNow(at({ pick: r.key }), true).startsWith(`今は「${r.label}」: `)).map((r) => r.key), [])
check('小区間ごと・1 つの集合', [ruleNow(at({ pick: 'left' }), true), ruleNow(at({ pick: 'left' }), false)], ['今は「左端」: 各小区間の左の端', '今は「左端」: 集合の左の端'])
check('割合は数も出す', ruleNow(at({ pick: 'share', share: 0.3 }), true), '今は「割合 θ」: 左端から θ = 0.3 の所（⚙ で変える）')
check('最大は関数も出す', ruleNow(at({ pick: 'max', by: 'f' }), true), '今は「関数が最大」: f が最大の所')
check('押すと変わる', chooseRule(at(), 'left'), { pick: 'left' })
check('乱数は、はじめは選ぶ・もう一度で引き直す', [chooseRule(at(), 'random'), chooseRule(at({ pick: 'random', seed: 4 }), 'random')], [{ pick: 'random' }, { seed: 5 }])
check('「自分で決める」は「ほか」に入れず、いつも出す', [MAIN_RULES, OTHER_RULES].map((l) => l.some((r) => r.key === 'own')), [true, false])
check('別の行で決まっているか', [definedElsewhere([{ label: '自分で決める', set: ['pick', 'own'] }]), definedElsewhere([{ label: '左端', set: ['pick', 'left'] }, { label: '自分で決める', set: ['pick', 'own'] }]), definedElsewhere([])], [true, false, false])
check('ほかのボタンは取り方でない', [isRuleAction({ label: '左端', set: ['pick', 'left'] }), isRuleAction({ label: '乱数', set: ['seed', '2'] }), isRuleAction({ label: 'スライダーにする', rows: ['c=1'] })], [true, true, false])

if (failed) throw new Error(`${failed} 件失敗`)
console.log('choiceRule.ts: すべて成功')
