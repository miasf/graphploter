// 行をまたぐ結び目の図（#369）: 同じ表示の ⚙「結び目の図」の行をまとめて切る組み分け・縦の座標・1 行のときのテスト。
// 切り方そのもの（交わりの数・切れる側）は計算エンジンのテスト（core/tests/topology.rs の knot_diagram_cuts_across_rows）
import { cutAcrossRows, knotKey, type KnotCutter, type KnotRow } from './knotLinks.ts'
import type { MeshData } from './types'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

/** 平面に置いた線（縦の座標 level）のメッシュと、切る前の線（縦の座標は高さ） */
function row(key: string, points: [number, number, number][], gap: number, level = 0): KnotRow {
  const lines = Float32Array.from(points.flat())
  const positions = Float32Array.from(points.flatMap(([x, y]) => [x, y, level]))
  return { key, mesh: { positions } as MeshData, lines, gap }
}

/** 呼ばれた組を覚え、2 つ目以降の行の頭の線分を切る（NaN の点を挟む）だけの切り手（計算エンジンの代わり） */
function recorder() {
  const calls: { lens: number[]; gaps: number[] }[] = []
  const cutter: KnotCutter = (lines, lens, gaps) => {
    calls.push({ lens: [...lens], gaps: [...gaps] })
    const out: number[] = []
    const outLens: number[] = []
    let at = 0
    lens.forEach((n, k) => {
      const part = [...lines.slice(at, at + n)]
      at += n
      const cut = k === 0 ? part : [...part.slice(0, 3), NaN, NaN, NaN, ...part.slice(3)]
      out.push(...cut)
      outLens.push(cut.length)
    })
    return { positions: Float32Array.from(out), lens: Uint32Array.from(outLens) }
  }
  return { calls, cutter }
}

// 同じ表示の行が 2 つ以上なら、まとめて切った線にする（縦の座標は平面の高さ）
{
  const a = row('v', [[0, 0, 1], [1, 0, 1]], 0.2)
  const b = row('v', [[0, -1, 0], [0, 1, 0], [1, 1, 0]], 0.5)
  const { calls, cutter } = recorder()
  const out = cutAcrossRows(new Map([[1, a], [2, b]]), cutter)!
  check(calls, [{ lens: [6, 9], gaps: [0.2, 0.5] }])
  check([...out.get(1)!], [0, 0, 0, 1, 0, 0])
  check([...out.get(2)!].map((v) => (Number.isNaN(v) ? 'NaN' : v)), [0, -1, 0, 'NaN', 'NaN', 'NaN', 0, 1, 0, 1, 1, 0])
  // 計算エンジンが返したメッシュの配列は書き換えない
  check([...b.mesh.positions], [0, -1, 0, 0, 1, 0, 1, 1, 0])
}

// 平面の高さが 0 でない（基準点・切り口の位置）なら、その高さに置く
{
  const a = row('v', [[0, 0, 1], [1, 0, 1]], 0.2, 0.5)
  const b = row('v', [[0, -1, 0], [0, 1, 0]], 0.2, 0.5)
  const out = cutAcrossRows(new Map([[1, a], [2, b]]), recorder().cutter)!
  check([...out.get(2)!].filter((_, i) => i % 3 === 2).map((v) => (Number.isNaN(v) ? 'NaN' : v)), [0.5, 'NaN', 0.5])
}

// 1 つだけの行は計算エンジンのメッシュのまま（1 本の結び目の切れ目を変えない）。表示の違う行とは混ぜない
{
  const a = row('v', [[0, 0, 1], [1, 0, 1]], 0.2)
  const b = row('w', [[0, -1, 0], [0, 1, 0]], 0.2)
  const { calls, cutter } = recorder()
  const out = cutAcrossRows(new Map([[1, a], [2, b]]), cutter)!
  check(calls, [])
  check(out.get(1) === a.mesh.positions && out.get(2) === b.mesh.positions, true)
}

// 組ごとに切る。WASM の準備がまだなら null
{
  const rows = new Map([
    [1, row('v', [[0, 0, 1], [1, 0, 1]], 0.2)],
    [2, row('w', [[0, 0, 1], [1, 0, 1]], 0.2)],
    [3, row('v', [[0, -1, 0], [0, 1, 0]], 0.2)],
    [4, row('w', [[0, -1, 0], [0, 1, 0]], 0.2)],
  ])
  const { calls, cutter } = recorder()
  const out = cutAcrossRows(rows, cutter)!
  check(calls.length, 2)
  check([out.get(3)!.length, out.get(4)!.length], [9, 9])
  check(cutAcrossRows(rows, () => null), null)
}

// 表示の鍵は視点と基準点で変わる
{
  const space = { dims: 3, axes: [0, 1, 2], rotation: [0, 0, 0], center: [0, 0, 0], perspective: 0 }
  check(knotKey(space, undefined) === knotKey({ ...space }, undefined), true)
  check(knotKey(space, undefined) === knotKey({ ...space, axes: [1, 2, 0] }, undefined), false)
  check(knotKey(space, undefined) === knotKey(space, [100, 0, 0]), false)
}

console.log('knotLinks: ok')
