// exactReserve.ts のテスト（常微分方程式の行の厳密解の式の高さを先に取る）。実行: npm test
import { exactGhosts, nextExactReserve } from './exactReserve.ts'
import type { ExactState } from './types'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const found: ExactState = { kind: 'found', latex: 'x=C_1', inputLatex: 'x=C_1', engine: '', approx: [Number.NaN, Number.NaN], digits: '', addable: false, equation: true }
const ode = "x'=y,\\ y'=-qx+py"
const kind = '常微分方程式の解曲線（25 本）'
const row = (patch: Partial<Parameters<typeof nextExactReserve>[1]> = {}) => ({ latex: ode, kind, usedParams: ['p', 'q'], exact: found, drawn: false, ...patch })

// スライダーを使う常微分方程式の行で一般解が出たら覚える。描いた厳密解の行が出たらそれも
const first = nextExactReserve(null, row())
check('一般解が出たら覚える', first, { latex: ode, drawn: false })
const drawn = nextExactReserve(first, row({ drawn: true }))
check('描いた式も', drawn, { latex: ode, drawn: true })
// 厳密値が消えている間（スライダーを動かしている間）・見つからない間も、同じ式なら保つ
check('消えている間も保つ', nextExactReserve(drawn, row({ exact: undefined, drawn: false })), drawn)
check('計算中も保つ', nextExactReserve(drawn, row({ exact: { kind: 'computing' } })), drawn)
check('描いた式が消えても保つ', nextExactReserve(drawn, row({ drawn: false })), drawn)
check('同じなら同じ物', nextExactReserve(drawn, row({ drawn: true })) === drawn, true)
// 式を書き換えたら忘れる（次に出るまで写しを置かない）
check('式を書き換えたら忘れる', nextExactReserve(drawn, row({ latex: "x'=2y", exact: undefined })), null)
// スライダーを使わない行・常微分方程式でない行は覚えない（ふつうの行は間延びさせない）
check('スライダーを使わない行', nextExactReserve(null, row({ usedParams: [] })), null)
check('常微分方程式でない行', nextExactReserve(null, row({ kind: '点' })), null)
// 写しは 2 つ（実数の固有値・複素数の固有値）。描いた式の行は覚えたときだけ
check('写しの数', exactGhosts(true).length, 2)
check('描いた式の写し', exactGhosts(true).every((g) => g.drawn.length > 0) && exactGhosts(false).every((g) => g.drawn.length === 0), true)
check('写しは「行に追加」を出さない', exactGhosts(true).every((g) => g.exact.kind === 'found' && !g.exact.addable), true)

if (failures > 0) throw new Error(`exactReserve.test.ts: ${failures} 件 NG`)
console.log('exactReserve.test.ts: 全部 OK')
