// スライダーを動かしたとき、その名前を使う行を、書いた文字と、別の行の定義をたどって見分ける。
// 計算エンジンの返事の「使った名前」には、式をそのまま数にする計算で使った文字が入る。別の読み方をする行
// （四元数の積・数列の空間・行列のべき乗・パウリ行列の展開・群の軌道 O((a,b,c)) など）では入らないことがあり、
// その行は動かしても計算し直されず、前の値の答えと図が残っていた。

import { writesName } from './staleReply.ts'

export interface ReadingRow {
  id: number
  latex: string
  /** 行が決める名前 */
  def?: string
  usedParams: readonly string[]
  /** 計算エンジンが使った定義の名前（自分の名前も入ることがある） */
  usedDefs?: readonly string[]
  /** ⚙ の値。文字で書いた値（群の図の生成元 gens = 'g' など）は、スライダーの名前を読む */
  view?: Readonly<Record<string, unknown>>
}

/** 定義の左辺 f\left(a, b\right)= に書いた引数の文。引数の文字は、同じ名前のスライダーではない */
const argumentsOf = (latex: string): string => /^[^=]*?\\left\(((?:(?!\\right\)).)*)\\right\)\s*=/.exec(latex)?.[1] ?? ''

/** 環境の名前 \begin{pmatrix}・文 \text{ in }・集合の字 \mathbb{R}・2 字以上の演算子の名前 \operatorname{tr} の中の文字は、1 字の名前ではない */
const writes = (latex: string, name: string): boolean => {
  const bare = latex.replace(/\\(?:begin|end|text|mathbb)\s*\{[^{}]*\}/g, ' ')
  return writesName(name.length > 1 ? bare : bare.replace(/\\(?:operatorname\*?|mathrm)\s*\{[^{}]{2,}\}/g, ' '), name)
}
/** 引数の文字を除いて、名前を書いているか */
const writesFree = (latex: string, name: string): boolean => writes(latex, name) && !writes(argumentsOf(latex), name)

/** ⚙ の値の文に、名前が語として書いてあるか（'graph' の中の g は数えない） */
const inSettings = (view: ReadingRow['view'], name: string): boolean =>
  Object.values(view ?? {}).some((v) => typeof v === 'string' && v.split(/[^A-Za-z0-9_]+/).includes(name))

/** 行がそのまま使う定義の名前。計算エンジンの返事に無ければ（まだ計算していない隠した行など）、書いた文字から広めに拾う */
function definitionsOf(row: ReadingRow, defined: ReadonlyMap<string, ReadingRow[]>): string[] {
  const told = (row.usedDefs ?? []).filter((n) => n !== row.def)
  if (told.length > 0) return told
  return [...defined.keys()].filter((n) => n !== row.def && writes(row.latex, n))
}

/** 名前 `names` のどれかを、直に書くか、定義の行を通して使う行の番号。書いた文字で広めに見分ける（余分に計算し直しても、答えは変わらない） */
export function readersThrough(rows: readonly ReadingRow[], names: readonly string[]): Set<number> {
  const defined = new Map<string, ReadingRow[]>()
  for (const r of rows) if (r.def !== undefined) defined.set(r.def, [...(defined.get(r.def) ?? []), r])
  const out = new Set<number>()
  if (names.length === 0) return out
  // その名前の文字で決まる定義から、使う定義へ順に広げる
  const moved = new Set<string>()
  const uses = new Map(rows.map((r) => [r.id, definitionsOf(r, defined)]))
  for (const [name, defs] of defined) {
    const direct = defs.some((d) => names.some((n) => d.usedParams.includes(n) || writesFree(d.latex, n)))
    if (direct) moved.add(name)
  }
  for (let before = -1; before !== moved.size; ) {
    before = moved.size
    for (const [name, defs] of defined) if (defs.some((d) => uses.get(d.id)!.some((n) => moved.has(n)))) moved.add(name)
  }
  for (const r of rows) if (names.some((n) => writesFree(r.latex, n) || inSettings(r.view, n)) || uses.get(r.id)!.some((n) => moved.has(n))) out.add(r.id)
  return out
}
