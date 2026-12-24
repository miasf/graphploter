// 文書 5（docs/plan-performance.md）の Q10: 動いている間の質の差を測り、並べた絵を残す。あわせて O4・Q3・Q4 の発動の条件の数も同じ掃引から出す。
//
//   cd web && npx vite --port 5187 --strictPort     （別の端末で。5173 は使わない）
//   node tools/motion-check/check.cjs [--url http://localhost:5187] [--only 名前の一部|名前の一部] [--group 欄|欄] [--shots 3] [--out 置き場] [--tag desktop] [--fast] [--from N] [--to M] [--minutes 240]
//
// --from・--to: 欄の順に数えた番号の範囲だけを流す（1 から。長い一巡を分けて流す・止まった所から続ける）。
// --minutes: 上限の時間（既定 240 分。2026-12-25 に 1406 個が 90 分で終わらず、結果が残らなかった）。10 分進まないとき・上限のときは、途中までの結果を書いて終わる。
// 誤りのあるサンプルと console の誤りは、出たときに 1 行で出す
//
// --fast: 速い型（&motion=0。一区切りのデバッグの一巡で、誤り・console・落ち着くまでの時間だけを見るとき。CLAUDE.md）。
// 視点を回す測り・Q10 の絵の比べ・カーソルの応答（Q4）を飛ばし、絵も撮らない。--tag の既定は fast、--out の既定は OS の一時置き場の
// graphploter-motion-check/（Q10 の記録 docs/visual/motion/desktop.md を空の表で上書きせず、作業ツリーにファイルを増やさない）
//
// ページ ?bench=1&set=samples&shots=N（web/src/lib/bench.ts の runSampleSweep）を、手元の Chrome（画面あり・本物の GPU。
// tools/gpu-g3/browser.cjs と同じ開き方）で開き、全部のサンプルを描いて回し、次を置き場（既定 docs/visual/motion/）に書く:
// - <tag>.md: 掃引の表（サンプルごとの時間）と、動いている間の質の表（Q10）・三角形とカーソルの応答（Q4）・2D の見積もり T（Q3）
// - <tag>.json: 同じ数（絵を除く）
// - <tag>-1.png 〜 <tag>-N.png: 回している間に実際に質が下がったサンプルのうち、絵の差（8/255 超の画素の割合）の大きい N 個の、
//   止まったとき・動いている間の最も低い質・差を横に並べた絵（同じ視点。上の段は全体を半分に、下の段は差の多い所を 2 倍に）
// - <tag>-ray-1.png 〜: 光線の層のあるサンプルで、今の設定の最も低い段階（遅い端末で光線の回数を下げたとき）の絵の差の大きい N 個
//   （この端末で下がらなかったサンプルも含む）
// - <tag>-shots.txt: 絵とサンプルの対応
// 窓は 1280 × 800・画素密度 1（O2・Q7 の数と同じ）。計測が乱れないよう、ほかの画面ありの Chrome で計測を流している間は動かさない。
const fs = require('fs')
const os = require('os')
const path = require('path')
const { launchBrowser, rendererName } = require('../gpu-g3/browser.cjs')

const args = process.argv.slice(2)
const opt = (name, def) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : def
}
const base = opt('--url', 'http://localhost:5187')
const only = opt('--only', null)
// --group: 欄の名前の完全一致のサンプルだけを流す（| で複数。&group=。文書 23 の ST0）
const group = opt('--group', null)
const fast = args.includes('--fast')
const shots = fast ? 0 : Number(opt('--shots', '3'))
const from = opt('--from', null)
const to = opt('--to', null)
const minutes = Number(opt('--minutes', '240'))
const outDir = path.resolve(opt('--out', fast ? path.join(os.tmpdir(), 'graphploter-motion-check') : path.join(__dirname, '../../docs/visual/motion')))
const tag = opt('--tag', fast ? 'fast' : 'desktop')

