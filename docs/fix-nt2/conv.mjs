// 使い方: node conv.mjs rows.txt out.txt : 1 行に ` ;; ` で区切った LaTeX。$a=2 はそのまま
import { readFileSync, writeFileSync } from 'node:fs'
const L = await import('../../web/src/lib/latex.ts')
const M = await import('../../web/src/lib/views/lineMark.ts')
const [, , a, b, mode] = process.argv
const out = []
for (const l of readFileSync(a, 'utf8').split('\n')) {
  if (!l.trim() || l.startsWith('%')) continue
  try {
    out.push(l.split(' ;; ').map((r) => (r.startsWith('$') ? r : mode === 'old' ? L.latexToText(r) : M.rowText(r, M.withLineMark(undefined, '', r)))).join(' ; ').replace(/\n/g, ' '))
  } catch (e) {
    out.push('変換誤り ' + l + ' :: ' + e.message)
  }
}
writeFileSync(b, out.join('\n') + '\n')
