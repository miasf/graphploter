import fs from 'fs';
const m = await import(new URL('../../web/src/lib/latex.ts', import.meta.url).href);
const L = fs.readFileSync(process.argv[2], 'utf8').split('\n').filter((l) => l.trim() && !l.startsWith('%%'));
// 右辺が数だけの行は、画面ではスライダーになる（App.svelte の looksLikeParam）
const slider = (t) => {
  const p = /^\s*(?:\{(\w+)\}|([a-z]+|[A-Z]))(?:_(\d+))?\s*=([^=]*)$/.exec(t);
  if (!p || !/^(?:sqrt|pi|[\d.()+*\/^\s-])+$/.test(p[4])) return null;
  try {
    const v = Function('sqrt', 'pi', 'return ' + p[4].replaceAll('^', '**'))(Math.sqrt, Math.PI);
    return Number.isFinite(v) ? '$' + (p[1] ?? p[2]) + (p[3] ?? '') + '=' + v : null;
  } catch { return null; }
};
for (const l of L) {
  console.log(l.split(' ;; ').map((r, k, a) => {
    if (r.startsWith('$')) return r;
    try { const t = m.latexToText(r); return (k + 1 < a.length && slider(t)) || t; } catch (e) { return 'ERR ' + e.message; }
  }).join(' ; '));
}
