// exactReserve.ts のテスト（常微分方程式の行の厳密解の式の高さを先に取る）。実行: npm test
import { exactGhosts, nextExactReserve, nextValueReserve } from './exactReserve.ts'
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

// ---- パラメータを使う行の値の行と厳密値（#281）----
const point = '\\left(p,q\\right)'
const pointExact: ExactState = { kind: 'found', latex: '\\left(0.5,2\\right)', inputLatex: '\\left(0.5,2\\right)', engine: '', approx: [Number.NaN, Number.NaN], digits: '', addable: false }
const v1 = { relation: '=', text: '(0.5, 2)' }
const v2 = { relation: '=', text: '(1.13, 2)' }
const prow = (patch: Partial<Parameters<typeof nextValueReserve>[1]> = {}) => ({ latex: point, usedParams: ['p', 'q'], exact: pointExact, value: v1, ...patch })
// 止まっている間: 厳密値と（隠れている）値の両方を覚える
const stopped = nextValueReserve(null, prow())
check('止まっている間は両方', stopped, { latex: point, exact: pointExact, value: v1 })
// 動かしている間（厳密値が消える）: 最後の厳密値を保ち、値は今のもの
const moving = nextValueReserve(stopped, prow({ exact: undefined, value: v2 }))
check('動かしている間も厳密値を保つ', moving, { latex: point, exact: pointExact, value: v2 })
check('計算中も厳密値を保つ', nextValueReserve(moving, prow({ exact: { kind: 'computing' }, value: v2 }))?.exact, pointExact)
check('同じなら同じ物', nextValueReserve(moving, prow({ exact: undefined, value: v2 })) === moving, true)
// 値が無い間も前の値を保つ
check('値が無い間も保つ', nextValueReserve(moving, prow({ exact: undefined, value: null }))?.value, v2)
// 動かす前に厳密値がまだ無い（開いた直後）: 値だけ
check('厳密値がまだ無い', nextValueReserve(null, prow({ exact: undefined })), { latex: point, exact: null, value: v1 })
// 式を書き換えたら忘れる。パラメータを使わない行は覚えない。どちらも無ければ覚えない
check('式を書き換えたら前の厳密値を忘れる', nextValueReserve(moving, prow({ latex: '\\left(p,2q\\right)', exact: undefined }))?.exact, null)
check('パラメータを使わない行', nextValueReserve(null, prow({ usedParams: [] })), null)
check('値も厳密値も無い', nextValueReserve(null, prow({ exact: undefined, value: null })), null)
// 常微分方程式の厳密解（equation）は exactReserve の写しで取る
check('常微分方程式の厳密解は覚えない', nextValueReserve(null, prow({ exact: found, value: null })), null)

if (failures > 0) throw new Error(`exactReserve.test.ts: ${failures} 件 NG`)
console.log('exactReserve.test.ts: 全部 OK')
