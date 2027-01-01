// 図の点検（core/examples/figure_check.rs）の行を、決まりから作る: 陽関数・陰関数・不等式・条件つきの曲線・連立・媒介変数表示。
//
//   node core/scripts/figures/random.mjs <出力.tsv> [種] [行の数] [--solid]
//
// 同じ種なら同じ行。--solid は 3D の行
import { writeFileSync } from 'node:fs'

const args = process.argv.slice(2)
const solid = args.includes('--solid')
const [out, seed = '1', count = '400'] = args.filter((a) => !a.startsWith('--'))
let state = Number(seed) * 7919 + 13
const next = () => {
  state = (state + 0x6d2b79f5) | 0
  let t = Math.imul(state ^ (state >>> 15), 1 | state)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const pick = (list) => list[Math.floor(next() * list.length)]
const number = () => pick(['1', '2', '3', '0.5', '1.5', '4', '0.3', '2.7'])

/** 深さ d の式。vars は使う文字 */
const expr = (d, vars) => {
  if (d <= 0) return next() < 0.75 ? pick(vars) : number()
  const e = () => expr(d - 1, vars)
  return pick([
    () => `(${e()}+${e()})`,
    () => `(${e()}-${e()})`,
    () => `(${e()})(${e()})`,
    () => `((${e()})/(${e()}))`,
    () => `(${e()})^(2)`,
    () => `(${e()})^(3)`,
    () => `(${number()}(${e()})-${number()})`,
    () => `sqrt(${e()})`,
    () => `abs(${e()})`,
    () => `sin (${e()})`,
    () => `cos (${e()})`,
    () => `e^(${e()})`,
    () => `ln (${e()})`,
    () => `max (${e()},${e()})`,
    () => `min (${e()},${e()})`,
    () => `floor(${e()})`,
    () => `tan (${e()})`,
    () => `arctan (${e()})`,
  ])()
}
const uses = (t, v) => new RegExp(`(?<![a-z])${v}(?![a-z])`).test(t.replaceAll('max', '').replaceAll('exp', ''))
/** どの文字も使う式 */
const full = (d, vars) => {
  for (let k = 0; k < 200; k++) {
    const t = expr(d, vars)
    if (vars.every((v) => uses(t, v))) return t
  }
  return vars.join('+')
}
const piece = () => `@cases(${full(1, ['x'])}, x<${number()}; ${full(1, ['x'])})`
const flat = [
  () => `y=${full(2, ['x'])}`,
  () => `y=${full(3, ['x'])}`,
  () => `y=${piece()}`,
  () => `x=${full(2, ['y'])}`,
  () => `${full(2, ['x', 'y'])}=${number()}`,
  () => `${full(2, ['x', 'y'])}=${full(1, ['x', 'y'])}`,
  () => `${full(3, ['x', 'y'])}=0`,
  () => `${full(2, ['x', 'y'])}${pick(['<', '<=', '>', '>='])}${number()}`,
  () => `y${pick(['<', '<=', '>', '>='])}${full(2, ['x'])}`,
  () => `y=${full(2, ['x'])},x${pick(['<', '>='])}${number()}`,
  () => `x^(2)+y^(2)=9,${full(1, ['x', 'y'])}${pick(['<', '>='])}${number()}`,
  () => `y=${full(1, ['x'])},y=${full(1, ['x'])}`,
  () => `x^(2)+y^(2)=${number()},${full(1, ['x', 'y'])}=${number()}`,
  () => `(${full(2, ['t'])},${full(1, ['t'])})`,
]
const space = [
  () => `z=${full(2, ['x', 'y'])}`,
  () => `z=${full(3, ['x', 'y'])}`,
  () => `${full(2, ['x', 'y', 'z'])}=${number()}`,
  () => `${full(3, ['x', 'y', 'z'])}=0`,
  () => `x^(2)+y^(2)+z^(2)=9,${full(1, ['x', 'y'])}${pick(['<', '>='])}${number()}`,
  () => `x^(2)+y^(2)+z^(2)=9,${full(1, ['x', 'z'])}=${number()}`,
  () => `${full(2, ['x', 'y', 'z'])}${pick(['<', '<=', '>', '>='])}${number()}`,
]
const rows = Array.from({ length: Number(count) }, (_, k) => {
  const row = pick(solid ? space : flat)()
  return [`${seed}-${k + 1} ${row}`, 3, solid ? 0 : 1, '-5,5,-5,5,-5,5', '', '', row].join('\t')
})
writeFileSync(out, rows.join('\n') + '\n')
