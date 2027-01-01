// sheetCheck.ts のテスト（渡す行の変わった行だけを計算し直す）。実行: npm test
import { SheetCheck, type SheetRow } from './sheetCheck.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

function check(actual: unknown, expected: unknown, name: string) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

/** 行（番号と文）を、上の行の条件（premiseRows.ts）を渡して計算したことにする */
const sheet = (texts: [number, string][]): SheetRow[] =>
  texts.map(([id, latex], at) => ({ id, latex, context: () => premiseRowsFor(texts.map(([, t]) => t), at, new Set()).map((k) => texts[k][1]).join('\n') }))
const settle = (c: SheetCheck, rows: SheetRow[]) => {
  const ids = c.changed(rows)
  for (const r of rows) if (ids.includes(r.id)) c.note(r.id, r.context())
  return ids
}

const given: [number, string] = [1, 'a+b=3']
const claim: [number, string] = [2, 'a^(2)+2*a*b+b^(2)=9']
{
  const c = new SheetCheck()
  const first = sheet([given, claim])
  check(first[1].context(), 'a+b=3', '上の条件を読む')
  check(c.changed(first), [], 'まだ計算していない行は頼まない')
  for (const r of first) c.note(r.id, r.context())
  check(settle(c, first), [], '変わらなければ頼まない')
  check(settle(c, sheet([claim, given])), [2, 1], '条件を下へ動かすと、上下の両方（下へ来た行は、上の等式を条件に読む）')
  check(settle(c, sheet([given, claim])), [1, 2], '戻すと、もう一度')
  check(settle(c, sheet([claim])), [2], '条件を消す')
  check(settle(c, sheet([given, claim])), [2], '元に戻す')
  check(settle(c, sheet([given, claim, [3, 'y=x']])), [], '関係のない行を足しても頼まない')
  c.forget(2)
  check(c.changed(sheet([claim, given])), [1], '消した行の覚えは残らない')
}
{
  // 渡す文が計算のたびに変わる行でも、止まる。並びが変わればまた数える
  const c = new SheetCheck()
  let n = 0
  const row: SheetRow = { id: 1, latex: 'p', context: () => String(n++) }
  c.note(1, 'x')
  let asked = 0
  for (let k = 0; k < 50; k++) asked += c.changed([row]).length
  check(asked, 4, '止まる')
  check(c.changed([{ ...row, latex: 'q' }]), [1], '書き換えたら、また頼む')
}
console.log('sheetCheck.test.ts: ok')
