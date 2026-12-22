// 数だけの欄にパラメータの式を書く（文書 20）の確かめ。開発サーバーを立ててから:
//
//   node scripts/check-param-fields.mjs [URL] [--shots 絵の置き場] [--only pc|phone] [--part a1|b|c|sample] [--field 欄の鍵（b・c の欄を 1 つだけ）]
//
// 欄の表（FIELDS）の欄ごとに、PC（1400×860・マウス）とスマホ（390×844・指）の幅で:
//   (1) 欄に文字（a など）を書く → 赤い枠と「a のスライダーを追加」。値は前のまま
//   (2) ボタン → 一覧の一番上に a = 1、欄の値が 1
//   (3) a のスライダーを 3 回動かす → 値が付いていく（欄の文字は式のまま）
//   (4) 保存して開き直す → 式が残り、値も同じ
//   (5) 欄に数を書く → 式が外れる
//   (6) ボタンを押す前後で、欄と同じまとまりの操作（6 つの欄・リセットのボタン）の位置が同じ（0.5 px 以内）。スマホはシートとカードの上端も
// ほかに: 表示範囲の -a・a で a を 2 → −2（逆にならない・理由が出る）、数と 2π の欄は結ばない、リセットで外れる、
// 古い保存（fieldExprs の無い保存）が保存した数で開く、6 つの欄を a で決めて ▶ にした時の updateFieldExprs の時間。
// PF1〜PF3 は FIELDS に欄を足す（open で欄を出し、read で今の値を読む）。
// PF2（式の ⚙ と行の中の欄。B の 16 種類）は ITEM_FIELDS（場面を開き直して流す。--part b でそれだけ、--part a1 で表示範囲だけ）。
// PF3（もと type=number の C の 21 種類）も ITEM_FIELDS（c: true。--part c でそれだけ）と checkCExtras（脱出半径の頼み・配色の止まりの付け替えなど）。
// PF1 の欄（全体の設定の残り A2〜A13）は check-param-fields-pf1.mjs（欄ごとに別の欄のまとまり・パネルを開くので、欄の表と手順を分けた。同じ幅のページをもう 1 つ開いて流す）。
// PF4（サンプル「断面の位置を a で」）は checkSample（--part sample でそれだけ）。全部の欄を流すと PC・スマホで 30 分ほどかかる（背景で流す）。
// ブラウザは自分で起こしたものだけ閉じる（Chrome をまとめて止めない）
import assert from 'node:assert/strict'
import { chromium } from 'playwright-core'
import { join } from 'node:path'
import { checkPanelFields } from './check-param-fields-pf1.mjs'

const args = process.argv.slice(2)
let url = 'http://localhost:5173/'
let shots = null
let only = null
let part = null
/** PF2 の欄の表を、この鍵の欄から流す（直している途中の確かめ用） */
let from = null
/** PF3: 欄の表を飛ばして checkCExtras だけ流す（直している途中の確かめ用） */
let extrasOnly = false
/** PF4: 欄の表の 1 つだけ流す（--field 鍵。揺れる欄を繰り返して確かめる用） */
let onlyField = null
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--shots') shots = args[++i]
  else if (args[i] === '--only') only = args[++i]
  else if (args[i] === '--part') part = args[++i]
  else if (args[i] === '--from') from = args[++i]
  else if (args[i] === '--extras-only') extrasOnly = true
  else if (args[i] === '--field') onlyField = args[++i]
  else url = args[i]
}
const withStats = url.includes('?') ? `${url}&framestats=1` : `${url.replace(/\/?$/, '/')}?framestats=1`

/** 表示範囲の 6 つの欄（A1）。letter は (1) で書く文字（欄ごとに別の名前にして、前の欄のスライダーと重ねない） */
const DOMAIN = ['xmin', 'xmax', 'ymin', 'ymax', 'zmin', 'zmax']
const LETTERS = ['a', 'b', 'c', 'd', 'k', 'm']
const FIELDS = DOMAIN.map((k, i) => ({
  key: `domain.${k}`,
  letter: LETTERS[i],
  label: `${k[0]} の${k.endsWith('min') ? '最小値' : '最大値'}`,
  /** (3) で動かす値（最小 < 最大を保つ） */
  moves: [2, 3, 4],
  /** (5) で書く数 */
  number: k.endsWith('min') ? -3 : 5,
  open: openRange,
  read: (st) => st.domain[k],
}))

async function openRange(ctx) {
  const { page } = ctx
  if (!(await page.locator('.settings-card').count())) await ctx.press(page.getByRole('button', { name: '設定', exact: true }))
  await page.locator('.settings-card').waitFor()
  if (!(await page.locator('.settings-card .ranges').count())) {
    if (await page.locator('.settings-card button.back').count()) await ctx.press(page.locator('.settings-card button.back'))
    await ctx.press(page.locator('.settings-card .cat', { hasText: '表示範囲' }))
  }
  await page.locator('.settings-card .ranges').waitFor()
}

// ---- PF2: 式の ⚙ と行の中の数の欄（B の 16 種類） ----
// 欄ごとに場面（保存の形の行）を開き直して (1)〜(6) を流す。場面は開く前に localStorage の前の版の自動保存（graphploter:state）に入れる
// （開くと一覧の 1 つ目のグラフになる。library.ts の migrate）。行の値は window.__itemField(行の番号, 鍵) で読む（⚙ の欄と同じ単位）

/** 場面: 保存の形の一部（base に重ねる）。行は書いた順。dims は次元 */
const SCENES = {
  accum: { flat: true, items: [{ latex: 'y=\\int_0^x\\sin t\\,dt', color: '#c74440' }], integralsShown: [0] },
  riemann: { flat: true, items: [{ latex: '\\int_{0}^{3}\\frac{x^2}{3}+1\\,dx', color: '#c74440', riemann: { method: 'left', n: 6 } }], integralsShown: [0] },
  slice4: { dims: 4, items: [{ latex: 'x^2+y^2+z^2+w^2=40', color: '#2d70b3', slice: { w: 0 } }] },
  curve: { items: [{ latex: '\\left(t,\\sin t,0\\right)', color: '#2d70b3' }] },
  surface: { items: [{ latex: 'z=\\frac{x^2+y^2}{10}', color: '#2d70b3' }] },
  param: { items: [{ latex: '\\left(3\\cos u,3\\sin u,v\\right)', color: '#388c46' }] },
  sheets: {
    dims: 4,
    items: [
      {
        latex: '\\left(t_1\\sin t_2\\sin t_3\\cos t_4,t_1\\sin t_2\\sin t_3\\sin t_4,t_1\\sin t_2\\cos t_3,t_1\\cos t_2\\right)',
        color: '#388c46',
        ranges: { t1: ['0', '2'], t2: ['0', '\\pi'], t3: ['0', '\\pi'], t4: ['0', '2\\pi'] },
        grid: { enabled: true, x: 1, y: 1, z: 0, u: 6, v: 6, w: 6, width: 1 },
      },
    ],
  },
  escape: {
    flat: true,
    items: [{ latex: 'z_0=0' }, { latex: 'z_{n+1}=z_n^2+x+iy', color: '#888888' }, { latex: '\\operatorname{escape}\\left(z_0,50\\right)', color: '#2d70b3' }],
  },
  newton: { flat: true, items: [{ latex: 'f\\left(z\\right)=z^3-1' }, { latex: '\\operatorname{newton}\\left(f,20\\right)', color: '#2d70b3' }] },
  tiling: { flat: true, items: [{ latex: '\\operatorname{tiling}\\left(7,3\\right)', color: '#2d70b3' }] },
  paint: { flat: true, items: [{ latex: 'x^2+y^2+z^2', color: '#2d70b3' }] },
  // ---- PF3: C の欄（もと type=number の欄）の場面 ----
  nest: { flat: true, items: [{ latex: 'y=x^{x^{x^{\\cdots}}}', color: '#c74440', nestStage: 3 }] },
  conformal: { flat: true, items: [{ latex: 'z\\mapsto e^z', color: '#2d70b3', ranges: { re: ['-2', '2'], im: ['-3', '3'] } }] },
  ifs: {
    flat: true,
    items: [
      { latex: 'f_1\\left(x,y\\right)=\\left(0,0.16y\\right)', visible: false },
      { latex: 'f_2\\left(x,y\\right)=\\left(0.85x+0.04y,-0.04x+0.85y+1.6\\right)', visible: false },
      { latex: 'f_3\\left(x,y\\right)=\\left(0.2x-0.26y,0.23x+0.22y+1.6\\right)', visible: false },
      { latex: 'f_4\\left(x,y\\right)=\\left(-0.15x+0.28y,0.26x+0.24y+0.44\\right)', visible: false },
      { latex: '\\operatorname{ifs}\\left(f_1,f_2,f_3,f_4\\right)', color: '#388c46' },
    ],
  },
  setTerms: { flat: true, items: [{ latex: '\\left\\{\\left(\\frac{1}{n},0\\right)\\mid n\\in\\mathbb{N}\\right\\}', color: '#2d70b3', setTerms: 3000 }] },
  sheets4: { dims: 4, items: [{ latex: 'z=\\ln\\left(x+iy\\right)', color: '#2d70b3', complexMode: 're', riemannSurface: true }] },
  basin: { flat: true, items: [{ latex: "x'=y,\\ y'=x-x^3-0.3y", color: '#2d70b3', basin: { time: 30 } }] },
  ftle: {
    flat: true,
    items: [{ latex: '\\left(-0.1\\pi\\sin\\left(\\pi x\\right)\\cos\\left(\\pi y\\right),0.1\\pi\\cos\\left(\\pi x\\right)\\sin\\left(\\pi y\\right)\\right)', color: '#2d70b3', ftle: { time: 15 } }],
  },
  motion: {
    flat: true,
    items: [
      { latex: 'z_0=0' },
      { latex: 'z_{n+1}=z_n^2+x+iy', color: '#888888' },
      { latex: '\\operatorname{escape}\\left(z_0,50\\right)', color: '#2d70b3', fractal: { motion: true, box: [-5, 5, -5, 5], grid: [64, 64] } },
    ],
  },
  menger: { dims: 3, items: [{ latex: '\\operatorname{menger}\\left(2\\right)', color: '#b0b8c0', fractal: { paint3d: 'steps' } }] },
  rgb: {
    flat: true,
    items: [{ latex: 'z_0=0' }, { latex: 'z_{n+1}=z_n^2+x+iy', color: '#888888' }, { latex: '\\operatorname{escape}\\left(z_0,50\\right)', color: '#2d70b3', fractal: { outer: 'rgb' } }],
  },
  trap: {
    flat: true,
    items: [{ latex: 'z_0=0' }, { latex: 'z_{n+1}=z_n^2+x+iy', color: '#888888' }, { latex: '\\operatorname{escape}\\left(z_0,50\\right)', color: '#2d70b3', fractal: { outer: 'trap' } }],
  },
  stripe: {
    flat: true,
    items: [{ latex: 'z_0=0' }, { latex: 'z_{n+1}=z_n^2+x+iy', color: '#888888' }, { latex: '\\operatorname{escape}\\left(z_0,50\\right)', color: '#2d70b3', fractal: { outer: 'stripe' } }],
  },
  palette: {
    flat: true,
    items: [
      { latex: 'z_0=0' },
      { latex: 'z_{n+1}=z_n^2+x+iy', color: '#888888' },
      {
        latex: '\\operatorname{escape}\\left(z_0,50\\right)',
        color: '#2d70b3',
        fractal: { palette: { stops: [[0, '#000000'], [0.3, '#ff0000'], [0.6, '#00ff00'], [1, '#ffffff']] } },
      },
    ],
  },
}

