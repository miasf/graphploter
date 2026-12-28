import { drawsLines } from './drawsLines.ts'

let failed = 0
function check(kind: string | undefined, want: boolean) {
  const got = drawsLines(kind)
  if (got === want) return
  failed++
  console.error(`NG: ${kind} → ${got}（期待 ${want}）`)
}

// 線
check('y = f(x)', true)
check('x = f(y)', true)
check('w = f(x)', true)
check('r = f(θ)', true)
check('陰関数の曲線', true)
check('連立方程式の曲線', true)
check('連立方程式の曲線 × 2', true)
check('z = f(x, y) の切り口（f = 0）', true)
check('複素数の陰関数（Re F = Im F = 0 の曲線）', true)
// 面・領域・点・矢印・値
check('z = f(x, y)', false)
check('y = f(x, z)', false)
check('r = f(θ, φ)', false)
check('陰関数', false)
check('z の値で塗り分け', false)
check('不等式の領域（2D）', false)
check('3 変数の関数の値（80³）', false)
check('ベクトル場', false)
check('媒介変数表示の曲面', false)
check('複素数の陰関数の F の値の伝達関数（80³、色は偏角）', false)
check('', false)
check(undefined, false)

if (failed) throw new Error(`${failed} 件が合わない`)
console.log('drawsLines: 通過')
