// 線形写像の行の核と像（文書 14 の LX4）の、画面の決まりのテスト。実行: npm test
import { applyKey, imageColor, keyAt, LINEAR_RANK_GROUP, linearRoleBits, parseKeys, ROLE } from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// ⚙ の「核と像」のチェックは、部品に核か像があるときだけ
const full = [{ role: ROLE.gridU }, { role: ROLE.gridV }, { role: ROLE.square }, { role: ROLE.circle }, { role: ROLE.basis1 }, { role: ROLE.basis2 }]
check('階数 2: 核と像なし', (linearRoleBits(full) & LINEAR_RANK_GROUP.bits) !== 0, false)
check('階数 1: 核と像あり', (linearRoleBits([...full, { role: ROLE.kernel }, { role: ROLE.kernel }, { role: ROLE.image }]) & LINEAR_RANK_GROUP.bits) !== 0, true)
check('階数 0: 像の点だけでもある', (linearRoleBits([...full, { role: ROLE.image }]) & LINEAR_RANK_GROUP.bits) !== 0, true)
check('チェックのビット', LINEAR_RANK_GROUP.bits, (1 << 10) | (1 << 11))

// 像の色: 明るい画面は黒、暗い画面は白
check('像の色（明るい）', imageColor(1), '#000000')
check('像の色（暗い）', imageColor(0.01), '#ffffff')

// 階数 1 の ⟦1,2;2,4⟧: 核に平行な線（向き (2, −1)）の 2 端は、s = 1 で同じ点へ、途中では別の点
const keys = parseKeys([2, 1, 1, 2, 0, 2, 4, 0, 0, 0, 1])!
const seg = new Float32Array([1, -24, 0, 49, -48, 0]) // (1, −24) + 24 (2, −1)
const at = (s: number) => Array.from(applyKey(seg, keyAt(keys, s)))
const end = at(1)
check('s = 1 で 1 点に潰れる', [end[0] - end[3], end[1] - end[4]], [0, 0])
const mid = at(0.5)
check('s = 0.5 では潰れていない', Math.hypot(mid[0] - mid[3], mid[1] - mid[4]) > 1, true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearRank: すべて成功')
