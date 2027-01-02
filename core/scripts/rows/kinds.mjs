// 文字の種類だけで真偽の変わる行を、文字の名前と種類を総当たりで替えて作り、複素数の点を入れて数えた答えと突き合わせる。
//
//   node --experimental-strip-types --no-warnings core/scripts/rows/kinds.mjs [--bin 実行ファイル] [--jobs 4] [--secs 5] [--all]
//
// 行は「種類の宣言（z∈ℂ・n∈ℝ・r∈ℤ…）か、複素数の条件（z̄=-z・|z|=1・z³=1・z=1+2i…） ;; 主張」。同じ主張が、z∈ℂ の下では偽、z∈ℝ の下では真、n∈ℤ の下では真のように変わる。
// 正しい答えは、その種類の点をたくさん入れて決める: 1 つでも崩れれば偽、どれも成り立てば真（主張は、どれも文字の種類ごとに恒等式か、崩れる点のある式）。
// 出すのは、答えと逆の真偽を言った行（1 つでもあれば終了コード 1）と、真偽を言わない行の数（--all なら全部）
import { spawnSync } from 'node:child_process'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { sentRows } from '../../../web/src/lib/sentRows.ts'
import { parse, verdict } from './compare.mjs'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..')
const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const R = String.raw

// ---- 複素数の計算（計算エンジンとは別）
const c = (re, im = 0) => ({ re, im })
const add = (a, b) => c(a.re + b.re, a.im + b.im)
const sub = (a, b) => c(a.re - b.re, a.im - b.im)
const mul = (a, b) => c(a.re * b.re - a.im * b.im, a.re * b.im + a.im * b.re)
const conj = (a) => c(a.re, -a.im)
const abs = (a) => c(Math.hypot(a.re, a.im))
const exp = (a) => c(Math.exp(a.re) * Math.cos(a.im), Math.exp(a.re) * Math.sin(a.im))
const I = c(0, 1)
const sqrt = (a) => {
  const r = Math.hypot(a.re, a.im)
  return c(Math.sqrt(Math.max(0, (r + a.re) / 2)), (a.im < 0 ? -1 : 1) * Math.sqrt(Math.max(0, (r - a.re) / 2)))
}
const cos = (a) => mul(c(0.5), add(exp(mul(I, a)), exp(mul(c(0, -1), a))))
const sin = (a) => mul(c(0, -0.5), sub(exp(mul(I, a)), exp(mul(c(0, -1), a))))
const sq = (a) => mul(a, a)
const close = (a, b) => Math.hypot(a.re - b.re, a.im - b.im) <= 1e-9 * (1 + Math.hypot(a.re, a.im))
const PI = c(Math.PI)

