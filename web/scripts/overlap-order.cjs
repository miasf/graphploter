// 重なった線の色が、スライダーを動かす間に入れ替わらないか（チカチカしないか）を見る。
//
//   node scripts/overlap-order.cjs [--base URL]
//
// 2 本の線がちょうど重なる例ごとに、▶ の間の画面を何枚も撮り、重なった所に出た色（多いほう）を数える。
// 1 つの例で 2 色が交互に出たら失敗（終了コード 1）。見つけたもの: 2 つのルベーグ積分の集合の線（どちらも y = 0 の [0, c]）
const { chromium } = require('playwright-core')

const at = process.argv.indexOf('--base')
const base = at > 0 ? process.argv[at + 1] : 'http://localhost:5173'
/** sample: 開くと ▶ が動くサンプル。pair: 重なる 2 本の線の色。clip: 重なっている所（図の左上からの画素） */
const CASES = [{ name: '積分の集合の線', sample: '広義積分の収束と発散', pair: ['e8590c', '0b7285'], clip: { x: 100, y: 505, width: 60, height: 16 } }]

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: false, args: ['--window-size=1400,900'] })
  let bad = 0
  for (const c of CASES) {
    const page = await browser.newPage({ viewport: { width: 1400, height: 860 } })
    await page.goto(base)
    await page.waitForSelector('.samples input[type="search"]')
    await page.waitForTimeout(1500)
    await page.locator('.samples input[type="search"]').fill(c.sample)
    await page.waitForTimeout(500)
    await page.locator('.samples button.chip', { hasText: c.sample }).first().evaluate((el) => el.dispatchEvent(new MouseEvent('click', { bubbles: true })))
    await page.waitForTimeout(3000)
    // 重なる 2 色のうち、どちらが上に出ているかを枚ごとに見る
    const box = await page.locator('canvas').first().boundingBox()
    const clip = { ...c.clip, x: box.x + c.clip.x }
    const shots = []
    for (let k = 0; k < 40; k++) shots.push((await page.screenshot({ clip })).toString('base64'))
    const counts = await page.evaluate(async (list) => {
      const out = []
      for (const b of list) {
        const im = new Image()
        im.src = 'data:image/png;base64,' + b
        await im.decode()
        const cv = document.createElement('canvas')
        cv.width = im.width
        cv.height = im.height
        const g = cv.getContext('2d')
        g.drawImage(im, 0, 0)
        const d = g.getImageData(0, 0, im.width, im.height).data
        const n = {}
        for (let i = 0; i < d.length; i += 4) {
          // はっきりした色（線の芯）だけ
          if (Math.max(d[i], d[i + 1], d[i + 2]) - Math.min(d[i], d[i + 1], d[i + 2]) < 90) continue
          const key = [d[i], d[i + 1], d[i + 2]].map((v) => v.toString(16).padStart(2, '0')).join('')
          n[key] = (n[key] ?? 0) + 1
        }
        out.push(n)
      }
      return out
    }, shots)
    const top = counts.map((n) => (n[c.pair[0]] ?? 0) - (n[c.pair[1]] ?? 0)).filter((d) => d !== 0).map((d) => c.pair[d > 0 ? 0 : 1])
    const kinds = [...new Set(top)]
    const flips = top.filter((t, k) => k > 0 && t !== top[k - 1]).length
    console.log(JSON.stringify({ name: c.name, shots: top.length, kinds, flips }))
    if (flips > 0 || top.length < 30) bad++
    await page.close()
  }
  await browser.close()
  process.exit(bad ? 1 : 0)
})()
