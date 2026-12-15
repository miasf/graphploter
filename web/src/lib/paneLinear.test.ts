// 小窓の線形写像の行（文書 18 の PP8）の完了の条件を、画面の側の関数で確かめる。実行: npm test
// サンプル「行列 (1 a; b 1) の成分の平面」: 点 (a, b) を動かす間、App.svelte の moveLinearKeys は計算エンジンの linear_keys_now の鍵
// （core/tests/param_plane_linear.rs が、行の計算の鍵と同じことを確かめる）を、前の返事の部品に掛ける。ここでは同じ並びの鍵を作って掛ける。
// 追従中の頼みが 0 回なのは、画面（__view2d().pane.requests）で確かめる
import { applyKey, parseKeys } from './linearKeys.ts'
import { linearLine, squareFillColor, complementColor } from './linearText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** A = (1 a; b 1) の鍵（linear_keys_now の鍵の部分と同じ並び [n, k, K_1]） */
const keysAt = (a: number, b: number) => parseKeys([2, 1, 1, a, 0, b, 1, 0, 0, 0, 1])!

// 格子（x 一定・y 一定の線の端の点。間隔 1、[−3, 3]）
const grid: number[] = []
for (let t = -3; t <= 3; t++) grid.push(t, -3, 0, t, 3, 0, -3, t, 0, 3, t, 0)
const src = Float32Array.from(grid)

// (0, 0): 格子が動かない
const still = applyKey(src, keysAt(0, 0).m)
check('(0,0) で格子が動かない', Array.from(still).every((v, i) => v === src[i]), true)

// (1, 1): 格子の全部の頂点が直線 y = x の上（差 10⁻⁶）
const line = applyKey(src, keysAt(1, 1).m)
let worst = 0
for (let k = 0; k < line.length; k += 3) worst = Math.max(worst, Math.abs(line[k + 1] - line[k]))
check('(1,1) で全部の頂点が y = x の上', worst <= 1e-6, true)
check('(1,1) の動く 1 行は潰れている', linearLine(keysAt(1, 1), 1, []), 's = 1.00: 潰れている（面積 0）')

// (2, 1): 行列式 −1（鍵だけを替えた間の動く 1 行は、計算エンジンの止まった文を使わず鍵から）と裏返りの色
check('(2,1) の動く 1 行', linearLine(keysAt(2, 1), 1, [], ''), 's = 1.00: det = −1（面積 1 倍・裏返し）')
check('(2,1) の単位正方形は補色', squareFillColor('#2d70b3', keysAt(2, 1), 1), complementColor('#2d70b3'))
check('(0.5,−0.5) の単位正方形は式の色', squareFillColor('#2d70b3', keysAt(0.5, -0.5), 1), '#2d70b3')

if (failures > 0) throw new Error(`paneLinear.test.ts: ${failures} 件 NG`)
console.log('paneLinear.test.ts: 全部 OK')
