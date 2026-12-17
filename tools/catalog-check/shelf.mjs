// 棚（サンプルの欄）の下書きと確かめの道具（文書 23 の ST0。docs/plan-sample-topics.md の 5 章）。
//
//   node tools/catalog-check/shelf.mjs draft ST6 [--work ../catalog-work]
//       棚の表（shelf23/table.json）で step が ST6 の n・ID について、一覧（catalog2.json。拡張編は shelf23/ext59-tests.json）の式と、
//       run.cjs と同じ決め方（catalog-lib.cjs の modeOf・settingOf）で、次元・表示範囲・スライダー・媒介変数の範囲を入れたサンプルの下書きを
//       shelf23/draft/ST6.ts に書く（リポジトリの外。題名は空。行の頭に n と状態のコメント）。全部の行が latexToText で変換できるかも数える
//   node tools/catalog-check/shelf.mjs check ST6 [--work ../catalog-work] [--url http://localhost:5199] [--no-shots]
//       web/src/lib/samples.ts を読んで、足した数・落とした数（shelf23/map.json）・n とサンプルの対応（shelf23/match-ST6.json）・
//       D17 の照合（題名が一覧の題と同じ 0・元の文書の文と 12 文字以上続けて同じ所 0）を出す。--url があれば、足した例を 1 つずつ撮って
//       shelf23/shots/ST6/ に置く（web/scripts/check.cjs --sample 題名 --wait 3000 --shot）。終わりのコード = 照合に引っかかった数 + 結びつかない足した n の数
//   node tools/catalog-check/shelf.mjs check --all [--work ../catalog-work]
//       ステップを決めずに、今ある全部のサンプルを、一覧の全部（958 ＋ 拡張編の試した式）に当てる
//
// 一覧の文（題名・説明・元の文書の文）はリポジトリの外。ここには式も題も入れない（D17）。
// Node 24 は .ts をそのまま読める。--work の既定は ../catalog-work（リポジトリの隣）。
import fs from 'node:fs'
import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { spawnSync } from 'node:child_process'

const require = createRequire(import.meta.url)
const here = path.dirname(fileURLToPath(import.meta.url))
const repo = path.resolve(here, '../..')
const lib = require('./catalog-lib.cjs')
const { modeOf, settingOf, inputOf, tupleSize } = lib

// ---- D17 の照合で、一致に数えないもの（名前だけの一致・ふつうの数学の名前。D3）。長い名前の一致をここに足す ----
const EXEMPT = [
  'ワイエルシュトラウス関数',
  'ワイエルシュトラス関数',
  'リーマンのゼータ関数',
  'ベルヌーイのレムニスケート',
  'ガウスの発散定理',
  'ストークスの定理',
  'コーシーの積分公式',
  'ルベーグ積分',
  'ヒルベルト曲線',
  'ペアノ曲線',
  'ディリクレ関数',
  'アポロニウスのガスケット',
  'ロジスティック写像の分岐',
]
const WINDOW = 12

// ---- 引数 ----
const args = process.argv.slice(2)
const cmd = args[0]
const opt = (name, def) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : def
}
const work = path.resolve(opt('--work', path.join(repo, '..', 'catalog-work')))
const shelf = path.join(work, 'shelf23')
const readJson = (p) => JSON.parse(fs.readFileSync(p, 'utf8'))

// ---- 下書き ----
/** 文字列の LaTeX を、サンプルの書き方（String.raw`…` か、バッククォート・${ を含むなら JSON）にする */
function raw(s) {
  return /`|\$\{/.test(s) ? JSON.stringify(s) : `String.raw\`${s}\``
}

/** 設定の範囲の文（`0\le t\le 2\pi`）から [名前, 下, 上] を取り出す。1 文字の ASCII の名前だけ（ギリシャ文字は行の後ろの括弧のまま） */
function splitRange(r) {
  const m = /^(.*?)\\le(?![a-z])\s+([A-Za-z])\s*\\le(?![a-z])\s*(.*)$/.exec(r)
  return m ? [m[2], m[1].trim(), m[3].trim()] : null
}

