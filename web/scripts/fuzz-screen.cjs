// 画面を、種を決めた乱数で操作して壊れないかを見る（行を足す・打ち直す・消す・並べ替える・隠す、スライダー、2D/3D、次元、⚙、元に戻す・やり直す）。
//
//   xvfb-run -a node scripts/fuzz-screen.cjs [--base http://localhost:5191] [--seed 1] [--steps 500] [--block 10] [--shots 絵を置く所]
//
// 見るもの: console の誤り・計算担当の作り直し・30 秒たっても「計算中」の行・5 秒返事をしない画面・
// ひと区切り（--block 手）ごとに全部戻すと区切りの始めと同じ行に、全部やり直すと区切りの終わりと同じ行になるか・行を足す欄が効くか。
// 開発サーバー（npx vite --port 5191）は別に立てておく。同じ種なら同じ操作（計算の速さで、少しずれることはある）。--only-log は操作だけを出す
const { chromium } = require('playwright-core')
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
const base = opt('--base', 'http://localhost:5191')
const STEPS = Number(opt('--steps', '500'))
const BLOCK = Number(opt('--block', '10'))
const shots = opt('--shots', '')
let state = Number(opt('--seed', '1')) >>> 0
const seed = state
const random = () => {
  state = (state + 0x6d2b79f5) >>> 0
  let t = Math.imul(state ^ (state >>> 15), state | 1)
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const upto = (n) => Math.floor(random() * n)
const pick = (list) => list[upto(list.length)]

const problems = []
const log = []
const problem = (what, detail = '') => {
  problems.push(what)
  console.log(`NG  種 ${seed}・${log.length} 手目: ${what}${detail ? `\n    ${detail}` : ''}\n    直前: ${log.slice(-BLOCK).join(' → ')}`)
}
/** 決めた時間で返事が無ければ null */
const within = (ms, p) => Promise.race([p, new Promise((r) => setTimeout(() => r(null), ms))])

/** LaTeX を 1〜2 か所壊す（命令は 1 つの字として扱う） */
function broken(latex) {
  const t = latex.match(/\\[a-zA-Z]+|\\.|./gu) ?? []
  for (let n = 1 + upto(2); n > 0 && t.length; n--) {
    const at = upto(t.length)
    const how = upto(4)
    if (how === 0) t.splice(at, 1)
    else if (how === 1) t.splice(at, 0, t[at])
    else if (how === 2) t.length = Math.max(1, at)
    else t[at] = pick(['+', '0', '=', '(', ')', '{', '}', 'x', '^', ',', '9'])
  }
  return t.join('')
}

async function main() {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--disable-renderer-backgrounding', '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows'] })
  const page = await (await browser.newContext({ viewport: { width: 1100, height: 800 } })).newPage()
  // 打ち間違いの式の誤りは画面に出るだけで、console には出ない
  page.on('pageerror', (e) => problem(`画面の誤り: ${e.message.slice(0, 200)}`, (e.stack ?? '').split('\n').slice(1, 4).join(' ')))
  page.on('console', (m) => m.type() === 'error' && problem(`console: ${m.text().slice(0, 300)}`))
  page.on('crash', () => problem('ページが落ちた'))
  await page.goto(base + '/', { timeout: 60000 })
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 60000 })
  const latex = await page.evaluate(async () => {
    const { SAMPLE_GROUPS } = await import('/src/lib/samples.ts')
    return [...new Set(SAMPLE_GROUPS.flatMap((g) => g.samples.flatMap((s) => s.items.map((i) => i.latex))))].filter((l) => l.length < 160)
  })

  /** 保存する状態の行（共有リンクと同じ中身）。札・フォルダーを開いているかは、元に戻す段に入らない */
  const rows = () => page.evaluate(() => {
    window.dispatchEvent(new Event('pagehide'))
    const id = localStorage.getItem('graphploter:current')
    const raw = Object.entries(localStorage).find(([key, v]) => id && key.includes(id) && v.includes('"items"'))?.[1]
    const sort = (v) => (Array.isArray(v) ? v.map(sort) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== undefined).sort(([a], [b]) => (a < b ? -1 : 1)).map(([key, x]) => [key, sort(x)])) : v)
    const items = sort(JSON.parse(raw ?? 'null'))?.items ?? []
    // 計算が終わってから付く、決めた名前（行の式から作り直される）
    for (const it of items) delete it.viewDef
    // ▶ の棒の今のコマは、開いているかと同じ「見た目だけ」の項目で、元に戻す段に入らない（src/lib/history.ts の lookOnly）
    for (const it of items) if (it.looks) { delete it.looks.frame; if (!Object.keys(it.looks).length) delete it.looks }
    for (const it of items) if (it.shadow) { delete it.shadow.open; if (!Object.keys(it.shadow).length) delete it.shadow }
    return items
  })
  /** 違う所だけ（文にして 6 つまで） */
  const gap = (a, b, path = '') => {
    if (JSON.stringify(a) === JSON.stringify(b)) return []
    if (a && b && typeof a === 'object' && typeof b === 'object') return [...new Set([...Object.keys(a), ...Object.keys(b)])].flatMap((k) => gap(a[k], b[k], `${path}/${k}`)).slice(0, 6)
    return [`${path}: ${JSON.stringify(a)?.slice(0, 120)} → ${JSON.stringify(b)?.slice(0, 120)}`]
  }
  const steps = () => page.evaluate(() => ['.undo-delete', '.undo-redo'].map((s) => Number(/残り (\d+) 段/.exec(document.querySelector(s)?.title ?? '')?.[1] ?? 0)))
  /** 計算が終わるまで待つ。終わらなければ記録する */
  const settle = async () => {
    const t = Date.now()
    for (let quiet = 0; quiet < 2; ) {
      const busy = await within(5000, page.evaluate(() => [...document.querySelectorAll('aside li.item')].filter((li) => li.innerText.includes('計算中')).map((li) => li.querySelector('math-field')?.value ?? '')))
      if (busy === null) {
        problem('画面が 5 秒返事をしない')
        if ((await within(60000, page.evaluate(() => 1))) === null) throw Error('画面が 65 秒返事をしない')
        continue
      }
      quiet = busy.length ? 0 : quiet + 1
      if (busy.length && Date.now() - t > 30000) {
        // 遅いだけか、終わらないのかを見分ける（もう 60 秒待つ）。そのときの行の全部も書く
        const all = await page.evaluate(() => [...document.querySelectorAll('aside li.item')].map((li) => `${li.querySelector('math-field')?.value ?? ''} 〔${[...li.querySelectorAll('.info, .error')].map((e) => e.textContent.replace(/\s+/g, ' ').slice(0, 120)).join(' | ')}〕`))
        let left = busy
        for (let k = 0; k < 60 && left.length; k++) {
          await page.waitForTimeout(1000)
          left = (await within(5000, page.evaluate(() => [...document.querySelectorAll('aside li.item')].filter((li) => li.innerText.includes('計算中')).map((li) => li.querySelector('math-field')?.value ?? '')))) ?? ['画面が返事をしない']
        }
        return problem(left.length ? '90 秒たっても「計算中」（終わらない）' : `「計算中」が ${Math.round((Date.now() - t) / 1000)} 秒`, `${busy.join(' ｜ ')}\n    行: ${all.join('\n        ')}`)
      }
      await page.waitForTimeout(150)
    }
  }
  /** 動いている ▶ を止める（動いている値は、見比べられない） */
  const still = async () => {
    await page.evaluate(() => { for (const b of document.querySelectorAll('button[aria-label$="止める"], button[title$="止める"]')) if (b.offsetParent) b.click() })
    await page.waitForTimeout(450)
  }
  const blur = () => page.evaluate(() => document.activeElement?.blur())
  const press = async (key) => {
    await blur()
    await page.keyboard.press(key)
    await page.waitForTimeout(100)
  }
  const click = (sel, k = 0) => page.evaluate(([s, i]) => {
    const all = [...document.querySelectorAll(s)].filter((b) => !b.disabled && b.offsetParent)
    all[i % all.length]?.click()
    return all.length > 0
  }, [sel, k])
  const type = async (text, k) => {
    const done = await page.evaluate(([l, i]) => {
      // 行の式の欄（1 行の中の最初の欄。後ろは範囲の欄）
      const all = [...document.querySelectorAll('aside li.item')].map((li) => li.querySelector('math-field')).filter(Boolean)
      const f = i === null ? all.reverse().find((x) => x.value === '') : all[i % all.length]
      if (!f) return false
      f.value = l
      f.dispatchEvent(new InputEvent('input', { bubbles: true }))
      return true
    }, [text, k])
    await page.waitForTimeout(120)
    return done
  }

  const ACTS = {
    足す: async () => {
      const l = random() < 0.75 ? pick(latex) : broken(pick(latex))
      if (!(await type(l, null))) {
        await click('button.add')
        await page.waitForTimeout(150)
        if (!(await type(l, null))) problem('「式を追加」を押しても、空の欄が無い')
      }
      return l
    },
    打ち直す: async () => {
      const l = random() < 0.5 ? pick(latex) : broken(pick(latex))
      await type(l, upto(50))
      return l
    },
    消す: () => click('aside li.item button[aria-label*="削除"]', upto(50)),
    隠す: () => click('aside li.item .swatch', upto(50)),
    並べ替え: async () => {
      await page.evaluate((k) => { const all = [...document.querySelectorAll('aside li.item [aria-label*="を動かす"]')]; all[k % all.length]?.focus() }, upto(50))
      await page.keyboard.press(random() < 0.5 ? 'Alt+ArrowDown' : 'Alt+ArrowUp')
    },
    スライダー: () => page.evaluate(([k, t]) => {
      const all = [...document.querySelectorAll('aside li.item input[type=range]')]
      const r = all[k % all.length]
      if (!r) return
      r.value = String(Number(r.min) + (Number(r.max) - Number(r.min)) * t)
      r.dispatchEvent(new Event('input', { bubbles: true }))
      r.dispatchEvent(new Event('change', { bubbles: true }))
    }, [upto(50), pick([0, 1, 0.5, random()])]),
    '2D・3D': () => click('button.mode-toggle'),
    次元: async () => {
      await page.evaluate(() => { if (!document.querySelector('.settings-toggle[aria-expanded="true"]')) [...document.querySelectorAll('.settings-toggle')].at(-1)?.click() })
      await page.waitForTimeout(120)
      await page.evaluate(() => [...document.querySelectorAll('button.cat')].find((b) => b.textContent.includes('次元'))?.click())
      await page.waitForTimeout(120)
      await click(random() < 0.5 ? 'button[aria-label="次元を増やす"]' : 'button[aria-label="次元を減らす"]')
      await page.evaluate(() => document.querySelector('button[aria-label="設定を閉じる"]')?.click())
    },
    '⚙': async () => {
      await click('aside li.item button[aria-label*="設定"]', upto(50))
      await page.waitForTimeout(150)
      // 開いた欄の、切り替えと選択を 1 つ触る
      await page.evaluate(([k, how]) => {
        const all = [...document.querySelectorAll('.row-settings input[type=checkbox], .row-settings select, .row-settings input[type=range], .row-settings button:not([aria-label*="削除"])')].filter((e) => !e.disabled)
        const e = all[k % all.length]
        if (!e) return
        if (e.tagName === 'SELECT') {
          e.selectedIndex = how % e.options.length
          e.dispatchEvent(new Event('change', { bubbles: true }))
        } else if (e.type === 'range') {
          e.value = String(Number(e.min) + ((Number(e.max) - Number(e.min)) * (how % 11)) / 10)
          e.dispatchEvent(new Event('input', { bubbles: true }))
        } else e.click()
      }, [upto(1000), upto(1000)])
      await page.waitForTimeout(100)
      await page.evaluate(() => [...document.querySelectorAll('button')].find((b) => b.textContent.trim() === '式一覧' && b.offsetParent)?.click())
    },
    戻す: () => press('Control+z'),
    やり直す: () => press('Control+Shift+z'),
  }
  const names = ['足す', '足す', '足す', '打ち直す', '打ち直す', '消す', '隠す', '並べ替え', 'スライダー', 'スライダー', 'スライダー', '2D・3D', '次元', '⚙', '⚙', '戻す', '戻す', 'やり直す']

  const t0 = Date.now()
  let compared = 0
  while (log.length < STEPS) {
    // 行が増えすぎたら新しく始める（1 手の重さをそろえる）
    if ((await rows()).length > 9) {
      while ((await rows()).length > 3) {
        await click('aside li.item button[aria-label*="削除"]')
        await page.waitForTimeout(60)
      }
      await page.waitForTimeout(500)
    }
    await settle()
    const [first, [from]] = [await rows(), await steps()]
    for (let k = 0; k < BLOCK && log.length < STEPS; k++) {
      const name = pick(names)
      log.push(name)
      const what = await within(20000, ACTS[name]().then((x) => x ?? ''))
      if (what === null) problem(`「${name}」が 20 秒で終わらない`)
      if (typeof what === 'string' && what) log[log.length - 1] = `${name} ${what}`
      // 1 手ごとに段になるように、まとめる時間（350 ms）より長くあける
      await page.waitForTimeout(400)
    }
    await still()
    await settle()
    const [last, [to]] = [await rows(), await steps()]
    // 途中で「戻す」が区切りの始めより前へ行くことがあるので、増えた分だけを見る
    if (to > from && last.length) {
      compared++
      for (let k = to; k > from; k--) await press('Control+z')
      await settle()
      const back = gap(first, await rows())
      if (!log.slice(-BLOCK).includes('戻す') && back.length) problem('全部戻しても、行が区切りの始めと違う（始め → 今）', back.join('\n    '))
      for (let k = to; k > from; k--) await press('Control+Shift+z')
      await settle()
      const again = gap(last, await rows())
      if (again.length) problem('全部やり直しても、行が区切りの終わりと違う（終わり → 今）', again.join('\n    '))
    }
    if (shots && problems.length) await page.screenshot({ path: `${shots}/fuzz-${seed}-${log.length}.png` })
  }
  await settle()
  await browser.close()
  console.log(`種 ${seed}: ${log.length} 手・${Math.round((Date.now() - t0) / 1000)} 秒・戻してやり直した区切り ${compared}・見つけたもの ${problems.length}`)
  process.exitCode = problems.length ? 1 : 0
}
main().catch((e) => {
  console.error(e)
  process.exit(2)
})
