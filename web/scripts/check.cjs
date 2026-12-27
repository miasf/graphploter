// 手元の Chrome（画面あり・本物の GPU）で画面を確かめる道具。毎回 Playwright の台本を書かずに、決まった操作を引数で並べる。
//
//   node scripts/check.cjs [--base URL] [--dpr N] [--size WxH] 手順...
//
// 手順（書いた順に行う）:
//   --sample <名前の一部>   サンプルを開く（左の一覧のボタン。名前の一部で、最初に当たるもの）
//   --type <LaTeX>          空の式の欄に式を入れて、次の行を足す（何回でも）
//   --wait <ms>             計算が落ち着くまで待つ（最低 ms。既定の手順の後にも 1.5 秒待つ）
//   --click <文字>          ボタンを押す（文字がちょうど同じもの → aria-label か中の文字に含むもの、の順）
//   --blur                  欄から出る（左上を押す）
//   --2d / --3d             2D・3D の表示に切り替える（今と同じなら何もしない。空のページは 3D で開くので、2D の集合は --2d を先に）
//   --rows                  式の行の文（説明・値・誤り）を出す
//   --scene                 画面に描いている面・線の一覧を出す（行の id・色・頂点の数・半透明・深さのずらし）
//   --eval <JS>             ページの中で式を評価して、結果を出す
//   --shot <ファイル>       画面を撮る（--canvas を前に付けると図の所だけ）
//   --canvas                次の --shot を図の所だけにする
//
// 結果は 1 行に 1 つの JSON で出し、最後に console の誤りを出す。絵は要るときだけ撮る（読むのが重いので、まず --rows・--scene の数で確かめる）。
// 開発サーバーは別に立てておく（既定 http://localhost:5173。作業者は自分のポートを --base で渡す）。
// 例: node scripts/check.cjs --base http://localhost:5185 --sample ガウスの発散定理 --wait 5000 --scene --canvas --shot gauss.png

const { chromium } = require('playwright-core')

const args = process.argv.slice(2)
let base = 'http://localhost:5173'
let dpr = 1
let size = { width: 1400, height: 860 }
const steps = []
for (let i = 0; i < args.length; i++) {
  const a = args[i]
  const next = () => {
    if (i + 1 >= args.length) throw new Error(`${a} の後に値がありません`)
    return args[++i]
  }
  if (a === '--base') base = next()
  else if (a === '--dpr') dpr = Number(next())
  else if (a === '--size') {
    const [w, h] = next().split('x').map(Number)
    size = { width: w, height: h }
  } else if (['--sample', '--type', '--wait', '--click', '--eval', '--shot'].includes(a)) steps.push([a, next()])
  else if (['--rows', '--scene', '--canvas', '--blur', '--2d', '--3d'].includes(a)) steps.push([a])
  else throw new Error(`知らない引数: ${a}`)
}

const out = (o) => console.log(JSON.stringify(o))

