// replay.mjs --prof が残した .cpuprofile を、関数ごとの時間の表にする（docs/perf/frames.md）。
//
//   node tools/frame-check/profile.mjs <置き場か .cpuprofile> [--top 40] [--in 関数の名前の一部]
//
// 欄: 自分だけの時間・呼んだ先も含む時間（同じ関数が重なって呼ばれた分は 1 回だけ数える）・名前。割合は、計算エンジンの中にいた時間に対するもの。
// --in: その関数の中にいた時間だけを数える
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join } from 'node:path'

const args = process.argv.slice(2)
const opt = (name, def) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : def
}
const at = args[0]
const inside = opt('--in', null)
const files = statSync(at).isDirectory() ? readdirSync(at).filter((f) => f.endsWith('.cpuprofile')).map((f) => join(at, f)) : [at]
const own = new Map()
const all = new Map()
let total = 0
const add = (m, k, v) => m.set(k, (m.get(k) ?? 0) + v)
const short = (f) => (f.functionName || '(名前なし)').replace(/::h[0-9a-f]{16}$/, '')
for (const file of files) {
  const { nodes, samples, timeDeltas } = JSON.parse(readFileSync(file, 'utf8'))
  const byId = new Map(nodes.map((n) => [n.id, n]))
  const parent = new Map()
  for (const n of nodes) for (const c of n.children ?? []) parent.set(c, n.id)
  const time = new Map()
  samples.forEach((id, i) => add(time, id, timeDeltas[i] / 1000))
  for (const [id, ms] of time) {
    const seen = new Set()
    let wasm = false
    for (let k = id; k !== undefined; k = parent.get(k)) {
      const f = byId.get(k).callFrame
      if (f.url.startsWith('wasm')) wasm = true
      seen.add(short(f))
    }
    if (!wasm || (inside && ![...seen].some((n) => n.includes(inside)))) continue
    total += ms
    add(own, short(byId.get(id).callFrame), ms)
    for (const n of seen) add(all, n, ms)
  }
}
const top = Number(opt('--top', '40'))
const line = ([n, ms]) => `${ms.toFixed(1).padStart(9)} ${((ms * 100) / total).toFixed(1).padStart(5)}%  ${n.slice(0, 170)}`
console.log(`計算エンジンの中 ${total.toFixed(0)} ms（${files.length} 個の記録）\n\n自分だけ`)
console.log([...own].sort((a, b) => b[1] - a[1]).slice(0, top).map(line).join('\n'))
console.log('\n呼んだ先も含む')
console.log([...all].sort((a, b) => b[1] - a[1]).slice(0, top).map(line).join('\n'))
