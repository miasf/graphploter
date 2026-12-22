// 数式キーボードの棚卸し（文書 21 の RD15）のテスト。実行: npm test
// 1. 計算エンジンの関数の名前（autoNames.ts の ENGINE_NAMES）のどれにも、キーか別名の表（calcKeys.ts の KEY_ALIASES）がある
//    （新しい関数を計算エンジンに足してキーを忘れると落ちる）。キーのある名前は、キーの入れる式を latexToText に通して出てくる名前
// 2. 「f(x)」「特殊」のタブのキーも、空欄を埋めると計算エンジン用の式に変換できる（「∑∫∈」「行列」は calcKeys.test.ts）
// 3. 置き方の約束（特殊関数は 1 ページ 5 個 × 3 段まで、「∑∫∈」の段は 9 個まで）と、RD15 で足した記法のキーの読み方
import { CALC_PAGES, FUNCTION_TAB_PAGES, KEY_ALIASES, LINEAR_KEYS, MATRIX_ROWS, SPECIAL_PAGES, viewPages } from './calcKeys.ts'
import { VIEW_FEATURES } from './views/features.ts'
import { READY_FEATURES, VIEW_KEYS } from './views/viewNames.ts'
import { SYMBOL_PAGES, keyInsert } from './keyboardSymbols.ts'
import { ENGINE_NAMES } from './autoNames.ts'
import { latexToText, setRegions } from './latex.ts'

setRegions({
  D: '\\left\\{\\left(x,y\\right)\\mid x^2+y^2<1\\right\\}',
  V: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2<1\\right\\}',
  C: '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}',
  S: '\\left\\{\\left(u,v,0\\right)\\mid0\\le u\\le1,0\\le v\\le1\\right\\}',
})

type AnyKey = string | { label?: string; latex?: string; insert?: string; variants?: unknown }

/** キーと長押しの候補の、入れる LaTeX */
function inserts(k: AnyKey): string[] {
  if (typeof k === 'string') return [k]
  const own = k.insert ?? k.latex
  const variants = Array.isArray(k.variants) ? (k.variants as AnyKey[]).flatMap(inserts) : []
  return [...(own ? [own] : []), ...variants]
}

/** 空欄を x・1 で埋めて変換する（関係・演算子は x と 1 の間に置いても試す）。変換できなければ null */
function convert(insert: string): string | null {
  const src = keyInsert(insert)
  for (const t of [src, `x${src}1`, `${src}x`]) {
    try {
      return latexToText(t)
    } catch {
      // 次の形を試す
    }
  }
  return null
}

const allKeys: AnyKey[] = [
  ...CALC_PAGES.flatMap((p) => p.rows.flat()),
  ...FUNCTION_TAB_PAGES.flatMap((p) => p.rows.flat()),
  ...MATRIX_ROWS.flat(), ...LINEAR_KEYS.flat(),
  ...SPECIAL_PAGES.flatMap((p) => p.keys),
  ...SYMBOL_PAGES.flatMap((p) => (p.rows ? p.rows.flat() : (p.keys ?? []))),
]

let failures = 0
const fail = (msg: string) => {
  failures++
  console.log('NG  ' + msg)
}

// 1. 関数の名前
const engine = new Set(ENGINE_NAMES)
const covered = new Set<string>()
for (const k of allKeys) {
  for (const ins of inserts(k)) {
    const text = convert(ins)
    for (const w of text?.match(/[A-Za-z][A-Za-z0-9]*/g) ?? []) if (engine.has(w)) covered.add(w)
  }
}
for (const name of ENGINE_NAMES) {
  if (covered.has(name)) continue
  const to = KEY_ALIASES[name]
  if (to === undefined) fail(`${name} のキーが無い（キーを足すか、calcKeys.ts の KEY_ALIASES に別名として足す）`)
  else if (!covered.has(to)) fail(`${name} の別名の先 ${to} のキーが無い`)
}
for (const [alias, to] of Object.entries(KEY_ALIASES)) {
  if (!engine.has(alias)) fail(`別名の表の ${alias} は計算エンジンの名前に無い`)
  if (covered.has(alias)) fail(`別名の表の ${alias} にはキーがある（表から消す）`)
  if (!engine.has(to)) fail(`別名の表の ${alias} → ${to} の先が計算エンジンの名前に無い`)
}

// 2. 「f(x)」「特殊」のタブのキーの変換
for (const k of [...FUNCTION_TAB_PAGES.flatMap((p) => p.rows.flat()), ...SPECIAL_PAGES.flatMap((p) => p.keys)]) {
  for (const ins of inserts(k)) if (convert(ins) === null) fail(`変換できない: ${typeof k === 'string' ? k : k.label} の ${ins}`)
}

// 3. 置き方
for (const page of SPECIAL_PAGES) if (page.keys.length > 15) fail(`特殊の ${page.title}: ${page.keys.length} 個（5 個 × 3 段まで）`)
if (SPECIAL_PAGES.length > 8) fail(`特殊のページが ${SPECIAL_PAGES.length} 個（目次が 4 段を超えて、キーボードの高さが変わる）`)
if (CALC_PAGES.length > 8) fail(`∑∫∈ のページが ${CALC_PAGES.length} 個（目次が 4 段を超えて、キーボードの高さが変わる）`)
for (const page of CALC_PAGES) {
  page.rows.forEach((row, i) => { if (row.length > 9) fail(`∑∫∈ の ${page.title} の ${i + 1} 段目: ${row.length} 個`) })
}

