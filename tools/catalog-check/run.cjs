// 式・概念集の一括の試し（2026-12-17）。抜き出した式の一覧（JSON）を、本物の画面（?bench=1&set=catalog）に 1 つずつ貼り、
// 行ごとの誤り・足したスライダー・描いた道・三角形の数・時間と、描いた絵（JPEG）を残す。
//
//   cd web && npx vite --port 5191 --strictPort      （別の端末で。5173 は使わない）
//   node tools/catalog-check/run.cjs 一覧.json 置き場 [--url http://localhost:5191] [--from N] [--only N,N,...] [--budget 30000]
//        [--step RD2] [--expect tools/catalog-check/expect-21.json]
//        [--guard RD2 --base ../catalog-work/run1/results.jsonl [--triage ../catalog-work]]
//
// 一覧.json: [{ n, file, id, title, setting, role, lines: [LaTeX…] }…]（抜き出しの道具の出力）
// 置き場/results.jsonl に 1 行 1 項目で足していく（途中で止めても、同じ置き場で再開すれば済んだ n を飛ばす）。絵は 置き場/shots/n.jpg
// 置き場は毎回新しい所にする（同じ置き場は済んだ n を飛ばす）
// 2D・3D の決め方: 設定の欄が 2D/3D/4D で始まればそれ。無ければ次の順（modeOf）:
//   φ・ρ を使う、または r と θ・φ の両方を使う → 3D（球座標）／ w・w_2・w_3 を使う → 4D・5D・6D（複素の章でも。i w のように文字に続くものも）／
//   成分が 3 つ以上の組 → 3D（複素の章でも）／ z を使う → 3D（複素の章を除く）／ ほかは 2D
// 設定の欄から読むもの（settingOf）: 箱 ±N・パラメータ 名前=値・1 文字の名前の範囲（名前∈[a,b]・a≤名前≤b）・中心 (a,b)（窓の中心）。
//   範囲は、組の行の後ろの括弧に入れる（AB3 の書き方）
//
// 文書 21（docs/plan-catalog-reading.md）の期待の表:
//   --step RD2      expect-21.json の steps に RD2 を含む n だけを流す
//   --expect 表     結果を期待と比べて、n ごとに「合う」「合わない（理由）」と合計を出す（置き場の expect.txt にも書く）。終わりのコード = 合わない数。
//                   steps が 2 つ以上の n は、--step で見ているステップが最後でなければ「読める」までを見る（全部済んでから最終の期待）。
//                   表の done に入っていないステップが残る n は、合わないとき「合わない（RDn がまだ）」と数える
//   --guard RD2     run1 で「正しい」だった n のうち、表の guards.RD2（正規表現）に合う行を含むものだけを流し、
//                   --base（run1 の results.jsonl）と比べて、誤りの有無・種類・三角形の数（±20 %）が変わった n を出す
//                   （run1 と入力・モードが変わった n は、道具の直しで変わったものとして別に数える）。終わりのコード = 変わった数
//
// 文書 22（docs/plan-render-correctness.md の 2.4）で足した期待（項目に書く。RC0）:
//   ink: [min, max]       図の所（いちばん大きい canvas）の画素のうち、背景から RGB の距離 INK_DIST より離れた画素の割合（格子の線は数えない）
//   inkCenter: [min, max] 同じ割合を、図の中心の 1/3 × 1/3（面積の 1/9）の中だけで数えたもの
//   points: 最小          説明の「N 個の点」の N の下限
//   noInfo: 正規表現      種類・説明がこれに合ってはいけない
//   gpu: false | true     その行が GPU の画素ごとの描き方・光線を使っていない（使っている）こと（results の行の gpu）。
//                         results の行には GPU を使わなかった理由 gpuReason（⚙ の描画の方法の欄と同じ文。無ければ null）も入る（RC3）
//   repeat: N             同じ n を N 回流し、全部合うときだけ合う（置き場の results.jsonl に n ごとの rec と reps を残す）
//   view: [dx, dy, dz]    落ち着いた後、撮る前に視点の向き（見る所からカメラへの向き。既定は sliceInset.ts の HOME_VIEW_DIRECTION
//                         [1.1, -1.5, 0.9]）をこれにする（距離は「視点」のボタンと同じ）。既定の視点から面をほぼ真横に見てしまい、
//                         正しい面が細い帯に見える式の ink を数えるため（354。文書 22 の RC12）。--expect の表がある時だけ効く。
//                         開発サーバーの window.__viewer を使う（無ければ results の行の viewError に書き、既定の視点のまま撮って「合わない」と数える）
//   guardKinds: { ステップ: 正規表現 }   --guard で、run1 の種類がこれに合う行を含む n だけを比べる（guards と両方あれば「両方に合う」）
// ink の数え方と閾値（2026-12-17。run21 の絵 = 撮った JPEG で測った。背景 = 明るいテーマの固定色。距離 48。まわり 5×5 が全部離れた画素だけ数える）:
//   細い曲線・軸・文字だけの絵（483 の正しい単位円・486・0・1・198・2）は 0.0001。帯: 482 0.042・638 0.014・640 0.068・642 0.164。
//   ほぼ全面: 644 0.48・646 0.79・652 0.96・654 0.96。曲線の上限は 0.004（正しい絵の 40 倍・帯の 1/3.5）、全面の下限は 0.8。
//   最初に決めた「距離 48 で背景から離れた画素」だけでは、軸（赤・緑）と画面の部品で正しい円でも 0.028（482 は 0.072）になり、
//   652 の全面を最頻色＝背景と見誤ったので、背景を固定し、細い線を数えない（5×5）ことにした。
const fs = require('fs')
const path = require('path')

