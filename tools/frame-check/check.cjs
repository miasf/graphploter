// スライダー・回転・拡大の間に、1 コマ 16 ms を超えるサンプルを見つける（docs/perf/frames.md）。
//
//   cd web && npm run wasm && npx vite --port 5187 --strictPort     （別の端末で。5173 は使わない）
//   node tools/frame-check/check.cjs [--url http://localhost:5187] [--only 名前の一部|…] [--group 欄|…] [--from N] [--to M]
//        [--steps 6] [--sliders 3] [--out 置き場] [--tag frames] [--jobs 1] [--nodraw] [--requests]
//
// ページ ?bench=1&set=frames（web/src/lib/benchFrames.ts）を Chrome で開き、1 歩を 準備・計算・転送・登録・描画 に分けて測って、次を置き場に書く:
// - <tag>.md: 16 ms を超えた操作の表（遅い順）、<tag>.json: 全部の操作の数
// - <tag>-requests.jsonl（--requests）: 計算担当へ送った頼み。replay.mjs が Node で流し直す（画面なしで計算だけを測る・直す前後の頂点を比べる）
//
// 手元（本物の GPU）: そのまま流す。描画の列まで意味がある。計測が乱れないよう --jobs 1 のまま、ほかの重い仕事と並べない。
// GPU の無い所: --nodraw を付ける。WebGL の描く命令だけを空にするので、計算・転送・登録は測れるが、描画の列は意味が無い。
// --jobs N: サンプルを N 個のページに分けて並べる（頼みを集めるとき用。並べると時間は延びるので、時間の比べには使わない）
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
const jobs = Number(opt('--jobs', '1'))
const nodraw = args.includes('--nodraw')
const wantRequests = args.includes('--requests')
const outDir = path.resolve(opt('--out', path.join(os.tmpdir(), 'graphploter-frame-check')))
const tag = opt('--tag', 'frames')
const pass = ['only', 'group', 'steps', 'sliders'].filter((k) => args.includes(`--${k}`)).map((k) => `&${k}=${encodeURIComponent(opt(`--${k}`))}`).join('')

/** ページの中で、ほかのスクリプトより先に流す */
function prepare({ nodraw, wantRequests }) {
  if (nodraw) {
    for (const k of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced', 'drawRangeElements']) WebGL2RenderingContext.prototype[k] = function () {}
  }
  if (!wantRequests) return
  // 計算担当への頼みを、サンプルと操作の印を付けて残す。型のある配列は {$: 型, v: 数} にする
  const log = (globalThis.__frameRequests = [])
  const numbers = new Map()
  const pack = (_, v) => (ArrayBuffer.isView(v) ? { $: v.constructor.name, v: Array.from(v, (x) => (Number.isFinite(x) ? x : String(x))) } : typeof v === 'number' && !Number.isFinite(v) ? { $: 'n', v: String(v) } : v)
  const send = Worker.prototype.postMessage
  Worker.prototype.postMessage = function (m, ...rest) {
    if (m && typeof m === 'object' && globalThis.__framesAt && ('source' in m || m.type === 'cap' || 'releaseItem' in m)) {
      if (!numbers.has(this)) numbers.set(this, numbers.size)
      const [sample, op] = globalThis.__framesAt.split('\u001f')
      log.push(JSON.stringify({ sample, op, worker: numbers.get(this), m }, pack))
    }
    return send.call(this, m, ...rest)
  }
}

async function part(browser, from, to, requests, note) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  await page.addInitScript(prepare, { nodraw, wantRequests })
  await page.goto(`${base}/?bench=1&set=frames${pass}&from=${from}${Number.isFinite(to) ? `&to=${to}` : ''}`)
  let last = ''
  let since = Date.now()
  for (;;) {
    const s = await page.evaluate(() => ({
      done: globalThis.__benchResults ?? null,
      line: (document.querySelector('.bench-report')?.textContent ?? '').split('\n')[0],
      requests: (globalThis.__frameRequests ?? []).splice(0),
    }))
    if (requests && s.requests.length) fs.writeSync(requests, s.requests.join('\n') + '\n')
    if (s.done) {
      await page.close()
      return { results: s.done.frames, errors }
    }
    if (s.line !== last) {
      last = s.line
      since = Date.now()
      note(last)
    } else if (Date.now() - since > 300_000) {
      const results = await page.evaluate(() => globalThis.__benchPartial ?? [])
      console.log(`5 分進まなかったので打ち切った: ${last}`)
      await page.close()
      return { results, errors, stopped: last }
    }
    await page.waitForTimeout(500)
  }
}

;(async () => {
  const t0 = Date.now()
  const browser = await launchBrowser()
  fs.mkdirSync(outDir, { recursive: true })
  const requests = wantRequests ? fs.openSync(path.join(outDir, `${tag}-requests.jsonl`), 'w') : null
  const first = Number(opt('--from', '1'))
  let last = Number(opt('--to', 'Infinity'))
  if (jobs > 1 && !Number.isFinite(last)) throw Error('--jobs には --to が要る（分ける範囲を決めるため）')
  // 小さな組に分けて、空いたページが次の組を取る（1 ページ 1 組なので、長い一巡でもメモリがたまらない）
  const size = jobs > 1 ? 12 : last - first + 1
  const queue = []
  for (let a = first; a <= last; a += size) queue.push([a, Math.min(last, a + size - 1)])
  const all = []
  let logged = 0
  await Promise.all(
    Array.from({ length: jobs }, async () => {
      for (let q = queue.shift(); q; q = queue.shift()) {
        const r = await part(browser, q[0], q[1], requests, (line) => {
          if (Date.now() - logged < 15_000) return
          logged = Date.now()
          console.log(`${((Date.now() - t0) / 1000).toFixed(0)} 秒 [${q[0]}〜]: ${line}`)
        }).catch((e) => {
          // ページが落ちた・読み直された組は、知らせて次の組へ
          console.log(`${q[0]}〜${q[1]} の組が途中で終わった: ${e.message.slice(0, 120)}`)
          return { results: [], errors: [], stopped: `${q[0]}〜${q[1]}` }
        })
        all.push({ at: q[0], ...r })
      }
    }),
  )
  const page = await browser.newPage()
  const renderer = await page.evaluate(rendererName)
  await browser.close()
  all.sort((a, b) => a.at - b.at)
  const results = all.flatMap((r) => r.results)
  const { formatFrames } = await import('../../web/src/lib/benchFrames.ts')
  const head = `GPU: ${renderer}${nodraw ? '（描く命令は空。描画の列は意味が無い）' : ''}\n時刻: ${new Date().toISOString()}・${((Date.now() - t0) / 60000).toFixed(1)} 分\n\n`
  fs.writeFileSync(path.join(outDir, `${tag}.md`), head + formatFrames(results) + '\n')
  fs.writeFileSync(path.join(outDir, `${tag}.json`), JSON.stringify({ renderer, nodraw, results }, null, 1))
  console.log(head + formatFrames(results).split('\n').slice(0, 24).join('\n'))
  const errors = all.flatMap((r) => r.errors)
  if (errors.length) console.log(`ページの誤り ${errors.length}: ${errors.slice(0, 5).join(' / ')}`)
  console.log(`書いた所: ${path.join(outDir, tag)}.md・.json`)
  if (all.some((r) => r.stopped)) process.exitCode = 1
})().catch((e) => {
  console.error(e)
  process.exit(1)
})
