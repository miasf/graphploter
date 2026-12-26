/**
 * 関係の判定の文（文書 13 docs/plan-relations.md の RL7・D4）。
 * 計算エンジンは数だけ返す（MeshResult.relation）。文は画面側で組み立てる（branchText.ts と同じ形）。
 *
 * 並び: [台, lo, hi, 調べ終えた点の数, 組の数, (格, 理由, 証拠 6 個) × 10, 右の lo, 右の hi, 予定の点の数, 左の要素の次元, 右の要素の次元,
 * 左右の台が同じか, 判定にかかった時間 ms, 前の判定を使ったか]（93 個）。
 * 台は 0 実数・1 平面（4 つ組）・2 有限（全部の組を調べた）・3 有限の標本（要素が 128 個を超える台。要素の一部を選んで調べた。#287）。要素の次元は 1（数）か 2（平面の点）で、証拠の並びをこの次元ごとに区切って読む（FN1）。格は 0 判定できない・1 証明つき（✓）・2 反例あり（✗）・3 反例なし・4 見つからない。
 * 理由は 1 全数・2 代入・3 核の形・4 引き戻した順序・5 値 = 式・6 階数（✓ と、階数で示した ✗）。
 *
 * 言い方の決まり（2.3・D4）: ✓ は証明つきだけ（理由を括弧で）。✗ は反例の点を添える。標本で反例が無かった性質は「反例なし」、
 * 存在の主張で相手が無かったものは「見つからない」（✗ は付けない）。標本だけの性質に「成り立つ」は使わない。
 * まとめは、全部 ✓ なら「→ 同値関係」、✓ と「反例なし」だけなら「同値関係の反例は見つからなかった（証明ではない）」、
 * 時間の上限で途中までなら「同値関係かは確かめ切れていません（調べた所までに反例はない）」
 */

import { branchNum } from './branchText.ts'

/** 性質の番号（core の relation::judge の EACH_HAS など） */
export const EACH_HAS = 0
export const AT_MOST_ONE = 1
export const INJECTIVE = 2
export const SURJECTIVE = 3
export const REFLEXIVE = 4
export const IRREFLEXIVE = 5
export const SYMMETRIC = 6
export const ANTISYMMETRIC = 7
export const TRANSITIVE = 8
export const COMPLETE = 9

/** 格（core の relation::judge::Grade） */
export const GRADE = { unknown: 0, proved: 1, refuted: 2, none: 3, notFound: 4 } as const

/** 並びの長さ（flatten の 90 個 ＋ 3 個） */
export const RELATION_LENGTH = 93
/** 判定にかかった時間 ms・前の判定を使ったかの位置（画面・計算担当が読む） */
export const RELATION_MS = 91
export const RELATION_REUSED = 92

/** 性質の短い名前 */
const NAMES = ['各 x に y', 'y は 1 つまで', '単射', '全射', '反射', '非反射', '対称', '反対称', '推移', '完全']

/** 証明の理由（✓ の括弧） */
const REASONS: Record<number, string> = { 1: '全数', 2: '代入', 3: '核の形', 4: '引き戻した順序', 5: '値 = 式', 6: '階数' }

/** まとめに使う性質の組 */
const MAP_SUMMARY: [string, number[]][] = [['全単射', [EACH_HAS, AT_MOST_ONE, INJECTIVE, SURJECTIVE]]]
const RELATION_SUMMARY: [string, number[]][] = [
  ['同値関係', [REFLEXIVE, SYMMETRIC, TRANSITIVE]],
  ['全順序', [REFLEXIVE, ANTISYMMETRIC, TRANSITIVE, COMPLETE]],
  ['半順序', [REFLEXIVE, ANTISYMMETRIC, TRANSITIVE]],
]

/** 性質 1 つの文。`lead` は記号と名前（✗ なら押すと印が出る語）、`rest` は続き（反例の点など） */
export interface RelationPart {
  k: number
  grade: number
  lead: string
  rest: string
}

export interface RelationText {
  /** 「[−5, 5] の 97 点で調べた」（途中までなら、そうと分かる文を添える） */
  head: string
  /** 写像の性質（0〜3） */
  map: RelationPart[]
  /** 関係の性質（4〜9）。左右の台が違えば null（出さない） */
  rel: RelationPart[] | null
  /** まとめ（「→ 同値関係」など。無ければ空） */
  mapSummary: string[]
  relSummary: string[]
  /** 時間の上限で途中まで調べたか */
  partial: boolean
}

const num = (v: number) => branchNum(v)

