// 多変数関数の定義の行の見方（src/lib/multiRow.ts・MultiStrip.svelte）を、手元の Chrome で実際に操作して確かめる。
//
//   node scripts/check-multi-row.cjs [--base http://localhost:5191] [--shots 絵を置く所]
//
// 見ること: 打った直後に図が出る。見方・スライダーの前後で、一覧の位置が動かない。ほかの行から見れば f の定義のまま。
// 保存して開き直すと同じ図。前に保存した（見方の無い）定義の行は、図を足さない。幅 390。
// 開発サーバーは別に立てておく。
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const shots = opt('--shots', '')
const failures = []
const check = (name, got, want) => {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) failures.push(name)
  console.log(`${ok ? 'ok' : 'NG'}  ${name}${ok ? '' : `\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`}`)
}
async function open(browser, mobile) {
  const page = await (await browser.newContext(mobile ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : { viewport: { width: 1280, height: 900 } })).newPage()
  page.errors = []
  page.on('pageerror', (e) => page.errors.push(e.message))
  page.on('console', (m) => m.type() === 'error' && page.errors.push(m.text().slice(0, 300)))
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  await page.waitForTimeout(800)
  return page
}
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await page.waitForTimeout(1500)
}
const places = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item, .multi-strip .buttons')].map((e) => { const r = e.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)] }))
const kinds = (page) => page.evaluate(() => [...document.querySelectorAll('aside li.item')].map((li) => (li.querySelector('.status .info, .status .error')?.textContent ?? '').trim().split(' · ')[0].replace(/（\d+³）/, '')).filter(Boolean))
/** 普通の値の行の「厳密値を計算中…」が消えて落ち着くまで待つ（見方の操作とは別の動き） */
const calm = async (page) => {
  for (let same = 0, last = ''; same < 4; ) {
    const now = await page.evaluate(() => document.querySelector('aside').innerText.includes('計算中')) ? '' : JSON.stringify(await places(page))
    same = now && now === last ? same + 1 : 0
    last = now
    await page.waitForTimeout(500)
  }
}
const press = async (page, label) => {
  await page.evaluate((t) => [...document.querySelectorAll('.multi-strip button')].find((b) => b.textContent.trim() === t).click(), label)
  await page.waitForTimeout(700)
  // 重い計算の途中の文（「計算に 2 秒かかっています」）を、種類と読まない
  await page.waitForFunction(() => !/計算中|かかっています/.test(document.querySelector('aside').innerText), null, { timeout: 20000 }).catch(() => {})
  await page.waitForTimeout(500)
}
const slide = async (page, name, v) => {
  await page.evaluate(([n, v]) => {
    const r = document.querySelector(`.multi-strip input[aria-label="${n} の値"]`)
    r.value = v
    r.dispatchEvent(new Event('input', { bubbles: true }))
  }, [name, v])
  await page.waitForTimeout(700)
}
const value = (page, name) => page.evaluate((n) => document.querySelector(`.multi-strip input[aria-label="${n} の値"]`).parentElement.querySelector('.value').textContent, name)

