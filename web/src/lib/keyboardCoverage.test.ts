// 数式キーボードの棚卸し（文書 21 の RD15）のテスト。実行: npm test
// 1. 計算エンジンの関数の名前（autoNames.ts の ENGINE_NAMES）のどれにも、キーか別名の表（calcKeys.ts の KEY_ALIASES）がある
//    （新しい関数を計算エンジンに足してキーを忘れると落ちる）。キーのある名前は、キーの入れる式を latexToText に通して出てくる名前
// 2. 「f(x)」「特殊」のタブのキーも、空欄を埋めると計算エンジン用の式に変換できる（「∑∫∈」「行列」は calcKeys.test.ts）
// 3. 置き方の約束（特殊関数は 1 ページ 5 個 × 3 段まで、「∑∫∈」の段は 9 個まで）と、RD15 で足した記法のキーの読み方
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync } from 'node:fs'
import { CALC_PAGES, CALC_VIEW_PAGES, EXTERIOR_KEYS, TENSOR_KEYS, TENSOR_RANK_KEYS, FUNCTION_TAB_PAGES, KEY_ALIASES, LINEAR_KEYS, MATRIX_ROWS, MATRIX_VIEW_PAGES, SPECIAL_PAGES, viewPages } from './calcKeys.ts'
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
  ...CALC_PAGES.flatMap((p) => p.rows.flat()), ...CALC_VIEW_PAGES.flatMap((p) => p.rows.flat()),
  ...FUNCTION_TAB_PAGES.flatMap((p) => p.rows.flat()),
  ...MATRIX_ROWS.flat(), ...LINEAR_KEYS.flat(), ...EXTERIOR_KEYS.flat(), ...TENSOR_KEYS.flat(), ...TENSOR_RANK_KEYS.flat(), ...MATRIX_VIEW_PAGES.flatMap((p) => p.rows.flat()),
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
if (CALC_PAGES.length + viewPages(VIEW_FEATURES, 'calc').length > 16) fail('∑∫∈ のページが多すぎる（目次が 4 段を超えて、キーボードの高さが変わる）')
// 長押しの候補は 8 個まで（2026-12-25。1 つのキーに 39 個まで増えて、スマホでは画面の上にはみ出し、探せなくなっていた）。
// 足りなければ、仲間のキーを同じ頁に足すか、頁を分ける。完成した例（定理や定義の全文）は、候補ではなくサンプルに置く
const MOST = 8
for (const k of allKeys) {
  if (typeof k !== 'string' && Array.isArray(k.variants) && k.variants.length > MOST) fail(`${k.label ?? k.latex} の長押しの候補が ${k.variants.length} 個（${MOST} 個まで。仲間のキーに分けるか、例はサンプルへ）`)
}
for (const page of [...CALC_PAGES, { title: '外積代数', rows: EXTERIOR_KEYS }, { title: 'テンソル', rows: TENSOR_KEYS }, { title: 'テンソルの階数', rows: TENSOR_RANK_KEYS }]) if (page.rows.length > 4) fail(`${page.title} の頁が ${page.rows.length} 段（4 段まで）`)
for (const page of CALC_PAGES) {
  page.rows.forEach((row, i) => { if (row.length > 9) fail(`∑∫∈ の ${page.title} の ${i + 1} 段目: ${row.length} 個`) })
}

// 分野ごとの見方（文書 25）の頁: 全部の機能が入ったときに、キーが 1 つも漏れず、1 頁 3 段・1 段の幅 9・「f(x)」の目次 4 段（16 頁）に収まる
const matrixViews = viewPages(VIEW_FEATURES, 'matrix')
const calcViews = viewPages(VIEW_FEATURES, 'calc')
const viewAll = [...viewPages(VIEW_FEATURES), ...matrixViews, ...calcViews]
const viewLabels = viewAll.flatMap((p) => p.rows.flat()).map((k) => k.label)
for (const k of VIEW_KEYS) if (!viewLabels.includes(k.label)) fail(`分野の頁に ${k.label} のキーが無い（viewNames.ts の VIEW_KEY_PAGES にまとまり「${k.group}」を足す）`)
for (const page of viewAll) {
  if (page.rows.length > 3) fail(`分野の頁 ${page.title}: ${page.rows.length} 段（3 段まで）`)
  for (const row of page.rows) if (row.reduce((s, k) => s + (k.width ?? 1), 0) > 9) fail(`分野の頁 ${page.title} の段が幅 9 を超える`)
}
// 今出ている分野の頁は FUNCTION_TAB_PAGES にも入っているので、分野でない頁 ＋ 分野の全部の頁で数える
const otherPages = FUNCTION_TAB_PAGES.filter((p) => !viewAll.some((v) => v.title === p.title))
if (otherPages.length + viewAll.length - matrixViews.length - calcViews.length > 16) fail('f(x) のページが多すぎる（目次が 4 段を超えて、キーボードの高さが変わる）')
// 「行列」のタブ: 雛形・演算・ベクトル・作図・線形代数・外積代数・テンソル・テンソルの階数の 8 頁 ＋ 分野の頁
if (8 + matrixViews.length > 16) fail('行列のページが多すぎる（目次が 4 段を超えて、キーボードの高さが変わる）')
for (const k of VIEW_KEYS) if (READY_FEATURES.includes(k.feature) && !allKeys.some((a) => typeof a !== 'string' && a.label === k.label)) fail(`中身のある機能のキー ${k.label} がキーボードに出ていない`)