/** 判定の文。並びが短ければ null */
export function relationText(r: ArrayLike<number> | undefined): RelationText | null {
  if (!r || r.length < RELATION_LENGTH) return null
  const a = Array.from(r)
  const [carrier, lo, hi, samples, pairs] = a
  const [rlo, rhi, planned, dimL, dimR, same] = a.slice(85, 91)
  const plane = carrier === 1
  const finite = carrier === 2
  const sampledFinite = carrier === 3
  // 平面の台（4 つ組）はいつも 2
  const dims: [number, number] = plane ? [2, 2] : [dimL === 2 ? 2 : 1, dimR === 2 ? 2 : 1]
  const grade = (k: number) => a[5 + 8 * k]
  const reason = (k: number) => a[6 + 8 * k]
  // 1 点も調べられず、どの性質も決まらなかった（条件に ∀y∈K などがあって点で計算できない領域）: 何も言えないので、表ごと出さない
  if (planned === 0 && !finite && NAMES.every((_, k) => ![GRADE.proved, GRADE.refuted, GRADE.none, GRADE.notFound].some((g) => g === grade(k)))) return null
  const witness = (k: number) => a.slice(7 + 8 * k, 13 + 8 * k)
  const range = (x: number, y: number) => `[${num(x)}, ${num(y)}]`
  const partial = samples < planned
  const count = partial ? `${samples} / ${planned} 点` : `${planned} 点`
  let head: string
  if (finite) head = `全部の組（${pairs} 組）を調べた`
  else if (sampledFinite) head = `要素 ${partial ? `${samples} / ${planned}` : planned} 個を選んで調べた（全部の組ではない）`
  else if (plane) head = `${range(lo, hi)}² の格子 ${count}で調べた`
  else if (same === 1 || (lo === rlo && hi === rhi)) head = `${range(lo, hi)} の ${count}で調べた`
  else head = `x ∈ ${range(lo, hi)} の ${count}・y ∈ ${range(rlo, rhi)} で調べた`
  if (partial) head += '（時間の上限で途中まで）'
  const part = (k: number): RelationPart => {
    const g = grade(k)
    const name = NAMES[k]
    switch (g) {
      case GRADE.proved:
        return { k, grade: g, lead: `✓ ${name}`, rest: `（${REASONS[reason(k)] ?? '式の形'}）` }
      case GRADE.refuted:
        return { k, grade: g, lead: `✗ ${name}`, rest: `（${refutedText(k, witness(k), dims)}）` }
      case GRADE.none:
        return { k, grade: g, lead: `${name}: 反例なし`, rest: '' }
      case GRADE.notFound:
        return { k, grade: g, lead: `${name}: ${notFoundText(k, witness(k), dims)}`, rest: '' }
      default:
        return { k, grade: g, lead: `${name}: 判定できません`, rest: '' }
    }
  }
  const map = [EACH_HAS, AT_MOST_ONE, INJECTIVE, SURJECTIVE].map(part)
  const sameCarrier = same === 1
  const rel = sameCarrier ? [REFLEXIVE, IRREFLEXIVE, SYMMETRIC, ANTISYMMETRIC, TRANSITIVE, COMPLETE].map(part) : null
  const summarize = (list: [string, number[]][]) => {
    const out: string[] = []
    for (const [name, ks] of list) {
      const gs = ks.map(grade)
      // 全順序の候補なら半順序は言わない（全順序に含まれる）
      if (name === '半順序' && out.some((s) => s.includes('全順序'))) continue
      if (gs.every((g) => g === GRADE.proved)) out.push(`→ ${name}`)
      else if (gs.every((g) => g === GRADE.proved || g === GRADE.none))
        out.push(partial ? `${name}かは確かめ切れていません（調べた所までに反例はない）` : `${name}の反例は見つからなかった（証明ではない）`)
    }
    return out
  }
  return {
    head,
    map,
    rel,
    mapSummary: summarize(MAP_SUMMARY),
    relSummary: sameCarrier ? summarize(RELATION_SUMMARY) : [],
    partial,
  }
}

/**
 * 証拠の並びを要素ごとに区切って文字にする（数は 2、平面の点は (1, 2)）。並びは core の判定と同じ:
 * 0 各 x に y は [a]、1 y は 1 つまでは [a, b₁, b₂]、2 単射は [b, a₁, a₂]、3 全射は [b]、関係の性質（4〜9）は [a, b, c]（a・b・c は左の要素）
 */
