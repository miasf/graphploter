// 読める記法と、数式キーボードの入れ口の対応を、1 つずつ表にする（docs/key-entrances.md を作る）。
//
//   node --experimental-strip-types --no-warnings scripts/key-entrances.mjs           表を作り直す
//   node --experimental-strip-types --no-warnings scripts/key-entrances.mjs --check   入れ口の無い記法だけを出す（あれば終了コード 1）
//
// 記法は、答えの表 core/tests/data/*.tsv の行と README の式から集める: LaTeX の命令・\operatorname などの名前・\text の言葉。
// 入れ口は、キーと長押しの候補の入れる式に、その命令・名前・言葉が入っているもの（いちばん短い式のキーと、ほかの数）。
// 入れ口の無いものは、別の書き方のキーがある（ALIASES）か、行で自分で付ける名前（:⇔ などで決めた名前）かを書く
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import * as C from '../src/lib/calcKeys.ts'
import { MATRIX_PAGE } from '../src/lib/keyMore.ts'
import { SYMBOL_PAGES } from '../src/lib/keyboardSymbols.ts'

const root = new URL('../../', import.meta.url)
const text = (path) => readFileSync(new URL(path, root), 'utf8')

/** 同じ意味の命令 → 表で使う書き方 */
const SAME = {
  '\\leq': '\\le', '\\leqq': '\\le', '\\leqslant': '\\le', '\\geq': '\\ge', '\\geqq': '\\ge', '\\geqslant': '\\ge', '\\neq': '\\ne', '\\dfrac': '\\frac', '\\tfrac': '\\frac',
  '\\implies': '\\Rightarrow', '\\iff': '\\Leftrightarrow', '\\vee': '\\lor', '\\wedge': '\\land', '\\lnot': '\\neg', '\\emptyset': '\\varnothing', '\\rightarrow': '\\to', '\\dots': '\\ldots', '\\cdots': '\\ldots',
  '\\lVert': '\\Vert', '\\rVert': '\\Vert', '\\|': '\\Vert', '\\bar': '\\overline', '\\top': '^T', '\\owns': '\\ni', '\\lbrace': '{ }', '\\rbrace': '{ }',
}
/** 大きさ・空き・括弧の種類など、意味の無い命令 */
const PLAIN = new Set(['\\left', '\\right', '\\middle', '\\big', '\\Big', '\\bigl', '\\bigr', '\\Bigl', '\\Bigr', '\\bigg', '\\Bigg', '\\biggl', '\\biggr', '\\begin', '\\end', '\\displaystyle', '\\textstyle', '\\limits', '\\nolimits',
  '\\quad', '\\qquad', '\\lvert', '\\rvert', '\\vert', '^T', '{ }', '\\mathsf', '\\mathrm', '\\mathbf', '\\mathbb', '\\mathcal', '\\mathfrak', '\\operatorname', '\\text', '\\placeholder', '\\hline', '\\phantom', '\\color', '\\textcolor', '\\colorbox', '\\fbox', '\\Large', '\\tag', '\\label', '\\mathstrut', '\\smash', '\\vdots', '\\ddots'])

