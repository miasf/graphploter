// 答えの表（core/tests/data/ の .tsv・.txt）の行を全部、row_table（core/examples/row_table.rs）の読む 1 つの表にする。
// LaTeX の行は、指した版の画面の変換（web/src/lib/latex.ts）を通す。
//
//   node --experimental-strip-types --no-warnings tables.mjs <出力.tsv> [--latex 版の根] [--data 版の根]… [--only 名前の正規表現]
//
// --latex: 変換に使う版（既定はこの版）。--data: 表を読む版（何度でも書ける。既定はこの版。前の版にしか無い行も流すため、2 つ渡す）
// 出力: 鍵・読み方・文。<出力>.want に 鍵・表の名前:行・正しい答え・LaTeX か文。鍵は 表の名前と、変換の前の行（行の番号が動いても、変換が変わっても同じ行と分かる）
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../..')
const DATA = 'core/tests/data'

/** 行の表でないもの（数値の参照値・GLSL の控え） */
const NOT_ROWS = new Set(['glsl_real_snapshot.txt', 'k0_bits.txt'])

// 読み方（表を読む core のテストと同じ）。Sheet: 一覧に自分の行も入れ、範囲 ±10。Sets: 自分の行を入れず ±5
const SHEET = 'line all view=10'
const SETS = 'line view=5'
const WIDE = 'line view=30'
const cut = (sep) => (cell) => cell.split(sep).map((r) => r.trim()).filter(Boolean)
const semi = cut(' ; ')
const two = cut(';;')
/** 0.2・1/2・((1)/(2)) の数。数だけでなければ NaN */
const amount = (t) => {
  const [a, b] = t.replace(/^\((.*)\)$/, '$1').split('/').map((x) => x.trim().replace(/^\((.*)\)$/, '$1'))
  return a === '' || b === '' ? NaN : b === undefined ? Number(a) : Number(a) / Number(b)
}
/** d=0.2・a_1=1 の形の前の行を、画面と同じくスライダーにする（V-E+F=2 のような式は、条件のまま） */
const sliders = (rows) =>
  rows.map((r, k) => {
    const m = /^([\p{L}\d_{} ]*)=(.*)$/u.exec(r)
    const v = m && amount(m[2])
    return k < rows.length - 1 && Number.isFinite(v) ? `$${m[1].replace(/[_{} ]/g, '')}=${v}` : r
  })

/** [`sliders`] と同じ。ただし xy=6・2a=3・αβ=2 のような積の等式と tanθ=2 のような方程式は、画面と同じく条件のまま（名前 1 つの行だけがスライダー） */
const ONE_NAME = /^\s*(?:\{(?:alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|kappa|lambda|mu|nu|xi|rho|sigma|tau|phi|varphi|chi|psi|omega)\}|alpha|beta|gamma|theta|lambda|mu|rho|sigma|tau|phi|omega|\p{L})\s*(?:_\s*(?:\d+|\(\d+\)|\{\d+\}))?\s*=/u
const letters = (rows) => sliders(rows).map((r, k) => (r === rows[k] || ONE_NAME.test(rows[k]) ? r : rows[k]))

/** $a_1=1 のスライダーの名前は、画面と同じ a1 */
const named = (rows) => rows.map((r) => (r.startsWith('$') ? r.replace(/^[^=]*/, (n) => n.replace(/[_{} ]/g, '')) : r))

/** 番号・分野・行（LaTeX）・答え・理由 */
const numbered = (how, given = (r) => r) => (c) => [{ want: c[3], latex: c[2], how, given }]
/** 組・答え・文 */
const grouped = (how) => (c) => [{ want: c[1], rows: semi(c[2]), how: `${how} value` }]
/** 答え・文 */
const plain = (how) => (c) => [{ want: c[0], rows: semi(c[1]), how }]

