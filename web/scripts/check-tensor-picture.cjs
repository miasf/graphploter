// 2 枚の行列を混ぜる図・スライダー 2 つの平面・成分の格子を、Chrome で実際に操作して確かめる（幅 1280 と 390）。
//
//   node scripts/check-tensor-picture.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// スライダーと小窓の点で値を動かす間、行とほかの欄の位置が変わらないこと・⚙ の項目を押す前後でその項目が動かないこと・
// 小窓の点がスライダーを動かすこと・元に戻す・開き直しと共有リンクで選び方が戻ることを見る。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
let failures = 0
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures++
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    期待: ${JSON.stringify(want)}\n    結果: ${JSON.stringify(got)}`}`)
}

async function open(browser, mobile, url = '/') {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 860 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + url, { timeout: 60000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}

/** 計算が終わって、行の文が 0.6 秒変わらなくなるまで */
async function calm(page) {
  let last = ''
  for (let same = 0, k = 0; same < 3 && k < 60; k++) {
    const now = await page.evaluate(() => [...document.querySelectorAll('aside li.item')].map((e) => e.textContent.replace(/[\d.]+ ms/g, '')).join('|'))
    same = now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(200)
  }
}

async function sample(page, text) {
  await page.evaluate(() => document.querySelector('.samples')?.scrollIntoView())
  await page.locator('.samples input[type="search"]').fill(text)
  await page.waitForTimeout(600)
  await page.locator('.samples button.chip', { hasText: text }).first().evaluate((el) => el.click())
  await page.locator('.samples input[type="search"]').fill('')
  await page.waitForTimeout(1500)
  await calm(page)
}

/** 行の上端（一覧の中の位置。スクロールに依らない） */
const tops = (page) =>
  page.evaluate(() => {
    const rows = [...document.querySelectorAll('aside li.item')]
    const y0 = rows[0].getBoundingClientRect().top
    return rows.map((r) => Math.round(r.getBoundingClientRect().top - y0))
  })
const rowText = (page, latex) =>
  page.evaluate((latex) => {
    const li = [...document.querySelectorAll('aside li.item')].find((e) => e.querySelector('math-field')?.value.replace(/\\left|\\right|\s/g, '').includes(latex))
    return [...(li?.querySelectorAll('.info, .error, .note') ?? [])].map((e) => e.textContent.replace(/\s+/g, ' ').trim()).join(' / ')
  }, latex)
async function slide(page, name, v) {
  await page.evaluate(
    ([name, v]) => {
      const li = [...document.querySelectorAll('aside li.item')].find((e) => e.querySelector('math-field')?.value.startsWith(`${name}=`))
      const r = li.querySelector('input[type=range]')
      r.value = String(v)
      r.dispatchEvent(new Event('input', { bubbles: true }))
      r.dispatchEvent(new Event('change', { bubbles: true }))
    },
    [name, v],
  )
}
const value = (page, name) => page.evaluate((name) => Number([...document.querySelectorAll('aside li.item math-field')].find((e) => e.value.startsWith(`${name}=`)).value.split('=')[1]), name)
const shot = (page, name) => (shots ? page.screenshot({ path: `${shots}/${name}.png` }) : null)

/** 小窓の、平面の点 (x, y) の画面の場所 */
const paneAt = (page, x, y) =>
  page.evaluate(
    ([x, y]) => {
      const box = document.querySelector('.pane-window canvas').getBoundingClientRect()
      const v = window.__pane
      const p = v.camera.position.clone().set(x - (v.origin?.[0] ?? 0), y - (v.origin?.[1] ?? 0), 0).project(v.camera)
      return [box.left + ((p.x + 1) / 2) * box.width, box.top + ((1 - p.y) / 2) * box.height]
    },
    [x, y],
  )

async function openSettings(page, latex) {
  await page.evaluate((latex) => {
    const li = [...document.querySelectorAll('aside li.item')].find((e) => e.querySelector('math-field')?.value.replace(/\\left|\\right|\s/g, '').includes(latex))
    li.querySelector('button[aria-label*="設定"]').click()
  }, latex)
  await page.waitForTimeout(400)
}
const settingsBack = async (page) => {
  await page.locator('.settings-back').click()
  await page.waitForTimeout(300)
}
const topOf = (page, sel) => page.evaluate((sel) => Math.round(document.querySelector(sel).getBoundingClientRect().top), sel)
/** 保存した行の、この図の選び方 */
const saved = (page) =>
  page.evaluate(() => {
    window.dispatchEvent(new Event('pagehide'))
    const id = localStorage.getItem('graphploter:current')
    const raw = Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))?.[1]
    return JSON.parse(raw).items.filter((i) => i.view).map((i) => [i.latex.replace(/\\left|\\right/g, ''), i.view, i.place ?? null])
  })