/** キーの無い書き方 → 同じ意味のキーのある書き方 */
const ALIASES = {
  null: '\\operatorname{nullity}', Corr: '\\rho', Cum: '\\kappa', BM: '\\operatorname{Brown}', Wiener: '\\operatorname{Brown}', PoissonProcess: '\\operatorname{PP}', Ln: '\\operatorname{Log}',
  sn: '\\operatorname{jacobiSN}', cn: '\\operatorname{jacobiCN}', dn: '\\operatorname{jacobiDN}', Li: '\\operatorname{polylog}', taylor: '\\operatorname{Taylor}', Bd: '\\partial', Area: '\\operatorname{area}', Vol: '\\iiint',
  arsinh: '\\operatorname{arcsinh}', arcosh: '\\operatorname{arccosh}', artanh: '\\operatorname{arctanh}', arctan2: '\\operatorname{atan2}', GCD: '\\gcd', LCM: '\\operatorname{lcm}', Eig: '\\operatorname{eig}', N: '\\operatorname{N}',
  card: '\\left|', rot: '\\nabla', grad: '\\nabla', div: '\\nabla', FP: '\\operatorname{f.p.}', 'Pf.': '\\operatorname{f.p.}', 'p.v.': '\\operatorname{PV}', Riem: 'R^i{}_{jkl}', Po: '\\operatorname{Poisson}', 'i.i.d.': '\\mathrm{iid}', B: '\\operatorname{Bin}',
  int: '\\operatorname{int}', '\\atop': '\\brace', '\\varlimsup': '\\limsup', '\\varliminf': '\\liminf', '\\iiiint': '\\iiint', '\\stackrel': '\\overset', '\\hookrightarrow': '\\to',
  '\\bm': '\\mathbf{0}', '\\square': '\\Box', '\\dotsc': '\\ldots', '\\dotsb': '\\ldots', '\\dotsm': '\\ldots', '\\dotso': '\\ldots', '\\dotsi': '\\ldots', '\\ldotp': '\\ldots', '\\cdotp': '\\cdot', '\\lg': '\\log', lg: '\\log', '\\bigm': '\\mid',
  cbrt: '\\sqrt', d: '\\int', dt: '\\int', e: '\\exp', bd: '\\partial', volume: '\\iiint', '-a.e.': '\\text{a.e.}', 'a.e. on': '\\text{a.e.}', odd: '\\text{ が奇数}', 'is even': '\\text{ は偶数}', 'is irrational': '\\text{ は無理数}', 'is invertible': '\\text{ は可逆}',
  'is closed': '\\text{ は閉集合}', converges: '\\text{ は収束}', 'such that': '\\mid', 's.t.': '\\mid', if: '\\text{ ならば }', then: '\\text{ ならば }', 'unif.': '\\rightrightarrows', def: ':\\Leftrightarrow',
  Ai: '\\operatorname{airyAi}', Bi: '\\operatorname{airyBi}', 'ess\\,inf': '\\operatorname{ess\\,sup}',
  'は対角化できない': '\\text{ は対角化可能}', 'は射影行列': '\\text{ は冪等行列}', 'はべき零': '\\text{ は冪零行列}', 'は可換群': '\\text{ はアーベル群}', 'で極大': '\\text{ で極小}', 'も': '\\text{ ならば }', 'に沿って続けた値': '\\text{ に沿った解析接続}', 'を': '\\text{ に沿った解析接続}', 'は原子': '\\operatorname{atoms}', 'ほかは': '\\text{それ以外}', 'の中で）': '\\operatorname{cl}',
}
/** README の説明の式の中の語で、打つ記法でないもの（プログラムの説明・量の名前・例の点の名前） */
const PROSE = new Set(['角の和', '長さ', '実際', '幅', '明るさ', '標準偏差', '四分位範囲', '尺度', '2 次式', 'は垂線の足', '名前', '…', 'c', 'cr', 'clamp', 'radius', 'rad', 'A', 'FX', 'X=X+YF+,Y=-FX-Y', '"', '"F"', '（', '\\scriptstyle', '\\scriptscriptstyle', '\\propto'])

const WORD = /\\(operatorname\*?|text|textrm|mathrm|mathsf|mathbf|mathbb|mathcal|mathfrak|mathscr)\s*(?:\{([^{}]*)\}|([A-Za-z0-9]))|\\[A-Za-z]+/g
/** 式の中の命令・名前・言葉（`名前 sin`・`言葉 は素数`・`\mathbb Z`・`\sum`） */
function marks(latex) {
  const out = new Set()
  // 行列・場合分けの改行 \\ の後ろの文字を、命令の名前と取り違えない
  for (const m of latex.replace(/\\\\/g, ' ').matchAll(WORD)) {
    if (!m[1]) {
      const cmd = SAME[m[0]] ?? m[0]
      if (!PLAIN.has(cmd)) out.add(cmd)
      continue
    }
    const body = (m[2] ?? m[3]).replace(/\s+/g, ' ').trim()
    if (!body) continue
    if (m[1] === 'text' && /[ぁ-んァ-ヶ一-龠]/.test(body)) out.add(`言葉 ${plain(body)}`)
    else if (/^(operatorname\*?|mathrm|textrm|text)$/.test(m[1])) out.add(`名前 ${body}`)
    else if (m[1] === 'mathbb' || (m[1] === 'mathbf' && /^\d$/.test(body))) out.add(`\\${m[1]}{${body}}`)
  }
  return out
}
/** 言葉の、答えの変わらない違いをそろえる（「である」・「でない」・助詞の前の空白） */
const plain = (w) => w.replace(/[。、]$/, '').replace(/(?:である|ではない|でない|する|しない)$/, '')

