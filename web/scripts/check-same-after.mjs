// 保存して開き直す・元に戻す・並べ替え・複製・非表示・2D と 3D・スライダーの後も、行の答えと図と設定が前と同じかを、Chromium の本物の画面で確かめる。
//
//   node --experimental-strip-types --no-warnings scripts/check-same-after.mjs --base http://localhost:5191
//        [--list 組の表.tsv] [--make 組の数] [--write 選んだ組を書く所] [--part 1/4] [--only 名前の一部] [--ops 操作,…] [--jobs 5] [--out 報告.json] [--verbose] [--times] [--reload]
//
// --base の代わりに --dist 組み立てた所（NODE_ENV=development npx vite build --mode development --outDir 組み立てた所）なら、開発サーバーは要らない。
// 組は、既定では scripts/same-after.tsv の 60 組（4 個の CPU で 106 秒。--dist のとき）。--make 300 は、サンプル 300 個と core/tests/data の複数の行の組 300 個を等間隔に選び、本当にページを読み込み直す（1 時間ほど）。
// 開発サーバー（vite。window.__check がある）は別に立てておく。画面の無い所でも動く（画面なしの Chromium で流す）。
//
// 見る所は 3 段に分ける:
//   値   … 行の真偽・値・誤り・スライダーの値が違う
//   図   … 図の頂点・描き方の違い、保存する設定の違い
//   説明 … 説明の文だけの違い
// 行の順番を変えた・行を消した後は、「その並びを開き直した答え」と同じかを見る（前の並びの答えと同じとは限らない。条件は上の行だけを読むため）。
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { createRequire } from 'node:module'
import { tmpdir } from 'node:os'
import { dirname, extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'

const { chromium } = createRequire(import.meta.url)('playwright-core')
const here = dirname(fileURLToPath(import.meta.url))
const args = process.argv.slice(2)
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d)
/** --dist: 組み立てたファイルを、この台本が配る（ブラウザーが覚えておけるので、読み込み直すたびに大きな WASM を受け取らない） */
const dist = opt('--dist', '')
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' }
const server = dist && createServer((req, res) => {
  const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(/\/$/, '/index.html')
  try {
    const body = readFileSync(join(dist, path))
    res.writeHead(200, { 'content-type': TYPES[extname(path)] ?? 'application/octet-stream', 'cache-control': path.startsWith('/assets/') ? 'max-age=86400, immutable' : 'no-cache' }).end(body)
  } catch {
    res.writeHead(404).end()
  }
})
if (server) await new Promise((r) => server.listen(0, '127.0.0.1', r))
const base = server ? `http://127.0.0.1:${server.address().port}` : opt('--base', 'http://localhost:5191')
const jobs = Number(opt('--jobs', 5))
const only = opt('--only', '')
const ops = opt('--ops', '').split(',').filter(Boolean)
const reloads = args.includes('--make') || args.includes('--reload')
const verbose = args.includes('--verbose')

// ---- 組 ----

/** 等間隔に n 個 */
const spread = (list, n) => (list.length <= n ? list : Array.from({ length: n }, (_, k) => list[Math.floor(((k + 0.5) * list.length) / n)]))

/** サンプル n 個と、答えの表の複数の行の組 n 個 */
async function make(n) {
  const { SAMPLE_GROUPS } = await import('../src/lib/samples.ts')
  const { make: tables } = await import('../../core/scripts/rows/tables.mjs')
  const samples = spread(SAMPLE_GROUPS.flatMap((g) => g.samples), n).map((s) => ({ sample: s.label }))
  const seen = new Set()
  const rows = (await tables({})).rows
    .filter((r) => r.source.includes(';;') && r.how !== '読めない')
    .filter((r) => !seen.has(r.source) && seen.add(r.source))
  const sheets = spread(rows, n).map((r) => ({ at: r.at, rows: r.source.split(';;').map((x) => x.trim()) }))
  // 途中で止めても両方が見られるように、交互に
  return sheets.flatMap((g, k) => [g, ...samples.slice(k, k + 1)])
}
/** 表の 1 行: サンプル<TAB>題 か 印<TAB>LaTeX ;; LaTeX …。印の終わりが「真」「偽」なら、終わりの行の初めの答えも見る */
const read = (path) =>
  readFileSync(path, 'utf8').split(/\r?\n/).filter((l) => l && !l.startsWith('#')).map((l) => {
    const [kind, text] = l.split('\t')
    return kind === 'サンプル' ? { sample: text } : { at: kind, rows: text.split(';;').map((x) => x.trim()) }
  })
