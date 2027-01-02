// 空のシートに打った行の一覧から、画面が計算エンジンに渡すもの（行の文・一緒に渡すほかの行・スライダー）を、画面を起こさずに求める。
// 答えの表の行を「画面の道」で確かめる道具（core/scripts/rows/screen.mjs）とテスト（screenRows.test.ts）が使う。
//
// App.svelte の currentDefinitions と同じ部品（valueDefs・axiomRows・premiseRows など）を、同じ順に使う。画面では計算エンジンの答えを見て
// 決める所（値の決まる行がスライダーか・定義の名前）は、文の形だけで決める。写していないもの: 座標系・⚙・行を合わせた図（jointRows・spanRows）・
// メモの行のまとまり。本物の画面の渡した文と比べた数は core/scripts/rows/README.md
import { axiomNames } from './axiomRows.ts'
import { barredMeans } from './barredMeans.ts'
import { cliffordNames, cliffordRules, UNITS_RULE } from './cliffordRows.ts'
import { resolveDeclarations } from './declarations.ts'
import { DUAL_RULE, dualNames, exteriorContext, exteriorNames, usesDual } from './exteriorRows.ts'
import { definesStar, latexToText, ownCapitals, setNamedSubscripts, setOwnCapitals, setStarOperation } from './latex.ts'
import { givesMoment, lawNames } from './lawRows.ts'
import { definedNames } from './manyDefinitions.ts'
import { namedSubscripts } from './namedSubscripts.ts'
import { givenConditions, NEXT_ROW, solutionUses } from './odeConditions.ts'
import { loneStates, odeTakenNames, plainStates, writtenStates } from './odeSystems.ts'
import { operationAxiomNames } from './operationAxioms.ts'
import { digitDefinitionName, functionDefinitionName, inListOrder, sequenceDefinitionName, repeatKey, statementName } from './params.ts'
import { productNames } from './productRows.ts'
import { setTableNames } from './setTables.ts'
import { letterValueName, valueDefinitionNames } from './valueDefs.ts'
import { asEquality, leftName, restatedDefinition } from './repeatedValue.ts'
import { valueTableRows } from './valueTables.ts'
import { laterEquations, vectorStates, vectorTaken } from './vectorOde.ts'
import { complexRowsFor, unitPoints } from './views/complexRows.ts'
import { curveRowsFor, equationOfMotion, graphsOfDefinitions, readsCurve, writtenAsFunction } from './views/curveRows.ts'
import { formalRowsFor } from './views/formalRows.ts'
import { groupRowsFor } from './views/groupRows.ts'
import { isLagInput, lagRows } from './views/lagRows.ts'
import { laterRelation } from './views/laterRelation.ts'
import { definedName, namesOf } from './views/linkedRows.ts'
import { rowText, withLineMark } from './views/lineMark.ts'
import { numberedOdeNames } from './views/numberedOde.ts'
import { isConclusion, premiseRowsFor } from './views/premiseRows.ts'
import { primitiveRowsFor, sliderConditions } from './views/primitiveRows.ts'
import { isCompanionRow, isRangeRow, readsRanges } from './views/quotientRows.ts'
import { statementRowsFor } from './views/statementRows.ts'
import { relationDefinitionName } from './views/structureKind.ts'
import { viewDefinitionName } from './views/viewNames.ts'

export interface SentRow {
  /** 計算エンジンに渡す文（スライダーの行・変換できない行は null） */
  text: string | null
  /** スライダーの行 a=2 の文（説明の文は、`given` と一緒に渡して求める） */
  slider?: string
  /** 新しく打った行の印（⚙ の line=true） */
  line: boolean
  /** 一緒に渡すほかの行 */
  given: string[]
}
export interface Sent {
  rows: SentRow[]
  /** スライダーの名前と値 */
  sliders: [string, number][]
}

