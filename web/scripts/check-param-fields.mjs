// 数だけの欄にパラメータの式を書く（文書 20）の確かめ。開発サーバーを立ててから:
//
//   node scripts/check-param-fields.mjs [URL] [--shots 絵の置き場] [--only pc|phone]
//
// 欄の表（FIELDS）の欄ごとに、PC（1400×860・マウス）とスマホ（390×844・指）の幅で:
//   (1) 欄に文字（a など）を書く → 赤い枠と「a のスライダーを追加」。値は前のまま
//   (2) ボタン → 一覧の一番上に a = 1、欄の値が 1
//   (3) a のスライダーを 3 回動かす → 値が付いていく（欄の文字は式のまま）
//   (4) 保存して開き直す → 式が残り、値も同じ
//   (5) 欄に数を書く → 式が外れる
//   (6) ボタンを押す前後で、欄と同じまとまりの操作（6 つの欄・リセットのボタン）の位置が同じ（0.5 px 以内）。スマホはシートとカードの上端も
// ほかに: 表示範囲の -a・a で a を 2 → −2（逆にならない・理由が出る）、数と 2π の欄は結ばない、リセットで外れる、
// 古い保存（fieldExprs の無い保存）が保存した数で開く、6 つの欄を a で決めて ▶ にした時の updateFieldExprs の時間。
// PF1〜PF3 は FIELDS に欄を足す（open で欄を出し、read で今の値を読む）。PF1 の欄（全体の設定の残り A2〜A13）は
// check-param-fields-pf1.mjs（欄ごとに別の欄のまとまり・パネルを開くので、欄の表と手順を分けた。同じ幅のページをもう 1 つ開いて流す）。
// ブラウザは自分で起こしたものだけ閉じる（Chrome をまとめて止めない）
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'
import { join } from 'node:path'
import { checkPanelFields } from './check-param-fields-pf1.mjs'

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

/** 表示範囲の 6 つの欄（A1）。letter は (1) で書く文字（欄ごとに別の名前にして、前の欄のスライダーと重ねない） */
const DOMAIN = ['xmin', 'xmax', 'ymin', 'ymax', 'zmin', 'zmax']
const LETTERS = ['a', 'b', 'c', 'd', 'k', 'm']
const FIELDS = DOMAIN.map((k, i) => ({
  key: `domain.${k}`,
  letter: LETTERS[i],
  label: `${k[0]} の${k.endsWith('min') ? '最小値' : '最大値'}`,
  /** (3) で動かす値（最小 < 最大を保つ） */
  moves: [2, 3, 4],
  /** (5) で書く数 */
  number: k.endsWith('min') ? -3 : 5,
  open: openRange,
  read: (st) => st.domain[k],
}))

async function openRange(ctx) {
  const { page } = ctx
  if (!(await page.locator('.settings-card').count())) await ctx.press(page.getByRole('button', { name: '設定', exact: true }))
  await page.locator('.settings-card').waitFor()
  if (!(await page.locator('.settings-card .ranges').count())) {
    if (await page.locator('.settings-card button.back').count()) await ctx.press(page.locator('.settings-card button.back'))
    await ctx.press(page.locator('.settings-card .cat', { hasText: '表示範囲' }))
  }
  await page.locator('.settings-card .ranges').waitFor()
}

