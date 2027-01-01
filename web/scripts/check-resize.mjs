// 開発サーバーを起動し、node scripts/check-resize.mjs [URL] で、スマホの向き・数式キーボード・シートの後に
// グラフ（main.viewer・キャンバス）とシートが窓とキーボードに追いつくかを確かめる。
//
// スマホの並びは重ねる方式（文書 24 の ML1・D1）: キャンバスの入れ物（.viewer-stage）は常に全画面で、シート・⚙・キーボードはその上に重なる。
// main.viewer は見えている所（枠・札の置き場）で、隠れた高さ（--graph-bottom）は Viewer に渡し、カメラのずらしで図の中心を見えている所の真ん中に置く。
//
// 確かめること（毎回、落ち着くのを待ってから）:
// - キャンバスの CSS の大きさ = 入れ物の大きさ（狭い並びでは窓の大きさ、PC の並びでは main.viewer）、描く画素の縦横の比 = CSS の縦横の比
// - Viewer の見えている所の大きさ（viewSize）= main.viewer、Viewer の隠れた高さ = --graph-bottom（PC の並びは 0）
// - 図の中心（注視点）が見えている所の真ん中に映る（±2 px）
// - main.viewer が窓に収まる
// - --keyboard-h = 実際にキーボードが覆う高さ（MathLive の板 .MLK__plate から測り直す）
// - 狭い並びでは、シート（設定のカード）の下端がキーボードの上端、main.viewer の下端がシートの上端（= innerHeight − --graph-bottom）
// - シートのドラッグ・キーボードの開閉・⚙ の開閉では renderer.setSize が呼ばれない（キャンバスを作り直さない）。向きを変えると呼ばれる
//
// 2026-12-17 の不具合: キーボードを出したまま縦 → 横 → 縦にすると、--keyboard-h が横の 227 px のまま残り（実際は 306 px）、
// 式の欄がキーボードの下に隠れ、グラフが下に伸びたままだった（MathLive が作り直したキーボードの板を見張り直さない。
// mathSetup.ts の watchKeyboardOcclusion）。
// 同じ日の報告「シートのつまみを動かすと、上のグラフが動かず空白ができ、その後も戻らない」は、札が main.viewer に position: relative を
// 書いてスマホの fixed が負け、main.viewer とキャンバスが互いに高さを固め合った形（文書 24 の ML0。6 で確かめる）
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'

const url = process.argv[2] ?? 'http://localhost:5173/'
const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
const PORTRAIT = [390, 844]
const LANDSCAPE = [844, 390]

