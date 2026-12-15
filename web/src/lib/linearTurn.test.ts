// linearKeys.ts の回転として動かす道（文書 14 の LX9。極分解 M = QS）のテスト。実行: npm test
// 段の数（turns）は、計算エンジンの linear_turns と同じ並び [有無, 自動, 角, 軸 3 個, S の 9 個] を手で作る
import { canTurn, collapseOnPath, det3, keyAt, type Keys, linearLabel, linearPathReason, linearPathText, stagePath, turnAt } from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const near = (a: ArrayLike<number>, b: ArrayLike<number>, tol = 1e-12) => a.length === b.length && Array.from(a).every((v, i) => Math.abs(v - b[i]) <= tol)
const I = [1, 0, 0, 0, 1, 0, 0, 0, 1]
const rz = (deg: number) => {
  const t = (deg * Math.PI) / 180
  return [Math.cos(t), -Math.sin(t), 0, Math.sin(t), Math.cos(t), 0, 0, 0, 1]
}
const mul = (a: ArrayLike<number>, b: ArrayLike<number>) => Array.from({ length: 9 }, (_, k) => [0, 1, 2].reduce((s, l) => s + a[3 * Math.floor(k / 3) + l] * b[3 * l + (k % 3)], 0))
const tr = (a: ArrayLike<number>) => Array.from({ length: 9 }, (_, k) => a[3 * (k % 3) + Math.floor(k / 3)])
const orth = (K: ArrayLike<number>) => near(mul(tr(K), K), I)
const steps = Array.from({ length: 21 }, (_, i) => i * 0.05)

/** 段 1 つの鍵（2D）。turn は [自動, 角, S の 9 個]（無ければ det ≤ 0 の段） */
function one(m: number[], turn: [number, number, number[]] | null, path?: Keys['path'], n: 2 | 3 = 2): Keys {
  const t = turn ? [1, turn[0], turn[1], 0, 0, 1, ...turn[2]] : new Array(15).fill(0)
  return { n, k: 1, m: Float64Array.from(m), turns: Float64Array.from(t), path }
}

// ---- 回転（自動で回転として）: 縮まない・潰れない。K(0.5) は半分の角 ----
for (const [deg, label] of [
  [90, '90°'],
  [30, '30°'],
  [-120, '−120°'],
  [180, '−I'],
] as const) {
  const keys = one(rz(deg), [1, (deg * Math.PI) / 180, I])
  check(`${label}: 自動は回転として`, stagePath(keys, 0), 'turn')
  check(
    `${label}: 全部の s で直交・det = 1`,
    steps.every((s) => orth(keyAt(keys, s)) && Math.abs(det3(keyAt(keys, s)) - 1) <= 1e-12),
    true,
  )
  check(`${label}: K(0.5) は回転 ${deg / 2}°`, near(keyAt(keys, 0.5), rz(deg / 2)), true)
  check(`${label}: K(1) は鍵とビットまで同じ`, Array.from(keyAt(keys, 1)), rz(deg))
}
// −I はまっすぐなら s = 0.5 で潰れる。回転として動かすなら画面が除く
{
  const keys = one([-1, 0, 0, 0, -1, 0, 0, 0, 1], [1, Math.PI, I])
  check('−I: 回転として潰れる s を除く', collapseOnPath(keys, [0.5]), [])
  check('−I: まっすぐなら残す', collapseOnPath({ ...keys, path: 'straight' }, [0.5]), [0.5])
  check('−I: K(0.5) は左回りの 90°', near(keyAt(keys, 0.5), rz(90)), true)
  check('−I: まっすぐなら K(0.5) = 0', near(keyAt({ ...keys, path: 'straight' }, 0.5), [0, 0, 0, 0, 0, 0, 0, 0, 1]), true)
}

// ---- 回転 90° と 2 倍: K(s) = (1 + s) R(90s°)、det K(s) = (1 + s)² ----
{
  const keys = one([0, -2, 0, 2, 0, 0, 0, 0, 1], [1, Math.PI / 2, [2, 0, 0, 0, 2, 0, 0, 0, 1]])
  check(
    '回転 90° と 2 倍',
    steps.every((s) => {
      const want = rz(90 * s).map((v, i) => (i === 8 ? 1 : v * (1 + s)))
      return near(keyAt(keys, s), want) && Math.abs(det3(keyAt(keys, s)) - (1 + s) ** 2) <= 1e-12
    }),
    true,
  )
  check('回転 90° と 2 倍の文', linearPathText(keys), '動かし方: 回転として（回転 90° と伸び縮み 2, 2。自動）')
}

// ---- diag(−1, −2): 自動で回転として。全部の s で det ≥ 1 ----
{
  const keys = one([-1, 0, 0, 0, -2, 0, 0, 0, 1], [1, Math.PI, [1, 0, 0, 0, 2, 0, 0, 0, 1]])
  check('diag(−1, −2): det ≥ 1', steps.every((s) => det3(keyAt(keys, s)) >= 1 - 1e-12), true)
  check('diag(−1, −2): K(1)', Array.from(keyAt(keys, 1)), [-1, 0, 0, 0, -2, 0, 0, 0, 1])
  check('diag(−1, −2): 文', linearPathText(keys), '動かし方: 回転として（回転 180° と伸び縮み 2, 1。自動）')
}

