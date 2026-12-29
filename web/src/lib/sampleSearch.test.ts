import { inCategory, matches } from './sampleSearch.ts'
import { SAMPLE_GROUPS } from './samples.ts'

for (const [query, label, title, expected] of [
  ['ガウス', 'ガウス曲面', '曲面', true],
  ['x2', 'z = (x² − y²)/4', '', true],
  ['Ｘ２ 曲面', 'x²', '曲面', true],
  ['積分', '面積', '積分の見せ方', true],
  ['  ', '曲線', '', true],
  ['行列', '曲線', '', false],
] as const) {
  if (matches(query, label, title) !== expected) throw Error(query)
}
for (const group of SAMPLE_GROUPS) {
  if (!group.field || !group.samples.every(s => matches(group.title, s.label, group.title))) throw Error(group.title)
}

const items = [{ latex: '\\sin\\left(x\\right)+y^{2}' }, { latex: '\\operatorname{floor}(\\pi t)' }]
for (const query of ['がうす ＳＩＮ(x)', '曲面 y^2', 'floor(πt)', 'sin floor']) {
  if (!matches(query, 'ガウス', '曲面', items)) throw Error(query)
}
for (const query of ['sin(y)', 'operatorname', 'sin 積分', '\\']) {
  if (matches(query, 'ガウス', '曲面', items)) throw Error(query)
}

if (!matches('sin(x)', '', '', [{ latex: '\\sin x\\cos y' }])) throw Error('sin x')


// 数と「次元」の間の空きは、あってもなくても同じ言葉
for (const [query, label, want] of [['4次元', '4 次元の箱', true], ['4 次元', '4次元の箱', true], ['３ 次元', '3次元', true], ['4 次元', '3 次元の 4 点', false]] as const) {
  if (matches(query, label, '') !== want) throw Error(query)
}

// 絞り込み: 目印・分野・欄。目印のときだけ目印を調べる
{
  const none = () => { throw Error('目印を調べた') }
  for (const [category, field, title, want] of [
    ['', '線型代数', '行列式', true],
    ['分野:線型代数', '線型代数', '行列式', true],
    ['分野:線型代数', '代数と数論', '約数と素数', false],
    ['分野:行列式', '線型代数', '行列式', false],
    ['欄:行列式', '線型代数', '行列式', true],
    ['欄:行列式', '線型代数', '行列と線形変換', false],
    ['欄:線型代数', '線型代数', '行列式', false],
  ] as const) if (inCategory(category, field, title, none) !== want) throw Error(category)
  if (!inCategory('目印:音', '', '', () => ['動く', '音']) || inCategory('目印:音', '', '', () => ['動く'])) throw Error('目印')
  // どの分野・欄の選択肢も 1 件以上あり、分野の全部は欄の合計と同じ
  const count = (category: Parameters<typeof inCategory>[0]) => SAMPLE_GROUPS.filter(g => inCategory(category, g.field, g.title, none)).reduce((n, g) => n + g.samples.length, 0)
  for (const field of new Set(SAMPLE_GROUPS.map(g => g.field))) {
    const parts = SAMPLE_GROUPS.filter(g => g.field === field).map(g => count(`欄:${g.title}`))
    if (parts.includes(0) || count(`分野:${field}`) !== parts.reduce((a, b) => a + b)) throw Error(field)
  }
}