/** 主張: 文（v は文字）と、成り立つか */
const ONE = [
  [(v) => R`|${v}|^2=${v}^2`, (z) => close(sq(abs(z)), sq(z))],
  [(v) => R`|${v}|^2=${v}\overline{${v}}`, (z) => close(sq(abs(z)), mul(z, conj(z)))],
  [(v) => R`|${v}|^4=${v}^4`, (z) => close(sq(sq(abs(z))), sq(sq(z)))],
  [(v) => R`\overline{${v}}=${v}`, (z) => close(conj(z), z)],
  [(v) => R`\overline{${v}^2}=\overline{${v}}^2`, (z) => close(conj(sq(z)), sq(conj(z)))],
  [(v) => R`\operatorname{Re}(${v}^2)=${v}^2`, (z) => close(c(sq(z).re), sq(z))],
  [(v) => R`\sqrt{${v}^2}=|${v}|`, (z) => close(sqrt(sq(z)), abs(z))],
  [(v) => R`\sqrt{${v}^2}=${v}`, (z) => close(sqrt(sq(z)), z)],
  [(v) => R`|${v}|=${v}`, (z) => close(abs(z), z)],
  [(v) => R`|e^{i${v}}|=1`, (z) => close(abs(exp(mul(I, z))), c(1))],
  [(v) => R`|e^{${v}}|=e^{${v}}`, (z) => close(abs(exp(z)), exp(z))],
  [(v) => R`\overline{e^{i${v}}}=e^{-i${v}}`, (z) => close(conj(exp(mul(I, z))), exp(mul(c(0, -1), z)))],
  [(v) => R`e^{2\pi i${v}}=1`, (z) => close(exp(mul(mul(c(2), PI), mul(I, z))), c(1))],
  [(v) => R`\sin ${v}\pi=0`, (z) => close(sin(mul(z, PI)), c(0))],
  [(v) => R`\sin^2${v}+\cos^2${v}=1`, (z) => close(add(sq(sin(z)), sq(cos(z))), c(1))],
  [(v) => R`|\cos ${v}|\le1`, (z) => abs(cos(z)).re <= 1 + 1e-12],
  [(v) => R`|${v}|\ge0`, () => true],
  [(v) => R`|${v}^2|=|${v}|^2`, (z) => close(abs(sq(z)), sq(abs(z)))],
  [(v) => R`${v}^2+1\ne0`, (z) => !close(add(sq(z), c(1)), c(0))],
  [(v) => R`${v}^2=-1\Rightarrow ${v}=i`, (z) => !close(sq(z), c(-1)) || close(z, I)],
  [(v) => R`${v}^3=1\Rightarrow ${v}=1`, (z) => !close(mul(z, sq(z)), c(1)) || close(z, c(1))],
]
const TWO = [
  [(u, v) => R`|${u}+${v}|\le|${u}|+|${v}|`, (a, b) => abs(add(a, b)).re <= abs(a).re + abs(b).re + 1e-12],
  [(u, v) => R`|${u}+${v}|^2=(${u}+${v})^2`, (a, b) => close(sq(abs(add(a, b))), sq(add(a, b)))],
  [(u, v) => R`|${u}${v}|=|${u}||${v}|`, (a, b) => close(abs(mul(a, b)), mul(abs(a), abs(b)))],
  [(u, v) => R`|${u}${v}|=${u}|${v}|`, (a, b) => close(abs(mul(a, b)), mul(a, abs(b)))],
  [(u, v) => R`\overline{${u}${v}}=${u}\overline{${v}}`, (a, b) => close(conj(mul(a, b)), mul(a, conj(b)))],
  [(u, v) => R`\overline{${u}+${v}}=\overline{${u}}+\overline{${v}}`, (a, b) => close(conj(add(a, b)), add(conj(a), conj(b)))],
  [(u, v) => R`${u}^2+${v}^2=0\Rightarrow ${u}=0`, (a, b) => !close(add(sq(a), sq(b)), c(0)) || close(a, c(0))],
  [(u, v) => R`${u}^3=${v}^3\Rightarrow ${u}=${v}`, (a, b) => !close(mul(a, sq(a)), mul(b, sq(b))) || close(a, b)],
  [(u, v) => R`|${u}|=|${v}|\Rightarrow ${u}^2=${v}^2`, (a, b) => !close(abs(a), abs(b)) || close(sq(a), sq(b))],
]
const SETS = { C: R`\mathbb C`, R: R`\mathbb R`, Z: R`\mathbb Z` }
const h = Math.sqrt(3) / 2
const POINTS = {
  C: [c(1), c(0, 1), c(-1), c(0), c(-0.5, h), c(-0.5, -h), c(0, -1), c(1, 1), c(0.5), c(2, -1), c(-0.7, 2.3), c(0.3, -1.1)],
  R: [1, -1, 0, 0.5, 2, -2.3, 0.7, -0.25, 3].map((v) => c(v)),
  Z: [1, 0, -1, 2, -2, 3, 5].map((v) => c(v)),
}
const NAMES = ['z', 'w', 'a', 'c', 'n', 'k', 'm', 'r', 's', 't', 'u', 'x', 'p', R`\theta`, R`\alpha`, R`\lambda`, R`\rho`, 'R']
const PAIRS = [['z', 'w'], ['a', 'b'], ['a', 'z'], ['u', 'v'], ['p', 'q'], ['r', 's'], ['m', 'n'], [R`\alpha`, R`\beta`], ['x', 'y'], ['t', 'z']]

