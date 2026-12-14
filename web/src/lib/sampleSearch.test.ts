import { matches } from './sampleSearch.ts'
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
