// 図の点検（core/examples/figure_check.rs）の行の表を作る: サンプルの全部の行（web/scripts/sample-rows.mjs --all）と、答えの表の行。
//
//   node --experimental-strip-types --no-warnings core/scripts/figures/rows.mjs <出力.tsv>
//
// 欄は row_digest と同じ。答えの表の行は、2D と 3D の両方で出す（名前の終わりに 2D・3D）。図にならない行（真偽の文など）は、点検の側が読んで飛ばす
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..')
const out = resolve(process.argv[2] ?? 'figures.tsv')
const at = mkdtempSync(join(tmpdir(), 'figures-'))
const node = (script, ...args) => {
  const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', join(root, script), ...args], { stdio: ['ignore', 'ignore', 'inherit'] })
  if (r.status !== 0) throw Error(`${script} が失敗`)
}
node('web/scripts/sample-rows.mjs', join(at, 'samples.tsv'), '--all')
node('core/scripts/rows/tables.mjs', join(at, 'tables.tsv'))
const read = (name) => readFileSync(join(at, name), 'utf8').split('\n').filter(Boolean)
const lines = read('samples.tsv')
const seen = new Set()
for (const l of read('tables.tsv')) {
  const [key, how, text] = l.split('\t')
  if (how.includes('読めない') || seen.has(text)) continue
  seen.add(text)
  const half = Number(/view=(\d+)/.exec(how)?.[1] ?? 10)
  const rows = text.split(' ; ')
  const params = rows.filter((r) => r.startsWith('$')).map((r) => r.slice(1))
  const defs = rows.filter((r) => !r.startsWith('$'))
  const view = [-half, half, -half, half, -half, half].join(',')
  for (const flat of [1, 0]) lines.push([`${key.split('|')[0]}:${seen.size} ${flat ? '2D' : '3D'}`, 3, flat, view, params.join('␞'), defs.join('␞'), defs.at(-1)].join('\t'))
}
writeFileSync(out, lines.join('\n') + '\n')
console.log(`行 ${lines.length}`)
