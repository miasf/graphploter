// 複素数の行の「ほかの見せ方」（src/lib/complexMore.ts・ComplexMore.svelte）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-complex-more.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 札の「ほか」で開き、式の一覧も札の中も位置が動かない。帯のボタンは ℂ と 4 つのまま。零点・極と位数の文。∞ での値。
// 点を置く・回す。保存して開き直す・削除を戻す・見方のボタンで閉じる。幅 390。
// 開発サーバーは別に立てておく。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
}
async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 900 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/', { timeout: 120000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
const places = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item, .complex-strip, .complex-strip button')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top), Math.round(r.height)] }))
/** 計算が終わり、一覧の位置が 2 秒変わらなくなるまで待つ */
const calm = async (page) => {
  for (let same = 0, last = ''; same < 4; ) {
    const now = (await page.evaluate(() => document.querySelector('aside').innerText.includes('計算中'))) ? '' : JSON.stringify(await places(page))
    same = now && now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(500)
  }
}
const press = async (page, sel, label, wait = 900) => {
  await page.evaluate(([s, t]) => [...document.querySelectorAll(s)].find((b) => !t || b.textContent.trim() === t).click(), [sel, label])
  await page.waitForTimeout(wait)
}
/** 式を打ち、ℂ と見方を押して、札の「ほか」を開く */
async function start(page, latex, mobile) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await page.waitForSelector('.complex-strip', { state: 'attached', timeout: 20000 })
  await press(page, '.complex-strip button', 'ℂ')
  await press(page, '.complex-strip button', '写像', 1500)
  await calm(page)
  const at = await places(page)
  if (mobile) await press(page, '.complex-card .size', '')
  await press(page, '.complex-card button', 'ほか', 1500)
  if (!mobile) await page.waitForFunction(() => document.querySelector('.complex-more .line')?.innerText.trim(), null, { timeout: 60000 })
  await calm(page)
  return at
}
const inCard = (page) => page.evaluate(() => [...document.querySelectorAll('.complex-more, .complex-more .bar, .complex-more canvas, .complex-more .line')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top), Math.round(r.width), Math.round(r.height)] }))
const text = (page, s) => page.evaluate((s) => (document.querySelector(s)?.innerText ?? '').replace(/\s+/g, ' ').trim(), s)
const pressed = (page) => page.evaluate(() => [...document.querySelectorAll('.complex-strip [aria-pressed=true], .complex-more [aria-pressed=true]')].map((b) => b.textContent.trim()))
const picture = (page, k) => page.evaluate((k) => document.querySelectorAll('.complex-more canvas')[k].toDataURL(), k)
const touch = async (page, k, x, y, dx = 0, dy = 0) => {
  const b = await page.locator('.complex-more canvas').nth(k).boundingBox()
  await page.mouse.move(b.x + b.width * x, b.y + b.height * y)
  await page.mouse.down()
  if (dx || dy) await page.mouse.move(b.x + b.width * (x + dx), b.y + b.height * (y + dy), { steps: 6 })
  await page.mouse.up()
  await page.waitForTimeout(500)
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  {
    const page = await open(browser)
    const at = await start(page, 'f(z)=\\frac{\\left(z-1\\right)^2\\left(z+2\\right)}{z^3+4z}')
    check('開いても一覧の位置は同じ・ボタンは増えない', [await places(page), await page.locator('.complex-strip button').count()], [at, 5])
    check('零点と極', await text(page, '.complex-more .line'), '○ 零点: −2, 1（2 位） × 極: −2i, 0, 2i')
    const card = await inCard(page)
    if (shots) await page.screenshot({ path: `${shots}/more-lines.png` })
    const before = await picture(page, 0)
    await page.locator('.complex-more select').first().selectOption({ label: '偏角の線: なし' })
    await page.waitForTimeout(500)
    check('線の間隔を替えると図が変わる・位置は同じ', [(await picture(page, 0)) !== before, await inCard(page)], [true, card])
    await touch(page, 0, 0.6, 0.5)
    const read = await text(page, '.complex-strip .read')
    check('図を押すと点が置かれ、帯に値が出る', /^z = 2(\+|−)?[\d.i]* → f\(z\) = /.test(read) || read, true)
    check('点を置いても位置は同じ', [await inCard(page), await places(page)], [card, at])

    await press(page, '.complex-more button', '実部と虚部')
    check('実部と虚部: 位置', await inCard(page), card)
    let [re, im] = [await picture(page, 0), await picture(page, 1)]
    await touch(page, 0, 0.5, 0.5, 0.2, 0.05)
    check('片方を回すと、両方が回る', [(await picture(page, 0)) !== re, (await picture(page, 1)) !== im], [true, true])
    if (shots) await page.screenshot({ path: `${shots}/more-pair.png` })
    await press(page, '.complex-more button', '等高線')
    check('等高線: 位置', await inCard(page), card)
    if (shots) await page.screenshot({ path: `${shots}/more-contour.png` })

    await press(page, '.complex-more button', 'リーマン球')
    check('リーマン球: 位置・∞ での値', [await inCard(page), await text(page, '.complex-more .line')], [card, 'z → ∞ のとき f(z) → 1'])
    re = await picture(page, 0)
    await press(page, '.complex-more .play', '', 1500)
    await press(page, '.complex-more .play', '')
    check('球を ▶ で回す', (await picture(page, 0)) !== re, true)
    im = await picture(page, 1)
    await touch(page, 0, 0.55, 0.55)
    check('球を押すと、値の球にも印', [(await picture(page, 1)) !== im, (await text(page, '.complex-strip .read')) !== read], [true, true])
    check('球の操作でも一覧の位置は同じ', await places(page), at)
    if (shots) await page.screenshot({ path: `${shots}/more-sphere.png` })

    const now = [await pressed(page), await text(page, '.complex-strip .read')]
    check('押されているボタン', now[0], ['ℂ', '写像', 'リーマン球'])
    await page.waitForTimeout(1500)
    await page.reload()
    await page.waitForSelector('.complex-more', { timeout: 30000 })
    await calm(page)
    check('開き直しても同じ見せ方と点', [await pressed(page), await text(page, '.complex-strip .read')], now)
    await page.evaluate(() => document.querySelector('aside li.item button[aria-label="削除"]').click())
    await page.waitForTimeout(800)
    check('行を消すと閉じる', await page.locator('.complex-more').count(), 0)
    await press(page, '.undo-delete', '', 2500)
    check('削除を戻しても同じ', [await pressed(page), await text(page, '.complex-strip .read')], now)
    await press(page, '.complex-more .close', '')
    check('× で、もとの札に戻る', [await page.locator('.complex-more').count(), await page.locator('.complex-card').count(), await pressed(page)], [0, 1, ['ℂ', '写像']])
    await press(page, '.complex-card button', 'ほか')
    await press(page, '.complex-strip button', '断面', 1500)
    check('見方のボタンを押すと閉じる', [await page.locator('.complex-more').count(), await pressed(page)], [0, ['ℂ', '断面']])
    await press(page, '.complex-card button', 'ほか')
    await press(page, 'button.mode-toggle', '3D', 2500)
    check('2D でも出る', await page.locator('.complex-more canvas').count(), 2)
    check('console の誤り', page.errors, [])
    await page.context().close()
  }
  for (const [latex, want] of [['e^z', 'z → ∞ のとき f(z) の行き先は、1 つに決まりません'], ['z^2', 'z → ∞ のとき f(z) → ∞'], ['\\sqrt{z}', 'z → ∞ のとき f(z) → ∞']]) {
    const page = await open(browser)
    await start(page, latex)
    await press(page, '.complex-more button', 'リーマン球')
    check(`${latex} の ∞`, [await text(page, '.complex-more .line'), page.errors], [want, []])
    if (shots) await page.screenshot({ path: `${shots}/more-${latex.replace(/\W/g, '')}.png` })
    await page.context().close()
  }
  {
    const page = await open(browser, true)
    const at = await start(page, 'f(z)=\\frac{z^2-1}{z^2+1}', true)
    check('390: 位置は同じ', await places(page), at)
    const over = () => page.evaluate(() => {
      const c = document.querySelector('.complex-more').getBoundingClientRect()
      const hit = [...document.querySelectorAll('button')].filter((b) => !b.closest('.complex-more, aside') && b.offsetParent).filter((b) => { const r = b.getBoundingClientRect(); return r.width > 0 && r.left < c.right && r.right > c.left && r.top < c.bottom && r.bottom > c.top })
      const sheet = document.querySelector('aside').getBoundingClientRect()
      return [hit.map((b) => b.innerText || b.ariaLabel), c.left >= 0 && c.right <= 390 && c.top >= 0, c.bottom <= sheet.top + 1]
    })
    check('390: 小さな窓は重ならない', await over(), [[], true, true])
    if (shots) await page.screenshot({ path: `${shots}/more-m1.png` })
    await press(page, '.complex-more .size', '')
    const card = await inCard(page)
    for (const k of ['偏角と大きさ', '実部と虚部', 'リーマン球']) {
      await press(page, '.complex-more button', k)
      const fits = await page.evaluate(() => [...document.querySelectorAll('.complex-more .bar')].every((b) => b.scrollWidth <= b.clientWidth) && [...document.querySelectorAll('.complex-more .bar button')].every((b) => { const r = b.getBoundingClientRect(); const s = document.querySelector('.complex-more .size').getBoundingClientRect(); return r.height >= 43 && (r.right <= s.left + 1 || r.top >= s.bottom) }))
      check(`390: ${k}`, [await inCard(page), await over(), fits], [card, [[], true, true], true])
      if (shots) await page.screenshot({ path: `${shots}/more-m-${k}.png` })
    }
    check('390: console の誤り', page.errors, [])
    await page.context().close()
  }
  await browser.close()
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
