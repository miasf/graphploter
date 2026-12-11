// #277（文書 18 の区切りの組 C）: 組み立て（リンク）中のシェーダーのプログラムを deleteProgram すると、Chrome が GPU のプロセスの中で
// 消えたプログラムに完了を問い合わせ続け、console に `GL_INVALID_VALUE: glGetProgramiv: Program object expected.` を 1 本あたり 12 回出す。
// three.js は材質を捨てるとすぐ消すので、Viewer は文脈の deleteProgram を包んで、組み立て中のものは終わってから消す（web/src/lib/programDelete.ts）。
// その検査。ブラウザの選び方は G3 と同じ（tools/gpu-g3/browser.cjs）。開発サーバーは自分で立てる（vite・空いているポート・依存の置き場は一時フォルダ）。
// WASM は先に web で npm run wasm。
//
//   cd web && npm run test:gpu      （Y1 の検査の後に回る）
//   node --experimental-strip-types --no-warnings tools/gpu-277/check.mjs [--base http://localhost:5187]   （--base: 立てておいた開発サーバーを使う）
//
// 確かめること:
// 1. 対照: アプリなしの WebGL2 で、組み立て中のプログラム 4 本をすぐ消すと警告が出る（この環境で警告が見えるか。
//    出なければ 2・3 は確かめにならないので、そう出す。KHR_parallel_shader_compile が無い・組み立てがすぐ終わる環境）
// 2. 同じことを programDelete.ts を付けた文脈ですると、警告 0。待っていたプログラムも 20 秒以内に全部消える
// 3. アプリで #277 の手順（2D で 6 行を 150 ms ごとに入れ、x²+y²=0.3 を入れてすぐ ⚙ の描画の方法をメッシュに、
//    (0.5−y, x−0.5) を入れてすぐ ⚙ の描き方を LIC に）: console の GL_INVALID の警告 0、組み立て中に消したプログラム 0
import fs from 'fs'
import os from 'os'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { createRequire } from 'module'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
const web = path.join(root, 'web')
const require = createRequire(import.meta.url)
const { launchBrowser, rendererName } = require('../gpu-g3/browser.cjs')

const args = process.argv.slice(2)
let base = ''
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--base') base = args[++i]
  else throw new Error('知らない引数: ' + args[i])
}

let server = null
if (!base) {
  if (!fs.existsSync(path.join(web, 'src/wasm-core/graph_core_bg.wasm'))) {
    console.error('WASM がありません。先に web で npm run wasm')
    process.exit(1)
  }
  const { createServer } = await import(pathToFileURL(createRequire(path.join(web, 'package.json')).resolve('vite')).href)
  // 依存をまとめた置き場（node_modules/.vite）は作業ツリーの間で同じものなので、ほかの開発サーバーと取り合わないように分ける
  server = await createServer({
    root: web,
    configFile: path.join(web, 'vite.config.ts'),
    cacheDir: path.join(os.tmpdir(), 'graphploter-gpu277-vite'),
    logLevel: 'error',
    clearScreen: false,
    server: { port: 0, strictPort: false },
  })
  await server.listen()
  base = `http://localhost:${server.httpServer.address().port}`
}

const GL_INVALID = /GL_INVALID/
let failed = 0
const browser = await launchBrowser()

