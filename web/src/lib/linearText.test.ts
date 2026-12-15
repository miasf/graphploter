// linearText.ts（文書 14 の LX2: 行列式の動く 1 行・途中で潰れる所・裏返りの色）のテスト。実行: npm test
// 鍵と回転として動かす道の数（turns）は、計算エンジンの linear_keys・linear_turns と同じ並びを手で作る
import { collapseMarks, complementColor, detAt, isFlipped, linearCollapseText, linearDetValue, linearLine, sig3, squareFillColor } from './linearText.ts'
import type { Keys } from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
function has(name: string, text: string, parts: string[], not: string[] = []) {
  const ok = parts.every((p) => text.includes(p)) && not.every((p) => !text.includes(p))
  if (!ok) {
    failures++
    console.log(`NG  ${name}\n    文: ${text}\n    含む: ${JSON.stringify(parts)}  含まない: ${JSON.stringify(not)}`)
  }
}
const I = [1, 0, 0, 0, 1, 0, 0, 0, 1]

/** 段 1 つの 2×2 の鍵。turn は [自動, 角, S の 9 個]（無ければ det ≤ 0 の段） */
function one(a: [number, number, number, number], turn: [number, number, number[]] | null = null, path?: Keys['path']): Keys {
  const t = turn ? [1, turn[0], turn[1], 0, 0, 1, ...turn[2]] : new Array(15).fill(0)
  return { n: 2, k: 1, m: Float64Array.from([a[0], a[1], 0, a[2], a[3], 0, 0, 0, 1]), turns: Float64Array.from(t), path }
}

// ---- 対称 (2 1; 1 2): 固有値 1, 3。det K(s) = 1 + 2s ----
{
  const keys = one([2, 1, 1, 2]) // 自動はまっすぐ（固有値が全部正）。Q = I なので turns の有無で絵は変わらない
  check('対称: detAt(0.5) = 2', detAt(keys, 0.5), 2)
  const half = linearLine(keys, 0.5, [], '= 3')
  check('対称: s = 0.5', half, 's = 0.50: det = 2（面積 2 倍）')
  const end = linearLine(keys, 1, [], '= 3')
  check('対称: s = 1 は計算エンジンの値', end, 's = 1.00: det = 3（面積 3 倍）')
  check('対称: s = 0', linearLine(keys, 0, [], '= 3'), 's = 0.00: det = 1（面積 1 倍）')
  check('対称: s = 0.25（有効 3 桁）', linearLine(keys, 0.25, []), 's = 0.25: det = 1.5（面積 1.5 倍）')
  check('対称: 潰れない', linearCollapseText(keys, []), '')
}

// ---- 鏡映 (0 1; 1 0): det K(s) = 1 − 2s。s = 0.5 で潰れ、その後は裏返る ----
const mirror = one([0, 1, 1, 0])
{
  check('鏡映: s = 0.25', linearLine(mirror, 0.25, [0.5]), 's = 0.25: det = 0.5（面積 0.5 倍）')
  has('鏡映: s = 0.5 は潰れている', linearLine(mirror, 0.5, [0.5]), ['潰れている', '面積 0'], ['裏返し', 'det ='])
  const late = linearLine(mirror, 0.75, [0.5])
  has('鏡映: s = 0.75', late, ['det = −0.5', '裏返し'])
  check('鏡映: s = 1', linearLine(mirror, 1, [0.5], linearDetValue(['', 'det A = −1 · 裏返す（裏返る前に 1 度潰れる） · 階数 2（単射・全射。逆行列がある）'])), 's = 1.00: det = −1（面積 1 倍・裏返し）')
  check('鏡映: 潰れる所の印', collapseMarks(mirror, [0.5]), [0.5])
  check('鏡映: 潰れる所の文（回転として、は選べないので添えない）', linearCollapseText(mirror, [0.5]), '途中の s = 0.5 で 1 度潰れます')
}

// ---- 回転 90°: まっすぐなら det K(0.5) = 0.5（縮むが、裏返らず潰れない）。自動（回転として）なら 1 ----
{
  const rot = one([0, -1, 1, 0], [1, Math.PI / 2, I])
  const straight = { ...rot, path: 'straight' as const }
  const t = linearLine(straight, 0.5, [])
  check('回転 90°（まっすぐ）: s = 0.5', t, 's = 0.50: det = 0.5（面積 0.5 倍）')
  has('回転 90°（まっすぐ）: 裏返し・潰れているは出ない', t, [], ['裏返し', '潰れ'])
  check('回転 90°（自動 = 回転として）: s = 0.5', linearLine(rot, 0.5, []), 's = 0.50: det = 1（面積 1 倍）')
  check('回転 90°: 潰れる所なし', [linearCollapseText(rot, []), linearCollapseText(straight, [])], ['', ''])
}