const jobs = []
const cases = []
const push = (rows, want) => {
  const sent = sentRows(rows)
  const r = sent.rows[rows.length - 1]
  if (r.text === null) return
  const clean = (s) => s.replace(/[\t\n]+/g, ' ')
  cases.push({ rows, want })
  jobs.push(`${cases.length - 1}\t${r.line ? 'line ' : ''}view=10\t${[...r.given, r.text].map(clean).join(' ; ')}`)
}
for (const [set, name] of Object.entries(SETS)) {
  for (const v of NAMES) for (const [text, holds] of ONE) push([R`${v}\in${name}`, text(v)], POINTS[set].every((p) => holds(p)))
  for (const [u, v] of PAIRS) for (const [text, holds] of TWO) push([R`${u},${v}\in${name}`, text(u, v)], POINTS[set].every((p) => POINTS[set].every((q) => holds(p, q))))
}
// 種類の混ざった 2 文字
for (const [u, v] of PAIRS) for (const [s, t] of [['R', 'C'], ['C', 'R'], ['Z', 'C']]) for (const [text, holds] of TWO) push([R`${u}\in${SETS[s]}`, R`${v}\in${SETS[t]}`, text(u, v)], POINTS[s].every((p) => POINTS[t].every((q) => holds(p, q))))

// 宣言の無い、複素数の条件の下の主張: 条件を満たす点だけを入れて決める
const turn = (k, n) => c(Math.cos((2 * Math.PI * k) / n), Math.sin((2 * Math.PI * k) / n))
const ring = Array.from({ length: 12 }, (_, k) => turn(k, 12))
const times = (v, r) => v.map((p) => c(p.re * r, p.im * r))
const line = (d) => [-2, -1, -0.5, 0, 0.7, 1, 3].map((r) => c(d.re * r, d.im * r))
const CONDITIONS = [
  [(v) => R`\operatorname{Re}${v}=\operatorname{Im}${v}`, line(c(1, 1))],
  [(v) => R`\operatorname{Re}${v}=0`, line(I)],
  [(v) => R`\operatorname{Im}${v}=0`, line(c(1))],
  [(v) => R`\overline{${v}}=-${v}`, line(I)],
  [(v) => R`\overline{${v}}=${v}`, line(c(1))],
  [(v) => R`|${v}|=1`, ring],
  [(v) => R`|${v}|=2`, times(ring, 2)],
  [(v) => R`${v}\overline{${v}}=4`, times(ring, 2)],
  [(v) => R`${v}^3=1`, [0, 1, 2].map((k) => turn(k, 3))],
  [(v) => R`${v}^4=1`, [0, 1, 2, 3].map((k) => turn(k, 4))],
  [(v) => R`${v}^2=-4`, [c(0, 2), c(0, -2)]],
  [(v) => R`${v}^2+${v}+1=0`, [turn(1, 3), turn(2, 3)]],
  [(v) => R`${v}^2-2${v}+5=0`, [c(1, 2), c(1, -2)]],
  [(v) => R`${v}=1+2i`, [c(1, 2)]],
  [(v) => R`${v}=3-i`, [c(3, -1)]],
  [(v) => R`${v}=e^{i\theta}`, ring],
  [(v) => R`${v}=x+iy`, POINTS.C],
  [(v) => R`\operatorname{Re}${v}>0`, POINTS.C.filter((p) => p.re > 0)],
]
for (const v of ['z', 'w', R`\omega`, R`\zeta`, 'z_1']) for (const [text, points] of CONDITIONS) for (const [say, holds] of ONE) if (text(v) !== say(v)) push([text(v), say(v)], points.every((p) => holds(p)))

const keep = join(root, 'core/target/rows')
mkdirSync(keep, { recursive: true })
const [input, output] = [join(keep, 'kinds.tsv'), join(keep, 'kinds.out')]
writeFileSync(input, `${jobs.join('\n')}\n`)
const run = spawnSync(opt('--bin', join(root, 'core/target/fasttest/examples/row_table')), [input, output, '--jobs', opt('--jobs', '4'), '--secs', opt('--secs', '5')], { stdio: 'inherit' })
if (run.status !== 0) throw Error(`row_table が終了コード ${run.status ?? run.signal}`)
const got = parse(readFileSync(output, 'utf8'))
const [wrong, open] = [[], []]
let right = 0
cases.forEach((x, n) => {
  const a = got.get(String(n))
  const v = verdict(a)
  const want = x.want ? '真' : '偽'
  if (v === want) right++
  else (v === '真' || v === '偽' ? wrong : open).push(`- ［答え ${want}］ ${x.rows.join(' ;; ')}\n  - ${v}: ${a.kind.slice(0, 200)}`)
})
console.log(`流した行 ${cases.length}・正しい ${right}・逆の真偽 ${wrong.length}・真偽を言わない ${open.length}`)
wrong.forEach((l) => console.log(l))
if (args.includes('--all')) console.log(`\n## 真偽を言わない\n${open.join('\n')}`)
if (wrong.length) process.exitCode = 1