const keys = [
  ...C.CALC_PAGES.map((p) => ['∑∫∈', p.title, p.rows]), ...C.CALC_VIEW_PAGES.map((p) => ['∑∫∈', p.title, p.rows]),
  ...C.FUNCTION_TAB_PAGES.map((p) => ['f(x)', p.title, p.rows]),
  ...C.MATRIX_ROWS.map((r, k) => ['行列', ['雛形', '演算', 'ベクトル', '作図'][k] ?? MATRIX_PAGE, [r]]), ['行列', '線形代数', C.LINEAR_KEYS], ['行列', '外積代数', C.EXTERIOR_KEYS], ['行列', 'テンソル', C.TENSOR_KEYS], ['行列', 'テンソルの階数', C.TENSOR_RANK_KEYS],
  ...C.MATRIX_VIEW_PAGES.map((p) => ['行列', p.title, p.rows]),
  ...C.SPECIAL_PAGES.map((p) => ['特殊', p.title, [p.keys]]),
  ...SYMBOL_PAGES.map((p) => ['abc', p.title, p.rows ?? [p.keys ?? []]]),
]
/** 命令・名前・言葉 → 入れ口の並び */
const entrances = new Map()
const add = (latex, where) => {
  const found = marks(latex ?? '')
  // \sin と \operatorname{sin} は同じ名前
  for (const m of [...found]) {
    if (/^\\[A-Za-z]{2,}$/.test(m)) found.add(`名前 ${m.slice(1)}`)
    else if (/^名前 [A-Za-z]{2,}$/.test(m)) found.add(`\\${m.slice(3)}`)
  }
  for (const m of found) entrances.set(m, [...(entrances.get(m) ?? []), { ...where, size: (latex ?? '').length + (where.page ? 0 : 1e6) }])
}
const shown = (k) => (typeof k === 'string' ? k : (k.label ?? k.latex ?? k.insert)).replace(/<[^>]*>/g, '')
for (const [tab, page, rows] of keys) {
  for (const k of rows.flat()) {
    const own = typeof k === 'string' ? k : (k.insert ?? k.latex)
    add(own, { tab, page, key: shown(k), hold: 0 })
    if (typeof k !== 'string') for (const [i, v] of (k.variants ?? []).entries()) add(typeof v === 'string' ? v : (v.insert ?? v.latex), { tab, page, key: shown(k), hold: i + 1 })
  }
}
// 「123」「xyz」のタブは mathSetup.ts の中にあり、MathLive が無いと読めないので、書いてある命令だけを見る
add(text('web/src/lib/mathSetup.ts').replaceAll('\\\\', '\\'), { tab: '123・xyz', page: '', key: '', hold: 0 })

// いちばん短い式を入れるキー（その記法だけのキー）を先に
for (const list of entrances.values()) list.sort((a, b) => a.size - b.size)

