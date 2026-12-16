// 式・概念集の一括の試し（2026-12-17）。抜き出した式の一覧（JSON）を、本物の画面（?bench=1&set=catalog）に 1 つずつ貼り、
// 行ごとの誤り・足したスライダー・描いた道・三角形の数・時間と、描いた絵（JPEG）を残す。
//
//   cd web && npx vite --port 5191 --strictPort      （別の端末で）
//   node tools/catalog-check/run.cjs 一覧.json 置き場 [--url http://localhost:5191] [--from N] [--only N,N,...] [--budget 30000]
//
// 一覧.json: [{ n, file, id, title, setting, role, lines: [LaTeX…] }…]（抜き出しの道具の出力）
// 置き場/results.jsonl に 1 行 1 項目で足していく（途中で止めても、同じ置き場で再開すれば済んだ n を飛ばす）。絵は 置き場/shots/n.jpg
// 2D・3D の決め方: 設定の欄が 2D/3D/4D で始まればそれ。無ければ、z を使う・成分が 3 つ以上の組 → 3D、ほかは 2D（複素の章は 2D）
const fs = require('fs')
const path = require('path')
const { launchBrowser, rendererName } = require('../gpu-g3/browser.cjs')

const args = process.argv.slice(2)
const opt = (name, def) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : def
}
const [listPath, outDir] = args
if (!listPath || !outDir) throw new Error('使い方: run.cjs 一覧.json 置き場')
const base = opt('--url', 'http://localhost:5191')
const from = Number(opt('--from', '0'))
const only = opt('--only', null)?.split(',').map(Number)
const budget = Number(opt('--budget', '30000'))

/** 一番外の組の成分の数（(a, b, c) なら 3。組でなければ 0） */
function tupleSize(latex) {
  const s = latex.trim().replace(/^\\left\s*/, '')
  if (!s.startsWith('(')) return 0
  let depth = 0
  let commas = 0
  for (let k = 0; k < s.length; k++) {
    const c = s[k]
    if (c === '(' || c === '{' || c === '[') depth++
    else if (c === ')' || c === '}' || c === ']') {
      depth--
      if (depth === 0) return k >= s.length - 8 || /^\s*(\\right\)|\)|\\ |,)/.test(s.slice(k)) ? commas + 1 : 0
    } else if (c === ',' && depth === 1) commas++
  }
  return 0
}

const GREEK = { ε: '\\varepsilon', π: '\\pi', θ: '\\theta', φ: '\\varphi', λ: '\\lambda', μ: '\\mu', σ: '\\sigma', ω: '\\omega', α: '\\alpha', β: '\\beta', γ: '\\gamma', δ: '\\delta' }
const tex = (s) => s.replace(/[επθφλμσωαβγδ]/g, (c) => GREEK[c] + ' ').replace(/√\(?([\d.]+)\)?/g, '\\sqrt{$1}').trim()

/**
 * 設定の欄から: 表示範囲の半分（箱 ±N）、パラメータの最初の値（n=8,24,64 → n=8 の行）、媒介変数の範囲（t∈[0,2π]）。
 * w=c=… の断面（4D）は読まない
 */
function settingOf(e) {
  const st = e.setting || ''
  const box = /箱 ?±([\d.]+)/.exec(st)
  const params = []
  for (const m of st.matchAll(/(?:^|[・、\s])([a-zA-Zεπθφλμσωαβγδ])=([^・、。]+)/g)) {
    if (/^[xyzw]$/.test(m[1]) || /=/.test(m[2])) continue
    const first = m[2].split(',')[0].trim()
    if (!first || /[[\]∈]/.test(first)) continue
    params.push(`${tex(m[1])}=${tex(first)}`)
  }
  const ranges = []
  for (const m of st.matchAll(/(?<![,a-z])([tuvs])∈\[([^,\]]+),([^\]]+)\]/g)) ranges.push(`${tex(m[2])}\\le ${m[1]}\\le ${tex(m[3])}`)
  for (const m of st.matchAll(/([tuvs]),([tuvs])∈\[([^,\]]+),([^\]]+)\]/g))
    for (const v of [m[1], m[2]]) ranges.push(`${tex(m[3])}\\le ${v}\\le ${tex(m[4])}`)
  return { half: box ? Number(box[1]) : 5, params, ranges }
}