/** 計算が落ち着くまで待つ（コマの間隔が 20 コマ続けて 25 ms 以下になり、少なくとも ms 経つまで） */
async function settle(page, ms) {
  const t0 = Date.now()
  await page.waitForTimeout(ms)
  await page
    .waitForFunction(
      () =>
        new Promise((resolve) => {
          let n = 0
          let last = performance.now()
          const tick = (t) => {
            n = t - last <= 25 ? n + 1 : 0
            last = t
            if (n >= 20) resolve(true)
            else requestAnimationFrame(tick)
          }
          requestAnimationFrame(tick)
        }),
      null,
      { timeout: 60000 },
    )
    .catch(() => out({ warn: '60 秒たっても落ち着きません' }))
  return Date.now() - t0
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  const page = await (await browser.newContext({ viewport: size, deviceScaleFactor: dpr })).newPage()
  const errors = []
  page.on('pageerror', (e) => errors.push('pageerror: ' + e.message))
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text().slice(0, 300))
  })
  try {
    await page.goto(base + '/')
    // __viewer は開発サーバーだけにある（公開版では --scene は使えない）
    const local = /localhost|127\.0\.0\.1/.test(base)
    await page.waitForFunction((local) => (local ? !!window.__viewer : !!document.querySelector('aside math-field')), local, { timeout: 60000 })
    await settle(page, 1000)
    let canvasOnly = false
    for (const [op, val] of steps) {
      if (op === '--sample') {
        const search = page.locator('.samples input[type="search"]')
        await search.fill(val)
        const btn = page.locator('.samples button.chip', { hasText: val }).first()
        await btn.scrollIntoViewIfNeeded()
        // 検索で一覧が並び直した直後は待ち（ST7）、本物のクリックは動いている一覧の途中で外れることがあったので DOM のクリックにする（ST6）
        await page.waitForTimeout(500)
        await btn.evaluate((el) => el.click())
        await search.fill('')
        await page.waitForTimeout(300)
        // 折りたたんだフォルダを開く
        await page.evaluate(() => document.querySelectorAll('button.fold[aria-expanded="false"]').forEach((b) => b.click()))
        out({ step: 'sample', name: val, settledMs: await settle(page, 1500) })
      } else if (op === '--type') {
        await page.evaluate((latex) => {
          const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
          if (!mf) throw new Error('空の式の欄がありません')
          mf.value = latex
          mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
        }, val)
        await page.waitForTimeout(150)
        await page.locator('button.add', { hasText: '式を追加' }).click()
        await page.waitForTimeout(150)
      } else if (op === '--wait') {
        out({ step: 'wait', settledMs: await settle(page, Number(val)) })
      } else if (op === '--click') {
        // 文字がちょうど同じボタン → aria-label に含む → 中の文字に含む、の順（「2D」がサンプルの名前に当たらないように）
        const exact = page.getByRole('button', { name: val, exact: true }).first()
        const byLabel = page.locator(`button[aria-label*="${val}"]`).first()
        const target = (await exact.count()) ? exact : (await byLabel.count()) ? byLabel : page.locator('button', { hasText: val }).first()
        await target.click()
        await page.waitForTimeout(300)
      } else if (op === '--2d' || op === '--3d') {
        // 右上の切り替え（button.mode-toggle）は、今の表示の名前（2D・3D・4D）を出す。今と違うときだけ押す
        const want = op === '--2d' ? '2D' : '3D'
        const toggle = page.locator('button.mode-toggle').first()
        if (((await toggle.innerText()).trim() === '2D') !== (want === '2D')) {
          await toggle.click()
          out({ step: 'mode', to: want, settledMs: await settle(page, 1000) })
        } else out({ step: 'mode', to: want, already: true })
      } else if (op === '--blur') {
        await page.mouse.click(5, 5)
        await page.waitForTimeout(300)
      } else if (op === '--rows') {
        const rows = await page.evaluate(() =>
          [...document.querySelectorAll('aside li.item, aside li')]
            .filter((li) => li.querySelector('math-field'))
            .map((li) => {
              const latex = li.querySelector('math-field')?.value ?? ''
              // 説明の高さを取る見えない写し（.kind-ghost。kindReserve.ts）は除く
              const copy = li.cloneNode(true)
              copy.querySelectorAll('.kind-ghost').forEach((g) => g.remove())
              const text = (copy.textContent || '').replace(/LaTeX ソース|[⋮⚙▤⧉×]/g, ' ').replace(/\s+/g, ' ').trim()
              return { latex, text: text.slice(0, 1200) }
            })
            .filter((r) => r.latex !== ''),
        )
        rows.forEach((r, k) => out({ row: k + 1, ...r }))
      } else if (op === '--scene') {
        const meshes = await page.evaluate(() => {
          const v = window.__viewer
          const res = []
          for (const [id, p] of v.plots) {
            const seen = new Set()
            const visit = (o) => {
              if (!o || seen.has(o)) return
              seen.add(o)
              if (o.isMesh || o.isLine || o.isPoints) {
                let q = o
                let shown = true
                while (q) {
                  if (!q.visible) shown = false
                  q = q.parent
                }
                const m = Array.isArray(o.material) ? o.material[0] : o.material
                const g = o.geometry
                if (shown && o.parent)
                  res.push({
                    id,
                    type: o.type,
                    n: g?.index ? g.index.count : g?.attributes?.position?.count,
                    color: m?.color?.getHexString?.(),
                    opacity: m?.opacity,
                    transparent: m?.transparent,
                    offset: m?.polygonOffset ? m.polygonOffsetFactor : 0,
                  })
              }
              o.children?.forEach(visit)
            }
            for (const k of Object.keys(p)) if (p[k]?.isObject3D) visit(p[k])
          }
          return res
        })
        meshes.forEach((m) => out({ mesh: m }))
      } else if (op === '--eval') {
        out({ eval: val, value: await page.evaluate((src) => Promise.resolve(eval(src)), val) })
      } else if (op === '--canvas') {
        canvasOnly = true
      } else if (op === '--shot') {
        const b = canvasOnly ? await page.locator('canvas').first().boundingBox() : null
        await page.screenshot({ path: val, ...(b ? { clip: b } : {}) })
        out({ shot: val })
        canvasOnly = false
      }
    }
  } catch (e) {
    out({ error: e instanceof Error ? e.message : String(e) })
    process.exitCode = 1
  } finally {
    out({ consoleErrors: errors })
    await browser.close()
  }
})()