/** 一覧の 1 項目 → サンプルの下書き（文字列）。result は run22・ext59-run の記録（足したスライダーの名前 added を使う） */
function draftOf(item, result) {
  const mode = modeOf(item)
  const set = settingOf(item)
  const rangeMap = {}
  const rest = []
  for (const r of set.ranges) {
    const sp = splitRange(r)
    if (sp && !rangeMap[sp[0]]) rangeMap[sp[0]] = [sp[1], sp[2]]
    else rest.push(r)
  }
  const sliderOpt = (min, max) => `options: { slider: { min: ${min}, max: ${max}, complex: false, stack: false } }`
  const rows = []
  const have = new Set()
  for (const p of set.params) {
    const name = p.split('=')[0].replace(/\\/g, '').trim()
    have.add(name)
    rows.push(`{ latex: ${raw(p)}, param: '${name}', ${sliderOpt(-5, 5)} }`)
  }
  // 道具が足したスライダー（run の added。値は 1 で貼る。範囲は絵を見て直す）
  for (const a of result?.added || []) {
    const name = a.replace(/\\/g, '')
    if (have.has(name)) continue
    have.add(name)
    rows.push(`{ latex: ${raw(`${a}=1`)}, param: '${name}', ${sliderOpt(-5, 5)} }`)
  }
  for (const l of item.lines) {
    const isTuple = tupleSize(l) >= 2
    const latex = rest.length && isTuple ? `${l}\\ (${rest.join(',')})` : l
    const ranges = isTuple && Object.keys(rangeMap).length ? `, options: { ranges: { ${Object.entries(rangeMap).map(([k, v]) => `${k}: [${raw(v[0])}, ${raw(v[1])}]`).join(', ')} } }` : ''
    rows.push(`{ latex: ${raw(latex)}${ranges} }`)
  }
  const flat = mode.flat ? 'flat: true, ' : ''
  const view = `view: { dims: ${mode.flat ? 3 : mode.dims}, half: ${set.half}${set.center ? `, xy: [${set.center[0] - set.half}, ${set.center[0] + set.half}, ${set.center[1] - set.half}, ${set.center[1] + set.half}]` : ''} }`
  return `{ label: '', ${flat}${view}, items: [\n      ${rows.join(',\n      ')},\n    ] }`
}

/** n → 記録（run22 の results.jsonl。拡張編は ext59-run* を番号順に読んで、後の記録で上書き） */
function loadResults() {
  const byN = new Map()
  const read = (p) => {
    if (!fs.existsSync(p)) return
    for (const line of fs.readFileSync(p, 'utf8').split('\n')) if (line.trim()) {
      const r = JSON.parse(line)
      byN.set(r.n, r)
    }
  }
  read(path.join(work, 'run22', 'results.jsonl'))
  const runs = fs.readdirSync(shelf).filter((f) => /^ext59-run\d+$/.test(f)).sort((a, b) => Number(a.slice(9)) - Number(b.slice(9)))
  for (const d of runs) read(path.join(shelf, d, 'results.jsonl'))
  return byN
}

/** 棚の表の step の項目（n は一覧の n、拡張編は ext59-tests.json の主な式 = id が一致するもの）。{ key, n, state, item } */
function stepItems(step) {
  const table = readJson(path.join(shelf, 'table.json'))
  const catalog = new Map(readJson(path.join(work, 'catalog2.json')).map((e) => [e.n, e]))
  const tests = readJson(path.join(shelf, 'ext59-tests.json'))
  const out = []
  for (const x of table.catalog) if (x.step === step) out.push({ key: String(x.n), n: x.n, state: x.state, how: x.how, item: catalog.get(x.n) })
  for (const x of table.ext59) if (x.step === step) out.push({ key: x.id, n: tests.find((t) => t.id === x.id)?.n, state: x.state, how: x.how, needs: x.needs, item: tests.find((t) => t.id === x.id) })
  return out.filter((o) => o.item || (console.error(`一覧に無い: ${o.key}`), false))
}

async function loadApp() {
  const latex = await import(pathToFileURL(path.join(repo, 'web/src/lib/latex.ts')).href)
  const samples = await import(pathToFileURL(path.join(repo, 'web/src/lib/samples.ts')).href)
  // Σm・Σd の行（ブール代数の記法。画面は ⚙ が無くても自動で読む）は、画面と同じく命令の形にしてから変換する（文書 23 の ST9）
  const latexToText = (l) => latex.latexToText(latex.isBooleanNotation(l) ? latex.booleanLatex(l) : l)
  return { latexToText, groups: samples.SAMPLE_GROUPS }
}

