// 式の下のボタン・欄で出した見た目（src/lib/rowLook.ts の表・行ごとの項目）が、再読込・共有リンク・行を消して「元に戻す」で戻ることを、
// Chrome で実際に押して確かめる。
//
//   node scripts/check-row-looks.cjs [--base http://localhost:5191] [--shots 絵を置く所] [--only 名前の一部]
//
// 場面ごとに: 式を打つ → 押す → 押した後の部品の様子（文・押された印・つまみの値）と保存した状態を覚える →
// (1) 再読込 (2) 共有リンクを新しい窓で開く (3) 行を消して元に戻す、のそれぞれで同じになるか。
// 開発サーバーは別に立てておく。画面の無い所では xvfb-run -a を前に付ける。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const only = opt('--only', '')
const R = String.raw
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    期待: ${JSON.stringify(want).slice(0, 600)}\n    結果: ${JSON.stringify(got).slice(0, 600)}`}`)
}

/** 名前・式（最後の行が見る行）・押すこと・見る所（中の文と、押された印・つまみの値を比べる）・保存に必ずある鍵 */
const press = (text) => async (li) => li.getByRole('button', { name: text }).first().click()
const slide = (label, v) => async (li) => li.locator(`input[type=range][aria-label*="${label}"]`).first().evaluate((el, x) => {
  el.value = String(x)
  el.dispatchEvent(new Event('input', { bubbles: true }))
}, v)
const open = (css) => async (li) => li.locator(css).first().click()
const SCENES = [
  { name: '経路ごとの値と円板', rows: [R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{xy}{x^2+y^2}`], act: [press('経路ごとの値'), press('ε と δ の円板')], see: '.buttons, .path .value, .verdict', keys: ['view.paths', 'view.nbhd'] },
  { name: '調べた経路の一覧', rows: [R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y^2}{x^2+y^2}`], act: [open('details.paths summary'), open('details.radial summary')], see: 'details', keys: ['looks.multi.paths', 'looks.multi.radial'] },
  { name: '項の表', rows: [R`a_n=\frac{1}{n}`], act: [press('項の表を開く')], see: 'table tbody', keys: ['showSequenceTable'] },
  { name: 'ε–N 論法', rows: [R`\lim_{n\to\infty}\frac{n}{n+1}`], act: [open('details.lesson summary'), async (li) => { const f = li.locator('details.lesson input').first(); await f.fill('0.02'); await f.press('Enter') }], see: 'details.lesson', keys: ['looks.lesson.open', 'looks.lesson.eps'] },
  { name: '値の桁', rows: [R`\sqrt{2}`], act: [open('button.approx')], see: 'button.approx', keys: ['looks.exact.digits'] },
  { name: '論理式の「詳しく」', rows: [R`p\land\left(q\lor r\right)`], act: [press('詳しく'), async (li) => li.getByRole('tab', { name: 'カルノー図' }).click()], see: '.logic-panel .tabs, .logic-panel svg', keys: ['looks.exact.more', 'looks.logic.tab'] },
  { name: '積分の図の持ち上げ', rows: [R`\int_{0}^{1}\int_{0}^{2}\left(x+y\right)dydx`], act: [slide('積分の図の持ち上げ', 0.4)], see: '.integral-sweep', keys: ['looks.lift'], step: 'looks.lift' },
  { name: '累積関数の上端', rows: [R`\int_{0}^{x}\cos t\,dt`], act: [press('∫ 積分を描く'), slide('x₀', -2)], see: '.integral-sweep', keys: ['looks.upperEnd'], step: 'looks.upperEnd' },
  { name: '線積分の幕を広げる', rows: [R`\int_{\left\{\left(\cos t,\sin t\right)\mid0\le t\le\pi\right\}}\left(1+x^2\right)ds`], act: [slide('幕を広げる', 0.5)], see: '.integral-sweep', keys: ['looks.unroll'], step: 'looks.unroll' },
  { name: '凸でない ✗', rows: [R`f\left(x\right)=x^3-3x`], put: { convex: true }, flat: true, act: [async (li) => li.locator('.info.convex .witness').first().click()], see: '.info.convex .witness', keys: ['looks.chord'], step: 'looks.chord' },
  { name: '被積分関数の曲面', rows: [R`\int_{0}^{1}\int_{0}^{2}\left(x+y\right)dydx`], act: [slide('曲面の濃さ', 0.6)], see: '.integral-sweep', keys: ['looks.surface'] },
  { name: '面積分を平らに広げる', rows: [R`\iint_{\left\{\left(\sin u\cos v,\sin u\sin v,\cos u\right)\mid0\le u\le\pi,0\le v\le2\pi\right\}}z^2\,dS`], act: [slide('平らに広げる割合', 0.5)], see: '.integral-sweep, .riemann-methods', keys: ['looks.flatten'] },
  { name: '▶ のコマ', rows: [R`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y}{x^4+y^2}`], act: [press('経路ごとの値'), slide('コマ', 30)], see: '.frames, .frame-text', keys: ['looks.frame'] },
  { name: '定義を開く', rows: [R`P=\left[\left(-3,-1\right),\left(0,2\right),\left(3,1\right)\right]`, R`g\left(x\right)=\operatorname{interp}\left(P\right)`], act: [press('定義を開く')], see: '.open-definition', keys: ['definition'], row: 1 },
  { name: '写した範囲と図', rows: [R`\iint_{x^2+y^2\le1}\left(x^2+y^2\right)dxdy`], act: [async (li) => { const b = li.getByRole('button', { name: /^(範囲を表示|表示)$/ }).first(); if (await b.count()) await b.click() }], see: '.region-show', keys: [] },
]

