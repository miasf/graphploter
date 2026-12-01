// 2 段の回路と Verilog のテスト（文書 9 の BL5）
import { gateCounts, multiDiagram, sharedRows, toDiagram, twoLevel, verilogAssign } from './circuit.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  const g = JSON.stringify(got)
  const w = JSON.stringify(want)
  if (g !== w) {
    failures++
    console.error(`✗ ${name}\n  結果: ${g}\n  期待: ${w}`)
  }
}

// Σm(0,1,2,5,8,9,10) = B̄C̄ + B̄D̄ + ĀC̄D（[bits, mask]。変数 A=8, B=4, C=2, D=1）
const groups: [number, number][] = [
  [0b0000, 0b1001],
  [0b0000, 0b1010],
  [0b0001, 0b0100],
]
// ¬F = AB + BD̄ + CD → 節 (Ā+B̄)(B̄+D)(C̄+D̄)
const zeros: [number, number][] = [
  [0b1100, 0b0011],
  [0b0100, 0b1010],
  [0b0011, 0b1100],
]
const andOr = twoLevel(4, 'and-or', groups, zeros)
check('AND–OR はゲート 4 つと NOT 4 つ', gateCounts(toDiagram(andOr, 'F')), { not: 4, gates: { AND: 3, OR: 1 }, inputs: 10 })
check('OR–AND', gateCounts(toDiagram(twoLevel(4, 'or-and', groups, zeros), 'F')).gates, { OR: 3, AND: 1 })
check('NAND 2 段', gateCounts(toDiagram(twoLevel(4, 'nand', groups, zeros), 'F')).gates, { NAND: 4 })
// 1 文字の項は NAND 2 段で反転して 2 段目へ: F = C + AB → NAND(NAND(A,B), C̄)
const nand = twoLevel(3, 'nand', [[0b001, 0b110], [0b110, 0b001]], [])
check('NAND の 1 文字の項', [nand.direct.map((j) => nand.lits[j]), nand.first.length], [[{ k: 2, pos: false }], 1])
check('定数 1', twoLevel(2, 'and-or', [[0, 3]], []).constant, 1)
check('定数 0', twoLevel(2, 'and-or', [], []).constant, 0)

// Verilog: 真理値表と同じ（JS で評価する）
const vars = ['A', 'B', 'C', 'D']
const text = verilogAssign('F', vars, groups)
check('assign 文', text, 'assign F = (~B & ~C) | (~B & ~D) | (~A & ~C & D);')
const expr = text.replace(/^assign F = /, '').replace(/;$/, '')
const want = [0, 1, 2, 5, 8, 9, 10]
let bad = 0
for (let m = 0; m < 16; m++) {
  const env = Object.fromEntries(vars.map((v, k) => [v, (m >> (3 - k)) & 1]))
  const js = expr.replace(/[A-D]/g, (v) => String(env[v])).replace(/~(\d)/g, (_s, d) => String(1 - Number(d)))
  const value = Function(`return (${js}) & 1`)() as number
  if ((value === 1) !== want.includes(m)) bad++
}
check('assign 文の真理値表', bad, 0)
check('定数の assign', verilogAssign('F', vars, []), "assign F = 1'b0;")
check('名前の添字', verilogAssign('F_{1}', ['p_{1}'], [[1, 0]]), 'assign F_1 = p_1;')

// 多出力（BL6）: 全加算器 S = ĀB̄C + ĀBC̄ + AB̄C̄ + ABC、K = AB + AC + BC（共有する積項は無い）
const fa = multiDiagram(3, [
  { name: 'S', groups: [[0b001, 0], [0b010, 0], [0b100, 0], [0b111, 0]] },
  { name: 'K', groups: [[0b110, 0b001], [0b101, 0b010], [0b011, 0b100]] },
])
check('全加算器のゲート', gateCounts(fa).gates, { AND: 7, OR: 2 })
check('全加算器は共有なし', sharedRows(fa), [])
// F = AB + C、G = AB + D̄: AB を共有、C と D̄ は直接
const sh = multiDiagram(4, [
  { name: 'F', groups: [[0b1100, 0b0011], [0b0010, 0b1101]] },
  { name: 'G', groups: [[0b1100, 0b0011], [0b0000, 0b1110]] },
])
check('AB の AND は 1 つ', gateCounts(sh).gates, { AND: 1, OR: 2 })
check('共有する行', sharedRows(sh), [0])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('circuit.ts: すべて成功')
