import { limitSideShown } from './limitExact.ts'
import type { ExactState, LimitBehavior } from './types.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

const found = (re: number, im = 0): ExactState => ({ kind: 'found', latex: '', inputLatex: '', engine: '', approx: [re, im], digits: '', addable: false })
const finite = (value: number): LimitBehavior => ({ kind: 'finite', value })
const unknown: LimitBehavior = { kind: 'unknown' }

check('決まらない側は、厳密な値を出す', limitSideShown(unknown, found(4 / Math.E)), { behavior: finite(4 / Math.E), exact: true, clash: false })
check('同じ値なら、数値の判定のまま', limitSideShown(finite(1.471518), found(4 / Math.E)), { behavior: finite(1.471518), exact: false, clash: false })
check('違う値は、隠さず食い違い', limitSideShown(finite(1.3), found(4 / Math.E)), { behavior: finite(1.3), exact: false, clash: true })
check('発散と有限の値も食い違い', limitSideShown({ kind: 'infinite', value: Infinity }, found(2)), { behavior: { kind: 'infinite', value: null }, exact: false, clash: true })
check('振動と有限の値も食い違い', limitSideShown({ kind: 'oscillating' }, found(2)), { behavior: { kind: 'oscillating' }, exact: false, clash: true })
check('厳密な値が無ければ、判定できないまま', limitSideShown(unknown, undefined), { behavior: unknown, exact: false, clash: false })
check('探しても無かったときも同じ', limitSideShown(unknown, { kind: 'notFound', reason: '' }), { behavior: unknown, exact: false, clash: false })
check('推定だけの値は使わない', limitSideShown(unknown, { kind: 'guess', latex: '', inputLatex: '', engine: '', approx: [2, 0], digits: '' }), { behavior: unknown, exact: false, clash: false })
check('複素数の値は出さない', limitSideShown(unknown, found(0, 1)), { behavior: unknown, exact: false, clash: false })

if (failed > 0) throw new Error(`${failed} 件失敗`)
console.log('limitExact: 全部通った')