const itemsOf = (page) => page.locator('aside li.item')
async function ready(page) {
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(600)
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside li.item math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(300)
}
/** 計算が終わって、行の文が 0.6 秒変わらない */
async function calm(page) {
  let last = ''
  for (let same = 0, k = 0; same < 4 && k < 100; k++) {
    const text = await page.evaluate(() => document.querySelector('aside').innerText.replace(/[\d.]+ ms/g, ''))
    same = text === last && !text.includes('計算中') ? same + 1 : 0
    last = text
    await page.waitForTimeout(150)
  }
}
const see = (page, k, css) => page.evaluate(([n, sel]) => {
  const li = document.querySelectorAll('aside li.item')[n]
  return [...li.querySelectorAll(sel)].map((e) => {
    const marks = [e, ...e.querySelectorAll('*')].flatMap((x) => [
      x.getAttribute?.('aria-pressed') ?? x.getAttribute?.('aria-selected') ?? [],
      x.tagName === 'DETAILS' ? String(x.open) : [],
      x.tagName === 'INPUT' ? x.value : [],
    ].flat())
    return `${e.textContent.replace(/\s+/g, ' ').trim()} [${marks.join(' ')}]`
  })
}, [k, css])
const saved = (page) => page.evaluate(() => {
  window.dispatchEvent(new Event('pagehide'))
  const id = localStorage.getItem('graphploter:current')
  return JSON.parse(Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))?.[1] ?? 'null')
})
const at = (item, path) => {
  const [head, ...rest] = path.split('.')
  return rest.length ? item?.[head]?.[rest.join('.')] : item?.[head]
}
const settings = (s, k) => { const { looks, view, definition, showSequenceTable, inlineRegionsShown } = s.items[k]; return { looks, view, definition, showSequenceTable, inlineRegionsShown } }