// ---- 対称で正定値・せん断: 自動はまっすぐ。対称なら「回転として」でも同じ（Q = I） ----
{
  const sym = [2, 1, 0, 1, 2, 0, 0, 0, 1]
  const keys = one(sym, [0, 0, sym])
  check('対称: 自動はまっすぐ', stagePath(keys, 0), 'straight')
  check('対称: s = 0.5 はまっすぐの平均', Array.from(keyAt(keys, 0.5)), [1.5, 0.5, 0, 0.5, 1.5, 0, 0, 0, 1])
  check('対称: 回転としてでも同じ', steps.every((s) => near(keyAt({ ...keys, path: 'turn' }, s), keyAt(keys, s))), true)
  check('対称: 文', linearPathText(keys), '動かし方: まっすぐ')
  check('対称: 回転として選んだ文', linearPathText({ ...keys, path: 'turn' }), '動かし方: 回転として（回転 0° と伸び縮み 3, 1）')
  check('せん断: 自動はまっすぐ', stagePath(one([1, 1, 0, 0, 1, 0, 0, 0, 1], [0, 0, I]), 0), 'straight')
}

// ---- 「まっすぐ」を選ぶと、回転も前の動き（途中で縮む）----
{
  const keys = one(rz(90), [1, Math.PI / 2, I], 'straight')
  check('まっすぐの 90°: s = 0.5 で面積が半分', Math.abs(det3(keyAt(keys, 0.5)) - 0.5) <= 1e-12, true)
  check('まっすぐの文', linearPathText(keys), '動かし方: まっすぐ')
  check('回転として（自動でなく選んだ）の文', linearPathText({ ...keys, path: 'turn' }), '動かし方: 回転として（回転 90° と伸び縮み 1, 1）')
}

// ---- det ≤ 0: turns が無く、「回転として」が選べず、理由の文が出る ----
{
  const swap = one([0, 1, 0, 1, 0, 0, 0, 0, 1], null, 'turn')
  check('鏡映: 回転として選べない', canTurn(swap), false)
  check('鏡映: 選んでもまっすぐ', stagePath(swap, 0), 'straight')
  check('鏡映: s = 0.5 は平均', Array.from(keyAt(swap, 0.5)), [0.5, 0.5, 0, 0.5, 0.5, 0, 0, 0, 1])
  check(
    '鏡映: 理由',
    linearPathReason(swap),
    'det A = −1 ≤ 0: 回転だけでは裏返せない（det が正から負へ移るには、途中で面積 0 を通る）ので、まっすぐ動かします',
  )
  const rank1 = one([1, 2, 0, 2, 4, 0, 0, 0, 1], null)
  check('階数 1: 理由', linearPathReason(rank1, 'B'), 'det B = 0: 潰す行列なので、回転の向きが 1 つに決まりません。まっすぐ動かします')
  check('階数 1: 文', linearPathText(rank1), '動かし方: まっすぐ')
  check('回転なら理由は空', linearPathReason(one(rz(90), [1, Math.PI / 2, I])), '')
  check('turns が来ていない鍵', canTurn({ n: 2, k: 1, m: Float64Array.from(rz(90)) }), false)
}

// ---- 合成（2 段。B = 回転 90°、A = せん断）: 1 段目は回転として、2 段目はまっすぐ。段の終わりは鍵そのもの ----
{
  const B = rz(90).map((v) => Math.round(v))
  const AB = [1, -1, 0, 1, 0, 0, 0, 0, 1]
  const keys: Keys = { n: 2, k: 2, m: Float64Array.from([...B, ...AB]), turns: Float64Array.from([1, 1, Math.PI / 2, 0, 0, 1, ...I, 1, 0, 0, 0, 0, 1, ...[1.5, 0.5, 0, 0.5, 0.5, 0, 0, 0, 1].map((v) => v)]) }
  check('2 段: 道', [stagePath(keys, 0), stagePath(keys, 1)], ['turn', 'straight'])
  check('2 段: K(1) = B', Array.from(keyAt(keys, 1)), B)
  check('2 段: K(2) = AB', Array.from(keyAt(keys, 2)), AB)
  check('2 段: K(0.5) は回転 45°', near(keyAt(keys, 0.5), rz(45)), true)
  check('2 段: K(1.5) は B と AB の平均', near(keyAt(keys, 1.5), B.map((v, i) => (v + AB[i]) / 2)), true)
  check('2 段: 文', linearPathText(keys), '動かし方: 1 段目 回転として（回転 90° と伸び縮み 1, 1。自動）、2 段目 まっすぐ')
  check('2 段: 潰れる s は段ごとに', collapseOnPath(keys, [0.5, 1.25, 2]), [1.25, 2])
}

