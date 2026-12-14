// 開発サーバーを起動し、node scripts/check-keyboard.mjs [URL] で数式キーの回帰を確認する。
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'

const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
try {
  for (const [width, height] of [[320, 650], [390, 844], [1280, 860]]) {
    const touch = width < 560
    const page = await browser.newPage({ viewport: { width, height }, isMobile: touch, hasTouch: touch })
    await page.goto(process.argv[2] ?? 'http://localhost:5173/')
    const field = page.locator('math-field:visible').first()
    const layer = page.locator('.MLK__layer.is-visible')
    const press = key => touch ? key.tap() : key.click()
    const value = () => field.evaluate(f => f.value)
    await field.evaluate(f => {
      f.focus()
      f.value = 'x+1'
      f.select()
      window.mathVirtualKeyboard.show()
    })
    const sin = layer.getByText('sin', { exact: true })
    await press(sin)
    assert.equal(await value(), '\\sin\\left(x+1\\right)')
    const keyboard = await layer.boundingBox()
    const input = await field.boundingBox()
    assert.ok(input.y + input.height <= keyboard.y, '式がキーボードの下に隠れた')

    if (touch) {
      const session = await page.context().newCDPSession(page)
      const send = async (type, target) => {
        const box = target && await target.boundingBox()
        const touchPoints = box ? [{ x: box.x + box.width / 2, y: box.y + box.height / 2 }] : []
        await session.send('Input.dispatchTouchEvent', { type, touchPoints })
      }
      await field.evaluate(f => { f.value = '' })
      await send('touchStart', sin)
      const arc = page.locator('.MLK__variant-panel.is-visible').getByText('arcsin', { exact: true })
      await arc.waitFor()
      await send('touchMove', arc)
      await send('touchMove', sin)
      await send('touchEnd')
      assert.equal(await value(), '', '元のキーに戻して離すとキャンセル')
      await send('touchStart', sin)
      await arc.waitFor()
      await send('touchMove', arc)
      await send('touchEnd')
      assert.match(await value(), /^\\arcsin\\left\(/)
      const erase = layer.locator('.MLK__row').nth(3).locator(':scope > div').last()
      assert.ok(await erase.locator('use').count())
      const before = await erase.boundingBox()
      await press(layer.getByText('記号へ ▶'))
      assert.deepEqual(await erase.boundingBox(), before)
      await press(layer.getByText('◀ 数字へ'))
    }
    // 数字の列が、関数や操作ボタンの幅に左右されないこと。
    const left = async digit => (await layer.getByText(digit, { exact: true }).first().boundingBox()).x
    for (const digit of ['4', '1', '0']) {
      assert.ok(Math.abs(await left('7') - await left(digit)) < 1, digit + ' の列がずれた')
    }
    for (const [tab, title] of [['calc', '集合'], ['matrix', '演算'], ['special', 'その他']]) {
      await press(layer.locator('[data-layer^="' + tab + '-"]').first())
      await press(layer.getByText('▾'))
      assert.deepEqual(await layer.boundingBox(), keyboard)
      await press(layer.getByText(title, { exact: true }))
      assert.deepEqual(await layer.boundingBox(), keyboard)
      assert.ok((await layer.getAttribute('id')).startsWith(tab + '-'))
      assert.ok(await layer.getByText(title + ' ▾').isVisible())
    }
    console.log(width, 'OK')
    await page.close()
  }
} finally {
  await browser.close()
}
