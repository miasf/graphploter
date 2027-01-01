// 公開の計算エンジンの大きさを、覚えてある大きさ（sizes.json）と比べて、Actions の記録に出す（.github/workflows/deploy.yml）。
// 増えていても不合格にはしない（3 % を超えたら、注意を出すだけ）。docs/perf/wasm-size.md
//
//   node watch.mjs <simd か nosimd> <版の置き場>            比べて出す
//   node watch.mjs <simd か nosimd> <版の置き場> --save     今の大きさを sizes.json に覚える（小さくしたとき・増えた理由が分かったとき）
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { gzipSync } from 'node:zlib'

const [kind, dir, save] = process.argv.slice(2)
const file = new URL('./sizes.json', import.meta.url)
const known = JSON.parse(readFileSync(file, 'utf8'))
const bytes = readFileSync(join(dir, 'graph_core_bg.wasm'))
const now = { raw: bytes.length, gzip: gzipSync(bytes, { level: 9 }).length }

const mb = (n) => `${(n / 1e6).toFixed(2)} MB`
const rows = ['raw', 'gzip'].map((key) => {
  const was = known[kind]?.[key]
  return { key, was, now: now[key], grow: was ? now[key] / was - 1 : 0 }
})
const percent = (x) => `${x >= 0 ? '+' : ''}${(100 * x).toFixed(1)} %`
const text = [
  `### 計算エンジンの大きさ（${kind}）`,
  '',
  `| | 覚えてある大きさ（${known.date}） | 今 | 差 |`,
  '|---|---|---|---|',
  ...rows.map((r) => `| ${r.key === 'raw' ? 'そのまま' : 'gzip -9'} | ${r.was ? mb(r.was) : '無し'} | ${mb(r.now)} | ${r.was ? percent(r.grow) : ''} |`),
  '',
].join('\n')
console.log(text)
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${text}\n`)
const gzip = rows[1]
if (gzip.grow > 0.03) {
  console.log(`::warning title=計算エンジンが大きくなった（${kind}）::gzip で ${percent(gzip.grow)}（${mb(gzip.was)} → ${mb(gzip.now)}）。内訳は tools/wasm-size/top.mjs、覚え直すのは watch.mjs --save`)
}
if (save === '--save') writeFileSync(file, `${JSON.stringify({ ...known, date: new Date().toISOString().slice(0, 10), [kind]: now }, null, 2)}\n`)