/** ページの中で今の寸法と、食い違い（空なら良い）を読む */
function readState() {
  const kb = window.mathVirtualKeyboard
  const host = document.getElementById('math-keyboard').getBoundingClientRect()
  const plate = document.querySelector('#math-keyboard .MLK__plate')
  const occl = kb.visible && plate ? Math.ceil(innerHeight - host.bottom + plate.getBoundingClientRect().height) : 0
  const app = getComputedStyle(document.querySelector('.app'))
  const kbVar = parseFloat(app.getPropertyValue('--keyboard-h'))
  const graphBottom = parseFloat(app.getPropertyValue('--graph-bottom'))
  const v = document.querySelector('main.viewer')
  const vr = v.getBoundingClientRect()
  const stage = v.querySelector('.viewer-stage')
  const sr = stage.getBoundingClientRect()
  const c = stage.querySelector('canvas')
  const panel = document.querySelector('aside.panel').getBoundingClientRect()
  const card = document.querySelector('.settings-card')?.getBoundingClientRect()
  const narrow = matchMedia('(max-width: 560px), (max-width: 720px) and (min-height: 501px)').matches
  const vw = window.__viewer
  const size = vw.viewSize()
  const hidden = vw.hiddenH()
  const problems = []
  if (c.clientWidth !== stage.clientWidth || c.clientHeight !== stage.clientHeight) problems.push(`キャンバスの CSS の大きさ（${c.clientWidth}x${c.clientHeight}）が入れ物（${stage.clientWidth}x${stage.clientHeight}）と違う`)
  if (c.clientWidth && c.clientHeight && Math.abs(c.width / c.clientWidth - c.height / c.clientHeight) > 0.02) problems.push('キャンバスの画素の縦横の比が CSS と違う（引き伸ばされる）')
  if (narrow) {
    if (Math.abs(sr.left) > 0.5 || Math.abs(sr.top) > 0.5 || Math.abs(sr.width - innerWidth) > 0.5 || Math.abs(sr.height - innerHeight) > 0.5) problems.push(`キャンバスの入れ物（${sr.left},${sr.top},${sr.width}x${sr.height}）が全画面でない`)
  } else if (Math.abs(sr.top - vr.top) > 0.5 || Math.abs(sr.bottom - vr.bottom) > 0.5 || Math.abs(sr.left - vr.left) > 0.5 || Math.abs(sr.right - vr.right) > 0.5) problems.push('PC の並びで、キャンバスの入れ物が main.viewer と違う')
  if (size[0] !== v.clientWidth || size[1] !== v.clientHeight) problems.push(`Viewer の見えている所（${size}）が main.viewer（${v.clientWidth}x${v.clientHeight}）と違う`)
  const wantHidden = narrow ? Math.round(graphBottom) : 0
  if (hidden !== wantHidden) problems.push(`Viewer の隠れた高さ（${hidden}）が ${narrow ? `--graph-bottom（${graphBottom}）` : '0'} と違う`)
  const center = vw.toScreen(vw.controls.target)
  if (!center || Math.abs(center.x - size[0] / 2) > 2 || Math.abs(center.y - size[1] / 2) > 2) problems.push(`図の中心（${center ? `${center.x.toFixed(1)},${center.y.toFixed(1)}` : 'なし'}）が見えている所の真ん中（${size[0] / 2},${size[1] / 2}）に無い`)
  if (vr.left < -0.5 || vr.top < -0.5 || vr.right > innerWidth + 0.5 || vr.bottom > innerHeight + 0.5) problems.push('main.viewer が窓からはみ出す')
  if (Math.abs(kbVar - occl) > 0.5) problems.push(`--keyboard-h（${kbVar}）が実際のキーボードの高さ（${occl}）と違う`)
  if (narrow) {
    const kbTop = innerHeight - occl
    const sheet = card ?? panel
    if (Math.abs(sheet.bottom - kbTop) > 1) problems.push(`${card ? '設定のカード' : 'シート'}の下端（${sheet.bottom}）がキーボードの上端（${kbTop}）に無い`)
    const top = Math.min(panel.top, card?.top ?? Infinity)
    if (Math.abs(vr.bottom - top) > 1) problems.push(`見えている所の下端（${vr.bottom}）がシートの上端（${top}）に無い`)
    // main.viewer と中身が互いに高さを固め合う形（ML0: 札が main.viewer を relative にした）は、上の比べだけでは見落とすことがある
    if (Math.abs(vr.bottom - (innerHeight - graphBottom)) > 1) problems.push(`見えている所の下端（${vr.bottom}）が --graph-bottom（${graphBottom}）の所に無い（${getComputedStyle(v).position}）`)
  }
  return {
    problems,
    win: [innerWidth, innerHeight],
    narrow,
    kb: { visible: kb.visible, var: kbVar, real: occl },
    viewer: [vr.top, vr.bottom, v.clientWidth, v.clientHeight],
    canvas: [c.clientWidth, c.clientHeight, c.width, c.height],
    hidden,
    panel: [panel.top, panel.bottom],
    card: card ? [card.top, card.bottom] : null,
    setSize: window.__setSizeCount ?? null,
  }
}