/** 配色の帯の「✎ 作る・変える」を開く（止まりの欄はその中） */
async function openPaletteEditor(page, press) {
  if (!(await page.locator('.row-settings .editor').count())) await press(page.locator('.row-settings button.edit', { hasText: '作る・変える' }))
  await page.locator('.row-settings .editor').waitFor()
}

/**
 * B の欄の表。row は欄のある行の式、tab は ⚙ のタブ（無ければ行の中の欄）、label は欄の aria-label。
 * expr(L) は (1) で書く式、value(v) は a = v のときの欄の値、moves は (3) で動かす a、number は (5) で書く数（欄の値もそれ）。
 * saved: false は式を保存しない欄（x₀。(4) で式が無くなる）
 */
const ITEM_FIELDS = [
  { key: 'accumAt', scene: 'accum', label: 'x₀', moves: [2, 3, 4], number: 5, saved: false },
  { key: 'riemann.n', scene: 'riemann', label: '分割数 n', moves: [2, 3, 4], number: 9 },
  { key: 'slice.w', scene: 'slice4', label: 'この式の w の値', moves: [2, 3, 4], number: 5 },
  { key: 'lineWidth', scene: 'curve', tab: '見た目', label: '線の太さ', moves: [2, 3, 4], number: 5 },
  { key: 'opacity', scene: 'surface', tab: '見た目', label: '面の濃さ（%）', moves: [2, 3, 4], number: 50 },
  { key: 'layers', scene: 'sheets', tab: '見た目', label: '固定する媒介変数の分割数', moves: [2, 3, 4], number: 5 },
  { key: 'fractal.period', scene: 'escape', tab: '見た目', label: '色の周期', moves: [2, 3, 4], number: 20 },
  { key: 'fractal.shift', scene: 'escape', tab: '見た目', label: '色のずれ', expr: (L) => `\\frac{${L}}{10}`, value: (v) => v / 10, moves: [2, 5, 8], number: 0.25 },
  { key: 'fractal.fade', scene: 'newton', tab: '見た目', label: '明るさが半分になる回数', moves: [2, 3, 4], number: 9 },
  { key: 'fractal.edge', scene: 'tiling', tab: '見た目', label: '敷き詰めの辺の太さ（0 で描かない）', moves: [2, 3, 4], number: 5 },
  { key: 'fractal.tilePeriod', scene: 'tiling', tab: '見た目', label: '敷き詰めの色の周期', moves: [2, 3, 4], number: 5 },
  {
    key: 'fractal.shift',
    name: 'fractal.shift（敷き詰め）',
    scene: 'tiling',
    tab: '見た目',
    label: '敷き詰めの色のずれ',
    expr: (L) => `\\frac{${L}}{10}`,
    value: (v) => v / 10,
    moves: [2, 5, 8],
    number: 0.25,
  },
  { key: 'paintRange.0', scene: 'paint', tab: '見た目', label: '色の範囲の最小', moves: [2, 3, 4], number: 5 },
  { key: 'paintRange.1', scene: 'paint', tab: '見た目', label: '色の範囲の最大', expr: (L) => `100${L}`, value: (v) => 100 * v, moves: [2, 3, 4], number: 500 },
  { key: 'grid.division.u', scene: 'param', tab: '格子線', label: 'u 方向の分割数', moves: [2, 3, 4], number: 12 },
  { key: 'grid.spacing.x', scene: 'surface', tab: '格子線', label: 'x 方向の格子線の間隔', moves: [2, 3, 4], number: 5 },
  { key: 'grid.width', scene: 'surface', tab: '格子線', label: '格子線の太さ', moves: [2, 3, 4], number: 5 },
  // ---- PF3: C の 21 種類（もと type=number の欄。全部 ⚙ の見た目のタブ）。c: true（--part c でそれだけ） ----
  ...[
    { key: 'nestStage', scene: 'nest', label: '段 m（0 以上の整数）', moves: [2, 3, 4], number: 5 },
    { key: 'conformal.lines', scene: 'conformal', label: '写像の格子の、範囲を何等分するか', moves: [2, 3, 4], number: 12 },
    { key: 'fractal.radius', scene: 'escape', label: '脱出半径 R', expr: (L) => `2${L}`, value: (v) => 2 * v, moves: [2, 3, 4], number: 10 },
    { key: 'ifsPoints', scene: 'ifs', label: 'IFS のカオス・ゲームの点の数', expr: (L) => `1000${L}`, value: (v) => 1000 * v, moves: [2, 3, 4], number: 5000 },
    { key: 'setTerms', scene: 'setTerms', label: '点の列の項の数', expr: (L) => `100${L}`, value: (v) => 100 * v, moves: [2, 3, 4], number: 500 },
    { key: 'riemannSheets', scene: 'sheets4', label: 'リーマン面の枚数', moves: [2, 3, 4], number: 5 },
    { key: 'basin.time', scene: 'basin', label: '吸引域の、解を流す時間', expr: (L) => `10${L}`, value: (v) => 10 * v, moves: [2, 3, 4], number: 25 },
    { key: 'ftle.time', scene: 'ftle', label: 'FTLE の、点を流す時間', expr: (L) => `10${L}`, value: (v) => 10 * v, moves: [2, 3, 4], number: 12 },
    { key: 'fractal.box.0', scene: 'motion', label: '始めの点の範囲の x₀', moves: [2, 3, 4], number: -3 },
    { key: 'fractal.box.3', scene: 'motion', label: '始めの点の範囲の y₁', moves: [2, 3, 4], number: 3 },
    { key: 'fractal.grid.0', scene: 'motion', label: '始めの点の横の数', expr: (L) => `10${L}`, value: (v) => 10 * v, moves: [2, 3, 4], number: 32 },
    { key: 'de.period', scene: 'menger', label: '歩数の周期（何歩で配色を 1 周するか）', expr: (L) => `10${L}`, value: (v) => 10 * v, moves: [2, 3, 4], number: 64 },
    { key: 'de.bands', scene: 'menger', label: '罠の帯の数（距離 1 あたり）', moves: [2, 3, 5], number: 3 },
    { key: 'de.shift', scene: 'menger', label: '色のずれ（0〜1）', expr: (L) => `\\frac{${L}}{10}`, value: (v) => v / 10, moves: [2, 5, 8], number: 0.25 },
    { key: 'de.steps', scene: 'menger', label: '段の数（0 でなめらか）', moves: [2, 3, 4], number: 6 },
    { key: 'paint.period', scene: 'newton', label: '色の周期（何回で配色を 1 周するか）', moves: [2, 3, 4], number: 20 },
    { key: 'paint.steps', scene: 'escape', label: '段の数（0 でなめらか）', moves: [2, 3, 4], number: 6 },
    { key: 'paint.rgb.0', scene: 'rgb', label: 'R の周期の倍率', moves: [2, 3, 4], number: 1.5 },
    { key: 'paint.trap.0', scene: 'trap', label: '罠の点 d の Re', expr: (L) => `\\frac{${L}}{10}`, value: (v) => v / 10, moves: [2, 3, 4], number: 0.5 },
    { key: 'paint.bands', scene: 'trap', label: '罠の帯の数（距離 1 あたり）', moves: [2, 3, 5], number: 3 },
    { key: 'paint.stripe', scene: 'stripe', label: '縞の密度 s', moves: [2, 3, 4], number: 7 },
    {
      key: 'palette.stop.1',
      scene: 'palette',
      label: '止まり 2 の位置（0〜1）',
      expr: (L) => `\\frac{${L}}{20}`,
      value: (v) => v / 20,
      moves: [2, 3, 4],
      number: 0.25,
      open: openPaletteEditor,
    },
  ].map((f) => ({ ...f, tab: '見た目', c: true })),
]

