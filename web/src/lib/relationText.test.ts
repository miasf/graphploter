// relationText.ts のテスト（文書 13 の RL7・D4）。実行: npm test
import { relationText, savedRelation, usesAsRelation, convexText, GRADE, type RelationText } from './relationText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const { unknown: U, proved: P, refuted: X, none: N, notFound: F } = GRADE

/** 計算エンジンの並び（93 個）を作る */
function report(o: {
  grades: number[]
  reasons?: Record<number, number>
  witness?: Record<number, number[]>
  carrier?: number
  lo?: number
  hi?: number
  samples?: number
  planned?: number
  same?: number
  rlo?: number
  rhi?: number
  pairs?: number
  dims?: [number, number]
}): number[] {
  const out = [o.carrier ?? 0, o.lo ?? -5, o.hi ?? 5, o.samples ?? 97, o.pairs ?? 1234]
  for (let k = 0; k < 10; k++) {
    const w = o.witness?.[k] ?? []
    out.push(o.grades[k], o.reasons?.[k] ?? 0, ...[0, 1, 2, 3, 4, 5].map((i) => w[i] ?? 0))
  }
  out.push(o.rlo ?? o.lo ?? -5, o.rhi ?? o.hi ?? 5, o.planned ?? 97, ...(o.dims ?? [1, 1]), o.same ?? 1, 12.5, 0)
  return out
}

/** 文を 1 本につなぐ（読み比べ用） */
function flat(t: RelationText | null): string {
  if (!t) return ''
  const parts = (ps: RelationText['map']) => ps.map((p) => p.lead + p.rest)
  return [t.head, ...parts(t.map), ...t.mapSummary, ...(t.rel ? parts(t.rel) : []), ...t.relSummary].join(' · ')
}

// 1 点も調べられず、何も決まらなければ、表を出さない。1 つでも決まっていれば出す
const nothing = [U, U, U, U, U, U, U, U, U, U]
check('何も言えない表は出さない', relationText(report({ grades: nothing, planned: 0, samples: 0 })), null)
check('調べた点があれば出す', relationText(report({ grades: nothing }))?.map.length, 4)
check('証明できた性質があれば出す', relationText(report({ grades: [U, P, U, U, U, U, U, U, U, U], reasons: { 1: 5 }, planned: 0, samples: 0 }))?.map[1].grade, P)

// x − y ∈ ℤ（✓ は核の形）: 同値関係の 3 つが ✓ なので「→ 同値関係」
const kernel = report({
  grades: [N, X, X, N, P, X, P, X, P, X],
  reasons: { 4: 3, 6: 3, 8: 3 },
  witness: { 1: [0, 0, 1], 2: [0, 0, 1], 5: [0], 7: [0, 1], 9: [0, 0.5] },
})
const kt = relationText(kernel)
check('先頭', kt?.head, '[−5, 5] の 97 点で調べた')
check('✓ に理由', kt?.rel?.[0], { k: 4, grade: P, lead: '✓ 反射', rest: '（核の形）' })
check('✗ に点', kt?.rel?.[3], { k: 7, grade: X, lead: '✗ 反対称', rest: '（(0, 1) も (1, 0) も入る）' })
check('→ 同値関係', kt?.relSummary, ['→ 同値関係'])
check('写像の性質 4 つ', kt?.map.map((p) => p.k), [0, 1, 2, 3])
check('反例なし', kt?.map[0].lead, '各 x に y: 反例なし')
check('y は 1 つまで ✗', kt?.map[1].rest, '（x = 0 に y = 0, 1）')
check('単射 ✗', kt?.map[2].rest, '（y = 0 に x = 0, 1）')
check('全単射は言わない（✗ がある）', kt?.mapSummary, [])

// x ≤ y を標本だけで調べた（✓ が無い）: 「成り立つ」と言わず、「反例は見つからなかった（証明ではない）」
const le = report({ grades: [N, X, X, N, N, X, X, N, N, N], witness: { 1: [0, 0, 1], 2: [0, -1, 0], 5: [0], 6: [0, 1] } })
const lt = relationText(le)
check('反射: 反例なし', lt?.rel?.[0].lead, '反射: 反例なし')
check('対称 ✗', lt?.rel?.[2].lead + (lt?.rel?.[2].rest ?? ''), '✗ 対称（(0, 1) は入るが (1, 0) は入らない）')
check('全順序の反例なし', lt?.relSummary, ['全順序の反例は見つからなかった（証明ではない）'])
check('「成り立つ」が出ない', /成り立/.test(flat(lt)), false)
check('「✓」が出ない（標本だけ）', /✓/.test(flat(lt)), false)
check('「→」が出ない（標本だけ）', /→/.test(flat(lt)), false)

