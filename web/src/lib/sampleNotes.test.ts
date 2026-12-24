// サンプルの説明の文（文書 38 の SG5。samples/notes/）のテスト
import { convertLatexToMarkup, validateLatex } from 'mathlive/ssr'
import { SAMPLE_GROUPS, type Sample, type SampleItem } from './samples.ts'
import { NOTE_FIELDS, sampleNotes, type NoteEntry } from './samples/notes/index.ts'
import { mathPieces, sampleNote } from './noteText.ts'

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

/** 文の長さの上限（一番上の文）。行の高さは打ったままの字（LaTeX を含む）で決まるので、そのままの字数で数える */
const TOP = { lines: 3, chars: 160, shown: 130 }
/** 式の間に置く文の上限 */
const BETWEEN = { lines: 2, chars: 90, shown: 70 }

/** 数式の命令を 1 字と数えた長さ */
const shownLength = (text: string) => [...text.replace(/\\[A-Za-z]+/g, 'x').replace(/[${}\\^_\s]/g, '')].length

/** 1 つの文の誤り（無ければ空）。names はその例のスライダー・パラメータの名前 */
function faults(text: string, max: typeof TOP, names: readonly string[]): string[] {
  const out: string[] = []
  if (text.trim() !== text || text === '') out.push('空か、端に空白がある')
  if (text.split('\n').length > max.lines) out.push('行が多い')
  if (text.length > max.chars || shownLength(text) > max.shown) out.push(`長い（${text.length} 字・見える字 ${shownLength(text)}）`)
  if ((text.split('$').length - 1) % 2 !== 0) out.push('$ が閉じていない')
  if (text.split('\n').some((l) => (l.split('$').length - 1) % 2 !== 0)) out.push('数式が行をまたいでいる')
  for (const p of mathPieces(text)) {
    if (!p.math) {
      if (/\\[A-Za-z]/.test(p.text)) out.push(`$ の外に LaTeX がある: ${p.text}`)
      continue
    }
    let depth = 0
    for (const c of p.text.replace(/\\[{}]/g, '')) {
      depth += c === '{' ? 1 : c === '}' ? -1 : 0
      if (depth < 0) break
    }
    if (depth !== 0) out.push(`波括弧が閉じていない: ${p.text}`)
    if (validateLatex(p.text).length > 0 || /ML__error/.test(convertLatexToMarkup(p.text))) out.push(`組めない数式: ${p.text}`)
  }
  for (const m of text.matchAll(/スライダー ?\$([^$]+)\$/g)) if (!names.includes(m[1])) out.push(`スライダー ${m[1]} がこの例に無い`)
  if (/スライダー(?! ?\$| ?で| ?を| ?の)/.test(text)) out.push('スライダーの名前は $…$ で書く')
  if (/なんと|驚くべき|驚くほど|実に/.test(text)) out.push('大げさな言葉')
  return out
}

/** その例のパラメータの名前 */
const paramNames = (s: Sample) => s.items.flatMap((si) => (si.param ? [si.param, si.latex.split('=')[0].trim()] : []))

const samples = SAMPLE_GROUPS.flatMap((g) => g.samples)
const byLabel = new Map(samples.map((s) => [s.label, s]))
const entries = Object.values(NOTE_FIELDS).flat()

// 表の題: 全部が本当にあるサンプルの題で、2 回出ない（題を変えたら、ここで落ちる）
/** 表の題の誤り（無い題・2 回出る題） */
function labelFaults(list: readonly NoteEntry[]): string[] {
  const seen = new Set<string>()
  const out: string[] = []
  for (const [label] of list) {
    if (!byLabel.has(label)) out.push(`無い題: ${label}`)
    if (seen.has(label)) out.push(`2 回出る題: ${label}`)
    seen.add(label)
  }
  return out
}
check(labelFaults(entries), [], '表の題')
// 見張りが本当に落とすこと
const real = samples[0].label
check(labelFaults([[real, 'a']]), [], 'ある題')
check(labelFaults([[real + ' ', 'a']]).length, 1, '1 字違う題')
check(labelFaults([[real, 'a'], [real, 'b']]).length, 1, '2 回出る題')

// 文: 長さ・$・数式・スライダーの名前。式の間の文は、本当にある行の前
for (const [label, top, before] of entries) {
  const s = byLabel.get(label)!
  check(faults(top, TOP, paramNames(s)), [], label)
  for (const [k, text] of Object.entries(before ?? {})) {
    check(Number(k) >= 0 && Number(k) < s.items.length, true, `${label} の ${k} 番目の前`)
    check(faults(text, BETWEEN, paramNames(s)), [], `${label} の ${k} 番目の前`)
  }
  // 題をそのまま写した文は、説明にならない
  check(top.includes(label) || top === sampleNote(label), false, `${label} は題のくり返し`)
}