const nameOf = (g) => g.sample ?? g.rows.join(' ;; ')

// ---- ページの中で動かす関数 ----

/** 待っている計算が無くなるまで待って、行の答え・図・保存する状態を読む */
async function pageLook(limit = 25000) {
  const check = window.__check
  const wait = (ms) => new Promise((r) => setTimeout(r, ms))
  const sort = (v) => (Array.isArray(v) ? v.map(sort) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== undefined).sort(([a], [b]) => (a < b ? -1 : 1)).map(([k, x]) => [k, sort(x)])) : v)
  const clean = (t) => t?.replace(/[\d.]+ ms/g, '')
  const figure = (id) => {
    const p = window.__viewer.plots.get(id)
    if (!p) return '無'
    if (window.__viewer.gpu3dShown(id) || window.__viewer.gpuShown(id)) return 'gpu'
    let [n, sum] = [0, 0]
    const seen = new Set()
    const visit = (o) => {
      if (!o || seen.has(o) || o.visible === false) return
      seen.add(o)
      const a = o.geometry?.attributes?.instanceStart ?? o.geometry?.attributes?.position
      if ((o.isMesh || o.isLine || o.isPoints) && a) {
        const count = Math.min(a.count, o.geometry.drawRange.count)
        n += count
        for (let i = 0; i < Math.min(a.array.length, count * 3); i += 7) sum += Math.abs(a.array[i])
      }
      o.children?.forEach(visit)
    }
    for (const key of Object.keys(p)) if (p[key]?.isObject3D) visit(p[key])
    return `${n}:${sum.toPrecision(4)}`
  }
  const read = () => {
    const rows = check.rows().map((r) => ({ ...r, kind: clean(r.kind), info: clean(r.info), figure: figure(r.id) }))
    const own = new Set(rows.map((r) => r.id))
    const aux = [...window.__viewer.plots.keys()].filter((id) => !own.has(id)).map(figure).sort((a, b) => parseInt(a) - parseInt(b))
    const state = JSON.parse(JSON.stringify(sort(check.state())))
    // 開いているだけの印・グラフの名前・画面の最後の桁
    for (const it of state.items) if (it.shadow) { delete it.shadow.open; if (!Object.keys(it.shadow).length) delete it.shadow }
    for (const it of state.items) if (it.looks) { delete it.looks.frame; if (!Object.keys(it.looks).length) delete it.looks }
    // 図の枠の覚え（2D で一度描くと入る。図を動かさないためのもので、選んだ設定ではない）
    for (const it of state.items) if (it.view) { for (const k of Object.keys(it.view)) if (/^box\d*$/.test(k)) delete it.view[k]; if (!Object.keys(it.view).length) delete it.view }
    for (const f of state.folders ?? []) delete f.collapsed
    delete state.title
    // 2D の切り口の既定（書いていなければ、開いたときに入る）
    state.space = { flatPlane: 2, flatPos: state.space.slice.map(() => 0).slice(0, 3), flatTilt: [0, 0], ...state.space }
    for (const r of rows) if (r.param) delete r.info // 「計算中」の覚え。スライダーの行では出さない
    return { rows: JSON.parse(JSON.stringify(rows)), aux, state }
  }
  const t0 = performance.now()
  await wait(30)
  let last = ''
  for (;;) {
    if (check.idle()) {
      const now = JSON.stringify(read())
      if (now === last) return { ...JSON.parse(now), ms: performance.now() - t0 }
      last = now
    } else last = ''
    if (performance.now() - t0 > limit) return { ...read(), late: true, ms: limit }
    await wait(25)
  }
}