// ✓ と反例なしが混ざる: → を付けない
const mixed = relationText(report({ grades: [N, N, N, N, P, X, P, X, N, X], reasons: { 4: 2, 6: 2 }, witness: { 5: [1], 7: [0, 3], 9: [0, 3] } }))
check('✓ と反例なしの同値関係', mixed?.relSummary, ['同値関係の反例は見つからなかった（証明ではない）'])
check('全単射の反例なし', mixed?.mapSummary, ['全単射の反例は見つからなかった（証明ではない）'])

// 推移律の ✗（|x − y| ≤ 1）
const tr = relationText(report({ grades: [N, X, X, N, P, X, P, X, X, X], reasons: { 4: 2, 6: 2 }, witness: { 8: [0, 1, 2], 9: [-5, 5] } }))
check('推移 ✗', tr?.rel?.[4], { k: 8, grade: X, lead: '✗ 推移', rest: '（(0, 1)・(1, 2) は入るが (0, 2) は入らない）' })
check('同値関係を言わない（✗）', tr?.relSummary, [])

// 完全律の ✗ が a = b のときだけ（反射律と同じ点）
const ca = relationText(report({ grades: [N, N, N, N, X, N, N, N, N, X], witness: { 4: [2], 9: [2, 2] } }))
check('完全 a = b', ca?.rel?.[5].rest, '（a = b = 2 のとき: (2, 2) が入らない）')
check('反射 ✗', ca?.rel?.[0].rest, '（(2, 2) が入らない）')

// 見つからない: ✗ を付けない
const sq = relationText(report({ grades: [N, N, X, F, U, U, U, U, U, U], witness: { 2: [4, -2, 2], 3: [-1] }, same: 0 }))
check('全射 見つからない', sq?.map[3], { k: 3, grade: F, lead: '全射: y = −1 になる x が見つからない', rest: '' })
check('左右の台が違えば関係の性質を出さない', sq?.rel, null)
check('台が違えば関係のまとめも無い', sq?.relSummary, [])
const circle = relationText(report({ grades: [F, X, N, F, U, U, U, U, U, U], witness: { 0: [3], 1: [0, -1, 1], 3: [2] }, same: 0 }))
check('各 x に y 見つからない', circle?.map[0].lead, '各 x に y: x = 3 に y が見つからない')
check('見つからないに ✗ が無い', /✗ 各|✗ 全射/.test(flat(circle)), false)
check('見つからないなら全単射を言わない', circle?.mapSummary, [])

// 判定できない
check('判定できない', relationText(report({ grades: [U, U, U, U, U, U, U, U, U, U] }))?.map[0].lead, '各 x に y: 判定できません')

// 途中まで（時間の上限）
const part = relationText(report({ grades: [N, N, N, N, N, N, N, N, N, N], samples: 60, planned: 97 }))
check('途中まで', part?.head, '[−5, 5] の 60 / 97 点で調べた（時間の上限で途中まで）')
check('途中までの印', part?.partial, true)
check('途中までのまとめ', relationText(report({ samples: 60, planned: 97, grades: [0, 0, 0, 0, 3, 2, 3, 2, 1, 2] }))?.relSummary, ['同値関係かは確かめ切れていません（調べた所までに反例はない）'])

// 左右の範囲が違う
check('左右の範囲', relationText(report({ grades: Array(10).fill(N), lo: 0, hi: 2, rlo: -5, rhi: 5, same: 0 }))?.head, 'x ∈ [0, 2] の 97 点・y ∈ [−5, 5] で調べた')

// 平面の点どうし（4 つ組）: 完全 ✗ の証拠 (0, 1)・(1, 0)
const plane = relationText(report({ carrier: 1, grades: [N, N, N, N, N, X, X, N, N, X], planned: 289, samples: 289, witness: { 5: [0, 0], 6: [0, 0, 1, 1], 9: [0, 1, 1, 0] } }))
check('平面の先頭', plane?.head, '[−5, 5]² の格子 289 点で調べた')
check('平面の完全 ✗', plane?.rel?.[5].rest, '（a = (0, 1), b = (1, 0): (a, b) も (b, a) も入らない）')
check('半順序の反例なし（完全は ✗）', plane?.relSummary, ['半順序の反例は見つからなかった（証明ではない）'])