/** 背景の色から離れた画素とみなす RGB の距離（2026-12-17 に run21 の 482・483・652・0 で決めた。下の数を参照） */
const INK_DIST = 48
/** 図の背景（明るいテーマ。web/src/lib/Viewer.ts の LIGHT.background = 0xf7f7f4） */
const INK_BG = [0xf7, 0xf7, 0xf4]

/** 一番外の組の成分の数（(a, b, c) なら 3。組でなければ 0） */
function tupleSize(latex) {
  const s = latex.trim().replace(/^\\left\s*/, '')
  if (!s.startsWith('(')) return 0
  let depth = 0
  let commas = 0
  for (let k = 0; k < s.length; k++) {
    const c = s[k]
    if (c === '(' || c === '{' || c === '[') depth++
    else if (c === ')' || c === '}' || c === ']') {
      depth--
      if (depth === 0) return k >= s.length - 8 || /^\s*(\\right\)|\)|\\ |,)/.test(s.slice(k)) ? commas + 1 : 0
    } else if (c === ',' && depth === 1 && s[k - 1] !== '\\') commas++  // \, は細い空白で、成分の区切りではない
  }
  return 0
}

const GREEK = { ε: '\\varepsilon', π: '\\pi', θ: '\\theta', φ: '\\varphi', λ: '\\lambda', μ: '\\mu', σ: '\\sigma', ω: '\\omega', α: '\\alpha', β: '\\beta', γ: '\\gamma', δ: '\\delta', ρ: '\\rho' }
const tex = (s) => s.replace(/[επθφλμσωαβγδρ]/g, (c) => GREEK[c] + ' ').replace(/√\(?([\d.]+)\)?/g, '\\sqrt{$1}').trim()
// 範囲の名前に使える 1 文字（座標 x・y・z・w は範囲ではなく表示の箱なので除く）
const NAME1 = 'a-vA-Zεπθφλμσωαβγδρ'

/**
 * 設定の欄から: 表示範囲の半分（箱 ±N）、窓の中心（中心 (a,b)）、パラメータの最初の値（n=8,24,64 → n=8 の行）、
 * 範囲（t∈[0,2π]・r∈[-2,2]・0≤t≤1。1 文字の名前ならギリシャ文字も）。w=c=… の断面（4D）は読まない
 */
function settingOf(e) {
  const st = e.setting || ''
  const box = /箱 ?±([\d.]+)/.exec(st)
  const cm = /中心 ?[(（]\s*([-\d.]+)\s*,\s*([-\d.]+)\s*[)）]/.exec(st)
  const params = []
  for (const m of st.matchAll(/(?:^|[・、\s])([a-zA-Zεπθφλμσωαβγδ])=([^・、。]+)/g)) {
    if (/^[xyzw]$/.test(m[1]) || /=/.test(m[2])) continue
    const first = m[2].split(',')[0].trim()
    if (!first || /[[\]∈]/.test(first)) continue
    params.push(`${tex(m[1])}=${tex(first)}`)
  }
  const ranges = []
  // 「u,v∈[a,b]」の組を先に取り除いてから、1 つずつの「名前∈[a,b]」を読む（カンマの後ろの v∈[…] も読めるように）
  let rest = st
  rest = rest.replace(new RegExp(`([${NAME1}]),([${NAME1}])∈\\[([^,\\]]+),([^\\]]+)\\]`, 'g'), (_, a, b, lo, hi) => {
    for (const v of [a, b]) ranges.push(`${tex(lo)}\\le ${tex(v)}\\le ${tex(hi)}`)
    return ' '
  })
  for (const m of rest.matchAll(new RegExp(`(?<![${NAME1}])([${NAME1}])∈\\[([^,\\]]+),([^\\]]+)\\]`, 'g'))) ranges.push(`${tex(m[2])}\\le ${tex(m[1])}\\le ${tex(m[3])}`)
  for (const m of rest.matchAll(new RegExp(`([-\\d.π/]+)≤([${NAME1}])≤([-\\d.π/]+)`, 'g'))) ranges.push(`${tex(m[1])}\\le ${tex(m[2])}\\le ${tex(m[3])}`)
  return {
    half: box ? Number(box[1]) : 5,
    center: cm ? [Number(cm[1]), Number(cm[2])] : undefined,
    params,
    ranges,
  }
}

