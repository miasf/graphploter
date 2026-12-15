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
  linearAxesHint,
  linearHint,
  linearPathReason,
  linearPathText,
  linearRoleBits,
  linearToggled,
  linearOptional,
  parseKeys,
} from './linearKeys.ts'
import { collapseMarks, isFlipped, linearCollapseText, linearDetValue, linearLine } from './linearText.ts'
import { stagedRankDrop } from './linearCompose.ts'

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
// 「が」と「A」の間に空白（2×2 の「円が A でどう形を変えるか」と同じ形。2026-12-15 の区切りの直し）
check('説明 3×3 の空白', linearHint([3, 3]).includes('球（の円）が A でどう形を変えるかを'), true)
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

// LX2 の動く行・潰れる所・裏返り（LX6）: 3×3 は体積、正方でない行列は途中の行列式を出さない
check('3×2 の動く行は無し', linearLine(k32, 0.5, [1]), '')
check('2×3 の動く行は無し', linearLine(k23, 0.5, [1]), '')
check('3×2 は裏返らない', [0.25, 0.75, 1].map((s) => isFlipped(k32, s)), [false, false, false])
// 3×2 の鍵 [A | 0] の行列式が途中で 0 でも、平面の図は潰れない（A = ((−1, 0), (0, 1), (5, 0)) の 1 列目は (1 − 2s, 0, 5s)）
const k32b = parseKeys([3, 1, -1, 0, 0, 0, 1, 0, 5, 0, 0])!
k32b.size = [3, 2]
check('3×2 は潰れる印なし', collapseMarks(k32b, [0.5, 1]), [])
const diag = (a: number, b: number, c: number) => {
  const k = parseKeys([3, 1, a, 0, 0, 0, b, 0, 0, 0, c])!
  k.size = [3, 3]
  return k
}
check('3×3 の体積', linearLine(diag(2, 1, 1), 1, [], '= 2'), 's = 1.00: det = 2（体積 2 倍）')
check('3×3 の裏返し', linearLine(diag(1, 1, -2), 0.75, [1 / 3]), 's = 0.75: det = −1.25（体積 1.25 倍・裏返し）')
check('3×3 の潰れている', linearLine(diag(1, 1, -1), 0.5, [0.5]), 's = 0.50: 潰れている（体積 0）')
check('3×3 の裏返り', [0.25, 0.75].map((s) => isFlipped(diag(1, 1, -1), s)), [false, true])
check('3×3 が途中で平面に潰れる', linearCollapseText(diag(1, 1, -1), [0.5]), '途中の s = 0.5 で平面に潰れます')
// 2×3 の鍵は空間の写像そのもの: 途中で潰れる所はそのまま
const k23b = parseKeys([3, 1, -1, 0, 0, 0, 1, 0, 0, 0, 0])!
k23b.size = [2, 3]
check('2×3 の途中で潰れる所', collapseMarks(k23b, [0.5, 1]), [0.5])
// ⚙ の既定で出さない部品: F の字は部品があるときだけ、固有ベクトルは正方の行列だけ
const labels = (r: number | undefined, size?: [number, number]) => linearOptional(r, size).map((g) => g.label)
check('2D の組', labels(roles2 | (1 << ROLE.mark), [2, 2]), ['固有ベクトル', '特異値の軸（楕円の軸）', 'F の字（向き）'])
check('3D の組（F の字なし）', labels(roles3, [3, 3]), ['固有ベクトル', '特異値の軸（楕円の軸）'])
check('2×3（固有ベクトルなし）', labels(roles3, [2, 3]), ['特異値の軸（楕円の軸）'])
check('結果が無ければ全部', labels(undefined), ['固有ベクトル', '特異値の軸（楕円の軸）', 'F の字（向き）'])

// 合成（LX7）との組み合わせ: 3×3 の積の段。鍵 K_1 = B = diag(1, 1, −2)、K_2 = AB（A は z 軸まわりの 90°）
const staged3 = parseKeys([3, 2, 1, 0, 0, 0, 1, 0, 0, 0, -2, 0, -1, 0, 1, 0, 0, 0, 0, -2])!
check('3×3 の段 s = 1（B だけ）', linearLine(staged3, 1, [1 / 3]), 's = 1.00: det = −2（体積 2 倍・裏返し）')
check('3×3 の段 s = 2', linearLine(staged3, 2, [1 / 3], '= −2'), 's = 2.00: det = −2（体積 2 倍・裏返し）')
check('3×3 の段の潰れる印', collapseMarks(staged3, [1 / 3]), [1 / 3])
check('3×3 の段の行列式の値', linearDetValue(['', 'det(AB) = det A · det B = 1 × (−2) = −2 · 体積 2 倍 · 階数 3（単射・全射。逆行列がある）']), '= −2')
check('3×3 の段は潰さない', stagedRankDrop(staged3), false)
check('3×3 の段で潰す', stagedRankDrop(parseKeys([3, 2, 1, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0])!), true)

// ⚙ の固有ベクトルと特異値の軸の補足は大きさごと。3D の裏返せない理由は「体積 0」
check('補足 3×3', linearAxesHint([3, 3]).includes('単位球の上の直交する 3 本で、s = 1 で写した楕円体の半軸'), true)
check('補足 3×2 は固有ベクトルなし', linearAxesHint([3, 2]).startsWith('特異値の軸（橙）は単位円'), true)
check('補足 2×3', linearAxesHint([2, 3]).includes('床に写った楕円'), true)
check('補足 2×2 は今まで', linearAxesHint(undefined), linearAxesHint([2, 2]))
check('3×3 の裏返せない理由', linearPathReason(diag(1, 1, -2), 'B'), 'det B = −2 ≤ 0: 回転だけでは裏返せない（det が正から負へ移るには、途中で体積 0 を通る）ので、まっすぐ動かします')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearSpace: すべて成功')