try {
  const page = await browser.newPage({ viewport: { width: PORTRAIT[0], height: PORTRAIT[1] }, deviceScaleFactor: 2, isMobile: true, hasTouch: true })
  const errors = []
  page.on('pageerror', (e) => errors.push(String(e)))
  await page.goto(url)
  await page.locator('main.viewer canvas').waitFor()
  await page.waitForFunction(() => !!window.__viewer && !!window.mathVirtualKeyboard)
  const session = await page.context().newCDPSession(page)
  const frames = (n = 3) => page.evaluate((n) => new Promise((done) => {
    const step = () => (n-- > 0 ? requestAnimationFrame(step) : done())
    step()
  }), n)
  /** 落ち着くのを待ち（作り直し・ResizeObserver・描く回は数コマ遅れる）、食い違いが無いことを確かめる */
  const verify = async (label) => {
    let state
    for (let i = 0; i < 40; i++) {
      await frames()
      state = await page.evaluate(readState)
      if (!state.problems.length) break
      await page.waitForTimeout(50)
    }
    assert.deepEqual(state.problems, [], `${label}: ${JSON.stringify(state)}`)
    // 次の操作の前に、動いた配置が落ち着くのを待つ（直後のタップ・クリックは画面全体のタップの守り（ML3）が捨てる）。
    // MathLive がキーボードを閉じる・開くのはフォーカスの 0.3 秒後なので、それより長く待つ
    await page.waitForTimeout(800)
    return state
  }
  const resize = (w, h) => page.setViewportSize({ width: w, height: h })
  const openKeyboard = async () => {
    const field = page.locator('.tap-cover:visible, math-field:visible').first()
    // サンプルの説明が長いと、式の欄はシートの見えている所より下にある
    await field.evaluate((el) => el.scrollIntoView({ block: 'nearest' }))
    await page.waitForTimeout(500)
    const box = await field.boundingBox()
    await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2)
    await page.waitForFunction(() => window.mathVirtualKeyboard.visible)
  }
  const closeKeyboard = async () => {
    await page.evaluate(() => window.mathVirtualKeyboard.hide())
    await page.waitForFunction(() => !window.mathVirtualKeyboard.visible)
  }
  const touch = (type, x, y) => session.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] })
  /** シートのつまみを dy だけ（6 コマに分けて）ドラッグする。離さないなら release を偽に */
  const dragSheet = async (dy, release = true) => {
    const grip = await page.locator('header.title').boundingBox()
    const x = grip.x + grip.width / 2
    const y = grip.y + 10
    await touch('touchStart', x, y)
    for (let i = 1; i <= 6; i++) {
      await touch('touchMove', x, y + (dy * i) / 6)
      await frames(1)
    }
    if (release) {
      await touch('touchEnd')
      // 離した直後のタップは、Chrome の身ぶりの判定が click を出さないことがある（アプリの外の事情）ので少し待つ
      await page.waitForTimeout(600)
    }
  }
  // renderer.setSize（キャンバスを消して作り直す）の回数を数える
  await page.evaluate(() => {
    const r = window.__viewer.renderer
    const orig = r.setSize.bind(r)
    window.__setSizeCount = 0
    r.setSize = (...a) => {
      window.__setSizeCount++
      return orig(...a)
    }
  })
  const setSizeCount = () => page.evaluate(() => window.__setSizeCount)

  await verify('初め（縦）')

  // 0.（文書 24 の ML1）重ねる方式: シートのドラッグ・キーボードの開閉・⚙ の開閉ではキャンバスの大きさを変えない。向きを変えると変える
  {
    const before = await setSizeCount()
    for (const dy of [-120, 200, -80]) {
      await dragSheet(dy)
      await verify(`シートを ${dy} px ドラッグした`)
    }
    await openKeyboard()
    await verify('キーボードを出した')
    await dragSheet(-60)
    await verify('キーボードのままシートをドラッグした')
    await page.getByRole('button', { name: '設定', exact: true }).click()
    await page.locator('.settings-card').waitFor()
    await verify('キーボードのまま設定を開いた')
    await page.locator('.settings-card .close').click()
    await verify('設定を閉じた')
    await closeKeyboard()
    await verify('キーボードを閉じた')
    assert.equal(await setSizeCount(), before, 'シート・キーボード・⚙ でキャンバスの大きさを変えた（renderer.setSize）')
    await resize(...LANDSCAPE)
    await verify('横にした')
    assert.ok((await setSizeCount()) > before, '向きを変えてもキャンバスの大きさを変えない')
    await resize(...PORTRAIT)
    await verify('縦に戻した')
  }

  // 1. キーボードを出したまま、縦 ↔ 横を何度か（幅が 560 px をまたぐたびに MathLive がキーボードを作り直す）
  await openKeyboard()
  const first = await verify('キーボードを出した（縦）')
  assert.ok(first.kb.real > 0)
  for (let i = 0; i < 2; i++) {
    await resize(...LANDSCAPE)
    await verify(`キーボードのまま横（${i + 1} 回目）`)
    await resize(...PORTRAIT)
    const back = await verify(`キーボードのまま縦に戻す（${i + 1} 回目）`)
    assert.equal(back.kb.var, first.kb.var, '縦に戻したキーボードの高さが初めと違う')
  }

  // 2. 作り直した後に、窓の高さだけが変わる（アドレスバーの出し入れ。キーの高さは 6.5dvh で変わる）
  await page.evaluate(() => { window.mathVirtualKeyboard.layouts = window.mathVirtualKeyboard.layouts })
  await verify('キーボードを作り直した')
  for (const h of [700, 640, 844]) {
    await resize(PORTRAIT[0], h)
    await verify(`作り直した後に高さ ${h}`)
  }

  // 3. シートのつまみをドラッグしている途中で向きを変え、横で離して縦に戻す
  await dragSheet(-90, false)
  await verify('キーボードのままシートをドラッグ中')
  await resize(...LANDSCAPE)
  await verify('ドラッグ中に横')
  await touch('touchEnd')
  await resize(...PORTRAIT)
  await verify('横で離して縦に戻す')

  // 4. 設定を開いたまま向きを変える
  await page.getByRole('button', { name: '設定', exact: true }).click()
  await page.locator('.settings-card').waitFor()
  await verify('キーボードのまま設定を開いた')
  await resize(...LANDSCAPE)
  await verify('設定のまま横')
  await resize(...PORTRAIT)
  await verify('設定のまま縦に戻す')
  await page.locator('.settings-card .close').click()
  await verify('設定を閉じた')

  // 5. キーボードを閉じた・閉じた直後に向きを変えた
  await closeKeyboard()
  const closed = await verify('キーボードを閉じた')
  assert.equal(closed.kb.var, 0)
  await openKeyboard()
  await closeKeyboard()
  await resize(...LANDSCAPE)
  await verify('閉じた直後に横')
  await resize(...PORTRAIT)
  await verify('縦に戻す')

  // 6.（文書 24 の ML0。利用者の手順）マンデルブロのサンプル → 式を開く（キーボード）→ グラフをタップして札が出る
  //    （ML2・D2 からキーボードは閉じない。その後に閉じるキーで閉じる）→ グラフがシートに追いつく。前は札を出すときに main.viewer へ position: relative を書き、スマホの fixed が負けて、
  //    main.viewer の高さがキャンバスの px の高さで決まって固まった（キャンバスと main.viewer は同じ大きさのまま、シートとの間に空白）
  await page.evaluate(() => { for (const d of document.querySelectorAll('details.samples, details.samples details')) d.open = true })
  await page.locator('details.samples button.chip', { hasText: 'マンデルブロ集合（脱出時間' }).first().evaluate((el) => el.click())
  await page.waitForFunction(() => window.__viewer.fractals.size > 0)
  await page.waitForTimeout(1500)
  await verify('マンデルブロを開いた')
  await openKeyboard()
  await verify('マンデルブロの式を開いた')
  {
    const box = await page.locator('main.viewer').boundingBox()
    await page.touchscreen.tap(box.x + box.width * 0.45, box.y + box.height * 0.65)
  }
  await page.locator('.pick-label:not([hidden])').first().waitFor()
  await verify('グラフをタップして札が出た')
  assert.ok(await page.evaluate(() => window.mathVirtualKeyboard.visible), 'グラフのタップでキーボードが閉じた（D2）')
  await closeKeyboard()
  await verify('札のあとキーボードを閉じた')
  for (const dy of [100, -150]) {
    await dragSheet(dy)
    await verify(`札のあとシートを ${dy > 0 ? '下げた' : '上げた'}`)
  }

  // 7. ResizeObserver の知らせを取りこぼしても（端末のブラウザによる）、窓の大きさが変われば キャンバスが追いつく
  //    （Viewer.ts の SIZE_CHECK_FRAMES。知らせだけに頼ると、キャンバスが前の大きさのまま残る）。シートの上下はキャンバスに関係しない
  await page.evaluate(() => window.__viewer.resizeObserver.disconnect())
  for (const dy of [120, -200]) {
    await dragSheet(dy)
    const moved = await verify(`知らせを取りこぼしたままシートを ${dy > 0 ? '下げた' : '上げた'}`)
    assert.equal(moved.panel[0], moved.viewer[1])
  }
  await resize(...LANDSCAPE)
  await verify('知らせを取りこぼしたまま横')
  await resize(...PORTRAIT)
  await verify('知らせを取りこぼしたまま縦に戻す')

  assert.deepEqual(errors, [])
  console.log('check-resize OK')
} finally {
  await browser.close()
}
