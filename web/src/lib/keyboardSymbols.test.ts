// keyboardSymbols.ts のテスト（計画 docs/plan-math-notation.md の M14）。実行: npm test
// 数式キーボードの全部のキーが、エラーにならずに計算エンジン用の式へ変換できること（空欄には x・1 を入れる）
import { KEEP_WITH_EXAMPLE, SYMBOL_PAGES, convertible, keyInsert } from './keyboardSymbols.ts'
import { latexToText } from './latex.ts'

let failures = 0
for (const page of SYMBOL_PAGES) {
  const keys = page.rows ? page.rows.flat() : (page.keys ?? [])
  if (keys.length === 0) {
    failures++
    console.log(`NG  空のページ: ${page.title}`)
  }
  if (!page.rows && keys.length > 40) {
    failures++
    console.log(`NG  ${page.title}: ${keys.length} 個（40 個まで）`)
  }
  for (const k of keys) {
    if (!convertible(k)) {
      failures++
      console.log(`NG  ${page.title}: ${keyInsert(k)}`)
    }
  }
}
// 決まった形でだけ意味を持つ記号は、その形で変換できる
for (const [cmd, example] of Object.entries(KEEP_WITH_EXAMPLE)) {
  try {
    latexToText(example)
  } catch (e) {
    failures++
    console.log(`NG  ${cmd} の例 ${example}: ${e}`)
  }
}
// 除外した記号の例（3.7 の (c)）が、キーボードに無い。\approx は文書 21 の D9 で定数どうしの近似の主張に読むので、キーボードに置く
const all = new Set(SYMBOL_PAGES.flatMap((p) => (p.rows ? p.rows.flat() : (p.keys ?? []))).map((k) => (typeof k === 'string' ? k : k.latex)))
if (!all.has('\\approx')) {
  failures++
  console.log('NG  \\approx がキーボードに無い')
}
for (const gone of ['\\to', '\\therefore', '\\vdots']) {
  if (all.has(gone)) {
    failures++
    console.log(`NG  ${gone} がキーボードに残っている`)
  }
}
// 文書 21 の RD14 で意味を付けた記号（包含・クロネッカー積・一様収束・ダランベール演算子）は、キーボードに出る
for (const shown of ['\\subset', '\\subseteq', '\\nsubseteq', '\\otimes', '\\rightrightarrows', '\\Box']) {
  if (!all.has(shown)) {
    failures++
    console.log(`NG  ${shown} がキーボードに無い`)
  }
}
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('keyboardSymbols.ts: すべて成功')
