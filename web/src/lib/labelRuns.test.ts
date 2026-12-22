// node --experimental-strip-types src/lib/labelRuns.test.ts
import { evenRuns } from './views/labelRuns.ts'

let failures = 0
const check = (name: string, ok: boolean) => {
  console.log(`${ok ? 'ok ' : 'NG '} ${name}`)
  if (!ok) failures++
}
const label = (x: number, y: number, text: string) => ({ text, at: [x, y, 0] as const })

// 格子の見出し: 行（縦）の後ろに列（横）が続く
const rows = Array.from({ length: 10 }, (_, k) => label(-25, -k, String(k)))
const cols = Array.from({ length: 12 }, (_, k) => label(-24 + 3 * k, 1, String(3 * k - 24)))
const both = evenRuns([...rows, ...cols])
check('行の番号', both.slice(0, 10).every((t, k) => t?.k === k && t.gap[0] === 0 && t.gap[1] === 1))
check('列の番号は、行の後ろで 0 から', both.slice(10).every((t, k) => t?.k === k && t.gap[0] === 3 && t.gap[1] === 0))
check('いちばん長い字', both[10]?.widest === '-24' && both[0]?.widest === '0')
// 間引かないもの
check('短い並び', evenRuns(rows.slice(0, 5)).every((t) => t === null))
check('等間隔でない点', evenRuns([0, 1, 3, 4, 7, 9, 10, 14].map((x) => label(x, 0, 'a'))).every((t) => t === null))
check('斜めの並び', evenRuns(rows.map((_, k) => label(k, k, 'P'))).every((t) => t === null))
check('同じ所に重なる札', evenRuns(rows.map(() => label(1, 1, 'P'))).every((t) => t === null))
check('1 個・0 個', evenRuns([label(0, 0, 'a')]).length === 1 && evenRuns([]).length === 0)

if (failures > 0) throw new Error(`${failures} 件失敗`)
