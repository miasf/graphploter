import { readFileSync, writeFileSync } from 'node:fs'
const { latexToText, latexToSetText } = await import('/home/user/graphploter/web/src/lib/latex.ts')
const [, , src, out, old] = process.argv
const f = old ? latexToText : latexToSetText
const lines = readFileSync(src, 'utf8').split('\n').filter((l) => l.trim() && !l.startsWith('#'))
const res = lines.map((l) => l.split(' ;; ').map((r) => { if (r.startsWith('$$')) return r.slice(1); try { return f(r.trim()) } catch (e) { return 'ERR ' + e.message } }).join(' ; '))
writeFileSync(out, res.join('\n') + '\n')