/** ページの中で: 組み立てに時間のかかるプログラムを n 本作ってリンクし、すぐ消す。helper があれば先に文脈に付ける */
async function deleteWhileLinking({ n, helper }) {
  const gl = document.createElement('canvas').getContext('webgl2')
  if (!gl) return { error: 'WebGL2 が使えない' }
  const ext = !!gl.getExtension('KHR_parallel_shader_compile')
  const waiting = helper ? (await import(helper)).deferLinkingProgramDeletes(gl) : () => 0
  let body = ''
  for (let i = 0; i < 400; i++) body += `x = sin(x * ${(1 + i / 97).toFixed(4)} + cos(x + ${i}.0)) * exp(-x * x * ${(i / 1000).toFixed(4)});\n`
  const sh = (type, src) => {
    const s = gl.createShader(type)
    gl.shaderSource(s, src)
    gl.compileShader(s)
    return s
  }
  const progs = []
  for (let k = 0; k < n; k++) {
    const p = gl.createProgram()
    gl.attachShader(p, sh(gl.VERTEX_SHADER, '#version 300 es\nin vec2 p; void main() { gl_Position = vec4(p, 0.0, 1.0); }'))
    gl.attachShader(p, sh(gl.FRAGMENT_SHADER, `#version 300 es\nprecision highp float; uniform float u; out vec4 o; // ${k}\nvoid main() { float x = u + gl_FragCoord.x;\n${body} o = vec4(x); }`))
    gl.linkProgram(p)
    progs.push(p)
  }
  for (const p of progs) gl.deleteProgram(p)
  // 画面に描かないので、ここで GPU のプロセスへ送る（送らないと、組み立ても消すのも届かないまま閉じる）
  gl.flush()
  const deferred = waiting()
  const t0 = performance.now()
  while (waiting() > 0 && performance.now() - t0 < 20000) await new Promise((r) => setTimeout(r, 50))
  return { ext, deferred, left: waiting(), ms: Math.round(performance.now() - t0) }
}

/** 同じ生まれ（開発サーバー）の空のページを開き、console の GL_INVALID の警告を数える */
async function blankPage() {
  const page = await browser.newPage()
  const warnings = []
  page.on('console', (m) => GL_INVALID.test(m.text()) && warnings.push(m.text()))
  await page.route(base + '/__gpu277.html', (r) => r.fulfill({ contentType: 'text/html', body: '<!doctype html><title>#277</title>' }))
  await page.goto(base + '/__gpu277.html')
  return { page, warnings }
}

// 1・2: アプリなしの WebGL2
const control = await blankPage()
console.log(`GPU: ${await control.page.evaluate(rendererName)}\n`)
const c = await control.page.evaluate(deleteWhileLinking, { n: 4, helper: '' })
await control.page.waitForTimeout(2000)
await control.page.close()
const sensitive = !c.error && control.warnings.length > 0
if (c.error) {
  console.log(`✗ 1. 対照: ${c.error}`)
  failed++
} else {
  console.log(
    `${sensitive ? '○' : '△'} 1. 対照（そのまま消す）: 警告 ${control.warnings.length} 回（KHR_parallel_shader_compile ${c.ext ? 'あり' : 'なし'}）` +
      (sensitive ? '' : '。この環境では警告が出ないので、2・3 は確かめにならない'),
  )
}
const fixed = await blankPage()
const f = await fixed.page.evaluate(deleteWhileLinking, { n: 4, helper: '/src/lib/programDelete.ts' })
await fixed.page.waitForTimeout(2000)
await fixed.page.close()
if (f.error) {
  console.log(`✗ 2. programDelete.ts: ${f.error}`)
  failed++
} else {
  const ok = fixed.warnings.length === 0 && f.left === 0
  if (!ok) failed++
  console.log(`${ok ? '○' : '✗'} 2. programDelete.ts を付けて消す: 警告 ${fixed.warnings.length} 回、待って消したもの ${f.deferred} 本（${f.ms} ms で全部）、残り ${f.left} 本`)
}

