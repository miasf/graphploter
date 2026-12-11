// persist.ts のテスト（保存データ・共有リンクの 2D の画面。文書 10 の VW4）。実行: npm test
import { decodeState, drawableDomain, encodeState, isState, type SavedState } from './persist.ts'
import { loadGraph, saveGraph, useStore } from './library.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const mem = new Map<string, string>()
useStore({ getItem: (k) => mem.get(k) ?? null, setItem: (k, v) => void mem.set(k, v), removeItem: (k) => void mem.delete(k) })

const base = (): SavedState =>
  ({
    version: 1,
    title: '円',
    items: [{ latex: 'x^2+y^2=4' }],
    domain: { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 },
    resolution: 150,
    implicitResolution: 200,
    perspective: 30,
    dark: false,
    space: { dims: 3, axes: [0, 1, 2], slice: [0, 0, 0], ranges: [null, null, null], rotation: [0, 0, 0], center: [0, 0, 0], perspective: 0, flatPlane: 2, flatPos: [0, 0, 0] },
    flat: true,
  }) as unknown as SavedState

// 拡大・移動した 2D の画面（最後の桁まで残ることを見るため、2 進で切りのよくない数）
const view = { cx: 1.9937718294715, cy: -0.0123456789012345, height: 0.0213370000000001 }

{
  // 共有リンク: 圧縮して戻すと、2D の画面がビットまで同じ
  const s = { ...base(), view2d: { ...view } }
  const back = await decodeState(await encodeState(s))
  ok(isState(back), '共有リンクの状態')
  check((back as SavedState).view2d, view)
  ok((back as SavedState).view2d!.cx === view.cx && (back as SavedState).view2d!.height === view.height, 'ビットまで同じ')

  // ブラウザへの保存（一覧）でも同じ
  ok(saveGraph('g1', s), '保存')
  const loaded = loadGraph('g1')
  ok(isState(loaded), '保存した状態')
  check((loaded as SavedState).view2d, view)

  // 古い保存データ・古い共有リンク（view2d なし）: そのまま開け、view2d は無い（設定の箱の長方形で開く）
  const old = base()
  const oldBack = await decodeState(await encodeState(old))
  ok(isState(oldBack), '古い共有リンク')
  ok(!('view2d' in (oldBack as object)), '古いデータに view2d が足されない')
  check(oldBack, old)

  // 壊れた view2d は捨てて、ほかは開く（共有リンクは外から来る）
  for (const bad of [{ cx: 1, cy: 2 }, { cx: 1, cy: 2, height: 0 }, { cx: 'a', cy: 2, height: 1 }, null, 'x', [1, 2, 3]]) {
    const t = { ...base(), view2d: bad } as unknown
    ok(isState(t), `壊れた view2d でも開く ${JSON.stringify(bad)}`)
    ok(!('view2d' in (t as object)), `壊れた view2d は捨てる ${JSON.stringify(bad)}`)
    check((t as SavedState).items.length, 1)
  }
  // 余計な欄は落とす
  const extra = { ...base(), view2d: { cx: 1, cy: 2, height: 3, zoom: 9 } } as unknown
  ok(isState(extra), '余計な欄')
  check((extra as SavedState).view2d, { cx: 1, cy: 2, height: 3 })

  // どこの断面かの小さな図を畳んだ（SL7）: 共有リンクを往復しても残る。壊れた値は捨てる（開く）
  const folded = await decodeState(await encodeState({ ...base(), sliceInset: false }))
  ok(isState(folded) && (folded as SavedState).sliceInset === false, '畳んだ図')
  for (const bad of ['no', 0, null, {}]) {
    const t = { ...base(), sliceInset: bad } as unknown
    ok(isState(t) && !('sliceInset' in (t as object) && typeof (t as SavedState).sliceInset !== 'boolean'), `壊れた sliceInset ${JSON.stringify(bad)}`)
  }

  // 描き方（文書 16 の AC3）: 外側の境界は共有リンク・保存を往復しても残る。edges・layers もそのまま。知らない値は捨てる（標本の面で開く）
  const drawn = { ...base(), items: [{ latex: 'a', apparent: 'outline' }, { latex: 'b', edges: true, layers: 3 }, { latex: 'c', apparent: 'cut' }, { latex: 'd', apparent: 'section' }] } as unknown as SavedState
  const drawnBack = (await decodeState(await encodeState(drawn))) as SavedState
  ok(isState(drawnBack), '描き方の共有リンク')
  check(drawnBack.items, [{ latex: 'a', apparent: 'outline' }, { latex: 'b', edges: true, layers: 3 }, { latex: 'c' }, { latex: 'd', apparent: 'section' }])
  // 媒介変数 3 つの立体の外側の境界（AC6）も残る
  const solid = { ...base(), items: [{ latex: '\\left(t_1,t_2,t_3^2\\right)', apparent: 'outline' }] } as unknown as SavedState
  const solidBack = (await decodeState(await encodeState(solid))) as SavedState
  ok(isState(solidBack), '立体の描き方の共有リンク')
  check(solidBack.items, solid.items)

  // 描ける表示範囲（#268）: 端が 10³⁸ 未満。10²⁰⁰・10³⁰⁸ は描けない（共有リンクは既定の範囲で開く）
  const box = { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 }
  ok(drawableDomain(box), '既定の範囲は描ける')
  ok(drawableDomain({ ...box, xmax: 1e37 }), '10³⁷ は描ける')
  ok(!drawableDomain({ ...box, xmax: 1e200 }), '10²⁰⁰ は描けない')
  ok(!drawableDomain({ ...box, zmin: -1e308 }), '−10³⁰⁸ は描けない')

  console.log('persist.test.ts: ok')
}