// ---- −I: 自動（回転として 180°）では潰れる所の印も文も無い。まっすぐなら s = 0.5 で 1 点に潰れる ----
{
  const negI = one([-1, 0, 0, -1], [1, Math.PI, I])
  check('−I（自動）: 印なし', collapseMarks(negI, [0.5]), [])
  check('−I（自動）: 文なし', linearCollapseText(negI, [0.5]), '')
  has('−I（自動）: s = 0.5 は回る途中', linearLine(negI, 0.5, [0.5]), ['det = 1'], ['潰れ'])
  const straight = { ...negI, path: 'straight' as const }
  check('−I（まっすぐ）: 印', collapseMarks(straight, [0.5]), [0.5])
  has('−I（まっすぐ）: s = 0.5 で潰れている', linearLine(straight, 0.5, [0.5]), ['潰れている（面積 0）'])
  check(
    '−I（まっすぐ）: 文',
    linearCollapseText(straight, [0.5]),
    '途中の s = 0.5 で 1 点に潰れます（まっすぐ動かすため。動かし方を『回転として』にすると潰れません）',
  )
}

// ---- (1 0; 0 −2): s = 1/3 で直線に潰れる。潰す行列 (1 2; 2 4) は最後（s = 1）で潰れるので「途中」ではない ----
{
  check('(1 0; 0 −2): 文', linearCollapseText(one([1, 0, 0, -2]), [1 / 3]), '途中の s = 0.33 で 1 度潰れます')
  const rank1 = one([1, 2, 2, 4])
  check('階数 1: 最後の潰れは印にしない', collapseMarks(rank1, [1]), [])
  check('階数 1: s = 1 は計算エンジンの値「= 0」', linearLine(rank1, 1, [1], '= 0'), 's = 1.00: 潰れている（面積 0）')
  has('丸め誤差より小さい行列式は言い切らない', linearLine(rank1, 1, [1], '≈ 0'), ['det ≈ 0', '0 かどうかは丸め誤差より小さい'])
}

// ---- 3×3 の diag(1, −1, −3): 潰れる s = 0.25, 0.5（どちらも平面に潰れる） ----
{
  const keys: Keys = { n: 3, k: 1, m: Float64Array.from([1, 0, 0, 0, -1, 0, 0, 0, -3]) }
  check('3×3: 印', collapseMarks(keys, [0.25, 0.5]), [0.25, 0.5])
  check('3×3: 文', linearCollapseText(keys, [0.25, 0.5]), '途中の s = 0.25, 0.5 で潰れます')
  // det K(s) = (1 − 2s)(1 − 4s)。s = 0.375 で −0.125（体積は LX6 で「体積」に替える）
  check('3×3: detAt(0.375)', Math.abs(detAt(keys, 0.375) + 0.125) <= 1e-15, true)
  // diag(1, 1, 0) を潰す途中（s = 1 の手前ではなく、合成の 1 段目の終わり）: 直線に潰れる 3×3 は「直線に」
  const line: Keys = { n: 3, k: 2, m: Float64Array.from([1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]) }
  check('3×3: 段の終わりで直線に潰れる', linearCollapseText(line, [1]), '途中の s = 1 で直線に潰れます')
}

// ---- 裏返りの色（D4）: det K(s) < 0 のときだけ補色 ----
{
  const color = '#c74440'
  const comp = complementColor(color)
  check('補色は色相を 180° 回す（赤 → 青緑）', comp, '#40c3c7')
  check('補色の補色は元の色', complementColor(comp), color)
  check('読めない色はそのまま', complementColor('red'), 'red')
  const sym = one([2, 1, 1, 2])
  const ss = [0, 0.25, 0.5, 0.75, 1]
  check('対称: 補色にならない', ss.map((s) => squareFillColor(color, sym, s)), ss.map(() => color))
  check('鏡映: s > 0.5 だけ補色（s = 0.5 は潰れていて裏返っていない）', ss.map((s) => squareFillColor(color, mirror, s)), [color, color, color, comp, comp])
  check('isFlipped', ss.map((s) => isFlipped(mirror, s)), [false, false, false, true, true])
}

// ---- 数の書き方・止まった文の値 ----
check('sig3', [1.75, 2, -0.5, 1 / 3, 1234.5, 1.2e-5, -3e-7, 0].map(sig3), ['1.75', '2', '−0.5', '0.333', '1230', '1.2×10⁻⁵', '−3×10⁻⁷', '0'])
check(
  'linearDetValue',
  [
    linearDetValue(['', 'det A = 3 · 階数 2（単射・全射。逆行列がある）']),
    linearDetValue(['', 'det A B ≈ 0（丸め誤差の見積もり 2.2×10⁻¹⁶ より小さく、0 かどうかは確かめられない） · 階数 ≈ 1']),
    linearDetValue(['', 'det A = −1 · 裏返す（裏返る前に 1 度潰れる） · 階数 2（単射・全射。逆行列がある）']),
    linearDetValue([]),
  ],
  ['= 3', '≈ 0', '= −1', ''],
)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearText: 全部通った')