const SET_DEF_HEAD = /^\s*(?:@arrow\s+)?([A-Za-z]\d*|\{\w+\})\s*=.*([⦃∪∩∖△ᶜ∁∂]|@(cl|interior|ext|coprod)\b|[A-Z⦄)]\s*[⊔⨿])/
const NUMBER_SET_HEAD = /^\s*([A-Za-z]\d*|\{\w+\})\s*=\s*[ℝℤℕℚℂ][ℝℤℕℚℂ×^()\d\s]*$/
const POINT_LIST_HEAD = /^\s*([A-Za-z])_?(\d*)\s*=\s*\[\s*\(/

/** 文の形だけで分かる定義の名前（App.svelte の readDefinitionName） */
function definitionName(source: string): string | null {
  const listed = definedNames(source)
  if (listed.length > 0) return listed[0]
  const list = POINT_LIST_HEAD.exec(source)
  if (list) return list[1] + list[2]
  return (
    statementName(source) ?? digitDefinitionName(source) ?? relationDefinitionName(source) ?? functionDefinitionName(source) ??
    (source.match(SET_DEF_HEAD) ?? source.match(NUMBER_SET_HEAD))?.[1] ?? sequenceDefinitionName(source) ?? viewDefinitionName(source)
  )
}

/** 計算エンジンが定義と答えるはずの行 {eta}=ydx・m={ord}_0f の名前（画面は、答えの `def` で知る）。文字の関係 a=b・c=a+b と、座標の行は除く */
function answered(source: string): string | null {
  const name = definedName(source)
  if (name === null || (/^(?:[xyzwr]|theta|phi|rho)$/.test(name) && !/^\s*[a-z]_\d/.test(source)) || /[⇒⇔∧∨<>≤≥≠]/.test(source)) return null
  const right = source.slice(source.indexOf('=') + 1)
  return /\{(?!alpha|beta|gamma|delta|lambda|omega|zeta|xi|eta|varepsilon|kappa)\w{2,}\}|\d\s+\d|(?<![A-Za-z])d\s*[xyz](?![a-z])|[xyz]\s*d\s*[xyz]|(?<![A-Za-z])[xyz](?![a-z])/.test(right) || (namesOf(right).size === 0 && /i/.test(right)) ? name : null
}

/** 数だけの式 3・-1.5・1/2・2π・√3 の値（前のスライダーの文字もよい） */
function amount(text: string, known: ReadonlyMap<string, number>): number | null {
  // 置換 (1 2 3) は数でない
  if (/\d\s+\d/.test(text)) return null
  const js = text.replace(/\s+/g, '').replace(/\^\(°\)|°/g, '*(pi/180)').replace(/sqrt\(/g, 'Math.sqrt(').replace(/\{?(?<![A-Za-z])pi(?![a-z])\}?/g, '(Math.PI)').replace(/\^/g, '**').replace(/(\d|\))(?=\(|M)/g, '$1*')
  const named = js.replace(/Math\.(?:sqrt|PI)|\{(\w+)\}|[A-Za-z]/g, (n, greek?: string) => (n.startsWith('Math') ? n : known.has(greek ?? n) ? `(${known.get(greek ?? n)})` : '?'))
  if (!/^(?:[\d.+\-*/()]|Math\.(?:sqrt|PI))+$/.test(named)) return null
  try {
    const v = Function(`return (${named.replace(/\)(?=[\d(])/g, ')*')})`)() as unknown
    return typeof v === 'number' && Number.isFinite(v) ? v : null
  } catch {
    return null
  }
}

/** スライダーの行 a=2・a_1=1・θ=π/3 の、名前と値（e・i・座標は除く） */
function slider(source: string | null, known: ReadonlyMap<string, number>): [string, number] | null {
  const m = source === null ? null : /^\s*(?:([A-Za-z])|\{(\w+)\}|(theta|phi|rho|sigma|tau|mu|nu|psi))(?:_(\d+)|_\((\d+)\))?\s*=([^=<>≤≥≠∈]+)$/.exec(source)
  if (!m || (/^[xyzei]$/.test(m[1] ?? '') && (m[4] ?? m[5]) === undefined)) return null
  const v = amount(m[6], known)
  return v === null ? null : [(m[1] ?? m[2] ?? m[3]) + (m[4] ?? m[5] ?? ''), v]
}

/** 一覧の行（LaTeX。1 行に 1 つの式）を空のシートに打ったときに、行ごとに渡すもの */
export function sentRows(latexes: readonly string[]): Sent {
  setStarOperation(definesStar([...latexes]))
  setOwnCapitals(ownCapitals([...latexes]))
  setNamedSubscripts([...namedSubscripts([...latexes]), ...barredMeans([...latexes])])
  try {
    return sent(latexes)
  } finally {
    setStarOperation(false)
    setOwnCapitals('')
    setNamedSubscripts([])
  }
}

function sent(latexes: readonly string[]): Sent {
  const views = latexes.map((l) => withLineMark(undefined, '', l))
  const texts = latexes.map((l, k) => {
    try {
      return rowText(l, views[k])
    } catch {
      return null
    }
  })
  const values = new Map<string, number>()
  const metric = texts.some((t) => t !== null && /^\s*ds\^\(2\)\s*=/.test(t))
  const headed = new Map<string, boolean>()
  const param = texts.map((t) => {
    const s = slider(t, values)
    // 同じ名前の 2 行目は、スライダーでなく等式。計量の行の下の K=-1・R=0 は、曲率の主張
    const name = leftName(t, headed)
    if (name === undefined) headed.set(/^\s*([^\s=<>!()]+)\s*=/.exec(t ?? '')?.[1].replace(/^\{(\w+)\}$/, '$1').replace(/^([A-Za-z])_(\d+)$/, '$1$2') ?? '', true)
    // 上の行 I=∫… の下の I=1/2 は、スライダーでなく等式（App.svelte の repeatedParams）
    if (s === null || values.has(s[0]) || name !== undefined || (metric && /^[KR]$/.test(s[0]))) return false
    values.set(...s)
    return true
  })
  const sliders = new Set(values.keys())
  /** スライダーの行を除いた文 */
  const plain = texts.map((t, k) => (param[k] ? null : t))

  // 定義の名前（App.svelte の valueDefs・valueTables・axiomRows・defNameOf）
  const clifford = cliffordRules(plain, sliders)
  const heads = plain.map((s) => (s === null ? null : definitionName(s)))
  const functions = [...heads.flatMap((n) => (n === null ? [] : [n.replace(/^\{|\}$/g, '')])), ...plain.flatMap((s) => (s === null ? [] : definedNames(s)))]
  const valued = valueDefinitionNames(plain.map((s, k) => (heads[k] === null ? s : null)), functions, sliders, clifford === UNITS_RULE)
  const taken = new Set([...sliders, ...valued.filter((n) => n !== null)])
  const covectors = dualNames(texts)
  const wedge = exteriorContext(plain)
  const products = productNames(texts, sliders)
  const byKind = [axiomNames(plain, taken), products, cliffordNames(plain, sliders), exteriorNames(plain, taken, covectors), setTableNames(plain, taken), operationAxiomNames(plain, taken), lawNames(plain), numberedOdeNames(plain)]
  const axioms = plain.map((_, k) => byKind.reduce<string | null>((n, list) => n ?? list[k] ?? null, null))
  const tables = valueTableRows(texts.map((source, k) => ({ source, param: param[k] ? slider(source, new Map())?.[0] : undefined })))
  const points = new Set([...sliderConditions(plain, sliders), ...unitPoints(plain)])
  const valuedW = plain.some((s) => s !== null && letterValueName(s, 3) === 'w')
  const nameOf = (k: number) => (points.has(k) || plain[k] === null ? null : (axioms[k] ?? tables.get(k) ?? heads[k] ?? valued[k] ?? letterValueName(plain[k]!, 3, valuedW) ?? answered(plain[k]!)))

  // 同じ名前の 2 つ目の定義
  const seen = new Set<string>()
  const shadowed = plain.map((s, k) => {
    const name = s === null || axioms[k] !== null || sequenceDefinitionName(s) ? null : nameOf(k)
    if (name === null) return false
    const key = tables.has(k) || givesMoment(s!) ? `${name} ${s!.replace(/\s/g, '')}` : repeatKey(name, s!, seen)
    return seen.has(key) || (seen.add(key), false)
  })
  // 上の行が決めた名前の 2 行目 U=⦃1,5⦄・I=1/6 は、等式に言い直して聞く（App.svelte の restatedDefinition・repeatedParams）
  const settled = new Map<string, boolean>([])
  const asked = texts.map((s, k) => {
    if (s === null) return null
    const again = !param[k] && shadowed[k] && !tables.has(k) ? restatedDefinition(s, nameOf(k)!, views[k]?.line === true) : null
    const own = param[k] ? slider(s, values)![0] : leftName(s, settled)
    const repeated = own !== undefined && settled.has(own)
    if (own !== undefined && !repeated) settled.set(own, true)
    return again ?? (repeated ? asEquality(s) : s)
  })
  const declared = resolveDeclarations(plain.map((text, id) => ({ id, text }))).lines
  const lags = lagRows(plain)

  // 微分方程式の行と、条件・解の値
  const odes = latexes.flatMap((latex, id) => (param[id] ? [] : [{ id, latex }]))
  const later = laterEquations(odes)
  const odeTaken = vectorTaken(odes, odeTakenNames([...latexes]))
  const states = odes.map(({ id, latex }) => {
    const own = later.has(id) ? null : (vectorStates(latex) ?? writtenStates(latex, undefined) ?? plainStates(latex, sliders))
    const defined = own?.some((s) => odeTaken.has(s.replace(/\(.*$/, ''))) && (loneStates(latex) ?? vectorStates(latex))?.[0] === own[0]
    return { id, latex, states: own === null || defined ? undefined : own, vector: vectorStates(latex) !== null }
  })
  const uses = solutionUses(states, givenConditions(states, odeTaken), odeTaken)

  const rows = latexes.map((latex, at): SentRow => {
    const text = plain[at]
    const line = views[at]?.line === true
    const group = groupRowsFor(texts, param, at)
    if (text === null) return param[at] ? { text, slider: texts[at]!, line, given: [...plain.filter((s, k) => s !== null && nameOf(k) !== null && !shadowed[k]).map((s) => s!), ...group] } : { text, line, given: [] }
    const out: string[] = wedge !== null && axioms[at] !== null ? [wedge] : []
    const add = (t: string | null) => t !== null && !out.includes(t) && out.push(t)
    if (clifford === UNITS_RULE) add(UNITS_RULE)
    declared.get(at)?.forEach(add)
    if (covectors !== null && usesDual(text, covectors)) add(DUAL_RULE)
    const again = sequenceDefinitionName(text)
    const repeated = again !== null && plain.some((s, k) => k !== at && s !== null && sequenceDefinitionName(s) === again)
    const ranged = readsRanges(latex)
    plain.forEach((s, k) => {
      const companion = isCompanionRow(s) || isLagInput(s, lags) || (ranged && isRangeRow(s))
      if (s === null || (k === at && (axioms[k] === null || tables.has(k)) && !repeated) || (nameOf(k) === null && !companion) || laterRelation(plain, k, at) || shadowed[k] || isConclusion(plain, k, at, sliders)) return
      add(s)
    })
    const free = plain.map((s, k) => (shadowed[k] ? null : s))
    if (readsCurve(text) || equationOfMotion(text))
      for (const k of curveRowsFor(free, at)) {
        add(free[k])
        add(writtenAsFunction(latexes[k], free[k]!))
      }
    graphsOfDefinitions(free, out).forEach((k) => add(free[k]))
    formalRowsFor(plain, at).forEach((k) => add(plain[k]))
    premiseRowsFor(plain.map((s, k) => (shadowed[k] && k !== at ? null : s)), at, sliders).forEach((k) => add(plain[k]))
    if (shadowed[at]) statementRowsFor(plain, at, sliders).forEach((k) => add(plain[k]))
    primitiveRowsFor(plain, at, sliders).forEach((k) => add(plain[k]))
    complexRowsFor(plain, at).forEach((k) => add(plain[k]))
    for (const row of uses.get(at)?.split(NEXT_ROW) ?? []) {
      try {
        add(latexToText(row))
      } catch {
        // 変換できない行は使わない
      }
    }
    return { text: asked[at], line, given: [...inListOrder(out, texts), ...group] }
  })
  return { rows, sliders: [...values] }
}
