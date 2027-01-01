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
    // ǀ の入った名前は、計算エンジンの中だけで使う（℘ の値と微分。打つ記法は \wp_{\Lambda}(z)）
    .filter(group => !group.every(name => name.includes('ǀ')))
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
    const source = page.locator('.source-toggle').first()
    const sourceBox = await source.boundingBox()
    await press(source)
    assert.deepEqual(await source.boundingBox(), sourceBox, 'ソース切り替えでボタンが動いた')
    await press(source)
    const editorKeys = () => layer.locator('.MLK__row:last-child > div').evaluateAll(keys =>
      keys.slice(-4).flatMap(key => {
        const { x, y, width, height } = key.getBoundingClientRect()
        return [x, y, width, height]
      }))
    await field.evaluate(f => {
      f.focus()
      f.value = 'x+1'
      f.select()
      window.mathVirtualKeyboard.show()
    })
    const sin = layer.getByText('sin', { exact: true })
    const font = key => key.evaluate(el => getComputedStyle(el).fontFamily.split(',')[0])
    assert.equal(await font(sin), 'KaTeX_Main')
    await press(sin)
    if (width === 320) checkFunctions(await page.evaluate(() => window.mathVirtualKeyboard.layouts))
    assert.equal(await value(), '\\sin\\left(x+1\\right)')
    const keyboard = await layer.boundingBox()
    const positions = await editorKeys()
    const checkPosition = async () => {
      const actual = await editorKeys()
      assert.equal(actual.length, 16)
      assert.ok(actual.every((v, i) => Math.abs(v - positions[i]) < 0.1), '共通の編集キーが動いた')
    }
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
      assert.equal(await font(arc), await font(sin))
      assert.ok(await arc.evaluate(el => {
        const range = document.createRange()
        range.selectNodeContents(el)
        return range.getBoundingClientRect().width <= el.clientWidth - 2
      }), '長押し候補が枠からはみ出した')
      await send('touchMove', arc)
      await send('touchMove', sin)
      await send('touchEnd')
      assert.equal(await value(), '', '元のキーに戻して離すとキャンセル')
      await send('touchStart', sin)
      await arc.waitFor()
      await send('touchMove', arc)
      await send('touchEnd')
      assert.match(await value(), /^\\arcsin\\left\(/)
      const erase = layer.locator('.MLK__row').last().locator(':scope > div').last()
      assert.ok(await erase.locator('use').count())
      const before = await erase.boundingBox()
      await press(layer.getByText('記号へ ▶'))
      assert.deepEqual(await erase.boundingBox(), before)
      await checkPosition()
      await press(layer.getByText('◀ 数字へ'))
    }
    // 数字の列が、関数や操作ボタンの幅に左右されないこと。
    const left = async digit => (await layer.getByText(digit, { exact: true }).first().boundingBox()).x
    for (const digit of ['4', '1', '0']) {
      assert.ok(Math.abs(await left('7') - await left(digit)) < 1, digit + ' の列がずれた')
    }
    const square = layer.locator('[data-keycap-value="#@^{2}"]')
    assert.equal(await square.locator('.ML__mathit').first().textContent(), 'x')
    await field.evaluate(f => { f.value = 'y'; f.position = f.lastOffset })
    await press(square)
    assert.equal((await value()).replace(/[{}]/g, ''), 'y^2')
    await press(layer.getByText('変数', { exact: true }).first())
    await checkPosition()
    for (const [tab, title] of [['calc', '集合'], ['matrix', '演算'], ['special', 'その他']]) {
      await press(layer.locator('[data-layer^="' + tab + '-"]').first())
      await press(layer.getByText('▾'))
      assert.deepEqual(await layer.boundingBox(), keyboard)
      await checkPosition()
      if (tab === 'calc') {
        await press(layer.getByText('積分', { exact: true }))
        const integrals = layer.locator('.integral-key')
        assert.equal(await integrals.count(), 2)
        const [bounded, plain] = await integrals.evaluateAll(keys => keys.map(el => ({
          size: getComputedStyle(el).fontSize, text: el.textContent, insert: el.dataset.keycapValue,
        })))
        assert.equal(bounded.size, plain.size)
        assert.equal(plain.text.trim(), '∫')
        assert.ok(plain.insert.endsWith('dx'))
        const definitions = layer.locator('.MLK__row').nth(2).locator(':scope > div').filter({ hasText: '=' })
        assert.equal(await definitions.count(), 2)
        for (const key of await definitions.all()) {
          assert.ok(await key.evaluate(el => {
            const box = el.getBoundingClientRect()
            const formula = el.querySelector('.ML__latex').getBoundingClientRect()
            return Math.abs(formula.left + formula.right - box.left - box.right) < 2 &&
              Math.abs(formula.top + formula.bottom - box.top - box.bottom) < 2
          }), '定義キーの数式が中央にない')
        }
        await press(layer.getByText('▾'))
        await press(layer.getByText('方程式', { exact: true }))
        const prime = layer.locator('.MLK__row').first().locator('.ML__msubsup')
        assert.ok(await prime.count())
        // 数論のキーは「数論」の頁
        await press(layer.getByText('▾'))
        await press(layer.getByText('数論', { exact: true }))
        const phi = layer.locator('[data-keycap-value*="totient"] .ML__mathit')
        assert.ok(await phi.count())
        const japanese = layer.locator('.jp-label').filter({ hasText: '素数?' })
        assert.ok(await japanese.evaluate(el => parseFloat(getComputedStyle(el).fontSize) <= 16))
        await press(layer.getByText('▾'))
      }
      await press(layer.getByText(title, { exact: true }))
      await checkPosition()
      assert.deepEqual(await layer.boundingBox(), keyboard)
      assert.ok((await layer.getAttribute('id')).startsWith(tab + '-'))
      assert.ok(await layer.getByText(title + ' ▾').isVisible())
      if (tab === 'calc') {
        assert.deepEqual(await layer.locator('.indexed-op.both').allTextContents(), ['⋃', '⋂'])
        assert.ok(await layer.getByText('∩', { exact: true }).isVisible())
      }
    }
    await press(layer.getByText('abc', { exact: true }).first())
    await checkPosition()
    // ページ名は名前と番号の 2 段（mathSetup.ts の nav）。どちらも枠に収まる
    const pageName = layer.locator('.page-name')
    assert.equal(await pageName.locator('.page-title').textContent(), 'abc')
    assert.match(await pageName.locator('.page-count').textContent(), /^1\/\d+$/)
    assert.ok(await pageName.evaluate(el => [el, ...el.children].every(c => c.scrollWidth <= el.clientWidth + 1) && el.scrollHeight <= el.clientHeight + 1), 'ページ名が枠からはみ出した')
    await press(pageName)
    await checkPosition()
    await press(layer.getByText('目次', { exact: true }))
    for (const letter of ['a', 'A']) {
      await field.evaluate(f => { f.value = '' })
      if (letter === 'A') await press(layer.locator('.MLK__row').getByText('ABC', { exact: true }))
      await press(layer.locator('[data-keycap-value="' + letter + '"]').first())
      await press(layer.locator('[data-keycap-value="#@_{#?}"]'))
      await press(layer.locator('[data-keycap-value="1"]').first())
      assert.equal((await value()).replace(/[{}]/g, ''), letter + '_1')
    }
    await press(layer.getByText('f(x)', { exact: true }).first())
    await field.evaluate(f => { f.value = '' })
    await checkPosition()
    const newton = layer.getByText('newton', { exact: true })
    assert.ok(await newton.evaluate(el => parseFloat(getComputedStyle(el).fontSize) >= 18))
    await press(newton)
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
    await field.evaluate(f => { f.value = '' })
    await press(layer.locator('[data-layer^="matrix-"]').first())
    await press(layer.getByText('▾'))
    await press(layer.getByText('雛形', { exact: true }))
    await press(layer.getByText('(⋮⋮)', { exact: true }))
    const addRow = page.locator('.matrix-bar button').first()
    await addRow.waitFor()
    const settle = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => done()))))
    await settle()
    const start = await addRow.boundingBox()
    assert.ok(start.y + start.height <= keyboard.y, '行列のボタンが隠れた')
    for (let rows = 3; rows <= 6; rows++) {
      await press(addRow)
      await settle()
      assert.equal((await page.locator('.matrix-bar .size').innerText()).trim(), rows + ' × 2')
      const box = await addRow.boundingBox()
      assert.ok(Math.abs(box.y - start.y) < 1 && box.x === start.x, '行を追加するとボタンが動いた')
    }
    await field.evaluate(f => {
      f.value = ''
      f.insert('a=1')
    })
    const modes = page.locator('.param .modes button')
    await modes.first().waitFor()
    await press(layer.locator('.MLK__row:last-child > div').nth(-2))
    const controls = () => page.locator('.param .modes button, .param .bounds math-field').evaluateAll(
      nodes => nodes.map(el => [el.getBoundingClientRect().x, el.getBoundingClientRect().y]))
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.app')).getPropertyValue('--keyboard-h').trim() === '0px')
    if (touch) {
      // MathLive が focusin の 300ms 後に再表示する場合も検出する。
      await page.waitForTimeout(400)
      assert.equal(await page.evaluate(() => window.mathVirtualKeyboard.visible), false)
    }
    await modes.first().scrollIntoViewIfNeeded()
    const fixed = await controls()
    assert.equal(fixed.length, 4)
    assert.equal((await source.boundingBox()).x, sourceBox.x)
    for (const index of [0, 1, 1]) {
      const button = modes.nth(index)
      const state = await button.getAttribute('aria-pressed')
      await press(button)
      assert.notEqual(await button.getAttribute('aria-pressed'), state)
      assert.deepEqual(await controls(), fixed, 'モード切り替えでボタンや範囲の入力欄が動いた')
    }
    console.log(width, 'OK')
    await page.close()
  }
} finally {
  await browser.close()
}
