import { exportShelf, importShelf, toSample } from './sampleShelf.ts'
import { checkSample } from './sampleChecks.ts'

function check(ok: unknown, message: string): asserts ok {
  if (!ok) throw Error(message)
}
const data = {
  id: 'a', label: 'テスト', created: 123, dims: 4, regions: { D: 'x<1' },
  items: [
    { latex: 'a=1', paramName: 'a', slider: { min: -1, max: 1, stack: false, complex: false } },
    { latex: 'y=ax', color: '#004488', ranges: { t: ['0', '1'] }, rotation: [1], folder: 12, id: 9 },
  ],
}
const json = JSON.stringify({ version: 1, samples: [data, null, { ...data, items: [{ latex: 2 }] }, data] })
const entries = importShelf(json)
const [first, broken, invalid, last] = entries
check('id' in first && 'id' in last && first.id !== last.id, '同じ ID を残さない')
check('reason' in broken && 'reason' in invalid, '壊れたデータを残す')
const text = exportShelf(entries)
check(exportShelf(importShelf(text)) === text, '書き出しと読み込み')
const more = importShelf(text, entries)[0]
check('id' in more && first.id !== more.id, '追加時の ID')
const sample = toSample(first)
checkSample(sample)
check(sample.dims === 4 && sample.regions?.D === 'x<1' && !sample.view && !sample.flat, '見え方を変えない')
check(sample.items[0].param === 'a' && sample.items[1].options?.color === '#004488', '設定を引き継ぐ')
check(sample.items.every(row => !row.options?.rotation && !row.options?.folder && !row.options?.id), '式だけを使う')
sample.items[0].options!.slider!.max = 5
check(first.items[0].slider.max === 1, '元の設定と独立')
