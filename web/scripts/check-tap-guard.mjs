// 画面全体のタップの守り（文書 24 の ML3・src/lib/tapGuard.ts）の台本。
// 開発サーバーを立ててから: node scripts/check-tap-guard.mjs [URL]（既定 http://localhost:5173/）
// スマホの大きさ（390×844・指）で:
//   1. シートのつまみを動かした直後に、指の下に来たボタン（＋ 式を追加）をタップ → 反応しない（(c)）
//   2. 0.55 秒後に同じボタンをタップ → 反応する
//   3. 押している間に一覧が跳ぶ → 離した所のボタンは反応しない（(a)・(b)）
//   4. ふつうのタップ（サンプル・⚙・‹ 式一覧・式の行・キーボードのキー）→ 反応する。捨てた数が増えない
//   5. 知らせの無い動き（要素が挟まってボタンが下がる）の直後に、動いたボタンをタップ → 反応しない（layout-shift）
// PC の大きさ（1280×860・マウス）で: ふつうのクリックが通る（捨てた数 0）
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'

const url = process.argv[2] ?? 'http://localhost:5173/'
const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
let failures = 0
function ok(name, cond, extra = '') {
  console.log(`${cond ? 'OK' : 'NG'}  ${name}${extra ? `  (${extra})` : ''}`)
  if (!cond) failures++
}

