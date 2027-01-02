// 打っている間の動きを画面で確かめる（docs/perf/answer-times.md）。
//
//   xvfb-run -a node scripts/check-typing.cjs [--base URL] [--only swap,keys,sheet]
//
// swap:  答えに何秒もかかる式を打った直後に、軽い式へ書き換える。新しい式の答えが出るまでの時間と、古い式の答えが後から出て上書きしないこと
// keys:  式を 1 字ずつ打つ（120 ms おき。書き終えていない LaTeX も、画面の欄に入ったまま送る）。打ち終えてから答えが出るまでの時間と、始めから書いた行と同じ答えになること
// sheet: 5・20・50 行のシートで 1 行を書き換える。頼み直した行の数と時間
//
// 答えが違う・古い答えが出た・console に誤りがあれば、終了コード 1。時間は機械で変わるので、見るだけ
const { chromium } = require('playwright-core')

const args = process.argv.slice(2)
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d)
const base = opt('--base', 'http://localhost:5173')
const only = opt('--only', 'swap,keys,sheet').split(',')
const out = (o) => console.log(JSON.stringify(o))
let failed = false
const check = (name, ok, more = {}) => {
  out({ [ok ? 'ok' : 'NG']: name, ...more })
  failed ||= !ok
}

/** 何番目かの欄（空の欄も数える）に式を入れる */
const put = (page, k, latex) =>
  page.evaluate(
    ([k, latex]) => {
      const mf = [...document.querySelectorAll('aside math-field')][k]
      mf.value = latex
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    },
    [k, latex],
  )
/** 何番目かの行の文（見えない写しを除く） */
const text = (page, k) =>
  page.evaluate((k) => {
    const copy = [...document.querySelectorAll('aside math-field')][k].closest('li').cloneNode(true)
    copy.querySelectorAll('.kind-ghost, math-field').forEach((g) => g.remove())
    return (copy.textContent || '').replace(/LaTeX ソース|[⋮⚙▤⧉×]/g, ' ').replace(/\s+/g, ' ').trim()
  }, k)
const until = async (page, k, want, ms) => {
  const t = Date.now()
  while (Date.now() - t < ms) {
    if ((await text(page, k)).includes(want)) return Date.now() - t
    await page.waitForTimeout(50)
  }
  return null
}
const add = async (page) => {
  await page.locator('button.add', { hasText: '式を追加' }).click()
  await page.waitForTimeout(150)
}