/** 行への操作 */
async function pageAct([kind, k, value]) {
  const check = window.__check
  const wait = (ms) => new Promise((r) => setTimeout(r, ms))
  const rows = () => [...document.querySelectorAll('aside li.item[data-item-id]')]
  const id = check.rows()[k]?.id
  const row = () => document.querySelector(`aside li.item[data-item-id="${id}"]`)
  const button = (label) => row().querySelector(`button[aria-label="${label}"]`)
  check.settleUndo()
  const type = (field, latex) => {
    field.value = latex
    field.dispatchEvent(new InputEvent('input', { bubbles: true, composed: true }))
  }
  switch (kind) {
    case 'stop': check.stop(); break
    case 'clear':
      check.stop()
      if (check.blank) check.blank()
      else check.clear() // この口の無い前の版と比べるとき
      await wait(20)
      break
    case 'type':
      for (const latex of k) {
        const blank = () => [...document.querySelectorAll('aside li.item math-field')].reverse().find((f) => f.value === '')
        for (let n = 0; n < 50 && !blank(); n++) await wait(20)
        type(blank(), latex)
        await wait(20)
      }
      break
    case 'sample': {
      document.querySelectorAll('aside .samples, aside .samples details').forEach((d) => (d.open = true))
      await wait(50)
      const chip = [...document.querySelectorAll('aside .samples button.chip')].find((b) => b.textContent.trim() === k.trim())
      if (!chip) return '題が無い'
      chip.click()
      await wait(300)
      document.querySelectorAll('aside .samples').forEach((d) => (d.open = false))
      check.stop()
      break
    }
    case 'open':
      document.querySelectorAll('aside li.folder button.fold[aria-expanded="false"]').forEach((b) => b.click())
      break
    case 'delete': button('削除').click(); break
    case 'copy': button('複製').click(); break
    case 'hide': button('非表示にする').click(); break
    case 'show': button('表示する').click(); break
    case 'rewrite': type(row().querySelector('math-field'), value); await wait(20); document.activeElement?.blur(); break
    case 'move':
      row().querySelector('.index').dispatchEvent(new KeyboardEvent('keydown', { key: value < 0 ? 'ArrowUp' : 'ArrowDown', altKey: true, bubbles: true }))
      break
    case 'slide': {
      const r = row().querySelector('input[type=range]')
      r.value = String(value)
      r.dispatchEvent(new Event('input', { bubbles: true }))
      r.dispatchEvent(new Event('change', { bubbles: true }))
      break
    }
    case 'flat': document.querySelector('button.mode-toggle').click(); break
    case 'undo': document.querySelector('.undo-delete').click(); break
    case 'redo': document.querySelector('.undo-redo').click(); break
  }
  await wait(0)
  check.settleUndo()
  return rows().length
}

// ---- 比べる ----

const VERDICT = /恒等式としては偽|いつも偽|偽|真|決められません|決まりません|分かりません|成り立ちません|成り立ちます|矛盾|解ではありません|解です/g
/** 誤りの行には、前の種類の文が残っていても画面には出ない */
const kindOf = (r) => (r.error ? undefined : r.kind)
/** 行の答え（真偽の言葉・値・誤り） */
const answer = (r) => ({
  verdict: ([kindOf(r), r.info, ...(r.notes ?? [])].join(' ').match(VERDICT) ?? []).slice(0, 2).join(' '),
  error: r.error ? r.error.slice(0, 200) : '',
  value: r.value,
  exact: r.exact?.latex ?? (r.exact?.kind === 'notExist' ? '無' : ''),
  param: r.param,
  limit: r.limit && { kind: r.limit.kind, value: r.limit.value },
})
const words = (r) => [kindOf(r), r.info, r.paramNote, r.notes?.length ? r.notes : undefined]
/** 図の違い: 頂点の和は、軸の目盛り・破線の分だけ揺れる。メッシュと GPU のどちらで描くかは計算の時間で決まる。
 * 積分に添える線の破線の刻みは、画面の範囲が決まる前に頼んだかで 1.5 倍変わる（slack） */
