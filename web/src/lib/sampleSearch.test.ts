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
