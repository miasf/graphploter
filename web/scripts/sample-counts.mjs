// README の「分野・欄・例・説明」の個数を、サンプルの表から数えて書き直す。
//   node --experimental-strip-types --no-warnings scripts/sample-counts.mjs [--write]
// 欄の名前の並び（「…」）は書き直さず、合わない分野を知らせるだけ
import { readFileSync, writeFileSync } from 'node:fs'
const { SAMPLE_GROUPS } = await import('../src/lib/samples.ts')
const notes = await import('../src/lib/samples/notes/index.ts')

const fields = new Map()
for (const g of SAMPLE_GROUPS) {
  const f = fields.get(g.field) ?? { groups: [], n: 0 }
  f.groups.push(g.title)
  f.n += g.samples.length
  fields.set(g.field, f)
}
const total = [...fields.values()].reduce((a, f) => a + f.n, 0)
const noted = Object.values(notes.NOTE_FIELDS).reduce((a, l) => a + l.length, 0)
const url = new URL('../../README.md', import.meta.url)
const before = readFileSync(url, 'utf8')
let text = before
  .replace(/\d+ 個のサンプルには専用の説明/, `${noted} 個のサンプルには専用の説明`)
  .replace(/分野は \d+、欄は \d+、例は \d+ 個/, `分野は ${fields.size}、欄は ${SAMPLE_GROUPS.length}、例は ${total} 個`)
for (const [name, f] of fields) {
  const line = text.split('\n').find((l) => l.includes(`- ${name}（`) && l.includes(' 欄・'))
  if (!line) { console.log(`README に無い分野: ${name}（${f.groups.length} 欄・${f.n} 個）`); continue }
  text = text.replace(line, line.replace(/（\d+ 欄・\d+ 個）/, `（${f.groups.length} 欄・${f.n} 個）`))
  for (const g of f.groups) if (!line.includes(g)) console.log(`README の ${name} に無い欄: ${g}`)
}
console.log(`分野 ${fields.size}・欄 ${SAMPLE_GROUPS.length}・例 ${total}・説明 ${noted}`)
if (process.argv.includes('--write')) writeFileSync(url, text)
console.log(text === before ? '変わらない' : process.argv.includes('--write') ? '書き直した' : '合わない（--write で書き直す）')
