// 反復の写像で点の群を動かす見せ方（文書 3 の F5）の設定・保存と、材質を作り直す判定・軌道のテクスチャのテスト。実行: npm test
import { defaultIterateBox, iterateBox, iterateGrid, iterateT, savedFractal } from './fractalStyle.ts'
import type { FractalInfo } from './fractalMaterial.ts'
import { iterateTexture, needsNewIterateMaterial, type IterateMotion } from './iterateMaterial.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

// 保存: 動きの見せ方・回数 t・根の色・範囲・数（既定の値と使えない値は落とす）
check('保存: 動き', savedFractal({ motion: true, t: 3.5, color: 'root' }), { motion: true, t: 3.5, color: 'root' })
check('保存: 固定・t = 0・偏角の色は残さない', savedFractal({ motion: false, t: 0 }), undefined)
check('保存: 範囲', savedFractal({ box: [3, 7, -1, 0] }), { box: [3, 7, -1, 0] })
check('保存: 逆さまの範囲は落とす', savedFractal({ box: [1, -1, 0, 1] }), undefined)
check('保存: 数（上限なし）', savedFractal({ grid: [2000, 1000] }), { grid: [2000, 1000] })
check('保存: 既定の数は残さない', savedFractal({ grid: [256, 256] }), undefined)
check('保存: 整数でない数は落とす', savedFractal({ grid: [10.5, 3] }), undefined)
check('保存: 使えない色の種類', savedFractal({ color: 'hue' as never }), undefined)

check('数の既定', iterateGrid(undefined), [256, 256])
check('数は 1 以上の整数', iterateGrid([0, 5]), [256, 256])
check('範囲', iterateBox([0, 1, 0, 1]), [0, 1, 0, 1])
check('範囲（使えない）', iterateBox([0, 1, 0]), undefined)
check('表示範囲の正方形（横長）', defaultIterateBox([-4, 4, -2, 2]), [-2, 2, -2, 2])
check('表示範囲の正方形（縦長）', defaultIterateBox([0, 1, 10, 13]), [0, 1, 11, 12])
check('t は 0〜N に寄せる', [iterateT({ t: 50 }, 40), iterateT({ t: -1 }, 40), iterateT(undefined, 40), iterateT({ t: 2.5 }, 40)], [40, 0, 0, 2.5])

// 材質を作り直すのは GLSL が変わったとき・ニュートン法かどうかが変わったとき（t・範囲・数・スライダーの値では作り直さない）
const info = (glsl: string, kind?: FractalInfo['kind']): FractalInfo => ({ glsl, maxIter: 40, radius: 0, degree: 0, params: [], values: [], ...(kind ? { kind } : {}) })
check('同じ GLSL の反復の写像', needsNewIterateMaterial({ glsl: 'g', kind: 'iterate' }, info('g', 'iterate')), false)
check('脱出時間 → 反復の写像（同じ GLSL。根の色の fNewton は無い）', needsNewIterateMaterial({ glsl: 'g' }, info('g', 'iterate')), false)
check('ニュートン法 → 脱出時間', needsNewIterateMaterial({ glsl: 'g', kind: 'newton' }, info('g')), true)
check('GLSL が変わった', needsNewIterateMaterial({ glsl: 'g', kind: 'iterate' }, info('h', 'iterate')), true)
check('前もって計算した軌道どうし', needsNewIterateMaterial({ glsl: '' }, info('')), false)

// 軌道のテクスチャ: 回 k の点 i が texel (k·n + i) の RG、根の番号は軌道の後ろの n 個の R
const motion = (roots: boolean): IterateMotion => {
  const n = 3
  const steps = 2
  const data = new Float32Array(2 * n * (steps + 1) + (roots ? n : 0))
  for (let k = 0; k <= steps; k++) for (let i = 0; i < n; i++) data.set([10 * k + i, -(10 * k + i)], 2 * (k * n + i))
  if (roots) data.set([0, 2, -1], 2 * n * (steps + 1))
  return { rect: [-1, 1, -1, 1], nx: 3, ny: 1, steps, data, roots }
}
const tex = iterateTexture(motion(true), 16384)
const img = tex.image as { data: Float32Array; width: number; height: number }
check('テクスチャの大きさ（9 + 3 画素を 1 行に）', [img.width, img.height], [12, 1])
check('回 2 の点 1 の位置', [img.data[2 * (2 * 3 + 1)], img.data[2 * (2 * 3 + 1) + 1]], [21, -21])
check('根の番号', [img.data[2 * 9], img.data[2 * 10], img.data[2 * 11]], [0, 2, -1])
check('根の無い軌道', (iterateTexture(motion(false), 16384).image as { width: number }).width, 9)
// GPU の上限を超えるテクスチャは理由の文を投げる（画面は点の数を前の値に戻す）
let reason = ''
try {
  iterateTexture({ ...motion(false), nx: 4096 * 3, ny: 1, data: new Float32Array(0) }, 2)
} catch (e) {
  reason = (e as Error).message
}
check('テクスチャの上限', reason, '点の軌道が GPU のテクスチャの大きさの上限（2 × 2）を超えます')

if (failed > 0) throw new Error(`iterateMaterial.test.ts: ${failed} 件が失敗`)
console.log('iterateMaterial.test.ts: 全部通った')
