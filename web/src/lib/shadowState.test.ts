// 射影と断面の札の、保存する状態（shadowState.ts）のテスト。実行: npm test -- shadowState
import { savedShadow, type ShadowState } from './shadowState.ts'

let failed = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`NG ${name}: ${JSON.stringify(got)}（答えは ${JSON.stringify(want)}）`)
  }
}
const full: ShadowState = { open: true, normal: [1, 0, 0, 1], cut: 0.25, squash: [3, 4], pick: { point: [0.5, 0, -1], source: 'x+w=1', axes: [0, 1, 2] } }
check('そのまま戻る', savedShadow(JSON.parse(JSON.stringify(full))), full)
check('古い保存データ', savedShadow(undefined), undefined)
check('空', savedShadow({}), undefined)
check('一部だけ', savedShadow({ cut: 0 }), { cut: 0 })
check('壊れた所だけ捨てる', savedShadow({ open: 'yes', normal: [1, null, 0, 1], cut: 1e300, squash: [3, 3], pick: { point: [1, 2], source: 'x', axes: [0, 1, 2] } }), undefined)
check('向きが 0', savedShadow({ open: true, normal: [0, 0, 0, 0] }), { open: true })
check('座標の番号の外', savedShadow({ squash: [12], pick: { point: [0, 0, 0], source: 'x', axes: [0, 1, 11] } }), undefined)
if (failed > 0) throw new Error(`${failed} 件`)
console.log('ok')
