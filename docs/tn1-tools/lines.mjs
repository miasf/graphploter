// LaTeX の行（ ;; 区切り。$a=2 はスライダー）を、計算エンジンの文（ ; 区切り）に
import fs from 'fs'
const m = await import('../../web/src/lib/latex.ts')
const out = []
for (const l of fs.readFileSync(process.argv[2], 'utf8').split('\n')) {
  if (!l.trim()) continue
  try {
    out.push(l.split(';;').map((r) => (r.trim().startsWith('$') ? r.trim() : m.latexToText(r.trim()).trim())).join(' ; '))
  } catch (e) {
    console.log('変換できない: ' + l + ' : ' + e.message)
  }
}
fs.writeFileSync(process.argv[3], out.join('\n') + '\n')
