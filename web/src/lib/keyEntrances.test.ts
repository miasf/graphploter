// 2026-12-23 より後に足した記法・言葉の文の、キーの入れ口（keyMore.ts）のテスト。実行: npm test
// 1. 答えの表 core/tests/data/key_entrances.tsv の行が、そこに書いたキーか長押しの候補を押して打てる（空欄の外は、キーの入れる式のまま）
// 2. 足したどのキー・候補にも、表に行がある（真と偽の両方に使うものがある）
// 3. 表の行は、計算エンジンのテスト（core/tests/key_entrances.rs。答え合わせ）が読む key_entrances.txt と同じ文に変換される
// 4. 足しても、もとのキーの並び・幅・入れる式は変わらない。候補は 8 個まで
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { CALC_PAGES, CALC_VIEW_PAGES, FUNCTION_TAB_PAGES, MATRIX_ROWS, MATRIX_VIEW_PAGES, TENSOR_KEYS } from './calcKeys.ts'
import { MATRIX_PAGE, MORE_KEYS, WORD_KEYS, withMore } from './keyMore.ts'
import { latexToSetText } from './latex.ts'

let failures = 0
const fail = (msg: string) => {
  failures++
  console.log('NG  ' + msg)
}

type Cap = { label?: string; insert?: string; latex?: string; variants?: unknown }
const insertOf = (k: unknown): string => (typeof k === 'string' ? k : ((k as Cap).insert ?? (k as Cap).latex ?? ''))
const pages = [
  ...CALC_PAGES, ...CALC_VIEW_PAGES, ...FUNCTION_TAB_PAGES, ...MATRIX_VIEW_PAGES,
  { title: MATRIX_PAGE, rows: MATRIX_ROWS }, { title: 'テンソル', rows: TENSOR_KEYS },
] as { title: string; rows: unknown[][] }[]
const find = (page: string, label: string): Cap | undefined =>
  pages.find((p) => p.title === page)?.rows.flat().find((k) => typeof k !== 'string' && (k as Cap).label === label) as Cap | undefined

const tight = (latex: string) => latex.replace(/\s+/g, '')
/** キーの入れる式の、空欄に何かを入れた形（行の中のどこかにあればよい） */
function typed(insert: string): RegExp {
  const parts = tight(insert).split(/#[?@0]/).map((s) => s.replace(/[\\^$.*+?()[\]{}|]/g, '\\$&'))
  return new RegExp(parts.join('.+?'))
}

const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/)
const rows = read('key_entrances.tsv').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))

// 1. どの行も、書いてあるキーで打てる
const seen = new Map<string, Set<string>>()
for (const [n, where, latex, answer] of rows) {
  const cut = where.indexOf('/')
  const [page, label] = [where.slice(0, cut), where.slice(cut + 1)]
  const cap = find(page, label)
  if (!cap) {
    fail(`${n} 番: 「${page}」の頁に ${label} のキーが無い`)
    continue
  }
  const options = [insertOf(cap), ...(Array.isArray(cap.variants) ? cap.variants.map(insertOf) : [])]
  const used = options.filter((o) => o && typed(o).test(tight(latex)))
  if (used.length === 0) fail(`${n} 番: ${where} のキーでは打てない: ${latex}`)
  for (const u of used) {
    const key = `${where}\t${u}`
    if (!seen.has(key)) seen.set(key, new Set())
    seen.get(key)!.add(answer)
  }
}

// 2. 足したどのキー・候補にも、真の行と偽の行がある（図だけの行は、core/tests/key_entrances.rs が描けることを見る）
const PICTURES = ['#@\\text{ の球の図}']
const added = [
  ...MORE_KEYS.flatMap((m) => m.add.map((a) => [`${m.page}/${m.label}`, a])),
  ...WORD_KEYS.flatMap((k) => [k.insert, ...(k.variants ?? [])].map((a) => [`論理・定義/${k.label}`, a])),
]
for (const [where, insert] of added) {
  if (PICTURES.includes(insert)) continue
  const answers = seen.get(`${where}\t${insert}`)
  if (!answers?.has('真') || !answers.has('偽')) fail(`${where} の ${insert}: 真と偽の行の対が、表に無い`)
}
for (const m of MORE_KEYS) if (!find(m.page, m.label)) fail(`keyMore.ts の ${m.page}/${m.label}: もとのキーが無い`)

// 3. 変換
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const texts = read('key_entrances.txt').filter((l) => l)
if (texts.length !== rows.length) fail(`行の数が違う: 表 ${rows.length} と文 ${texts.length}`)
else rows.forEach(([n, , latex], k) => {
  const got = latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; ')
  if (got !== texts[k]) fail(`${n} 番\n    結果: ${got}\n    期待: ${texts[k]}`)
})

// 集合の言葉が続く 1 要素の波括弧は集合、数の言葉が続けば小数部分
for (const [latex, want] of [
  [String.raw`\left\{2\right\}\text{ は }T\text{ の閉集合}`, '⦃2⦄ は T の閉集合'],
  [String.raw`\left\{3\right\}\text{ は開集合でない}`, '⦃3⦄ は開集合でない'],
  [String.raw`\left\{2.5\right\}\text{ は整数}`, '@fracpart(2.5)∈ℤ'],
]) if (flat(latexToSetText(latex)) !== want) fail(`${latex}: ${latexToSetText(latex)} ≠ ${want}`)

// 4. 足す前と後で、キーの数・幅・入れる式・表示が同じで、候補は前の候補の後ろに付く
for (const m of MORE_KEYS) {
  const before = [[{ label: m.label, insert: 'x', tooltip: '名前', width: 2, variants: ['y'] }, { label: 'ほか', insert: 'z', tooltip: '' }]]
  const after = withMore(m.page, before)
  const shape = (rows: typeof before) => JSON.stringify(rows.map((r) => r.map((k) => [k.label, k.insert, k.width])))
  if (shape(before) !== shape(after)) fail(`${m.page}/${m.label}: 候補を足すとキーの並びが変わる`)
  if (after[0][0].variants?.[0] !== 'y') fail(`${m.page}/${m.label}: 前の候補の順が変わる`)
  const size = (find(m.page, m.label)?.variants as unknown[] | undefined)?.length ?? 0
  if (size > 8) fail(`${m.page}/${m.label}: 候補が ${size} 個（8 個まで）`)
}
if (WORD_KEYS.reduce((s, k) => s + (k.width ?? 1), 0) > 12) fail('言葉の段の幅が 12 を超える（スマホの幅で字が小さくなる）')

if (failures > 0) throw new Error(`keyEntrances: ${failures} 件失敗`)
console.log(`keyEntrances: すべて成功（行 ${rows.length} 個・足したキーと候補 ${added.length} 個）`)
