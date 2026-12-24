// サンプルの分け直し（文書 38 の SG0・SG1）のテスト: 表（samples/placement.ts）が今のサンプルの全部に合うことと、並べ替え・読み替えの関数
import { OLD_SAMPLE_GROUPS, REGROUPED, SAMPLE_GROUPS, type Sample, type SampleGroup } from './samples.ts'
import { NEW_FIELDS, PLACEMENT, SMALL_GROUPS, placementProblems, regroup, renameOpened, type Placement } from './samples/placement.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

/** 欄の大きさの範囲（文書 38 の D3） */
const MIN = 8
const MAX = 25
const sizeProblems = (groups: readonly SampleGroup[], small: Record<string, string>) => groups.flatMap((g) => {
  const n = g.samples.length
  if (n > MAX) return [`${g.title}: ${n} 個（${MAX} 個まで。題材で割る）`]
  if (n < MIN && !small[g.title]) return [`${g.title}: ${n} 個（${MIN} 個に届かない理由を SMALL_GROUPS に書く）`]
  return []
})
const labels = (groups: readonly SampleGroup[]) => groups.flatMap((g) => g.samples.map((s) => s.label))

// ---- 本物の表 ----
const placed = regroup(OLD_SAMPLE_GROUPS)
check(placementProblems(OLD_SAMPLE_GROUPS), [], '表とサンプルの食い違い')
check(labels(placed).length, labels(OLD_SAMPLE_GROUPS).length, 'サンプルの総数')
check(labels(placed).sort(), labels(OLD_SAMPLE_GROUPS).sort(), '題の集まり')
check(new Set(labels(placed)).size, labels(placed).length, '同じ題が 2 か所に出ない')
{
  // 中身は写さず、同じものを入れる（App.svelte は includes で組み込みのサンプルかを見る）
  const before = new Set(OLD_SAMPLE_GROUPS.flatMap((g) => g.samples))
  check(placed.flatMap((g) => g.samples).every((s) => before.has(s)), true, '同じサンプル')
}
check(sizeProblems(placed, SMALL_GROUPS), [], '欄の大きさ')
check(Object.keys(SMALL_GROUPS).filter((t) => !placed.some((g) => g.title === t && g.samples.length < MIN)), [], '要らなくなった小さい欄の理由')
check(placed.map((g) => g.title), PLACEMENT.map((p) => p.title), '欄は表の順')
check(new Set(placed.map((g) => g.title)).size, placed.length, '欄の題は 1 回だけ')
check([...new Set(placed.map((g) => g.field))], NEW_FIELDS, '分野は D1 の 10 個で、この順')
check(placed.filter((g, i) => i > 0 && g.field !== placed[i - 1].field).length, NEW_FIELDS.length - 1, '同じ分野の欄は続けて並ぶ')
check(placed.filter((g) => NEW_FIELDS.includes(g.title)).map((g) => g.title), [], '欄と分野が同じ題だと、開閉の記憶が混ざる')
check(SAMPLE_GROUPS, REGROUPED ? placed : OLD_SAMPLE_GROUPS, '切り替えの口')

// ---- 並べ替えの関数（小さな例） ----
const s = (label: string): Sample => ({ label, items: [] })
const old: SampleGroup[] = [
  { field: '旧 1', title: 'ア', samples: ['a1', 'a2', 'a3', 'a4'].map(s) },
  { field: '旧 1', title: 'イ', samples: ['b1', 'b2'].map(s) },
  { field: '旧 2', title: 'ウ', samples: ['c1', 'c2', 'c3'].map(s) },
]
const table: Placement[] = [
  { field: '新 1', title: 'カ', from: [{ old: 'ア', labels: ['a3', 'a1'] }, { old: 'イ', rest: true }] },
  { field: '新 2', title: 'キ', from: [{ old: 'ア', rest: true }, { old: 'ウ', labels: ['c2'] }] },
  { field: '新 2', title: 'ク', from: [{ old: 'ウ', rest: true }] },
]
const shape = (groups: SampleGroup[]) => groups.map((g) => [g.field, g.title, g.samples.map((x) => x.label).join(' ')])
check(shape(regroup(old, table)), [['新 1', 'カ', 'a3 a1 b1 b2'], ['新 2', 'キ', 'a2 a4 c2'], ['新 2', 'ク', 'c1 c3']], '表の順に並ぶ')
check(placementProblems(old, table), [], '正しい表')
{
  // 途中の枝が後から足したもの: 割った欄（ア）でもまるごとの欄（イ）でも、「ほかの全部」の行き先へ
  const more = old.map((g) => ({ ...g, samples: g.title === 'ウ' ? g.samples : [...g.samples, s(g.title + '+')] }))
  check(shape(regroup(more, table)).map((g) => g[2]), ['a3 a1 b1 b2 イ+', 'a2 a4 ア+ c2', 'c1 c3'], '後から足したサンプル')
  check(placementProblems(more, table), [], '足しても表は正しい')
}
{
  // 新しい旧い欄が増えても消えない（食い違いには出る）
  const more = [...old, { field: '旧 2', title: 'エ', samples: [s('d1')] }]
  check(shape(regroup(more, table)).at(-1), ['旧 2', 'エ', 'd1'], '表に無い欄はそのまま')
  check(placementProblems(more, table), ['「ほかの全部」の行き先が 0 個: エ'], '表に無い欄')
}

