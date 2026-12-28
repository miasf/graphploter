// WASM の何が大きいかを数える（docs/perf/wasm-size.md）。関数の名前の表のある版（npm run wasm -- --names）を渡す。
//
//   node top.mjs <名前つき.wasm> [上位の数] [src の置き場]
//
// 出すもの: 区画ごとの大きさ・関数の上位・型の引数だけが違う関数をまとめた上位（単相化）・ファイル（モジュール）ごとの合計・
// データの中身の種類（文・数の表・関数の番地など）の見積もり。
import { readFileSync } from 'node:fs'

const [file, top = '100'] = process.argv.slice(2)
const N = Number(top)
const b = readFileSync(file)
const text = new TextDecoder()
let at = 8
const leb = () => {
  let [v, s] = [0, 1]
  for (;;) {
    const c = b[at++]
    v += (c & 127) * s
    if (c < 128) return v
    s *= 128
  }
}
const SECTIONS = ['custom', 'type', 'import', 'function', 'table', 'memory', 'global', 'export', 'start', 'element', 'code', 'data', 'datacount']
const sections = []
let imports = 0
const bodies = []
const names = new Map()
const segments = []
const skipLimits = () => {
  const flag = leb()
  leb()
  if (flag & 1) leb()
}
while (at < b.length) {
  const id = b[at++]
  const size = leb()
  const end = at + size
  let label = SECTIONS[id]
  if (id === 0) {
    const n = leb()
    label = `custom ${text.decode(b.subarray(at, at + n))}`
    at += n
    if (label === 'custom name') {
      while (at < end) {
        const sub = b[at++]
        const len = leb()
        const stop = at + len
        if (sub === 1) {
          for (let k = leb(); k > 0; k--) {
            const i = leb()
            const m = leb()
            names.set(i, text.decode(b.subarray(at, at + m)))
            at += m
          }
        }
        at = stop
      }
    }
  } else if (id === 2) {
    for (let k = leb(); k > 0; k--) {
      for (let j = 0; j < 2; j++) {
        const n = leb()
        at += n
      }
      const kind = b[at++]
      if (kind === 0) imports++, leb()
      else if (kind === 1) at++, skipLimits()
      else if (kind === 2) skipLimits()
      else at += 2
    }
  } else if (id === 10) {
    for (let k = leb(); k > 0; k--) {
      const n = leb()
      bodies.push(n)
      at += n
    }
  } else if (id === 11) {
    for (let k = leb(); k > 0; k--) {
      const kind = leb()
      if (kind === 2) leb()
      if (kind !== 1) while (b[at++] !== 0x0b);
      const n = leb()
      segments.push([at, n])
      at += n
    }
  }
  sections.push([label, size])
  at = end
}

const kb = (n) => (n / 1e3).toFixed(1)
const table = (title, head, rows) => console.log(`\n## ${title}\n\n| ${head.join(' | ')} |\n|${head.map(() => '---').join('|')}|\n${rows.map((r) => `| ${r.join(' | ')} |`).join('\n')}`)
const code = bodies.reduce((s, x) => s + x, 0)
const share = (n) => `${((100 * n) / b.length).toFixed(2)} %`
const cell = (s) => `\`${(s.length > 150 ? `${s.slice(0, 147)}…` : s).replaceAll('|', '¦')}\``
table('区画', ['区画', 'KB', '割合'], sections.map(([l, n]) => [l, kb(n), share(n)]))