const sameFigure = (a, b, slack = 0.02) => {
  if (a === b) return true
  const empty = (x) => x === '無' || x.startsWith('0:')
  if (a === 'gpu' || b === 'gpu') return !empty(a) && !empty(b)
  if (empty(a) || empty(b)) return empty(a) && empty(b)
  const [[n, s], [m, t]] = [a, b].map((x) => x.split(':').map(Number))
  return Math.abs(n - m) <= slack * n && Math.abs(s - t) <= slack * Math.abs(s)
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
function gap(a, b, path = '') {
  if (same(a, b)) return []
  if (typeof a === 'number' && typeof b === 'number' && Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b), 1e-3)) return []
  if (a && b && typeof a === 'object' && typeof b === 'object') return [...new Set([...Object.keys(a), ...Object.keys(b)])].flatMap((k) => gap(a[k], b[k], `${path}/${k}`))
  return [`${path}: ${JSON.stringify(a)?.slice(0, 160)} → ${JSON.stringify(b)?.slice(0, 160)}`]
}
/** 前と後の違いを、段ごとに */
function compare(want, got) {
  const out = []
  const say = (level, text) => out.push([level, text])
  if (got.late || want.late) say('時間', `計算が終わらない（${want.late ? '前' : ''}${got.late ? '後' : ''}）`)
  if (want.rows.length !== got.rows.length) say('図', `行の数 ${want.rows.length} → ${got.rows.length}`)
  want.rows.forEach((w, k) => {
    const g = got.rows[k]
    if (!g) return
    // 隠した行は、表示するまで計算しない（名前を調べるときだけ計算するので、誤りが分かっているかは開き方で変わる。画面には出ない）
    if (!w.visible && !g.visible && (w.stale || g.stale)) return
    const values = gap(answer(w), answer(g))
    const lines = w.defs === g.defs ? '' : ` ［渡した行が違う: ${JSON.stringify(w.defs)} → ${JSON.stringify(g.defs)}］`
    if (values.length) say('値', `行 ${k + 1} ${w.latex}${values.join('、')}${lines}`)
    else if (!same(words(w), words(g))) say('説明', `行 ${k + 1} ${w.latex}${gap(words(w), words(g)).join('、')}${lines}`)
    if (w.visible && !sameFigure(w.figure, g.figure)) say('図', `行 ${k + 1} ${w.latex} 図 ${w.figure} → ${g.figure}`)
  })
  if (want.aux.length !== got.aux.length || want.aux.some((a, k) => !sameFigure(a, got.aux[k], 0.4))) say('図', `積分などの図 ${want.aux.join(' ')} → ${got.aux.join(' ')}`)
  for (const d of gap(want.state, got.state)) say('図', `設定 ${d}`)
  return out
}

/** いちばん古い版の保存データの形: あとから増えた項目（persist.ts の「古い保存データには無い」）を全部落とし、座標の範囲は数で持つ */
const oldest = (s) => ({
  version: 1,
  items: s.items.map(({ latex, color, visible, opacity, grid, lineWidth, ranges, vertical, slider }) => ({
    latex, color, visible, opacity, grid, lineWidth, ranges, vertical, slider: { min: slider.min, max: slider.max, complex: slider.complex, stack: slider.stack },
  })),
  domain: s.domain,
  resolution: s.resolution,
  implicitResolution: s.implicitResolution,
  perspective: s.perspective,
  dark: s.dark,
  space: { dims: s.space.dims, axes: s.space.axes, slice: s.space.slice, rotation: s.space.rotation, center: s.space.center, perspective: 0, ranges: s.space.slice.map((_, k) => (k > 2 ? [-1, 1] : null)) },
})

// ---- 1 組 ----

async function ready(page) {
  await page.waitForFunction(() => !!window.__viewer && !!window.__check?.loaded(), null, { timeout: 60000 })
}
/** --times: 何に時間がかかったか（ミリ秒の合計） */
const spent = {}
const timed = async (name, f) => {
  const t = Date.now()
  try {
    return await f()
  } finally {
    spent[name] = (spent[name] ?? 0) + Date.now() - t
  }
}
const look = (page) => timed('落ち着くのを待つ', () => page.evaluate(pageLook))
const act = (page, ...a) => timed(`操作 ${a[0]}`, () => page.evaluate(pageAct, a))

