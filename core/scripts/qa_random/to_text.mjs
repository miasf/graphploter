// gen.py の表の LaTeX を、画面と同じ組み立てで計算エンジンの文に直す（core/scripts/qa_logic/to_text.mjs に、次の 2 つを足したもの）。
//   node --experimental-strip-types --no-warnings to_text.mjs 表.tsv 文.txt
//
// - 別の行に書いた初期条件・連立の残りの式は、画面（web/src/lib/odeConditions.ts）と同じ割り当てで、方程式の行に付ける
// - `a_0=1` のように、値が 1 つの数に決まる添字つきの行は、画面ではスライダーになるので `$a0=1` に
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText } from '../../../web/src/lib/latex.ts'
import { givenConditions, solutionUses } from '../../../web/src/lib/odeConditions.ts'

const [, , input, out] = process.argv
const text = (latex) => latexToSetText(latex).replace(/\s+/g, ' ').trim()

/** 行の方程式の状態の名前（画面では計算エンジンが返す）。導関数の最も高い階から */
function statesOf(latex) {
  const order = new Map()
  for (const part of latex.split(',\\ ')) {
    if (!part.includes('=') || /^[A-Za-z]'*\([^)]*\)=/.test(part)) continue
    const all = [...part.matchAll(/([A-Za-z])('+)(?!\()/g)].map((m) => [m[1], m[2].length])
    for (const m of part.matchAll(/\\frac\{d([A-Za-z])\}\{d[a-z]\}/g)) all.push([m[1], 1])
    for (const [n, k] of all) order.set(n, Math.max(order.get(n) ?? 0, k))
  }
  return [...order].flatMap(([n, k]) => Array.from({ length: k }, (_, j) => n + "'".repeat(j)))
}

function assembled(all) {
  const rows = all.filter((r) => !r.startsWith('$')).map((latex, id) => {
    const states = statesOf(latex)
    return { id, latex, ...(states.length ? { states } : {}) }
  })
  if (!rows.some((r) => r.states)) return all
  const given = givenConditions(rows)
  const uses = solutionUses(rows, given)
  const last = rows.length - 1
  const attached = new Set([...given.values()].flatMap((g) => g.rows))
  if (attached.has(last)) return all
  // その行が使う解の方程式と、方程式でも条件でもない行
  const defs = rows.slice(0, last).filter((r) => !r.states && !attached.has(r.id)).map((r) => r.latex)
  const own = uses.get(last)
  const whole = rows.slice(0, last).filter((r) => r.states).map((r) => (given.has(r.id) ? `${r.latex},\\ ${given.get(r.id).latex}` : r.latex))
  return [...all.filter((r) => r.startsWith('$')), ...defs, ...(own ? [own] : whole), rows[last].latex]
}

const NUMBER = /^([A-Za-z])_\(?(\d+)\)?\s*=\s*(.+)$/
function slider(row) {
  const m = NUMBER.exec(row)
  if (!m) return row
  const v = /^[-+*/().\d\s]+$/.test(m[3]) ? Function(`return ${m[3]}`)() : NaN
  return Number.isFinite(v) ? `$${m[1]}${m[2]}=${v}` : row
}

const lines = readFileSync(input, 'utf8').split('\n').filter(Boolean)
writeFileSync(
  out,
  lines
    .map((l) => {
      try {
        const rows = assembled(l.split('\t')[2].split(';;').map((r) => r.trim())).map((r) => (r.startsWith('$') ? r : text(r)))
        return [...rows.slice(0, -1).map(slider), rows.at(-1)].join(' ; ')
      } catch (e) {
        return `変換できない: ${e.message}`.replace(/\s+/g, ' ')
      }
    })
    .join('\n') + '\n',
)
