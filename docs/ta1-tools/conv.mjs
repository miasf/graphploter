import fs from 'fs';
const m = await import(new URL('../../web/src/lib/latex.ts', import.meta.url).href);
const L = fs.readFileSync(process.argv[2], 'utf8').split('\n').filter((l) => l.trim() && !l.startsWith('%%'));
for (const l of L) {
  console.log(l.split(' ;; ').map((r) => {
    if (r.startsWith('$')) return r;
    try { return m.latexToText(r); } catch (e) { return 'ERR ' + e.message; }
  }).join(' ; '));
}