// RD15 で足した記法のキー: 押して（長押しの候補は何番目か）空欄を埋めた式の読み方
const keysWithLabel: AnyKey[] = [...MATRIX_VIEW_PAGES.flatMap((p) => p.rows.flat()), ...CALC_PAGES.flatMap((p) => p.rows.flat()), ...CALC_VIEW_PAGES.flatMap((p) => p.rows.flat()), ...FUNCTION_TAB_PAGES.flatMap((p) => p.rows.flat())]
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
  return insert.replace(/#\?|#0|#@/g, () => args[i++])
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
  // 商集合（差集合の隣）。同じ文を計算エンジンが読むことは core/tests/bool_set_algebra.rs が見る
  ['A/R', -1, ['A', 'R'], 'A/R'],
  ['A/R', 0, ['A'], 'A/(∼)'],
  ['A/R', 1, ['2', 'R'], '@class(2,R)'],
  ['A/R', 2, ['6'], 'ℤ/6ℤ'],
  // 商と数の集合（文書 27）。同じ文を計算エンジンが読むことは core/tests/quotient_keys.rs が見る
  ['ℝ/ℤ', -1, ['6'], 'ℝ/6ℤ'],
  ['ℝ/ℤ', 0, [], 'ℚ/ℤ'],
  ['ℝ/ℤ', 1, [], 'ℝ/ℚ'],
  ['ℝ/ℤ', 2, ['2'], 'ℤ@gauss(((1)/(2)))/ℤ'],
  ['ℝ²/ℤ²', -1, [], 'ℝ^(2)/ℤ^(2)'],
  ['ℝ²/ℤ²', 0, ['2', '0', '1', '3'], 'ℝ^(2)/⟨(2,0),(1,3)⟩'],
  ['ℝ²/ℤ²', 1, [], 'ℝ^(2)/(ℤ×⦃0⦄)'],
  ['ℂ/Λ', -1, ['i'], 'ℂ/(ℤ+iℤ)'],
  ['ℂ/Λ', 0, ['3'], 'ℂ^(×)/(z∼3z)'],
  ['ℂ/Λ', 1, [], 'ℂ/(z∼-z)'],
  ['ℂ/Λ', 2, [], 'ℂP^(1)'],
  ['ℂ/Λ', 3, ['1', 'i', 'i', '-1'], '[1:i]=[i:-1]'],
  ['ℤ/nℤ', -1, ['12'], 'ℤ/12ℤ'],
  ['ℤ/nℤ', 0, ['4', '5'], 'ℤ/4ℤ×ℤ/5ℤ'],
  ['ℤ/nℤ', 1, ['2', '1', '0', '3'], 'ℤ^(2)/⟨(2,1),(0,3)⟩'],
  ['ℤ/nℤ', 2, [], 'A/(∼)'],
  ['[a]', -1, ['2', '6'], '[2]_(ℝ/6ℤ)'],
  ['[a]', 0, ['2', '3'], '[(2,3)]_(ℝ^(2)/ℤ^(2))'],
  ['[a]', 1, ['0', '2'], '[0]_(ℝ/ℤ)=[2]_(ℝ/ℤ)'],
  ['[a]', 2, ['4'], 'x∼y⇔mod((x)-(y),4)=0'],
  ['[a]', 3, ['2', '3', '1'], '@gauss(2)+@gauss(3)=@gauss(1)'],
  ['[a]', 4, ['2', 'X'], '@gauss(2)∈X/(∼)'],
  ['[a]', 5, [], 'x∼y⇔@exists(A∈P)x∈A∧y∈A'],
  ['[a]', 6, [], 'q(x)=@class(x,∼)'],
  ['[a]', 7, ['x^2'], 'conj(f)(@gauss(x))=x^(2)'],
  ['d([a],[b])', -1, ['0', '2'], 'd([0]_(ℝ/ℤ),[2]_(ℝ/ℤ))'],
  ['d([a],[b])', 0, ['7', '7', '5'], '@quotmap(f;ℤ/7ℤ;ℤ/7ℤ;[a];[5a])'],
  ['d([a],[b])', 1, ['\\frac38'], '{ord}([((3)/(8))]_(ℚ/ℤ))'],
  ['d([a],[b])', 2, ['\\frac37'], '⦃[((3)/(7))n]∣n∈ℕ⦄⊂ℝ/ℤ'],
  ['d([a],[b])', 3, [], '(a,b)∼(c,d)⇔a+d=b+c'],
  ['d([a],[b])', 4, [], '@quotmap(F;ℝ^(2)/ℤ^(2);ℝ;[x,y];sin2pix+cos2piy)'],
  ['[(t,kt)]', -1, ['2'], '[(t,2t)]_(ℝ^(2)/ℤ^(2))'],
  ['帯を貼る', -1, [], '[0,1]×[-1,1]/((0,t)∼(1,-t))'],
  ['帯を貼る', 0, [], '[0,1]×[-1,1]/((0,t)∼(1,t))'],
  ['帯を貼る', 1, [], '[0,1]/⦃0,1⦄'],
  ['帯を貼る', 2, [], '(0,t)∼(1,1-t)'],
  ['帯を貼る', 3, [], 'X/(∼)'],
  ['□を貼る', -1, [], '[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(u,1))'],
  ['□を貼る', 0, [], '[0,1]^(2)/((0,v)∼(1,v),(u,0)∼(1-u,1))'],
  ['□を貼る', 1, [], '[0,1]^(2)/((0,v)∼(1,1-v),(u,0)∼(1-u,1))'],
  ['S²/±', -1, [], 'S^(2)/(p∼-p)'],
  ['S²/±', 0, [], 'S^(1)/(p∼-p)'],
  ['Sⁿ', -1, ['2'], 'S^(2)'],
  ['Sⁿ', 0, ['2'], 'D^(2)'],
  ['Sⁿ', 1, [], 'S^(1)×S^(1)'],
  ['D²/∂D²', -1, [], 'D^(2)/∂D^(2)'],
  ['D²/∂D²', 0, [], '[0,1]^(2)/∂[0,1]^(2)'],
  ['x∼−x', -1, [], 'ℝ/(x∼-x)'],
  ['x∼−x', 0, [], 'ℝ/(x∼x+1)'],
  ['aℤ+b', -1, ['3', '1'], '3ℤ+1'],
  ['aℤ+b', 0, ['2'], '2ℤ'],
  ['aℤ+b', 1, ['2'], '2ℕ'],
  ['aℤ+b', 2, ['2', '3'], '2ℤ+3ℤ'],
  ['aℤ+b', 3, ['4', '6'], '@zspan(4,6)'],
  ['ℤ+iℤ', -1, [], 'ℤ+iℤ'],
  ['ℤ+iℤ', 0, ['i'], 'ℤ @gauss(i)'],
  ['ℤ+iℤ', 1, ['1', '0', '0', '2'], '(1,0)ℤ+(0,2)ℤ'],
  ['t∈ℚ', -1, ['t', 't^2'], '⦃(t,t^(2))∣t∈ℚ⦄'],
  ['t∈ℚ', 0, ['t', 't^2'], '⦃(t,t^(2))∣t∉ℚ⦄'],
  // 鎖と境界（文書 39 の WF3）
  ['∮_∂D ω', -1, [], '@intset((x,y),(x,y)∈∂(⦃(x,y)∣x^(2)+y^(2)<1⦄);{form})({omega})'],
  ['∮_∂D ω', 0, ['\\omega'], '@intset((x,y),(x,y)∈∂([0,1]^(4));{form})({omega})'],
  ['∫_{C₁−C₂}', -1, ['\\omega'], '@intset((x,y),(x,y)∈C_1-C_2;{form})({omega})'],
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
// 複素数の主値の入れ口（長押し）
for (const [label, want] of [['arg', '{Arg}(x)'], ['logₐ', '{Log}(x)']] as const) {
  const keys = FUNCTION_TAB_PAGES.flatMap((p) => p.rows.flat()) as AnyKey[]
  const own = keys.filter((k) => typeof k !== 'string' && k.label === label).flatMap(inserts)
  if (!own.some((i) => latexToText(i.replace('#0', 'x').replace('#?', '2')).replace(/\s+/g, '') === want)) fail(`${label} の長押しに ${want} が無い`)
}
// 商・数の集合のキーと長押しの候補は、全部が上の表にある（足したら表にも足す）
{
  const source = readFileSync(new URL('./keyboardCoverage.test.ts', import.meta.url), 'utf8')
  for (const k of VIEW_KEYS.filter((k) => k.feature === 'quotient' || k.feature === 'numbers')) {
    for (let v = -1; v < (k.variants?.length ?? 0); v++) if (!source.includes(`  ['${k.label}', ${v}, [`)) fail(`${k.label} の ${v} 番目が、読み方の表に無い`)
  }
  // ℤ の長押し（NQ2 の入れ口）は残っている
  for (const want of ['\\mathbb{R}/\\mathbb{Z}', '\\mathbb{R}^2/\\mathbb{Z}^2', '\\mathbb{Z}/#?\\mathbb{Z}']) {
    if (!CALC_PAGES.some((p) => p.rows.flat().some((k) => k.label === 'ℤ' && k.variants?.includes(want)))) fail(`ℤ の長押しに ${want} が無い`)
  }
}
// ガウス記号は式の中に置いたとき
const gauss = insertOf('[x]')
if (!gauss || latexToText('y=' + fill(gauss, ['x'])).replace(/\s+/g, '') !== 'y=@gauss(x)') fail('[x] がガウス記号にならない')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log(`keyboardCoverage: すべて成功（関数の名前 ${ENGINE_NAMES.length} 個: キー ${covered.size} 個・別名 ${Object.keys(KEY_ALIASES).length} 個）`)