const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
const summary = []
try {
  for (const mode of ['pc', 'phone']) {
    if (only && only !== mode) continue
    const phone = mode === 'phone'
    const page = await browser.newPage(
      phone ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true } : { viewport: { width: 1400, height: 860 } },
    )
    const errors = []
    page.on('pageerror', (e) => errors.push(`pageerror: ${e}`))
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 300))
    })
    // 最初の 1 回だけ保存を消す。strip-field-exprs が立っていたら、開く前に保存から式を消す（古い版の保存と同じ形）
    await page.addInitScript(() => {
      if (!sessionStorage.getItem('pf-cleared')) {
        localStorage.clear()
        sessionStorage.setItem('pf-cleared', '1')
      }
      if (sessionStorage.getItem('strip-field-exprs')) {
        sessionStorage.removeItem('strip-field-exprs')
        const id = localStorage.getItem('graphploter:current')
        const raw = id && localStorage.getItem(`graphploter:graph:${id}`)
        if (raw) {
          const g = JSON.parse(raw)
          const s = g.state ?? g
          delete s.fieldExprs
          localStorage.setItem(`graphploter:graph:${id}`, JSON.stringify(g))
        }
      }
    })
    const ctx = {
      page,
      /** 押す（PC はマウス、スマホは指。配置が動いた直後のタップは守り（ML3）が捨てるので、押す前に落ち着くのを待つ） */
      async press(locator) {
        await locator.first().scrollIntoViewIfNeeded()
        await page.waitForTimeout(phone ? 500 : 100)
        if (phone) {
          const b = await locator.first().boundingBox()
          await page.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2)
        } else await locator.first().click()
        await page.waitForTimeout(300)
      },
    }
    const stats = () => page.evaluate(() => window.__view2d().fields)
    const waitFor = async (what, fn, ms = 15000) => {
      const t0 = Date.now()
      for (;;) {
        const st = await stats()
        if (fn(st)) return st
        if (Date.now() - t0 > ms) throw new Error(`${mode}: ${what} にならない: ${JSON.stringify(st)}`)
        await page.waitForTimeout(100)
      }
    }
    const open = async () => {
      await page.goto(withStats)
      await page.locator('main.viewer canvas').waitFor()
      await page.waitForFunction(() => !!window.__viewer && !!window.__view2d)
      await page.waitForTimeout(800)
    }
    /** 式の行を足す（空の式の欄に書いて「式を追加」） */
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
    const field = (label) => page.locator(`.settings-card .ranges math-field[aria-label="${label}"]`)
    /** 欄に書く（入って、書いて、出る） */
    const write = async (label, latex) => {
      await field(label).evaluate((mf, l) => {
        mf.focus()
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, latex)
      await page.waitForTimeout(200)
      await field(label).evaluate((mf) => mf.blur())
      await page.waitForTimeout(400)
    }
    const fieldText = (label) => field(label).evaluate((mf) => mf.value)
    const invalid = (label) => field(label).evaluate((mf) => !!mf.closest('.num')?.classList.contains('invalid'))
    /** スライダーを動かす（つまみを動かしたのと同じ input） */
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
    /** (6) の位置: 6 つの欄・リセットのボタン（スマホはシートとカードの上端も） */
    const positions = () =>
      page.evaluate(() => {
        const r = (el) => (el ? [Math.round(el.getBoundingClientRect().left * 10) / 10, Math.round(el.getBoundingClientRect().top * 10) / 10] : null)
        return {
          fields: [...document.querySelectorAll('.settings-card .ranges math-field')].map(r),
          reset: r(document.querySelector('.settings-card .range-reset')),
          card: r(document.querySelector('.settings-card')),
          sheet: r(document.querySelector('aside.panel')),
        }
      })
    const samePos = (what, a, b) => {
      const flat = (p) => [...p.fields.flat(), ...(p.reset ?? []), ...(p.card ?? []), ...(p.sheet ?? [])]
      const fa = flat(a)
      const fb = flat(b)
      assert.equal(fa.length, fb.length, `${what}: 数が違う`)
      fa.forEach((v, i) => assert.ok(Math.abs(v - fb[i]) <= 0.5, `${what}: 位置が動いた ${JSON.stringify(a)} → ${JSON.stringify(b)}`))
    }
    const shot = async (name) => {
      if (shots) await page.screenshot({ path: join(shots, `${mode}-${name}.png`) })
    }
    const settle = async () => {
      let last = ''
      for (let same = 0, i = 0; same < 4 && i < 60; i++) {
        await page.waitForTimeout(80)
        const now = JSON.stringify(await positions())
        same = now === last ? same + 1 : 0
        last = now
      }
      await page.waitForTimeout(phone ? 500 : 100)
    }

    await open()
    await addRow('z=x^2+y^2')
    await openRange(ctx)

    // 壊してはいけない: 数と 2π の欄は結ばない（-2π は −6.283185307）
    await write('x の最小値', '-2\\pi')
    let st = await waitFor('-2π', (s) => Math.abs(s.domain.xmin + 2 * Math.PI) < 1e-9)
    assert.deepEqual(st.exprs, {}, `${mode}: 2π は結ばない`)
    await write('x の最小値', '-3')
    st = await waitFor('-3', (s) => s.domain.xmin === -3)
    assert.deepEqual(st.exprs, {})
    await ctx.press(page.locator('.settings-card .range-reset'))
    await waitFor('リセット', (s) => s.domain.xmin === -10)

    for (const f of FIELDS) {
      const L = f.letter
      const tag = `${mode} ${f.key}`
      const before = f.read(await stats())
      // (1) 文字を書く → 赤い枠とボタン、値は前のまま
      await write(f.label, L)
      st = await waitFor(`${tag} (1) 誤り`, (s) => s.exprs[f.key] === L && s.state[f.key] && 'error' in s.state[f.key])
      assert.equal(f.read(st), before, `${tag} (1): 値は前のまま`)
      assert.ok(await invalid(f.label), `${tag} (1): 赤い枠`)
      assert.equal(await fieldText(f.label), L, `${tag} (1): 欄は式のまま`)
      const button = page.locator('.settings-card .field-line.error button', { hasText: `${L} のスライダーを追加` })
      assert.equal(await button.count(), 1, `${tag} (1): ボタン`)
      if (f === FIELDS[0]) await shot('1-error')
      // (6) ボタンを押す前後で位置が同じ（押せる所まで送ってから測る。送るのは押す前の利用者の操作）
      await button.scrollIntoViewIfNeeded()
      await settle()
      const p0 = await positions()
      // (2) ボタン → 一番上に L = 1、値 1
      await ctx.press(button)
      st = await waitFor(`${tag} (2) 値 1`, (s) => f.read(s) === 1 && s.state[f.key]?.value === 1)
      const top = await page.evaluate(() => document.querySelector('aside math-field')?.value)
      assert.equal(top, `${L}=1`, `${tag} (2): 一番上の行`)
      assert.ok(!(await invalid(f.label)), `${tag} (2): 赤い枠が消える`)
      await settle()
      samePos(`${tag} (6)`, p0, await positions())
      const line = await page.locator('.settings-card .field-line').first().textContent()
      assert.match(line, new RegExp(`= 1（${L} で動きます）`), `${tag} (2): 欄の下の 1 行`)
      if (f === FIELDS[0]) await shot('2-value')
      // (3) スライダーを 3 回動かす → 付いていく
      for (const v of f.moves) {
        await slide(L, v)
        st = await waitFor(`${tag} (3) ${L} = ${v}`, (s) => f.read(s) === v)
        assert.equal(await fieldText(f.label), L, `${tag} (3): 欄の文字は式のまま`)
      }
      // (4) 保存して開き直す → 式が残り、値も同じ
      await page.waitForTimeout(900) // 自動保存（0.5 秒）
      await open()
      st = await waitFor(`${tag} (4) 開き直し`, (s) => s.exprs[f.key] === L && s.state[f.key]?.value === f.moves.at(-1) && f.read(s) === f.moves.at(-1))
      await openRange(ctx)
      assert.equal(await fieldText(f.label), L, `${tag} (4): 欄は式`)
      // (5) 数を書く → 外れる
      await write(f.label, String(f.number))
      st = await waitFor(`${tag} (5) 外れる`, (s) => !(f.key in s.exprs) && f.read(s) === f.number)
      await slide(L, 1)
      await page.waitForTimeout(300)
      assert.equal(f.read(await stats()), f.number, `${tag} (5): 外れたら付いていかない`)
      // 次の欄のために既定の範囲へ
      await ctx.press(page.locator('.settings-card .range-reset'))
      await waitFor(`${tag} リセット`, (s) => s.domain.xmin === -10 && s.domain.xmax === 10 && s.domain.zmax === 6)
      summary.push(`${tag}: (1)〜(6) 通った`)
    }

    // 表示範囲が逆にならない: x の最小 = -a・最大 = a で a を 2 → −2
    await write('x の最小値', '-a')
    await write('x の最大値', 'a')
    await slide('a', 2)
    await waitFor('-a・a で a = 2', (s) => s.domain.xmin === -2 && s.domain.xmax === 2)
    let lastGood = [-2, 2]
    for (const v of [1, 0.5, 0, -1, -2]) {
      await slide('a', v)
      await page.waitForTimeout(250)
      st = await stats()
      assert.ok(st.domain.xmin < st.domain.xmax, `${mode}: a = ${v} で逆になった ${JSON.stringify(st.domain)}`)
      if (v > 0) {
        await waitFor(`a = ${v}`, (s) => s.domain.xmin === -v && s.domain.xmax === v && s.note === '')
        lastGood = [-v, v]
      } else {
        st = await waitFor(`a = ${v} の理由`, (s) => s.note.includes('最小値が最大値以上'))
        assert.deepEqual([st.domain.xmin, st.domain.xmax], lastGood, `${mode}: a = ${v} は前の組のまま`)
      }
    }
    await shot('3-inverted')
    await slide('a', 3)
    await waitFor('a = 3 で戻る', (s) => s.domain.xmin === -3 && s.domain.xmax === 3 && s.note === '')
    summary.push(`${mode}: -a・a で a を 2 → −2 にしても逆にならない（a ≤ 0 は前の組 ${JSON.stringify(lastGood)} と理由）`)

    // 時間: 6 つの欄を a の式にして、a の ▶ で動かす
    const exprs = { xmin: '-a-1', xmax: 'a+1', ymin: '-2a-1', ymax: '2a+1', zmin: '-a-1', zmax: 'a+1' }
    for (const k of DOMAIN) await write(`${k[0]} の${k.endsWith('min') ? '最小値' : '最大値'}`, exprs[k])
    await waitFor('6 つの式', (s) => Object.keys(s.exprs).length === 6 && Object.values(s.state).every((x) => 'value' in x))
    await page.evaluate(() => document.querySelector('button.play[aria-label="a を自動で動かす"]')?.click())
    await page.waitForTimeout(4000)
    await page.evaluate(() => document.querySelector('button.play[aria-label="a を止める"]')?.click())
    st = await stats()
    const runs = st.ms.filter(([n]) => n === 6)
    const median = (xs) => [...xs].sort((p, q) => p - q)[Math.floor(xs.length / 2)]
    const evalMs = median(runs.map((r) => r[1]))
    const totalMs = median(runs.map((r) => r[2]))
    assert.ok(runs.length >= 10, `${mode}: ▶ で欄が動かない（${runs.length} 回）`)
    summary.push(`${mode}: 6 つの欄を ▶ で ${runs.length} 回。1 回の中央値: 計算 ${evalMs.toFixed(3)} ms・値を入れるまで ${totalMs.toFixed(3)} ms`)
    await shot('4-play')

    // 開き直すと式で開く → 古い保存（式なし）は保存した数で開く
    await page.waitForTimeout(900)
    const saved = (await stats()).domain
    await page.evaluate(() => sessionStorage.setItem('strip-field-exprs', '1'))
    await open()
    await page.waitForTimeout(1500)
    st = await stats()
    assert.deepEqual(st.exprs, {}, `${mode}: 古い保存に式は無い`)
    assert.deepEqual(st.domain, saved, `${mode}: 古い保存は保存した数で開く`)
    summary.push(`${mode}: 古い保存（式なし）は保存した数 ${JSON.stringify(saved)} で開く`)

    assert.deepEqual(errors, [], `${mode}: console の誤り`)
    summary.push(`${mode}: console の誤り 0`)
    await page.close()
    // PF1 の欄（全体の設定の残り A2〜A13）
    summary.push(...(await checkPanelFields(browser, mode, { url: withStats, shots })))
  }
  for (const s of summary) console.log(s)
  console.log('check-param-fields: すべて通った')
} catch (e) {
  for (const s of summary) console.log(s)
  console.error(e)
  process.exitCode = 1
} finally {
  await browser.close()
}