/** 記法 → 使っている式の数と、いちばん短い例 */
const used = new Map()
/** 行で自分で付けた名前（\operatorname{Even}(f) :⇔ …・下付きだけの名前） */
const own = new Set()
const see = (latex, from) => {
  for (const m of latex.matchAll(/\\(?:operatorname|mathrm)\{([A-Za-z]+)\}(?:\\left)?\([^=]*?\)\s*:\\(?:Leftrightarrow|iff)/g)) own.add(`名前 ${m[1]}`)
  for (const m of latex.matchAll(/[_^]\{?\\(?:text|mathrm|operatorname)\{([^{}]*)\}/g)) own.add(`名前 ${m[1]}`)
  for (const m of marks(latex)) {
    const e = used.get(m) ?? { n: 0, example: latex, from }
    e.n++
    if (latex.length < e.example.length) e.example = latex
    used.set(m, e)
  }
}
for (const f of readdirSync(new URL('core/tests/data/', root)).filter((f) => f.endsWith('.tsv') && f !== 'key_entrances.tsv').sort()) {
  for (const line of text(`core/tests/data/${f}`).split('\n')) {
    if (!line || line.startsWith('#')) continue
    const latex = line.split('\t').find((c) => c.includes('\\') && !c.includes('@'))
    if (latex) for (const part of latex.split(';;')) see(part.trim(), f)
  }
}
for (const line of text('README.md').split('\n')) for (const m of line.matchAll(/\$([^$]+)\$|`([^`]*\\[^`]*)`/g)) see((m[1] ?? m[2]).trim(), 'README.md')

const say = (e) => `${e.tab}${e.page ? ` › ${e.page} › ${e.key}` : ''}${e.hold ? `（長押しの ${e.hold} 番目）` : ''}`
/** 記法 1 つの入れ口の文（無ければ null） */
function entrance(m) {
  const own_ = entrances.get(m)
  if (own_) return say(own_[0]) + (own_.length > 1 ? `　ほか ${own_.length - 1}` : '')
  const name = m.replace(/^(?:名前|言葉) /, '')
  const to = ALIASES[name]
  if (to) {
    const target = [...marks(to)].map((t) => entrances.get(t)).find(Boolean)
    return `\`${to}\` と同じ${target ? `: ${say(target[0])}` : ''}`
  }
  if (own.has(m)) return '行で自分で付ける名前'
  // 言葉の一部の違い（「は対称行列」と「も対称行列」・「で連続」と「は連続」）は、同じ述語のキー
  if (m.startsWith('言葉 ')) {
    const stem = m.slice(3).replace(/^(?:は|が|も|で|を|に|と|の|上で|上|かつ)+/, '').replace(/(?:ならば|のとき|の|と|で|である)$/, '')
    const near = [...entrances].filter(([k]) => k.startsWith('言葉 ') && stem.length >= 1 && (k.includes(stem) || (k.length > 5 && stem.includes(k.slice(3).replace(/^[はがもでをにとの]/, '')))))
    if (near.length) return `「${near[0][0].slice(3)}」の言い換え: ${say(near[0][1][0])}`
  }
  return null
}

const rows = [...used].filter(([m]) => !PROSE.has(m.replace(/^(?:名前|言葉) /, ''))).map(([m, e]) => ({ m, ...e, to: entrance(m) }))
const missing = rows.filter((r) => !r.to).sort((a, b) => b.n - a.n)
console.log(`記法 ${rows.length} 個のうち、入れ口の無いもの ${missing.length} 個`)
for (const r of missing) console.log(`${r.n}\t${r.m}\t${r.from}\t${r.example.slice(0, 120)}`)
if (process.argv.includes('--check')) process.exit(missing.length ? 1 : 0)

const cell = (s) => s.replaceAll('|', '\\|')
const table = (title, list) => [`## ${title}（${list.length} 個）`, '', '| 記法 | 例 | 入れ口 |', '|---|---|---|',
  ...list.map((r) => `| ${cell(r.m.startsWith('\\') ? `\`${r.m}\`` : r.m.replace(/^(?:名前|言葉) /, ''))} | \`${cell(r.example.slice(0, 90))}${r.example.length > 90 ? ' …' : ''}\` | ${cell(r.to ?? '**無い**')} |`), '']
const pick = (f) => rows.filter((r) => f(r.m)).sort((a, b) => b.n - a.n || (a.m < b.m ? -1 : 1))
writeFileSync(new URL('docs/key-entrances.md', root), [
  '# 読める記法と、数式キーボードの入れ口', '',
  '`web/scripts/key-entrances.mjs` が作る表（手で直さない）。記法は `core/tests/data/*.tsv` の行と README の式から集め、多く使う順に並べる。',
  '入れ口は「タブ › 頁 › キー」。長押しの候補なら、その番目。候補を足す所は `web/src/lib/keyMore.ts`。', '',
  ...table('命令と記号', pick((m) => m.startsWith('\\'))),
  ...table('名前', pick((m) => m.startsWith('名前 '))),
  ...table('言葉の文', pick((m) => m.startsWith('言葉 '))),
].join('\n') + '\n')