async function one(page, g, seed) {
  const found = []
  const note = (op, list) => list.forEach(([level, text]) => found.push({ op, level, text }))
  const want = (op) => ops.length === 0 || ops.includes(op)
  await act(page, 'clear')
  if (g.sample) {
    const r = await act(page, 'sample', g.sample)
    if (r === '題が無い') return [{ op: '開く', level: '時間', text: '題が無い' }]
    await act(page, 'open')
  } else await act(page, 'type', g.rows)
  let first = await look(page)
  if (g.sample) {
    // 図が届いてから始まる ▶（ε のつまみなど）も止める
    await act(page, 'stop')
    first = await look(page)
  }
  if (first.late) return [{ op: '開く', level: '時間', text: '計算が終わらない' }]
  const maths = first.rows.map((r, k) => ({ ...r, k })).filter((r) => r.latex !== '')
  const n = maths.length
  if (n === 0) return [{ op: '開く', level: '時間', text: '行が無い' }]
  const truth = /(真|偽)$/.exec(g.at ?? '')?.[1]
  const said = answer(maths[n - 1]).verdict
  if (truth && !said.includes(truth)) found.push({ op: '初めの答え', level: '値', text: `${truth} のはず: ${said || maths[n - 1].error || maths[n - 1].kind}` })
  const pick = maths[seed % n].k
  const back = async (op) => note(op, compare(first, await look(page)))

  let deleted = null
  if (want('消す')) {
    await act(page, 'delete', pick)
    deleted = await look(page)
    await act(page, 'undo')
    await back('消して元に戻す')
    await act(page, 'redo')
    note('消すのをやり直す', compare(deleted, await look(page)))
    await act(page, 'undo')
    await look(page)
  }
  if (want('書き換え')) {
    const latex = maths[seed % n].latex
    await act(page, 'rewrite', pick, /=/.test(latex) ? `${latex}+1` : `${latex}=7`)
    const changed = await look(page)
    await act(page, 'undo')
    await back('書き換えて元に戻す')
    await act(page, 'redo')
    note('書き換えをやり直す', compare(changed, await look(page)))
    await act(page, 'undo')
    await look(page)
  }
  if (want('複製')) {
    await act(page, 'copy', pick)
    await look(page)
    await act(page, 'delete', pick + 1)
    await back('複製して消す')
  }
  const shown = maths.find((r, k) => k >= seed % n && r.visible && !r.param) ?? maths.find((r) => r.visible && !r.param)
  if (shown && want('非表示')) {
    await act(page, 'hide', shown.k)
    await look(page)
    await act(page, 'show', shown.k)
    await back('非表示にして戻す')
  }
  // ボタンは 2D と 3D の行き来。4D 以上の見方は 3D に、深い拡大は 2D を出ると終わる（決めてある動き）
  if (want('2D') && !first.state.ndView && !first.state.deep) {
    await act(page, 'flat')
    await look(page)
    await act(page, 'flat')
    await back('2D と 3D を往復')
  }
  const slider = maths.find((r) => r.param && Number.isFinite(r.param[1]) && r.param[2] === 0 && /=\s*-?[\d.]+\s*$/.test(r.latex))
  if (slider && want('スライダー')) {
    const range = await page.evaluate((id) => {
      const r = document.querySelector(`aside li.item[data-item-id="${id}"] input[type=range]`)
      return r && [Number(r.min), Number(r.max), Number(r.value)]
    }, slider.id)
    if (range && Math.abs(range[2] - slider.param[1]) < 1e-9) {
      await act(page, 'slide', slider.k, range[2] === range[1] ? range[0] : (range[1] + range[2]) / 2)
      await look(page)
      await act(page, 'slide', slider.k, range[2])
      const now = await look(page)
      // つまみで戻した行は小数で書き直される（5.0 → 5）
      for (const s of [now.state.items[slider.k], now.rows[slider.k]]) if (Number(s.latex.split('=')[1]) === slider.param[1]) s.latex = slider.latex
      note('スライダーを戻す', compare(first, now))
      await act(page, 'undo')
      await act(page, 'undo')
      await look(page)
    }
  }
  // 保存する文字にして開く。--make・--reload では本当にページを読み込み直す
  const fresh = async () => {
    if (!reloads) {
      await timed('開き直す', () => page.evaluate(async () => window.__check.open(JSON.parse(JSON.stringify(window.__check.state())))))
      return look(page)
    }
    await timed('読み込み直す', async () => { await page.reload(); await ready(page) })
    return look(page)
  }
  let moved = null
  if (n > 1 && want('動かす')) {
    const at = pick === maths[n - 1].k ? pick - 1 : pick
    const before = (await look(page)).rows.map((r) => r.latex).join('\n')
    await act(page, 'move', at, 1)
    moved = await look(page)
    if (moved.rows.map((r) => r.latex).join('\n') !== before) {
      const again = await fresh()
      note('動かした後と、開き直した後', compare(again, moved))
      await act(page, 'move', at + 1, -1)
      await back('動かして戻す')
    }
  }
  if (want('開き直す')) note('保存して開き直す', compare(first, await fresh()))
  if (deleted) {
    await act(page, 'delete', pick)
    await look(page)
    note('消した後と、開き直した後', compare(await fresh(), deleted))
    if (want('共有')) {
      // 共有リンクは、元の並びで
      await page.evaluate(async ([s, reloads]) => {
        const { hash } = new URL(await window.__check.share(s))
        if (reloads) location.hash = hash
        else window.__check.open(await window.__check.decode(hash.slice(3)))
      }, [first.state, reloads])
      if (reloads) await page.reload()
      await ready(page)
      note('共有リンクで開く', compare(first, await look(page)))
    }
  }
  if (want('古い形')) {
    // 読み方は版で増えるので答えは比べない。行が消えない・式とスライダーの値が同じ・開けないことがない、だけを見る
    await page.evaluate((s) => window.__check.open(s), oldest(first.state))
    const old = await look(page)
    const kept = (r) => [r.latex, r.param]
    note('前の版の形で開く', gap(maths.map(kept), old.rows.filter((r) => r.latex).map((r, k) => (maths[k]?.param ? kept(r) : [r.latex, undefined]))).map((d) => ['図', `行 ${d}`]))
  }
  return found
}