async function draft(step) {
  const { latexToText } = await loadApp()
  const results = loadResults()
  const list = stepItems(step)
  fs.mkdirSync(path.join(shelf, 'draft'), { recursive: true })
  let unreadable = 0
  const body = []
  for (const o of list) {
    const text = draftOf(o.item, results.get(o.n))
    for (const l of o.item.lines) {
      try {
        latexToText(l)
      } catch (e) {
        unreadable++
        console.log(`変換できない行: ${o.key}: ${String(e.message).slice(0, 60)}`)
      }
    }
    body.push(`    // ${o.key}（${o.state}${o.how && o.how !== 'そのまま' ? '・' + o.how : ''}${o.needs ? '・前提 ' + o.needs : ''}）\n    ${text},`)
  }
  const file = path.join(shelf, 'draft', `${step}.ts`)
  fs.writeFileSync(file, `// ${step} の下書き（shelf.mjs draft。リポジトリの外。題名は空: 絵を見て自分の言葉で書く）\nexport const DRAFT = [\n${body.join('\n')}\n]\n`, 'utf8')
  console.log(`${step}: 下書き ${list.length} 個（変換できない行 ${unreadable}）→ ${file}`)
  return unreadable ? 1 : 0
}

// ---- 照合 ----
/** 比べる文字だけにする（空白・記号を除く。かなと漢字と英数だけ） */
const norm = (s) => s.replace(/\$[^$]*\$/g, '').replace(/[\s\p{P}\p{S}]/gu, '')
const stripExempt = (s) => EXEMPT.reduce((a, e) => a.split(e).join(' '), s)

/**
 * D17: labels（足したサンプルの題名）が、一覧の題（titles）と同じ、または元の文書の文（sources）と 12 文字以上続けて同じ。
 * 式（$…$）・名前だけの一致（EXEMPT）は除く。{ sameTitle: [題名], overlap12: [{ label, text }] }
 */
function d17(labels, titles, sources) {
  const titleSet = new Set(titles.map(norm).filter(Boolean))
  const windows = new Map()
  for (const src of sources) {
    // 文の切れ目（句読点・括弧・改行）で区切って、12 文字の窓を集める
    for (const piece of stripExempt(src).replace(/\$[^$]*\$/g, ' ').split(/[\n。、．，（）()「」『』・：:；;]/)) {
      const p = piece.replace(/\s/g, '')
      for (let i = 0; i + WINDOW <= p.length; i++) windows.set(p.slice(i, i + WINDOW), p)
    }
  }
  const sameTitle = []
  const overlap12 = []
  for (const label of labels) {
    if (titleSet.has(norm(label))) sameTitle.push(label)
    for (const piece of stripExempt(label).replace(/\$[^$]*\$/g, ' ').split(/[\n。、．，（）()「」『』・：:；;]/)) {
      const p = piece.replace(/\s/g, '')
      for (let i = 0; i + WINDOW <= p.length; i++) {
        const w = p.slice(i, i + WINDOW)
        if (windows.has(w)) {
          overlap12.push({ label, text: w })
          break
        }
      }
    }
  }
  return { sameTitle, overlap12 }
}

/** 式の変換（latexToText）の文の並び。変換できない行は null */
function textsOf(latexToText, lines) {
  const out = []
  for (const l of lines) {
    try {
      out.push(latexToText(l))
    } catch {
      return null
    }
  }
  return out
}

/** n（または ID）→ 結びついたサンプルの題名。サンプルの行の文の集合に、一覧の項目の行の文が全部ある（latexToText の文がそろう） */
function matchSamples(latexToText, groups, items) {
  const samples = groups.flatMap((g) => g.samples.map((s) => ({ group: g.title, label: s.label, texts: new Set(textsOf(latexToText, s.items.map((i) => i.latex)) || []) })))
  const match = new Map()
  for (const o of items) {
    const need = textsOf(latexToText, o.item.lines)
    if (!need || !need.length) continue
    const hits = samples.filter((s) => need.every((t) => s.texts.has(t)))
    if (hits.length) match.set(o.key, hits.map((h) => `${h.group} / ${h.label}`))
  }
  return match
}

function loadSources() {
  const dir = path.join(work, 'source')
  return fs.readdirSync(dir).filter((f) => f.endsWith('.md')).map((f) => fs.readFileSync(path.join(dir, f), 'utf8'))
}

