// 動かしている間・押す前と後で、部品の位置がずれないかを、サンプルを順に開いて調べる（docs/ui-layout.md）。
//
//   xvfb-run -a node scripts/check-steady.cjs --drag  [--base URL] [--size 390x844] [--only 名前の一部] [--list ファイル] [--stride N] [--from 何番目から] [--shard I/M] [--out 結果.json]
//   xvfb-run -a node scripts/check-steady.cjs --press [同じ引数]
//
// --drag:  一覧の中のスライダーを 1 本ずつ、端から端まで動かして 2 往復する。
//          1 往復目で説明が長くなって下が伸びるのは 1 回だけ許す（steadyHeight.ts）ので、「伸び」として分けて数える。
//          2 往復目で、縦か横の位置が 1 px より動いた部品があれば「揺れ」。つかんでいるスライダー自身は、1 往復目から動いてはいけない。
// --press: 行の中と図の上の札のボタンを 1 つずつ押し、落ち着いた後に比べる。押したボタン自身と、それより上・同じ段の部品が動けば「ずれ」、
//          画面の文・押した状態・図の面の数のどれも変わらなければ「変化なし」（説明と動きが合っているかを、目で見る候補）。
//          終わりに、押した後の説明と変わった文を書き出す（--out）。同じ種類・同じ名前のボタンは 1 回だけ押す
// 「ずれ」「揺れ」があれば終了コード 1。開発サーバーは別に立てておく
const fs = require('node:fs')
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const [w, h] = opt('--size', '390x844').split('x').map(Number)
const only = opt('--only', '')
const listed = opt('--list', '') ? new Set(fs.readFileSync(opt('--list', ''), 'utf8').split('\n').filter(Boolean)) : null
const stride = Number(opt('--stride', '1'))
const from = Number(opt('--from', '0'))
const [shard, shards] = opt('--shard', '0/1').split('/').map(Number)
const outFile = opt('--out', '')
const drag = args.includes('--drag')
const press = args.includes('--press')
if (!drag && !press) throw Error('--drag か --press を付けてください')
const phone = w < 700