// ---- 全部 ----

const all = (args.includes('--make') ? await make(Number(opt('--make'))) : read(opt('--list', join(here, 'same-after.tsv')))).filter((g) => nameOf(g).includes(only))
if (args.includes('--write')) {
  // 選んだ組を表にして終わる
  writeFileSync(opt('--write'), all.map((g) => (g.sample ? `サンプル\t${g.sample}` : `${g.at}\t${g.rows.join(' ;; ')}`) + '\n').join(''))
  process.exit(0)
}
const [part, parts] = opt('--part', '1/1').split('/').map(Number)
const groups = all.filter((_, k) => k % parts === part - 1)
const t0 = Date.now()
const report = []
let next = 0
await Promise.all(
  Array.from({ length: Math.min(jobs, groups.length) }, async () => {
    // 窓ごとに別のブラウザー（計算担当の処理を分ける）
    const home = mkdtempSync(join(tmpdir(), 'same-after-'))
    const browser = await chromium.launchPersistentContext(home, { channel: 'chrome', headless: true, viewport: { width: 760, height: 420 }, args: ['--disk-cache-size=2000000000', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-background-timer-throttling'] })
    let page = null
    const errors = []
    const open = async () => {
      await page?.close()
      page = await browser.newPage()
      page.on('pageerror', (e) => errors.push(e.message))
      page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)))
      await page.goto(`${base}/`, { timeout: 60000 })
      await ready(page)
    }
    await open()
    while (next < groups.length) {
      const k = next++
      const g = groups[k]
      const start = Date.now()
      let found
      try {
        found = await Promise.race([one(page, g, k), new Promise((_, no) => setTimeout(() => no(Error('180 秒で終わらない')), 180000))])
      } catch (e) {
        found = [{ op: '台本', level: '時間', text: String(e).split('\n')[0] }]
        await open().catch(() => {})
      }
      for (const e of errors.splice(0)) found.push({ op: 'console', level: '図', text: e })
      const ms = Date.now() - start
      report.push({ k, name: nameOf(g), at: g.at, ms, found })
      if (found.length || verbose) console.log(`${found.length ? 'NG' : 'ok'} ${k + 1}/${groups.length} ${nameOf(g).slice(0, 160)}  ${(ms / 1000).toFixed(1)} 秒`)
      for (const f of found.slice(0, 12)) console.log(`   ${f.level} ［${f.op}］ ${f.text.slice(0, 700)}`)
      if (opt('--out')) writeFileSync(opt('--out'), JSON.stringify(report, null, 1))
    }
    await browser.close()
    rmSync(home, { recursive: true, force: true })
  }),
)
const count = (level) => report.filter((r) => r.found.some((f) => f.level === level)).length
console.log(`${groups.length} 組・${((Date.now() - t0) / 1000).toFixed(0)} 秒。違った組: 値 ${count('値')}・図と設定 ${count('図')}・説明 ${count('説明')}・終わらない ${count('時間')}`)
if (args.includes('--times')) console.log(spent)
if (server) server.close()
process.exit(report.some((r) => r.found.length) ? 1 : 0)
