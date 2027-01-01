// スマホの幅（360・390・430 px）で、サンプルを順に開き、部品のはみ出し・重なり・押しにくい大きさ（44 px 未満）を探す。
//
//   xvfb-run -a node scripts/check-phone.cjs [--base http://localhost:5191] [--sizes 360x740,390x844,430x932] [--only 名前の一部]
//     [--list 名前のファイル] [--stride N] [--shard I/M] [--out 結果.json] [--shots 絵の置き場] [--settings] [--min 44]
//
// サンプルごとに一覧を空にし、幅は開いたまま替える。見るもの:
//   はみ出し: 窓か、横に送れる祖先の外へ出た部品。切れた題のボタン（… で省いていないもの）。一覧が横に送れてしまうこと
//   重なり:   押せるもの 2 つが、互いに 3 px より深く重なる所（枠の中どうし。浮いた札は、浮いた札どうし）
//   大きさ:   押せる所（::before・::after で広げた当たり判定と、包む label を含む）の縦か横が --min 未満
// --settings は、行ごとの ⚙ の全部のタブも開いて見る。同じ部品（部品の種類と文）は 1 回だけ数え、最初に出たサンプルを書く。
// --list はサンプルの名前を 1 行に 1 つ書いたファイル（--out の結果の cover が、全部の部品を 1 回は通る短い一覧になる）。
// 見つかれば終了コード 1。開発サーバー（npx vite --port 5191）は別に立てておく
const fs = require('node:fs')
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const sizes = opt('--sizes', '360x740,390x844,430x932').split(',').map((s) => s.split('x').map(Number))
const only = opt('--only', '')
const listed = opt('--list', '') ? new Set(fs.readFileSync(opt('--list', ''), 'utf8').split('\n').filter(Boolean)) : null
const stride = Number(opt('--stride', '1'))
const [shard, shards] = opt('--shard', '0/1').split('/').map(Number)
const outFile = opt('--out', '')
const shots = opt('--shots', '')
const MIN = Number(opt('--min', '44'))
const settings = args.includes('--settings')

