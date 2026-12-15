// relationText.ts のテスト（文書 13 の FN0）。実行: npm test
import { relationText } from './relationText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** Report::flatten の並びを作る（verdicts は [格, 理由, 証拠] の 10 個） */
function flat(head: [number, number, number, number, number], verdicts: [number, number, number[]][], planned = head[3]): number[] {
  const out: number[] = [...head]
  for (const [g, r, w] of verdicts) out.push(g, r, ...[...w, 0, 0, 0, 0, 0, 0].slice(0, 6))
  out.push(head[1], head[2], planned)
  return out
}

const none: [number, number, number[]] = [0, 0, []]
const proved: [number, number, number[]] = [1, 1, []]

// 整除（1〜12）: 全数で半順序
check(
  '整除',
  relationText(flat([2, 1, 12, 12, 144], [proved, [2, 0, [1, 1, 2]], [2, 0, [2, 1, 2]], proved, proved, [2, 0, [1]], [2, 0, [1, 2]], proved, proved, [2, 0, [2, 3]]])),
  '全部の組（144 組）を調べた · 各 x に y がある ✓（全数） · y は 1 つまで ✗ (1, 1, 2) · 単射 ✗ (2, 1, 2) · 全射 ✓（全数） · 反射律 ✓（全数） · 非反射律 ✗ x = 1 · 対称律 ✗ (1, 2) · 反対称律 ✓（全数） · 推移律 ✓（全数） · 完全律 ✗ (2, 3) · → 半順序',
)
// 合同（mod 3）: 同値関係
check(
  '合同',
  relationText(flat([2, 1, 12, 12, 144], [proved, none, none, proved, proved, none, proved, [2, 0, [1, 4]], proved, none])),
  '全部の組（144 組）を調べた · 各 x に y がある ✓（全数） · 全射 ✓（全数） · 反射律 ✓（全数） · 対称律 ✓（全数） · 反対称律 ✗ (1, 4) · 推移律 ✓（全数） · → 同値関係',
)
// 全順序
check('全順序', relationText(flat([2, 1, 3, 3, 9], [none, none, none, none, proved, none, none, proved, proved, proved]))?.endsWith('→ 全順序'), true)
// 実数の台の標本: 反例なしは ✓ にせず、まとめは「証明ではない」
check(
  '標本',
  relationText(flat([0, -5, 5, 40, 300], [none, none, none, [4, 0, [-2.5]], [3, 0, []], none, [3, 0, []], none, [3, 0, []], none], 97)),
  '[−5, 5] の 40 点で調べた（時間で途中まで） · 全射: 相手が見つからない x = −2.5 · 反射律 反例なし · 対称律 反例なし · 推移律 反例なし · 同値関係の反例は見つからなかった（証明ではない）',
)
// 平面の点どうし: 証拠は 2 成分ずつ
check('平面', relationText(flat([1, -5, 5, 289, 1000], [none, none, none, none, none, none, [2, 0, [0, 0, 1, 0]], none, none, none])), '[−5, 5] の 289 点で調べた · 対称律 ✗ (0, 0), (1, 0)')
check('長さが違う', relationText([1, 2, 3]), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('relationText.ts: すべて成功')