/** 表ごとの欄の読み方。ここに無い .tsv で、番号から始まる 4〜5 欄の表は check_table の形と読む */
const TABLES = {
  'analysis_formulas.tsv': (c) => [{ want: c[0], latex: c[2], how: SHEET, given: sliders }],
  'analysis_rows.tsv': numbered(SHEET, sliders),
  'any_function.tsv': numbered(WIDE, sliders),
  'any_tensor.tsv': (c) => [{ want: c[1], rows: semi(c[2]), how: SHEET }],
  'boolean.tsv': (c) => [
    { want: c[4], latex: c[2], how: `${SETS} all value`, given: sliders },
    { want: c[4], latex: c[3], how: `${SETS} all value`, given: sliders },
    { want: '', latex: c[2], how: 'view=5 all value', given: sliders, saved: true },
    { want: '', latex: c[3], how: 'view=5 all value', given: sliders, saved: true },
  ],
  'from_samples.tsv': (c) => {
    const [want, text] = c[0].split(' | ')
    return [{ want: want.trim(), rows: semi(text), how: SETS }]
  },
  'given_rows.tsv': numbered(SHEET, sliders),
  'high_school.tsv': (c) => [{ want: c[0] === '別' ? '' : c[0].replace(/^=/, '文'), rows: semi(c[2]), how: SHEET }],
  'integral_rows.tsv': (c) => [{ want: c[1] ? `=${c[1]}` : '', rows: two(c[0]), how: 'all view=10 value' }],
  // 分野の終わりに「未決」のある行は、反対の答えを言わないことだけを見る
  'letters_in_series.tsv': (c) => numbered(WIDE)(c[1].endsWith('未決') ? [c[0], c[1], c[2], `${c[3]}?`] : c),
  'linear_rules.tsv': (c) => [{ want: c[0], latex: c[1], how: 'line view=10' }],
  'number_algebra.tsv': numbered(`${WIDE} all`, sliders),
  'orders_limits_and_sets.tsv': numbered(`${WIDE} 値`, sliders),
  'property_words.tsv': (c) => [c[2], c[3]].filter(Boolean).map((row) => ({ want: c[0], rows: [...cut('␞')(c[1]), row], how: SHEET })),
  'qa_algebra.tsv': grouped(SETS),
  'qa_algebra_ways.tsv': grouped(SETS),
  'qa_complex.tsv': grouped(SETS),
  'qa_complex_made.tsv': grouped(SETS),
  'qa_forms.tsv': grouped(SETS),
  'qa_logic.tsv': grouped(SETS),
  'qa_random.tsv': grouped(WIDE),
  'qa_random_seeds.tsv': grouped(WIDE),
  'sample_facts.tsv': plain(SETS),
  'step_conflicts.tsv': plain(SHEET),
  'strict_pairs.tsv': numbered(`${SHEET} 値`, sliders),
  'sample_facts_sets.tsv': plain(SETS),
  // 答え・行（LaTeX）・今の答え・直さない理由。数を決めた行は、画面と同じくスライダーの値にする
  'strict_left.tsv': (c) => [{ want: c[0], latex: c[1], how: `${SHEET} 値`, given: sliders }],
  'sample_facts_ways.tsv': plain(SETS),
  'set_pairs_rest.tsv': (c) => [{ want: /^[真偽]$/.test(c[2]) ? c[2] : `文${c[2]}`, rows: semi(c[3]), given: named, how: c[1] === '新' ? SETS : 'view=5' }],
  'sets_and_maps.tsv': numbered(WIDE),
  'sets_logic_topology.tsv': numbered(WIDE),
  'chance_claims.txt': (c) => {
    const [want, text] = bar(c[0])
    return ['line view=10', SHEET].map((how) => ({ want, rows: semi(text), how }))
  },
  'complex_given.txt': plain(SHEET),
  'big_numbers.txt': plain(SHEET),
  'fields_curves_topology.txt': (c) => [{ want: { T: '真', F: '偽' }[c[0]] ?? '', rows: semi(c[1]), how: SHEET }],
  'definition_pairs.txt': (c) => c.slice(6, 9).map((rows) => ({ want: '', rows: cut('␞')(rows), how: `${SETS} value`, given: sliders })),
  'letter_conditions.txt': (c) => {
    const [want, text] = c[0].split(' | ')
    return [{ want: want === '調' ? '真?' : want, rows: semi(text), how: SHEET }]
  },
  'matrix_notations.txt': (c) => {
    const [want, text] = bar(c[0])
    return [{ want, rows: semi(text), how: SHEET }]
  },
  'motions.txt': (c) => {
    const [want, text] = bar(c[0])
    return [{ want, rows: semi(text), how: SHEET }]
  },
  'opened_truth.txt': (c) => {
    const [want, text] = bar(c[0])
    return [{ want, rows: semi(text), how: SHEET }]
  },
  'row_states.txt': (c) => {
    const [want, text] = c[0].split(' | ')
    return [{ want, rows: semi(text), how: `${SHEET} value` }]
  },
  'first_sight_pairs.tsv': numbered(`${SHEET} value`, letters),
  'unseen.tsv': numbered(`${SHEET} value`, letters),
  'unseen_second.tsv': numbered(`${SHEET} value`, letters),
  'unseen_third.tsv': numbered(`${SHEET} value`, letters),
  'unseen_third_pairs.tsv': numbered(`${SHEET} value`, letters),
  'unseen_fourth.tsv': numbered(`${SHEET} value`, letters),
  'wrapped_definitions.txt': (c) => {
    const [rows, want] = c[0].split(' ⇒ ')
    return [{ want: `=${want}`, rows: two(rows), how: `${SETS} value` }]
  },
}
const bar = (l) => [l.slice(0, l.indexOf('|')), l.slice(l.indexOf('|') + 1)]
const SAME = { T: '真', F: '偽', E: '誤り', '?': '中', '―': '中', 断る: '中', 条件: '中', 次元: '中', U: '中', 解: '文この方程式の解です', 解でない: '文この方程式の解ではありません', 恒等式でない: '文恒等式としては偽' }