// 分野ごとの見方（文書 25）の頁: 全部の機能が入ったときに、キーが 1 つも漏れず、1 頁 3 段・1 段の幅 9・「f(x)」の目次 4 段（16 頁）に収まる
const viewAll = viewPages(VIEW_FEATURES)
const viewLabels = viewAll.flatMap((p) => p.rows.flat()).map((k) => k.label)
for (const k of VIEW_KEYS) if (!viewLabels.includes(k.label)) fail(`分野の頁に ${k.label} のキーが無い（viewNames.ts の VIEW_KEY_PAGES にまとまり「${k.group}」を足す）`)
for (const page of viewAll) {
  if (page.rows.length > 3) fail(`分野の頁 ${page.title}: ${page.rows.length} 段（3 段まで）`)
  for (const row of page.rows) if (row.reduce((s, k) => s + (k.width ?? 1), 0) > 9) fail(`分野の頁 ${page.title} の段が幅 9 を超える`)
}
if (FUNCTION_TAB_PAGES.length + viewAll.length > 16) fail('f(x) のページが多すぎる（目次が 4 段を超えて、キーボードの高さが変わる）')
for (const k of VIEW_KEYS) if (READY_FEATURES.includes(k.feature) && !allKeys.some((a) => typeof a !== 'string' && a.label === k.label)) fail(`中身のある機能のキー ${k.label} が「f(x)」に出ていない`)

// RD15 で足した記法のキー: 押して（長押しの候補は何番目か）空欄を埋めた式の読み方
const keysWithLabel: AnyKey[] = [...CALC_PAGES.flatMap((p) => p.rows.flat()), ...FUNCTION_TAB_PAGES.flatMap((p) => p.rows.flat())]
/** ラベルのキーの入れる式（variant が 0 以上なら、その長押しの候補） */
function insertOf(label: string, variant = -1): string | undefined {
  const k = keysWithLabel.find((k): k is Exclude<AnyKey, string> => typeof k !== 'string' && k.label === label)
  if (!k) return undefined
  if (variant < 0) return k.insert ?? k.latex
  const v = Array.isArray(k.variants) ? (k.variants as AnyKey[])[variant] : undefined
  return typeof v === 'string' ? v : (v?.insert ?? v?.latex)
}
const fill = (insert: string, args: string[]) => {
  let i = 0
  return insert.replace(/#\?|#0/g, () => args[i++])
}
for (const [label, variant, args, want] of [
  ['Π素数', -1, ['\\frac{1}{1-p^{-2}}'], '@prodset(p; isprime (p)=1) ((1)/(1-p^(-2)))'],
  ['Π素数', 0, ['\\frac{1}{p^2}'], '@sumset(p; isprime (p)=1) ((1)/(p^(2)))'],
  ['0.3̇', -1, ['3'], '0. conj(3)'],
  ['0.3̇', 0, ['142857'], '0. conj(142857)'],
  ['2⅓', -1, ['2', '1', '3'], '@mixed(2,1,3)'],
  ['{x}', -1, ['x'], '@fracpart(x)'],
  ['f|ₓ', 0, ['x^2', '0', '1'], '@evaldiff(x^(2),0,1)'],
  ['f|ₓ', 1, ['x^2', '0', '1'], '@evaldiff(x^(2),0,1)'],
  ['lim', 0, ['x', '0', 'x^x'], '@lim(x,0,1) x^(x)'],
  ['lim', 2, ['1'], '( @lim(t,1,1) f(t))'],
  ['lim', 3, ['1'], '( @lim(t,1,-1) f(t))'],
  ['ₙCᵣ', -1, ['5', '2'], 'nCr(5,2)'],
  ['ₙCᵣ', 1, ['5', '2'], 'nCr((5)+(2)-1,2)'],
  ['ub', -1, ['S'], '@ub(S)'],
  ['f:A→B', -1, ['\\mathbb{R}', '\\mathbb{R}', 'x^2'], '@arrow f= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄'],
  ['epi', 0, ['f'], '⦃(x,y)∣y<=f(x)⦄'],
] as const) {
  const insert = insertOf(label, variant)
  if (!insert) {
    fail(`${label}${variant >= 0 ? ` の長押しの ${variant + 1} 番目` : ''} のキーが無い`)
    continue
  }
  let got: string
  try {
    got = latexToText(fill(insert, [...args]))
  } catch (e) {
    got = String(e)
  }
  if (got.replace(/\s+/g, '') !== want.replace(/\s+/g, '')) fail(`${label}: ${got} ≠ ${want}`)
}
// ガウス記号は式の中に置いたとき
const gauss = insertOf('[x]')
if (!gauss || latexToText('y=' + fill(gauss, ['x'])).replace(/\s+/g, '') !== 'y=@gauss(x)') fail('[x] がガウス記号にならない')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log(`keyboardCoverage: すべて成功（関数の名前 ${ENGINE_NAMES.length} 個: キー ${covered.size} 個・別名 ${Object.keys(KEY_ALIASES).length} 個）`)
