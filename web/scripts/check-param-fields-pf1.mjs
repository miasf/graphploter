// 数だけの欄にパラメータの式を書く（文書 20）の PF1 の欄（全体の設定の残り A2〜A13）の確かめ。check-param-fields.mjs が呼ぶ
// （単独でも: node scripts/check-param-fields-pf1.mjs [URL] [--shots 絵の置き場] [--only pc|phone]）。
//
// 欄の表（FIELDS）の欄ごとに、PF0 と同じ (1)〜(6):
//   (1) 欄に文字の式を書く → 赤い枠と「a のスライダーを追加」。値は前のまま。その欄のスライダー・▶ は使えない
//   (2) ボタン → 一覧の一番上に a = 1、欄の値が式の値
//   (3) a のスライダーを 3 回動かす → 値が付いていく（欄の文字は式のまま）
//   (4) 保存して開き直す → 式が残り、値も同じ
//   (5) 欄に数を書く → 式が外れる（スライダー・▶ がまた使える。a を動かしても付いていかない）
//   (6) ボタンを押す前後で、同じまとまりの操作（欄・スライダー・ボタン）の位置が同じ（0.5 px 以内）。スマホはシートとカードの上端も
// 欄: 細かさ 3 つ・4 次元の遠近感・遠近感・切り口の位置・断面の値 w・回転角と中心（全体）・回転角（グループ・式だけ）・座標系の移行 s・
// 2D 断面の位置。ほかに: 回転の ▶ の再生中に式を書くと止まる・⟲ で外れる、小窓の範囲（A13）の -c・c と「c のスライダーを追加」・c を 1 → 3 で ±3、
// 2D 断面の位置・断面の値 w を a の ▶ で動かしたときの速い道、10 個の欄を a の ▶ で動かしたときの 1 回の計算の時間。
// ブラウザは呼んだ側が起こしたものを使い、ここではページだけ閉じる（Chrome をまとめて止めない）
import assert from 'node:assert/strict'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

/** 曲面の行 z = x² + y² の id（開き直すと振り直され、LaTeX の書き方も x^{2} などに変わることがある） */
const plotIdOf = (v) => v.ids.find((r) => r.latex.replace(/[\s{}]/g, '') === 'z=x^2+y^2')?.id ?? null

/** 欄ごとに別の文字（前の欄のスライダーと重ねない）。x・y・z・w・t・u・v・e・i・r・s は座標・定数・媒介変数なので使わない */
const LETTERS = ['a', 'b', 'c', 'd', 'g', 'h', 'k', 'm', 'n', 'p', 'q', 'j', 'l']

/**
 * 欄の表。open で欄を出す（何度呼んでもよい）。label は欄の数式の欄の aria-label、within は欄と欄の下の 1 行のあるまとまり、
 * expr は (1) で書く式（文字 L）、value は a = v のときの欄の値、read は今の値（__view2d().fields）、slider・play は式の間使えない操作、
 * group は (6) で位置を比べる操作、hide は a のスライダーを動かす前に閉じる（式の ⚙ は PC で一覧を隠す）
 */
