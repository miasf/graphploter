// 開発サーバーを起動し、node scripts/check-sheet.mjs [URL] で、スマホの式のシートが動くきっかけ（文書 24 の ML2・D2）を確かめる。
//
// D2: シートの上端が動くのは (1) つまみを動かした・タップした時 と (2) 数式キーボードの開閉 だけ。キーボードを開いた時・閉じた時の
// 高さを別々に覚え、毎回同じ所に止まる。⚙（設定・式の設定）・キーボードのタブ・説明の出入り・グラフのタップでは動かない。
// グラフのタップではキーボードを閉じない（閉じるのは閉じるキー・つまみ）。
//
// 確かめること（390×844・指）:
// 1. キーボード無しで、設定・式の設定の開閉・グラフのタップの前後でシートの上端が同じ（0 px）。設定のカードはシートと同じ所
// 2. キーボードの開閉を 5 回（閉じるキー）。開いた時・閉じた時の上端が毎回同じ
// 3. キーボードを出したまま、設定・式の設定の開閉・キーボードのタブの切り替え・説明（誤りの文）の出入り・グラフのタップで、
//    上端が同じでキーボードも閉じない（前は約 0.45 秒後にキーボードが閉じ、シートと設定のカードが 306 px 下へ跳んだ）。
//    グラフのタップの後も入力欄にフォーカスが残り、キーで打てる。設定を開いて閉じた後のキーは、元の入力欄に入る
// 4. つまみで動かした高さ（開いた時・閉じた時）が、キーボードの開閉の後も戻る。キーボードのままつまみをタップすると、閉じるだけ
// 5. PC（1280×800・マウス）では、グラフを押すと今までどおり入力欄から外れる
// 6. 設定のカードの表示範囲の欄に a を書き、「a のスライダーを追加」を押す前後で、シートの上端とカードの上端が同じ（文書 20 の D9）
//
// 配置が動いた直後の操作は画面全体のタップの守り（ML3）が捨てるので、操作の前に落ち着くのを待つ（settle）
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'

const url = process.argv[2] ?? 'http://localhost:5173/'
const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})

