// linearKeys.ts の 3D（3×3）と正方でない行列（3×2・2×3）（文書 14 の LX6）のテスト: ⚙ の部品の組・座標平面の格子・説明・動かし方の理由・鍵。実行: npm test
import {
  LINEAR_GROUPS,
  LINEAR_GROUPS_3D,
  LINEAR_PLANES_GROUP,
  ROLE,
  applyKey,
  det3,
  keyAt,
  linearGroupShown,
  linearGroups,
  linearHiddenBits,
  linearHint,
  linearPathReason,
  linearPathText,
  linearRoleBits,
  linearToggled,
  parseKeys,
} from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// ⚙ の部品の組: 結果に立方体か球があれば 3D の組、ほかは 2D の組
const roles3 = linearRoleBits([ROLE.gridU, ROLE.gridV, ROLE.planes, ROLE.cube, ROLE.sphere, ROLE.basis1, ROLE.basis2, ROLE.basis3].map((role) => ({ role })))
const roles2 = linearRoleBits([ROLE.gridU, ROLE.gridV, ROLE.square, ROLE.circle, ROLE.basis1, ROLE.basis2].map((role) => ({ role })))
check('3D の組', linearGroups(roles3).map((g) => g.label), ['床の格子', '単位立方体', '単位球', '基底'])
check('2D の組（3×2 も）', linearGroups(roles2), LINEAR_GROUPS)
check('結果が無ければ 2D の組', linearGroups(undefined), LINEAR_GROUPS)
check('3D の組は全部の部品の役を持つ', LINEAR_GROUPS_3D.reduce((b, g) => b | g.bits, 0) | LINEAR_PLANES_GROUP.bits, roles3)

// 座標平面の格子は既定で出さず、入れると出す（show のビット）
check('座標平面の格子 既定', linearGroupShown(undefined, LINEAR_PLANES_GROUP.bits), false)
const on = linearToggled(undefined, LINEAR_PLANES_GROUP.bits, true)
check('座標平面の格子 入れる', on, { hide: undefined, show: LINEAR_PLANES_GROUP.bits })
check('座標平面の格子 入れると出す', linearHiddenBits(on) & LINEAR_PLANES_GROUP.bits, 0)
check('立方体を外す', linearToggled(undefined, 1 << ROLE.cube, false), { hide: 1 << ROLE.cube, show: undefined })

// ⚙ の説明: 大きさで変える（押しても変わらない。結果の大きさだけで決まる）
check('説明 2×2', linearHint([2, 2]).startsWith('点 x を A x へ移す'), true)
check('説明 3×3', linearHint([3, 3]).includes('1 辺 1 の立方体') && linearHint([3, 3]).includes('e₃（緑）'), true)
check('説明 2×3', linearHint([2, 3]).includes('床（z = 0）の平面へ潰れる'), true)
check('説明 3×2', linearHint([3, 2]).includes('空間の中の平面へ動きます'), true)
check('説明 大きさ無し', linearHint(undefined), linearHint([2, 2]))

// 正方でない行列の鍵（3×2 は 3 列目が 0、2×3 は 3 行目が 0）。回転として動かす道は無い
const k32 = parseKeys([3, 1, 1, 0, 0, 0, 1, 0, 1, 1, 0])!
k32.turns = new Float64Array(15)
k32.size = [3, 2]
check('3×2 の s = 1 の鍵', Array.from(keyAt(k32, 1)), [1, 0, 0, 0, 1, 0, 1, 1, 0])
check('3×2 の s = 0.5（まっすぐ）', Array.from(keyAt(k32, 0.5)), [1, 0, 0, 0, 1, 0, 0.5, 0.5, 0.5])
check('3×2 の点 (1, 1, 0) の行き先', Array.from(applyKey(new Float32Array([1, 1, 0]), keyAt(k32, 1))), [1, 1, 2])
check('3×2 の動かし方', linearPathText(k32), '動かし方: まっすぐ')
check('3×2 の理由', linearPathReason(k32), '3×2 の行列（正方でない）は回転として動かせないので、まっすぐ動かします')
const k23 = parseKeys([3, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0])!
k23.turns = new Float64Array(15)
k23.size = [2, 3]
check('2×3 の理由', linearPathReason(k23, 'B'), '2×3 の行列（正方でない）は回転として動かせないので、まっすぐ動かします')
check('2×3 は s = 1 で潰れる', det3(keyAt(k23, 1)), 0)
// 3×3 の潰す行列は今までどおり（大きさが正方なら行列式で理由を出す）
const k33 = parseKeys([3, 1, 1, 0, 0, 0, 1, 0, 1, 1, 0])!
k33.turns = new Float64Array(15)
k33.size = [3, 3]
check('3×3 の潰す行列の理由', linearPathReason(k33).startsWith('det A = 0: 潰す行列なので'), true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearSpace: すべて成功')
