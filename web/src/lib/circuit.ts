// 2 段の回路（計画 docs/plan-logic-circuits.md の BL5）。最小積和形・最小和積形の項から、ゲートの並びと Verilog の assign 文を作る。
// 描くのは CircuitDiagram.svelte、ここは数と文字だけ（npm test で確かめる）
//
// 項は [bits, mask]（mask の立ったビットの変数は項に無い。ビット 2^(n−1−k) が変数 k）。
// 和積形の節は ¬F の最小積和形の項から作る（文字を全部反転して和にする）

export type TwoLevel = 'and-or' | 'or-and' | 'nand' | 'nor'
export type GateType = 'AND' | 'OR' | 'NAND' | 'NOR'

/** 文字（変数 k の肯定・否定） */
export interface Lit {
  k: number
  pos: boolean
}

export interface Netlist {
  kind: TwoLevel
  /** 使う文字（入力の線。変数の順、肯定が先） */
  lits: Lit[]
  /** 1 段目のゲート（入力は lits の番号） */
  first: { type: GateType; inputs: number[] }[]
  /** 1 段目を通らずに 2 段目へ入る文字（1 文字だけの項・節） */
  direct: number[]
  /** 2 段目のゲート（入力が 1 つだけなら無い） */
  second: GateType | null
  /** 出力が定数（0・1）なら、その値 */
  constant: 0 | 1 | null
}

function litsOf(n: number, bits: number, mask: number, invert: boolean): Lit[] {
  const out: Lit[] = []
  for (let k = 0; k < n; k++) {
    const b = 1 << (n - 1 - k)
    if (mask & b) continue
    out.push({ k, pos: ((bits & b) !== 0) !== invert })
  }
  return out
}

/**
 * 2 段の回路。and-or・nand は最小積和形の項 `groups`、or-and・nor は ¬F の最小積和形の項 `zeros` から作る。
 * NAND 2 段の 1 文字の項 x は、2 段目に x̄ を入れる（NOR 2 段も同じ）
 */
export function twoLevel(n: number, kind: TwoLevel, groups: [number, number][], zeros: [number, number][]): Netlist {
  const sopKind = kind === 'and-or' || kind === 'nand'
  const terms = sopKind ? groups : zeros
  const base: Netlist = { kind, lits: [], first: [], direct: [], second: null, constant: null }
  // 定数: 積和形で項が無い → 0、文字の無い項がある → 1（和積形は逆）
  if (terms.length === 0) return { ...base, constant: sopKind ? 0 : 1 }
  if (terms.some(([, mask]) => mask === (1 << n) - 1)) return { ...base, constant: sopKind ? 1 : 0 }
  const termLits = terms.map(([bits, mask]) => litsOf(n, bits, mask, !sopKind))
  // NAND・NOR の 1 文字の項は反転した文字を 2 段目へ
  const flipSingle = kind === 'nand' || kind === 'nor'
  const used: Lit[] = []
  const index = (l: Lit) => {
    let j = used.findIndex((u) => u.k === l.k && u.pos === l.pos)
    if (j < 0) {
      used.push(l)
      j = used.length - 1
    }
    return j
  }
  const firstType: GateType = kind === 'and-or' ? 'AND' : kind === 'or-and' ? 'OR' : kind === 'nand' ? 'NAND' : 'NOR'
  const pending: { single: Lit | null; inputs: Lit[] }[] = termLits.map((ls) =>
    ls.length === 1 ? { single: flipSingle ? { k: ls[0].k, pos: !ls[0].pos } : ls[0], inputs: [] } : { single: null, inputs: ls },
  )
  for (const p of pending) {
    if (p.single) index(p.single)
    else p.inputs.forEach(index)
  }
  used.sort((a, b) => a.k - b.k || Number(b.pos) - Number(a.pos))
  const at = (l: Lit) => used.findIndex((u) => u.k === l.k && u.pos === l.pos)
  const first = pending.filter((p) => !p.single).map((p) => ({ type: firstType, inputs: p.inputs.map(at) }))
  const direct = pending.filter((p) => p.single).map((p) => at(p.single as Lit))
  const secondType: GateType = kind === 'and-or' ? 'OR' : kind === 'or-and' ? 'AND' : kind === 'nand' ? 'NAND' : 'NOR'
  const inputs = first.length + direct.length
  // 入力が 1 つだけなら 2 段目は要らない（NAND・NOR の 1 つの項は、2 段目が反転の役なので残す）
  const second = inputs > 1 || flipSingle ? secondType : null
  return { kind, lits: used, first, direct, second, constant: null }
}

/** ゲートの数（NOT・1 段目・2 段目）と入力の数の合計 */
export function gateCounts(net: Netlist): { not: number; gates: Record<string, number>; inputs: number } {
  const not = new Set(net.lits.filter((l) => !l.pos).map((l) => l.k)).size
  const gates: Record<string, number> = {}
  for (const g of net.first) gates[g.type] = (gates[g.type] ?? 0) + 1
  if (net.second) gates[net.second] = (gates[net.second] ?? 0) + 1
  const inputs = net.first.reduce((s, g) => s + g.inputs.length, 0) + (net.second ? net.first.length + net.direct.length : 0)
  return { not, gates, inputs }
}

/** Verilog の名前（英数字と _ だけ。p_{1} → p_1） */
export function verilogName(latex: string): string {
  const s = latex.replace(/\\([A-Za-z]+)/g, '$1').replace(/[{}]/g, '').replace(/[^A-Za-z0-9_]/g, '_')
  return /^[A-Za-z_]/.test(s) ? s : `v_${s}`
}

/** 最小積和形の Verilog の assign 文（D13）: `assign F = (A & ~B) | C;` */
export function verilogAssign(name: string, vars: string[], groups: [number, number][]): string {
  const n = vars.length
  const names = vars.map(verilogName)
  const out = verilogName(name)
  if (groups.length === 0) return `assign ${out} = 1'b0;`
  const terms = groups.map(([bits, mask]) => {
    const ls = litsOf(n, bits, mask, false)
    if (ls.length === 0) return null
    const t = ls.map((l) => (l.pos ? names[l.k] : `~${names[l.k]}`))
    return t.length === 1 ? t[0] : `(${t.join(' & ')})`
  })
  if (terms.some((t) => t === null)) return `assign ${out} = 1'b1;`
  return `assign ${out} = ${terms.join(' | ')};`
}
