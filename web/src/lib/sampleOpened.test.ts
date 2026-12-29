// 一覧の開閉の記憶（sampleOpened.ts）: 旧い題名の読み替えと書き戻し
import { loadOpened, openKey, saveOpened } from './sampleOpened.ts'
import { OLD_SAMPLE_GROUPS, SAMPLE_GROUPS } from './samples.ts'
import { exportShelf, importShelf } from './sampleShelf.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function store(text: string | null) {
  const data = new Map(text === null ? [] : [[openKey, text]])
  let writes = 0
  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => { writes++; data.set(key, value) },
    get text() { return data.get(openKey) ?? null },
    get writes() { return writes },
  }
}

// 旧い題名 → 新しい題名。書き戻した後は、読み直しても書かない
for (const [before, after] of [
  [['自分のサンプル', '解析', 'リーマン和とリーマン積分'], ['自分のサンプル', '微積分と実解析', '定積分とリーマン和']],
  [['グラフと座標', '座標系'], ['グラフと曲線・曲面', '座標系と地図']],
  [['高次元', '4次元'], ['幾何と位相', '4 次元の図形']],
  [['論理'], ['ブール代数と論理回路']],
  // 題名だけを替えた欄
  [['論理と集合', '順序と束'], ['論理と集合', '順序集合と束']],
] as const) {
  const s = store(JSON.stringify(before))
  check(loadOpened(s), after, `${before}`)
  check([s.text, s.writes], [JSON.stringify(after), 1], '書き戻し')
  check([loadOpened(s), s.writes], [after, 1], '2 回目は書かない')
}

// 新しい題名はどれも動かさない（旧い題名と同じ字の「幾何と位相」「極小曲面」なども）
for (const g of SAMPLE_GROUPS) {
  for (const opened of [[g.field], [g.title], [g.field, g.title], ['自分のサンプル', g.title, g.field]]) {
    const s = store(JSON.stringify(opened))
    check([loadOpened(s), s.writes], [opened, 0], '新しい題名')
  }
}
{
  const all = [...new Set(SAMPLE_GROUPS.flatMap((g) => [g.field, g.title]))]
  check(loadOpened(store(JSON.stringify(all))), all, '新しい題名の全部')
}

// 何も覚えていない・壊れた記憶は書き換えない。空の一覧（全部閉じた）は空のまま
for (const text of [null, '{', '"解析"', '{"a":1}']) {
  const s = store(text)
  check([loadOpened(s), s.text, s.writes], [null, text, 0], `読めない記憶 ${text}`)
}
check(loadOpened(store('[]')), [], '全部閉じた')
check(loadOpened(store('["数列",3,null]'))?.length, 1, '題名でないものは捨てる')

// 保存できない環境でも読み替えは効く
{
  const locked = { getItem: () => '["座標系"]', setItem: () => { throw new Error('満杯') } }
  check(loadOpened(locked), ['座標系と地図'], '保存できない')
  saveOpened(locked, ['数列'])
}

// 自分のサンプルの棚は、欄の題名を持たない。旧い欄と同じ名前を付けた自分のサンプルも、そのまま往復する
{
  const mine = ['数列', '論理', '自分の式'].map((label, i) => ({ id: `m${i}`, label, created: i, items: [{ latex: 'y=x' }] }))
  const text = exportShelf(mine as never)
  check(exportShelf(importShelf(text, [])), text, '自分のサンプル')
}
check(OLD_SAMPLE_GROUPS.flatMap((g) => g.samples).length, SAMPLE_GROUPS.flatMap((g) => g.samples).length, '総数')
console.log('sampleOpened.test.ts: ok')