async function check(step) {
  const { latexToText, groups } = await loadApp()
  const all = step === '--all'
  let items
  if (all) {
    const catalog = readJson(path.join(work, 'catalog2.json'))
    const tests = readJson(path.join(shelf, 'ext59-tests.json'))
    items = [...catalog.map((e) => ({ key: String(e.n), n: e.n, item: e })), ...tests.map((e) => ({ key: e.id, n: e.n, item: e }))]
  } else {
    items = stepItems(step)
  }
  const match = matchSamples(latexToText, groups, items)
  const mapPath = path.join(shelf, 'map.json')
  const map = fs.existsSync(mapPath) ? readJson(mapPath) : {}
  const dropped = items.filter((o) => map[o.key]?.dropped)
  const added = items.filter((o) => match.has(o.key))
  const missing = items.filter((o) => !match.has(o.key) && !map[o.key]?.dropped)
  const sampleCount = groups.reduce((a, g) => a + g.samples.length, 0)
  if (all) console.log(`（うち一覧の 958 個で結びつく ${added.filter((o) => Number(o.n) < 1000).length}・拡張編の試した式で ${added.filter((o) => Number(o.n) >= 3000).length}）`)
  console.log(`${all ? '全部' : step}: 一覧 ${items.length} 個・足した（サンプルと結びつく）${added.length}・落とした（map.json）${dropped.length}・まだ ${missing.length}`)
  console.log(`今のサンプル: 大分類 ${new Set(groups.map((g) => g.field)).size}・欄 ${groups.length}・${sampleCount} 個`)
  let bad = 0
  // 足した数 + 落とした数 = ステップの数（足りなければ、まだ足していない）
  if (!all) {
    const doneAll = added.length + dropped.length
    console.log(`ステップの数 ${items.length} に対して 足した+落とした = ${doneAll}${doneAll === items.length ? '（そろった）' : ''}`)
    const over = Math.floor(items.length / 10)
    if (dropped.length > over) {
      console.log(`落としすぎ: ${dropped.length} 個（1 割 = ${over} 個まで。D7）`)
      bad++
    }
    const noReason = dropped.filter((o) => !String(map[o.key].dropped).trim())
    if (noReason.length) {
      console.log(`落とした理由が空: ${noReason.map((o) => o.key).join(' ')}`)
      bad++
    }
  }
  fs.writeFileSync(
    path.join(shelf, `match-${all ? 'all' : step}.json`),
    JSON.stringify({ added: Object.fromEntries([...match]), dropped: Object.fromEntries(dropped.map((o) => [o.key, map[o.key].dropped])), missing: missing.map((o) => o.key) }, null, 1),
  )
  // D17 の照合: 足したサンプルの題名（all は今の全部のサンプル）
  const labels = all ? groups.flatMap((g) => g.samples.map((s) => s.label)) : [...new Set([...match.values()].flat().map((s) => s.split(' / ').slice(1).join(' / ')))]
  if (!all) for (const o of items) if (map[o.key]?.label) labels.push(map[o.key].label)
  const catalogAll = readJson(path.join(work, 'catalog2.json'))
  const titles = catalogAll.flatMap((e) => [e.title, e.title.replace(/^[A-Z]+-?\d+\s*/, ''), e.label].filter(Boolean))
  const extra = catalogAll.flatMap((e) => [e.desc, e.expect, e.title, e.label].filter(Boolean))
  const r = d17(labels, titles, [...loadSources(), ...extra])
  console.log(`D17: 題名 ${labels.length} 個・一覧の題と同じ ${r.sameTitle.length}・元の文と ${WINDOW} 文字以上同じ ${r.overlap12.length}（式の中・名前だけの一致は除く）`)
  for (const s of r.sameTitle) console.log(`  題が同じ: ${s}`)
  for (const o of r.overlap12) console.log(`  文が同じ: ${o.label}  ←  ${o.text}`)
  bad += r.sameTitle.length + r.overlap12.length
  if (!all && missing.length && added.length + dropped.length > 0) console.log(`まだ足していない: ${missing.map((o) => o.key).join(' ')}`)
  // 絵を撮る（足した例だけ。--url があるとき）
  const url = opt('--url', null)
  if (!all && url && !args.includes('--no-shots')) {
    const dir = path.join(shelf, 'shots', step)
    fs.mkdirSync(dir, { recursive: true })
    let k = 0
    for (const label of new Set(labels)) {
      const file = path.join(dir, `${String(++k).padStart(2, '0')}.png`)
      const rr = spawnSync(process.execPath, [path.join(repo, 'web/scripts/check.cjs'), '--base', url, '--sample', label, '--wait', '3000', '--canvas', '--shot', file], { encoding: 'utf8' })
      if (rr.status !== 0) console.log(`撮れなかった: ${label}: ${(rr.stderr || rr.stdout).slice(0, 120)}`)
    }
    console.log(`絵: ${k} 枚 → ${dir}`)
  }
  return bad
}

if (cmd === 'draft' && args[1]) process.exit(await draft(args[1]))
else if (cmd === 'check' && args[1]) process.exit(await check(args[1]))
else {
  console.error('使い方: shelf.mjs draft STn | check STn|--all [--work ../catalog-work] [--url http://localhost:5199] [--no-shots]')
  process.exit(2)
}