/**
 * PF3 の C の欄のほかの確かめ: 脱出半径 2a で a を 1 → 2 にすると行を描き直す（頼みの数）・配色の止まりを式で動かして並びが変わると式が付いていく
 * （消した・別の配色を選んだら外れる）・0 より大きい値だけの欄は 0 以下を入れずに理由・段 m の ▶ は式を書くと止まり、チェックを外すと式が外れる
 */
async function checkCExtras(c) {
  const { page, mode, summary, open, openScene, reveal, write, press, stats, rowState, valueOf, waitFor, slide, near, shot } = c
  const addA = async () => {
    // 行の描き直し（段 m の ▶ を止めた直後など）で配置が動いた直後の押しは、タップの守り（ML3）が捨てることがあるので、行が出るまで押し直す
    const has = async () => (await stats()).items.some((x) => x.latex === 'a=1')
    for (let k = 0; k < 5 && !(await has()); k++) {
      await page.waitForTimeout(600)
      await press(page.locator('.field-line.error button', { hasText: 'a のスライダーを追加' }))
      await page.waitForTimeout(400)
    }
    await waitFor('a = 1 の行', has)
  }
  const fieldOf = (key) => ITEM_FIELDS.find((f) => f.key === key)

  // 脱出半径に 2a: a を 1 → 2 にすると R = 2 → 4 で、その行の頼みが増える（schedule）
  const esc = SCENES.escape.items.at(-1).latex
  await openScene('escape')
  await reveal(fieldOf('fractal.radius'), esc)
  await write(fieldOf('fractal.radius'), '2a')
  await addA()
  await waitFor('R = 2', async () => near(await valueOf(esc, 'fractal.radius'), 2))
  const id = (await rowState(esc)).id
  await page.waitForTimeout(1500)
  const req0 = (await page.evaluate(() => window.__view2d().requests))[id] ?? 0
  await slide('a', 2)
  await waitFor('R = 4 と頼み', async () => near(await valueOf(esc, 'fractal.radius'), 4) && ((await page.evaluate(() => window.__view2d().requests))[id] ?? 0) > req0)
  const req1 = (await page.evaluate(() => window.__view2d().requests))[id]
  summary.push(`${mode}: 脱出半径 2a で a = 1 → 2、R = 2 → 4、その行の頼み ${req0} → ${req1} 回`)

  // 配色の止まり: 0・0.3・0.6・1 の 2 番目を a/10 にし、a = 8 で 0.6 を追い越すと式は 3 番目の止まりに付いていく
  const pal = SCENES.palette.items.at(-1).latex
  const stop = fieldOf('palette.stop.1')
  await openScene('palette')
  await reveal(stop, pal)
  await write(stop, '\\frac{a}{10}')
  await addA()
  await waitFor('止まり 2 = 0.1', async () => near(await valueOf(pal, 'palette.stop.1'), 0.1))
  await slide('a', 8)
  await waitFor('a = 8 で止まり 3 に付け替え', async () => {
    const r = await rowState(pal)
    return r.exprs['palette.stop.2'] === '\\frac{a}{10}' && !('palette.stop.1' in r.exprs) && near(await valueOf(pal, 'palette.stop.2'), 0.8) && near(await valueOf(pal, 'palette.stop.1'), 0.6)
  })
  // 付け替えた後も a に付いていく（a = 7 → 0.7）。欄の文字は 3 番目の止まりの欄に移る
  await slide('a', 7)
  await waitFor('a = 7 で 0.7', async () => near(await valueOf(pal, 'palette.stop.2'), 0.7))
  assert.equal(await page.locator('math-field[aria-label="止まり 3 の位置（0〜1）"]').evaluate((mf) => mf.value), '\\frac{a}{10}', `${mode}: 付け替えた止まりの欄に式`)
  await shot('c-palette-moved')
  await slide('a', 1)
  await waitFor('a = 1 で止まり 2 に戻る', async () => (await rowState(pal)).exprs['palette.stop.1'] === '\\frac{a}{10}' && near(await valueOf(pal, 'palette.stop.1'), 0.1))
  // 1 番目の止まり（0）を消すと、式は 1 番目に付いていく
  await press(page.locator('.row-settings button[aria-label="止まり 1 を消す"]'))
  await waitFor('消すと止まり 1 に', async () => {
    const r = await rowState(pal)
    return r.exprs['palette.stop.0'] === '\\frac{a}{10}' && Object.keys(r.exprs).length === 1 && near(await valueOf(pal, 'palette.stop.0'), 0.1)
  })
  // 別の配色を選ぶと外れる
  await press(page.locator('.row-settings .strip .swatch').first())
  await waitFor('配色を選ぶと外れる', async () => Object.keys((await rowState(pal)).exprs).length === 0)
  summary.push(`${mode}: 配色の止まり a/10 で a = 8 は 0.6 を追い越して 3 番目の止まりに式が付いていき、a = 1 で 2 番目に戻る。止まりを消すと付いていき、別の配色を選ぶと外れる`)

  // 0 より大きい値だけの欄: 吸引域の時間 10a で a = −1 にすると前の値（10）のまま理由
  const basin = SCENES.basin.items[0].latex
  const bt = fieldOf('basin.time')
  await openScene('basin')
  await reveal(bt, basin)
  await write(bt, '10a')
  await addA()
  await waitFor('T = 10', async () => near(await valueOf(basin, 'basin.time'), 10))
  await slide('a', -1)
  const note = await waitFor('a = −1 の理由', async () => (await rowState(basin)).state['basin.time']?.note?.includes('0 より大きい値') && (await rowState(basin)).state['basin.time'].note)
  assert.ok(near(await valueOf(basin, 'basin.time'), 10), `${mode}: 0 以下は前の値のまま`)
  summary.push(`${mode}: 吸引域の時間 10a で a = −1 は T = 10 のまま「${note}」`)

  // 段 m: ▶ の途中で式を書くと止まり、▶ と range は使えない。チェックを外すと式も外れる
  const nest = SCENES.nest.items[0].latex
  const ns = fieldOf('nestStage')
  await openScene('nest')
  await reveal(ns, nest)
  await press(page.locator('.nest-stage button.sweep-play'))
  await page.waitForTimeout(700)
  assert.equal(await page.locator('.nest-stage button.sweep-play').getAttribute('aria-label'), '止める', `${mode}: 段 m の ▶`)
  await write(ns, 'a')
  await waitFor('段 m の誤り', async () => (await rowState(nest)).state.nestStage?.error !== undefined)
  await addA()
  await waitFor('段 m = 1', async () => near(await valueOf(nest, 'nestStage'), 1))
  await page.waitForTimeout(1200)
  assert.ok(near(await valueOf(nest, 'nestStage'), 1), `${mode}: 式を書いたら ▶ が止まる`)
  assert.ok(await page.locator('.nest-stage button.sweep-play').isDisabled(), `${mode}: 式の間は ▶ を使えない`)
  assert.ok(await page.locator('.nest-stage input[type=range]').isDisabled(), `${mode}: 式の間は range を使えない`)
  await press(page.locator('.nest-stage input[type=checkbox]'))
  await waitFor('チェックを外すと式が外れる', async () => !('nestStage' in (await rowState(nest)).exprs) && (await valueOf(nest, 'nestStage')) === undefined)
  summary.push(`${mode}: 段 m の ▶ は式を書くと止まり、式の間は ▶ と range を使えない。チェックを外すと式も外れて極限に戻る`)

  // 時間: 脱出時間の行（罠で塗る）の C の欄 10 個を a で決めて ▶（行の欄の計算と値を入れるまで。止まりは a で追い越し合い、鍵の付け替えも通る）
  await openScene('palette')
  await page.evaluate(() => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = 'a=3'
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  })
  await page.waitForTimeout(400)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await waitFor('a = 3 の行', async () => (await stats()).items.some((x) => x.latex === 'a=3'))
  await page.waitForTimeout(900) // 自動保存（0.5 秒）
  const s = await page.evaluate(() => {
    const id = localStorage.getItem('graphploter:current')
    const g = JSON.parse(localStorage.getItem(`graphploter:graph:${id}`))
    return g.state ?? g
  })
  const row = s.items.find((x) => x.latex === pal)
  row.fractal = { ...row.fractal, outer: 'trap' }
  row.fieldExprs = {
    'fractal.radius': '2a+2',
    'paint.steps': 'a+3',
    'paint.trap.0': '\\frac{a}{10}',
    'paint.trap.1': '-\\frac{a}{10}',
    'paint.bands': 'a+5',
    'paint.stripe': '3a',
    'palette.stop.1': '\\frac{a+10}{40}',
    'palette.stop.2': '\\frac{25-a}{40}',
    'paint.rgb.0': 'a+11',
    'fractal.box.0': 'a',
  }
  await page.evaluate((st) => sessionStorage.setItem('pf2-state', JSON.stringify(st)), s)
  await open()
  await waitFor('C の 10 個の欄', async () => Object.keys((await rowState(pal))?.state ?? {}).length === 10)
  for (let k = 0; k < 5 && !(await page.locator('button.play[aria-label="a を止める"]').count()); k++) {
    await press(page.locator('button.play[aria-label="a を自動で動かす"]'))
    await page.waitForTimeout(500)
  }
  await page.waitForTimeout(4000)
  await press(page.locator('button.play[aria-label="a を止める"]'))
  const ms = (await stats()).ms.filter(([n]) => n === 10)
  const median = (xs) => [...xs].sort((p, q) => p - q)[Math.floor(xs.length / 2)]
  assert.ok(ms.length >= 10, `${mode}: ▶ で C の欄が動かない（${ms.length} 回）`)
  const after = await rowState(pal)
  assert.equal(Object.keys(after.exprs).length, 10, `${mode}: ▶ の後も式は 10 個 ${JSON.stringify(after.exprs)}`)
  summary.push(
    `${mode}: C の 10 個の欄を ▶ で ${ms.length} 回。1 回の中央値: 計算 ${median(ms.map((r) => r[1])).toFixed(3)} ms・値を入れるまで ${median(ms.map((r) => r[2])).toFixed(3)} ms`,
  )
}

