// npm test: src/lib の *.test.ts を名前の順に 1 つずつ流す（1 つでも落ちたら止める）。
// テストを足すときは、ファイルを置くだけでよい（package.json の一覧に足さない。並べて作業するとき一覧の行がぶつかるため）
import { readdirSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'

const lib = join(dirname(fileURLToPath(import.meta.url)), '..', 'src', 'lib')
const files = readdirSync(lib).filter((f) => f.endsWith('.test.ts')).sort()
for (const f of files) {
  const r = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', join(lib, f)], { stdio: 'inherit' })
  if (r.status !== 0) {
    console.error(`\n${f} が落ちた（終了コード ${r.status}）`)
    process.exit(r.status ?? 1)
  }
}
console.log(`\n${files.length} 個のテストのファイルが全部通った`)