try {
  // ---- スマホ ----
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true })
  const errors = []
  page.on('pageerror', (e) => errors.push(String(e)))
  // ほかの台本の続きにならないよう、保存を消して開く
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('tap-guard-cleared')) {
      localStorage.clear()
      sessionStorage.setItem('tap-guard-cleared', '1')
    }
  })
  await page.goto(url)
  await page.waitForSelector('header.title')
  await page.waitForTimeout(2000)
  assert.ok(await page.evaluate(() => !!window.__tapGuard), 'window.__tapGuard が無い（開発サーバーで開く）')
  // click がどこへ行ったかを、守り（document の捕まえる段）より前の window で記録する
  await page.evaluate(() => {
    window.__clicks = []
    window.__downs = []
    window.addEventListener('pointerdown', (e) => window.__downs.push(`${e.pointerType} ${Math.round(e.clientY)} ${e.target?.tagName}`), true)
    window.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target.closest('button, [role=button], math-field') ?? e.target : null
      window.__clicks.push(el ? `${el.tagName} ${el.getAttribute('aria-label') ?? el.textContent.trim().slice(0, 16)}` : '?')
    }, true)
  })
  const cdp = await page.context().newCDPSession(page)
  const touch = (type, x, y) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] })
  const stats = () => page.evaluate(() => ({ ...window.__tapGuard }))
  const rows = () => page.locator('aside.panel li[data-item-id]').count()
  const center = (sel) => page.evaluate((s) => {
    const el = typeof s === 'string' ? document.querySelector(s) : null
    if (!el) return null
    const r = el.getBoundingClientRect()
    return { x: r.left + r.width / 2, y: r.top + r.height / 2 }
  }, sel)
  const addBtn = 'aside.panel button.add'
  const closeKeyboard = async () => {
    await page.evaluate(() => {
      window.mathVirtualKeyboard.hide()
      document.activeElement?.blur?.()
    })
    await page.waitForTimeout(500)
  }

  // 1. シートのつまみを上へ 120px 動かし、離した直後に「＋ 式を追加」の新しい所をタップ
  const head = await center('header.title .graph-title')
  const before = await center(addBtn)
  const s0 = await stats()
  const rows0 = await rows()
  await touch('touchStart', 30, head.y)
  for (let k = 1; k <= 6; k++) await touch('touchMove', 30, head.y - 20 * k)
  // 止めてから離す（速さを残すとブラウザが「流れを止めるタップ」として次のタップを捨て、試せない）
  for (let k = 0; k < 3; k++) {
    await page.waitForTimeout(40)
    await touch('touchMove', 30, head.y - 120)
  }
  await touch('touchEnd')
  const after = await center(addBtn)
  ok('つまみで一覧が上がった', after.y < before.y - 100, `${Math.round(before.y)} → ${Math.round(after.y)}`)
  const t0 = Date.now()
  await page.touchscreen.tap(after.x, after.y)
  const tapMs = Date.now() - t0
  await page.waitForTimeout(150)
  const s1 = await stats()
  ok('シートを動かした直後のタップは反応しない', (await rows()) === rows0, `行 ${rows0} → ${await rows()}・タップまで ${tapMs}ms 以内`)
  ok('  捨てた理由は (c)', s1.c === s0.c + 1, JSON.stringify(s1.last) + JSON.stringify(await page.evaluate(() => [window.__clicks, window.__downs])))

  // 2. 0.4 秒後のタップは反応する
  await page.waitForTimeout(400)
  const s2 = await stats()
  await page.touchscreen.tap(after.x, after.y)
  await page.waitForTimeout(600)
  ok('0.35 秒より後のタップは反応する（式が増える）', (await rows()) === rows0 + 1, `行 ${await rows()}`)
  const s3 = await stats()
  ok('  捨てた数は増えない', s3.a + s3.b + s3.c === s2.a + s2.b + s2.c)
  await closeKeyboard()

  // 3. 押している間に一覧が跳ぶ（プログラムのスクロール）。離した所のボタンは反応しない
  await page.evaluate(() => {
    // 一覧の下にサンプルの欄を出して、跳ぶ余地を作る
    document.querySelector('aside.panel .panel-body, aside.panel')?.scrollTo?.(0, 0)
  })
  await page.waitForTimeout(400)
  const add2 = await center(addBtn)
  const rows1 = await rows()
  const s4 = await stats()
  const clicks0 = (await page.evaluate(() => window.__clicks.length))
  await touch('touchStart', add2.x, add2.y)
  const jumped = await page.evaluate(() => {
    const btn = document.querySelector('aside.panel button.add')
    let body = btn.parentElement
    while (body && !(body.scrollHeight > body.clientHeight + 40 && getComputedStyle(body).overflowY !== 'visible')) body = body.parentElement
    if (!body) return 0
    const top = body.scrollTop
    body.scrollTop = top + 45
    return body.scrollTop - top
  })
  await page.waitForTimeout(60)
  await touch('touchEnd')
  await page.waitForTimeout(300)
  const s5 = await stats()
  const got = await page.evaluate((n) => window.__clicks.slice(n), clicks0)
  ok('押している間に一覧が跳んだ', jumped > 30, `${jumped}px`)
  ok('  離した所のボタンは反応しない（式が増えない）', (await rows()) === rows1, `click の行き先 ${JSON.stringify(got)}`)
  ok('  (a) か (b) で捨てた', s5.a + s5.b === s4.a + s4.b + (got.length ? 1 : 0), JSON.stringify(s5.last))
  await page.evaluate(() => {
    const btn = document.querySelector('aside.panel button.add')
    let body = btn.parentElement
    while (body && !(body.scrollHeight > body.clientHeight + 40 && getComputedStyle(body).overflowY !== 'visible')) body = body.parentElement
    if (body) body.scrollTop = 0
  })
  await page.waitForTimeout(500)

  // 4. ふつうのタップ
  const s6 = await stats()
  // サンプル（一覧の下の欄。見える所まで動かしてから）
  // 分野の欄は閉じているので、検索で絞ってから押す（入力は click でない）
  await page.fill('aside.panel input[placeholder*="検索"]', 'ガウス関数のグラフ')
  await page.waitForTimeout(400)
  const sampleBtn = page.locator('aside.panel button.chip:visible', { hasText: 'ガウス関数のグラフ' }).first()
  await sampleBtn.scrollIntoViewIfNeeded()
  await page.waitForTimeout(500)
  const box = await sampleBtn.boundingBox()
  const sampleAt = { x: box.x + box.width / 2, y: box.y + box.height / 2 }
  await page.touchscreen.tap(sampleAt.x, sampleAt.y)
  await page.waitForTimeout(1500)
  const hasGauss = await page.evaluate(() => [...document.querySelectorAll('aside.panel math-field')].some((m) => /e\^/.test(m.value ?? '')))
  ok('サンプルのタップは反応する（ガウス関数のグラフの式が入る）', hasGauss)
  await closeKeyboard()
  await page.evaluate(() => document.querySelector('aside.panel li[data-item-id]')?.scrollIntoView({ block: 'center' }))
  await page.waitForTimeout(600)
  // ⚙
  const gear = await center('aside.panel li[data-item-id] [aria-label="式の設定"]')
  await page.touchscreen.tap(gear.x, gear.y)
  await page.waitForTimeout(600)
  const opened = await page.evaluate(() => !!document.querySelector('[id^="row-settings-"]'))
  ok('⚙ のタップは反応する（設定が開く）', opened)
  const back = await center('[id^="row-settings-"] button.settings-back, button.settings-back')
  await page.touchscreen.tap(back.x, back.y)
  await page.waitForTimeout(600)
  ok('「‹ 式一覧」のタップで戻る', await page.evaluate(() => !document.querySelector('[id^="row-settings-"]')))
  // 式の行（入力欄）: キーボードが開く
  await page.waitForTimeout(400)
  const field = await center('aside.panel li[data-item-id] math-field')
  await page.touchscreen.tap(field.x, field.y)
  await page.waitForTimeout(900)
  ok('式の行のタップは反応する（キーボードが開く）', await page.evaluate(() => window.mathVirtualKeyboard.visible), JSON.stringify(field) + JSON.stringify(await page.evaluate(() => [window.__clicks.slice(-2), window.__downs.slice(-2), document.activeElement?.tagName])))
  if (process.env.SHOT) await page.screenshot({ path: process.env.SHOT })
  // キーボードのキー（click でない操作）は邪魔しない
  const keyAt = await page.evaluate(() => {
    const k = [...document.querySelectorAll('#math-keyboard .MLK__keycap')].find((x) => x.textContent.trim() === '7')
    if (!k) return null
    const r = k.getBoundingClientRect()
    return { x: r.left + r.width / 2, y: r.top + r.height / 2 }
  })
  if (keyAt) {
    const v0 = await page.evaluate(() => document.activeElement?.value ?? '')
    await page.touchscreen.tap(keyAt.x, keyAt.y)
    await page.waitForTimeout(300)
    const v1 = await page.evaluate(() => document.activeElement?.value ?? '')
    ok('キーボードのキーは邪魔しない（7 が入る）', v1.length > v0.length && v1.includes('7'), `${v0} → ${v1}`)
  } else ok('キーボードの 7 のキーが見つかる', false)
  await closeKeyboard()
  const s7 = await stats()
  ok('ふつうのタップで捨てた数は増えない', s7.a + s7.b + s7.c === s6.a + s6.b + s6.c, `${JSON.stringify(s6)} → ${JSON.stringify(s7)}`)

  // 5. 知らせの無い動き（一覧の流し直しなど）: 押したボタンが直前に動いていれば (c)（Layout Instability。Chrome）
  await page.evaluate(() => document.querySelector('aside.panel button.add')?.scrollIntoView({ block: 'center' }))
  await page.waitForTimeout(500)
  const rows2 = await rows()
  const s8 = await stats()
  await page.evaluate(() => new Promise((done) => {
    const pad = document.createElement('div')
    pad.id = 'tap-guard-pad'
    pad.style.height = '48px'
    const add = document.querySelector('aside.panel button.add')
    add.parentElement.before(pad)
    requestAnimationFrame(() => requestAnimationFrame(done))
  }))
  const moved = await center(addBtn)
  await page.touchscreen.tap(moved.x, moved.y)
  await page.waitForTimeout(300)
  const s9 = await stats()
  ok('知らせの無い動きの直後に、動いたボタンをタップ → 反応しない', (await rows()) === rows2 && s9.c === s8.c + 1, JSON.stringify(s9.last))
  await page.evaluate(() => document.getElementById('tap-guard-pad')?.remove())
  await page.waitForTimeout(600)
  ok('スマホで例外が出ない', errors.length === 0, errors.join(' / '))
  await page.close()

  // ---- PC（マウス）----
  const pc = await browser.newPage({ viewport: { width: 1280, height: 860 } })
  await pc.goto(url)
  await pc.waitForSelector('header.title')
  await pc.waitForTimeout(1500)
  const n0 = await pc.locator('aside.panel li[data-item-id]').count()
  // 速いクリック（押してすぐ離す・続けて 2 回）
  await pc.click('aside.panel button.add', { delay: 20 })
  await pc.waitForTimeout(300)
  await pc.click('aside.panel button.add', { delay: 20 })
  await pc.waitForTimeout(500)
  ok('PC: クリックで式が増える', (await pc.locator('aside.panel li[data-item-id]').count()) === n0 + 2)
  await pc.click('aside.panel li[data-item-id] [aria-label="式の設定"]')
  await pc.waitForTimeout(400)
  ok('PC: ⚙ のクリックで設定が開く', await pc.evaluate(() => !!document.querySelector('[id^="row-settings-"]')))
  const ps = await pc.evaluate(() => ({ ...window.__tapGuard }))
  ok('PC: 捨てた数 0', ps.a + ps.b + ps.c === 0, JSON.stringify(ps))
  await pc.close()
} finally {
  await browser.close()
}
console.log(failures ? `${failures} 件 NG` : 'tap guard: OK')
process.exit(failures ? 1 : 0)
