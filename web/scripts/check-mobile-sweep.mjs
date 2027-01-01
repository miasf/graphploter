// スマホの大きさでサンプルを全部一巡する台本（文書 24 の ML4）。開発サーバーを立ててから:
//   node scripts/check-mobile-sweep.mjs [URL] [--size=390x844|360x740|844x390|all] [--stride=N] [--offset=K] [--shard=I/M] [--only=サンプル名の一部] [--out=ファイル]
// 既定の URL は http://localhost:5173/。--size=all は 3 つを続けて流す（横向きは既定で 3 つに 1 つ。--stride=1 で全部）。
//
// サンプルごとに（毎回ページを開き直し、保存を消す）:
//   開く → 落ち着く → シートを上下（つまみのドラッグ）→ 式を開く（数式キーボード）→ グラフをタップ → キーボードを閉じる
// 各段で確かめること（check-resize.mjs の readState と同じ）:
//   キャンバスの CSS の大きさ = 入れ物・画素の縦横の比・入れ物が全画面（スマホの並び）・Viewer の見えている所 = main.viewer・
//   Viewer の隠れた高さ = --graph-bottom・図の中心が見えている所の真ん中・main.viewer が窓に収まる・--keyboard-h が実際の高さ・
//   シートの下端がキーボードの上端・main.viewer の下端がシートの上端
// シートの上端（D2: 動くのはつまみの操作とキーボードの開閉だけ）:
//   サンプルを開く前後で同じ・グラフのタップの前後で同じ（キーボードも閉じない）・キーボードを閉じたら開く前の高さ
// そのほか: console の error・ページの例外が 0、タップの守りが捨てた数（window.__tapGuard）を記録する
// 横向き（844×390）は PC の並びなので、シートの上端の段は飛ばし、大きさの食い違いと誤りだけを見る
// 終わりに、食い違い・誤りのあったサンプルの一覧と数を出す。食い違いがあれば終了コード 1
import { chromium } from 'playwright-core'
import fs from 'node:fs'

const args = process.argv.slice(2)
const opt = (name, dflt) => args.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3) ?? dflt
const url = args.find((a) => !a.startsWith('--')) ?? 'http://localhost:5173/'
const sizeArg = opt('size', 'all')
const stride = opt('stride', undefined)
const offset = Number(opt('offset', '0'))
const shard = opt('shard', '0/1').split('/').map(Number)
const only = opt('only', '')
const outFile = opt('out', '')
const SIZES = { '390x844': [390, 844], '360x740': [360, 740], '844x390': [844, 390] }
const sizes = sizeArg === 'all' ? Object.keys(SIZES) : [sizeArg]

/** ページの中で今の寸法と、食い違い（空なら良い）を読む（check-resize.mjs の readState と同じ） */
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
  if (c.clientWidth && c.clientHeight && Math.abs(c.width / c.clientWidth - c.height / c.clientHeight) > 0.02) problems.push('キャンバスの画素の縦横の比が CSS と違う')
  if (narrow) {
    if (Math.abs(sr.left) > 0.5 || Math.abs(sr.top) > 0.5 || Math.abs(sr.width - innerWidth) > 0.5 || Math.abs(sr.height - innerHeight) > 0.5) problems.push(`入れ物（${sr.left},${sr.top},${sr.width}x${sr.height}）が全画面でない`)
  } else if (Math.abs(sr.top - vr.top) > 0.5 || Math.abs(sr.bottom - vr.bottom) > 0.5 || Math.abs(sr.left - vr.left) > 0.5 || Math.abs(sr.right - vr.right) > 0.5) problems.push('PC の並びで入れ物が main.viewer と違う')
  if (size[0] !== v.clientWidth || size[1] !== v.clientHeight) problems.push(`Viewer の見えている所（${size}）が main.viewer（${v.clientWidth}x${v.clientHeight}）と違う`)
  const wantHidden = narrow ? Math.round(graphBottom) : 0
  if (hidden !== wantHidden) problems.push(`Viewer の隠れた高さ（${hidden}）が ${narrow ? `--graph-bottom（${graphBottom}）` : '0'} と違う`)
  const center = vw.toScreen(vw.controls.target)
  if (!center || Math.abs(center.x - size[0] / 2) > 2 || Math.abs(center.y - size[1] / 2) > 2) problems.push(`図の中心（${center ? `${center.x.toFixed(1)},${center.y.toFixed(1)}` : 'なし'}）が真ん中（${size[0] / 2},${size[1] / 2}）に無い`)
  if (vr.left < -0.5 || vr.top < -0.5 || vr.right > innerWidth + 0.5 || vr.bottom > innerHeight + 0.5) problems.push('main.viewer が窓からはみ出す')
  if (Math.abs(kbVar - occl) > 0.5) problems.push(`--keyboard-h（${kbVar}）が実際のキーボードの高さ（${occl}）と違う`)
  if (narrow) {
    const kbTop = innerHeight - occl
    const sheet = card ?? panel
    if (Math.abs(sheet.bottom - kbTop) > 1) problems.push(`${card ? '設定のカード' : 'シート'}の下端（${sheet.bottom}）がキーボードの上端（${kbTop}）に無い`)
    const top = Math.min(panel.top, card?.top ?? Infinity)
    if (Math.abs(vr.bottom - top) > 1) problems.push(`見えている所の下端（${vr.bottom}）がシートの上端（${top}）に無い`)
    if (Math.abs(vr.bottom - (innerHeight - graphBottom)) > 1) problems.push(`見えている所の下端（${vr.bottom}）が --graph-bottom（${graphBottom}）の所に無い`)
  }
  return { problems, narrow, kb: kb.visible, top: Math.round(panel.top * 10) / 10, tg: { ...(window.__tapGuard ?? {}) } }
}