const clean = (s) => s.replace(/::h[0-9a-f]{16}$/, '').replace(/\[[0-9a-f]{16}\]/g, '')
const funcs = bodies.map((n, k) => [clean(names.get(k + imports) ?? `func[${k + imports}]`), n]).sort((x, y) => y[1] - x[1])
/** いちばん外の < > の中身（型の引数）を消した名前 */
function generic(s) {
  // `<T as Trait>::f` の先頭の < は、型の引数でなく「誰の」なので残す
  let [out, depth] = ['', 0]
  const lead = s.startsWith('<') ? 1 : 0
  if (lead) out = '<'
  for (let i = lead; i < s.length; i++) {
    if (s[i] === '<') depth++ || (out += '<…')
    if (depth === 0) out += s[i]
    if (s[i] === '>' && s[i - 1] !== '-' && depth > 0 && --depth === 0) out += '>'
  }
  return out
}
const group = (key) => {
  const m = new Map()
  for (const [name, n] of funcs) {
    const k = key(name)
    const g = m.get(k) ?? [0, 0]
    m.set(k, [g[0] + n, g[1] + 1])
  }
  return [...m].sort((x, y) => y[1][0] - x[1][0])
}
const cum = (k) => funcs.slice(0, k).reduce((s, f) => s + f[1], 0)
console.log(`\n関数 ${funcs.length} 個・${kb(code)} KB。上位 100 個で ${share(cum(100))}、1000 個で ${share(cum(1000))}、中央値 ${funcs[funcs.length >> 1][1]} B`)
table(`関数の上位 ${N}`, ['KB', '関数'], funcs.slice(0, N).map(([f, n]) => [kb(n), cell(f)]))
table('同じ形の関数（型の引数・閉包の番号だけが違うもの）をまとめた上位', ['KB', '個', '関数'],
  group((s) => generic(s).replace(/\{closure#\d+\}/g, '{closure}').replace(/\{\{closure\}\}/g, '{closure}')).filter((g) => g[1][1] > 1).slice(0, N).map(([f, [n, c]]) => [kb(n), c, cell(f)]))
// 安定な並べ替え（sort・sort_by・sort_by_key）は、比べる閉包ごとに 1 組できる。並べるものの型ごとに 1 組ならいくつになるか
const sorts = new Map()
for (const [name, n] of funcs) {
  const m = /slice::sort::stable::(quicksort::quicksort|drift::sort|driftsort_main)::<(.*)/.exec(name)
  if (!m) continue
  let [i, depth] = [0, 0]
  for (; i < m[2].length && (depth > 0 || m[2][i] !== ','); i++) {
    if ('<([{'.includes(m[2][i])) depth++
    else if (')]}'.includes(m[2][i]) || (m[2][i] === '>' && m[2][i - 1] !== '-')) depth--
  }
  const key = `${m[1]} ${m[2].slice(0, i)}`
  const g = sorts.get(key) ?? [0, 0]
  sorts.set(key, [g[0] + n, Math.max(g[1], n)])
}
const sumOf = (k) => [...sorts.values()].reduce((s, g) => s + g[k], 0)
console.log(`\n安定な並べ替えの本体は ${kb(sumOf(0))} KB。並べるものの型（${Math.round(sorts.size / 3)} 種類ほど）ごとに 1 組なら ${kb(sumOf(1))} KB`)
const place = (s) => /(?:graph_core|core|alloc|std|dashu_\w+|num_complex|fieldnum|hashbrown|compiler_builtins|libm|wasm_bindgen|js_sys)(?=::)/.exec(s)?.[0] ?? 'ほか'
table('箱（crate）ごと', ['KB', '割合', '個', '箱'], group(place).slice(0, 20).map(([f, [n, c]]) => [kb(n), share(n), c, f]))
table('graph_core のファイル（モジュール）ごとの上位', ['KB', '割合', '個', 'モジュール'],
  group((s) => /graph_core::(\w+)/.exec(s)?.[1] ?? 'ほかの箱').slice(0, N).map(([f, [n, c]]) => [kb(n), share(n), c, f]))

// データ: 4 バイトずつ、文（UTF-8 の字）・番地（小さい整数）・0・そのほか に分けた目安
let [str, ja, zero, word, rest] = [0, 0, 0, 0, 0]
const total = segments.reduce((s, x) => s + x[1], 0)
for (const [from, n] of segments) {
  for (let i = from; i + 4 <= from + n; i += 4) {
    const q = [b[i], b[i + 1], b[i + 2], b[i + 3]]
    const v = b.readUInt32LE(i)
    if (v === 0) zero += 4
    else if (q.every((c) => (c >= 32 && c < 127) || c === 10)) str += 4
    else if (q.every((c) => (c >= 32 && c < 127) || c === 10 || (c >= 0x80 && c < 0xf0))) ja += 4
    else if (v < 0x4000000) word += 4
    else rest += 4
  }
}
table('データの中身（4 バイトずつの目安）', ['種類', 'KB', '割合'], [
  ['ASCII の文', str], ['日本語などの文', ja], ['0', zero], ['番地・長さ・小さい整数', word], ['そのほか（小数の表など）', rest], ['合計', total],
].map(([l, n]) => [l, kb(n), share(n)]))
