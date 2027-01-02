// 式は替えず、周り（関係の無い行・スライダー・表示範囲・2D と 3D・前に読んだ組）だけを替えて、答えが変わらないかを見る。
//
//   node around.mjs run [--seed 1] [--count 2000] [--only 表の名前の正規表現] [--ways 替え方の正規表現] [--jobs 4] [--out 置き場]
//   node around.mjs make <行.tsv> [--seed …] [--count …] [--only …] [--ways …]    行だけを作る
//   node around.mjs compare <行.tsv> <答え.tsv>                                     答えを比べるだけ
//   --views を付けると、表でなく、表示範囲の外で真偽の決まる主張（views.txt）を、5 つの表示範囲で流し、正しい答えと見比べる
//
// run は make → core/examples/row_table → compare。種が同じなら、同じ行になる。行は core/tests/data の表から、表と分野ごとに同じ数ずつ選ぶ。
//
// ## 決まり（何が変わってよいか）
//
// 変わってはいけない: 真偽・値・厳密値・「決められない」か「図」か「誤り」かの別・種類の文。次の替え方は、どれも行の意味に関わらない。
//   - 使わない名前だけの行（名前は、組のどの行にも出てこない字から選ぶ）・読めない行・空の行を、上・間・下に足す
//   - 束縛された文字（∀・∃・∫・Σ・lim・集合の中・関数の引数）と同じ名前のスライダーか行を足す。**その文字が、束縛の外に 1 度も出ない組だけ**に足す
//     （外にも出る文字は、値が入れば答えが変わって正しい）
//   - 同じ行を 2 回書く・使わないスライダーの値を変える・前に別の組を読む
// 表示範囲・2D と 3D は、真偽・値・厳密値だけを比べる。変わってよい: 図の種類の文、「表示範囲では」と断った文。
//   「見えている範囲では成り立つ」「決められません」が、ほかの範囲で真か偽に決まる行。真偽が逆の行は、どちらにも断りが無ければ出す
//   （範囲の外で決まる主張の答えが正しいかは --views で見る）
// 変わってよい（出さない）: 定義の行を 2 回書いた組（2 行目は「同じ名前の 2 つ目の行」で、等式として読む）
// 変わってよいが「文が違う」に出る: 使わないスライダーと同じ文字を避けた、説明の文の中の文字（∀a, b → ∀a, s）。
//   「上の行を条件にしました」が付く・どの方法で確かめたかが違う（使わない行も 1 行と数える段がある）
// 母数 m・k のように、名前を書かずに使う約束のある文字（jacobiDN u の m=3）は、関係がある
// 変わってよい（出さない）: 時間の守りで終わらない行（もとの行も遅いもの）
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { make } from '../rows/tables.mjs'
import { parse, verdict } from '../rows/compare.mjs'

const root = resolve(fileURLToPath(import.meta.url), '../../../..')
const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)