function elements(k: number, w: number[], dims: [number, number]): { texts: string[]; plane: boolean } {
  const [l, r] = dims
  const shape = k === EACH_HAS ? [l] : k === AT_MOST_ONE ? [l, r, r] : k === INJECTIVE ? [r, l, l] : k === SURJECTIVE ? [r] : [l, l, l]
  const texts: string[] = []
  let at = 0
  for (const d of shape) {
    if (at + d > w.length) break
    texts.push(d === 2 ? `(${num(w[at])}, ${num(w[at + 1])})` : num(w[at]))
    at += d
  }
  while (texts.length < 3) texts.push('?')
  return { texts, plane: shape.some((d) => d === 2) }
}

/** ✗ の反例の文（括弧の中） */
function refutedText(k: number, w: number[], dims: [number, number]): string {
  const { texts, plane } = elements(k, w, dims)
  if (plane) {
    const [A, B, C] = texts
    switch (k) {
      case EACH_HAS:
        return `a = ${A} に b が無い`
      case AT_MOST_ONE:
        return `a = ${A} に b₁ = ${B}, b₂ = ${C}`
      case INJECTIVE:
        return `b = ${A} に a₁ = ${B}, a₂ = ${C}`
      case SURJECTIVE:
        return `b = ${A} になる a が無い`
      case REFLEXIVE:
        return `a = ${A}: (a, a) が入らない`
      case IRREFLEXIVE:
        return `a = ${A}: (a, a) が入る`
      case SYMMETRIC:
        return `a = ${A}, b = ${B}: (a, b) は入るが (b, a) は入らない`
      case ANTISYMMETRIC:
        return `a = ${A}, b = ${B}: (a, b) も (b, a) も入る`
      case TRANSITIVE:
        return `a = ${A}, b = ${B}, c = ${C}: (a, b)・(b, c) は入るが (a, c) は入らない`
      case COMPLETE:
        return A === B ? `a = b = ${A} のとき: (a, a) が入らない` : `a = ${A}, b = ${B}: (a, b) も (b, a) も入らない`
      default:
        return `a = ${A}`
    }
  }
  const [a, b, c] = texts
  switch (k) {
    case EACH_HAS:
      return `x = ${a} に y が無い`
    case AT_MOST_ONE:
      return `x = ${a} に y = ${b}, ${c}`
    case INJECTIVE:
      return `y = ${a} に x = ${b}, ${c}`
    case SURJECTIVE:
      return `y = ${a} になる x が無い`
    case REFLEXIVE:
      return `(${a}, ${a}) が入らない`
    case IRREFLEXIVE:
      return `(${a}, ${a}) が入る`
    case SYMMETRIC:
      return `(${a}, ${b}) は入るが (${b}, ${a}) は入らない`
    case ANTISYMMETRIC:
      return `(${a}, ${b}) も (${b}, ${a}) も入る`
    case TRANSITIVE:
      return `(${a}, ${b})・(${b}, ${c}) は入るが (${a}, ${c}) は入らない`
    case COMPLETE:
      return a === b ? `a = b = ${a} のとき: (${a}, ${a}) が入らない` : `(${a}, ${b}) も (${b}, ${a}) も入らない`
    default:
      return `x = ${a}`
  }
}

/** 「見つからない」の文（存在の主張: 0 各 x に y・3 全射） */
function notFoundText(k: number, w: number[], dims: [number, number]): string {
  const { texts, plane } = elements(k, w, dims)
  const p = texts[0]
  if (k === SURJECTIVE) return plane ? `b = ${p} になる a が見つからない` : `y = ${p} になる x が見つからない`
  return plane ? `a = ${p} に b が見つからない` : `x = ${p} に y が見つからない`
}

/**
 * 行（計算エンジン用の文字列）が、名前 `name`（1 文字の関係の名前）を関係として使っているか（D3 の (3)）:
 * 中置 `x R y`・`xRy`・逆関係 `R^(-1)`・合成 `S∘R`・同値類 `[a]_R`。集合としての使い方（`(x,y)∈D`・積分の領域 `_D`）は数えない。
 * 字面だけで見るので、呼ぶ側は「その行が name の定義を使った」（usedDefs）ときだけ聞く
 */
export function usesAsRelation(text: string, name: string): boolean {
  if ([...name].length !== 1) return false
  const n = name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const patterns = [
    // 中置: 前が値の終わり（文字・数字・閉じ括弧）、後ろが値の始まり。添字の _D は前が _ なので数えない
    new RegExp(`[A-Za-z0-9)\\]]\\s*${n}\\s*[A-Za-z0-9(]`, 'u'),
    // 逆関係 R^(-1)・R^{-1}・R⁻¹
    new RegExp(`${n}\\s*(?:\\^\\s*[({]?\\s*[-−]\\s*1|⁻¹)`, 'u'),
    // 合成 S∘R
    new RegExp(`∘\\s*${n}(?![A-Za-z])|(?<![A-Za-z])${n}\\s*∘`, 'u'),
    // 同値類 [a]_R・[a]_(R)・[a]_{R}
    new RegExp(`\\]\\s*_\\s*[({]?\\s*${n}(?![A-Za-z])`, 'u'),
  ]
  return patterns.some((p) => p.test(text))
}