/** 式の文字だけを残す（命令・\text{…}・\operatorname{…} の中身を除く）。w などの 1 文字の名前を探すため */
function bareLetters(s) {
  return s
    .replace(/\\(?:operatorname|mathrm|text|mathbf|boldsymbol|mathcal)\s*\{[^}]*\}/g, ' ')
    .replace(/\\[a-zA-Z]+/g, ' ')
}

function modeOf(e) {
  const st = (e.setting || '').trim()
  const m = /^(\d)D/.exec(st)
  if (m) return { flat: m[1] === '2', dims: Math.max(3, Number(m[1])) }
  const all = e.lines.join(' ')
  const complex = /複素/.test(e.chapter + e.section + e.title)
  const bare = bareLetters(all.replace(/\\(zeta|mathbb\{Z\}|Z)/g, ''))
  const usesZ = /(^|[^a-zA-Z])z([^a-zA-Z]|$)/.test(bare)
  // w は、前が i・r などの文字でもよい（(x+iw)）。w_2・w_3 は 5D・6D
  const usesW = /(^|[^a-vx-zA-Z])w([^a-zA-Z]|$)/.test(bare)
  const wDims = /w_\{?3\}?/.test(bare) ? 6 : /w_\{?2\}?/.test(bare) ? 5 : usesW ? 4 : 0
  // 球座標: ρ を使う、または φ を r か θ と一緒に使う（φ だけの行は、群・関数の名前のこともあるので平らのまま。
  // φ_1(x)・φ(x) のように添字・括弧の続くものは関数の名前なので数えない）
  const usesRho = /\\(?:rho|varrho)(?![a-zA-Z_(])/.test(all)
  const usesPhi = /\\(?:phi|varphi)(?![a-zA-Z_(])/.test(all)
  const usesTheta = /\\theta(?![a-zA-Z_(])/.test(all)
  const usesR = /(^|[^a-zA-Z\\])r([^a-zA-Z]|$)/.test(bare)
  const size = Math.max(0, ...e.lines.map(tupleSize))
  if (size >= 4 || wDims) return { flat: false, dims: Math.max(4, size, wDims) }
  if (usesRho || (usesPhi && (usesR || usesTheta)) || size >= 3) return { flat: false, dims: 3 }
  if (!complex && usesZ) return { flat: false, dims: 3 }
  return { flat: true, dims: 3 }
}

/** 画面に貼る行（パラメータの行を先に、媒介変数の範囲は組の行の後ろの括弧に） */
function inputOf(e, set) {
  return [...set.params, ...e.lines.map((l) => (set.ranges.length && tupleSize(l) >= 2 ? `${l}\\ (${set.ranges.join(',')})` : l))]
}

/**
 * 絵（PNG・JPEG のバイト）の塗った画素の割合。page の中で <img> に読み、canvas の getImageData で数える（文書 22 の RC0）。
 * 背景は明るいテーマの固定色 INK_BG（面が画面いっぱいのとき、いちばん多い色を背景にすると 0 になるため）。{ ink, center }
 */
async function inkOf(page, buf, mime) {
  return page.evaluate(
    async ({ url, dist, bgc }) => {
      const img = new Image()
      img.src = url
      await img.decode()
      const w = img.naturalWidth
      const h = img.naturalHeight
      const c = document.createElement('canvas')
      c.width = w
      c.height = h
      const g = c.getContext('2d', { willReadFrequently: true })
      g.drawImage(img, 0, 0)
      const d = g.getImageData(0, 0, w, h).data
      const bg = { r: bgc[0], g: bgc[1], b: bgc[2] }
      const d2 = dist * dist
      // 背景から離れた画素のうち、まわり 5 × 5 が全部離れているものだけを数える（軸・文字・細い曲線は 1〜3 画素の幅で、数えない）
      const far = new Uint8Array(w * h)
      for (let i = 0; i < w * h; i++) {
        const dr = d[i * 4] - bg.r
        const dg = d[i * 4 + 1] - bg.g
        const db = d[i * 4 + 2] - bg.b
        far[i] = dr * dr + dg * dg + db * db > d2 ? 1 : 0
      }
      const R = 2
      const rowRun = new Uint8Array(w * h) // 同じ行の左右 R 画素が全部 far か
      for (let y = 0; y < h; y++) {
        let run = 0
        for (let x = 0; x < w; x++) {
          run = far[y * w + x] ? run + 1 : 0
          if (run >= 2 * R + 1) rowRun[y * w + x - R] = 1
        }
      }
      const colRun = new Int32Array(w) // 列ごとに、上から続く rowRun の数
      let all = 0
      let mid = 0
      let midN = 0
      const x0 = Math.floor(w / 3)
      const x1 = Math.floor((2 * w) / 3)
      const y0 = Math.floor(h / 3)
      const y1 = Math.floor((2 * h) / 3)
      for (let y = 0; y < h; y++) {
        for (let x = 0; x < w; x++) {
          colRun[x] = rowRun[y * w + x] ? colRun[x] + 1 : 0
          // (x, y - R) を中心にした 5 × 5 が全部 far（列の続きが 2R + 1 以上）
          const solid = colRun[x] >= 2 * R + 1
          const cy = y - R
          if (solid) all++
          if (cy >= y0 && cy < y1 && x >= x0 && x < x1) {
            midN++
            if (solid) mid++
          }
        }
      }
      // 中心の 1/9 の分母は、その窓の面積（上の数え方は窓の行が 1 行ずれても面積が変わらない）
      midN = (x1 - x0) * (y1 - y0)
      return { ink: all / (w * h), center: mid / midN }
    },
    { url: `data:${mime};base64,${buf.toString('base64')}`, dist: INK_DIST, bgc: INK_BG },
  )
}

// ---- 期待の表（2.1）----

/** 読み取りの誤り（2.1）。ここに入らない誤り（変数 '…' はここでは使えません・定義を追加・スライダーを追加など）は数えない */
const READ_ERR = /まだ使えません|添字は文字の後ろに|ここに値が必要|余分な文字|閉じ括弧|の下に.*の形で|積分の変数を|場合分けは|使えない文字|多すぎます/

const normName = (s) => String(s).replace(/[_{}\\\s]/g, '').toLowerCase()
const stepNo = (s) => Number(/\d+/.exec(s)[0])
const numIn = (s) => {
  const m = /([\d,]+)\s*個の(?:点|三角形)/.exec(s || '')
  return m ? Number(m[1].replace(/,/g, '')) : 0
}
// 点の行（種類「点」「点 × 4」。三角形も「N 個の点」の説明も無い）も描いたもの（文書 21 の RD5 の 214・451）
// 画素ごとの図（脱出時間。三角形も点も無い）も描いたと数える（RD6 の D13）
// 積分だけの行は「∫ 積分を描く」の図の行（integralView）が描いたもの（行そのものは平面を描かない。RD11 の D11）
// 伝達関数（霧の箱。三角形も点も無い）も描いたと数える。描けたかは ink・inkCenter で見る（文書 22 の RC9 の 198）
const drawn = (r) =>
  (r.triangles || 0) > 0 ||
  numIn(r.info) > 0 ||
  /^点(?: × \d+)?$/.test(r.kind || '') ||
  /^脱出時間（/.test(r.kind || '') ||
  /伝達関数（/.test(r.kind || '') ||
  /^ニュートン法（/.test(r.kind || '') ||
  (!!r.integralView && !r.integralView.error && ((r.integralView.triangles || 0) > 0 || numIn(r.integralView.info) > 0))

/**
 * 1 つの n の結果 rec を期待 item と比べる。partial = 全部のステップが済む前の見方（「読める」まで）。
 * 返り値 { ok, why }
 */
function judge(item, rec, partial) {
  if (!rec) return { ok: false, why: '流していない' }
  if (rec.crash) return { ok: false, why: `落ちた: ${rec.crash}` }
  if ((rec.console || []).length) return { ok: false, why: `画面の誤り: ${rec.console[0].replace(/\s+/g, ' ').slice(0, 80)}` }
  // 次元・平ら・窓の中心・貼った行（道具の直し。RD0）は、どの期待にも付けられる
  const st = rec.state || {}
  if (item.dims !== undefined && st.dims !== item.dims) return { ok: false, why: `次元 ${st.dims}（期待 ${item.dims}）` }
  if (item.flat !== undefined && st.flat !== item.flat) return { ok: false, why: `平ら ${st.flat}（期待 ${item.flat}）` }
  if (item.center) {
    const d = st.domain
    const c = d && [(d.xmin + d.xmax) / 2, (d.ymin + d.ymax) / 2]
    if (!c || Math.abs(c[0] - item.center[0]) > 1e-6 || Math.abs(c[1] - item.center[1]) > 1e-6) return { ok: false, why: `窓の中心 ${c}（期待 ${item.center}）` }
  }
  if (item.inputHas && !(rec.input || []).some((l) => new RegExp(item.inputHas).test(l))) return { ok: false, why: `貼った行に ${item.inputHas} が無い` }
  const claim = (item.steps || []).includes('RD8')
  const rows = (rec.rows || []).filter((r) => !r.param)
  const want = partial && item.want !== 'mode' ? 'read' : item.want
  const bad = (r) => {
    if (!r.error) return false
    if (partial && claim && /多すぎます/.test(r.error)) return false
    return READ_ERR.test(r.error)
  }
  const readBad = rows.find(bad)
  if (readBad && want !== 'mode' && want !== 'notKind' && want !== 'hint') return { ok: false, why: `読み取りの誤り: ${readBad.error.slice(0, 60)}` }
  if (claim && want === 'read' && !partial) {
    const k = rows.find((r) => /連立方程式の点/.test(r.kind || ''))
    if (k) return { ok: false, why: `主張の行が連立方程式の点: ${k.kind}` }
  }
  const kindOk = (re) => rows.some((r) => new RegExp(re).test(r.kind || ''))
  // 文書 22 の期待（RC0）。どの want にも付けられる。途中のステップの見方（partial）では見ない
  if (!partial) {
    if (item.noInfo) {
      const re = new RegExp(item.noInfo)
      const hit = rows.find((r) => re.test(`${r.kind || ''}\n${r.info || ''}`))
      if (hit) return { ok: false, why: `種類・説明が ${item.noInfo} に合う: ${(hit.kind || hit.info || '').slice(0, 40)}` }
    }
    if (item.points !== undefined) {
      const best = Math.max(0, ...rows.map((r) => numIn(r.info)))
      if (best < item.points) return { ok: false, why: `点が ${best} 個（期待 ${item.points} 以上）` }
    }
    if (item.gpu !== undefined) {
      const used = rows.some((r) => !!r.gpu)
      if (used !== item.gpu) return { ok: false, why: `GPU ${used}（期待 ${item.gpu}）` }
    }
    if (item.view && (rec.viewError || !rec.view)) return { ok: false, why: `視点を変えられない: ${rec.viewError || 'view を流していない'}` }
    for (const [key, field] of [['ink', 'ink'], ['inkCenter', 'inkCenter']]) {
      if (!item[key]) continue
      const v = rec.ink?.[field === 'ink' ? 'ink' : 'center']
      if (v === undefined || v === null) return { ok: false, why: `${key} を測れていない` }
      if (v < item[key][0] || v > item[key][1]) return { ok: false, why: `${key} ${v.toFixed(4)}（期待 ${item[key][0]}〜${item[key][1]}）` }
    }
  }
  switch (want) {
    case 'read': {
      // noErr があれば、それに合う誤りも無いこと（447 の定義の行に内部の名前の誤りが無い。文書 21 の RD4）
      if (item.noErr && !partial) {
        const e = rows.find((r) => new RegExp(item.noErr).test(r.error || ''))
        if (e) return { ok: false, why: `誤り: ${e.error.slice(0, 60)}` }
      }
      return { ok: true, why: '' }
    }
    case 'draw': {
      const err = rows.find((r) => r.error)
      if (err) return { ok: false, why: `誤り: ${err.error.slice(0, 60)}` }
      if (!rows.some(drawn)) return { ok: false, why: '三角形も点も無い' }
      if (item.kind && !kindOk(item.kind)) return { ok: false, why: `種類が ${item.kind} に合わない` }
      for (const name of item.noAdd || []) if ((rec.added || []).some((a) => normName(a) === normName(name))) return { ok: false, why: `${name} のスライダーを足した` }
      // paramRows: LaTeX がこの正規表現に合う行は、パラメータの行（スライダー）になっていること（座標の名前の行 r = 0.5。RD10）
      for (const p of item.paramRows || []) {
        const r = (rec.rows || []).find((x) => new RegExp(p).test(x.latex || ''))
        if (!r || !r.param) return { ok: false, why: `${p} の行がパラメータでない${r ? `: ${r.kind || r.error || ''}` : ''}` }
      }
      return { ok: true, why: '' }
    }
    case 'true':
      if (rows.some((r) => /成り立たない|偽/.test(r.kind || ''))) return { ok: false, why: '偽になった' }
      return kindOk('成り立つ（真）') ? { ok: true, why: '' } : { ok: false, why: '種類が真でない' }
    case 'identity':
      return kindOk('恒等式') ? { ok: true, why: '' } : { ok: false, why: '種類に恒等式が無い' }
    case 'hint': {
      const re = new RegExp(item.hint)
      const hit = (rec.rows || []).some((r) => re.test(`${r.error || ''}\n${r.info || ''}\n${r.unfinished || ''}\n${(r.buttons || []).join('\n')}`))
      return hit ? { ok: true, why: '' } : { ok: false, why: `案内に ${item.hint} が無い` }
    }
    case 'notKind': {
      const re = new RegExp(item.kind)
      const field = item.where === 'info' ? 'info' : 'kind'
      const hit = rows.find((r) => re.test(r[field] || ''))
      return hit ? { ok: false, why: `${field} が ${item.kind} に合う: ${(hit[field] || '').slice(0, 40)}` } : { ok: true, why: '' }
    }
    case 'mode': {
      const re = new RegExp(item.noErr || 'すでに定義')
      const e = (rec.rows || []).find((r) => re.test(r.error || ''))
      if (e) return { ok: false, why: `誤り: ${e.error.slice(0, 60)}` }
      return { ok: true, why: '' }
    }
    default:
      return { ok: false, why: `期待の状態 ${want} を知らない` }
  }
}

/** repeat: N の項目は、同じ n の記録（rec.reps）が N 個そろい、全部が合うときだけ合う。それ以外は judge と同じ */
function judgeRepeat(item, rec, partial) {
  if (!item.repeat || !rec) return judge(item, rec, partial)
  const reps = rec.reps || [rec]
  if (reps.length < item.repeat) return { ok: false, why: `${reps.length} 回しか流していない（期待 ${item.repeat} 回）` }
  const bad = reps.map((r, i) => ({ i, r: judge(item, r, partial) })).filter((x) => !x.r.ok)
  return bad.length ? { ok: false, why: `${reps.length} 回中 ${bad.length} 回が合わない（${bad[0].i + 1} 回目: ${bad[0].r.why}）` } : { ok: true, why: '' }
}

/** --expect: 表の n（step があればそのステップの n だけ）を results と比べて文にする。{ lines, bad } */
function expectReport(table, results, step) {
  const lines = []
  let ok = 0
  let bad = 0
  let notYet = 0
  const done = new Set(table.done || [])
  const ns = Object.keys(table.items)
    .map(Number)
    .sort((a, b) => a - b)
  for (const n of ns) {
    const item = table.items[n]
    const steps = item.steps || []
    if (step && !steps.includes(step)) continue
    const last = steps.length ? steps.reduce((a, b) => (stepNo(b) > stepNo(a) ? b : a)) : null
    const partial = !!step && last !== step
    const r = judgeRepeat(item, results.get(n), partial)
    if (r.ok) {
      ok++
      lines.push(`${n}\t合う${partial ? '（読めるまで）' : ''}\t${item.want}`)
    } else {
      bad++
      const pending = steps.filter((s) => !done.has(s))
      const tag = pending.length ? `（${pending.join('・')} がまだ）` : ''
      if (pending.length) notYet++
      lines.push(`${n}\t合わない${tag}\t${item.want}\t${r.why}`)
    }
  }
  lines.push(`合計: 合う ${ok}・合わない ${bad}（うちステップがまだ ${notYet}）`)
  return { lines, bad }
}

/** --guard: base（run1）と今回の結果を比べる。変わった n の理由の一覧 */
function compareGuard(base, now) {
  if (!now) return { kind: 'missing', why: '流していない' }
  if (now.crash) return { kind: 'changed', why: `落ちた: ${now.crash}` }
  if (JSON.stringify(base.input) !== JSON.stringify(now.input) || JSON.stringify(base.mode) !== JSON.stringify(now.mode)) {
    return { kind: 'tool', why: '道具の直しで入力かモードが変わった' }
  }
  if ((now.rows || []).length !== (base.rows || []).length) return { kind: 'changed', why: `行の数 ${base.rows.length} → ${now.rows.length}` }
  const why = []
  base.rows.forEach((b, i) => {
    const x = now.rows[i]
    if (!!b.error !== !!x.error) why.push(`${i + 1} 行目の誤り: ${b.error || '無し'} → ${x.error || '無し'}`)
    else if ((b.kind || null) !== (x.kind || null)) why.push(`${i + 1} 行目の種類: ${b.kind} → ${x.kind}`)
    else {
      const t0 = b.triangles || 0
      const t1 = x.triangles || 0
      if (Math.abs(t1 - t0) > 0.2 * t0) why.push(`${i + 1} 行目の三角形: ${t0} → ${t1}`)
    }
  })
  return why.length ? { kind: 'changed', why: why.join(' / ') } : { kind: 'same', why: '' }
}

const readJsonl = (p) => (fs.existsSync(p) ? fs.readFileSync(p, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)) : [])

/** 三つの triage-*.tsv から、判定が「正しい」の n の集合 */
function correctSet(dir) {
  const out = new Set()
  for (const f of fs.readdirSync(dir)) {
    if (!/^triage-.*\.tsv$/.test(f)) continue
    for (const line of fs.readFileSync(path.join(dir, f), 'utf8').split('\n').slice(1)) {
      const c = line.split('\t')
      if (c[2] === '正しい') out.add(Number(c[0]))
    }
  }
  return out
}

async function main() {
  const { launchBrowser, rendererName } = require('../gpu-g3/browser.cjs')
  const args = process.argv.slice(2)
  const opt = (name, def) => {
    const i = args.indexOf(name)
    return i >= 0 ? args[i + 1] : def
  }
  const [listPath, outDir] = args
  if (!listPath || !outDir) throw new Error('使い方: run.cjs 一覧.json 置き場')
  const base = opt('--url', 'http://localhost:5191')
  const from = Number(opt('--from', '0'))
  const only = opt('--only', null)?.split(',').map(Number)
  const budget = Number(opt('--budget', '30000'))
  const step = opt('--step', null)
  const guard = opt('--guard', null)
  const expectPath = opt('--expect', null)
  const basePath = opt('--base', null)
  const table = expectPath ? JSON.parse(fs.readFileSync(expectPath, 'utf8')) : null
  if ((step || guard) && !table) {
    // --guard は guards の表が、--step は steps の表が要る（--expect の表を読む）
    throw new Error('--step・--guard には --expect 表.json が要ります')
  }
  if (guard && !basePath) throw new Error('--guard には --base（run1 の results.jsonl）が要ります')

  const list = JSON.parse(fs.readFileSync(listPath, 'utf8'))
  fs.mkdirSync(path.join(outDir, 'shots'), { recursive: true })
  const resultPath = path.join(outDir, 'results.jsonl')
  const countOf = new Map()
  for (const r of readJsonl(resultPath)) countOf.set(r.n, (countOf.get(r.n) || 0) + 1)
  const wantReps = (n) => table?.items?.[n]?.repeat || 1
  const done = new Set([...countOf].filter(([n, c]) => c >= wantReps(n)).map(([n]) => n))

  // 流す n の範囲
  let pick = () => true
  let baseByN = null
  if (guard) {
    if (!table.guards?.[guard]) throw new Error(`表に guards.${guard} が無い`)
    const re = new RegExp(table.guards[guard])
    const good = correctSet(opt('--triage', path.resolve(path.dirname(basePath), '..')))
    baseByN = new Map(readJsonl(basePath).map((r) => [r.n, r]))
    const kre = table.guardKinds?.[guard] ? new RegExp(table.guardKinds[guard]) : null
    // guardKinds: run1 の行の種類がこれに合う行を含む n だけ（陰関数などを LaTeX の形でなく種類で選ぶ）
    pick = (e) =>
      good.has(Number(e.n)) &&
      baseByN.has(Number(e.n)) &&
      e.lines.some((l) => re.test(l)) &&
      (!kre || (baseByN.get(Number(e.n)).rows || []).some((r) => kre.test(r.kind || '')))
  } else if (step) {
    pick = (e) => (table.items[e.n]?.steps || []).includes(step)
  }
  const todo = list.filter((e) => e.n >= from && pick(e) && !done.has(e.n) && (!only || only.includes(e.n)))
  // repeat: N の項目は、まだ足りない回数だけ並べる（同じ n を続けて流す）
  const plan = todo.flatMap((e) => Array.from({ length: wantReps(e.n) - (countOf.get(e.n) || 0) }, () => e))
  console.log(`${todo.length} 項目・${plan.length} 回（済み ${done.size}）`)

  const browser = await launchBrowser()
  let page = null
  let pageErrors = []
  const open = async () => {
    if (page) await page.close().catch(() => {})
    page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 })
    page.on('pageerror', (e) => pageErrors.push('pageerror: ' + e.message.slice(0, 300)))
    page.on('console', (m) => {
      if (m.type() === 'error') pageErrors.push(m.text().slice(0, 300))
    })
    await page.goto(`${base}/?bench=1&set=catalog`)
    await page.waitForFunction(() => !!globalThis.__catalog, null, { timeout: 120_000 })
  }
  await open()
  console.log('GPU:', await page.evaluate(rendererName))
  const t0 = Date.now()
  for (const [k, e] of plan.entries()) {
    const set = settingOf(e)
    const mode = { ...modeOf(e), half: set.half, ...(set.center ? { center: set.center } : {}) }
    const lines = inputOf(e, set)
    pageErrors = []
    const start = Date.now()
    let out
    try {
      const r = await Promise.race([
        page.evaluate(({ lines, mode, budget }) => globalThis.__catalog.load(lines, { ...mode, budget }), { lines, mode, budget }),
        new Promise((_, rej) => setTimeout(() => rej(new Error('timeout')), budget + 60_000)),
      ])
      const rows = await page.evaluate(() => globalThis.__catalog.report())
      const state = await page.evaluate(() => globalThis.__catalog.state())
      // 期待の表の view: 撮る前に視点の向きを変える（RC12）
      const view = table?.items?.[e.n]?.view
      let viewError = null
      if (view) {
        viewError = await page.evaluate((d) => {
          const v = globalThis.__viewer
          if (!v) return 'window.__viewer が無い（開発サーバーでない）'
          const t = v.controls.target
          v.camera.position.set(t.x + d[0], t.y + d[1], t.z + d[2])
          v.resetCamera(true)
          return null
        }, view)
        await page.waitForTimeout(500)
      }
      // 描く所（いちばん大きい canvas）の絵
      const box = await page.evaluate(() => {
        let best = null
        for (const c of document.querySelectorAll('canvas')) {
          const r = c.getBoundingClientRect()
          if (!best || r.width * r.height > best.width * best.height) best = { x: r.x, y: r.y, width: r.width, height: r.height }
        }
        return best
      })
      let ink = null
      if (box && box.width > 10) {
        await page.screenshot({ path: path.join(outDir, 'shots', `${e.n}.jpg`), type: 'jpeg', quality: 55, clip: box })
        // 塗った画素の割合は、JPEG の傷みを避けて PNG で撮り直して数える（どの n にも測っておく。文書 22 の RC0）
        ink = await inkOf(page, await page.screenshot({ type: 'png', clip: box }), 'image/png').catch(() => null)
      }
      out = { n: e.n, ink, mode, ...(view ? { view, viewError } : {}), input: lines, state, settled: r.settled, added: r.added, rows, ms: Date.now() - start, console: pageErrors.slice(0, 5) }
    } catch (err) {
      out = { n: e.n, mode, crash: String(err.message || err).slice(0, 300), ms: Date.now() - start, console: pageErrors.slice(0, 5) }
      await open().catch((e2) => console.error('開き直せない', e2))
    }
    fs.appendFileSync(resultPath, JSON.stringify(out) + '\n')
    if (k % 10 === 0 || out.crash) {
      const errs = out.rows ? out.rows.filter((x) => x.error).length : '-'
      console.log(`${((Date.now() - t0) / 1000).toFixed(0)}s ${k + 1}/${plan.length} n=${e.n} ${e.file}:${e.id} ${out.ms}ms err=${errs}${out.crash ? ' CRASH ' + out.crash : ''}`)
    }
  }
  await browser.close()
  console.log(`終わり: ${((Date.now() - t0) / 60000).toFixed(1)} 分`)

  let code = 0
  const results = new Map()
  for (const r of readJsonl(resultPath)) {
    const first = results.get(r.n)
    if (first) first.reps.push(r)
    else results.set(r.n, Object.assign(r, { reps: [r] }))
  }
  if (guard) {
    const tooled = []
    const changed = []
    let same = 0
    for (const e of list.filter(pick)) {
      if (only && !only.includes(e.n)) continue
      const c = compareGuard(baseByN.get(e.n), results.get(e.n))
      if (c.kind === 'same') same++
      else if (c.kind === 'tool') tooled.push(e.n)
      else changed.push(`${e.n}\t${c.why}`)
    }
    const text = [
      `${guard}: 変わらない ${same}・道具の直しで入力かモードが変わった ${tooled.length}（${tooled.join(',')}）・変わった ${changed.length}`,
      ...changed,
    ].join('\n')
    console.log(text)
    fs.writeFileSync(path.join(outDir, `guard-${guard}.txt`), text + '\n')
    code = changed.length
  }
  if (expectPath && !guard) {
    const rep = expectReport(table, results, step)
    const text = rep.lines.join('\n')
    console.log(text)
    fs.writeFileSync(path.join(outDir, 'expect.txt'), text + '\n')
    code = rep.bad
  }
  process.exit(code)
}

module.exports = { inkOf, INK_DIST, judgeRepeat, tupleSize, settingOf, modeOf, inputOf, judge, expectReport, compareGuard, READ_ERR }

if (require.main === module) {
  main().catch((e) => {
    console.error(e)
    process.exit(1)
  })
}