/** 式, 打った直後の種類, [見方, 種類]… */
const TYPES = [
  ['3 変数', 'f\\left(x,y,z\\right)=x^2+y^2-z^2', '3 変数の関数の値', [['等値面', '陰関数'], ['霧', '3 変数の関数の値'], ['3 断面', '3 変数の関数の値'], ['3 断面', 'f の定義']]],
  ['ほかの文字', 'g\\left(a,b,c\\right)=a^2+b^2+c^2', '3 変数の関数の値', [['霧', '3 変数の関数の値']]],
  ['4 変数', 'f\\left(x,y,z,w\\right)=xw+yz', '3 変数の関数の値', [['霧', '3 変数の関数の値'], ['等値面', '陰関数']]],
  ['平面から空間', 'F\\left(x,y\\right)=\\left(x\\cos y,x\\sin y,y\\right)', '媒介変数表示の曲面', [['曲面', 'F の定義（ベクトル場）']]],
  ['空間から平面', 'F\\left(x,y,z\\right)=\\left(x^2+y^2,z\\right)', 'F の定義（ベクトル場）', [['交線', '連立方程式の曲線'], ['成分 1', '陰関数'], ['成分 1', 'F の定義（ベクトル場）']]],
  ['4 変数から空間', 'F\\left(x,y,z,w\\right)=\\left(xw,yw,zw\\right)', 'ベクトル場', [['成分 2', '陰関数']]],
  ['4 成分の曲線', 'p\\left(s\\right)=\\left(\\cos s,\\sin s,\\cos2s,\\sin2s\\right)', '媒介変数表示の曲線', [['残りを色に', '媒介変数表示の曲線']]],
]
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-position=40,40'] })
  for (const [name, latex, first, steps] of TYPES) {
    const page = await open(browser)
    await type(page, latex)
    // 位置は、計算が終わる前から同じ
    const early = await places(page)
    await page.waitForFunction(() => document.querySelector('aside li.item .status .info, aside li.item .status .error'), null, { timeout: 15000 }).catch(() => {})
    await calm(page)
    check(`${name}: 打った直後の図`, (await kinds(page))[0], first)
    const at = early
    for (const [label, kind] of steps) {
      await press(page, label)
      check(`${name}: ${label} → ${kind}`, (await kinds(page))[0], kind)
      check(`${name}: ${label} の前後で位置は同じ`, await places(page), at)
    }
    if (shots) await page.screenshot({ path: `${shots}/multi-${TYPES.findIndex((t) => t[0] === name)}.png` })
    check(`${name}: console の誤り`, page.errors, [])
    await page.context().close()
  }
  {
    // ほかの行から見れば定義のまま。値・残りの引数を動かしても位置は同じ。保存して開き直しても同じ
    const page = await open(browser)
    await type(page, 'f\\left(x,y,z,w\\right)=x^2+y^2+z^2-w^2')
    await type(page, 'f\\left(1,2,3,1\\right)')
    // 打った行（空の行を飛ばして、式で探す）の、画面に出ている値
    const text = () => page.evaluate(() => [...document.querySelectorAll('aside li.item')].find((li) => li.querySelector('math-field')?.value.includes('1,2,3,1'))?.innerText ?? '行が無い')
    check('ほかの行の f(1, 2, 3, 1) = 13', /(^|\D)13(\D|$)/.test(await text()) || (await text()), true)
    await press(page, '等値面')
    await calm(page)
    const at = await places(page)
    await slide(page, 'c', 8)
    await slide(page, 'w', 2)
    check('値のスライダー', [await value(page, 'c'), await value(page, 'w')], ['8', '2'])
    check('スライダーの前後で位置は同じ', await places(page), at)
    check('動かした後も定義のまま', /(^|\D)13(\D|$)/.test(await text()) || (await text()), true)
    await page.waitForTimeout(1500)
    await page.reload()
    await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
    await page.waitForFunction(() => document.querySelector('aside li.item .status .info'), null, { timeout: 30000 })
    await calm(page)
    check('開き直しても同じ', [(await kinds(page))[0], await value(page, 'c'), await value(page, 'w'), await places(page)], ['陰関数', '8', '2', at])
    check('保存: console の誤り', page.errors, [])
    await page.context().close()
  }
  {
    const page = await open(browser, true)
    await type(page, 'f\\left(x,y,z,w\\right)=xw+yz')
    const sizes = await page.evaluate(() => {
      const s = document.querySelector('.multi-strip')
      return { over: s.scrollWidth > s.clientWidth + 1, small: [...s.querySelectorAll('.buttons button')].filter((b) => b.getBoundingClientRect().height < 43).length }
    })
    check('390: はみ出さない・指の幅', sizes, { over: false, small: 0 })
    const at = await places(page)
    await press(page, '霧')
    check('390: 霧の前後で位置は同じ', await places(page), at)
    // 残りの引数を動かしても、色の基準は同じ
    const scale = () => page.evaluate(() => document.querySelector('.multi-strip .bar').innerText)
    await slide(page, 'w', -4)
    const before = await scale()
    await slide(page, 'w', 5)
    check('390: 断面を替えても色の基準は同じ', await scale(), before)
    if (shots) await page.screenshot({ path: `${shots}/multi-m.png` })
    check('390: console の誤り', page.errors, [])
    await page.context().close()
  }
  await browser.close()
  console.log(failures.length ? `失敗 ${failures.length} 件` : '全部通った')
  process.exit(failures.length ? 1 : 0)
})()
