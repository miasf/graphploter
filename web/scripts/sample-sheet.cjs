// サンプルを順に開いて図を撮り、「一覧の絵」にまとめる（説明と図を見比べる検算の道具）。開発サーバーは別に立てておく。
//
//   xvfb-run -a node scripts/sample-sheet.cjs --list 一覧.json --out 置き場 [--base URL] [--from N] [--to M] [--cols 6] [--hold ミリ秒] [--wide 1]
//
// 一覧.json は [{ n, label, set: [[何番目のスライダー（0 から）, 値], …], slider（スライダーがあるか）, tag }]。同じ n の続きは、開き直さずにスライダーだけを変えて撮る。
// --hold: 撮る前に余分に待つ（計算が重くて途中の絵が写る例を撮り直すとき）。--wide 1: 左の行も入れて撮る
// 出すもの: 置き場/sheet-<番号>.png（1 枚に cols × 5 個）と、行の誤り・console の誤りを 1 行ずつ
const { chromium } = require('playwright-core')
const fs = require('fs')
const arg = (k, d) => { const i = process.argv.indexOf(k); return i < 0 ? d : process.argv[i + 1] }
const base = arg('--base', 'http://localhost:5191')
const out = arg('--out', '.')
const list = JSON.parse(fs.readFileSync(arg('--list'), 'utf8')).slice(Number(arg('--from', 0)), Number(arg('--to', 1e9)))
const cols = Number(arg('--cols', 6))
const from = Number(arg('--from', 0))
const per = cols * 5
const hold = Number(arg('--hold', 0))
const wide = arg('--wide', '') === '1'
const CLIP = { type: 'jpeg', quality: 80, clip: wide ? { x: 0, y: 0, width: 1000, height: 640 } : { x: 380, y: 90, width: 620, height: 550 } }
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-renderer-backgrounding'] })
  const page = await browser.newPage({ viewport: { width: 1000, height: 640 }, deviceScaleFactor: 1 })
  let errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text().slice(0, 200)) })
  const fresh = async () => {
    await page.goto(base + '/', { waitUntil: 'domcontentloaded' })
    await page.waitForFunction(() => !!window.__viewer && !!document.querySelector('.samples button.chip'), null, { timeout: 60000 })
  }
  let shots = []
  let sheet = from / per
  const flush = async () => {
    if (shots.length === 0) return
    const p = await browser.newPage({ viewport: { width: cols * 330, height: Math.ceil(shots.length / cols) * 322 } })
    const cell = (s) => `<div style="width:326px;height:320px;border:1px solid #888;float:left;overflow:hidden;font:12px sans-serif"><div style="height:32px">${s.name}</div><img style="width:326px;height:288px;object-fit:contain" src="data:image/jpeg;base64,${s.img}"></div>`
    await p.setContent(`<body style="margin:0">${shots.map(cell).join('')}</body>`)
    await p.screenshot({ path: `${out}/sheet-${String(Math.floor(sheet)).padStart(3, '0')}.png` })
    await p.close()
    shots = []
    sheet++
  }
  let open = null
  for (const s of list) {
    const t0 = Date.now()
    errors = []
    try {
      if (open !== s.n) {
        await page.evaluate(() => { localStorage.clear(); sessionStorage.clear() }).catch(() => {})
        await fresh()
        await page.evaluate((label) => {
          const chip = [...document.querySelectorAll('.samples button.chip')].find((b) => b.textContent.includes(label))
          if (!chip) throw new Error('サンプルが無い: ' + label)
          chip.click()
        }, s.label)
        open = s.n
        await page.waitForTimeout(1500)
        // 折りたたんだフォルダを開き、スライダーが出るのを待つ
        await page.evaluate(() => document.querySelectorAll('button.fold[aria-expanded="false"]').forEach((b) => b.click()))
        if (s.slider) await page.waitForFunction(() => !!document.querySelector('aside .param input.slider'), null, { timeout: 20000 })
        // 自動の再生は、始まってから止める（止めた後に始まることがあるので、続けて 3 回見て無くなるまで）
        for (let none = 0, k = 0; none < 3 && k < 20; k++) {
          const n = await page.evaluate(() => { const l = document.querySelectorAll('button.play.on'); l.forEach((b) => b.click()); return l.length })
          none = n ? 0 : none + 1
          await page.waitForTimeout(300)
        }
      }
      for (const [k, value] of s.set) {
        await page.evaluate(([k, value]) => {
          const r = document.querySelectorAll('aside .param input.slider')[k]
          if (!r) throw new Error('スライダーが無い: ' + k)
          r.value = String(value)
          r.dispatchEvent(new Event('input', { bubbles: true }))
        }, [k, value])
      }
      if (s.set.length) await page.waitForTimeout(700)
      // 行の「計算中」が消えるまで（最長 20 秒）
      await page.waitForFunction(() => ![...document.querySelectorAll('aside li')].some((li) => li.textContent.includes('計算中')), null, { timeout: 20000, polling: 200 }).catch(() => errors.push('20 秒たっても計算中'))
      const bad = await page.evaluate(() => [...document.querySelectorAll('aside .error')].map((e) => e.textContent.trim().slice(0, 120)))
      if (hold) await page.waitForTimeout(hold)
      let img = await page.screenshot(CLIP)
      // 続けて撮った 3 枚が同じになるまで待つ（最長 15 秒）
      for (let k = 0, still = 0; ; k++) {
        await page.waitForTimeout(400)
        const next = await page.screenshot(CLIP)
        still = next.equals(img) ? still + 1 : 0
        img = next
        if (still >= 2) break
        if (k >= 20) { errors.push('絵が動き続ける'); break }
      }
      shots.push({ name: `[${s.n}] ${s.tag || ''} ${s.label}`.replace(/</g, '&lt;'), img: img.toString('base64') })
      for (const e of [...bad, ...errors]) console.log(`[${s.n}] ${s.tag || ''}\t${e}`)
    } catch (e) {
      console.log(`[${s.n}] ${s.tag || ''}\t撮れない: ${e.message.split('\n')[0]}`)
      open = null
    }
    if (process.argv.includes('--time')) console.log(`[${s.n}] ${Date.now() - t0} ms`)
    if (shots.length === per) await flush()
  }
  await flush()
  await browser.close()
})()
