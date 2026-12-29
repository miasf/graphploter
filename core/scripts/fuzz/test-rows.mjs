// core のテストに書いてある行を、前の行（定義・スライダー）ごと取り出して、行の表（sample-rows.mjs と同じ欄）にする。
//
//   node --experimental-strip-types test-rows.mjs <出力.tsv> [--only 名前の正規表現] [--append]
//
// sample-rows.mjs の --tests は、集合・論理の記号のある文字列を 1 つずつ（前の行なしで）取り出す。こちらは
//   &["f(z)=conj(z)", UP, "f_(conj(z))(1)=0"]   文字列と定数の並び（終わりが見る行）
//   "$a=2 ; f(x)=a*x ; f(3)=6"                  「 ; 」でつないだ 1 つの文字列
// を、1 組の行として取り出す。書式の穴（format! の {f}）のある文字列は、名前の置けない所なので飛ばす。
// 表のテスト（tests/data・tests/exact_cases の .tsv）の行も足す（LaTeX の欄は、画面と同じ変換を通す）
import { appendFileSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { latexToSetText } from '../../../web/src/lib/latex.ts'

const args = process.argv.slice(2)
const out = args[0]
if (!out || out.startsWith('--')) throw Error('使い方: test-rows.mjs <出力.tsv> [--only 正規表現] [--append]')
const only = new RegExp(args.includes('--only') ? args[args.indexOf('--only') + 1] : '.')
const SEP = '␞'
const dir = join(dirname(fileURLToPath(import.meta.url)), '../../tests')
const STRING = String.raw`"(?:[^"\\]|\\.)*"`
const ITEM = String.raw`(?:&?${STRING}|[A-Z][A-Z0-9_]*)`

/** 式に見える文字列か（説明の文・LaTeX・英語の名前でない） */
const isRow = (s) => s.length > 1 && s.length < 400 && !/[ぁ-んァ-ン一-龠\\\n]|: ?\{|\{\}|\{:/u.test(s) && /[=<>∈^(⦃∣+*/|]/u.test(s)
const isSlider = (r) => /^\$[^=]+=-?[\d.]+(?:,-?[\d.]+)?$/.test(r)
const unquoted = (s) => s.slice(s.indexOf('"') + 1, -1).replace(/\\(["\\])/g, '$1')
const seen = new Set()
const lines = []
let file = ''
/** 1 組の行（終わりが見る行）を足す */
function add(rows) {
  if (!rows.length || !rows.every(isRow)) return
  const all = rows.flatMap((r) => r.split(' ; ')).map((r) => r.trim()).filter(Boolean)
  const src = all.at(-1)
  const key = all.join(' ; ')
  if (!src || isSlider(src) || seen.has(key)) return
  seen.add(key)
  const sliders = all.filter(isSlider).map((r) => r.slice(1))
  lines.push([`${file}:${seen.size}`, 3, 1, '-5,5,-5,5,-5,5', sliders.join(SEP), all.filter((r) => !isSlider(r) && r !== src).join(SEP), src].join('\t'))
}

const files = (d, end) => readdirSync(join(dir, d)).filter((f) => f.endsWith(end) && only.test(f)).sort()
for (file of files('.', '.rs')) {
  const text = readFileSync(join(dir, file), 'utf8')
    .split('\n')
    .filter((l) => !l.trim().startsWith('//'))
    .join('\n')
  const consts = new Map([...text.matchAll(new RegExp(String.raw`const (\w+): &str = (${STRING});`, 'gu'))].map((m) => [m[1], unquoted(m[2])]))
  const spare = text.replace(new RegExp(String.raw`format!\(\s*${STRING}`, 'gu'), 'format!(')
  const rest = spare.replace(new RegExp(String.raw`\[\s*(${ITEM}(?:\s*,\s*${ITEM})*)\s*,?\s*\]`, 'gu'), (_, list) => {
    const items = [...list.matchAll(new RegExp(ITEM, 'gu'))].map((m) => (m[0].includes('"') ? unquoted(m[0]) : consts.get(m[0])))
    // 独立した行の並びでも、前の行が増えるだけ
    if (items.every((x) => x !== undefined) && items.length <= 8) add(items)
    else for (const x of items) if (x) add([x])
    return '[]'
  })
  for (const m of rest.matchAll(new RegExp(STRING, 'gu'))) add([unquoted(m[0])])
}
for (const d of ['data', 'exact_cases']) {
  for (file of files(d, '.tsv')) {
    for (const l of readFileSync(join(dir, d, file), 'utf8').split('\n')) {
      if (l.startsWith('#')) continue
      for (const cell of l.split('\t')) {
        if (!cell.includes('\\')) {
          // 答えの欄（=49・0.5）は式でない
          if (!/^=|^[-\d.]+$/.test(cell)) add([cell])
          continue
        }
        try {
          add(cell.split(';;').map((c) => latexToSetText(c).replace(/\s+/g, ' ').trim()))
        } catch {
          // 画面で読めない式
        }
      }
    }
  }
}
;(args.includes('--append') ? appendFileSync : writeFileSync)(out, lines.join('\n') + '\n')
console.log(`テストの行の組 ${lines.length}`)