async function run(browser, mobile) {
  const at = mobile ? '幅 390' : '幅 1280'
  const page = await open(browser, mobile)
  await sample(page, '2 枚の行列を混ぜると')
  check(`${at}: 像の行`, (await rowText(page, 'M=uA+vB')).includes('2u² − uv − v²'), true)
  check(`${at}: 小窓が開く`, await page.locator('.pane-window canvas').count(), 1)
  await shot(page, `mix-${mobile ? 390 : 1280}`)
  // スライダー: つぶれる所・裏返し・0 を通っても、行の位置が変わらない
  const before = await tops(page)
  for (const [u, v] of [[1, 1], [1, 2], [0, 0], [-1.3, 0.7], [1, -2], [1, 0.5]]) {
    await slide(page, 'u', u)
    await slide(page, 'v', v)
    await calm(page)
    check(`${at}: (u, v) = (${u}, ${v}) で行の位置`, await tops(page), before)
    if (u === 1 && v === 1) {
      check(`${at}: つぶれたと言う`, /det M = 0.*核|核.*det M = 0/.test(await rowText(page, 'M=uA+vB')), true)
      await shot(page, `mix-zero-${mobile ? 390 : 1280}`)
    }
  }
  // 小窓の点をつかむ
  const [x0, y0] = await paneAt(page, 1, 0.5)
  const [x1, y1] = await paneAt(page, -1, 1)
  await page.mouse.move(x0, y0)
  await page.mouse.down()
  await page.mouse.move((x0 + x1) / 2, (y0 + y1) / 2, { steps: 4 })
  await page.mouse.move(x1, y1, { steps: 4 })
  await page.mouse.up()
  await calm(page)
  const uv = [await value(page, 'u'), await value(page, 'v')]
  check(`${at}: 小窓の点でスライダーが動く（${uv}）`, Math.abs(uv[0] + 1) < 0.1 && Math.abs(uv[1] - 1) < 0.1, true)
  check(`${at}: 点を動かした後の行の位置`, await tops(page), before)
  // 元に戻す
  await page.evaluate(() => document.activeElement?.blur())
  await page.keyboard.press('Control+z')
  await calm(page)
  check(`${at}: 元に戻す`, [await value(page, 'u'), await value(page, 'v')], [1, 0.5])
  // ⚙ のスイッチ: 押しても、その項目は動かない。切っても入れ直しても同じ
  await openSettings(page, '\\det(uA+vB)=0')
  const box = '.view-settings input[type=checkbox]'
  const y = await topOf(page, box)
  await page.locator(box).first().click()
  await calm(page)
  check(`${at}: 平面を切っても、スイッチの位置`, await topOf(page, box), y)
  await page.locator(box).first().click()
  await calm(page)
  check(`${at}: 入れ直しても、スイッチの位置`, await topOf(page, box), y)
  check(`${at}: 設定の横のはみ出し`, await page.evaluate(() => [...document.querySelectorAll('.settings-content')].every((e) => e.scrollWidth <= e.clientWidth + 1)), true)
  await settingsBack(page)
  // 見せ方を成分の格子へ
  await openSettings(page, 'M=uA+vB')
  const pick = 'select[aria-label="行列の見せ方"]'
  const ys = await topOf(page, pick)
  await page.locator(pick).selectOption('cells')
  await calm(page)
  check(`${at}: 見せ方を替えても、選ぶ欄の位置`, await topOf(page, pick), ys)
  const role = 'select[aria-label="2 番目の軸の役"]'
  await page.locator(role).scrollIntoViewIfNeeded()
  const yr = await topOf(page, role)
  await page.locator(role).selectOption('sum')
  await calm(page)
  check(`${at}: 軸の役を替えても、選ぶ欄の位置`, await topOf(page, role), yr)
  await shot(page, `cells-settings-${mobile ? 390 : 1280}`)
  check(`${at}: 格子の設定の横のはみ出し`, await page.evaluate(() => [...document.querySelectorAll('.settings-content')].every((e) => e.scrollWidth <= e.clientWidth + 1)), true)
  await settingsBack(page)
  check(`${at}: 和の文`, /について足す/.test(await rowText(page, 'M=uA+vB')), true)
  const kept = await saved(page)
  check(`${at}: 保存`, kept.map((k) => [k[1].linalg ?? k[1].plane, k[1].tax2 ?? null, k[2]]), [['cells', 'sum', null], [true, null, 'pane']])
  await page.reload()
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(1500)
  await calm(page)
  check(`${at}: 開き直した後`, await saved(page), kept)
  check(`${at}: 開き直した後の小窓`, await page.locator('.pane-window canvas').count(), 1)
  // 共有リンク: 別の窓（保存の無い所）で開いても、同じ選び方
  const url = await page.evaluate(async () => {
    const { shareUrl } = await import('/src/lib/persist.ts')
    const id = localStorage.getItem('graphploter:current')
    return shareUrl(JSON.parse(Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))[1]))
  })
  const other = await open(browser, mobile, url.slice(new URL(url).origin.length))
  await calm(other)
  check(`${at}: 共有リンク`, await saved(other), kept)
  check(`${at}: 共有リンクの小窓`, await other.locator('.pane-window canvas').count(), 1)
  await other.context().close()
  check(`${at}: 誤り`, page.errors, [])
  await page.context().close()

  // 成分の格子・放物線のサンプル
  const two = await open(browser, mobile)
  await sample(two, '横 1 行に値段を掛けて足す')
  await shot(two, `cells-${mobile ? 390 : 1280}`)
  // サンプルの ▶ を止めてから
  await two.evaluate(() => [...document.querySelectorAll('aside button')].find((b) => b.textContent.trim() === '❚❚')?.click())
  await calm(two)
  const rows = await tops(two)
  for (const p of [0, 1.7, 5]) {
    await slide(two, 'p', p)
    await calm(two)
    check(`${at}: 値段 p = ${p} で行の位置`, await tops(two), rows)
  }
  console.log(await rowText(two, 'S='))
  // 1 行目の和: 2p + 1·2 + 3·(−1) = 9（p = 5）
  check(`${at}: 和`, /9 = 10 \+ 2 \+ \(−3\)/.test(await rowText(two, 'S=')), true)
  await sums(browser, mobile, two)
  await sample(two, '放物線が横の線にちょうど触れる')
  await shot(two, `touch-${mobile ? 390 : 1280}`)
  check(`${at}: 誤り（2 つ目）`, two.errors, [])
  await two.context().close()
}