function modeOf(e) {
  const st = (e.setting || '').trim()
  const m = /^(\d)D/.exec(st)
  if (m) return { flat: m[1] === '2', dims: Math.max(3, Number(m[1])) }
  const all = e.lines.join(' ')
  const complex = /複素/.test(e.chapter + e.section + e.title)
  const usesZ = /(^|[^\\a-zA-Z])z([^a-zA-Z]|$)/.test(all.replace(/\\(zeta|mathbb\{Z\}|Z)/g, ''))
  const usesW = /(^|[^\\a-zA-Z])w([^a-zA-Z]|$)/.test(all)
  const size = Math.max(0, ...e.lines.map(tupleSize))
  if (size >= 4 || (usesW && !complex)) return { flat: false, dims: Math.max(4, size) }
  if (!complex && (usesZ || size >= 3)) return { flat: false, dims: 3 }
  return { flat: true, dims: 3 }
}

;(async () => {
  const list = JSON.parse(fs.readFileSync(listPath, 'utf8'))
  fs.mkdirSync(path.join(outDir, 'shots'), { recursive: true })
  const resultPath = path.join(outDir, 'results.jsonl')
  const done = new Set(
    fs.existsSync(resultPath)
      ? fs.readFileSync(resultPath, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l).n)
      : [],
  )
  const todo = list.filter((e) => e.n >= from && !done.has(e.n) && (!only || only.includes(e.n)))
  console.log(`${todo.length} 項目（済み ${done.size}）`)
  const browser = await launchBrowser()
  let page = null
  let pageErrors = []
  const open = async () => {
    if (page) await page.close().catch(() => {})
    page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
    page.on('pageerror', (e) => pageErrors.push('pageerror: ' + e.message.slice(0, 300)))
    page.on('console', (m) => {
      if (m.type() === 'error') pageErrors.push(m.text().slice(0, 300))
    })
    await page.goto(`${base}/?bench=1&set=catalog`)
    await page.waitForFunction(() => !!globalThis.__catalog, null, { timeout: 120_000 })
  }
  await open()
  console.log('GPU:', await page.evaluate(rendererName))
  const t0 = Date.now()
  for (const [k, e] of todo.entries()) {
    const set = settingOf(e)
    const mode = { ...modeOf(e), half: set.half }
    // パラメータの行を先に、媒介変数の範囲は組の行の後ろの括弧に（AB3 の書き方）
    const lines = [
      ...set.params,
      ...e.lines.map((l) => (set.ranges.length && tupleSize(l) >= 2 ? `${l}\\ (${set.ranges.join(',')})` : l)),
    ]
    pageErrors = []
    const start = Date.now()
    let out
    try {
      const r = await Promise.race([
        page.evaluate(({ lines, mode, budget }) => globalThis.__catalog.load(lines, { ...mode, budget }), { lines, mode, budget }),
        new Promise((_, rej) => setTimeout(() => rej(new Error('timeout')), budget + 60_000)),
      ])
      const rows = await page.evaluate(() => globalThis.__catalog.report())
      const state = await page.evaluate(() => globalThis.__catalog.state())
      // 描く所（いちばん大きい canvas）の絵
      const box = await page.evaluate(() => {
        let best = null
        for (const c of document.querySelectorAll('canvas')) {
          const r = c.getBoundingClientRect()
          if (!best || r.width * r.height > best.width * best.height) best = { x: r.x, y: r.y, width: r.width, height: r.height }
        }
        return best
      })
      if (box && box.width > 10) await page.screenshot({ path: path.join(outDir, 'shots', `${e.n}.jpg`), type: 'jpeg', quality: 55, clip: box })
      out = { n: e.n, mode, input: lines, state, settled: r.settled, added: r.added, rows, ms: Date.now() - start, console: pageErrors.slice(0, 5) }
    } catch (err) {
      out = { n: e.n, mode, crash: String(err.message || err).slice(0, 300), ms: Date.now() - start, console: pageErrors.slice(0, 5) }
      await open().catch((e2) => console.error('開き直せない', e2))
    }
    fs.appendFileSync(resultPath, JSON.stringify(out) + '\n')
    if (k % 10 === 0 || out.crash) {
      const errs = out.rows ? out.rows.filter((x) => x.error).length : '-'
      console.log(`${((Date.now() - t0) / 1000).toFixed(0)}s ${k + 1}/${todo.length} n=${e.n} ${e.file}:${e.id} ${out.ms}ms err=${errs}${out.crash ? ' CRASH ' + out.crash : ''}`)
    }
  }
  await browser.close()
  console.log(`終わり: ${((Date.now() - t0) / 60000).toFixed(1)} 分`)
})().catch((e) => {
  console.error(e)
  process.exit(1)
})