// ---- 食い違いを見つける（誤った表） ----
const broken = (i: number, from: Placement['from']) => placementProblems(old, table.map((p, k) => (k === i ? { ...p, from } : p)))
check(broken(0, [{ old: 'ア', labels: ['a3', 'a9'] }, { old: 'イ', rest: true }]), ['使わない規則: ア / a9'], '無い題')
check(broken(0, [{ old: 'ア', labels: ['a3', 'b1'] }, { old: 'イ', rest: true }]), ['使わない規則: ア / b1'], 'ほかの欄の題')
check(broken(0, [{ old: 'ア', labels: ['a'] }, { old: 'イ', rest: true }]), ['使わない規則: ア / a'], '題の一部では当たらない')
check(broken(2, [{ old: 'ウ', labels: ['c2'] }, { old: 'ウ', rest: true }]), ['行き先が 2 つ: c2（キ・ク）'], '2 か所に書いた')
check(broken(2, [{ old: 'ウ', labels: ['c1'] }]), ['「ほかの全部」の行き先が 0 個: ウ'], '行き先の無い例')
check(broken(2, [{ old: 'ウ', rest: true }, { old: 'イ', rest: true }]), ['「ほかの全部」の行き先が 2 個: イ'], '「ほかの全部」が 2 か所')
check(broken(2, [{ old: 'ウ', rest: true }, { old: 'ヱ', rest: true }]), ['無い旧い欄: ヱ（ク）'], '欄の題の書き間違い')
check(broken(2, [{ old: 'ウ', rest: true }, { old: 'ウ', file: 'cube' }]), ['何も指さない規則: ウ（ク）'], 'その欄に足さないファイル')
check(placementProblems(old, [...table, { field: '新 1', title: 'ク', from: [] }]), ['新しい欄が 2 回: ク'], '同じ題の欄')

// ---- 欄の大きさ（25 と 8 は通り、26 と 7 は落ちる） ----
const sized = (n: number): SampleGroup[] => [{ field: '新', title: 'ケ', samples: Array.from({ length: n }, (_, i) => s('k' + i)) }]
check([7, 8, 25, 26].map((n) => sizeProblems(sized(n), {}).length), [1, 0, 0, 1], '大きさの境目')
check([7, 26].map((n) => sizeProblems(sized(n), { ケ: 'これから足す' }).length), [0, 1], '理由があれば小さくてよいが、大きすぎるのは落とす')

// ---- 開閉の記憶の読み替え ----
const rename = (...opened: string[]) => renameOpened(opened, old, table)
check(rename('自分のサンプル', 'イ'), ['自分のサンプル', 'カ'], 'まるごと移った欄')
check(rename('ウ'), ['ク'], '割った欄は多く移った先')
check(rename('ア'), ['カ'], '同じ数なら先に出る欄')
check(rename('旧 1', 'ア'), ['新 1', 'カ'], '分野は、開いていた欄の移った先')
check(rename('旧 2'), ['新 2'], '開いた欄の無い分野は、多く移った先')
check(rename('旧 1', '旧 2', 'ア', 'イ'), ['新 1', '新 2', 'カ'], '同じ行き先は 1 回だけ')
check(rename(), [], '何も開いていない')
check(rename('カ', '新 1', '知らない名前'), ['カ', '新 1', '知らない名前'], '旧い題名でないものはそのまま')
{
  // 本物の表: どの旧い題名も新しい題名になり、もう一度通しても変わらない
  const now = new Set([...NEW_FIELDS, ...PLACEMENT.map((p) => p.title)])
  const names = [...new Set(OLD_SAMPLE_GROUPS.flatMap((g) => [g.field, g.title]))]
  for (const opened of [...names.map((n) => [n]), names, ...OLD_SAMPLE_GROUPS.map((g) => [g.field, g.title])]) {
    const once = renameOpened(opened, OLD_SAMPLE_GROUPS)
    check(once.length > 0 && once.every((n) => now.has(n)), true, `読み替え ${opened}`)
    check(renameOpened(once, OLD_SAMPLE_GROUPS), once, `2 回目 ${opened}`)
  }
}

console.log(`samplePlacement: ok（${placed.length} 欄・${labels(placed).length} 個）`)