/** ページの中で、今の画面の部品を全部測る */
function audit(MIN) {
  const PRESS = 'button, select, summary, a[href], input, textarea, math-field, [role=button], [role=radio], [role=tab], [role=menuitem], [role=checkbox], [role=slider]'
  const W = innerWidth
  const H = innerHeight
  const shown = (el) => {
    const r = el.getBoundingClientRect()
    return r.width > 0 && r.height > 0 && (!el.checkVisibility || el.checkVisibility({ visibilityProperty: true, opacityProperty: true }))
  }
  const plain = (s) => (s ?? '').replace(/\s+/g, ' ').trim().replace(/[-−]?\d+(\.\d+)?/g, '#').slice(0, 60)
  /** 部品の種類: Svelte の印（部品のファイルごとに違う）とクラス */
  const kind = (el) => {
    const own = [...el.classList].filter((c) => !/^(on|off|active|selected|svelte-)/.test(c)).join('.')
    const box = el.parentElement?.closest('[class]')
    return `${el.tagName.toLowerCase()}${own ? '.' + own : ''} < ${[...(box?.classList ?? [])].filter((c) => !c.startsWith('svelte-')).join('.')}`
  }
  const name = (el) => plain(el.getAttribute('aria-label') || el.innerText || el.title || el.placeholder || el.type)
  const scrollerX = (el) => {
    for (let e = el.parentElement; e && e !== document.body; e = e.parentElement) if (/auto|scroll|hidden|clip/.test(getComputedStyle(e).overflowX)) return e
    return null
  }
  const app = document.querySelector('.app')
  const skip = (el) => el.closest('.viewer-stage, .pane-canvas, #math-keyboard, math-field, .ML__latex, .ML__base, svg, .bench-report') && !el.matches('math-field')
  const all = [...app.querySelectorAll('*')].filter((el) => !skip(el) && shown(el))
  const out = []
  // --- はみ出し
  for (const el of all) {
    const r = el.getBoundingClientRect()
    const s = scrollerX(el)
    const sr = s?.getBoundingClientRect()
    const ox = s ? getComputedStyle(s).overflowX : ''
    const right = s ? Math.min(W, sr.right) : W
    const left = s ? Math.max(0, sr.left) : 0
    const over = Math.max(r.right - right, left - r.left)
    if (over > 1) {
      // 横に送るつもりの箱（縦は送らない）と、… で省く箱は別
      const intended = s && ((/auto|scroll/.test(ox) && !/auto|scroll/.test(getComputedStyle(s).overflowY)) || s.scrollWidth <= s.clientWidth + 1 || getComputedStyle(s).textOverflow === 'ellipsis' || /hidden|clip/.test(ox) && s.matches('.exact-math, .error, .info, .said, .line, .note'))
      if (!intended) out.push({ what: 'はみ出し', kind: kind(el), name: name(el), by: Math.round(over) })
    }
    if (el.matches('button, select') && el.innerText.trim() && el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el, '::after').position !== 'absolute' && getComputedStyle(el).textOverflow !== 'ellipsis' && getComputedStyle(el).overflowX !== 'auto') out.push({ what: '文が切れる', kind: kind(el), name: name(el), by: el.scrollWidth - el.clientWidth })
  }
  for (const el of all) if (/auto|scroll/.test(getComputedStyle(el).overflowY) && el.scrollWidth > el.clientWidth + 1 && el.matches('.panel-body, .card-body, .settings-body, .tab-body, .card, .shadow-card, .multi-card, .complex-more')) out.push({ what: '箱が横に送れる', kind: kind(el), name: '', by: el.scrollWidth - el.clientWidth })
  // --- 押せる所の大きさ（広げた当たり判定も入れる）
  const grown = (el) => {
    const r = el.getBoundingClientRect()
    const box = { l: r.left, t: r.top, r: r.right, b: r.bottom }
    for (const p of ['::before', '::after']) {
      const s = getComputedStyle(el, p)
      if (s.content === 'none' || s.position !== 'absolute' || s.pointerEvents === 'none') continue
      const m = s.transform === 'none' ? { e: 0, f: 0 } : new DOMMatrix(s.transform)
      const l = r.left + el.clientLeft + parseFloat(s.left) + m.e
      const t = r.top + el.clientTop + parseFloat(s.top) + m.f
      const w = parseFloat(s.width), h = parseFloat(s.height)
      if (![l, t, w, h].every(Number.isFinite)) continue
      box.l = Math.min(box.l, l); box.t = Math.min(box.t, t); box.r = Math.max(box.r, l + w); box.b = Math.max(box.b, t + h)
    }
    return box
  }
  const press = []
  for (const el of all) {
    if (!el.matches(PRESS) || el.disabled === true && el.matches('input[type=hidden]') || getComputedStyle(el).pointerEvents === 'none') continue
    const label = el.matches('input[type=checkbox], input[type=radio]') ? el.closest('label') : null
    const unit = label ?? el
    if (press.some((p) => p.el === unit)) continue
    const b = grown(unit)
    press.push({ el: unit, b, w: Math.round(b.r - b.l), h: Math.round(b.b - b.t), kind: kind(el), name: name(unit) || name(el), range: el.type === 'range' })
  }
  for (const p of press) if (p.h < MIN || p.w < MIN) out.push({ what: '小さい', kind: p.kind, name: p.name, size: `${p.w}x${p.h}`, by: MIN - Math.min(p.w, p.h) })
  // --- 重なり（見た目の箱どうし）
  const home = (el) => {
    for (let e = el.parentElement; e; e = e.parentElement) if (/auto|scroll/.test(getComputedStyle(e).overflowY)) return e
    return null
  }
  const boxes = press.map((p) => {
    const h = home(p.el)
    const r = p.el.getBoundingClientRect()
    const clip = h?.getBoundingClientRect()
    return { ...p, home: h, r, seen: { l: Math.max(r.left, clip?.left ?? 0), t: Math.max(r.top, clip?.top ?? 0), r: Math.min(r.right, clip?.right ?? W), b: Math.min(r.bottom, clip?.bottom ?? H) } }
  })
  for (let i = 0; i < boxes.length; i++) for (let k = i + 1; k < boxes.length; k++) {
    const a = boxes[i], b = boxes[k]
    if (a.el.contains(b.el) || b.el.contains(a.el)) continue
    const same = a.home === b.home
    const p = same && a.home ? { l: a.r.left, t: a.r.top, r: a.r.right, b: a.r.bottom } : a.seen
    const q = same && b.home ? { l: b.r.left, t: b.r.top, r: b.r.right, b: b.r.bottom } : b.seen
    const dx = Math.min(p.r, q.r) - Math.max(p.l, q.l)
    const dy = Math.min(p.b, q.b) - Math.max(p.t, q.t)
    if (dx <= 3 || dy <= 3) continue
    // シートの中の物と、シートに重ねた設定のカード・キーボードは、わざと重ねている
    const sheet = (x) => !!x.el.closest('aside.panel')
    if (sheet(a) !== sheet(b) && (a.el.closest('.settings-card') || b.el.closest('.settings-card'))) continue
    if (!same && sheet(a) && sheet(b)) continue
    out.push({ what: '重なり', kind: `${a.kind} ｜ ${b.kind}`, name: `${a.name} ｜ ${b.name}`, by: Math.round(Math.min(dx, dy)) })
  }
  const buttons = press.map((p) => ({ kind: p.kind, name: p.name, title: p.el.title, state: p.el.getAttribute('aria-pressed') }))
  return { out, buttons }
}

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  const ctx = await browser.newContext({ viewport: { width: sizes[0][0], height: sizes[0][1] }, deviceScaleFactor: 1, hasTouch: true, isMobile: true })
  const errors = []
  let page
  let label = ''
  const plain = async () => { if (!args.includes('--draw')) await page.evaluate(() => { window.__viewer.renderer.render = () => {} }) }
  /** サンプルを押した後: 読み直しが起きていれば、開き終わるまで待つ */
  const ready = async () => {
    await page.waitForFunction(() => !!document.querySelector('.app .panel-body') && !!window.__viewer, null, { timeout: 60000 })
    await plain()
  }
  const fresh = async () => {
    await page?.close().catch(() => {})
    page = await ctx.newPage()
    page.on('pageerror', (e) => errors.push(`${label}: ${e.message.slice(0, 200)}`))
    page.on('console', (m) => { if (m.type() === 'error') errors.push(`${label}: ${m.text().slice(0, 200)}`) })
    // 保存は初めの 1 回だけ消す（定義の名前がぶつかるサンプルは、新しいグラフに書いて読み直すので、毎回消すと空になる）
    await page.addInitScript(() => { try { if (!sessionStorage.getItem('cleared')) { localStorage.clear(); sessionStorage.setItem('cleared', '1') } } catch {} })
    await page.goto(base + '/?motion=0', { waitUntil: 'domcontentloaded', timeout: 90000 })
    await page.waitForFunction(() => !!window.__viewer && document.querySelectorAll('details.samples button.chip').length > 0, null, { timeout: 90000 })
    // 図は描かない（位置だけを見る。ソフトウェアの描画では、描くと数倍遅い）。--draw で描く
    await plain()
  }
  /** 一覧を空にする（読み直すと、計算担当が WASM を読み込み直して 5 秒ほどかかるので、40 個に 1 回だけ） */
  let opened = 0
  const empty = async () => {
    if (opened++ % 40 === 0) return opened > 1 ? fresh() : undefined
    await page.evaluate(() => { document.querySelector('.settings-back')?.click(); window.__check.clear() }).catch(fresh)
  }
  await fresh()
  const labels = await page.evaluate(() => [...document.querySelectorAll('details.samples button.chip')].map((b) => b.textContent.trim()))
  const picked = labels.map((l, i) => [l, i]).filter(([l, i]) => (!only || l.includes(only)) && (!listed || listed.has(l))).filter((_, n) => n % stride === 0).filter((_, n) => n % shards === shard)
  const found = new Map()
  const buttons = new Map()
  const cover = []
  const slow = []
  /** 計算が落ち着くまで（「計算中」が無くなり、一覧の高さが続けて同じ）。開くと始まる ▶ は止める。長い行は 8 秒まで */
  const settle = async () => {
    const t = Date.now()
    let last = ''
    for (let quiet = 0; quiet < 2 && Date.now() - t < 8000; ) {
      const now = await page.evaluate(() => {
        for (const b of document.querySelectorAll('.app button')) if (/止める$/.test(b.getAttribute('aria-label') ?? '') && b.textContent.includes('❚❚')) b.click()
        const list = document.querySelector('.panel-body .list')
        return `${window.__check.busy() || list?.innerText.includes('計算中') ? 'busy' : ''}${list?.scrollHeight}`
      })
      quiet = now === last && !now.startsWith('busy') ? quiet + 1 : 0
      last = now
      await page.waitForTimeout(80)
    }
    if (last.startsWith('busy')) slow.push(label)
  }
  const look = async (where) => {
    let news = false
    for (const [w, h] of sizes) {
      if (sizes.length > 1) {
        await page.setViewportSize({ width: w, height: h })
        await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))))
      }
      const { out, buttons: list } = await page.evaluate(audit, MIN)
      let bad = false
      for (const o of out) {
        const key = `${o.what}｜${o.kind}｜${o.name}`
        const was = found.get(key)
        if (!was) { found.set(key, { ...o, sample: label, where, widths: [w], n: 1 }); bad = true }
        else { was.n++; if (!was.widths.includes(w)) was.widths.push(w); if (o.by > was.by) Object.assign(was, { by: o.by, size: o.size, sample: label, where }) }
      }
      for (const b of list) {
        const key = `${b.kind}｜${b.name}`
        const was = buttons.get(key)
        if (!was) { buttons.set(key, { ...b, sample: label, where, n: 1 }); news = true } else was.n++
      }
      if (bad && shots) await page.screenshot({ path: `${shots}/${label.replace(/[\/\s]/g, '_').slice(0, 40)}-${w}.png` })
    }
    return news
  }
  let done = 0
  const t0 = Date.now()
  for (const [name, i] of picked) {
    label = name
    try {
      // サンプルの行は今の一覧の下に足されるので、毎回、空のグラフから始める
      await empty()
      await page.evaluate((i) => document.querySelectorAll('details.samples button.chip')[i].click(), i)
      await page.waitForTimeout(150)
      await ready()
      await settle()
      let news = await look('一覧')
      if (settings) {
        const gears = await page.evaluate(() => document.querySelectorAll('aside li.item button[aria-label="式の設定"]').length)
        for (let g = 0; g < gears; g++) {
          await page.evaluate((g) => document.querySelectorAll('aside li.item button[aria-label="式の設定"]')[g]?.click(), g)
          await page.waitForTimeout(80)
          const tabs = await page.evaluate(() => [...document.querySelectorAll('[role=tablist][aria-label="設定の項目"] [role=tab]')].map((b) => b.textContent.trim()))
          for (const t of tabs) {
            await page.evaluate((t) => [...document.querySelectorAll('[role=tablist][aria-label="設定の項目"] [role=tab]')].find((b) => b.textContent.trim() === t)?.click(), t)
            news = (await look(`⚙ ${t}`)) || news
          }
          await page.evaluate((g) => document.querySelectorAll('aside li.item button[aria-label="式の設定"]')[g]?.click(), g)
          await page.waitForTimeout(40)
        }
      }
      if (news) cover.push(name)
    } catch (e) {
      errors.push(`${name}: 台本が止まった ${String(e).split('\n')[0].slice(0, 160)}`)
      await fresh().catch(() => {})
    }
    done++
    if (done % 25 === 0) console.log(`… ${done}/${picked.length}（${Math.round((Date.now() - t0) / 1000)} 秒・見つけた種類 ${found.size}・部品 ${buttons.size}）`)
    if (outFile && (done % 25 === 0 || done === picked.length)) fs.writeFileSync(outFile, JSON.stringify({ found: [...found.values()], buttons: [...buttons.values()], cover, slow, errors }, null, 1))
  }
  await browser.close()
  const list = [...found.values()].sort((a, b) => (a.what < b.what ? -1 : a.what > b.what ? 1 : b.n - a.n))
  for (const o of list) console.log(`NG ${o.what}（${o.size ?? `${o.by} px`}・幅 ${o.widths.join('/')}・${o.n} 回） ${o.kind}「${o.name}」 ${o.sample}・${o.where}`)
  for (const e of errors) console.log(`誤り ${e}`)
  console.log(`サンプル ${done} 個・${Math.round((Date.now() - t0) / 1000)} 秒・見つけた種類 ${list.length}・誤り ${errors.length}・8 秒で落ち着かない ${slow.length}`)
  process.exitCode = list.length || errors.length ? 1 : 0
})()