function fieldsFor(ctx) {
  const card = '.settings-card'
  const cardGroup = `${card} .card-body :is(input, button, math-field, select)`
  return [
    { key: 'resolution', cat: '細かさ', label: '曲面の細かさ', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 50, read: (s) => s.values.resolution, slider: `${card} input[aria-label="曲面の細かさ"]` },
    { key: 'implicitResolution', cat: '細かさ', label: '陰関数・立体の細かさ', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 40, read: (s) => s.values.implicitResolution, slider: `${card} input[aria-label="陰関数・立体の細かさ"]` },
    { key: 'space.samples', cat: '細かさ', label: '範囲で重ねる枚数', expr: (L) => `2${L}+2`, value: (v) => 2 * v + 2, number: 6, read: (s) => s.values.samples, slider: `${card} input[aria-label="範囲で重ねる枚数"]` },
    { key: 'space.perspective', cat: '見え方', label: '4次元の遠近感', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 25, read: (s) => s.values.spacePerspective, slider: `${card} input[aria-label="4次元の遠近感"]` },
    { key: 'perspective', cat: '見え方', label: '遠近感', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 30, read: (s) => s.values.perspective, slider: `${card} input[aria-label="遠近感"]` },
    {
      key: 'cut.pos', cat: '切り口', label: '切り口の位置', expr: (L) => L, value: (v) => v, number: -1.5, read: (s) => s.values.cutPos, slider: `${card} input[aria-label="切り口の位置"]`,
      async prepare() {
        if (!(await ctx.page.locator(`${card} input[aria-label="切り口の位置"]`).count())) await ctx.press(ctx.page.locator(`${card} .check-row input[type=checkbox]`))
      },
    },
    {
      key: 'slice.3', cat: '次元', label: 'w の値', expr: (L) => L, value: (v) => v, number: 0.5, read: (s) => s.values.slice[3], slider: `${card} input[aria-label="w の値"]`,
      play: `${card} button[aria-label^="w の値を"]`,
      async prepare() {
        if (!(await ctx.page.locator(`${card} math-field[aria-label="w の値"]`).count())) await ctx.press(ctx.page.locator(`${card} button[aria-label="次元を増やす"]`))
      },
    },
    {
      key: 'rot.01', cat: '回転', label: 'xy 平面の回転角（度）', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 15, read: (s) => s.values.rotation[0],
      slider: `${card} input[aria-label="xy 平面の回転角"]`, play: `${card} button[aria-label^="xy の回転を"]`,
      prepare: () => ctx.rotTab('全体'),
    },
    { key: 'center.0', cat: '回転', label: '回転の中心の x 座標', expr: (L) => L, value: (v) => v, number: 0.25, read: (s) => s.values.center[0], prepare: () => ctx.rotTab('全体') },
    {
      key: 'group.1.rot.01', cat: '回転', label: 'xy 平面の回転角（度）', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 20, read: (s) => s.values.groups[0]?.rotation[0] ?? 0,
      slider: `${card} input[aria-label="xy 平面の回転角"]`, play: `${card} button[aria-label^="xy の回転を"]`,
      prepare: () => ctx.rotTab('グループ 1'),
    },
    {
      key: 'coord.1.morph', cat: '座標系', label: '移行の値（0〜1）', expr: (L) => `${L}/10`, value: (v) => v / 10, number: 0.75, read: (s) => s.values.morph[0]?.morph,
      slider: `${card} input[aria-label="直交座標から座標系への移行"]`, play: `${card} button[aria-label^="移行を"]`,
      async prepare() {
        if (!(await ctx.page.locator(`${card} math-field[aria-label="移行の値（0〜1）"]`).count())) {
          await ctx.page.locator(`${card} select.add-coord`).selectOption('cylinder')
          await ctx.page.waitForTimeout(400)
        }
      },
    },
    {
      // 式だけの回転（式の ⚙ の「回転」。鍵は item.fieldExprs の rot.01）
      key: 'item rot.01', item: true, label: 'xy 平面の回転角（度）', expr: (L) => `10${L}`, value: (v) => 10 * v, number: 25,
      read: (s) => s.values.own.find((o) => o.id === ctx.plotId)?.rotation?.[0] ?? 0,
      slider: `.row-settings input[aria-label="xy 平面の回転角"]`, play: `.row-settings button[aria-label^="xy の回転を"]`,
      within: '.row-settings', group: '.row-settings :is(input, button, math-field, select)',
      hide: true,
      open: () => ctx.openRowRotation(),
      close: () => ctx.closeRow(),
    },
    {
      // 2D 断面の位置（2D・切り口。グラフの右上の帯）
      key: 'flat.pos.2', label: '断面の位置 z', expr: (L) => L, value: (v) => v, number: -0.5, read: (s) => s.values.flatPos,
      slider: '.flat-slice input[aria-label="断面の位置 z"]', play: '.flat-slice button[aria-label^="断面の位置を"]',
      within: '.flat-slice', group: '.flat-slice :is(input, button, math-field, select)',
      open: () => ctx.openFlat(),
    },
  ].map((f, i) => ({
    within: card,
    group: cardGroup,
    moves: [2, 3, 4],
    letter: LETTERS[i],
    open: () => ctx.openCat(f.cat, f.prepare),
    ...f,
  }))
}