// 全部 ✓（写像 y = 2x の 0〜3）
const lin = relationText(report({ grades: [P, P, P, P, U, U, U, U, U, U], reasons: { 0: 5, 1: 5, 2: 6, 3: 6 }, same: 0 }))
check('→ 全単射', lin?.mapSummary, ['→ 全単射'])
check('値 = 式', lin?.map[0].rest, '（値 = 式）')

// 有限集合（FN0・FN1）: 全部の組を調べた。✓ の理由は全数、✗ は要素で
const div = relationText(
  report({ carrier: 2, lo: 1, hi: 12, samples: 12, planned: 12, pairs: 144, grades: [P, X, X, P, P, X, X, P, P, X], reasons: { 0: 1, 3: 1, 4: 1, 7: 1, 8: 1 }, witness: { 1: [1, 1, 2], 2: [2, 1, 2], 5: [1], 6: [1, 2], 9: [2, 3] } }),
)
check('有限の先頭', div?.head, '全部の組（144 組）を調べた')
check('有限の ✓ は全数', div?.rel?.[0], { k: 4, grade: P, lead: '✓ 反射', rest: '（全数）' })
check('有限の完全 ✗', div?.rel?.[5].rest, '（(2, 3) も (3, 2) も入らない）')
check('有限の半順序', div?.relSummary, ['→ 半順序'])
// 有限集合では存在の主張も ✗（全部の相手を調べた）: 各 x に y の ✗ は「y が無い」
const each = relationText(report({ carrier: 2, lo: 1, hi: 4, samples: 4, planned: 4, pairs: 12, grades: [X, P, P, P, U, U, U, U, U, U], reasons: { 1: 1, 2: 1, 3: 1 }, witness: { 0: [4] }, same: 0, rlo: 0, rhi: 2 }))
check('有限の各 x に y ✗', each?.map[0], { k: 0, grade: X, lead: '✗ 各 x に y', rest: '（x = 4 に y が無い）' })
check('有限の台が違えば先頭は組の数', each?.head, '全部の組（12 組）を調べた')
// 平面の点の有限集合（要素の次元 2）: 証拠を 2 成分ずつ読む
const pp = relationText(
  report({ carrier: 2, lo: 0, hi: 1, samples: 3, planned: 3, pairs: 9, dims: [2, 2], grades: [P, X, X, P, P, X, X, P, P, X], reasons: { 4: 1 }, witness: { 1: [0, 0, 1, 0, 1, 1], 6: [0, 0, 1, 0], 9: [1, 0, 0, 1] } }),
)
check('平面の点の有限の対称 ✗', pp?.rel?.[2].rest, '（a = (0, 0), b = (1, 0): (a, b) は入るが (b, a) は入らない）')
check('平面の点の有限の y は 1 つまで ✗', pp?.map[1].rest, '（a = (0, 0) に b₁ = (1, 0), b₂ = (1, 1)）')
check('平面の点の有限の完全 ✗', pp?.rel?.[5].rest, '（a = (1, 0), b = (0, 1): (a, b) も (b, a) も入らない）')
// 要素が 128 個を超える有限の台（#287）: 要素の一部を選んで調べた。反射は対角の全部で ✓（全数）、ほかは反例なし
const big = relationText(report({ carrier: 3, lo: 1, hi: 129, samples: 97, planned: 97, pairs: 30000, grades: [N, N, N, N, P, X, X, N, N, N], reasons: { 4: 1 }, witness: { 5: [1], 6: [1, 2] } }))
check('有限の標本の先頭', big?.head, '要素 97 個を選んで調べた（全部の組ではない）')
check('有限の標本の反射 ✓', big?.rel?.[0], { k: 4, grade: P, lead: '✓ 反射', rest: '（全数）' })
check('有限の標本の対称 ✗', big?.rel?.[2].rest, '（(1, 2) は入るが (2, 1) は入らない）')
check('有限の標本の全順序', big?.relSummary, ['全順序の反例は見つからなかった（証明ではない）'])
check('有限の標本の途中', relationText(report({ carrier: 3, lo: 1, hi: 129, samples: 40, planned: 97, grades: Array(10).fill(N) }))?.head, '要素 40 / 97 個を選んで調べた（全部の組ではない）（時間の上限で途中まで）')

check('無い', relationText(undefined), null)
check('短い', relationText([0, 1, 2]), null)

