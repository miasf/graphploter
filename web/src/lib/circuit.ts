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

/** 回路図の 1 行（1 段目のゲートか、2 段目へ直接入る文字） */
export type Row = { gate: number } | { lit: number }

/** 回路図（出力がいくつでもよい）。1 段目のゲートは出力どうしで共有する */
export interface Diagram {
  lits: Lit[]
  first: { type: GateType; inputs: number[] }[]
  rows: Row[]
  outputs: { name: string; second: GateType | null; rows: number[]; constant: 0 | 1 | null }[]
}

/** 1 出力の回路を回路図にする */
export function toDiagram(net: Netlist, name: string): Diagram {
  const rows: Row[] = [...net.first.map((_, gate) => ({ gate })), ...net.direct.map((lit) => ({ lit }))]
  return { lits: net.lits, first: net.first, rows, outputs: [{ name, second: net.second, rows: rows.map((_, k) => k), constant: net.constant }] }
}

/**
 * 多出力の AND–OR の回路図（文書 9 の BL6）。出力ごとの最小積和形の項から作り、同じ積項（同じ文字の組）の AND ゲートは 1 つにまとめる
 */
export function multiDiagram(n: number, outputs: { name: string; groups: [number, number][] }[]): Diagram {
  const lits: Lit[] = []
  const litIndex = (l: Lit) => {
    let j = lits.findIndex((u) => u.k === l.k && u.pos === l.pos)
    if (j < 0) {
      lits.push(l)
      j = lits.length - 1
    }
    return j
  }
  // 先に全部の文字を集めて並べる（変数の順、肯定が先）
  for (const o of outputs) for (const [bits, mask] of o.groups) litsOf(n, bits, mask, false).forEach(litIndex)
  lits.sort((a, b) => a.k - b.k || Number(b.pos) - Number(a.pos))
  const at = (l: Lit) => lits.findIndex((u) => u.k === l.k && u.pos === l.pos)
  const first: Diagram['first'] = []
  const rows: Row[] = []
  const rowOf = new Map<string, number>()
  const outs: Diagram['outputs'] = outputs.map((o) => {
    if (o.groups.length === 0) return { name: o.name, second: null, rows: [], constant: 0 as const }
    if (o.groups.some(([, mask]) => mask === (1 << n) - 1)) return { name: o.name, second: null, rows: [], constant: 1 as const }
    const mine: number[] = []
    for (const [bits, mask] of o.groups) {
      const ls = litsOf(n, bits, mask, false).map(at)
      const key = ls.join(',')
      let r = rowOf.get(key)
      if (r === undefined) {
        if (ls.length === 1) rows.push({ lit: ls[0] })
        else {
          first.push({ type: 'AND', inputs: ls })
          rows.push({ gate: first.length - 1 })
        }
        r = rows.length - 1
        rowOf.set(key, r)
      }
      mine.push(r)
    }
    return { name: o.name, second: mine.length > 1 ? ('OR' as const) : null, rows: mine, constant: null }
  })
  return { lits, first, rows, outputs: outs }
}

/** 2 つ以上の出力が使う行（共有する積項） */
export function sharedRows(d: Diagram): number[] {
  return d.rows.map((_, r) => r).filter((r) => d.outputs.filter((o) => o.rows.includes(r)).length > 1)
}

/** ゲートの数（NOT・1 段目・2 段目）と入力の数の合計 */
export function gateCounts(d: Diagram): { not: number; gates: Record<string, number>; inputs: number } {
  const not = new Set(d.lits.filter((l) => !l.pos).map((l) => l.k)).size
  const gates: Record<string, number> = {}
  for (const g of d.first) gates[g.type] = (gates[g.type] ?? 0) + 1
  let inputs = d.first.reduce((s, g) => s + g.inputs.length, 0)
  for (const o of d.outputs) {
    if (!o.second) continue
    gates[o.second] = (gates[o.second] ?? 0) + 1
    inputs += o.rows.length
  }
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