// 上に置く 2 行は、幅 390 の画面で 6 行までに折れる長さ（それより長いと、初めの式が画面の外へ出る）。
// 欄は 1 行に全角で 15 字ほど（フォルダの中の行）（2026-12-24 に Chrome で測った）。行の高さは打ったままの字で決まるので、LaTeX の字も数える
const wrapped = (text: string) =>
  text.split('\n').reduce((n, l) => n + Math.ceil([...l].reduce((w, c) => w + (c.charCodeAt(0) < 0x2000 ? 0.5 : 1), 0) / 15), 0)
for (const [label, top] of entries) check(wrapped(top.split('\n').slice(0, 2).join('\n')) <= 6, true, `${label} の上の 2 行が長い`)
check(wrapped('あ'.repeat(90)), 6, '6 行に折れる')
check(wrapped('あ'.repeat(91)), 7, '7 行に折れる')

// 文の見張り: 正しい文は通り、誤りのある文は落ちる（同じ数だけ）
const good = ['丸の図。\nスライダー $a$ を 2 にすると $x^2$ になる。', String.raw`$\frac{1}{2}$ と $\{1,2\}$`, String.raw`スライダー $\tau$ で太さが変わる`, '数式の無い文', 'スライダーで動かす']
const bad = ['丸の図。\nスライダー $b$ を 2 にする', String.raw`$\frac{1}{2$ が開いたまま`, String.raw`$\nosuchcommand$`, '$x が閉じない', '1\n2\n3\n4', 'あ'.repeat(131), String.raw`外の \frac は字`, ' 端の空白', 'なんと丸になる', '$x\ny$']
for (const t of good) check(faults(t, TOP, ['a', String.raw`\tau`]), [], t)
for (const t of bad) check(faults(t, TOP, ['a']).length > 0, true, `落ちるはず: ${t}`)

// 一番上の文の順番: Sample.note → 表 → 題から作る文
const row = (latex: string, more: Partial<SampleItem> = {}): SampleItem => ({ latex, ...more })
const plain: Sample = { label: '山 — a で高さが変わる', items: [row('a=1', { param: 'a' }), row('y=ax'), row('y=x')] }
check(sampleNotes(plain, true, plain.items).top, '山\na で高さが変わる', '題から')
check(sampleNotes({ ...plain, note: '自分の文' }, true, plain.items).top, '自分の文', 'note')
check(sampleNotes({ ...plain, note: '' }, true, plain.items).top, '', '空の note は置かない')
check(sampleNotes({ ...plain, items: [row('', { options: { note: 'メモ' } }), ...plain.items] }, true, plain.items).top, '', 'メモの行のある例は題から作らない')
if (entries.length > 0) {
  const [label, top] = entries[0]
  const s = byLabel.get(label)!
  const shown = sampleNotes(s, true, s.items)
  check([shown.top, shown.after].join('\n'), top, '表の文（はじめの 2 行が上、3 行目が式の後ろ）')
  check(shown.top.split('\n').length, 2, '上は 2 行')
  check(sampleNotes({ ...s, note: '上書き' }, true, s.items).after, '', 'note のある例には後ろの文を足さない')
  check(sampleNotes(s, false, s.items).after, '', '自分のサンプルには後ろの文を足さない')
  check(sampleNotes({ ...s, note: '上書き' }, true, s.items).top, '上書き', 'note が表より先')
  check(sampleNotes(s, false, s.items).top, sampleNote(label), '自分のサンプルは、題が同じでも表を引かない')
}

// 式の間の文: 番号（items の 0 から）の行の前に付き、一番上の文は残る。足さない行の前の文は、次に足す行の前へ移る
const withBefore = entries.filter((e) => e[2] !== undefined)
for (const [label, top, before] of withBefore) {
  const s = byLabel.get(label)!
  const all = sampleNotes(s, true, s.items)
  check([all.top, all.after].join('\n'), top, `${label} の一番上と後ろ`)
  check([...all.before].map(([si, t]) => [s.items.indexOf(si), t]), Object.entries(before!).map(([k, t]) => [Number(k), t]), `${label} の間の文`)
  // 初めの間の文の行が、もうあるパラメータで足されないとき
  const k = Number(Object.keys(before!)[0])
  const fewer = s.items.filter((_, i) => i !== k)
  const moved = sampleNotes(s, true, fewer)
  check(moved.before.has(s.items[k]), false, `${label} の足さない行`)
  if (k + 1 < s.items.length) check(moved.before.get(s.items[k + 1])?.startsWith(before![k]), true, `${label} の移した文`)
  // 行の番号で指す設定は items の番号のまま（文は items に入らない）
  check(s.items.every((si) => si.options?.note === undefined), true, `${label} の行`)
}
console.log(`サンプルの説明 ${entries.length} 個（式の間に文のある例 ${withBefore.length} 個）: ${Object.entries(NOTE_FIELDS).map(([f, l]) => `${f} ${l.length}`).join('・')}`)