async function checkItemFields(browser, mode, summary) {
  const phone = mode === 'phone'
  const page = await browser.newPage(
    phone ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true } : { viewport: { width: 1400, height: 860 } },
  )
  const errors = []
  page.on('pageerror', (e) => errors.push(`pageerror: ${e}`))
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text().slice(0, 300))
  })
  // 場面を開く印（sessionStorage の pf2-state）があれば、保存を全部消して前の版の自動保存に入れる
  await page.addInitScript(() => {
    const s = sessionStorage.getItem('pf2-state')
    if (s) {
      sessionStorage.removeItem('pf2-state')
      localStorage.clear()
      localStorage.setItem('graphploter:state', s)
    }
  })
  const press = async (locator) => {
    await locator.first().scrollIntoViewIfNeeded()
    await page.waitForTimeout(phone ? 500 : 100)
    if (phone) {
      const b = await locator.first().boundingBox()
      await page.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2)
    } else await locator.first().click()
    await page.waitForTimeout(300)
  }
  const open = async () => {
    await page.goto(withStats)
    await page.locator('main.viewer canvas').waitFor()
    await page.waitForFunction(() => !!window.__viewer && !!window.__view2d && !!window.__itemField)
    await page.waitForTimeout(800)
  }
  const stats = () => page.evaluate(() => window.__view2d().fields)
  /** 式 latex の行の番号（積分の図の行も数える。__itemField の番号） */
  const rowOf = async (latex) => (await stats()).items.findIndex((x) => x.latex === latex)
  const valueOf = async (latex, key) => page.evaluate(([k, kk]) => window.__itemField(k, kk), [await rowOf(latex), key])
  const rowState = async (latex) => (await stats()).items.find((x) => x.latex === latex)
  const waitFor = async (what, fn, ms = 20000) => {
    const t0 = Date.now()
    for (;;) {
      const r = await fn()
      if (r) return r
      if (Date.now() - t0 > ms) throw new Error(`${mode}: ${what} にならない: ${JSON.stringify(await stats().catch(() => null))}`)
      await page.waitForTimeout(100)
    }
  }
  const slide = async (name, v) => {
    await page.evaluate(
      ([n, x]) => {
        const r = document.querySelector(`input[type="range"][aria-label="${n} の値"]`)
        r.value = String(x)
        r.dispatchEvent(new Event('input', { bubbles: true }))
        r.dispatchEvent(new Event('change', { bubbles: true }))
      },
      [name, v],
    )
  }
  /** 欄の行（li）の中の欄（⚙ を開いていれば ⚙ の中） */
  const field = (f) => page.locator(`math-field[aria-label="${f.label}"]`)
  const write = async (f, latex) => {
    await field(f).first().evaluate((mf, l) => {
      mf.focus()
      mf.value = l
      mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
    }, latex)
    await page.waitForTimeout(200)
    await field(f).first().evaluate((mf) => mf.blur())
    await page.waitForTimeout(400)
  }
  const fieldText = (f) => field(f).first().evaluate((mf) => mf.value)
  const invalid = (f) => field(f).first().evaluate((mf) => !!mf.closest('.num')?.classList.contains('invalid'))
  /** (6) の位置: 欄と同じまとまりの操作（⚙ のタブ・閉じるボタン・タブの中の欄と range、行の中の欄なら行の中の欄と range と ▶）。スマホはシートの上端も */
  const positions = (f) =>
    page.evaluate((f) => {
      const r = (el) => [Math.round(el.getBoundingClientRect().left * 10) / 10, Math.round(el.getBoundingClientRect().top * 10) / 10]
      const els = f.tab
        ? [...document.querySelector('.row-settings').querySelectorAll('.settings-back, [role=tab], .settings-content math-field, .settings-content input[type=range]')]
        : [...document.querySelector(`math-field[aria-label="${f.label}"]`).closest('li').querySelectorAll(':is(.integral-sweep, .own-slice, .riemann) :is(math-field, input, button)')].filter((e) => !e.closest('.field-line'))
      return { els: els.map(r), what: els.map((e) => e.getAttribute('aria-label') ?? e.textContent.slice(0, 8)), sheet: r(document.querySelector('aside.panel')) }
    }, { tab: f.tab ?? null, label: f.label })
  const samePos = (what, a, b) => {
    const fa = [...a.els.flat(), ...a.sheet]
    const fb = [...b.els.flat(), ...b.sheet]
    assert.equal(fa.length, fb.length, `${what}: 数が違う ${JSON.stringify(a.what)} → ${JSON.stringify(b.what)}`)
    fa.forEach((v, i) => assert.ok(Math.abs(v - fb[i]) <= 0.5, `${what}: 位置が動いた（${i}）${JSON.stringify(a)} → ${JSON.stringify(b)}`))
  }
  const settle = async (f) => {
    let last = ''
    for (let same = 0, i = 0; same < 4 && i < 60; i++) {
      await page.waitForTimeout(80)
      const now = JSON.stringify(await positions(f))
      same = now === last ? same + 1 : 0
      last = now
    }
    await page.waitForTimeout(phone ? 500 : 100)
  }
  const shot = async (name) => {
    if (shots) await page.screenshot({ path: join(shots, `${mode}-pf2-${name}.png`) })
  }

  // 場面の土台: 何も無いページの自動保存（今の版の保存の形）
  await page.evaluate(() => sessionStorage.clear()).catch(() => {})
  await page.goto(withStats)
  await page.evaluate(() => localStorage.clear())
  await open()
  await page.evaluate(() => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = 'y=x'
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  })
  await page.waitForTimeout(400)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  const base = await waitFor('土台の自動保存', () =>
    page.evaluate(() => {
      const id = localStorage.getItem('graphploter:current')
      const raw = id && localStorage.getItem(`graphploter:graph:${id}`)
      if (!raw) return null
      const g = JSON.parse(raw)
      const s = g.state ?? g
      return s.items?.length ? s : null
    }),
  )
  const sceneState = (name) => {
    const sc = SCENES[name]
    const s = structuredClone(base)
    s.items = sc.items.map((it) => ({ ...structuredClone(base.items[0]), ...it }))
    s.flat = sc.flat ?? false
    s.integralsShown = sc.integralsShown
    delete s.fieldExprs
    if (sc.dims) {
      s.space = { ...s.space, dims: sc.dims, axes: [0, 1, 2], slice: Array(sc.dims).fill(0), ranges: Array(sc.dims).fill(null) }
      delete s.space.rotation
      delete s.space.center
    }
    return s
  }
  const openScene = async (name) => {
    await page.evaluate((s) => sessionStorage.setItem('pf2-state', JSON.stringify(s)), sceneState(name))
    await open()
  }
  /** 欄を出す: ⚙ のタブを開く（行の中の欄は、行が出るのを待つだけ） */
  const reveal = async (f, latex) => {
    if (f.tab) {
      const id = (await rowState(latex)).id
      // 開き直した直後は行の計算で配置が動き、その直後の押しはタップの守り（ML3）が捨てることがあるので、開くまで押し直す
      for (let k = 0; k < 5 && !(await page.locator('.row-settings').count()); k++) {
        await press(page.locator(`li[data-item-id="${id}"] button[aria-label="式の設定"]`))
        await page.locator('.row-settings').waitFor({ timeout: 2000 }).catch(() => {})
      }
      await page.locator('.row-settings').waitFor({ timeout: 1000 })
      await press(page.locator('.row-settings [role=tab]', { hasText: f.tab }))
    }
    if (f.open) await f.open(page, press)
    await field(f).first().waitFor({ timeout: 30000 })
  }

  const near = (x, y) => typeof x === 'number' && Math.abs(x - y) <= 1e-9 * Math.max(1, Math.abs(y))
  const fromIndex = from ? ITEM_FIELDS.findIndex((f) => (f.name ?? f.key) === from) : 0
  // --part b は B の欄だけ、--part c は C の欄（PF3）だけ
  for (const f of ITEM_FIELDS.slice(Math.max(0, fromIndex)).filter((f) => !extrasOnly && (!onlyField || (f.name ?? f.key) === onlyField) && (part === 'c' ? f.c : part === 'b' ? !f.c : true))) {
    const L = 'a'
    const expr = (f.expr ?? ((l) => l))(L)
    const val = f.value ?? ((v) => v)
    const tag = `${mode} ${f.name ?? f.key}`
    const latex = SCENES[f.scene].items.at(-1).latex
    await openScene(f.scene)
    await reveal(f, latex)
    const before = await valueOf(latex, f.key)
    // (1) 文字を書く → 赤い枠とボタン、値は前のまま
    await write(f, expr)
    await waitFor(`${tag} (1) 誤り`, async () => {
      const r = await rowState(latex)
      return r?.exprs[f.key] === expr && r.state[f.key] && 'error' in r.state[f.key] ? r : null
    })
    assert.deepEqual(await valueOf(latex, f.key), before, `${tag} (1): 値は前のまま`)
    assert.ok(await invalid(f), `${tag} (1): 赤い枠`)
    assert.equal(await fieldText(f), expr, `${tag} (1): 欄は式のまま`)
    const button = page.locator('.field-line.error button', { hasText: `${L} のスライダーを追加` })
    assert.equal(await button.count(), 1, `${tag} (1): ボタン`)
    if (f === ITEM_FIELDS[4]) await shot('1-error')
    if (f.key === 'palette.stop.1' || f.key === 'fractal.box.0') await shot(`c-${f.key}-1-error`)
    // (6) ボタンを押す前後で位置が同じ（押せる所まで送ってから測る）
    await button.scrollIntoViewIfNeeded()
    await settle(f)
    const p0 = await positions(f)
    // (2) ボタン → a = 1 の行（⚙ の欄は一覧の一番上、行の中の欄は行のすぐ上）、欄の値が a = 1 の値
    await press(button)
    await waitFor(`${tag} (2) 値`, async () => near(await valueOf(latex, f.key), val(1)) && (await rowState(latex)).state[f.key]?.value !== undefined)
    const rowsNow = (await stats()).items.map((x) => x.latex)
    assert.ok(f.tab ? rowsNow[0] === `${L}=1` : rowsNow[rowsNow.indexOf(latex) - 1] === `${L}=1`, `${tag} (2): a = 1 の行の場所 ${JSON.stringify(rowsNow)}`)
    assert.ok(!(await invalid(f)), `${tag} (2): 赤い枠が消える`)
    await settle(f)
    const p1 = await positions(f)
    if (f.tab || phone) samePos(`${tag} (6)`, p0, p1)
    else {
      // PC の行の中の欄: 一覧が送れないほど短いと、上に足した行の分だけ行が下がる（行のエラーのボタンと同じ）。行の中の並びは同じ
      const dy = p1.els[0][1] - p0.els[0][1]
      samePos(`${tag} (6) 行の中`, { ...p0, els: p0.els.map(([x, y]) => [x, y + dy]) }, p1)
    }
    const line = await page.locator('.field-line:not(.error)').first().textContent()
    assert.match(line, new RegExp(`（${L} で動きます）`), `${tag} (2): 欄の下の 1 行`)
    if (f.tab) assert.match(line, new RegExp(`${L} のスライダーは式の一覧にあります`), `${tag} (2): D10 の文`)
    if (f === ITEM_FIELDS[4]) await shot('2-value')
    if (f.key === 'palette.stop.1' || f.key === 'fractal.box.0') await shot(`c-${f.key}-2-value`)
    // (3) スライダーを 3 回動かす → 付いていく
    for (const v of f.moves) {
      await slide(L, v)
      await waitFor(`${tag} (3) ${L} = ${v}`, async () => near(await valueOf(latex, f.key), val(v)))
      assert.equal(await fieldText(f), expr, `${tag} (3): 欄の文字は式のまま`)
    }
    const last = val(f.moves.at(-1))
    /** (5) 数を書く → 外れる（a を動かしても付いていかない） */
    const unbind = async () => {
      await write(f, String(f.number))
      await waitFor(`${tag} (5) 外れる`, async () => {
        const r = await rowState(latex)
        return !(f.key in r.exprs) && near(await valueOf(latex, f.key), f.number)
      })
      await slide(L, 1)
      await page.waitForTimeout(300)
      assert.ok(near(await valueOf(latex, f.key), f.number), `${tag} (5): 外れたら付いていかない`)
    }
    if (f.saved === false) {
      // 式を保存しない欄（x₀）: 外すのを先に確かめ、もう一度書いてから開き直すと式は無い（値も保存しないので既定の x₀）
      await unbind()
      await write(f, expr)
      await waitFor(`${tag} 書き直し`, async () => near(await valueOf(latex, f.key), val(1)))
      await page.waitForTimeout(900) // 自動保存（0.5 秒）
      await open()
      await waitFor(`${tag} (4) 開き直し`, async () => (await rowState(latex)) !== undefined)
      assert.equal((await rowState(latex)).exprs[f.key], undefined, `${tag} (4): x₀ の式は保存しない`)
      summary.push(`${tag}: (1)〜(3)・(5)・(6) 通った（(4) は式を保存しない欄。開き直すと式は無い）`)
      continue
    }
    // (4) 保存して開き直す → 式が残り、値も同じ
    await page.waitForTimeout(900) // 自動保存（0.5 秒）
    await open()
    await waitFor(`${tag} (4) 開き直し`, async () => {
      const r = await rowState(latex)
      return r?.exprs[f.key] === expr && near(r.state[f.key]?.value, last) && near(await valueOf(latex, f.key), last)
    })
    await reveal(f, latex)
    assert.equal(await fieldText(f), expr, `${tag} (4): 欄は式`)
    await unbind()
    summary.push(`${tag}: (1)〜(6) 通った`)
  }

  if (part !== 'b') await checkCExtras({ page, mode, phone, summary, open, openScene, reveal, write, press, stats, rowState, valueOf, waitFor, slide, near, shot })
  if (part === 'c') {
    assert.deepEqual(errors, [], `${mode}: console の誤り（PF3）`)
    summary.push(`${mode}: PF3 の console の誤り 0`)
    await page.close()
    return
  }

  // 面の濃さ 10a: a を 3 → 8 にすると、viewer の材質の不透明度が 0.3 → 0.8
  const surface = SCENES.surface.items[0].latex
  // 面の不透明度は、面の材質のシェーダーの uFillOpacity（Viewer.setStyle。1 未満なら半透明の材質にする）
  const opacityOf = (id) =>
    page.evaluate((id) => {
      const p = window.__viewer.plots.get(id)
      const m = p?.group?.children?.[0]?.material
      return [p?.grid?.uFillOpacity?.value, m?.transparent]
    }, id)
  await openScene('surface')
  await reveal(ITEM_FIELDS[4], surface)
  await press(page.locator('.row-settings .settings-back'))
  await page.evaluate(() => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = 'a=3'
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  })
  await page.waitForTimeout(400)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await waitFor('a = 3 の行', async () => (await stats()).items.some((x) => x.latex === 'a=3'))
  await reveal(ITEM_FIELDS[4], surface)
  await write(ITEM_FIELDS[4], '10a')
  const sid = (await rowState(surface)).id
  await waitFor('10a で 30 %', async () => near(await valueOf(surface, 'opacity'), 30) && near((await opacityOf(sid))[0], 0.3))
  const op3 = await opacityOf(sid)
  await slide('a', 8)
  await waitFor('a = 8 で 80 %', async () => near((await opacityOf(sid))[0], 0.8))
  const op8 = await opacityOf(sid)
  summary.push(`${mode}: 面の濃さ 10a で a = 3 → 8、面の不透明度 uFillOpacity ${op3[0]} → ${op8[0]}（半透明の材質 ${op3[1]}・${op8[1]}）`)
  await shot('3-opacity')

  // 行を消して作り直しても、ほかの行の式が残る（y = x の線の太さを a で決め、面の行を消して元に戻す）
  await press(page.locator('.row-settings .settings-back'))
  const del = async (l) => {
    const id = (await rowState(l)).id
    await page.evaluate((id) => {
      const li = document.querySelector(`li[data-item-id="${id}"]`)
      li.querySelector('button[aria-label="削除"]').click()
    }, id)
  }
  // 面の行の式を残したまま、新しい行を足して消す
  await page.evaluate(() => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = 'y=2x'
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  })
  await page.waitForTimeout(400)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await waitFor('y = 2x の行', async () => (await stats()).items.some((x) => x.latex === 'y=2x'))
  await del('y=2x')
  await waitFor('y = 2x を消した', async () => !(await stats()).items.some((x) => x.latex === 'y=2x'))
  await slide('a', 5)
  await waitFor('ほかの行の式が残る', async () => (await rowState(surface)).exprs.opacity === '10a' && near(await valueOf(surface, 'opacity'), 50))
  summary.push(`${mode}: 行を足して消しても、ほかの行の式（面の濃さ 10a）が残り a に付いていく`)

  // そろえ（D5）: リーマン和の n に 100a を書き、a を 3 → 5 にすると n は 400 にそろえ、欄の下の 1 行に理由
  const riemann = SCENES.riemann.items[0].latex
  const nField = ITEM_FIELDS.find((f) => f.key === 'riemann.n')
  await openScene('riemann')
  await reveal(nField, riemann)
  await write(nField, '100a')
  await press(page.locator('.field-line.error button', { hasText: 'a のスライダーを追加' }))
  await waitFor('n = 100', async () => near(await valueOf(riemann, 'riemann.n'), 100))
  await slide('a', 3)
  await waitFor('n = 300', async () => near(await valueOf(riemann, 'riemann.n'), 300))
  await slide('a', 5)
  await waitFor('n = 400 と理由', async () => near(await valueOf(riemann, 'riemann.n'), 400) && (await rowState(riemann)).state['riemann.n']?.note === '1〜400 にそろえました')
  const clampLine = await page.locator('.field-line:not(.error)').first().textContent()
  assert.match(clampLine, /分割数 n = 400（a で動きます）。1〜400 にそろえました/, `${mode}: そろえた理由の 1 行`)
  summary.push(`${mode}: リーマン和の n = 100a で a = 5 → 400 にそろえ、1 行「${clampLine.trim()}」`)
  await shot('4-clamp')

  // 時間: 1 つの行の 10 個の欄を a で決めて ▶（行の欄の計算と値を入れるまで）
  await openScene('surface')
  const keys10 = ['opacity', 'grid.width', 'grid.spacing.x', 'grid.spacing.y', 'grid.spacing.z', 'lineWidth', 'fractal.period', 'fractal.shift', 'fractal.fade', 'paintRange.0']
  await page.evaluate(() => {
    const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
    mf.value = 'a=3'
    mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
  })
  await page.waitForTimeout(400)
  await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
  await waitFor('a = 3 の行', async () => (await stats()).items.some((x) => x.latex === 'a=3'))
  // 画面に出ない欄も、保存の形で入れて開き直す（欄が画面に無くても付いていく。2.1 の 4）
  await page.waitForTimeout(900)
  const saved = await page.evaluate(() => {
    const id = localStorage.getItem('graphploter:current')
    const g = JSON.parse(localStorage.getItem(`graphploter:graph:${id}`))
    return g.state ?? g
  })
  const target = saved.items.find((x) => x.latex === surface)
  target.fieldExprs = Object.fromEntries(keys10.map((k, i) => [k, i % 2 ? `a+${i}` : `${i + 1}a`]))
  target.fieldExprs['fractal.shift'] = '\\frac{a}{10}'
  await page.evaluate((s) => sessionStorage.setItem('pf2-state', JSON.stringify(s)), saved)
  await open()
  await waitFor('10 個の欄', async () => Object.keys((await rowState(surface))?.state ?? {}).length === 10)
  // 開いた直後は配置が動いて、押しをタップの守りが捨てることがあるので、止めるボタンに替わるまで押し直す
  for (let k = 0; k < 5 && !(await page.locator('button.play[aria-label="a を止める"]').count()); k++) {
    await press(page.locator('button.play[aria-label="a を自動で動かす"]'))
    await page.waitForTimeout(500)
  }
  await page.waitForTimeout(4000)
  await press(page.locator('button.play[aria-label="a を止める"]'))
  const ms = (await stats()).ms.filter(([n]) => n === 10)
  const median = (xs) => [...xs].sort((p, q) => p - q)[Math.floor(xs.length / 2)]
  assert.ok(ms.length >= 10, `${mode}: ▶ で欄が動かない（${ms.length} 回）`)
  summary.push(
    `${mode}: 1 つの行の 10 個の欄を ▶ で ${ms.length} 回。1 回の中央値: 計算 ${median(ms.map((r) => r[1])).toFixed(3)} ms・値を入れるまで ${median(ms.map((r) => r[2])).toFixed(3)} ms`,
  )

  assert.deepEqual(errors, [], `${mode}: console の誤り（PF2）`)
  summary.push(`${mode}: PF2 の console の誤り 0`)
  await page.close()
}