try {
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true })
  const errors = []
  page.on('pageerror', (e) => errors.push(String(e)))
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('check-sheet-cleared')) {
      localStorage.clear()
      sessionStorage.setItem('check-sheet-cleared', '1')
    }
  })
  await page.goto(url)
  await page.locator('main.viewer canvas').waitFor()
  await page.waitForFunction(() => !!window.__viewer && !!window.mathVirtualKeyboard)
  const session = await page.context().newCDPSession(page)

  /** シートの上端・設定のカード・キーボード・フォーカス */
  const state = () => page.evaluate(() => {
    const panel = document.querySelector('aside.panel').getBoundingClientRect()
    const card = document.querySelector('.settings-card')?.getBoundingClientRect()
    const kbH = parseFloat(getComputedStyle(document.querySelector('.app')).getPropertyValue('--keyboard-h'))
    return {
      top: Math.round(panel.top * 10) / 10,
      card: card ? [Math.round(card.top * 10) / 10, Math.round(card.bottom * 10) / 10] : null,
      kb: window.mathVirtualKeyboard.visible,
      kbH,
      kbTop: innerHeight - kbH,
      focus: document.activeElement?.tagName,
    }
  })
  /** 上端が数コマ動かなくなるまで待ち、さらに守り（ML3）の 0.35 秒とキーボードが閉じる 0.3 秒より長く待つ */
  const settle = async () => {
    let last = null
    for (let same = 0, i = 0; same < 4 && i < 80; i++) {
      await page.waitForTimeout(50)
      const now = JSON.stringify(await state())
      same = now === last ? same + 1 : 0
      last = now
    }
    await page.waitForTimeout(800)
    return state()
  }
  const tapBox = async (box) => page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2)
  const tap = async (locator) => tapBox(await locator.boundingBox())
  const field = page.locator('aside.panel .panel-body math-field').first()
  const openKeyboard = async () => {
    await tap(page.locator('aside.panel .panel-body .tap-cover:visible, aside.panel .panel-body math-field:visible').first())
    await page.waitForFunction(() => window.mathVirtualKeyboard.visible)
    return settle()
  }
  const layer = page.locator('#math-keyboard .MLK__layer.is-visible')
  const closeKey = async () => {
    await tap(layer.locator('[data-command=\'["hideVirtualKeyboard"]\']'))
    await page.waitForFunction(() => !window.mathVirtualKeyboard.visible)
    return settle()
  }
  const touch = (type, x, y) => session.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] })
  /** つまみを dy だけドラッグする（止めてから離す） */
  const dragSheet = async (dy) => {
    const grip = await page.locator('header.title .grip').boundingBox()
    const x = grip.x + grip.width / 2
    const y = grip.y + 6
    await touch('touchStart', x, y)
    for (let i = 1; i <= 6; i++) await touch('touchMove', x, y + (dy * i) / 6)
    for (let i = 0; i < 3; i++) {
      await page.waitForTimeout(40)
      await touch('touchMove', x, y + dy)
    }
    await touch('touchEnd')
    return settle()
  }
  const tapGrip = async () => {
    await tap(page.locator('header.title .grip'))
    return settle()
  }
  /** グラフの見えている所（シートより上）の真ん中あたりをタップ */
  const tapGraph = async () => {
    const top = (await state()).top
    await page.touchscreen.tap(195 + 30, top * 0.55)
    return settle()
  }
  const same = (label, before, after) => {
    assert.equal(after.top, before.top, `${label}: シートの上端が動いた（${before.top} → ${after.top}）`)
    assert.equal(after.kb, before.kb, `${label}: キーボードが${before.kb ? '閉じた' : '開いた'}`)
    assert.equal(after.kbH, before.kbH, `${label}: キーボードの高さが変わった（${before.kbH} → ${after.kbH}）`)
    console.log(`  ${label}: 上端 ${after.top}`)
  }
  /** 設定のカードはシートと同じ所（上端がシートの上端・下端がキーボードの上端） */
  const cardInSheet = (label, s) => {
    assert.ok(s.card, `${label}: 設定のカードが無い`)
    assert.ok(Math.abs(s.card[0] - s.top) <= 1 && Math.abs(s.card[1] - s.kbTop) <= 1, `${label}: 設定のカード ${s.card} がシート（${s.top}〜${s.kbTop}）と違う`)
  }
  const settingsButton = page.getByRole('button', { name: '設定', exact: true })
  const rowGear = page.locator('aside.panel button[aria-label="式の設定"]').first()

  /** 設定・式の設定の開閉・グラフのタップで動かない */
  const stillThroughPanels = async (tag) => {
    let before = await settle()
    await tap(settingsButton)
    await page.locator('.settings-card').waitFor()
    let s = await settle()
    same(`${tag}設定を開いた`, before, s)
    cardInSheet(`${tag}設定を開いた`, s)
    await tap(page.locator('.settings-card .cat').nth(3))
    s = await settle()
    same(`${tag}設定の項目を選んだ`, before, s)
    cardInSheet(`${tag}設定の項目を選んだ`, s)
    await tap(page.locator('.settings-card .close'))
    s = await settle()
    same(`${tag}設定を閉じた`, before, s)
    await tap(rowGear)
    await page.locator('.row-settings').waitFor()
    s = await settle()
    same(`${tag}式の設定を開いた`, before, s)
    for (const name of ['格子線', '回転', '見た目']) {
      const t = page.locator('.row-settings [role=tab]', { hasText: name })
      if (await t.isDisabled()) continue
      await tap(t)
      same(`${tag}式の設定の「${name}」`, before, await settle())
    }
    await tap(page.locator('.row-settings .settings-back'))
    s = await settle()
    same(`${tag}式の設定を閉じた`, before, s)
    s = await tapGraph()
    same(`${tag}グラフをタップした`, before, s)
    return s
  }

  // 初めの式を書く（空の行には ⚙ が無い）
  await openKeyboard()
  await field.evaluate((f) => f.insert('z=x^2-y^2'))
  await rowGear.waitFor()
  await closeKey()

  // 1. キーボード無し
  console.log('1. キーボード無し')
  const closed0 = await settle()
  assert.equal(closed0.kb, false)
  await stillThroughPanels('')

  // 2. キーボードの開閉を 5 回
  console.log('2. キーボードの開閉を 5 回')
  const open0 = await openKeyboard()
  assert.ok(open0.top < closed0.top || open0.top === closed0.top, `開いた時の上端 ${open0.top}`)
  assert.equal((await closeKey()).top, closed0.top)
  for (let i = 0; i < 5; i++) {
    const o = await openKeyboard()
    assert.equal(o.top, open0.top, `${i + 1} 回目に開いた時の上端が違う（${open0.top} → ${o.top}）`)
    const c = await closeKey()
    assert.equal(c.top, closed0.top, `${i + 1} 回目に閉じた時の上端が違う（${closed0.top} → ${c.top}）`)
  }
  console.log(`  開いた時 ${open0.top}・閉じた時 ${closed0.top}（5 回とも同じ）`)

  // 3. キーボードを出したまま
  console.log('3. キーボードのまま')
  await openKeyboard()
  await stillThroughPanels('キーボードのまま')
  {
    // 入力欄を編集している間のグラフのタップ: フォーカスが残る（⚙ の後はボタンにフォーカスがあるので、入力欄を押し直す）
    const before = await state()
    await tap(page.locator('aside.panel .panel-body .tap-cover:visible').first())
    const editing = await settle()
    same('入力欄を押し直した', before, editing)
    assert.equal(editing.focus, 'MATH-FIELD')
    const s = await tapGraph()
    same('入力欄を編集中にグラフをタップした', before, s)
    assert.equal(s.focus, 'MATH-FIELD', 'グラフのタップで入力欄からフォーカスが外れた')
  }
  {
    // グラフのタップの後もキーで打てる
    const before = await field.evaluate((f) => f.value)
    await tap(layer.locator('.MLK__keycap', { hasText: /^7$/ }).first())
    await page.waitForTimeout(200)
    const after = await field.evaluate((f) => f.value)
    assert.notEqual(after, before, 'グラフのタップの後にキーで打てない')
    await page.evaluate(() => document.querySelector('aside.panel .panel-body math-field').executeCommand('deleteBackward'))
  }
  for (const hold of [0, 150]) {
    // 設定を開いて閉じる（フォーカスは入力欄から外れる）。キーは元の入力欄に 1 回だけ入る
    // （速いタップ: MathLive が入力欄をキーボードにつなぐ 60 ms より前に離す・ゆっくり: つないだ後に離す）
    const before = await state()
    await tap(settingsButton)
    await page.locator('.settings-card').waitFor()
    await settle()
    await tap(page.locator('.settings-card .close'))
    const s = await settle()
    same('設定を開いて閉じた', before, s)
    assert.notEqual(s.focus, 'MATH-FIELD')
    const value = await field.evaluate((f) => f.value)
    const key = await layer.locator('.MLK__keycap', { hasText: /^7$/ }).first().boundingBox()
    await touch('touchStart', key.x + key.width / 2, key.y + key.height / 2)
    if (hold) await page.waitForTimeout(hold)
    await touch('touchEnd')
    await page.waitForTimeout(300)
    const typed = await field.evaluate((f) => f.value)
    assert.equal(typed.split('7').length - value.split('7').length, 1, `設定を閉じた後のキー（${hold} ms 押す）が入力欄に 1 回入らない（${value} → ${typed}）`)
    await field.evaluate((f) => f.executeCommand('deleteBackward'))
    console.log(`  設定を閉じた後のキー（${hold} ms 押す）: ${value} → ${typed}`)
    await settle()
  }
  {
    // キーボードのタブ（どのタブでも上端と高さが同じ）
    const before = await settle()
    for (const name of ['変数', 'f(x)', '∑∫∈', '行列', '特殊', 'abc', '123', '行列', '変数', '123']) {
      await tap(layer.locator('.MLK__toolbar .layer-switch', { hasText: name }))
      same(`キーボードのタブ「${name}」`, before, await settle())
    }
    await settle()
  }
  {
    // 説明（誤りの文）の出入り
    const before = await settle()
    const errorsBefore = await page.locator('aside.panel p.error').count()
    await field.evaluate((f) => f.insert('+'))
    await page.locator('aside.panel p.error').nth(errorsBefore).waitFor({ timeout: 5000 })
    same('誤りの文が出た', before, await settle())
    await field.evaluate((f) => f.executeCommand('deleteBackward'))
    await page.waitForFunction((n) => document.querySelectorAll('aside.panel p.error').length === n, errorsBefore, { timeout: 5000 })
    same('誤りの文が消えた', before, await settle())
  }
  {
    // つまみのタップは、キーボードを閉じるだけ（閉じた時の高さへ）
    const s = await tapGrip()
    assert.equal(s.kb, false, 'つまみのタップでキーボードが閉じない')
    assert.equal(s.top, closed0.top, `つまみのタップで閉じた時の上端（${closed0.top}）に戻らない（${s.top}）`)
  }

  // 4. つまみで動かした高さを覚える
  console.log('4. つまみで動かした高さ')
  {
    let o = await openKeyboard()
    assert.equal(o.top, open0.top)
    const open1 = await dragSheet(-80)
    assert.ok(open1.kb && open1.top < open0.top - 60, `キーボードのままつまみで上げられない（${open0.top} → ${open1.top}）`)
    assert.equal((await closeKey()).top, closed0.top, 'キーボードのまま動かした高さが、閉じた時の高さに残った')
    const closed1 = await dragSheet(90)
    assert.ok(closed1.top > closed0.top + 70, `つまみで下げられない（${closed0.top} → ${closed1.top}）`)
    for (let i = 0; i < 3; i++) {
      o = await openKeyboard()
      assert.equal(o.top, open1.top, `${i + 1} 回目: つまみで動かした開いた時の高さに戻らない（${open1.top} → ${o.top}）`)
      const c = await closeKey()
      assert.equal(c.top, closed1.top, `${i + 1} 回目: つまみで動かした閉じた時の高さに戻らない（${closed1.top} → ${c.top}）`)
    }
    console.log(`  開いた時 ${open1.top}・閉じた時 ${closed1.top}（3 回とも同じ）`)
    // 閉じた時の高さで、設定のカードがシートより低くならない（つまみだけに縮めても使える高さ）
    await tapGrip()
    const tiny = await settle()
    await tap(settingsButton)
    await page.locator('.settings-card').waitFor()
    const s = await settle()
    assert.equal(s.top, tiny.top, 'つまみだけのシートで設定を開くと上端が動いた')
    assert.ok(s.card[1] - s.card[0] >= 170, `つまみだけのシートで設定のカードが低い（${s.card}）`)
    await tap(page.locator('.settings-card .close'))
    await settle()
  }
  // 6. 数の欄にパラメータを書く（文書 20 の D9）: 設定のカードの表示範囲の欄に a を書いて「a のスライダーを追加」を押す前後で、
  //    シートの上端もカードの上端も動かない（欄の下の 1 行・ボタンの出入りで、シートもカードも動かさない）
  console.log('6. 数の欄にパラメータ')
  {
    await tap(settingsButton)
    await page.locator('.settings-card').waitFor()
    await settle()
    // 前に開いた項目が残っていることがあるので、表示範囲の欄が無ければ一覧へ戻ってから選ぶ
    if (!(await page.locator('.settings-card .ranges').count())) {
      if (await page.locator('.settings-card button.back').count()) {
        await tap(page.locator('.settings-card button.back'))
        await settle()
      }
      // つまみだけに縮めたシート（4 の終わり）では、項目の一覧は送らないと見えない（送るのは押す前の利用者の操作）
      const cat = page.locator('.settings-card .cat', { hasText: '表示範囲' })
      await cat.scrollIntoViewIfNeeded()
      await settle()
      await tap(cat)
    }
    await settle()
    const xmax = page.locator('.settings-card .ranges math-field[aria-label="x の最大値"]')
    await xmax.waitFor({ timeout: 8000 }).catch(async (e) => {
      console.log('表示範囲の欄が出ない:', JSON.stringify(await page.evaluate(() => document.querySelector('.settings-card')?.innerText.slice(0, 200))), JSON.stringify(await state()))
      await page.screenshot({ path: process.env.CHECK_SHEET_SHOT ?? 'check-sheet-fail.png' })
      throw e
    })
    const before = await settle()
    await xmax.evaluate((mf) => {
      mf.focus()
      mf.value = 'a'
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    })
    await page.waitForTimeout(300)
    await xmax.evaluate((mf) => mf.blur())
    const kbOpen = (await state()).kb
    if (kbOpen) await closeKey()
    const button = page.locator('.settings-card .field-line.error button', { hasText: 'a のスライダーを追加' })
    await button.waitFor()
    await button.scrollIntoViewIfNeeded()
    const written = await settle()
    assert.equal(written.top, before.top, `a を書いて、シートの上端が動いた（${before.top} → ${written.top}）`)
    assert.equal(written.card[0], before.card[0], `a を書いて、カードの上端が動いた（${before.card[0]} → ${written.card[0]}）`)
    await tap(button)
    const added = await settle()
    assert.equal(added.top, before.top, `「a のスライダーを追加」で、シートの上端が動いた（${before.top} → ${added.top}）`)
    assert.equal(added.card[0], before.card[0], `「a のスライダーを追加」で、カードの上端が動いた（${before.card[0]} → ${added.card[0]}）`)
    assert.equal(await page.locator('input[type="range"][aria-label="a の値"]').count(), 1, 'a のスライダーが足されていない')
    console.log(`  シートの上端 ${before.top}・カードの上端 ${before.card[0]}（書く前・書いた後・ボタンの後で同じ）`)
    await tap(page.locator('.settings-card .close'))
    await settle()
  }
  assert.deepEqual(errors, [])
  await page.close()

  // 5. PC（マウス）は今までどおり: グラフを押すと入力欄から外れる
  console.log('5. PC')
  {
    const pc = await browser.newPage({ viewport: { width: 1280, height: 800 } })
    await pc.goto(url)
    await pc.locator('main.viewer canvas').waitFor()
    await pc.waitForTimeout(1000)
    await pc.locator('aside.panel .panel-body math-field').first().click()
    await pc.waitForTimeout(300)
    assert.equal(await pc.evaluate(() => document.activeElement?.tagName), 'MATH-FIELD')
    const box = await pc.locator('main.viewer').boundingBox()
    await pc.mouse.click(box.x + box.width * 0.6, box.y + box.height * 0.5)
    await pc.waitForTimeout(300)
    assert.notEqual(await pc.evaluate(() => document.activeElement?.tagName), 'MATH-FIELD', 'PC でグラフを押しても入力欄から外れない')
    await pc.close()
  }
  console.log('check-sheet OK')
} finally {
  await browser.close()
}
