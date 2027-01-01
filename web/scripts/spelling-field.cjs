// 書き方だけを替えた LaTeX（src/lib/spellingWays.ts）を本物の数式欄（MathLive）に貼り付け、欄が書き出す LaTeX の変換が元の行と同じかを見る。
// 開発サーバーを別に立てておく（vite）。画面の無い所では xvfb-run -a を付ける。
//
//   node scripts/spelling-field.cjs --base http://localhost:5191 [--every 40]
//
// core/tests/data/ の表の行を N 行に 1 行使う（表は開発サーバーの /@fs/ から読む）
const { chromium } = require('playwright-core')
const { readFileSync, existsSync } = require('node:fs')
const { join } = require('node:path')

const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const every = Number(opt('--every', '40'))
const data = join(__dirname, '../../core/tests/data')
const rows = ['analysis_formulas', 'analysis_rows', 'any_function', 'sets_and_maps', 'linear_rules', 'defined_numbers', 'set_writings', 'number_algebra', 'high_school', 'matrix_values']
  .flatMap((n) => (existsSync(join(data, `${n}.tsv`)) ? readFileSync(join(data, `${n}.tsv`), 'utf8').split(/\r?\n/) : []))
  .flatMap((l) => l.split('\t').filter((c) => /\\[a-zA-Z]/.test(c)).slice(0, 1))
  .flatMap((c) => c.split(';;')).map((c) => c.trim()).filter((c, k, all) => /\\/.test(c) && all.indexOf(c) === k)
  .filter((_, k) => k % every === 0)

;(async () => {
  const local = '/opt/pw-browsers/chromium'
  const browser = await chromium.launch(existsSync(local) ? { executablePath: local } : { channel: 'chrome' })
  const page = await browser.newPage()
  await page.goto(base)
  const out = await page.evaluate(async (rows) => {
    const at = (f) => import(/* @vite-ignore */ `/src/lib/${f}.ts`)
    const [{ normalizeExternalLatex }, { latexToSetText, fenceBareDelimiters }, { WAYS }, setup, { formatBracedArraySystem }, { bracedModulus, plainLatex }] = await Promise.all([at('latexPaste'), at('latex'), at('spellingWays'), at('mathSetup'), at('latexPaste'), at('latexDecor')])
    await customElements.whenDefined('math-field')
    const field = document.createElement('math-field')
    document.body.append(field)
    field.macros = setup.FIELD_MACROS
    const text = (l) => {
      try {
        return latexToSetText(l).replace(/\s+/g, '')
      } catch (e) {
        return `読めない: ${e.message}`
      }
    }
    // 貼り付けと同じ: 直し → 欄 → 欄の書き出し（MathInput.svelte）
    const through = (l) => {
      // setValue は渡した文字列をそのまま覚えていることがあるので、貼り付けと同じ挿入で
      field.setValue('')
      field.insert(fenceBareDelimiters(normalizeExternalLatex(l, 'plain')), { format: 'latex', mode: 'math' })
      return fenceBareDelimiters(formatBracedArraySystem(bracedModulus(plainLatex(field.getValue('latex')))))
    }
    const bad = []
    let pairs = 0
    for (const row of rows) {
      const want = text(through(row))
      if (want !== text(row)) bad.push({ way: '（元の行）', row, got: want, want: text(row), field: through(row) })
      for (const [way, f] of Object.entries(WAYS)) {
        const other = f(row)
        if (other === row) continue
        pairs++
        const kept = through(other)
        const got = text(kept)
        if (got !== want) bad.push({ way, row: other, got, want, field: kept })
      }
    }
    return { pairs, bad }
  }, rows)
  const ways = {}
  for (const b of out.bad) (ways[b.way] ??= []).push(b)
  for (const [way, list] of Object.entries(ways)) {
    console.log(`## ${way}: ${list.length}`)
    for (const b of list.slice(0, Number(opt('--show', '2')))) console.log(`  ${b.row.slice(0, 200)}\n     欄 ${b.field.slice(0, 200)}\n     元 ${b.want.slice(0, 160)}\n     後 ${b.got.slice(0, 160)}`)
  }
  console.log(`行 ${rows.length}・組 ${out.pairs}・違う ${out.bad.length}`)
  await browser.close()
})()