// 3: アプリで #277 の手順
async function settle(page, ms) {
  await page.waitForTimeout(ms)
  await page
    .waitForFunction(
      () =>
        new Promise((resolve) => {
          let n = 0
          let last = performance.now()
          const tick = (t) => {
            n = t - last <= 25 ? n + 1 : 0
            last = t
            if (n >= 20) resolve(true)
            else requestAnimationFrame(tick)
          }
          requestAnimationFrame(tick)
        }),
      null,
      { timeout: 60000 },
    )
    .catch(() => {})
}
/** 空の式の欄に式を入れて「式を追加」を押す（web/scripts/check.cjs の --type と同じ） */
async function type(page, latex) {
  await page.evaluate((l) => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    if (!mf) throw new Error('空の式の欄がありません')
    mf.value = l
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  }, latex)
  await page.waitForTimeout(150)
  await page.locator('button.add', { hasText: '式を追加' }).click()
  await page.waitForTimeout(150)
}
/** 入れたばかりの行の ⚙ を開く（後ろに「式を追加」で足した空の行と、下書きの行がある） */
async function openSettings(page) {
  const gear = await page.evaluateHandle(() => {
    const rows = [...document.querySelectorAll('aside li.item')]
    return rows[rows.length - 3]?.querySelector('button[aria-label="式の設定"]')
  })
  await gear.asElement().click()
}

const ctx = await browser.newContext({ viewport: { width: 1400, height: 860 }, deviceScaleFactor: 1 })
// 組み立て中に（文脈の包みを通らずに）消したプログラムを数える
await ctx.addInitScript(() => {
  const P = WebGL2RenderingContext.prototype
  const del = P.deleteProgram
  const ask = P.getProgramParameter
  window.__gpu277 = { deletes: 0, linking: 0 }
  P.deleteProgram = function (p) {
    window.__gpu277.deletes++
    if (p && !this.isContextLost() && this.getExtension('KHR_parallel_shader_compile') && ask.call(this, p, 0x91b1) === false) window.__gpu277.linking++
    return del.call(this, p)
  }
})
const page = await ctx.newPage()
const warnings = []
const errors = []
page.on('console', (m) => {
  if (GL_INVALID.test(m.text())) warnings.push(m.text())
  else if (m.type() === 'error') errors.push(m.text().slice(0, 200))
})
page.on('pageerror', (e) => errors.push('pageerror: ' + e.message))
try {
  await page.goto(base + '/')
  await page.waitForFunction(() => !!window.__viewer, null, { timeout: 120000 })
  await settle(page, 1000)
  const toggle = page.locator('button.mode-toggle').first()
  if ((await toggle.innerText()).trim() === '2D') await toggle.click()
  await settle(page, 1000)
  for (const l of ['y=0.5', 'y=x^2', '\\left(0.3,0.6\\right)', '\\left(y-0.5,0.5-x\\right)', "x'=y-0.5,\\ y'=0.5-x", 'x^2+y^2=0.5']) await type(page, l)
  await settle(page, 1500)
  await type(page, 'x^2+y^2=0.3')
  await openSettings(page)
  await page.locator('select[aria-label="描画の方法"]').last().selectOption('mesh')
  await page.locator('button', { hasText: '式一覧' }).first().click()
  await settle(page, 1500)
  await type(page, '\\left(0.5-y,x-0.5\\right)')
  await openSettings(page)
  await page.locator('select[aria-label="ベクトル場の描き方"]').last().selectOption('lic')
  await settle(page, 3000)
  const st = await page.evaluate(() => window.__gpu277)
  const ok = warnings.length === 0 && st.linking === 0 && errors.length === 0
  if (!ok) failed++
  console.log(
    `${ok ? '○' : '✗'} 3. #277 の手順: GL_INVALID の警告 ${warnings.length} 回、組み立て中に消したプログラム ${st.linking} 本（消したもの ${st.deletes} 本）、console の誤り ${errors.length} 件`,
  )
  for (const w of [...new Set(warnings)].slice(0, 3)) console.log('   ' + w.slice(0, 160))
  for (const e of errors.slice(0, 5)) console.log('   ' + e)
} catch (e) {
  console.log(`✗ 3. #277 の手順: ${String(e.message || e).split('\n')[0]}`)
  failed++
}

await browser.close()
if (server) await server.close()
console.log(failed ? `\n${failed} 項目が失敗` : '\n全部の項目で合格')
process.exit(failed ? 1 : 0)