/** 状態 → 共有リンク */
async function shareFrom(browser, state) {
  const page = await (await browser.newContext()).newPage()
  await page.goto(base + '/', { timeout: 60000 })
  const url = await page.evaluate(async (s) => (await import('/src/lib/persist.ts')).shareUrl(s), state)
  await page.context().close()
  return url
}

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--no-sandbox'] })
  const list = SCENES.filter((s) => s.name.includes(only))
  // 3 つずつ並べる（計算の担当は窓ごとに別）
  const run = async (scene) => {
    const ctx = await browser.newContext({ viewport: { width: 1100, height: 900 } })
    const page = await ctx.newPage()
    const errors = []
    const watch = (p) => { p.on('pageerror', (e) => errors.push(`${e.message} ${(e.stack ?? '').split('\n').slice(0, 6).join(' ← ').slice(0, 900)}`)); p.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 200))) }
    watch(page)
    try {
      await page.goto(base + '/', { timeout: 60000 })
      await ready(page)
      for (const r of scene.rows) await type(page, r)
      await calm(page)
      const k = scene.row ?? scene.rows.length - 1
      // ⚙ の設定は、保存した状態に書いて開き直す
      if (scene.put) {
        const s = await saved(page)
        Object.assign(s.items[k], scene.put)
        if (scene.flat) s.flat = true
        await page.goto('about:blank')
        await page.goto(await shareFrom(browser, s), { timeout: 60000 })
        await ready(page)
        await calm(page)
      }
      const li = itemsOf(page).nth(k)
      for (const act of scene.act) {
        await act(li)
        await calm(page)
      }
      const want = await see(page, k, scene.see)
      const state = await saved(page)
      check(`${scene.name}: 見る所がある・保存した`, [want.length > 0, scene.keys.filter((key) => at(state.items[k], key) === undefined)], [true, []])
      if (shots) await page.screenshot({ path: `${shots}/${SCENES.indexOf(scene)}.png` })
      if (scene.step) {
        const press = async (keys, has) => {
          await page.evaluate(() => document.activeElement?.blur())
          await page.keyboard.press(keys)
          await calm(page)
          check(`${scene.name}: ${keys}`, at((await saved(page)).items[k], scene.step) !== undefined, has)
        }
        await page.waitForTimeout(500)
        await press('Control+z', false)
        await press('Control+Shift+z', true)
        check(`${scene.name}: やり直すと同じ`, await see(page, k, scene.see), want)
      }
      const look = async (p, how) => {
        // 計算の担当が立ち上がるまで、欄が出ていないことがある: 出そろうのを待つ（20 秒まで）
        let got = []
        for (let n = 0; n < 40; n++) {
          await calm(p)
          got = await see(p, k, scene.see)
          if (got.length >= want.length) break
          await p.waitForTimeout(500)
        }
        check(`${scene.name}: ${how}`, got, want)
        check(`${scene.name}: ${how}（保存する状態）`, settings(await saved(p), k), settings(state, k))
      }
      await page.reload()
      await ready(page)
      await look(page, '再読込')
      const url = await page.evaluate(async (s) => (await import('/src/lib/persist.ts')).shareUrl(s), state)
      const other = await (await browser.newContext({ viewport: { width: 1100, height: 900 } })).newPage()
      watch(other)
      await other.goto(url, { timeout: 60000 })
      await ready(other)
      await look(other, '共有リンク')
      await other.context().close()
      await itemsOf(page).nth(k).getByRole('button', { name: '削除' }).first().click()
      await page.waitForTimeout(700)
      await page.evaluate(() => document.activeElement?.blur())
      await page.keyboard.press('Control+z')
      await page.waitForTimeout(300)
      await look(page, '消して元に戻す')
      check(`${scene.name}: console の誤り`, errors, [])
    } catch (e) {
      failures.push(scene.name)
      console.log(`NG  ${scene.name}: ${String(e).split('\n')[0]}`)
      if (shots) await page.screenshot({ path: `${shots}/${SCENES.indexOf(scene)}-NG.png` }).catch(() => {})
    }
    await ctx.close()
  }
  const queue = [...list]
  await Promise.all([0, 1, 2].map(async () => { while (queue.length) await run(queue.shift()) }))
  await browser.close()
  console.log(failures.length ? `${failures.length} 件失敗` : 'すべて成功')
  process.exit(failures.length ? 1 : 0)
}
main()