;(async () => {
  const browser = await launchBrowser()
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
  const errors = []
  // WebGL の GL_INVALID_* の警告の数（#277 の glGetProgramiv など。誤りではないが、区切りごとに数を比べる）
  const glWarnings = new Map()
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('console', (m) => {
    if (m.type() === 'warning') {
      const g = m.text().match(/GL_INVALID_\w+: \w+/)
      if (g) glWarnings.set(g[0], (glWarnings.get(g[0]) ?? 0) + 1)
    }
    if (m.type() === 'error') {
      errors.push(m.text().slice(0, 300))
      console.log(`console の誤り: ${m.text().slice(0, 200)}`)
    }
  })
  const url = `${base}/?bench=1&set=samples&shots=${shots}${fast ? '&motion=0' : ''}${only ? `&only=${encodeURIComponent(only)}` : ''}${group ? `&group=${encodeURIComponent(group)}` : ''}${from ? `&from=${from}` : ''}${to ? `&to=${to}` : ''}`
  console.log(`開く: ${url}`)
  const t0 = Date.now()
  await page.goto(url)
  // 30 秒ごとに進み具合（画面の左上の 1 行目）を出す。同じ行が 3 分続いたら、止まっているとみなして知らせる（画面ありの Chrome が裏に回ると描画が止まることがある）。
  // 終わったかは 1 秒ごとに見る（前は 30 秒ごとで、終わってから平均 15 秒待っていた）
  let res = null
  let last = ''
  let same = 0
  let told = 0
  let stopped = ''
  let nextLog = Date.now() + 30_000
  while (!res) {
    res = await page.evaluate(() => globalThis.__benchResults ?? null)
    if (res) break
    if (Date.now() - t0 > minutes * 60_000) stopped = `${minutes} 分で終わらなかった`
    if (same >= 20) stopped = `10 分進まなかった（${last}）`
    if (stopped) {
      const sweep = await page.evaluate(() => globalThis.__benchPartial ?? [])
      res = { sweep, text: await page.evaluate(() => (document.querySelector('.bench-report')?.textContent ?? '').split('\n').slice(2).join('\n')) }
      break
    }
    await page.waitForTimeout(1000)
    if (Date.now() < nextLog) continue
    nextLog += 30_000
    const line = await page.evaluate(() => (document.querySelector('.bench-report')?.textContent ?? '').split('\n')[0])
    const bad = await page.evaluate((k) => (globalThis.__benchPartial ?? []).slice(k).map((r) => ({ label: r.label, errors: r.errors })), told)
    told += bad.length
    for (const b of bad.filter((b) => b.errors.length)) console.log(`誤り: ${b.label}\n    ${b.errors.map((e) => `${e.latex} → ${e.error}`).join('\n    ').slice(0, 600)}`)
    same = line === last ? same + 1 : 0
    last = line
    console.log(`${((Date.now() - t0) / 1000).toFixed(0)} 秒: ${line}${same >= 6 ? '（3 分変わらない）' : ''}`)
  }
  const renderer = await page.evaluate(rendererName)
  await browser.close()
  fs.mkdirSync(outDir, { recursive: true })
  const head = [`GPU: ${renderer}`, `窓: 1280 × 800・画素密度 1`, `時刻: ${new Date().toISOString()}`, `掛かった時間: ${((Date.now() - t0) / 60000).toFixed(1)} 分`, ...(stopped ? [`途中まで（${res.sweep.length} 個）: ${stopped}`] : []), '']
  fs.writeFileSync(path.join(outDir, `${tag}.md`), head.join('\n') + res.text + '\n')
  fs.writeFileSync(path.join(outDir, `${tag}.json`), JSON.stringify({ renderer, sweep: res.sweep }, null, 1))
  const list = []
  for (const [kind, shotList] of [['', res.shots], ['-ray', res.rayShots]]) {
    for (const [k, s] of (shotList ?? []).entries()) {
      const file = `${tag}${kind}-${k + 1}.png`
      fs.writeFileSync(path.join(outDir, file), Buffer.from(s.png.split(',')[1], 'base64'))
      list.push(`${file}: ${s.label}（8/255 超 ${(s.over8 * 100).toFixed(2)} %・差の平均 ${s.mean.toFixed(2)}）`)
    }
  }
  fs.writeFileSync(path.join(outDir, `${tag}-shots.txt`), list.join('\n') + '\n')
  console.log(head.join('\n'))
  console.log(`書いた所: ${path.join(outDir, tag)}.md・.json`)
  console.log(list.join('\n'))
  const phases = res.text.split('\n').find((l) => l.startsWith('時間の内訳'))
  if (phases) console.log(phases)
  console.log(`誤りのあるサンプル: ${res.sweep.filter((r) => r.errors.length).length}`)
  console.log(`console の誤り: ${errors.length}`)
  for (const e of errors.slice(0, 10)) console.log('  ' + e)
  if (stopped) process.exitCode = 1
  console.log(`WebGL の警告: ${[...glWarnings].map(([k, n]) => `${k} × ${n}`).join('、') || '0'}`)
})().catch((e) => {
  console.error(e)
  process.exit(1)
})