/** ページに置く道具 */
function tools() {
  const PRESS = 'button, select, summary, input, [role=button], [role=tab], [role=radio], [role=slider], math-field'
  const shown = (el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && el.checkVisibility({ visibilityProperty: true }) }
  const plain = (s) => (s ?? '').replace(/\s+/g, ' ').trim()
  const nameOf = (el) => plain(el.getAttribute('aria-label') || el.innerText || el.title || el.type).slice(0, 80)
  const ids = new WeakMap()
  let next = 1
  const id = (el) => { if (!ids.has(el)) ids.set(el, next++); return ids.get(el) }
  const scroller = (el) => { for (let e = el.parentElement; e; e = e.parentElement) if (/auto|scroll/.test(getComputedStyle(e).overflowY)) return e; return null }
  const pressables = () => [...document.querySelectorAll('.app :is(' + PRESS + ')')].filter((el) => shown(el) && !el.closest('.viewer-stage, details.samples') && !el.parentElement.closest('math-field'))
  window.__steady = {
    id,
    nameOf,
    pressables,
    /** 部品ごとの位置（一覧の送りは足し戻す） */
    places() {
      const res = {}
      for (const el of pressables()) {
        const r = el.getBoundingClientRect()
        const s = scroller(el)
        res[id(el)] = { x: r.left, y: r.top + (s?.scrollTop ?? 0), sy: r.top, w: r.width, name: nameOf(el), box: s ? id(s) : 0 }
      }
      return res
    },
    /** 画面の文と押した状態のまとめ（変わったかを見る） */
    words() {
      const marks = pressables().map((el) => `${el.getAttribute('aria-pressed') ?? ''}${el.getAttribute('aria-expanded') ?? ''}${el.getAttribute('aria-checked') ?? ''}${el.value ?? ''}${el.disabled ? 'd' : ''}`).join('|')
      const list = document.querySelector('.panel-body .list')?.innerText ?? ''
      const top = [...document.querySelectorAll('main.viewer > *:not(.viewer-stage), .app > *:not(aside):not(main)')].map((e) => e.innerText ?? '').join('\n')
      let scene = ''
      try { const v = window.__viewer; const list = []; v.scene.traverse((o) => { if (o.isMesh || o.isLine || o.isPoints) list.push(`${o.visible ? 1 : 0}:${o.geometry?.attributes?.position?.count ?? 0}:${o.material?.color?.getHex?.() ?? ''}:${o.material?.opacity ?? ''}`) }); scene = list.join(',') } catch {}
      return { marks, text: plain(list), top: plain(top), scene }
    },
    /** 調べるスライダー */
    ranges: () => [...document.querySelectorAll('.panel-body input[type=range]')].filter((el) => shown(el) && !el.disabled),
  }
}
const settle = async (page, least = 120, most = 6000) => {
  const t = Date.now()
  await page.waitForTimeout(least)
  let last = ''
  for (let quiet = 0; quiet < 2 && Date.now() - t < most; ) {
    const now = await page.evaluate(() => { const l = document.querySelector('.panel-body .list'); return `${window.__check.busy() || l?.innerText.includes('計算中') ? 'busy' : ''}${l?.scrollHeight}|${l?.innerText.length}` })
    quiet = now === last && !now.startsWith('busy') ? quiet + 1 : 0
    last = now
    await page.waitForTimeout(70)
  }
}
/** 前と後で、両方にある部品のうち動いたもの（右に寄せた値は、桁が変わると左の端だけが動く。右の端が同じなら数えない） */
const moved = (a, b) => Object.keys(a).filter((k) => b[k] && a[k].box === b[k].box && (Math.abs(a[k].x - b[k].x) > 1 && Math.abs(a[k].x + a[k].w - b[k].x - b[k].w) > 1 || Math.abs(a[k].y - b[k].y) > 1)).map((k) => ({ id: k, name: a[k].name, dx: +(b[k].x - a[k].x).toFixed(1), dy: +(b[k].y - a[k].y).toFixed(1), y: a[k].y }))

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  const ctx = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1, hasTouch: phone, isMobile: phone })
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
    await page.addInitScript(tools)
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
  const picked = labels.map((l, i) => [l, i]).filter(([l]) => (!only || l.includes(only)) && (!listed || listed.has(l))).filter((_, n) => n % stride === 0).filter((_, n) => n % shards === shard && n >= from)
  const results = []
  const pressed = new Set()
  const open = async (i) => {
    // サンプルの行は今の一覧の下に足されるので、毎回、空のグラフから始める
    await empty()
    await page.evaluate((i) => document.querySelectorAll('details.samples button.chip')[i].click(), i)
    await page.waitForTimeout(150)
    await ready()
    await settle(page, 60, 12000)
    // 開いた直後に始まる ▶ は止める（比べる間は、自分が動かしたものだけが動く）
    await page.evaluate(() => { for (const b of document.querySelectorAll('.app button')) if (/止める$/.test(b.getAttribute('aria-label') ?? '') && b.textContent.includes('❚❚')) b.click() })
  }
  let done = 0
  const t0 = Date.now()
  const save = () => outFile && fs.writeFileSync(outFile, JSON.stringify({ results, errors }, null, 1))
  for (const [name, i] of picked) {
    label = name
    try {
      await open(i)
      if (drag) {
        const count = await page.evaluate(() => window.__steady.ranges().length)
        for (let r = 0; r < count; r++) {
          const info = await page.evaluate((r) => {
            const el = window.__steady.ranges()[r]
            if (!el) return null
            el.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerId: 77 }))
            return { id: window.__steady.id(el), name: window.__steady.nameOf(el), min: +el.min, max: +el.max, was: +el.value }
          }, r)
          if (!info) continue
          const set = async (v) => {
            await page.evaluate(([id, v]) => {
              const el = window.__steady.ranges().find((e) => window.__steady.id(e) === id)
              if (!el) return
              Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(el, String(v))
              el.dispatchEvent(new Event('input', { bubbles: true }))
            }, [info.id, v])
            await settle(page, 60, 2500)
            return page.evaluate(() => window.__steady.places())
          }
          const at = (t) => info.min + (info.max - info.min) * t
          const path = [0, 0.13, 0.5, 0.77, 1]
          const start = await page.evaluate(() => window.__steady.places())
          const first = []
          for (const t of path) first.push(await set(at(t)))
          const second = []
          for (const t of [...path].reverse()) second.push(await set(at(t)))
          const grow = new Map()
          const shake = new Map()
          for (const p of first) {
            // つかんでいるスライダーは、画面の上の位置で見る（上の説明が伸びた分は、一覧を送って戻している）
            const [a, b] = [start[info.id], p[info.id]]
            if (a && b && Math.abs(a.sy - b.sy) > 1) shake.set(String(info.id), { id: String(info.id), name: `${a.name}（つかんでいる物）`, dx: 0, dy: +(b.sy - a.sy).toFixed(1), y: a.y })
            for (const m of moved(start, p)) if (m.id !== String(info.id) && !grow.has(m.id)) grow.set(m.id, m)
          }
          for (let k = 1; k < second.length; k++) {
            // 下へ動いただけ（遅い計算の結果が 2 往復目で届いて、初めて伸びた）なら「伸び」。上へ戻ったか、横へ動いたら「揺れ」
            for (const m of moved(second[k - 1], second[k])) { const to = m.dy >= -1 && Math.abs(m.dx) <= 1 ? grow : shake; if (!to.has(m.id)) to.set(m.id, { ...m, at: k }) }
          }
          await set(info.was)
          await page.evaluate(() => document.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 77 })))
          const top = (m) => [...m.values()].sort((a, b) => a.y - b.y).slice(0, 3).map(({ name, dx, dy }) => ({ name, dx, dy }))
          if (shake.size) { results.push({ what: '揺れ', sample: name, slider: info.name, n: shake.size, first: top(shake) }); console.log(`NG 揺れ ${name}「${info.name}」 ${shake.size} 個: ${JSON.stringify(top(shake))}`) }
          else if (grow.size) results.push({ what: '伸び', sample: name, slider: info.name, n: grow.size, first: top(grow) })
        }
      }
      if (press) {
        const all = await page.evaluate(() => window.__steady.pressables().filter((el) => el.matches('button') && !el.disabled && !el.closest('.add-row')).map((el) => ({ key: `${[...el.classList].filter((c) => c.startsWith('svelte-')).join()}|${window.__steady.nameOf(el).replace(/[-−]?\d+(\.\d+)?/g, '#')}`, name: window.__steady.nameOf(el), title: el.title })))
        const fresher = all.map((b, n) => ({ ...b, n })).filter((b) => !pressed.has(b.key) && !/式の一覧|グラフの一覧|削除|サンプルに入れる|元に戻す|やり直す|複製|画像|保存|数式キーボード/.test(b.name + b.title))
        for (const b of fresher) {
          if (pressed.has(b.key)) continue
          pressed.add(b.key)
          await open(i)
          const r = await page.evaluate((key) => {
            const el = window.__steady.pressables().find((el) => el.matches('button') && !el.disabled && `${[...el.classList].filter((c) => c.startsWith('svelte-')).join()}|${window.__steady.nameOf(el).replace(/[-−]?\d+(\.\d+)?/g, '#')}` === key)
            if (!el) return null
            window.__pressedButton = el
            const before = { places: window.__steady.places(), words: window.__steady.words(), id: window.__steady.id(el), title: el.title, pressed: el.getAttribute('aria-pressed'), checked: el.getAttribute('aria-checked') ?? el.getAttribute('aria-selected') }
            for (const t of ['pointerdown', 'pointerup']) el.dispatchEvent(new PointerEvent(t, { bubbles: true }))
            el.click()
            return before
          }, b.key)
          if (!r) continue
          await settle(page, 250, 8000)
          const after = await page.evaluate(() => ({ places: window.__steady.places(), words: window.__steady.words(), title: window.__pressedButton.title, pressed: window.__pressedButton.getAttribute('aria-pressed'), here: window.__pressedButton.isConnected }))
          const me = r.places[r.id]
          const now = after.places[r.id]
          // 押したボタンは画面の上の位置で見る（一覧を送って残すものがある）。同じ段は、押して替わるものがあるので数えない
          const own = me && now && (Math.abs(now.sy - me.sy) > 1 || (Math.abs(now.x - me.x) > 1 && Math.abs(now.x + now.w - me.x - me.w) > 1)) ? [{ id: String(r.id), name: me.name, dx: +(now.x - me.x).toFixed(1), dy: +(now.sy - me.sy).toFixed(1) }] : []
          const shift = [...own, ...moved(r.places, after.places).filter((m) => m.id !== String(r.id) && me && r.places[m.id].box === me.box && m.y < me.y - 6 && Math.abs((now?.sy ?? me.sy) - me.sy) > 1)]
          const same = JSON.stringify(r.words) === JSON.stringify(after.words)
          const row = { sample: name, button: b.name, title: r.title, after: after.title, pressed: [r.pressed, after.pressed], here: after.here, changed: Object.keys(r.words).filter((k) => r.words[k] !== after.words[k]), shift: shift.slice(0, 4).map(({ name, dx, dy }) => ({ name, dx, dy })), own: shift.some((m) => m.id === String(r.id)) }
          // 押す前後の文で、違う所の始め
          const at = [...r.words.text].findIndex((c, k) => c !== after.words.text[k])
          if (at >= 0) row.text = [r.words.text.slice(Math.max(0, at - 10), at + 60), after.words.text.slice(Math.max(0, at - 10), at + 60)]
          results.push({ what: shift.length ? 'ずれ' : same && r.pressed !== 'true' && r.checked !== 'true' ? '変化なし' : '押した', ...row })
          if (shift.length) console.log(`NG ずれ ${name}「${b.name}」: ${JSON.stringify(row.shift)}`)
          else if (same && r.pressed !== 'true' && r.checked !== 'true') console.log(`?? 変化なし ${name}「${b.name}」 ${r.title}`)
          await page.evaluate(() => { const b = window.__pressedButton; if (b?.isConnected && /止める$/.test(b.getAttribute('aria-label') ?? '')) b.click(); document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true })) })
        }
      }
    } catch (e) {
      errors.push(`${name}: 台本が止まった ${String(e).split('\n')[0].slice(0, 160)}`)
      await fresh().catch(() => {})
    }
    done++
    if (done % 5 === 0) save()
    if (done % 25 === 0) { console.log(`… ${done}/${picked.length}（${Math.round((Date.now() - t0) / 1000)} 秒）`); save() }
  }
  await browser.close()
  save()
  for (const e of errors) console.log(`誤り ${e}`)
  const n = (k) => results.filter((r) => r.what === k).length
  console.log(`サンプル ${done} 個・${Math.round((Date.now() - t0) / 1000)} 秒・${['揺れ', '伸び', 'ずれ', '変化なし', '押した'].map((k) => `${k} ${n(k)}`).join('・')}・誤り ${errors.length}`)
  process.exitCode = n('揺れ') + n('ずれ') + errors.length ? 1 : 0
})()