export async function checkPanelFields(browser, mode, { url, shots = null }) {
  const phone = mode === 'phone'
  const summary = []
  const page = await browser.newPage(
    phone ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true } : { viewport: { width: 1400, height: 860 } },
  )
  const errors = []
  page.on('pageerror', (e) => errors.push(`pageerror: ${e}`))
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text().slice(0, 300))
  })
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('pf-cleared')) {
      localStorage.clear()
      sessionStorage.setItem('pf-cleared', '1')
    }
  })
  try {
    const ctx = {
      page,
      plotId: null,
      async press(locator) {
        await locator.first().scrollIntoViewIfNeeded()
        await page.waitForTimeout(phone ? 500 : 100)
        if (phone) {
          const b = await locator.first().boundingBox()
          await page.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2)
        } else await locator.first().click()
        await page.waitForTimeout(300)
      },
      /** 設定のカードの項目 cat を開く（prepare で欄を出す） */
      async openCat(cat, prepare) {
        if (!(await page.locator('.settings-card').count())) await ctx.press(page.getByRole('button', { name: '設定', exact: true }))
        await page.locator('.settings-card').waitFor()
        const title = (await page.locator('.settings-card .card-title').textContent())?.trim()
        if (title !== cat) {
          if (await page.locator('.settings-card button.back').count()) await ctx.press(page.locator('.settings-card button.back'))
          await ctx.press(page.locator('.settings-card .cat', { hasText: cat }))
        }
        if (prepare) await prepare()
      },
      /** 回転のタブ（全体・グループ 1。無ければ作る） */
      async rotTab(name) {
        const tab = page.locator('.settings-card [role=tab]', { hasText: name })
        if (!(await tab.count())) await ctx.press(page.locator('.settings-card button.chip', { hasText: '＋ グループ' }))
        if ((await tab.getAttribute('aria-selected')) !== 'true') await ctx.press(tab)
      },
      async closeSettings() {
        if (await page.locator('.settings-card').count()) await ctx.press(page.locator('.settings-card .close'))
      },
      /** 曲面の行の ⚙ →「回転」 */
      async openRowRotation() {
        await ctx.closeSettings()
        if (!(await page.locator('.row-settings').count())) {
          // 曲面の行の ⚙（下書きの空の行にも ⚙ があるので、式で探す）
          const k = await page.evaluate(() => [...document.querySelectorAll('aside li.item')].findIndex((r) => r.querySelector('math-field')?.value.replace(/[\s{}]/g, '') === 'z=x^2+y^2'))
          await ctx.press(page.locator('aside li.item').nth(k).locator('button[aria-label="式の設定"]'))
        }
        await page.locator('.row-settings').waitFor()
        const t = page.locator('.row-settings [role=tab]', { hasText: '回転' })
        if ((await t.getAttribute('aria-selected')) !== 'true') await ctx.press(t)
        await page.locator('.row-settings .rotation').waitFor()
      },
      async closeRow() {
        if (await page.locator('.row-settings').count()) await ctx.press(page.locator('.row-settings .settings-back'))
      },
      /** 2D の切り口にして、位置の帯を出す */
      async openFlat() {
        await ctx.closeSettings()
        await ctx.closeRow()
        if ((await page.locator('button.mode-toggle').textContent()).trim() === '2D') await ctx.press(page.locator('button.mode-toggle'))
        const sl = page.locator('.flat-mode button', { hasText: '切り口' })
        if ((await sl.getAttribute('aria-checked')) !== 'true') await ctx.press(sl)
        await page.locator('.flat-slice math-field[aria-label="断面の位置 z"]').waitFor()
      },
    }
    const stats = () => page.evaluate(() => window.__view2d().fields)
    const view = () => page.evaluate(() => window.__view2d())
    const waitFor = async (what, fn, ms = 15000) => {
      const t0 = Date.now()
      for (;;) {
        const st = await stats()
        if (fn(st)) return st
        if (Date.now() - t0 > ms) throw new Error(`${mode}: ${what} にならない: ${JSON.stringify(st).slice(0, 1500)}`)
        await page.waitForTimeout(100)
      }
    }
    const open = async () => {
      await page.goto(url)
      await page.locator('main.viewer canvas').waitFor()
      await page.waitForFunction(() => !!window.__viewer && !!window.__view2d)
      await page.waitForTimeout(800)
      // 開き直すと式の id は振り直される
      ctx.plotId = plotIdOf(await view())
    }
    const addRow = async (latex) => {
      await page.evaluate((l) => {
        const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, latex)
      await page.waitForTimeout(150)
      await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
      await page.waitForTimeout(300)
    }
    const input = (f) => page.locator(`${f.within} math-field[aria-label="${f.label}"]`).first()
    const write = async (f, latex) => {
      await input(f).evaluate((mf, l) => {
        mf.focus()
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, latex)
      await page.waitForTimeout(200)
      await input(f).evaluate((mf) => mf.blur())
      await page.waitForTimeout(400)
    }
    const text = (f) => input(f).evaluate((mf) => mf.value)
    const invalid = (f) => input(f).evaluate((mf) => !!mf.closest('.num')?.classList.contains('invalid'))
    const disabled = (sel) => page.locator(sel).first().evaluate((el) => el.disabled)
    const slide = async (name, v) => {
      await page.evaluate(
        ([n, x]) => {
          const r = document.querySelector(`input[type="range"][aria-label="${n} の値"]`)
          r.value = String(x)
          r.dispatchEvent(new Event('input', { bubbles: true }))
          r.dispatchEvent(new Event('change', { bubbles: true }))
        },
        [name, v],
      )
    }
    // 位置は送りの入れ物の中の位置で比べる（一番下まで送ってあると、高さが 548.56 のような端数のとき、
    // 押した後の描き直しで送りが 1px だけ戻ることがある。中身の高さが同じならそれは動きではない。送りの差は 1px まで）
    const positions = (f) =>
      page.evaluate((sel) => {
        const scroller = (el) => el.closest('.card-body, aside.panel')
        const r = (el) => {
          if (!el) return null
          const b = el.getBoundingClientRect()
          return [Math.round(b.left * 10) / 10, Math.round((b.top + (scroller(el)?.scrollTop ?? 0)) * 10) / 10]
        }
        const boxes = [...new Set([...document.querySelectorAll(sel)].map(scroller).filter(Boolean))]
        return {
          controls: [...document.querySelectorAll(sel)].filter((el) => !el.closest('.field-line')).map(r),
          card: r(document.querySelector('.settings-card')),
          sheet: r(document.querySelector('aside.panel')),
          scroll: boxes.map((el) => [el.scrollTop, el.scrollHeight]),
        }
      }, f.group)
    const samePos = (what, a, b) => {
      const flat = (p) => [...p.controls.flat(), ...(p.card ?? []), ...(p.sheet ?? [])]
      const fa = flat(a)
      const fb = flat(b)
      assert.equal(fa.length, fb.length, `${what}: 数が違う`)
      const moved = fa.flatMap((v, i) => (Math.abs(v - fb[i]) <= 0.5 ? [] : [`#${i >> 1}${i & 1 ? 'y' : 'x'} ${v}→${fb[i]}`]))
      assert.ok(moved.length === 0, `${what}: 位置が動いた（${fa.length / 2} 個のうち）${moved.slice(0, 8).join(' / ')}`)
      const scrolled = a.scroll.length === b.scroll.length && a.scroll.every(([t, h], i) => Math.abs(t - b.scroll[i][0]) <= 1 && h === b.scroll[i][1])
      assert.ok(scrolled, `${what}: 送りが動いた ${JSON.stringify(a.scroll)} → ${JSON.stringify(b.scroll)}`)
    }
    const settle = async (f) => {
      let last = ''
      for (let same = 0, i = 0; same < 4 && i < 60; i++) {
        await page.waitForTimeout(80)
        const now = JSON.stringify(await positions(f))
        same = now === last ? same + 1 : 0
        last = now
      }
      await page.waitForTimeout(phone ? 500 : 100)
    }
    const shot = async (name) => {
      if (shots) await page.screenshot({ path: join(shots, `pf1-${mode}-${name}.png`) })
    }
    const close = (a, b) => Math.abs(a - b) < 1e-9
    const keyState = (s, f) => (f.item ? s.items.find((x) => x.id === ctx.plotId)?.state?.['rot.01'] : s.state[f.key])
    const keyExpr = (s, f) => (f.item ? s.items.find((x) => x.id === ctx.plotId)?.exprs?.['rot.01'] : s.exprs[f.key])

    await open()
    await addRow('z=x^2+y^2')
    ctx.plotId = plotIdOf(await view())
    if (process.env.PF1_DEBUG) console.log(JSON.stringify((await view()).ids), ctx.plotId)
    assert.ok(ctx.plotId, `${mode}: 曲面の行`)

    const FIELDS = fieldsFor(ctx)
    // 直すときに途中の欄から流す（PF1_FROM=鍵。それより前の欄が作る 4 次元・座標系は作らないので、後の時間の確かめは通らないことがある）
    // PF1_FROM=fast なら 4 次元と a だけ作って、2D 断面の位置・断面の値の速い道の確かめだけ（直すとき）
    const fastOnly = process.env.PF1_FROM === 'fast'
    if (fastOnly) {
      await addRow('a=1')
      const w = FIELDS.find((f) => f.key === 'slice.3')
      await ctx.openCat(w.cat, w.prepare)
      await ctx.closeSettings()
    }
    let skipping = !!process.env.PF1_FROM
    for (const f of FIELDS) {
      if (skipping && f.key !== process.env.PF1_FROM) continue
      skipping = false
      const L = f.letter
      const tag = `${mode} ${f.key}`
      await f.open()
      const before = f.read(await stats())
      // (1) 文字の式を書く → 赤い枠とボタン、値は前のまま。スライダー・▶ は使えない
      await write(f, f.expr(L))
      let st = await waitFor(`${tag} (1) 誤り`, (s) => keyExpr(s, f) === f.expr(L) && keyState(s, f) && 'error' in keyState(s, f))
      assert.equal(f.read(st), before, `${tag} (1): 値は前のまま`)
      assert.ok(await invalid(f), `${tag} (1): 赤い枠`)
      assert.equal(await text(f), f.expr(L), `${tag} (1): 欄は式のまま`)
      if (f.slider) assert.ok(await disabled(f.slider), `${tag} (1): スライダーは使えない`)
      if (f.play) assert.ok(await disabled(f.play), `${tag} (1): ▶ は使えない`)
      const button = page.locator(`${f.within} .field-line.error button`, { hasText: `${L} のスライダーを追加` })
      assert.equal(await button.count(), 1, `${tag} (1): ボタン`)
      if (f === FIELDS[0] || f.item || f.key.startsWith('flat')) await shot(`${f.key}-1-error`)
      // (6) ボタンを押す前後で位置が同じ
      await button.scrollIntoViewIfNeeded()
      await settle(f)
      const p0 = await positions(f)
      // (2) ボタン → 一番上に L = 1、値は式の値
      await ctx.press(button)
      st = await waitFor(`${tag} (2) 値`, (s) => close(f.read(s), f.value(1)) && close(keyState(s, f)?.value, f.value(1)))
      const top = await page.evaluate(() => document.querySelector('aside math-field')?.value)
      assert.equal(top, `${L}=1`, `${tag} (2): 一番上の行`)
      assert.ok(!(await invalid(f)), `${tag} (2): 赤い枠が消える`)
      await settle(f)
      samePos(`${tag} (6)`, p0, await positions(f))
      const line = await page.locator(`${f.within} .field-line:not(.error)`).last().textContent()
      assert.ok(line.includes(`（${L} で動きます）`), `${tag} (2): 欄の下の 1 行 ${line}`)
      if (f === FIELDS[0] || f.item || f.key.startsWith('flat')) await shot(`${f.key}-2-value`)
      // (3) スライダーを 3 回動かす → 付いていく
      if (f.hide) await f.close()
      for (const v of f.moves) {
        await slide(L, v)
        st = await waitFor(`${tag} (3) ${L} = ${v}`, (s) => close(f.read(s), f.value(v)))
      }
      if (f.hide) await f.open()
      assert.equal(await text(f), f.expr(L), `${tag} (3): 欄の文字は式のまま`)
      // (4) 保存して開き直す → 式が残り、値も同じ
      await page.waitForTimeout(900) // 自動保存（0.5 秒）
      await open()
      const last = f.value(f.moves.at(-1))
      st = await waitFor(`${tag} (4) 開き直し`, (s) => keyExpr(s, f) === f.expr(L) && close(keyState(s, f)?.value, last) && close(f.read(s), last))
      await f.open()
      assert.equal(await text(f), f.expr(L), `${tag} (4): 欄は式`)
      // (5) 数を書く → 外れる（スライダー・▶ がまた使える）
      await write(f, String(f.number))
      st = await waitFor(`${tag} (5) 外れる`, (s) => keyExpr(s, f) === undefined && close(f.read(s), f.number))
      if (f.slider) assert.ok(!(await disabled(f.slider)), `${tag} (5): スライダーがまた使える`)
      if (f.play) assert.ok(!(await disabled(f.play)), `${tag} (5): ▶ がまた使える`)
      if (f.hide) await f.close()
      await slide(L, 1)
      await page.waitForTimeout(300)
      assert.ok(close(f.read(await stats()), f.number), `${tag} (5): 外れたら付いていかない`)
      summary.push(`${tag}: (1)〜(6) 通った`)
    }

    // PF1_FROM=pane なら小窓の範囲だけ（直すとき）
    const paneOnly = process.env.PF1_FROM === 'pane' || fastOnly
    // 回転の ▶ の再生中に式を書くと止まる・⟲ で外れて 0° に戻る（曲面の行だけの回転の xz。全体の回転は、それで描く行が無いと ▶ がすぐ止まる）
    if (!paneOnly) {
      const f = { within: '.row-settings', label: 'xz 平面の回転角（度）' }
      await ctx.openRowRotation()
      const gid = -ctx.plotId
      const own = (s) => s.values.own.find((o) => o.id === ctx.plotId)?.rotation ?? []
      await ctx.press(page.locator('.row-settings button[aria-label="xz の回転を再生する"]'))
      await waitFor('xz の再生', (s) => (s.values.playing.rot[gid] ?? []).includes(1))
      const L = FIELDS.at(-1).letter // 上の欄の確かめで足したスライダー
      await write(f, L)
      let st = await waitFor('再生中に式を書くと止まる', (s) => s.items.find((x) => x.id === ctx.plotId)?.exprs?.['rot.02'] === L && !(s.values.playing.rot[gid] ?? []).includes(1))
      st = await waitFor(`xz は ${L} の値`, (s) => close(own(s)[1], s.items.find((x) => x.id === ctx.plotId)?.state?.['rot.02']?.value))
      await ctx.press(page.locator('.row-settings button[aria-label="xz の回転を 0° に戻す"]'))
      st = await waitFor('⟲ で外れる', (s) => s.items.find((x) => x.id === ctx.plotId)?.exprs?.['rot.02'] === undefined && own(s)[1] === 0)
      await ctx.closeRow()
      summary.push(`${mode}: 回転の ▶ の再生中に式を書くと止まる・⟲ で外れて 0°`)
    }

    // 10 個の欄を a の式にして、a の ▶ で動かしたときの 1 回の計算の時間（3D・4 次元。断面の値 w は速い道の数も見る）
    if (!paneOnly) {
      await ctx.closeSettings()
      await ctx.closeRow()
      if ((await page.locator('button.mode-toggle').textContent()).trim() === '3D') await ctx.press(page.locator('button.mode-toggle'))
      await page.waitForTimeout(900)
      // 保存に式を足して開き直す（欄を 1 つずつ書くのと同じ結び付け。鍵は欄の表と同じ）
      await page.evaluate(() => {
        const id = localStorage.getItem('graphploter:current')
        const raw = localStorage.getItem(`graphploter:graph:${id}`)
        const g = JSON.parse(raw)
        const s = g.state ?? g
        s.fieldExprs = {
          perspective: '10a',
          'space.perspective': '5a',
          'cut.pos': 'a/2',
          'slice.3': 'a/4',
          'rot.01': '10a',
          'rot.12': '20a',
          'rot.03': '-10a',
          'center.0': 'a',
          'center.1': '-a',
          'coord.1.morph': 'a/10',
        }
        localStorage.setItem(`graphploter:graph:${id}`, JSON.stringify(g))
      })
      await open()
      await waitFor('10 個の式', (s) => Object.keys(s.exprs).length === 10 && Object.values(s.state).every((x) => x && 'value' in x))
      const n0 = (await stats()).ms.length
      await page.evaluate(() => document.querySelector('button.play[aria-label="a を自動で動かす"]')?.click())
      await page.waitForTimeout(4000)
      await page.evaluate(() => document.querySelector('button.play[aria-label="a を止める"]')?.click())
      const st = await stats()
      const runs = st.ms.slice(Math.max(0, n0 - 200)).filter(([n]) => n === 10)
      const median = (xs) => [...xs].sort((p, q) => p - q)[Math.floor(xs.length / 2)]
      assert.ok(runs.length >= 10, `${mode}: ▶ で欄が動かない（${runs.length} 回）`)
      summary.push(
        `${mode}: 10 個の欄を a の ▶ で ${runs.length} 回。1 回の中央値: 計算 ${median(runs.map((r) => r[1])).toFixed(3)} ms・値を入れるまで ${median(runs.map((r) => r[2])).toFixed(3)} ms`,
      )
      await shot('10-play')
    }

    // 2D 断面の位置・断面の値 w を a の ▶ で動かす: 画素ごとに描けている式は、動かしている間は頼まない（速い道）
    // （上の時間の確かめの 10 個の式は外し、断面の値 w = a/4 だけを残す。4 次元の遠近感の式が残っていると、a が動くたびに全部の行を頼む）
    if (!paneOnly || fastOnly) {
      // ▶ を止めた後の自動保存（0.5 秒）を待ってから書き換える（待たないと、開き直す時の pagehide の保存が 10 個の式で上書きする）
      await page.waitForTimeout(1200)
      await page.evaluate(() => {
        const id = localStorage.getItem('graphploter:current')
        const g = JSON.parse(localStorage.getItem(`graphploter:graph:${id}`))
        const s = g.state ?? g
        s.fieldExprs = { 'slice.3': 'a/4' }
        localStorage.setItem(`graphploter:graph:${id}`, JSON.stringify(g))
      })
      await open()
      await waitFor('式は w = a/4 だけ', (s) => JSON.stringify(s.exprs) === JSON.stringify({ 'slice.3': 'a/4' }))
      await addRow('x^2+y^2+z^2+w^2=4')
      await ctx.openFlat()
      // 画素ごとに描けるまで待つ（前の欄の確かめで行・座標系が多く、重い時がある）
      let sphere
      for (let t0 = Date.now(); Date.now() - t0 < 20000; await page.waitForTimeout(250)) {
        sphere = (await view()).ids.find((r) => r.latex === 'x^2+y^2+z^2+w^2=4')
        if (sphere?.gpu) break
      }
      if (process.env.PF1_DEBUG) console.log('gpu', sphere)
      assert.ok(sphere?.gpu, `${mode}: 球が画素ごとに描けていない ${JSON.stringify(sphere)}`)
      await write({ within: '.flat-slice', label: '断面の位置 z' }, 'a/2')
      await waitFor('位置 = a/2', (s) => s.exprs['flat.pos.2'] === 'a/2' && s.state['flat.pos.2'] && 'value' in s.state['flat.pos.2'])
      await page.waitForTimeout(1500)
      const v0 = await view()
      await page.evaluate(() => document.querySelector('button.play[aria-label="a を自動で動かす"]')?.click())
      await page.waitForTimeout(3000)
      const v1 = await view()
      await page.evaluate(() => document.querySelector('button.play[aria-label="a を止める"]')?.click())
      const req = (v) => v.requests[sphere.id] ?? 0
      assert.ok(v1.fields.flatPosChanges - v0.fields.flatPosChanges >= 10, `${mode}: a の ▶ で 2D 断面の位置が動かない（${v0.fields.flatPosChanges} → ${v1.fields.flatPosChanges}）`)
      assert.ok(v1.fields.sliceFastSkips > v0.fields.sliceFastSkips, `${mode}: 断面の値 w が速い道を通らない（${v0.fields.sliceFastSkips} → ${v1.fields.sliceFastSkips}）`)
      assert.ok(req(v1) - req(v0) <= 1, `${mode}: 動かしている間に球を頼んだ（${req(v0)} → ${req(v1)}）${JSON.stringify({ exprs: v1.fields.exprs, items: v1.fields.items.filter((x) => Object.keys(x.exprs).length).map((x) => x.exprs) })}`)
      summary.push(
        `${mode}: a の ▶ で 2D 断面の位置 ${v1.fields.flatPosChanges - v0.fields.flatPosChanges} 回・w の速い道 ${v1.fields.sliceFastSkips - v0.fields.sliceFastSkips} 回、その間の球の頼み ${req(v1) - req(v0)} 回`,
      )
      await shot('11-flat-play')
    }

    // 小窓の範囲（A13）: -c・c と -2・2 → 「c のスライダーを追加」→ c を 1 → 3 で横が ±3
    {
      await page.evaluate(() => localStorage.clear())
      await open()
      for (const l of ['a=1', 'b=1', String.raw`\left(a,b\right)`, 'y=ax^2+b']) await addRow(l)
      if ((await page.locator('button.mode-toggle').textContent()).trim() === '2D') await ctx.press(page.locator('button.mode-toggle'))
      const pointGear = async () => {
        // 行の並び = __view2d().ids の並び（点の行の数式の欄の value は組の中身だけを返すことがあるので、式で探す）
        const k = (await view()).ids.findIndex((r) => r.latex.replace(/\\left|\\right|\s/g, '') === '(a,b)')
        return page.locator('aside li.item').nth(k).locator('button[aria-label="式の設定"]')
      }
      const openPoint = async () => {
        if (!(await page.locator('.row-settings').count())) await ctx.press(await pointGear())
        await page.locator('.row-settings').waitFor()
        const on = page.locator('.row-settings label.check', { hasText: 'この点で小窓を動かす' }).locator('input')
        if (!(await on.isChecked())) await ctx.press(on)
        await page.locator('.row-settings math-field[aria-label="小窓の x の最小"]').waitFor()
      }
      await openPoint()
      const pane = (side) => ({ within: '.row-settings', label: `小窓の ${side}` })
      for (const [side, v] of [['x の最小', '-c'], ['x の最大', 'c'], ['y の最小', '-2'], ['y の最大', '2']]) await write(pane(side), v)
      const note = page.locator('.row-settings .pane-note.two')
      await page.waitForTimeout(500)
      const noteText = await note.textContent()
      assert.ok(noteText.includes("変数 'c' はここでは使えません") && !noteText.includes('パラメータとして定義してください'), `${mode}: 小窓の範囲の誤り ${noteText}`)
      const add = note.locator('button', { hasText: 'c のスライダーを追加' })
      assert.equal(await add.count(), 1, `${mode}: 小窓の範囲のボタン`)
      await shot('12-pane-error')
      // 押す時の送り（scrollIntoViewIfNeeded）を先に済ませてから比べる（スマホでキーボードを出したままだと ⚙ の中の見える所が狭い）
      await add.scrollIntoViewIfNeeded()
      await page.waitForTimeout(phone ? 600 : 200)
      const a0 = await page.evaluate(() => [...document.querySelectorAll('.row-settings :is(input, button, math-field, select)')].filter((el) => !el.classList.contains('pane-add')).map((el) => [el.getBoundingClientRect().left, el.getBoundingClientRect().top]))
      await ctx.press(add)
      await waitFor('c = 1 で ±1', (s) => JSON.stringify(s.values.paneRange) === JSON.stringify([-1, 1, -2, 2]))
      if (process.env.PF1_DEBUG) await shot('13-pane-after')
      const a1 = await page.evaluate(() => [...document.querySelectorAll('.row-settings :is(input, button, math-field, select)')].filter((el) => !el.classList.contains('pane-add')).map((el) => [el.getBoundingClientRect().left, el.getBoundingClientRect().top]))
      assert.deepEqual(a1, a0, `${mode}: 小窓のボタンを押す前後で ⚙ の操作が動いた`)
      await ctx.closeRow()
      await slide('c', 3)
      await waitFor('c = 3 で ±3', (s) => JSON.stringify(s.values.paneRange) === JSON.stringify([-3, 3, -2, 2]))
      await openPoint()
      await shot('13-pane-value')
      summary.push(`${mode}: 小窓の範囲 -c・c に「c のスライダーを追加」、c を 1 → 3 で横の範囲が ±3`)
    }

    assert.deepEqual(errors, [], `${mode}: console の誤り`)
    summary.push(`${mode}: PF1 の欄で console の誤り 0`)
  } catch (e) {
    // 落ちた所までに通ったものも出す
    e.message = `${summary.join('\n')}\n${e.message}`
    throw e
  } finally {
    await page.close()
  }
  return summary
}

// 単独で流す
if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { chromium } = await import('playwright-core')
  const args = process.argv.slice(2)
  let url = 'http://localhost:5173/'
  let shots = null
  let only = null
  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--shots') shots = args[++i]
    else if (args[i] === '--only') only = args[++i]
    else url = args[i]
  }
  const withStats = url.includes('?') ? `${url}&framestats=1` : `${url.replace(/\/?$/, '/')}?framestats=1`
  const browser = await chromium.launch({
    ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
    args: ['--enable-unsafe-swiftshader'],
  })
  try {
    for (const mode of ['pc', 'phone']) {
      if (only && only !== mode) continue
      for (const s of await checkPanelFields(browser, mode, { url: withStats, shots })) console.log(s)
    }
    console.log('check-param-fields-pf1: すべて通った')
  } catch (e) {
    console.error(e)
    process.exitCode = 1
  } finally {
    await browser.close()
  }
}
