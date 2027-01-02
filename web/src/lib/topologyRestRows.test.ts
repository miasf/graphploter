// 連結・コンパクト・可算・集積点・商の演算の行（担当 kc20）: 答えの表 core/tests/data/topology_rest.tsv の行が、計算エンジンのテスト
// （core/tests/topology_rest.rs）が読む topology_rest.txt と同じに変換され、条件の行が画面でも渡ること
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const read = (name: string): string[] => readFileSync(new URL(`../../../core/tests/data/${name}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l)
const rows = read('topology_rest.tsv').map((l) => l.split('\t'))
const texts = read('topology_rest.txt')
check('行の数', texts.length, rows.length)
rows.forEach(([n, , latex], k) => check(`${n} 番`, latex.split(';;').map((l) => flat(latexToSetText(l))).join(' ; '), texts[k]))

// 条件の行: 宣言 f:X→Y は定義として渡るので、ここでは数えない
const none = new Set<string>()
for (const [text, want] of [
  ['f:X→Y ; f は連続 ; A は連結 ; f(A) は連結', [1, 2]],
  ['K はコンパクト ; F は閉集合 ; F⊂K ; F はコンパクト', [0, 1, 2]],
  ['X はハウスドルフ ; A はコンパクト ; B はコンパクト ; A∩B はコンパクト', [0, 1, 2]],
  ['K⊂ℝ^(n) ; K は有界 ⇒ conj(K) はコンパクト', [0]],
  ['X はコンパクト ; A は X の閉集合 ; A はコンパクト', [0, 1]],
  ['f:ℝ→ℝ ; f は連続 ; f([0,1]) は有界閉集合', [1]],
  // 別の文字の条件には渡さない。値の決まっていない B でつながる条件は渡す（linkedRows.ts）
  ['C は連結 ; A は連結 ⇒ conj(A) は連結', []],
  ['A=[0,1] ; B は連結 ; A∪B は連結', [1]],
  // 「ならば」の文も、名前でつながれば渡す
  ['A は連結 ⇒B は連結 ; A∪B は連結', [0]],
  // 言葉の無い行は、前からの渡し方のまま
  ['x=1 ; y=x^2', []],
] as [string, number[]][]) {
  const lines = text.split(' ; ')
  check(text, premiseRowsFor(lines, lines.length - 1, none), want)
}
check('スライダーの文字', premiseRowsFor(['A は連結', 'conj(A) は連結'], 1, new Set(['A'])), [])

if (failures > 0) throw new Error(`topologyRestRows: ${failures} 個失敗`)
console.log(`topologyRestRows: すべて成功（文 ${rows.length} 個）`)