const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})

const all = []
let chipCount = 0
for (const sizeName of sizes) {
  const [W, H] = SIZES[sizeName]
  const landscape = W > H
  const str = Number(stride ?? (landscape ? 3 : 1))
  const ctx = await browser.newContext({ viewport: { width: W, height: H }, deviceScaleFactor: 2, isMobile: true, hasTouch: true })
  await ctx.addInitScript(() => { try { localStorage.clear() } catch {} })
  let page = null
  let errors = []
  const fresh = async () => {
    if (page) await page.close().catch(() => {})
    page = await ctx.newPage()
    page.on('pageerror', (e) => errors.push(`pageerror: ${String(e).split('\n')[0]}`))
    page.on('console', (m) => { if (m.type() === 'error') errors.push(`console: ${m.text().split('\n')[0].slice(0, 200)}`) })
    await page.goto(url, { timeout: 90000 })
    await page.locator('main.viewer canvas').waitFor()
    await page.waitForFunction(() => !!window.__viewer && !!window.mathVirtualKeyboard && !!window.__tapGuard)
    await page.waitForTimeout(500)
    return page.evaluate(() => document.querySelectorAll('details.samples button.chip').length)
  }
  chipCount = await fresh()
  const picked = []
  const labels = await page.evaluate(() => [...document.querySelectorAll('details.samples button.chip')].map((b) => b.textContent.trim()))
  for (let i = 0; i < chipCount; i++) if (i % str === offset % str && i % shard[1] === shard[0] && (!only || labels[i].includes(only))) picked.push(i)
  console.log(`# ${sizeName} 間引き ${str === 1 ? 'なし' : `${str} に 1 つ（${offset % str} 番目から）`}・全 ${chipCount} 個のうち ${picked.length} 個`)
  const frames = (n = 3) => page.evaluate((n) => new Promise((done) => {
    const step = () => (n-- > 0 ? requestAnimationFrame(step) : done())
    step()
  }), n)
  for (const idx of picked) {
    let label = `#${idx}`
    const found = []
    const note = (stage, msg) => found.push(`${stage}: ${msg}`)
    errors = []
    try {
      if (idx !== picked[0] || sizeName !== sizes[0]) await fresh()
      else {
        // 最初のサンプルは開いたばかりのページをそのまま使う
      }
      label = await page.evaluate((i) => document.querySelectorAll('details.samples button.chip')[i].textContent.trim(), idx)
      const session = await ctx.newCDPSession(page)
      const touch = (type, x, y) => session.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] })
      /** 落ち着くのを待って食い違いを読む。落ち着かなければ食い違いを記録する */
      const verify = async (stage, quiet = 700) => {
        let st
        for (let i = 0; i < 40; i++) {
          await frames()
          st = await page.evaluate(readState)
          if (!st.problems.length) break
          await page.waitForTimeout(50)
        }
        for (const p of st.problems) note(stage, p)
        await page.waitForTimeout(quiet)
        return st
      }
      const dragSheet = async (dy) => {
        const grip = await page.locator('header.title').boundingBox()
        const x = grip.x + grip.width / 2
        const y = grip.y + 10
        await touch('touchStart', x, y)
        for (let i = 1; i <= 6; i++) {
          await touch('touchMove', x, y + (dy * i) / 6)
          await frames(1)
        }
        await touch('touchEnd')
        await page.waitForTimeout(600)
      }
      const st0 = await verify('初め', 300)
      const narrow = st0.narrow
      const tg0 = st0.tg
      await page.evaluate(() => { for (const d of document.querySelectorAll('details.samples, details.samples details')) d.open = true })
      await page.evaluate((i) => document.querySelectorAll('details.samples button.chip')[i].click(), idx)
      await page.waitForTimeout(1500)
      const st1 = await verify('サンプルを開いた', 700)
      if (narrow && st1.top !== st0.top) note('サンプルを開いた', `シートの上端が動いた（${st0.top} → ${st1.top}）`)
      if (narrow) {
        // シートを上下（つまみ）。動くのは動かした分だけ。戻したらほぼ元の高さ
        await dragSheet(-120)
        const a = await verify('シートを上げた')
        if (a.top >= st1.top - 1) note('シートを上げた', `上端が上がらない（${st1.top} → ${a.top}）`)
        await dragSheet(120)
        await verify('シートを下げた')
      }
      const before = await page.evaluate(readState)
      // 式を開く（キーボード）
      const box = await page.evaluate(async () => {
        const body = document.querySelector('aside.panel .panel-body')
        // 一覧の頭の入力欄（折りたたんだフォルダ・小さな式の行の中のものは除く）を、シートの中の見える所へ出す
        const fields = [...body.querySelectorAll('.tap-cover')].filter((e) => e.getBoundingClientRect().width > 0)
        const el = fields[0]
        if (!el) return null
        el.scrollIntoView({ block: 'center' })
        await new Promise((r) => setTimeout(r, 300))
        const pr = body.getBoundingClientRect()
        const r = el.getBoundingClientRect()
        return r.top >= pr.top - 1 && r.bottom <= pr.bottom + 1 ? { x: r.x, y: r.y, width: r.width, height: r.height } : null
      })
      if (!box) note('式を開く', '入力欄が見えない')
      else {
        await page.waitForTimeout(700)
        await page.touchscreen.tap(box.x + box.width / 2, box.y + box.height / 2)
        await page.waitForFunction(() => window.mathVirtualKeyboard.visible, null, { timeout: 4000 }).catch(() => note('式を開く', 'キーボードが出ない'))
        const k = await verify('式を開いた')
        // グラフをタップ（キーボードは閉じない・上端は動かない）
        const vb = await page.locator('main.viewer').boundingBox()
        await page.touchscreen.tap(vb.x + vb.width * 0.45, vb.y + vb.height * 0.65)
        const t = await verify('グラフをタップした')
        if (narrow && t.top !== k.top) note('グラフをタップした', `シートの上端が動いた（${k.top} → ${t.top}）`)
        if (k.kb && !t.kb) note('グラフをタップした', 'キーボードが閉じた（D2）')
        await page.evaluate(() => window.mathVirtualKeyboard.hide())
        await page.waitForFunction(() => !window.mathVirtualKeyboard.visible, null, { timeout: 4000 }).catch(() => note('閉じる', 'キーボードが閉じない'))
        const c = await verify('キーボードを閉じた')
        if (narrow && c.top !== before.top) note('キーボードを閉じた', `閉じた後の上端が開く前と違う（${before.top} → ${c.top}）`)
      }
      const fin = await page.evaluate(readState)
      const dropped = ['a', 'b', 'c'].reduce((s, key) => s + ((fin.tg[key] ?? 0) - (tg0[key] ?? 0)), 0)
      for (const e of errors) note('誤り', e)
      all.push({ size: sizeName, idx, label, found, dropped })
    } catch (e) {
      for (const er of errors) found.push(`誤り: ${er}`)
      found.push(`台本が止まった: ${String(e).split('\n')[0]}`)
      all.push({ size: sizeName, idx, label, found, dropped: 0 })
      await fresh().catch(() => {})
    }
    const last = all[all.length - 1]
    if (last?.idx === idx && last.size === sizeName) {
      console.log(`${last.found.length ? 'NG' : 'ok'} ${sizeName} #${idx} ${last.label}${last.dropped ? ` 捨てたタップ ${last.dropped}` : ''}${last.found.length ? `\n     ${last.found.join('\n     ')}` : ''}`)
    }
    if (outFile) fs.writeFileSync(outFile, JSON.stringify(all))
  }
  await ctx.close()
}
await browser.close()

console.log('\n# 一巡のまとめ')
for (const sizeName of sizes) {
  const r = all.filter((x) => x.size === sizeName)
  const ng = r.filter((x) => x.found.length)
  const shifts = r.reduce((s, x) => s + x.found.filter((f) => !f.startsWith('誤り') && !f.startsWith('台本')).length, 0)
  const errs = r.reduce((s, x) => s + x.found.filter((f) => f.startsWith('誤り')).length, 0)
  const dropped = r.reduce((s, x) => s + x.dropped, 0)
  console.log(`${sizeName}: ${r.length} 個（全 ${chipCount} 個）・食い違い等 ${shifts} 件・誤り ${errs} 件・止まった ${r.filter((x) => x.found.some((f) => f.startsWith('台本'))).length} 個・捨てたタップ ${dropped}・NG のサンプル ${ng.length} 個`)
  for (const x of ng) console.log(`  NG #${x.idx} ${x.label}: ${x.found.join(' / ')}`)
}
process.exitCode = all.some((x) => x.found.length) ? 1 : 0