/** 種を決めた乱数（gen.mjs と同じ mulberry32） */
export function randomOf(seed) {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = Math.imul(state ^ (state >>> 15), state | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

// ---- 文字の読み取り（計算エンジンの文） ----

/** 1 文字の名前（sin の s・{lambda} の中・@int の中を除く）の場所 */
function letters(text) {
  const found = []
  const words = /@[A-Za-z]+|\{\w+\}(?:_\d+)?|[A-Za-z]+(?:_\d+)?/g
  for (const m of text.matchAll(words)) {
    const w = m[0]
    if (w.startsWith('@')) continue
    if (w.startsWith('{')) found.push([w, m.index])
    else if (/^(?:sin|cos|tan|cot|sec|csc|arcsin|arccos|arctan|asin|acos|atan|sinh|cosh|tanh|exp|ln|log|sqrt|surd|abs|max|min|det|mod|floor|ceil|gcd|lcm|sgn|Re|Im|arg|conj|pi|mu|nu|psi|phi|theta|rho|sigma|tau)$/.test(w.replace(/_\d+$/, ''))) found.push([w, m.index])
    else for (let k = 0; k < w.replace(/_\d+$/, '').length; k++) found.push([w[k], m.index + k])
  }
  return found
}

const OPEN = '([{⦃⟦⟨'
const CLOSE = ')]}⦄⟧⟩'
/** 開く括弧 `at` の閉じる場所 */
function closing(text, at) {
  let depth = 0
  for (let k = at; k < text.length; k++) {
    if (OPEN.includes(text[k])) depth++
    else if (CLOSE.includes(text[k]) && --depth === 0) return k
  }
  return -1
}
/** `from` から、いまの括弧の終わりか、深さ 0 の `stop` の字まで */
function until(text, from, stop) {
  let depth = 0
  for (let k = from; k < text.length; k++) {
    if (OPEN.includes(text[k])) depth++
    else if (CLOSE.includes(text[k]) && --depth < 0) return k
    else if (depth === 0 && k > from && stop.includes(text[k])) return k
  }
  return text.length
}

/** 行の中で文字を束縛する範囲 [文字, 始め, 終わり]。狭めに取る（外と見た文字は、足す相手から外れるだけ） */
function scopes(text, own) {
  const out = []
  const binder = /@(forall|exists|unique|int|sum|prod|lim|limsup|liminf|bigcup|bigcap|sumset|prodset)\(([A-Za-z])(?=[,;∈)])/g
  for (const m of text.matchAll(binder)) {
    const head = m.index + m[1].length + 1
    const shut = closing(text, head)
    if (shut < 0) continue
    out.push([m[2], head + 1, head + 2])
    if (/forall|exists|unique/.test(m[1])) out.push([m[2], shut, until(text, shut + 1, '')])
    else if (m[1] === 'int') {
      if (text[shut + 1] === '(') out.push([m[2], shut, closing(text, shut + 1)])
    } else out.push([m[2], shut, until(text, shut + 1, '+-=<>≤≥≠∈∉,;∧∨⇒⇔∼')])
    // Σ の条件の中（@sumset(k;…) の全部）
    if (/set$/.test(m[1])) out.push([m[2], head, shut])
  }
  for (let k = 0; k < text.length; k++) {
    if (text[k] !== '⦃') continue
    const end = closing(text, k)
    const bar = until(text, k + 1, '∣')
    if (end < 0 || text[bar] !== '∣') continue
    const m = /^⦃\s*(?:([a-z])|\(([a-z](?:,[a-z])*)\))\s*(?:∈[^∣]*)?∣/.exec(text.slice(k))
    if (m) for (const v of (m[1] ?? m[2]).split(',')) out.push([v, k, end])
  }
  // 描く行の f(x)=… は、x のスライダーがあればその値での図・等式になるので、束縛と数えない
  const f = own ? null : /^\s*(?:[A-Za-z]|\{\w+\})(?:_\d+)?\(([a-z](?:,[a-z])*)\)\s*=(?!.*=)/.exec(text)
  if (f) for (const v of f[1].split(',')) out.push([v, 0, text.length])
  return out
}

/** どの行でも、束縛の中だけに出てくる文字 */
export function boundLetters(rows) {
  const bound = new Set()
  const free = new Set()
  for (const [k, text] of rows.entries()) {
    const spans = scopes(text, k === rows.length - 1)
    for (const [v] of spans) bound.add(v)
    for (const [v, at] of letters(text)) if (!spans.some(([w, a, b]) => w === v && at >= a && at < b)) free.add(v)
    // a_n の番号・x_k の字は、{…} でない添字
    for (const m of text.matchAll(/_\(?([a-z])\b/g)) if (!spans.some(([w, a, b]) => w === m[1] && m.index >= a && m.index < b)) free.add(m[1])
  }
  // 定数・微分の字と読む文字は、束縛されていても相手にしない
  return [...bound].filter((v) => !free.has(v) && !/^[dei]$/.test(v))
}

// ---- 替え方 ----

const pick = (random, list) => list[Math.floor(random() * list.length)]

/** 組 { sliders, above, own, how } → 替えた組の一覧 { way, text, how } */
export function around(set, random, before) {
  const { sliders, above, own, how } = set
  const all = [...above, own]
  const whole = all.join(' ') + sliders.join(' ')
  const unused = (names) => names.filter((n) => !whole.includes(n))
  const text = (s, a, b = []) => [...s, ...a, own, ...b.map((r) => `↓${r}`)].join(' ; ')
  const out = []
  const add = (way, line, h = how) => out.push({ way, text: line, how: h })

  // (ア) 使わない名前だけの行
  const some = (names) => {
    const free = unused(names)
    return free.length ? pick(random, free) : undefined
  }
  const num = some(['q', 'h', 'm', 'c', 'b', 'a', 'j', 'l'])
  const fun = some(['w', 'h', 'q', 'u', 's'])
  const mat = some(['Q', 'M', 'A', 'B', 'L'].filter((n) => n !== fun))
  const set0 = some(['U', 'Z', 'Y', 'A', 'B'].filter((n) => n !== mat))
  const arg = some(['r', 'v', 'a', 'x'].filter((n) => n !== num))
  const noise = []
  if (fun && arg) noise.push(['関数', `${fun}(${arg})=${arg}^(2)`])
  if (mat) noise.push(['行列', `${mat}= ⟦1,2;3,4⟧`])
  if (set0) noise.push(['集合', `${set0}=(⦃1,2⦄)`])
  // y=sin x は「使わない名前の行」でなく、座標 y を決める行。y の出てくる組では、答えが変わって正しいことがある
  if (!letters(whole).some(([v]) => v.startsWith('y'))) noise.push(['曲線', 'y=sin(x)'])
  noise.push(['読めない行', 'y=(('], ['空の行', ''])
  if (num) {
    add('使わないスライダー', text([...sliders, `$${num}=3`], above))
    add('使わないスライダーの値', text([...sliders, `$${num}=-1.37`], above))
    noise.push(['数の行', `${num}=3`])
  }
  const place = { 上: (r) => text(sliders, [r, ...above]), 間: (r) => text(sliders, [...above, r]), 下: (r) => text(sliders, above, [r]) }
  for (const [name, row] of noise) {
    const where = above.length ? pick(random, ['上', '間', '下']) : pick(random, ['上', '下'])
    add(`使わない${name}（${where}）`, place[where](row))
  }
  const many = noise.map((n) => n[1])
  add('使わない行を全部', text(num ? [...sliders, `$${num}=3`] : sliders, [...many.slice(0, 3), ...above], many.slice(3)))

  // (イ) 束縛された文字と同じ名前
  for (const v of boundLetters(all)) {
    const n = pick(random, [2, 3, 5, -1, 0.5])
    if (!/^[xyz]$/.test(v)) add('束縛と同じ名前のスライダー', text([...sliders, `$${v}=${n}`], above))
    add('束縛と同じ名前の行（上）', text(sliders, [`${v}=${n}`, ...above]))
    add('束縛と同じ名前の行（下）', text(sliders, above, [`${v}=${n}`]))
  }

  // (ウ) 表示範囲・(オ) 3D
  const box = (b) => `${how} box=${b.join(',')}`
  add('範囲: 狭い', text(sliders, above), box([-0.5, 0.5, -0.5, 0.5, -0.5, 0.5]))
  add('範囲: 広い', text(sliders, above), box([-1000, 1000, -1000, 1000, -1000, 1000]))
  add('範囲: 原点の外', text(sliders, above), box([37, 52, 21, 33, 5, 9]))
  add('3D', text(sliders, above), `${how} 3D`)

  // (カ) 同じ行を 2 回
  if (!/^\s*(?:[A-Za-z]|\{\w+\})(?:_\d+|_\([^()]*\))?\s*(?:\([^()]*\)\s*)?=/.test(own)) add('同じ行を下にもう 1 度', text(sliders, above, [own]))
  // (キ) 前に別の組
  if (before.length) add('前に別の組', [...before, text(sliders, above)].join(' ⏭ '))
  return out
}

/** 表の行を、表と分野ごとに同じ数ずつ選ぶ */
function chosen(rows, count, random) {
  const groups = Map.groupBy(rows, (r) => r.at.replace(/:.*/, ''))
  const mixed = [...groups.values()].map((g) => g.map((r) => [random(), r]).sort((a, b) => a[0] - b[0]).map((x) => x[1]))
  const out = []
  for (let k = 0; out.length < count && mixed.some((g) => g.length > k); k++) for (const g of mixed) if (g.length > k && out.length < count) out.push(g[k])
  return out
}

const BOXES = [[-10, 10], [-0.5, 0.5], [-1000, 1000], [37, 52], [-90, -60]]
/** 表示範囲の外で決まる主張（views.txt）の行 */
function viewRows(file) {
  const rows = readFileSync(join(root, 'core/scripts/fuzz/views.txt'), 'utf8').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
  const lines = rows.flatMap(([want, text], k) => BOXES.map(([a, b], n) => [`${k}.${n}\tline view=10 box=${[a, b, a, b, a, b].join(',')}\t${text}`, [`${k}.${n}`, `範囲 [${a}, ${b}]`, `views.txt:${k + 2}`, want, text].join('\t')]))
  writeFileSync(file, lines.map((l) => `${l[0]}\n`).join(''))
  writeFileSync(`${file}.about`, lines.map((l) => `${l[1]}\n`).join(''))
  console.log(`主張 ${rows.length}・行 ${lines.length}`)
}

/** 正しい答えと逆の真偽を、「表示範囲」と断らずに言った行と、真偽の言えた数 */
function compareViews(file, answers) {
  const got = parse(readFileSync(answers, 'utf8'))
  const out = []
  let [told, right] = [0, 0]
  for (const [key, way, at, want, text] of readFileSync(`${file}.about`, 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t'))) {
    const a = got.get(key)
    const v = verdict(a)
    if (v === want) right++
    else if ((v === '真' || v === '偽') && TOLD.test(a.kind)) told++
    // 格子に点が無いときの「確かめられません」は、断りのうち
    else if (v === '真' || v === '偽' || (a.end !== '答えた' && !/確かめられません/.test(a.kind))) out.push(`- 〔${way}〕${at}［答え ${want}］ ${text}\n  - ${a.end}: ${a.kind}`)
  }
  return [`正しい真偽 ${right}・「表示範囲では」と断った逆の真偽 ${told}・断らない逆の真偽か誤り ${out.length}`, ...out].join('\n')
}

async function build(file) {
  if (args.includes('--views')) return viewRows(file)
  const random = randomOf(Number(opt('--seed', '1')))
  const ways = new RegExp(opt('--ways', '.'))
  const only = new RegExp(opt('--only', '.'))
  const { rows } = await make({ only })
  const sets = chosen(rows.filter((r) => r.how !== '読めない' && !r.text.includes('↓')), Number(opt('--count', '2000')), random)
  const lines = []
  const about = []
  const split = (r) => {
    const parts = r.text.split(' ; ')
    const slides = parts.filter((p) => p.startsWith('$') && p.includes('='))
    const rest = parts.filter((p) => !(p.startsWith('$') && p.includes('=')))
    return { sliders: slides, above: rest.slice(0, -1), own: rest.at(-1), how: r.how }
  }
  for (const [k, r] of sets.entries()) {
    lines.push(`${k}\t${r.how}\t${r.text}`)
    about.push([k, 'もと', r.at, r.want, r.text].join('\t'))
    const same = sets.filter((o) => o !== r && o.how === r.how)
    const before = same.length ? [pick(random, same), pick(random, same), pick(random, same)].map((o) => o.text) : []
    for (const [n, v] of around(split(r), random, before).entries()) {
      if (!ways.test(v.way)) continue
      lines.push(`${k}.${n}\t${v.how}\t${v.text}`)
      about.push([`${k}.${n}`, v.way, r.at, r.want, v.text].join('\t'))
    }
  }
  writeFileSync(file, `${lines.join('\n')}\n`)
  writeFileSync(`${file}.about`, `${about.join('\n')}\n`)
  console.log(`組 ${sets.length}・行 ${lines.length}`)
}

const near = (a, b) => a === b || (a !== '' && b !== '' && Math.abs(Number(a) - Number(b)) <= 1e-9 * (1 + Math.abs(Number(b))))
const TOLD = /表示範囲|画面の範囲|見えている範囲/
const LATE = new Set(['時間切れ', '止まった'])

/** 2 つの答えの違い（無ければ null）。狭い: 真偽と値だけを比べる（表示範囲・3D） */
export function differs(a, b, narrow) {
  const [u, v] = [verdict(a), verdict(b)]
  if (u !== v) {
    const both = (x) => x === '真' || x === '偽'
    if (narrow && (TOLD.test(a.kind) || TOLD.test(b.kind) || /見えている範囲/.test(a.kind + b.kind))) return null
    if (both(u) && both(v)) return '1 真偽が逆'
    if (LATE.has(u) || LATE.has(v)) return '5 時間切れ・止まった'
    if (narrow && !both(u) && !both(v)) return null
    return both(u) || both(v) ? '3 真偽が無くなる・現れる' : '4 読み方が変わる'
  }
  if (!near(a.value, b.value)) return a.value === '' || b.value === '' ? '3 値が無くなる・現れる' : '2 値が違う'
  if (a.exact !== b.exact) return '2 厳密値が違う'
  if (!narrow && a.kind !== b.kind) return '6 文が違う'
  return null
}

function compare(file, answers) {
  if (args.includes('--views')) return compareViews(file, answers)
  const got = parse(readFileSync(answers, 'utf8'))
  const rows = readFileSync(`${file}.about`, 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t'))
  const bases = new Map(rows.filter((r) => r[1] === 'もと').map((r) => [r[0], r]))
  const groups = new Map()
  let count = 0
  for (const [key, way, at, want, text] of rows) {
    if (way === 'もと') continue
    const base = key.split('.')[0]
    const [a, b] = [got.get(base), got.get(key)]
    count++
    const d = differs(a, b, /^範囲|^3D/.test(way))
    if (!d) continue
    const g = groups.get(d) ?? groups.set(d, []).get(d)
    g.push({ way, at, want, text, a, b, base: bases.get(base)[4] })
  }
  const short = (t) => (t.length > 400 ? `${t.slice(0, 400)}…` : t)
  const out = [`比べた行 ${count}・違う行 ${[...groups.values()].reduce((s, g) => s + g.length, 0)}`]
  for (const [d, g] of [...groups].sort()) {
    const ways = [...Map.groupBy(g, (r) => r.way)].map(([w, l]) => `${w} ${l.length}`)
    out.push(`\n## ${d}（${g.length} 行・${new Set(g.map((r) => r.base)).size} 組）: ${ways.join('・')}`)
    for (const r of g) out.push(`- 〔${r.way}〕${r.at}［答え ${r.want}］ ${short(r.text)}\n  - もと: ${short(r.a.kind)} ${r.a.exact} ${r.a.value}\n  - 替えた: ${short(r.b.kind)} ${r.b.exact} ${r.b.value}`)
  }
  return out.join('\n')
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const mode = args[0]
  if (mode === 'make') await build(resolve(args[1]))
  else if (mode === 'compare') console.log(compare(args[1], args[2]))
  else if (mode === 'run') {
    const dir = resolve(opt('--out', join(root, 'core/target/around')))
    mkdirSync(dir, { recursive: true })
    const [file, answers, report] = ['rows.tsv', 'answers.tsv', 'report.md'].map((f) => join(dir, f))
    await build(file)
    execFileSync('cargo', ['build', '--profile', 'fasttest', '--example', 'row_table'], { cwd: join(root, 'core'), stdio: 'inherit' })
    execFileSync(join(root, 'core/target/fasttest/examples/row_table'), [file, answers, '--jobs', opt('--jobs', '4')], { stdio: 'inherit' })
    const text = compare(file, answers)
    writeFileSync(report, `${text}\n`)
    console.log(`${text.split('\n').filter((l) => !/^- |^ {2}- /.test(l)).join('\n')}\n全部: ${report}`)
  } else throw Error('使い方: around.mjs run|make|compare（ファイルの頭）')
}
