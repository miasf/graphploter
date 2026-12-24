// 定義の棚（文書 31 の LF8。samples/views/definitions.ts）: 1 つのサンプル = 定義の行・成り立つ例・成り立たない例。
// どちらの例の答えも、手計算の表 core/tests/data/definitions.tsv に入っていて、計算エンジンのテスト（core/tests/named_statements.rs）が答え合わせする
// @ts-ignore node の型を入れていない
import { readFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { OLD_SAMPLE_GROUPS } from './samples.ts'
import { SAMPLES } from './samples/views/definitions.ts'

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const lines = (file: string): string[] => readFileSync(new URL(`../../../core/tests/data/${file}`, import.meta.url), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#'))
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()

// 1. 計算エンジンが読む definitions.txt は、今の変換と同じ
const rows = lines('definitions.tsv').map((l) => l.split('\t'))
const converted = lines('definitions.txt')
check('行の数', rows.length, converted.length)
for (const [k, r] of rows.entries()) check(`${r[0]} 番`, r[2].split(';;').map((t) => flat(latexToSetText(t))).join(' ; '), converted[k].split(' ; ').map(flat).join(' ; '))

// 2. 真の例と偽の例は同じ数
check('真と偽の数', rows.filter((r) => r[3] === '真').length, rows.filter((r) => r[3] === '偽').length)

// 3. 棚のサンプルの形
const answers = new Map<string, string>(rows.map((r) => [r[2], r[3]]))
const names = new Set<string>()
let count = 0
for (const [title, group] of Object.entries(SAMPLES))
  for (const s of group) {
    count++
    const texts = s.items.map((i) => i.latex)
    const name = /^\\operatorname\{(\w+)\}/.exec(texts[0])?.[1] ?? ''
    check(`「${s.label}」の欄`, OLD_SAMPLE_GROUPS.some((g) => g.title === title), true)
    check(`「${s.label}」の題`, s.label.includes('の定義'), true)
    check(`「${s.label}」の名前の重なり`, names.has(name), false)
    names.add(name)
    check(`${name} の定義の行`, texts.map((t) => t.includes(':\\Leftrightarrow')), texts.map((_, k) => k === 0))
    // 保存した行の文でも、定義の行と読む
    check(`${name} の保存した行`, latexToText(texts[0]).startsWith(`{${name}} (`), true)
    check(`${name} を動かすスライダー`, s.items.some((i) => i.param), true)
    // 例の行は、開いたときのスライダーの値で、表の答えのとおり
    for (const [k, want] of [[1, '真'], [2, '偽']] as const) {
      const hit = [...answers].filter(([row]) => row.startsWith(`${texts[0]};;`) && row.endsWith(`;;${texts[k]}`) && row.split(';;').slice(1, -1).every((r) => texts.includes(r)))
      check(`${name} の${want}の例`, hit.map((h) => h[1]), [want])
    }
  }
check('定義の数は 40 個以上', count >= 40, true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log(`definitions.test.ts: ok（定義 ${count} 個・文 ${rows.length} 個）`)
