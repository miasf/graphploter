// 世界の向きを巡る・探す・覚える（src/lib/NdTour.svelte）と、複素の札の［本体と同じ向き］を、Chrome で実際に操作して確かめる。
//
//   node scripts/check-nd-tour.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 欄を開く・▶ の前後で、普段見えるボタンの位置と数が変わらない。巡っても式・視点・範囲が変わらない。止めた所から続く。
// 名前を付けて呼び出す・元の画面に戻す・元に戻す・開き直しで、世界の回転がちょうど同じ。幅 390 ではみ出さない。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const failures = []
const check = (name, got, want = true) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
}
async function open(browser, viewport) {
  const page = await (await browser.newContext({ viewport })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await ready(page)
  return page
}
async function ready(page) {
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside li.item math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(200)
  await page.evaluate(() => { [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click(); document.activeElement?.blur() })
  await page.waitForTimeout(500)
}
/** 保存する状態（JSON の形をそろえる） */
const saved = (page) => page.evaluate(() => {
  window.dispatchEvent(new Event('pagehide'))
  const id = localStorage.getItem('graphploter:current')
  return JSON.parse(Object.entries(localStorage).find(([k, v]) => id && k.includes(id) && v.includes('"items"'))[1])
})
const view = async (page) => (await saved(page)).ndView
/** 見方のほか（式・範囲・空間） */
const rest = async (page) => { const s = await saved(page); return [s.items.map((i) => i.latex), s.domain, s.space] }
const camera = (page) => page.evaluate(() => window.__viewer.camera.position.toArray().map((v) => +v.toFixed(9)))
const inTour = (page, text) => page.locator('.nd-tour button', { hasText: text }).first().click()
const play = (page) => page.locator('.nd-tour button.play').click()
const say = (page) => page.locator('.nd-tour .text').textContent()
const stopped = (page) => page.waitForFunction(() => /^(世界の向きを巡る|向きを探す)$/.test(document.querySelector('.nd-tour .play').getAttribute('aria-label')) && !document.querySelector('.nd-tour .play').disabled, null, { timeout: 30000 })
const openTour = async (page) => {
  await page.locator('.nd-menu .arrow').click()
  await page.locator('.nd-menu button', { hasText: '向きを巡る' }).click()
}
const dims = async (page, n) => {
  await page.locator('.nd-menu .arrow').click()
  await page.locator('.nd-menu .item', { hasText: `${n}D` }).first().click()
  await page.waitForTimeout(1200)
}
/** 欄の外の、見えているボタンと位置 */
const buttons = (page) => page.evaluate(() => [...document.querySelectorAll('.mode-toggle, .nd-menu .arrow, .nd-look button, .nd-look select, .nd-look input')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top), Math.round(r.width)] }))
const places = (page) => page.evaluate(() => [...document.querySelectorAll('.nd-tour > .line')].map((e) => Math.round(e.getBoundingClientRect().top)))
const shot = async (page, name) => { if (shots) await page.screenshot({ path: `${shots}/${name}.png` }) }

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  try {
    const page = await open(browser, { width: 1280, height: 820 })
    // z² のグラフ (z, z²)。u・v は 0〜2π なので、3 だけずらして原点のまわりを描く
    await type(page, '(u-3,v-3,(u-3)^2-(v-3)^2,2(u-3)(v-3))')
    await dims(page, 4)
    // 前から回してある世界に戻れるか
    await page.locator('.nd-turn input[type=range]').evaluate((e) => { e.value = '20'; e.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(900)
    const [first, others, eye, seen] = [await view(page), await rest(page), await camera(page), await buttons(page)]
    check('世界の xw を 20°', first.turn, { '0.3': 20 })
    await openTour(page)
    check('欄を開いても、ほかのボタンは同じ所', await buttons(page), seen)
    const still = await places(page)

    await play(page)
    await page.waitForTimeout(3000)
    check('巡っている', (await page.locator('.nd-tour .play').getAttribute('aria-label')) === '世界の巡りを止める')
    check('動いている間も、ボタンは同じ所', [await places(page), await buttons(page)], [still, seen])
    await play(page)
    await page.waitForTimeout(900)
    const paused = await view(page)
    check('回転が変わり、戻り先を覚えている', [JSON.stringify(paused.turn) !== JSON.stringify(first.turn), paused.tour.home], [true, { '0.3': 20 }])
    check('式・範囲・空間・視点はそのまま', [await rest(page), await camera(page)], [others, eye])
    await play(page)
    await page.waitForTimeout(5200)
    await play(page)
    const later = await view(page)
    check('続きへ進む', later.tour.at > paused.tour.at || later.tour.t > paused.tour.t)
    console.log('    ', await say(page))
    await page.waitForTimeout(900)

    // 名前を付ける・元の画面・呼び出す
    await page.locator('.nd-tour .name').fill('試し')
    await inTour(page, '覚える')
    await inTour(page, '元の画面に戻す')
    await page.waitForTimeout(900)
    const back = await view(page)
    check('元の画面に、ちょうど戻る', [back.turn, back.tour ?? null, back.look, back.n, await camera(page)], [first.turn, null, first.look, first.n, eye])
    await page.locator('.nd-tour li .call').click()
    await stopped(page)
    check('呼び出すと、覚えた角そのもの', (await view(page)).turn, later.turn)
    await page.waitForTimeout(900)
    await page.locator('.undo-delete').first().click()
    await page.waitForTimeout(900)
    check('元に戻す', (await view(page)).turn, first.turn)

    // 探す
    for (const way of ['spread', 'clear']) {
      await page.locator('.nd-tour select').selectOption(way)
      await play(page)
      await page.waitForFunction(() => /通りの向き|見つかりません/.test(document.querySelector('.nd-tour .text').textContent), null, { timeout: 30000 })
      await stopped(page)
      console.log('    ', await say(page))
      check(`${way}: 点と向きの数を書く`, /点 \d+ 個の標本・467 通り/.test(await say(page)))
      await page.waitForTimeout(700)
      await shot(page, `tour-${way}`)
    }
    // 種: 同じ種・同じ区間は同じ向き
    await page.locator('.nd-tour select').selectOption('seed')
    await play(page)
    await page.waitForTimeout(1500)
    await play(page)
    check('種の巡り', (await view(page)).tour.kind, 'seed')

    // 開き直す・3D と行き来しても、名前は残る
    await page.waitForTimeout(900)
    const kept = await view(page)
    await page.reload()
    await ready(page)
    check('開き直しても同じ', await view(page), kept)
    await dims(page, 3)
    await page.waitForTimeout(600)
    await page.reload()
    await ready(page)
    await dims(page, 4)
    check('3D で開き直しても、名前は残る', (await view(page)).turns, kept.turns)
    check('誤りなし', page.errors, [])

    // 複素の札: 本体と同じ向き
    await type(page, 'f(z)=z^2')
    await page.evaluate(() => [...document.querySelectorAll('.complex-strip button')].find((b) => b.textContent.includes('ℂ')).click())
    await page.waitForTimeout(600)
    await page.evaluate(() => [...document.querySelectorAll('.complex-strip button')].find((b) => b.textContent.trim() === '高さ').click())
    await page.waitForTimeout(900)
    await page.locator('.complex-card button', { hasText: '4 次元' }).click()
    await page.waitForTimeout(500)
    const card = () => page.evaluate(() => [...document.querySelectorAll('.complex-card button, .complex-card select, .complex-card input, .complex-card canvas')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top), Math.round(r.width)] }))
    const picture = () => page.evaluate(() => document.querySelector('.complex-card canvas').toDataURL())
    const before = await card()
    const own = await picture()
    await page.locator('.complex-card select[aria-label="回す面"]').selectOption('body')
    await page.waitForTimeout(700)
    check('選んでも、札の中の位置は同じ', await card(), before)
    const same = await picture()
    check('図が変わる', same !== own)
    await shot(page, 'card-same')
    await page.locator('.nd-turn input[type=range]').evaluate((e) => { e.value = '-70'; e.dispatchEvent(new Event('input', { bubbles: true })) })
    await page.waitForTimeout(900)
    const turned = await picture()
    check('本体の世界を回すと、札も回る', turned !== same)
    await shot(page, 'card-turned')
    await page.mouse.move(800, 300)
    await page.mouse.down()
    await page.mouse.move(900, 340, { steps: 5 })
    await page.mouse.up()
    await page.waitForTimeout(900)
    check('本体の視点を回しても、札も回る', (await picture()) !== turned)
    await shot(page, 'card-orbit')
    await dims(page, 3)
    check('3D に戻ると、札だけの回転に戻る', await page.locator('.complex-card select[aria-label="回す面"]').inputValue(), 'uv')
    check('誤りなし（札）', page.errors, [])

    const small = await open(browser, { width: 390, height: 844 })
    await dims(small, 5)
    await openTour(small)
    await small.waitForTimeout(400)
    check('幅 390 ではみ出さない', await small.evaluate(() => { const r = document.querySelector('.nd-tour').getBoundingClientRect(); return r.left >= 0 && r.right <= 390 && document.documentElement.scrollWidth <= 390 }))
    await shot(small, 'narrow')
    check('誤りなし（幅 390）', small.errors, [])
  } finally {
    await browser.close()
  }
  console.log(failures.length ? `\n${failures.length} 件失敗: ${failures.join('、')}` : '\n全部通った')
  process.exit(failures.length ? 1 : 0)
})()