// ---- PF4: サンプル「断面の位置を a で」（D11） ----
// 開くと 2D の切り口の位置の欄が a の式で、a が ▶ で動き、切り口の円の半径（曲線の頂点から測る）が値の行 √(4−a²) と 10⁻³ 以内で一緒に動く。
// ほかのサンプルを開くと、位置の式は外れる。保存して開き直すと式が残る

async function checkSample(browser, mode, summary) {
  const phone = mode === 'phone'
  const page = await browser.newPage(
    phone ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true } : { viewport: { width: 1400, height: 860 } },
  )
  const errors = []
  page.on('pageerror', (e) => errors.push(`pageerror: ${e}`))
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text().slice(0, 300))
  })
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('pf-cleared')) {
      localStorage.clear()
      sessionStorage.setItem('pf-cleared', '1')
    }
  })
  const open = async () => {
    await page.goto(withStats)
    await page.locator('main.viewer canvas').waitFor()
    await page.waitForFunction(() => !!window.__viewer && !!window.__view2d)
    await page.waitForTimeout(800)
  }
  const fields = () => page.evaluate(() => window.__view2d().fields)
  const flat = () => page.evaluate(() => window.__view2d().flat)
  const waitFor = async (what, fn, ms = 15000) => {
    const t0 = Date.now()
    for (;;) {
      const v = await fn()
      if (v) return v
      if (Date.now() - t0 > ms) throw new Error(`${mode}: ${what} にならない`)
      await page.waitForTimeout(100)
    }
  }
  const press = async (locator) => {
    await locator.first().scrollIntoViewIfNeeded()
    await page.waitForTimeout(phone ? 600 : 100)
    if (phone) {
      const b = await locator.first().boundingBox()
      await page.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2)
    } else await locator.first().click()
    await page.waitForTimeout(400)
  }
  const openSample = async (query) => {
    await page.fill('aside.panel input[placeholder*="検索"]', query)
    await page.waitForTimeout(500)
    await press(page.locator('aside.panel button.chip:visible', { hasText: query }))
  }
  /** 円（2 つ目の行の曲線）の頂点の原点からの距離の平均と最大のずれ（描いた線 LineSegments2 の instanceStart。曲線の無い間は null） */
  const radius = () =>
    page.evaluate(() => {
      const v = window.__view2d()
      const circle = v.ids.find((x) => x.latex === 'x^2+y^2+z^2=4')
      const p = circle && window.__viewer.plots.get(circle.id)
      const s = p?.line?.geometry?.attributes?.instanceStart
      if (!s || s.count < 8) return null
      let sum = 0
      let lo = Infinity
      let hi = -Infinity
      for (let i = 0; i < s.count; i++) {
        const r = Math.hypot(s.getX(i), s.getY(i))
        sum += r
        lo = Math.min(lo, r)
        hi = Math.max(hi, r)
      }
      return { mean: sum / s.count, spread: hi - lo, n: s.count }
    })
  /** 値の行 √(4−a²) の欄に出ている値（行の最後の数。割り切れない値は「≈ 1.9」、割り切れる値は「= 2」） */
  const valueText = () =>
    page.evaluate(() => {
      const li = [...document.querySelectorAll('aside li[data-item-id]')].find((l) => l.querySelector('math-field')?.value === '\\sqrt{4-a^2}')
      return li ? /(-?[\d.]+)\s*$/.exec(li.innerText.trim())?.[1] ?? null : null
    })
  const slide = (name, v) =>
    page.evaluate(
      ([n, x]) => {
        const r = document.querySelector(`input[type="range"][aria-label="${n} の値"]`)
        r.value = String(x)
        r.dispatchEvent(new Event('input', { bubbles: true }))
        r.dispatchEvent(new Event('change', { bubbles: true }))
      },
      [name, v],
    )

  await open()
  await openSample('断面の位置を a')
  const tag = `${mode} サンプル`
  await waitFor(`${tag}: 位置の式`, async () => (await fields()).exprs['flat.pos.2'] === 'a')
  assert.equal((await flat()).slice, true, `${tag}: 2D の切り口で開く`)
  assert.equal((await flat()).plane, 2, `${tag}: xy 平面`)
  // a の ▶ が始まっている（a の値が動き、切り口の位置が付いていく）
  const a0 = (await flat()).pos
  await waitFor(`${tag}: a の ▶`, async () => (await flat()).pos !== a0)
  assert.equal(await page.locator('button.play[aria-label="a を止める"]').count(), 1, `${tag}: a が ▶ で動いている`)
  const movedAt = (await flat()).changes
  await page.waitForTimeout(1500)
  assert.ok((await flat()).changes > movedAt + 5, `${tag}: ▶ の間、切り口の位置が付いていく`)
  // ▶ の間の 1 回の重さ: 位置の式 1 つの計算と値を入れるまで（中央値）・円（陰関数の曲線）の 1 回の計算（行の説明の ms）
  {
    const ms = (await fields()).ms.filter(([n]) => n === 1)
    const median = (xs) => [...xs].sort((p, q) => p - q)[Math.floor(xs.length / 2)]
    assert.ok(ms.length >= 10, `${tag}: ▶ で位置の式が動かない（${ms.length} 回）`)
    const circle = await page.evaluate(() => /(\d+) ms/.exec(window.__view2d().infos[1])?.[1])
    summary.push(`${tag}: ▶ の間の位置の式 ${ms.length} 回。1 回の中央値: 計算 ${median(ms.map((r) => r[1])).toFixed(3)} ms・値を入れるまで ${median(ms.map((r) => r[2])).toFixed(3)} ms（円の 1 回の計算 ${circle} ms）`)
  }
  if (shots) await page.screenshot({ path: join(shots, `${mode}-sample-playing.png`) })
  // 止めて、a をいくつかの値にして、円の半径と √(4−a²) の差を測る
  await press(page.locator('button.play[aria-label="a を止める"]'))
  assert.equal(await page.locator('button.play[aria-label="a を止める"]').count(), 0, `${tag}: a の ▶ が止まらない`)
  const rows = []
  for (const a of [-1.6, 0, 1.2, 1.9]) {
    await slide('a', a)
    const want = Math.sqrt(4 - a * a)
    const r = await waitFor(
      `${tag}: a = ${a} の円の半径 ${want.toFixed(4)}`,
      async () => {
        const f = await flat()
        const c = await radius()
        return c && Math.abs(f.pos - a) < 1e-9 && Math.abs(c.mean - want) <= 1e-3 && c.spread <= 2e-3 ? { c, f } : null
      },
      20000,
    )
    const shown = await waitFor(`${tag}: a = ${a} の値の行（今 ${await valueText()}・行 ${await page.evaluate(() => JSON.stringify([...document.querySelectorAll('aside li[data-item-id]')].map((l) => l.innerText.slice(-50))))}）`, async () => {
      const t = await valueText()
      return t !== null && Math.abs(Number(t) - want) <= 1e-3 ? t : null
    })
    rows.push(`a = ${a}: 円の半径 ${r.c.mean.toFixed(5)}（頂点 ${r.c.n} 個・ばらつき ${r.c.spread.toExponential(1)}）・√(4−a²) = ${want.toFixed(5)}・値の行 ≈ ${shown}`)
  }
  await slide('a', 1.2)
  await waitFor(`${tag}: 1.2 に戻す`, async () => Math.abs((await flat()).pos - 1.2) < 1e-9 && Math.abs(Number(await valueText()) - 1.6) <= 1e-3)
  if (shots) await page.screenshot({ path: join(shots, `${mode}-sample-a1.2.png`) })
  summary.push(`${tag}: ▶ で位置が付いていく。止めて測ると円の半径と √(4−a²) の差は 10⁻³ 以内（${rows.join(' / ')}）`)

  // 保存して開き直しても式が残り、a の値の位置になる
  await page.waitForTimeout(900)
  await open()
  const re = await waitFor(`${tag}: 開き直して式`, async () => ((await fields()).exprs['flat.pos.2'] === 'a' ? await flat() : null))
  assert.ok(Math.abs(re.pos - 1.2) < 1e-9, `${tag}: 開き直した位置 ${re.pos}`)
  summary.push(`${tag}: 保存して開き直すと位置の式 a が残り、位置は a = 1.2 のまま`)

  // 位置の式を決めていない別のサンプルを開くと式は外れる
  await openSample('球の中の密度')
  await waitFor(`${tag}: 式が外れる`, async () => !('flat.pos.2' in (await fields()).exprs))
  summary.push(`${tag}: 別の断面のサンプルを開くと位置の式は外れる`)
  assert.deepEqual(errors, [], `${tag}: console の誤り`)
  summary.push(`${tag}: console の誤り 0`)
  await page.close()
}