// ほかの行で関係として使っているか（D3 の (3)）
check('x R y', usesAsRelation('x R y', 'R'), true)
check('xRy', usesAsRelation('xRy', 'R'), true)
check('(x,y) R (u,v)', usesAsRelation('(x,y) R (u,v)', 'R'), true)
check('R^(-1)', usesAsRelation('y=R^(-1)', 'R'), true)
check('S∘R', usesAsRelation('S∘R', 'R'), true)
check('[a]_R', usesAsRelation('[a]_R', 'R'), true)
check('集合の所属は数えない', usesAsRelation('(x,y)∈D', 'D'), false)
check('積分の領域は数えない', usesAsRelation('@intset(x*y, D)', 'D'), false)
check('添字は数えない', usesAsRelation('∬_D(x y)', 'D'), false)
check('2 文字以上の名前は数えない', usesAsRelation('x AB y', 'AB'), false)

// 保存データ
check('保存: on', savedRelation({ judge: 'on', witness: 3 }), { judge: 'on' })
check('保存: 自動', savedRelation({ judge: 'auto' }), undefined)
check('保存: 無い', savedRelation(null), undefined)
check('保存: 写像か', savedRelation({ counts: 'y' }), { counts: 'y' })
check('保存: 判定と写像か', savedRelation({ judge: 'off', counts: 'off' }), { judge: 'off', counts: 'off' })
check('保存: 写像かの変な値', savedRelation({ counts: 'z' }), undefined)
check('保存: 有向グラフ', savedRelation({ view: 'digraph' }), { view: 'digraph' })
check('保存: 判定と有向グラフ', savedRelation({ judge: 'off', view: 'digraph' }), { judge: 'off', view: 'digraph' })
check('保存: 矢印図（FN3）', savedRelation({ view: 'arrows' }), { view: 'arrows' })
check('保存: 知らない見せ方', savedRelation({ view: 'matrix' }), undefined)
// FN2: ハッセ図・推移閉包
check('保存: ハッセ図', savedRelation({ view: 'hasse' }), { view: 'hasse' })
check('保存: 推移閉包', savedRelation({ judge: 'on', view: 'closure' }), { judge: 'on', view: 'closure' })
check('保存: 3 つとも', savedRelation({ judge: 'on', counts: 'x', view: 'digraph' }), { judge: 'on', counts: 'x', view: 'digraph' })

// ---- 凸性（文書 13 の PO1・D4）: ✗ に弦とはみ出た点、破れが無ければ「反例なし」（✓・「凸である」・「成り立つ」は使わない） ----
{
  const row = (kind: number, grade: number, chord: number[], cause = 0, range = [-5, 5, -5, 5], samples = 105) => [
    kind,
    grade,
    ...range,
    samples,
    5460,
    ...chord,
    cause,
    1.5,
  ]
  const nan = Array(7).fill(NaN)
  const cube = convexText(row(0, X, [-1, -1, 0, 0, -0.5, -0.5, -0.125]))
  check('x³ の ✗', cube, { refuted: true, lead: '凸でない ✗', rest: ': 弦 (−1, −1)–(0, 0) の中の点 (−0.5, −0.5) がグラフより下（f(−0.5) = −0.125）' })
  check('x² は反例なし', convexText(row(0, N, nan)), { refuted: false, lead: '凸: 反例なし', rest: '（[−5, 5] の 105 点）' })
  check('定義されない点', convexText(row(0, X, [-1, 1, 1, 1, 0, 1, NaN], 1))?.rest, ': 弦 (−1, 1)–(1, 1) の中の x = 0 で f が定義されない（定義域が凸でない）')
  check('円環の ✗', convexText(row(1, X, [-1.5, 0, 1.5, 0, 0, 0, NaN]))?.rest, ': 弦 (−1.5, 0)–(1.5, 0) の中の点 (0, 0) が集合に入らない')
  check('円板は反例なし', convexText(row(1, N, nan, 0, [-5, 5, -3, 3], 256))?.rest, '（[−5, 5] × [−3, 3] の中の 256 点）')
  check('中の点が無い', convexText(row(1, U, nan, 2)), { refuted: false, lead: '凸: 判定できません', rest: '（画面の中に、集合の中の点が見つからない）' })
  check('並びが短い', convexText([0, 2]), null)
  for (const t of [cube, convexText(row(0, N, nan)), convexText(row(1, N, nan))]) {
    const s = `${t?.lead}${t?.rest}`
    check(`言い方: ${s}`, /✓|成り立つ|凸である/.test(s), false)
  }
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('relationText.ts: すべて成功')
