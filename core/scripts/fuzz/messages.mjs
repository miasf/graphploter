// 読めない行・打っている途中の行に出る文を点検するための行を作り、出た文を種類ごとに数える。種を決めた乱数なので、同じ種なら同じ行になる。
//
//   node --experimental-strip-types --no-warnings messages.mjs make <出力.tsv> [--seed 1] [--each 180]   サンプルの行を壊す
//   core/target/fasttest/examples/row_table <出力.tsv> <答え.tsv> --secs 20
//   node --experimental-strip-types --no-warnings messages.mjs count <出力.tsv> <答え.tsv> [--all]        文の種類ごとの数と、例を 2 行ずつ
//
// 壊し方（--each 行ずつ）: かっこを 1 つ落とす・使っている行を 1 つ消す・関数の名前を打ち間違える・添字を外す・途中で切る・
// 空の枠（MathLive の \placeholder{}）・右辺がまだ無い。画面の変換が断った行は、その文が「読めない」の行になる
import { readFileSync, writeFileSync } from 'node:fs'

const [mode, first, second, ...rest] = process.argv.slice(2)
const argv = process.argv.slice(2)
const opt = (n, d) => (argv.includes(n) ? Number(argv[argv.indexOf(n) + 1]) : d)

async function make() {
  const { SAMPLE_GROUPS } = await import('../../../web/src/lib/samples.ts')
  const { latexToSetText, setRegions } = await import('../../../web/src/lib/latex.ts')
  let state = opt('--seed', 1) >>> 0
  const random = () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = Math.imul(state ^ (state >>> 15), state | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const pick = (l) => l[Math.floor(random() * l.length)]
  const tokens = (s) => s.match(/\\[A-Za-z]+\s?|\\.|\s+|./gsu) ?? []
  /** 条件に合う字の 1 つを書き換える。無ければ null */
  const change = (s, ok, by) => {
    const t = tokens(s)
    const at = t.map((x, k) => (ok(x, k, t) ? k : -1)).filter((k) => k >= 0)
    if (!at.length) return null
    const k = pick(at)
    t[k] = by(t[k])
    return t.join('')
  }
  const groupEnd = (t, k) => {
    let d = 0
    for (let i = k; i < t.length; i++) {
      if (t[i] === '{') d++
      if (t[i] === '}' && --d === 0) return i
    }
    return -1
  }
  /** \frac・\sqrt・^・_ などの { } の中身を空にする */
  const empty = (s) => {
    const t = tokens(s)
    const at = t.map((x, k) => (x === '{' && k > 0 && /^(\\(?:d|t)?frac|\\sqrt|\^|_|\})\s?$/.test(t[k - 1]) ? k : -1)).filter((k) => k >= 0)
    if (!at.length) return null
    const k = pick(at)
    const e = groupEnd(t, k)
    return e < 0 ? null : [...t.slice(0, k + 1), '\\placeholder{}', ...t.slice(e)].join('')
  }
  /** 途中で切る。開いた { } と \left … は、MathLive と同じく釣り合わせる */
  const cut = (s) => {
    const t = tokens(s)
    if (t.length < 4) return null
    const head = t.slice(0, 2 + Math.floor(random() * (t.length - 3)))
    const open = []
    for (const x of head) {
      if (x === '{') open.push('}')
      else if (x === '}' ) open.pop()
      else if (/^\\begin/.test(x)) return null
    }
    // \left( の右は、MathLive が \right. か、打っていない括弧で閉じる
    const lefts = head.filter((x) => /^\\left\s?$/.test(x)).length - head.filter((x) => /^\\right\s?$/.test(x)).length
    if (/^(\\left\s?|\\right\s?|\\operatorname\s?|\\mathbb\s?|\\mathcal\s?|\\mathrm\s?|\\text\s?)$/.test(head.at(-1))) return null
    return head.join('') + open.reverse().join('') + '\\right)'.repeat(Math.max(0, lefts))
  }
  const WAYS = {
    括弧: (s) => {
      const plain = s.replace(/\\left\s*(?=[([])|\\right\s*(?=[)\]])/g, '')
      return change(plain, (x) => /^[()[\]]$/.test(x), () => ' ')
    },
    名前: (s) => change(s, (x) => /^\\(sin|cos|tan|exp|ln|log|sinh|cosh|arctan|det|max|min|gcd|deg|dim|ker)\s?$/.test(x), (x) => {
      const n = x.trim().slice(1)
      return `\\operatorname{${pick([n.slice(0, -1) + n.at(-1) + n.at(-1), n[0] + n.slice(2), n.slice(0, -2) + n.at(-1) + n.at(-2)])}}`
    }) ?? (/\\operatorname\{\w{3,}\}/.test(s) ? s.replace(/(\\operatorname\{\w+?)(\w)\}/, '$1$2$2}') : null),
    添字: (s) => {
      const t = tokens(s)
      const at = t.map((x, k) => (x === '_' && k > 0 && /^[A-Za-z}]$/.test(t[k - 1]) ? k : -1)).filter((k) => k >= 0)
      if (!at.length) return null
      const k = pick(at)
      const e = t[k + 1] === '{' ? groupEnd(t, k + 1) : k + 1
      return [...t.slice(0, k), ...t.slice(e + 1)].join('')
    },
    途中: cut,
    空枠: empty,
    右辺なし: (s) => {
      const t = tokens(s)
      const at = t.findIndex((x) => /^(=|<|>|\\le|\\ge|\\in)\s?$/.test(x))
      return at > 0 ? t.slice(0, at + 1).join('') : null
    },
  }
  const text = (latex) => {
    try {
      return { text: latexToSetText(latex).replace(/[\t\n]+/g, ' ') }
    } catch (e) {
      return { error: String(e.message).replace(/[\t\n]+/g, ' ') }
    }
  }
  const all = SAMPLE_GROUPS.flatMap((g) => g.samples.map((s) => ({ where: `${g.title}/${s.label}`, s })))
  const out = []
  const each = opt('--each', 180)
  for (const way of [...Object.keys(WAYS), '行なし']) {
    let made = 0
    for (let tries = 0; made < each && tries < each * 60; tries++) {
      const { s } = pick(all)
      const k = Math.floor(random() * s.items.length)
      const row = s.items[k]
      if (row.param !== undefined || row.options?.boolean) continue
      let others = s.items.filter((_, i) => i !== k)
      let latex = row.latex
      if (way === '行なし') {
        // 使っている名前を決めた行を 1 つ消す
        const used = others.filter((o) => {
          const name = /^\s*(\\?[A-Za-z]+(?:_\{?\w+\}?)?)\s*(?:=|\\left\s*\(|\()/.exec(o.latex)?.[1]
          return name && name !== 'x' && name !== 'y' && name !== 'z' && latex.includes(name) && !/^\\(left|frac|int|sum)/.test(name)
        })
        if (!used.length) continue
        const gone = pick(used)
        others = others.filter((o) => o !== gone)
      } else {
        latex = WAYS[way](row.latex)
        if (latex === null || latex === row.latex || !latex.trim()) continue
      }
      setRegions(s.regions ?? {})
      const above = []
      for (const o of others) {
        const t = text(o.latex)
        if (t.error !== undefined || t.text.includes(' ; ')) continue
        const v = o.param !== undefined ? /^\s*(\{?[\p{L}\d_]+\}?)\s*=\s*(-?[\d.]+)\s*$/u.exec(t.text) : null
        above.push(v ? `$${v[1].replace(/[_{} ]/g, '')}=${v[2]}` : t.text)
      }
      const own = text(latex)
      if (own.text === '' || own.text?.includes(' ; ')) continue
      made++
      const key = `${way}·${latex.replace(/[\t\n]+/g, ' ')} ⟵ ${others.map((o) => o.latex).join(' ;; ').replace(/[\t\n]+/g, ' ')}`
      out.push(own.error !== undefined ? `${key}\t読めない\t${own.error}` : `${key}\tline all view=10\t${[...above, own.text].join(' ; ')}`)
    }
  }
  writeFileSync(first, [...new Set(out)].join('\n') + '\n')
  console.log(`${out.length} 行`)
}

/** 文の中の名前・数を消した形（同じ種類の文をまとめる） */
const shape = (s) => s.replace(/（\d+文字目）/g, '').replace(/'[^']*'/g, "'…'").replace(/"[^"]*"/g, '"…"').replace(/-?\d+(\.\d+)?/g, '#').replace(/(?<![\\A-Za-z@])[A-Za-z]\w?(?:_\w+)?(?![A-Za-z])/g, 'a').slice(0, 90)

/** 画面に出してはいけない内部の書き方 */
export const INSIDE = /@\w+|[⦃⦄∣␞⟦⟧ǀ]|\{\w+\}|_\(|\bvec_|\bhat_|\bbar_|\btilde_|#\w/u

async function count() {
  const { rowTrouble } = await import('../../../web/src/lib/rowTrouble.ts')
  const groups = new Map()
  const ends = {}
  for (const l of readFileSync(second, 'utf8').split('\n').filter(Boolean)) {
    const [key, end, kind] = l.split('\t')
    const way = key.slice(0, key.indexOf('·'))
    ends[way] ??= {}
    const say = end === '答えた' ? (/^成り立(つ|たない)/.exec(kind)?.[0] ?? '図など') : end
    ends[way][say] = (ends[way][say] ?? 0) + 1
    if (end === '答えた' && !argv.includes('--all')) continue
    // 誤りは、画面と同じ文にしてから数える（--raw なら、計算エンジンと latex.ts のまま）
    const shown = end === '誤り' && !argv.includes('--raw') ? rowTrouble(kind, key.slice(key.indexOf('·') + 1, key.indexOf(' ⟵ '))) : { text: kind, quiet: false }
    const s = `${end}${shown.quiet ? '（途中）' : ''}: ${shape(shown.text)}`
    if (!groups.has(s)) groups.set(s, [])
    groups.get(s).push({ key, kind: shown.text, raw: kind })
  }
  console.table(ends)
  for (const [s, rows] of [...groups].sort((a, b) => b[1].length - a[1].length)) {
    console.log(`\n${rows.length}  ${s}`)
    for (const r of rows.slice(0, opt('--show', 2))) console.log(`     ${INSIDE.test(r.kind) ? '【内部】' : ''}${r.key.slice(0, 230)}\n       → ${r.kind.slice(0, 260)}${r.raw === r.kind ? '' : `\n       （もとの文: ${r.raw.slice(0, 160)}）`}`)
  }
}

if (mode === 'make') await make()
else if (mode === 'count') await count()
else if (mode) throw Error('使い方: messages.mjs make <出力.tsv> | count <出力.tsv> <答え.tsv>')
