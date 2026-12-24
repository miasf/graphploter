// 束のハッセ図・順序だけの代数・gen の行（文書 32 の BA5）の LaTeX が、計算エンジンの文（core/tests/bool_order.rs の式）になる。
// ⚙ が使う行の種類と元の名前・行の名前も。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { orderElements, orderRow } from './orderView.ts'
import { VIEW_KEYS, viewDefinitionName } from './views/viewNames.ts'
import type { PlotItem } from './types.ts'

let failures = 0
const same = (what: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${what}: ${JSON.stringify(got)}（答え ${JSON.stringify(want)}）`)
}
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}

const raw = String.raw
const rows: [string, string][] = [
  [raw`\operatorname{hasse}\left(K\right)`, '{hasse}(K)'],
  [raw`\operatorname{hasse}\left(D,\mid\right)`, '{hasse}(D,∣)'],
  [raw`\operatorname{hasse}\left(D,\preceq\right)`, '{hasse}(D,≼)'],
  [raw`\operatorname{hasse}\left(K,\left\{z\in D\mid\gcd\left(6,z\right)\mid2\right\}\right)`, '{hasse}(K,⦃z∣(z∈D)∧(gcd(6,z)∣2)⦄)'],
  [raw`K=\left(D,\mid\right)`, 'K=(D,∣)'],
  [raw`K=\left(D,\preceq\right)`, 'K=(D,≼)'],
  [raw`K=\left(D,\le\right)`, 'K=(D,<=)'],
  [raw`F=\left(D,\subseteq\right)`, 'F=(D,⊆)'],
  [raw`\#\operatorname{atoms}\left(K\right)`, '{count}{atoms}(K)'],
  [raw`\max_{K}\left\{z\in D\mid6\land_{K}z\le_{K}2\right\}`, '@choicemax(K)⦃z∣(z∈D)∧(6∧_(K)z<=_(K)2)⦄'],
  [raw`\operatorname{gen}\left(\land,\lor\right)`, '{gen}(∧,∨)'],
  [raw`\operatorname{gen}\left(\barwedge\right)`, '{gen}(⊼)'],
  [raw`\operatorname{gen}\left(\left(x,y\right)\mapsto\lnot\left(x\land y\right)\right)`, '{gen}((x,y)↦¬(x∧y))'],
  [raw`\#\operatorname{gen}\left(\land,\lor\right)`, '{count}{gen}(∧,∨)'],
]
for (const [latex, want] of rows) {
  same(latex, clean(latexToText, latex), want)
  same(`新しい行 ${latex}`, clean(latexToSetText, latex), want)
}

// キーで入る式は、空欄を埋めれば読める
for (const key of VIEW_KEYS.filter((k) => k.feature === 'order')) {
  for (const k of [key, ...(key.variants ?? [])]) {
    const got = clean(latexToSetText, k.insert.replaceAll('#?', '2'))
    if (got.startsWith('誤り')) same(`キー ${k.label}`, got, '読める')
  }
}

const row = (kind: string, tags: string[]) => ({ kind, scene: { points: [{ tags: [] }, { tags }] } }) as unknown as PlotItem
const hasse = row('ハッセ図 K（元 3 個、線 2 本）', ['1。すぐ上は 2', '2。すぐ下は 1。すぐ上は 4', '{1, 2}。すぐ下は 2'])
same('ハッセ図の行', orderRow(hasse), 'hasse')
same('元の名前は札の頭', orderElements(hasse), ['1', '2', '{1, 2}'])
const gen = row('∧, ∨ から作れる 2 変数の関数は 4 個（全部で 16 個のうち）', ['x（0 段目）。xy の順の値 0011'])
same('gen の行', [orderRow(gen), orderElements(gen)], ['gen', []])
same('絵の無い行', orderRow({ kind: '代数 K（元 3 個、指定値 {1}）', scene: undefined }), null)

for (const text of ['K=(D,≼)', 'K=(⦃1,2,3⦄,∣)', 'K=(D,<=)', 'K=(⦃∅,⦃1⦄⦄,⊆)']) same(`${text} の名前`, viewDefinitionName(text), 'K')
for (const text of ['K=(1,2)', 'K=(a,b)']) same(`${text} は代数でない`, viewDefinitionName(text) === 'K', false)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('orderView.test.ts: ok')
