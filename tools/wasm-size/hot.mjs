// 2 つの版で、関数ごとの自分の時間を比べる（docs/perf/wasm-size.md）。関数の名前の表のある版を渡す。
// 埋め込みを減らした版で「前は呼ぶ側に埋まっていて、今は 1 つの関数として時間を使っている」ものを見つける。
//
//   node hot.mjs <行.tsv> <行の数> <前の版の置き場> <後の版の置き場> [上位の数]
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const [table, count, before, after, top = '40'] = process.argv.slice(2)
const child = fileURLToPath(new URL('./run.mjs', import.meta.url))

function profile(dir) {
  const tmp = mkdtempSync(join(tmpdir(), 'wasm-hot-'))
  execFileSync(process.execPath, ['--cpu-prof', '--cpu-prof-interval', '500', '--cpu-prof-dir', tmp, child, 'time-child', table, count, dir], { maxBuffer: 1 << 26 })
  const p = JSON.parse(readFileSync(join(tmp, readdirSync(tmp)[0]), 'utf8'))
  rmSync(tmp, { recursive: true })
  const name = new Map(p.nodes.map((n) => [n.id, n.callFrame.functionName.replace(/::h[0-9a-f]{16}$/, '').replace(/\[[0-9a-f]{16}\]/g, '')]))
  const self = new Map()
  p.samples.forEach((id, k) => self.set(name.get(id), (self.get(name.get(id)) ?? 0) + p.timeDeltas[k] / 1e3))
  return self
}

const [a, b] = [profile(before), profile(after)]
const rows = [...new Set([...a.keys(), ...b.keys()])].map((n) => [n, a.get(n) ?? 0, b.get(n) ?? 0])
const show = (title, list) => console.log(`\n## ${title}\n\n| 前（ms） | 後（ms） | 関数 |\n|---|---|---|\n${list.slice(0, Number(top)).map(([n, x, y]) => `| ${x.toFixed(0)} | ${y.toFixed(0)} | \`${n.slice(0, 140).replaceAll('|', '¦')}\` |`).join('\n')}`)
show('増えた順', [...rows].sort((p, q) => q[2] - q[1] - (p[2] - p[1])))
show('後の版で重い順', [...rows].sort((p, q) => q[2] - p[2]))