/**
 * 保存データの関係の設定（判定の judge、「写像か」の色分けの counts（RL8）、有限集合の見せ方 view（FN1）。反例の印は保存しない）。
 * どれも無いか正しくなければ undefined（自動・自動・格子の点）
 */
export function savedRelation(v: unknown): { judge?: 'on' | 'off'; counts?: 'x' | 'y' | 'off'; view?: 'digraph' | 'closure' | 'hasse' | 'arrows' } | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as Record<string, unknown>
  const judge = o.judge === 'on' || o.judge === 'off' ? o.judge : undefined
  // 「写像か」の色分け（RL8。無ければ自動）
  const counts = o.counts === 'x' || o.counts === 'y' || o.counts === 'off' ? o.counts : undefined
  // 有限集合の見せ方（FN1 の有向グラフ・FN2 の推移閉包とハッセ図・FN3 の矢印図）
  const view = o.view === 'digraph' || o.view === 'closure' || o.view === 'hasse' || o.view === 'arrows' ? o.view : undefined
  return judge || counts || view ? { ...(judge ? { judge } : {}), ...(counts ? { counts } : {}), ...(view ? { view } : {}) } : undefined
}

/**
 * 凸性の並び（core の relation::order::convex::Convexity::flatten。文書 13 の PO1）: [種類（0 関数・1 集合）, 格, 横の最小, 最大, 縦の最小, 最大,
 * 標本の点の数, 組の数, 端 a の横, 縦, 端 b の横, 縦, はみ出た点の横, 縦, f(はみ出た点の横), 理由（0 はみ出た・1 定義されない・2 中の点が無い）, 時間 ms]
 */
export const CONVEX_LENGTH = 17
/** 判定にかかった時間 ms の位置 */
export const CONVEX_MS = 16

export interface ConvexText {
  /** ✗ か（lead を押すと反例の弦の印） */
  refuted: boolean
  /** 「凸でない ✗」「凸: 反例なし」「凸: 判定できません」 */
  lead: string
  /** 続き（弦と、はみ出た点・調べた範囲と点の数） */
  rest: string
}

/**
 * 凸性の文（D4 の言い方）: ✗ は弦とはみ出た点を添える。破れが無ければ「反例なし」（✓ と「凸である」は使わない。標本だけの判定なので）。
 * 例: 「凸でない ✗: 弦 (−1, −1)–(0, 0) の中の点 (−0.5, −0.5) がグラフより下」・「凸: 反例なし（[−5, 5] の 105 点）」。並びが短ければ null
 */
export function convexText(v: ArrayLike<number> | undefined): ConvexText | null {
  if (!v || v.length < CONVEX_LENGTH) return null
  const a = Array.from(v)
  const [kind, grade, x0, x1, y0, y1, samples] = a
  const set = kind === 1
  const pt = (x: number, y: number) => `(${num(x)}, ${num(y)})`
  const range = set ? `[${num(x0)}, ${num(x1)}] × [${num(y0)}, ${num(y1)}] の中の ${samples} 点` : `[${num(x0)}, ${num(x1)}] の ${samples} 点`
  const cause = a[15]
  if (grade === GRADE.refuted) {
    const [ax, ay, bx, by, px, py, fp] = a.slice(8, 15)
    const chord = `弦 ${pt(ax, ay)}–${pt(bx, by)} の中の`
    let rest: string
    if (set) rest = `${chord}点 ${pt(px, py)} が集合に入らない`
    else if (cause === 1) rest = `${chord} x = ${num(px)} で f が定義されない（定義域が凸でない）`
    else rest = `${chord}点 ${pt(px, py)} がグラフより下（f(${num(px)}) = ${num(fp)}）`
    return { refuted: true, lead: '凸でない ✗', rest: `: ${rest}` }
  }
  if (grade === GRADE.none) return { refuted: false, lead: '凸: 反例なし', rest: `（${range}）` }
  const why = cause === 2 ? (set ? '画面の中に、集合の中の点が見つからない' : '画面の横の範囲で f が定義されない') : '調べられない'
  return { refuted: false, lead: '凸: 判定できません', rest: `（${why}）` }
}
