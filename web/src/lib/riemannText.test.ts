// riemannText.ts のテスト（文書 1 の R3）。実行: npm test
import { complexText, drawnTopologyText, genusText, indexText, riemannLines, riemannRows, riemannSummary, type RiemannPoint } from './riemannText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const w = Math.sqrt(3) / 2
// √(z³ − 1) を [−3, 3]² で: R2 の並び（枚数 2・打ち切りなし・分岐点 3 つ）の後ろに R3 の並び
const cubic = [
  2, 0, 0, 0, 0, 3, -0.5, -w, -0.5, w, 1, 0,
  // 種数 1・出した・成分 1・Σ 4、行 4
  1, 0, 1, 4, 4,
  -0.5, -w, 0, 0, 1, 2,
  -0.5, w, 0, 0, 1, 2,
  1, 1e-15, 0, 0, 1, 2,
  NaN, NaN, 3, 0, 1, 2,
  // 位相の成分 1 つ（V, E, F, χ, 縁, 向き付け, 非多様体, 箱で切れた）
  1, 100, 300, 199, -1, 1, 1, 0, 1,
  // 印 3 つ（3 次元）
  3, -0.5, -w, 0, -0.5, w, 0, 1, 0, 0,
]
const s = riemannSummary(cubic)!
check('読める', s !== null, true)
check('種数', [s.genus, s.why, s.components, s.sum, s.sheets, s.truncated], [1, 0, 1, 4, 2, false])
check('行の数', s.points.length, 4)
check('無限遠', [s.points[3].z, s.points[3].place, s.points[3].cycles], [null, 'infinity', [2]])
check('表', riemannRows(s), [
  { point: '−0.5 − 0.866i', index: '2' },
  { point: '−0.5 + 0.866i', index: '2' },
  { point: '1', index: '2' },
  { point: '∞', index: '2' },
])
check('種数の文', genusText(s), '種数 1: リーマン面を閉じると穴が 1 個のドーナツ（2g − 2 = −2·2 + 4）')
check('描いた面', drawnTopologyText(s), '描いた面（範囲の中）: χ = −1 · 縁 1 本')
check('文', riemannLines(s).length, 2)

// 分岐指数の欄
const pt = (cycles: number[], extra: Partial<RiemannPoint> = {}): RiemannPoint => ({ z: [0, 0], place: 'inside', log: false, unknown: false, cycles, ...extra })
check('2 組', indexText(pt([2, 2])), '2（2 組）')
check('分岐しない枚', indexText(pt([2, 1, 1])), '2（ほかの 2 枚は分岐しない）')
check('違う長さ', indexText(pt([3, 2])), '3・2')
check('組と分岐しない枚', indexText(pt([2, 2, 1])), '2（2 組。ほかの 1 枚は分岐しない）')
check('分岐しない', indexText(pt([1, 1])), '分岐しない')
check('対数', indexText(pt([], { log: true })), '対数の分岐点（枚数は無限）')
check('分からない', indexText(pt([], { unknown: true })), '分からない（1 周できなかった）')

// 複素数の書き方
check('虚数単位', complexText(0, 1), 'i')
check('負の虚部', complexText(0, -2), '−2i')
check('小さい部分は 0', complexText(1, 1e-14), '1')
check('負の実部', complexText(-0.30901699, 0.95105652), '−0.309 + 0.9511i')

// 打ち切った log: 原点と無限遠が対数の分岐点、種数は出さない（理由 1）
const log = [3, 1, 0, 120, 0, 0, NaN, 1, NaN, NaN, 2, 0, 0, 0, 1, 0, NaN, NaN, 3, 1, 0, 1, 50, 140, 91, 1, 1, 1, 0, 1, 0]
const l = riemannSummary(log)!
check('log の表', riemannRows(l), [
  { point: '0', index: '対数の分岐点（枚数は無限）' },
  { point: '∞', index: '対数の分岐点（枚数は無限）' },
])
check('log の種数', genusText(l), '枚数が無限（対数の分岐点がある）なので、種数はありません')

// 範囲の外・縁の上
const out = riemannSummary([
  2, 0, 0, 0, 0, 0,
  0, 0, 1, 2, 3,
  3.99843, 0.0011, 2, 0, 1, 2,
  -1e-17, 0, 1, 0, 1, 2,
  NaN, NaN, 3, 0, 2, 1, 1,
  2, 10, 20, 11, 1, 1, 1, 0, 1, 10, 20, 11, 1, 1, 1, 0, 1,
  0,
])!
check('範囲の外', riemannRows(out)[0], { point: '≈ 4（範囲の外）', index: '2' })
check('範囲の縁', riemannRows(out)[1], { point: '0（範囲の縁）', index: '2' })
check('無限遠は分岐しなくても出す', riemannRows(out)[2], { point: '∞', index: '分岐しない' })
check('2 つの部分', drawnTopologyText(out), '描いた面（範囲の中）: 2 つの部分 · χ = 2 · 縁 2 本')
check('種数 0', genusText(out), '種数 0: リーマン面を閉じると球（2g − 2 = −2·2 + 2）')

// 理由
check('取り違え', genusText({ ...s, genus: null, why: 2 }).startsWith('描いた面のつながりが'), true)
check('分かれる', genusText({ ...s, genus: null, why: 5, components: 2 }).startsWith('閉じた面が 2 つに分かれる'), true)

// 壊れた並び・R3 の並びが無い（R2 だけ）
check('空', riemannSummary([]), null)
check('R2 だけ', riemannSummary([2, 0, 0, 0, 0, 1, 0, 0]), null)
check('行が足りない', riemannSummary(cubic.slice(0, 20)), null)

if (failures > 0) throw new Error(`${failures} 件失敗`)