const browser = await chromium.launch({
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chrome' }),
  args: ['--enable-unsafe-swiftshader'],
})
const summary = []
try {
  for (const mode of ['pc', 'phone']) {
    if (only && only !== mode) continue
    if (part === 'b' || part === 'c' || part === 'sample') continue
    const phone = mode === 'phone'
    const page = await browser.newPage(
      phone ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true } : { viewport: { width: 1400, height: 860 } },
    )
    const errors = []
    page.on('pageerror', (e) => errors.push(`pageerror: ${e}`))
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 300))
    })
    // 最初の 1 回だけ保存を消す。strip-field-exprs が立っていたら、開く前に保存から式を消す（古い版の保存と同じ形）
    await page.addInitScript(() => {
      if (!sessionStorage.getItem('pf-cleared')) {
        localStorage.clear()
        sessionStorage.setItem('pf-cleared', '1')
      }
      if (sessionStorage.getItem('strip-field-exprs')) {
        sessionStorage.removeItem('strip-field-exprs')
        const id = localStorage.getItem('graphploter:current')
        const raw = id && localStorage.getItem(`graphploter:graph:${id}`)
        if (raw) {
          const g = JSON.parse(raw)
          const s = g.state ?? g
          delete s.fieldExprs
          localStorage.setItem(`graphploter:graph:${id}`, JSON.stringify(g))
        }
      }
    })
    const ctx = {
      page,
      /** 押す（PC はマウス、スマホは指。配置が動いた直後のタップは守り（ML3）が捨てるので、押す前に落ち着くのを待つ） */
      async press(locator) {
        await locator.first().scrollIntoViewIfNeeded()
        await page.waitForTimeout(phone ? 500 : 100)
        if (phone) {
          const b = await locator.first().boundingBox()
          await page.touchscreen.tap(b.x + b.width / 2, b.y + b.height / 2)
        } else await locator.first().click()
        await page.waitForTimeout(300)
      },
    }
    const stats = () => page.evaluate(() => window.__view2d().fields)
    const waitFor = async (what, fn, ms = 15000) => {
      const t0 = Date.now()
      for (;;) {
        const st = await stats()
        if (fn(st)) return st
        if (Date.now() - t0 > ms) throw new Error(`${mode}: ${what} にならない: ${JSON.stringify(st)}`)
        await page.waitForTimeout(100)
      }
    }
    const open = async () => {
      await page.goto(withStats)
      await page.locator('main.viewer canvas').waitFor()
      await page.waitForFunction(() => !!window.__viewer && !!window.__view2d)
      await page.waitForTimeout(800)
    }
    /** 式の行を足す（空の式の欄に書いて「式を追加」） */
    const addRow = async (latex) => {
      await page.evaluate((l) => {
        const mf = [...document.querySelectorAll('aside math-field')].reverse().find((f) => f.value === '')
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, latex)
      await page.waitForTimeout(150)
      await page.evaluate(() => [...document.querySelectorAll('button.add')].find((b) => b.textContent.includes('式を追加'))?.click())
      await page.waitForTimeout(300)
    }
    const field = (label) => page.locator(`.settings-card .ranges math-field[aria-label="${label}"]`)
    /** 欄に書く（入って、書いて、出る） */
    const write = async (label, latex) => {
      await field(label).evaluate((mf, l) => {
        mf.focus()
        mf.value = l
        mf.dispatchEvent(new InputEvent('input', { bubbles: true }))
      }, latex)
      await page.waitForTimeout(200)
      await field(label).evaluate((mf) => mf.blur())
      await page.waitForTimeout(400)
    }
    const fieldText = (label) => field(label).evaluate((mf) => mf.value)
    const invalid = (label) => field(label).evaluate((mf) => !!mf.closest('.num')?.classList.contains('invalid'))
    /** スライダーを動かす（つまみを動かしたのと同じ input） */
    const slide = async (name, v) => {
      await page.evaluate(
        ([n, x]) => {
          const r = document.querySelector(`input[type="range"][aria-label="${n} の値"]`)
          r.value = String(x)
          r.dispatchEvent(new Event('input', { bubbles: true }))
          r.dispatchEvent(new Event('change', { bubbles: true }))
        },
        [name, v],
      )
    }
    /** (6) の位置: 6 つの欄・リセットのボタン（スマホはシートとカードの上端も） */
    const positions = () =>
      page.evaluate(() => {
        const r = (el) => (el ? [Math.round(el.getBoundingClientRect().left * 10) / 10, Math.round(el.getBoundingClientRect().top * 10) / 10] : null)
        return {
          fields: [...document.querySelectorAll('.settings-card .ranges math-field')].map(r),
          reset: r(document.querySelector('.settings-card .range-reset')),
          card: r(document.querySelector('.settings-card')),
          sheet: r(document.querySelector('aside.panel')),
        }
      })
    const samePos = (what, a, b) => {
      const flat = (p) => [...p.fields.flat(), ...(p.reset ?? []), ...(p.card ?? []), ...(p.sheet ?? [])]
      const fa = flat(a)
      const fb = flat(b)
      assert.equal(fa.length, fb.length, `${what}: 数が違う`)
      fa.forEach((v, i) => assert.ok(Math.abs(v - fb[i]) <= 0.5, `${what}: 位置が動いた ${JSON.stringify(a)} → ${JSON.stringify(b)}`))
    }
    const shot = async (name) => {
      if (shots) await page.screenshot({ path: join(shots, `${mode}-${name}.png`) })
    }
    const settle = async () => {
      let last = ''
      for (let same = 0, i = 0; same < 4 && i < 60; i++) {
        await page.waitForTimeout(80)
        const now = JSON.stringify(await positions())
        same = now === last ? same + 1 : 0
        last = now
      }
      await page.waitForTimeout(phone ? 500 : 100)
    }

    await open()
    await addRow('z=x^2+y^2')
    await openRange(ctx)

    // 壊してはいけない: 数と 2π の欄は結ばない（-2π は −6.283185307）
    await write('x の最小値', '-2\\pi')
    let st = await waitFor('-2π', (s) => Math.abs(s.domain.xmin + 2 * Math.PI) < 1e-9)
    assert.deepEqual(st.exprs, {}, `${mode}: 2π は結ばない`)
    await write('x の最小値', '-3')
    st = await waitFor('-3', (s) => s.domain.xmin === -3)
    assert.deepEqual(st.exprs, {})
    await ctx.press(page.locator('.settings-card .range-reset'))
    await waitFor('リセット', (s) => s.domain.xmin === -10)

    for (const f of FIELDS) {
      const L = f.letter
      const tag = `${mode} ${f.key}`
      const before = f.read(await stats())
      // (1) 文字を書く → 赤い枠とボタン、値は前のまま
      await write(f.label, L)
      st = await waitFor(`${tag} (1) 誤り`, (s) => s.exprs[f.key] === L && s.state[f.key] && 'error' in s.state[f.key])
      assert.equal(f.read(st), before, `${tag} (1): 値は前のまま`)
      assert.ok(await invalid(f.label), `${tag} (1): 赤い枠`)
      assert.equal(await fieldText(f.label), L, `${tag} (1): 欄は式のまま`)
      const button = page.locator('.settings-card .field-line.error button', { hasText: `${L} のスライダーを追加` })
      assert.equal(await button.count(), 1, `${tag} (1): ボタン`)
      if (f === FIELDS[0]) await shot('1-error')
      // (6) ボタンを押す前後で位置が同じ（押せる所まで送ってから測る。送るのは押す前の利用者の操作）
      await button.scrollIntoViewIfNeeded()
      await settle()
      const p0 = await positions()
      // (2) ボタン → 一番上に L = 1、値 1
      await ctx.press(button)
      st = await waitFor(`${tag} (2) 値 1`, (s) => f.read(s) === 1 && s.state[f.key]?.value === 1)
      const top = await page.evaluate(() => document.querySelector('aside math-field')?.value)
      assert.equal(top, `${L}=1`, `${tag} (2): 一番上の行`)
      assert.ok(!(await invalid(f.label)), `${tag} (2): 赤い枠が消える`)
      await settle()
      samePos(`${tag} (6)`, p0, await positions())
      const line = await page.locator('.settings-card .field-line').first().textContent()
      assert.match(line, new RegExp(`= 1（${L} で動きます）`), `${tag} (2): 欄の下の 1 行`)
      if (f === FIELDS[0]) await shot('2-value')
      // (3) スライダーを 3 回動かす → 付いていく
      for (const v of f.moves) {
        await slide(L, v)
        st = await waitFor(`${tag} (3) ${L} = ${v}`, (s) => f.read(s) === v)
        assert.equal(await fieldText(f.label), L, `${tag} (3): 欄の文字は式のまま`)
      }
      // (4) 保存して開き直す → 式が残り、値も同じ
      await page.waitForTimeout(900) // 自動保存（0.5 秒）
      await open()
      st = await waitFor(`${tag} (4) 開き直し`, (s) => s.exprs[f.key] === L && s.state[f.key]?.value === f.moves.at(-1) && f.read(s) === f.moves.at(-1))
      await openRange(ctx)
      assert.equal(await fieldText(f.label), L, `${tag} (4): 欄は式`)
      // (5) 数を書く → 外れる
      await write(f.label, String(f.number))
      st = await waitFor(`${tag} (5) 外れる`, (s) => !(f.key in s.exprs) && f.read(s) === f.number)
      await slide(L, 1)
      await page.waitForTimeout(300)
      assert.equal(f.read(await stats()), f.number, `${tag} (5): 外れたら付いていかない`)
      // 次の欄のために既定の範囲へ
      await ctx.press(page.locator('.settings-card .range-reset'))
      await waitFor(`${tag} リセット`, (s) => s.domain.xmin === -10 && s.domain.xmax === 10 && s.domain.zmax === 6)
      summary.push(`${tag}: (1)〜(6) 通った`)
    }

    // 表示範囲が逆にならない: x の最小 = -a・最大 = a で a を 2 → −2
    await write('x の最小値', '-a')
    await write('x の最大値', 'a')
    await slide('a', 2)
    await waitFor('-a・a で a = 2', (s) => s.domain.xmin === -2 && s.domain.xmax === 2)
    let lastGood = [-2, 2]
    for (const v of [1, 0.5, 0, -1, -2]) {
      await slide('a', v)
      await page.waitForTimeout(250)
      st = await stats()
      assert.ok(st.domain.xmin < st.domain.xmax, `${mode}: a = ${v} で逆になった ${JSON.stringify(st.domain)}`)
      if (v > 0) {
        await waitFor(`a = ${v}`, (s) => s.domain.xmin === -v && s.domain.xmax === v && s.note === '')
        lastGood = [-v, v]
      } else {
        st = await waitFor(`a = ${v} の理由`, (s) => s.note.includes('最小値が最大値以上'))
        assert.deepEqual([st.domain.xmin, st.domain.xmax], lastGood, `${mode}: a = ${v} は前の組のまま`)
      }
    }
    await shot('3-inverted')
    await slide('a', 3)
    await waitFor('a = 3 で戻る', (s) => s.domain.xmin === -3 && s.domain.xmax === 3 && s.note === '')
    summary.push(`${mode}: -a・a で a を 2 → −2 にしても逆にならない（a ≤ 0 は前の組 ${JSON.stringify(lastGood)} と理由）`)

    // 時間: 6 つの欄を a の式にして、a の ▶ で動かす
    const exprs = { xmin: '-a-1', xmax: 'a+1', ymin: '-2a-1', ymax: '2a+1', zmin: '-a-1', zmax: 'a+1' }
    for (const k of DOMAIN) await write(`${k[0]} の${k.endsWith('min') ? '最小値' : '最大値'}`, exprs[k])
    await waitFor('6 つの式', (s) => Object.keys(s.exprs).length === 6 && Object.values(s.state).every((x) => 'value' in x))
    await page.evaluate(() => document.querySelector('button.play[aria-label="a を自動で動かす"]')?.click())
    await page.waitForTimeout(4000)
    await page.evaluate(() => document.querySelector('button.play[aria-label="a を止める"]')?.click())
    st = await stats()
    const runs = st.ms.filter(([n]) => n === 6)
    const median = (xs) => [...xs].sort((p, q) => p - q)[Math.floor(xs.length / 2)]
    const evalMs = median(runs.map((r) => r[1]))
    const totalMs = median(runs.map((r) => r[2]))
    assert.ok(runs.length >= 10, `${mode}: ▶ で欄が動かない（${runs.length} 回）`)
    summary.push(`${mode}: 6 つの欄を ▶ で ${runs.length} 回。1 回の中央値: 計算 ${evalMs.toFixed(3)} ms・値を入れるまで ${totalMs.toFixed(3)} ms`)
    await shot('4-play')

    // 開き直すと式で開く → 古い保存（式なし）は保存した数で開く
    await page.waitForTimeout(900)
    const saved = (await stats()).domain
    await page.evaluate(() => sessionStorage.setItem('strip-field-exprs', '1'))
    await open()
    await page.waitForTimeout(1500)
    st = await stats()
    assert.deepEqual(st.exprs, {}, `${mode}: 古い保存に式は無い`)
    assert.deepEqual(st.domain, saved, `${mode}: 古い保存は保存した数で開く`)
    summary.push(`${mode}: 古い保存（式なし）は保存した数 ${JSON.stringify(saved)} で開く`)

    assert.deepEqual(errors, [], `${mode}: console の誤り`)
    summary.push(`${mode}: console の誤り 0`)
    await page.close()
    // PF1 の欄（全体の設定の残り A2〜A13）
    summary.push(...(await checkPanelFields(browser, mode, { url: withStats, shots })))
  }
  // PF2: 式の ⚙ と行の中の欄
  if (part !== 'a1' && part !== 'sample') for (const mode of ['pc', 'phone']) if (!only || only === mode) await checkItemFields(browser, mode, summary)
  // PF4: サンプル「断面の位置を a で」
  if (!part || part === 'sample') for (const mode of ['pc', 'phone']) if (!only || only === mode) await checkSample(browser, mode, summary)
  for (const s of summary) console.log(s)
  console.log('check-param-fields: すべて通った')
} catch (e) {
  for (const s of summary) console.log(s)
  console.error(e)
  process.exitCode = 1
} finally {
  await browser.close()
}