/** 縮約を式で書いた行 Σ_k T_{ijk}w_k: ⚙ で足している項を並べる。`page` は、スライダー p のあるグラフ */
async function sums(browser, mobile, page) {
  const at = mobile ? '幅 390' : '幅 1280'
  const url = await page.evaluate(async () => {
    const { shareUrl } = await import('/src/lib/persist.ts')
    window.dispatchEvent(new Event('pagehide'))
    const id = localStorage.getItem('graphploter:current')
    const doc = JSON.parse(Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))[1])
    const [slider, row] = [doc.items.find((i) => i.latex.startsWith('p=')), doc.items.find((i) => i.latex.startsWith('S='))]
    const rows = ['T_{ijk}=100i+10j+k,\\ 1\\le i\\le2,\\ 1\\le j\\le3,\\ 1\\le k\\le2', 'w=\\left(p,-1\\right)', '\\sum_{k}T_{ijk}w_k', 'S_{ij}=\\sum_{k=1}^{2}T_{ijk}w_k']
    doc.items = [{ ...slider, latex: 'p=3' }, ...rows.map((latex, k) => ({ ...row, latex, view: undefined, visible: k > 1 }))]
    return shareUrl(doc)
  })
  const own = await open(browser, mobile, url.slice(new URL(url).origin.length))
  await calm(own)
  for (const row of ['\\sum_{k}T_{ijk}w_k', 'S_{ij}=']) {
    await openSettings(own, row)
    const label = own.locator('label.check', { hasText: '足している項を並べる' })
    check(`${at}: ${row} の ⚙`, await label.count(), 1)
    const y = (await label.boundingBox()).y
    await label.locator('input').click()
    await calm(own)
    check(`${at}: ${row} を入れても、スイッチの位置`, (await label.boundingBox()).y, y)
    check(`${at}: 設定の横のはみ出し（和）`, await own.evaluate(() => [...document.querySelectorAll('.settings-content')].every((e) => e.scrollWidth <= e.clientWidth + 1)), true)
    await shot(own, `sum-settings-${mobile ? 390 : 1280}`)
    await settingsBack(own)
    // 1·1 の成分: 3·111 − 112
    check(`${at}: ${row} の内訳`, /k について足す.*221 = 333 \+ \(−112\)/.test(await rowText(own, row)), true)
    const rows = await tops(own)
    for (const p of [0, -1.7, 5, 3]) {
      await slide(own, 'p', p)
      await calm(own)
      check(`${at}: p = ${p} で行の位置（和）`, await tops(own), rows)
    }
  }
  await shot(own, `sum-${mobile ? 390 : 1280}`)
  check(`${at}: 誤り（和）`, own.errors, [])
  await own.context().close()
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  // 2 つの幅は別々の窓なので、同時に
  await Promise.all([run(browser, false), run(browser, true)])
  await browser.close()
  console.log(failures === 0 ? '全部通った' : `${failures} 件が違います`)
  process.exit(failures === 0 ? 0 : 1)
})()