const lines = (path) => readFileSync(path, 'utf8').split(/\r?\n/)

/** 1 つの版の表を全部読む。読めない形の表は missed に名前を入れる */
function read(root, only, missed) {
  const dir = join(root, DATA)
  const found = []
  for (const name of readdirSync(dir).sort()) {
    if (!/\.(tsv|txt)$/.test(name) || NOT_ROWS.has(name) || !only.test(name)) continue
    const twin = name.replace(/txt$/, 'tsv')
    if (name.endsWith('.txt') && !TABLES[name]) {
      // 同じ名前の .tsv の LaTeX を変換した控え。行は .tsv から作り、控えと同じかは web のテストが見る
      if (!existsSync(join(dir, twin))) missed.push(name)
      continue
    }
    const table = lines(join(dir, name)).map((l, k) => [l, k + 1]).filter(([l]) => l.trim() && !l.startsWith('#'))
    const of = TABLES[name] ?? (table.every(([l]) => /^\d+\t/.test(l) && [4, 5].includes(l.split('\t').length)) ? numbered(SETS, sliders) : null)
    if (!of) {
      missed.push(name)
      continue
    }
    for (const [l, at] of table) for (const row of of(l.split('\t'))) found.push({ ...row, at: `${name}:${at}`, name })
  }
  return found
}

export async function make({ latex = here, data = [here], only = /./ }) {
  const { latexToSetText, latexToText } = await import(pathToFileURL(join(latex, 'web/src/lib/latex.ts')).href)
  const missed = []
  const seen = new Map()
  for (const root of data) {
    for (const r of read(root, only, missed)) {
      const source = r.latex ?? r.rows.join(' ; ')
      // 鍵: 同じ行でも、保存した行としての読みや、読み方が違えば別
      const key = `${r.name}|${r.how}|${source}`.replace(/[\t\n]/g, ' ')
      if (seen.has(key)) continue
      let text
      let how = r.how
      try {
        const rows = r.latex === undefined ? r.rows : two(r.latex).map((l) => (r.saved ? latexToText(l) : latexToSetText(l)).replace(/\s+/g, ' ').trim())
        text = (r.given ?? ((x) => x))(rows).join(' ; ')
      } catch (e) {
        how = '読めない'
        text = `画面の変換: ${e.message}`.replace(/\s+/g, ' ')
      }
      seen.set(key, { key, how, text, want: SAME[r.want] ?? r.want, at: r.at, source })
    }
  }
  return { rows: [...seen.values()], missed: [...new Set(missed)] }
}

export function write(out, rows) {
  const clean = (s) => s.replace(/[\t\n]/g, ' ')
  writeFileSync(out, rows.map((r) => `${r.key}\t${r.how}\t${clean(r.text)}\n`).join(''))
  writeFileSync(`${out}.want`, rows.map((r) => `${r.key}\t${r.at}\t${r.want}\t${clean(r.source)}\n`).join(''))
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2)
  const all = (n) => args.flatMap((a, k) => (a === n ? [resolve(args[k + 1])] : []))
  const out = args[0]
  if (!out || out.startsWith('--')) throw Error('使い方: tables.mjs <出力.tsv> [--latex 版の根] [--data 版の根]… [--only 正規表現]')
  const only = new RegExp(args.includes('--only') ? args[args.indexOf('--only') + 1] : '.')
  const { rows, missed } = await make({ latex: all('--latex')[0], data: all('--data').length ? all('--data') : undefined, only })
  write(out, rows)
  const unread = rows.filter((r) => r.how === '読めない').length
  console.log(`行 ${rows.length}（画面の変換で読めない行 ${unread}）・表 ${new Set(rows.map((r) => r.at.split(':')[0])).size}`)
  if (missed.length) {
    console.error(`流していない表: ${missed.join('・')}（欄の形が分からない。core/scripts/rows/tables.mjs の TABLES に足す）`)
    process.exitCode = 1
  }
}
