// 開発サーバーを起動し、node scripts/check-keyboard.mjs [URL] で数式キーの回帰を確認する。
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { latexToText } from '../src/lib/latex.ts'
import { chromium } from 'playwright-core'

// 計算エンジンの関数表と、長押し候補を含む実際のキーを照合する。
function checkFunctions(layouts) {
  const names = new Set()
  function visit(key) {
    if (Array.isArray(key.variants)) key.variants.forEach(visit)
    const latex = typeof key === 'string' ? key : key.insert ?? key.latex
    if (!latex) return
    let expr
    try {
      expr = latexToText(latex.replaceAll('#?', '1').replaceAll('#0', 'x').replaceAll('#@', 'x'))
    } catch {
      return // 単独では式にならない記号
    }
    for (const name of expr.match(/[a-zA-Z0-9]+/g) ?? []) names.add(name)
    if (expr === 'surd(x,3)') names.add('cbrt') // ∛ は解析後の cbrt と同じ式
  }
  for (const layout of layouts) {
    for (const layer of layout.layers ?? [layout]) layer.rows.flat().forEach(visit)
  }
  const source = readFileSync(new URL('../../core/src/functions.rs', import.meta.url), 'utf8')
  const groups = [...source.matchAll(/Func::\w+,\s*&\[("[^\]]+)\]/g)].map(m => JSON.parse('[' + m[1] + ']'))
  assert.ok(groups.length >= 100, '関数表を読み取れません')
  assert.deepEqual(groups.filter(group => !group.some(name => names.has(name))), [], 'キーボードにない関数')
}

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
    if (width === 320) checkFunctions(await page.evaluate(() => window.mathVirtualKeyboard.layouts))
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
    await press(layer.getByText('abc', { exact: true }).first())
    for (const letter of ['a', 'A']) {
      await field.evaluate(f => { f.value = '' })
      if (letter === 'A') await press(layer.locator('.MLK__row').getByText('ABC', { exact: true }))
      await press(layer.locator('[data-keycap-value="' + letter + '"]').first())
      await press(layer.getByText('x₂', { exact: true }))
      await press(layer.locator('[data-keycap-value="1"]').first())
      assert.equal((await value()).replace(/[{}]/g, ''), letter + '_1')
    }
    await press(layer.getByText('f(x)', { exact: true }).first())
    await field.evaluate(f => { f.value = '' })
    await press(layer.getByText('newton', { exact: true }))
    await press(layer.locator('[data-keycap-value="f"]'))
    await press(layer.getByText('⇥'))
    await page.keyboard.type('20')
    assert.ok((await value()).includes('newton') && (await value()).includes('(f,20'))
    assert.equal(latexToText(await value()).replaceAll(' ', ''), '@newton(f,20)')
    await press(layer.getByText('⇥'))
    assert.ok(await field.evaluate(f => document.activeElement === f))
    await press(layer.getByText('基本 ▾'))
    await press(layer.getByText('反復', { exact: true }))
    assert.deepEqual(await layer.boundingBox(), keyboard)
    assert.ok(await layer.getByText('iterate', { exact: true }).isVisible())
    console.log(width, 'OK')
    await page.close()
  }
} finally {
  await browser.close()
}
