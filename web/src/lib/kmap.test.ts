// カルノー図の配置のテスト（文書 9 の BL4）
import { cellMinterm, covers, groupRects, kmapLayout } from './kmap.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const g = JSON.stringify(got)
  const w = JSON.stringify(want)
  if (g !== w) {
    failures++
    console.error(`✗ ${name}\n  結果: ${g}\n  期待: ${w}`)
  }
}

// 4 変数: 行 AB・列 CD のグレイ符号
const l4 = kmapLayout(4)!
check('4 変数の左上は m0', cellMinterm(l4, 0, 0, 0), 0)
check('4 変数の行 11・列 10 は m14', cellMinterm(l4, 0, 2, 3), 14)
check('3 変数は行 A・列 BC', [kmapLayout(3)!.rowVars, kmapLayout(3)!.colVars], [1, 2])
check('6 変数は 4 枚', kmapLayout(6)!.maps, 4)
check('7 変数は描かない', kmapLayout(7), null)

// Σm(0,1,2,5,8,9,10) の最小積和形 B̄C̄ + B̄D̄ + ĀC̄D
// B̄C̄: B=0・C=0（bits 0、mask A と D = 0b1001）→ 行 00 と 10（上下の端）、列 00・01 → 2 つの四角
check('B̄C̄ は上下の端をまたぐ', groupRects(l4, 0b0000, 0b1001), [
  { map: 0, r0: 0, r1: 0, c0: 0, c1: 1 },
  { map: 0, r0: 3, r1: 3, c0: 0, c1: 1 },
])
// B̄D̄: B=0・D=0（mask A と C = 0b1010）→ 四隅 → 4 つの四角
check('B̄D̄ は四隅', groupRects(l4, 0b0000, 0b1010).length, 4)
// ĀC̄D: A=0・C=0・D=1（bits 0b0001、mask B = 0b0100）→ 行 00・01、列 01 → 1 つ
check('ĀC̄D は 1 つの四角', groupRects(l4, 0b0001, 0b0100), [{ map: 0, r0: 0, r1: 1, c0: 1, c1: 1 }])

// どの項でも、四角のマスの集合が項の覆う最小項と同じ（2〜6 変数のすべての項）
for (const n of [2, 3, 4, 5, 6]) {
  const l = kmapLayout(n)!
  let bad = 0
  for (let code = 0; code < 3 ** n; code++) {
    let c = code
    let bits = 0
    let mask = 0
    for (let k = 0; k < n; k++) {
      const b = 1 << (n - 1 - k)
      if (c % 3 === 1) bits |= b
      if (c % 3 === 2) mask |= b
      c = Math.floor(c / 3)
    }
    const fromRects = new Set<number>()
    for (const r of groupRects(l, bits, mask))
      for (let i = r.r0; i <= r.r1; i++) for (let j = r.c0; j <= r.c1; j++) fromRects.add(cellMinterm(l, r.map, i, j))
    const want = new Set<number>()
    for (let m = 0; m < 1 << n; m++) if (covers(bits, mask, m)) want.add(m)
    if (fromRects.size !== want.size || [...want].some((m) => !fromRects.has(m))) bad++
  }
  check(`${n} 変数: 四角のマスが項の最小項と同じ`, bad, 0)
}
// マスは全部の最小項を 1 回ずつ
for (const n of [2, 3, 4, 5, 6]) {
  const l = kmapLayout(n)!
  const seen = new Set<number>()
  for (let map = 0; map < l.maps; map++)
    for (let r = 0; r < l.rowOrder.length; r++) for (let c = 0; c < l.colOrder.length; c++) seen.add(cellMinterm(l, map, r, c))
  check(`${n} 変数: マスが全部の最小項`, seen.size, 1 << n)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('kmap.ts: すべて成功')