// ---- 3D: 置換の行列（軸 (1, 1, 1) まわり 120°）と diag(−1, −1, 1)（z 軸まわり 180°）----
{
  const P = [0, 0, 1, 1, 0, 0, 0, 1, 0]
  const r3 = 1 / Math.sqrt(3)
  const keys: Keys = { n: 3, k: 1, m: Float64Array.from(P), turns: Float64Array.from([1, 1, (2 * Math.PI) / 3, r3, r3, r3, ...I]) }
  check(
    '置換: (1, 1, 1) は動かない・直交・det = 1',
    steps.every((s) => {
      const K = keyAt(keys, s)
      return [0, 1, 2].every((i) => Math.abs(K[3 * i] + K[3 * i + 1] + K[3 * i + 2] - 1) <= 1e-12) && orth(K) && Math.abs(det3(K) - 1) <= 1e-12
    }),
    true,
  )
  check('置換: K(1) は鍵', Array.from(keyAt(keys, 1)), P)
  check('置換: K(1 − 1e-12) は鍵に近い（極分解が鍵と合う）', near(keyAt(keys, 1 - 1e-12), P, 1e-9), true)
  check('置換: 文', linearPathText(keys), '動かし方: 回転として（回転 120°（軸 (1, 1, 1) の周り）と伸び縮み 1, 1, 1。自動）')
  const flip: Keys = { n: 3, k: 1, m: Float64Array.from([-1, 0, 0, 0, -1, 0, 0, 0, 1]), turns: Float64Array.from([1, 1, Math.PI, 0, 0, 1, ...I]) }
  check('diag(−1, −1, 1): K(0.5) は z 軸まわり 90°', near(keyAt(flip, 0.5), rz(90)), true)
  // 3D の S の固有値（三角関数の解き方）
  const S = [2, 1, 0, 1, 2, 0, 0, 0, 5]
  check('3D の伸び縮み', linearPathText({ n: 3, k: 1, m: Float64Array.from(S), turns: Float64Array.from([1, 0, 0, 0, 0, 1, ...S]), path: 'turn' }), '動かし方: 回転として（回転 0°（軸 (0, 0, 1) の周り）と伸び縮み 5, 3, 1）')
}

// ---- turnAt: τ = 0 で単位行列、τ = 1 で QS ----
{
  const t = [1, 1, Math.PI / 2, 0, 0, 1, 2, 0, 0, 0, 3, 0, 0, 0, 1]
  check('turnAt τ = 0', near(turnAt(t, 0, 2), I), true)
  check('turnAt τ = 1', near(turnAt(t, 1, 2), mul(rz(90), [2, 0, 0, 0, 3, 0, 0, 0, 1])), true)
}

// ---- 行列の名前を止まった文から読む ----
check('linearLabel', [linearLabel(['', 'det A = 3 · 階数 2（単射・全射）']), linearLabel(['', 'det A B ≈ 0 · 階数 ≈ 1']), linearLabel([])], ['A', 'A B', 'A'])
// 積・べきの名前は括弧に続けて書く（計算エンジンの op_name。2026-12-15 の区切りの直し）。括弧ごと読み、理由の文も同じ形
check(
  'linearLabel（括弧）',
  [
    linearLabel(['', 'det(A⁻¹A) = 1 · 階数 2（単射・全射。逆行列がある）']),
    linearLabel(['', 'det(A⁵) ≈ 0（丸め誤差…） · 階数 ≈ 1']),
    linearLabel(['', 'det(AB) = det A · det B = 2 × 3 = 6 · 階数 2']),
  ],
  ['(A⁻¹A)', '(A⁵)', '(AB)'],
)
const mirror = one([0, 1, 0, 1, 0, 0, 0, 0, 1], null)
check('理由の名前（括弧）', linearPathReason(mirror, '(BA)').startsWith('det(BA) = −1 ≤ 0: '), true)
check('理由の名前（1 つ）', linearPathReason(mirror, 'B').startsWith('det B = −1 ≤ 0: '), true)

// ---- 時間: keyAt 1 回が 2 µs 以内（3×3 の回転として。毎コマ呼ぶため）----
{
  const r3 = 1 / Math.sqrt(3)
  const keys: Keys = { n: 3, k: 1, m: Float64Array.from([0, 0, 1, 1, 0, 0, 0, 1, 0]), turns: Float64Array.from([1, 1, (2 * Math.PI) / 3, r3, r3, r3, ...I]) }
  let sink = 0
  for (let i = 0; i < 20000; i++) sink += keyAt(keys, (i % 97) / 97)[0]
  // 2 万回を 3 組とって、いちばん短い組（ほかの作業で PC が忙しいときの揺れを避ける）
  const per: number[] = []
  for (let round = 0; round < 3; round++) {
    const t0 = performance.now()
    for (let i = 0; i < 20000; i++) sink += keyAt(keys, (i % 97) / 97)[0]
    per.push(((performance.now() - t0) * 1000) / 20000)
  }
  const best = Math.min(...per)
  console.log(`keyAt（3×3・回転として）: ${best.toFixed(3)} µs（${sink.toFixed(0)}）`)
  check('keyAt 1 回が 2 µs 以内', best <= 2, true)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearTurn.test.ts: すべて成功')