const SLOW = '\\forall k\\in\\mathbb N\\ \\lim_{n\\to\\infty}\\sum_{j=1}^{k}\\frac{1}{n+j}=0'
const TYPED = [
  ['\\int_0^1x^2dx=\\frac13', '成り立つ（真）'],
  ['\\forall x\\in\\mathbb R\\ x^2+1>0', '成り立つ（真）'],
  ['\\sum_{k=1}^{4}k^2=29', '成り立たない（偽）'],
]
const SHEET = ['f(x)=x^2', 'P(x,y)=x^2+3xy', 'M=\\begin{pmatrix}1&2\\\\3&4\\end{pmatrix}', 'u=(1,2,3)', 'G(s)=\\int_0^st^2dt', 'y=f(x)', 'x^2+y^2=4', '\\int_0^1x^2dx=\\frac13', '1+1=2', 'y=\\sin x']

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--no-sandbox'] })
  const open = async () => {
    const page = await browser.newPage({ viewport: { width: 1400, height: 860 } })
    page.errors = []
    page.on('pageerror', (e) => page.errors.push('pageerror: ' + e.message))
    page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
    await page.goto(base + '/?framestats')
    await page.waitForFunction(() => !!document.querySelector('aside math-field'), null, { timeout: 60000 })
    // 計算担当が起動するまで
    await put(page, 0, '1+1=2')
    if ((await until(page, 0, '成り立つ（真）', 60000)) === null) throw new Error('計算担当が答えません')
    return page
  }
  const close = async (page, name) => {
    check(`${name}: console の誤り`, page.errors.length === 0, page.errors.length ? { errors: page.errors } : {})
    await page.close()
  }
  try {
    if (only.includes('swap')) {
      const page = await open()
      await put(page, 0, SLOW)
      const alone = await until(page, 0, '成り立つ（真）', 60000)
      out({ slowAlone: alone })
      for (const wait of [400, 2500]) {
        await put(page, 0, '2+2=4')
        await until(page, 0, '成り立つ（真）', 20000)
        await put(page, 0, SLOW)
        await page.waitForTimeout(wait)
        await put(page, 0, '1+2=4')
        const ms = await until(page, 0, '成り立たない（偽）', 60000)
        check(`重い式を ${wait} ms 計算した後の書き換え`, ms !== null, { ms })
        // 古い式の答え（真）が後から出ないこと
        await page.waitForTimeout(Math.max(3000, (alone ?? 3000) + 1500))
        const now = await text(page, 0)
        check('古い答えで上書きされない', now.includes('成り立たない（偽）') && !now.includes('（真）'), { now: now.slice(0, 120) })
      }
      // 長い計算でも、書き換えなければ捨てない
      await put(page, 0, SLOW)
      check('書き換えなければ最後まで計算する', (await until(page, 0, '成り立つ（真）', 60000)) !== null)
      await close(page, 'swap')
    }
    if (only.includes('keys')) {
      const page = await open()
      for (const [latex, want] of TYPED) {
        // 命令の途中（\int の \in など）は欄に入らないので、命令は 1 つの字として打つ
        const keys = latex.match(/\\[A-Za-z]+\s?|\\.|[^\\]/g)
        let now = ''
        for (const key of keys) {
          now += key
          // 閉じていない括弧は、欄が閉じた形で持つ
          const open = (now.match(/\{/g) ?? []).length - (now.match(/\}/g) ?? []).length
          await put(page, 0, now + '}'.repeat(Math.max(0, open)))
          await page.waitForTimeout(120)
        }
        const ms = await until(page, 0, want, 30000)
        await page.waitForTimeout(1500)
        const end = await text(page, 0)
        check(`1 字ずつ打つ: ${latex}`, ms !== null && end.includes(want), { keys: keys.length, ms, end: end.slice(0, 100) })
      }
      await close(page, 'keys')
    }
    if (only.includes('sheet')) {
      for (const rows of [5, 20, 50]) {
        const page = await open()
        for (let k = 0; k < rows; k++) {
          if (k > 0) await add(page)
          const line = SHEET[k % SHEET.length]
          // 2 回目からの定義は、番号の付いた別の名前に
          await put(page, k, k < SHEET.length ? line : line.replace(/^([fPMuG])(?=[(=])/, `$1_{${Math.floor(k / SHEET.length)}}`))
        }
        const counts = () => page.evaluate(() => window.__view2d().requests)
        // 頼みの数と行の文が 1.5 秒変わらなくなるまで。返すのは、最後に変わった時刻
        const still = async () => {
          let seen = ''
          let at = Date.now()
          while (Date.now() - at < 1500) {
            const now = JSON.stringify([await counts(), await page.evaluate(() => document.querySelector('aside').textContent)])
            if (now !== seen) [seen, at] = [now, Date.now()]
            await page.waitForTimeout(40)
          }
          return at
        }
        await still()
        for (const [name, k, latex] of [['ほかの行が使わない行', 3, 'u=(1,2,4)'], ['y=f(x) が使う定義', 0, 'f(x)=x^3']]) {
          const before = await counts()
          const t = Date.now()
          await put(page, k, latex)
          const ms = (await still()) - t
          const after = await counts()
          const again = Object.keys(after).filter((id) => after[id] !== before[id])
          out({ sheet: rows, edit: name, rowsAskedAgain: again.length, requests: again.reduce((n, id) => n + after[id] - (before[id] ?? 0), 0), ms })
        }
        await close(page, `sheet ${rows}`)
      }
    }
  } catch (e) {
    check(e instanceof Error ? e.message : String(e), false)
  } finally {
    await browser.close()
  }
  process.exitCode = failed ? 1 : 0
})()
