// linearCompose.ts のテスト（文書 14 の LX7: 段のある移行の再生・段の名前・段をまたぐ鍵）。実行: npm test
import { canStage, MAX_STAGES, stageLabels, stagePlayAt, stagePlayLength, stagePlayTime, stagedOn, stagedRankDrop, stageTicks } from './linearCompose.ts'
import { applyKey, det3, keyAt, linearPathReason, linearPathText, type Keys } from './linearKeys.ts'
import { collapseMarks, linearDetValue, linearLine } from './linearText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
function near(name: string, a: number, b: number, tol = 1e-12) {
  if (!(Math.abs(a - b) <= tol)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${a}\n    期待: ${b}`)
  }
}

// ---- 再生: 段ごとに進み、境で止まる（2 段・1 段 2 秒・境で 0.4 秒） ----
for (const [t, s] of [
  [0, 0],
  [1, 0.5],
  [2, 1],
  [2.3, 1], // 境で止まっている
  [2.4, 1],
  [3.4, 1.5],
  [4.4, 2],
  [99, 2],
]) {
  near(`stagePlayAt ${t}`, stagePlayAt(t, 2, 2), s)
}
near('stagePlayLength 2 段', stagePlayLength(2, 2), 4.4)
near('stagePlayLength 1 段（止まらない。今の ▶ と同じ）', stagePlayLength(1, 2), 2)
near('stagePlayLength 3 段', stagePlayLength(3, 1.5), 3 * 1.5 + 2 * 0.4)
let prev = -1
let monotone = true
for (let t = 0; t <= 5; t += 0.01) {
  const s = stagePlayAt(t, 2, 2)
  if (s < prev - 1e-12) monotone = false
  prev = s
}
check('stagePlayAt は単調に増える', monotone, true)

// ---- 途中の s から続ける ----
for (const s of [0, 0.25, 1, 1.5, 2.75, 3]) near(`stagePlayTime ${s} の往復`, stagePlayAt(stagePlayTime(s, 3, 1.5), 3, 1.5), s)
near('境ちょうどからは止まる時間の後から', stagePlayTime(1, 2, 2), 2.4)
near('最後', stagePlayTime(2, 2, 2), 4.4)
near('NaN は 0', stagePlayAt(Number.NaN, 2, 2), 0)
near('1 段の時間が 0 なら 1 秒', stagePlayAt(1, 2, 0), 1)

// ---- 段の名前と目盛り ----
// AB は B、次に A（写す順）。段の真ん中に札
check('stageLabels 2 段', stageLabels(['B', 'A'], 2), [
  { name: 'B', at: 0.25 },
  { name: 'A', at: 0.75 },
])
// 「順に写す」を外すと 1 つの札（書いた順）
check('stageLabels 1 段にまとめた', stageLabels(['B', 'A'], 1), [{ name: 'A B', at: 0.5 }])
check('stageLabels 分けられない', stageLabels([], 1), [])
check('stageTicks 3 段', stageTicks(3), [1 / 3, 2 / 3])
check('stageTicks 1 段', stageTicks(1), [])
check('canStage', [canStage(['B', 'A']), canStage(['A']), canStage(Array(MAX_STAGES + 1).fill('A')), canStage(undefined)], [true, false, false, false])
check('stagedOn', [stagedOn(undefined), stagedOn({}), stagedOn({ staged: false })], [true, true, false])

// ---- 段をまたぐ鍵: A = せん断 (1 1; 0 1)、B = 90° の回転 (0 −1; 1 0)。@linear(A B) の鍵は K_1 = B、K_2 = AB ----
const key2 = (a: number, b: number, c: number, d: number) => [a, b, 0, c, d, 0, 0, 0, 1]
const AB: Keys = { n: 2, k: 2, m: Float64Array.from([...key2(0, -1, 1, 0), ...key2(1, -1, 1, 0)]) }
check('keyAt 0 = I', Array.from(keyAt(AB, 0)), key2(1, 0, 0, 1))
check('keyAt 1 = K_1（ビットまで）', Array.from(keyAt(AB, 1)), key2(0, -1, 1, 0))
check('keyAt 2 = K_2', Array.from(keyAt(AB, 2)), key2(1, -1, 1, 0))
check('keyAt は k に丸める', Array.from(keyAt(AB, 7)), key2(1, -1, 1, 0))
const mid = keyAt(AB, 1.5)
key2(0.5, -1, 1, 0).forEach((v, i) => near(`keyAt 1.5 は K_1 と K_2 の平均 [${i}]`, mid[i], v))
// 写される式も段をまたいで連続（s = 1 の前後で位置が跳ばない）
const q = Float32Array.from([1, 0.5, 0, -2, 1, 0])
const before = applyKey(q, keyAt(AB, 1 - 1e-9))
const after = applyKey(q, keyAt(AB, 1 + 1e-9))
q.forEach((_, i) => near(`段の境で連続 [${i}]`, before[i], after[i], 1e-6))
// 90° の回転をまっすぐ動かす 1 段目は s = 0.5 で面積が半分、2 段目のせん断は面積を変えない
near('det K(0.5)', det3(keyAt(AB, 0.5)), 0.5)
near('det K(1.5)', det3(keyAt(AB, 1.5)), 1)

// ---- 動かし方（LX9）の文と理由は、段の名前で（LX7） ----
{
  const I = [1, 0, 0, 0, 1, 0, 0, 0, 1]
  // B = 90° の回転（自動で回転として）、A = せん断（まっすぐ）
  const turns = Float64Array.from([1, 1, Math.PI / 2, 0, 0, 1, ...I, 1, 0, 0, 0, 0, 1, 1.5, 0.5, 0, 0.5, 0.5, 0, 0, 0, 1])
  const keys: Keys = { ...AB, turns }
  check('名前つきの動かし方', linearPathText(keys, ['B', 'A']), '動かし方: B 回転として（回転 90° と伸び縮み 1, 1。自動）、A まっすぐ')
  check('名前の数が合わなければ段の番号', linearPathText(keys, ['AB']), '動かし方: 1 段目 回転として（回転 90° と伸び縮み 1, 1。自動）、2 段目 まっすぐ')
  check('回転として動かせる段があれば理由は空', linearPathReason(keys, 'A', ['B', 'A']), '')
  // 鏡映 2 つ: 全部掛けた行列は回転（det > 0）でも、どの段も det < 0 なので回転として動かせない
  const swaps: Keys = { n: 2, k: 2, m: Float64Array.from([...key2(0, 1, 1, 0), ...key2(0, -1, 1, 0)]), turns: new Float64Array(30) }
  check(
    '段ごとの理由',
    linearPathReason(swaps, 'A', ['B', 'A']),
    'どの段の因子（B、A）も det ≤ 0（裏返すか潰す）なので、回転として動かせる段がありません。まっすぐ動かします',
  )
}

// ---- 段に分けた式の階数が落ちているか（⚙ の「核と像」を押せないまま出す） ----
check('潰す因子を含む積', stagedRankDrop({ n: 2, k: 2, m: Float64Array.from([...key2(0, -1, 1, 0), ...key2(-2, 1, -4, 2)]) }), true)
check('潰さない積', stagedRankDrop(AB), false)
check('1 段は部品で決まる', stagedRankDrop({ n: 2, k: 1, m: Float64Array.from(key2(1, 2, 2, 4)) }), false)

// ---- 行列式の動く 1 行と潰れる所（LX2）は、段の s（0〜k）のまま ----
{
  check('段のある文の行列式の値', linearDetValue(['', 'det(AB) = det A · det B = (−1) × 2 = −2 · 階数 2']), '= −2')
  check('段のある文の ≈ 0', linearDetValue(['', 'det(AB) = det A · det B = 1.5 × 0 ≈ 0（丸め誤差の見積もり 1×10⁻¹⁶ より小さく…）']), '≈ 0')
  // 1 段の積も段のある文と同じ「det(AB)」（括弧に空白を入れない。2026-12-15 の区切りの直し）
  check('1 段の文', linearDetValue(['', 'det(AB) = 6 · 階数 2']), '= 6')
  check('1 段の文（上付きの名前と裏返す）', linearDetValue(['', 'det(A⁵) = −1 · 裏返す（裏返る前に 1 度潰れる） · 階数 2']), '= −1')
  check('1 段の文（≈ 0）', linearDetValue(['', 'det(AB) ≈ 0（丸め誤差の見積もり 1×10⁻¹⁶ より小さく…） · 階数 ≈ 1']), '≈ 0')
  // B = 鏡映（s = 0.5 で潰れる）、A = diag(1, −2)（2 段目の s = 1 + 1/3 で潰れる）。AB = (0 1; −2 0)
  const keys: Keys = { n: 2, k: 2, m: Float64Array.from([...key2(0, 1, 1, 0), ...key2(0, 1, -2, 0)]) }
  check('段の中の印', collapseMarks(keys, [0.5, 1 + 1 / 3]), [0.5, 1 + 1 / 3])
  check('1 段目の途中で潰れる', linearLine(keys, 0.5, []), 's = 0.50: 潰れている（面積 0）')
  check('段の境（B だけ写した）', linearLine(keys, 1, []), 's = 1.00: det = −1（面積 1 倍・裏返し）')
  check('最後は止まった文の値', linearLine(keys, 2, [], '= 2'), 's = 2.00: det = 2（面積 2 倍）')
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearCompose.ts: すべて成功')
