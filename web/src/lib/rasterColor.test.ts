// rasterColor.ts の色の付け方のテスト（文書 4 の B0・2.2・D17）。実行: npm test
import * as THREE from 'three'
import { colormapColor } from './surfaceMaterial.ts'
import {
  CLASS_COLORS,
  RASTER_COUNT,
  countColor,
  fibreColor,
  FIBRE_ALPHA,
  FIBRE_UNSURE,
  GRAY_COLOR,
  OTHER_COLOR,
  RASTER_CLASS,
  RASTER_STREAK,
  RASTER_VALUE,
  RIDGE_BLUE,
  RIDGE_RED,
  SHEET_ORANGE,
  SHEET_WHITE,
  onlyColorKeys,
  sheetCount,
  rasterColor,
  rasterDefaults,
  type RasterInfo,
  type RasterOptions,
} from './rasterColor.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
function near(name: string, got: number[], want: number[], tol = 1e-9) {
  if (got.length !== want.length || got.some((v, k) => !(Math.abs(v - want[k]) <= tol))) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const lin = (c: number[]) => c.map((v) => Math.pow(v, 2.2))
const base: RasterOptions = { valueStyle: 'smooth', channel: 0, range: [0, 1], range2: [0, 1], mono: false, shade: false }

// 分類: 番号 0〜7 が 8 つの違う色、−1 が黒、−2 が灰、8 は 0 と同じ色に戻る
const classes = Array.from({ length: 8 }, (_, k) => rasterColor(RASTER_CLASS, k, NaN, base))
check('分類: 8 つの違う色', new Set(classes.map((c) => c.map((v) => v.toFixed(4)).join())).size, 8)
classes.forEach((c, k) => near(`分類: 番号 ${k} の色`, c, [...lin(CLASS_COLORS[k]), 1]))
near('分類: −1（無限へ）は黒', rasterColor(RASTER_CLASS, -1, NaN, base), [0, 0, 0, 1])
near('分類: −2（打ち切り）は灰', rasterColor(RASTER_CLASS, -2, NaN, base), [...lin(GRAY_COLOR), 1])
near('分類: −3（その他）は薄い灰', rasterColor(RASTER_CLASS, -3, NaN, base), [...lin(OTHER_COLOR), 1])
near('分類: 8 は 0 の色', rasterColor(RASTER_CLASS, 8, NaN, base), classes[0])
check('分類: NaN は透明', rasterColor(RASTER_CLASS, NaN, NaN, base)[3], 0)
// 時間で明るさ（長いほど暗く、半分まで）
near('分類: 時間 1 で半分の明るさ', rasterColor(RASTER_CLASS, 2, 1, { ...base, shade: true }), [...lin(CLASS_COLORS[2]).map((v) => v * 0.5), 1])
near('分類: 明るさを使わないなら時間は効かない', rasterColor(RASTER_CLASS, 2, 1, base), classes[2])
// 黒・灰・薄い灰と、8 色のどれも近すぎない（色の差の最小）
const all = [...classes.map((c) => c.slice(0, 3)), [0, 0, 0], lin(GRAY_COLOR), lin(OTHER_COLOR)]
let minGap = Infinity
for (let i = 0; i < all.length; i++)
  for (let j = i + 1; j < all.length; j++) minGap = Math.min(minGap, Math.hypot(...all[i].map((v, c) => Math.pow(v, 1 / 2.2) - Math.pow(all[j][c], 1 / 2.2))))
check('分類: どの 2 色も sRGB で 0.15 以上離れる', minGap >= 0.15, true)

// 値（なめらかな色）: 範囲の両端が viridis の両端、外は端に止める
const vir = (t: number) => {
  const c = colormapColor(t, 'viridis', new THREE.Color(), new THREE.Color())
  return [c.r, c.g, c.b, 1]
}
const smooth: RasterOptions = { ...base, range: [0.1, 0.3] }
near('値: 範囲の下は viridis の 0（暗い紫）', rasterColor(RASTER_VALUE, 0.1, NaN, smooth), vir(0))
near('値: 範囲の上は viridis の 1（黄）', rasterColor(RASTER_VALUE, 0.3, NaN, smooth), vir(1))
near('値: 範囲の真ん中', rasterColor(RASTER_VALUE, 0.2, NaN, smooth), vir(0.5))
near('値: 範囲の外は端の色', rasterColor(RASTER_VALUE, 5, NaN, smooth), vir(1))
const yellow = rasterColor(RASTER_VALUE, 0.3, NaN, smooth)
check('値: viridis の上の端は黄（赤と緑が明るく、青が暗い）', yellow[0] > 0.5 && yellow[1] > 0.5 && yellow[2] < 0.1, true)
near('値: 後ろ向きのチャンネルを塗る', rasterColor(RASTER_VALUE, 0, 2, { ...smooth, channel: 1, range2: [0, 2] }), vir(1))
near('値: NaN（箱を出た）は灰', rasterColor(RASTER_VALUE, NaN, NaN, smooth), [...lin(GRAY_COLOR), 0.6])

// 値（分かれ目の線）: 範囲の下以下は透明（地の色）、上で赤（前向き）・青（後ろ向き）
const ridge: RasterOptions = { ...base, valueStyle: 'ridge', range: [0.1, 0.3], range2: [0.2, 0.4] }
check('分かれ目: 範囲の下以下は透明', rasterColor(RASTER_VALUE, 0.05, 0.1, ridge)[3], 0)
check('分かれ目: 範囲の下ちょうども透明', rasterColor(RASTER_VALUE, 0.1, 0.2, ridge)[3], 0)
near('分かれ目: 前向きが上の端なら赤', rasterColor(RASTER_VALUE, 0.3, 0.2, ridge), [...lin(RIDGE_RED), 1])
near('分かれ目: 後ろ向きが上の端なら青', rasterColor(RASTER_VALUE, 0.1, 0.4, ridge), [...lin(RIDGE_BLUE), 1])
near('分かれ目: 真ん中は 2 乗で 1/4 の濃さ', [rasterColor(RASTER_VALUE, 0.2, NaN, ridge)[3]], [0.25])
near('分かれ目: 両方が上の端なら青が上に重なる', rasterColor(RASTER_VALUE, 0.3, 0.4, ridge), [...lin(RIDGE_BLUE), 1])

// 筋（LIC）: 白黒は範囲の下で黒・上で白。色ありは ‖F‖ の vivid を白と半々に混ぜて、濃さを掛ける
const streak: RasterOptions = { ...base, range: [0.4, 0.6], range2: [0, 2] }
near('筋: 白黒の下は黒', rasterColor(RASTER_STREAK, 0.4, NaN, { ...streak, mono: true }), [0, 0, 0, 1])
near('筋: 白黒の上は白', rasterColor(RASTER_STREAK, 0.6, 1, { ...streak, mono: true }), [1, 1, 1, 1])
const vc = colormapColor(1, 'vivid', new THREE.Color(), new THREE.Color())
const viv = { r: (vc.r + 1) / 2, g: (vc.g + 1) / 2, b: (vc.b + 1) / 2 }
near('筋: 色ありで濃さ 1・‖F‖ が上の端なら vivid の端（淡く）', rasterColor(RASTER_STREAK, 0.6, 2, streak), [viv.r, viv.g, viv.b, 1])
near('筋: 濃さ 0 は 15 % の明るさ', rasterColor(RASTER_STREAK, 0.4, 2, streak), [viv.r * 0.15, viv.g * 0.15, viv.b * 0.15, 1])
check('筋: NaN は透明', rasterColor(RASTER_STREAK, NaN, 1, streak)[3], 0)

// 既定の設定: 値の 1 %〜99 %（なめらかな色）・50 %〜99 %（分かれ目の線）
const n = 1001
const data = new Float32Array(n * 2)
for (let k = 0; k < n; k++) {
  data[2 * k] = k / 1000
  data[2 * k + 1] = NaN
}
const info: RasterInfo = { kind: RASTER_VALUE, w: n, h: 1, rect: [0, 1, 0, 1], channels: 2, data, labels: [] }
near('既定: なめらかな色は 1 %〜99 %', rasterDefaults(info, 'smooth').range, [0.01, 0.99], 1e-6)
near('既定: 分かれ目の線は 50 %〜99 %', rasterDefaults(info, 'ridge').range, [0.5, 0.99], 1e-6)
near('既定: 後ろ向きが全部 NaN なら範囲は [0, 1]', rasterDefaults(info, 'smooth').range2, [0, 1])
const lic: RasterInfo = { kind: RASTER_STREAK, w: 2, h: 1, rect: [0, 1, 0, 1], channels: 2, data: new Float32Array([0.4, 1, 0.6, 3]), labels: [] }
near('既定: 筋は平均 ± 2.5σ', rasterDefaults(lic).range, [0.25, 0.75], 1e-6)

// 色の項目だけの変更か（計算し直さない）。空の変更（FTLE のチェックを入れた）は計算し直す
check('色の項目だけ: 塗り方だけ', onlyColorKeys({ ridge: true }, ['ridge']), true)
check('色の項目だけ: 空の変更は違う', onlyColorKeys({}, ['ridge']), false)
check('色の項目だけ: 時間もあれば違う', onlyColorKeys({ ridge: true, time: 5 }, ['ridge']), false)
check('色の項目だけ: 白黒だけ', onlyColorKeys({ licMono: true }, ['licMono']), true)

// B9: 「一面に」の点の数（点の間隔 約 10 画素。1,024〜4,096）と 2 色
check('点の数: 900 × 450・比 2', sheetCount(900, 450, 2), 4050)
check('点の数: 360 × 640・比 1（狭い画面）', sheetCount(360, 640, 1), 1296)
check('点の数: 1280 × 800・比 1（上限）', sheetCount(1280, 800, 1), 4096)
check('点の数: 300 × 300（下限）', sheetCount(300, 300, 1), 1024)
check('点の数: 0 × 0', sheetCount(0, 0, 1), 1024)
check('点の数: 比が NaN', sheetCount(800, 600, NaN), 1024)
check('点の数: 横に長い表示範囲は縦がはみ出さない', sheetCount(800, 600, 4), Math.round((800 * 200) / 100))
check('白', SHEET_WHITE, [1, 1, 1])
near('橙 #e69f00', SHEET_ORANGE, [0xe6 / 255, 0x9f / 255, 0], 1e-3)

// 個数（文書 13 の MP0）: 黒を半透明で重ねる。1 重以下は透明、2 重 0.3、3 重以上 0.5、間は補間。向きを付けると 0 は白、負は灰色
{
  const o = { valueStyle: 'smooth' as const, channel: 0, range: [0, 1] as [number, number], range2: [0, 1] as [number, number], mono: false, shade: true }
  check('個数 0', rasterColor(RASTER_COUNT, 0, 0, o), [0, 0, 0, 0])
  check('個数 1', rasterColor(RASTER_COUNT, 1, 1, o), [0, 0, 0, 0])
  near('個数 2', rasterColor(RASTER_COUNT, 2, 2, o), [0, 0, 0, 0.3])
  near('個数 1.5（縁の補間）', rasterColor(RASTER_COUNT, 1.5, 1.5, o), [0, 0, 0, 0.15])
  near('個数 5', rasterColor(RASTER_COUNT, 5, 5, o), [0, 0, 0, 0.5])
  check('向き: 写像度 1 は塗らない', countColor(3, 1, true), [0, 0, 0, 0])
  near('向き: 2 重で写像度 0（折り返し）は白', countColor(2, 0, true), [1, 1, 1, 0.55])
  near('向き: 写像度 −1', countColor(1, -1, true), [Math.pow(0.5, 2.2), Math.pow(0.5, 2.2), Math.pow(0.5, 2.2), 0.75])
  near('向き: 写像度 −2', countColor(2, -2, true), [Math.pow(0.3, 2.2), Math.pow(0.3, 2.2), Math.pow(0.3, 2.2), 0.8])
  near('向き: 写像度 2', countColor(2, 2, true), [0, 0, 0, 0.3])
  near('向き: 像の縁で薄れる', countColor(0.5, 2, true), [0, 0, 0, 0.15])
  check('向き: 0 個は塗らない', countColor(0, 0, true), [0, 0, 0, 0])
}

// 「写像か」の帯（文書 13 の RL8）: 1 個・画面の外・台の外は塗らない。0 個は灰色、2 個以上は赤で濃く、確かでない列は薄く
{
  const red = RIDGE_RED.map((c) => Math.pow(c, 2.2))
  check('帯: 1 個は塗らない', fibreColor(1, 1), [0, 0, 0, 0])
  check('帯: 画面の外は塗らない', fibreColor(-2, 1), [0, 0, 0, 0])
  check('帯: 台の外は塗らない', fibreColor(-3, 1), [0, 0, 0, 0])
  check('帯: NaN は塗らない', fibreColor(NaN, 0), [0, 0, 0, 0])
  near('帯: 0 個は灰色', fibreColor(0, 1), [Math.pow(0.5, 2.2), Math.pow(0.5, 2.2), Math.pow(0.5, 2.2), FIBRE_ALPHA.zero])
  near('帯: 2 個', fibreColor(2, 1), [...red, FIBRE_ALPHA.many[0]])
  near('帯: 5 個は 4 個以上の濃さ', fibreColor(5, 1), [...red, FIBRE_ALPHA.many[2]])
  near('帯: 確かでない 2 個は薄く', fibreColor(2, 0), [...red, FIBRE_ALPHA.many[0] * FIBRE_UNSURE])
  near('帯: 無限は斜線の色', fibreColor(-1, 1), [...red, FIBRE_ALPHA.stripe])
  const opt = { ...rasterDefaults({ kind: RASTER_COUNT, w: 1, h: 1, rect: [0, 1, 0, 1], channels: 2, data: new Float32Array(2), labels: [] }), fibres: true }
  near('帯: rasterColor から', rasterColor(RASTER_COUNT, 2, 1, opt), [...red, FIBRE_ALPHA.many[0]])
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('rasterColor.ts: すべて成功')
