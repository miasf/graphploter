// view2dSave.ts のテスト（文書 10 の VW4）。実行: npm test
import { visibleRect, type Rect } from './flatView.ts'
import { cycleDomain, flatRequestSpace, type FlatPlane } from './flatSlice.ts'
import {
  domainWithView, endText, flatCameraDistance, flatViewHeight, roundEnd, sameView2d, savedView2d, screenAxes, view2dOf, viewDecimals, viewText, fitAspect, niceAspect, savedAspect } from './view2dSave.ts'
import type { Domain } from './types.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

// ---- 保存 → 開き直し: 中心が画面の幅の 1e-6 以内、高さが同じ（完了の条件） ----
// Viewer.setFlatView はカメラを注視点から flatCameraDistance(height, fov) の所に置き、flatViewRect は距離から flatViewHeight で高さを出す。
// 開いた画面の縦横比（aspect）が違っても、中心と高さは同じ
const rects: Rect[] = [
  { x0: -10, x1: 10, y0: -8.9, y1: 8.9 }, // 拡大・移動していない
  { x0: -3.2137, x1: 4.0711, y0: -1.1, y1: 5.37 }, // 拡大・移動した
  { x0: 1.99, x1: 2.01, y0: -0.01, y1: 0.01 }, // 円 x² + y² = 4 の上まで拡大（VW2）
  { x0: 999.14, x1: 1000.86, y0: -0.76, y1: 0.77 }, // 原点から遠い所で拡大の限度まで
  { x0: -33000, x1: 33000, y0: -29000, y1: 29000 }, // 100 倍以上の縮小
  { x0: 1e-7, x1: 3e-7, y0: -1e-7, y1: 1e-7 }, // 原点の近くで深く拡大
]
for (const r of rects) {
  const v = view2dOf(r)
  for (const fov of [0.5, 1, 30, 60]) {
    for (const aspect of [900 / 800, 16 / 9, 0.5]) {
      const dist = flatCameraDistance(v.height, fov)
      // カメラ (cx, cy, dist) と注視点 (cx, cy, 0) の距離
      const measured = Math.hypot(0, 0, 0 + dist - 0)
      const back = visibleRect(v.cx, v.cy, flatViewHeight(measured, fov) / 2, aspect)
      const w = back.x1 - back.x0
      const c = view2dOf(back)
      ok(Math.abs(c.cx - v.cx) <= w * 1e-6 && Math.abs(c.cy - v.cy) <= w * 1e-6, `中心 ${JSON.stringify(c)} ≠ ${JSON.stringify(v)}`)
      ok(Math.abs(c.height - v.height) <= v.height * 1e-12, `高さ ${c.height} ≠ ${v.height}`)
      // 縦の範囲は保存したときと同じ（縦横比が違っても）
      ok(Math.abs(back.y0 - r.y0) <= v.height * 1e-9 && Math.abs(back.y1 - r.y1) <= v.height * 1e-9, `縦の範囲 ${back.y0}..${back.y1}`)
      // 測り直した画面は、保存したものと「同じ」（開いただけで保存し直さない）
      ok(sameView2d(v, c), `sameView2d ${JSON.stringify(c)}`)
    }
  }
}
check(view2dOf({ x0: -3, x1: 5, y0: -1, y1: 3 }), { cx: 1, cy: 1, height: 4 })

// sameView2d: 高さの 1e-9 倍を超える差は別の画面
ok(!sameView2d({ cx: 0, cy: 0, height: 2 }, { cx: 1e-6, cy: 0, height: 2 }), '中心が動いた')
ok(!sameView2d({ cx: 0, cy: 0, height: 2 }, { cx: 0, cy: 0, height: 2.001 }), '高さが変わった')
ok(sameView2d({ cx: 1000, cy: 0, height: 1.5 }, { cx: 1000 + 1e-13, cy: 0, height: 1.5 }), '最後の桁のずれ')

// ---- 保存データの view2d（外から来る）: 正しいものだけ ----
check(savedView2d({ cx: 1.5, cy: -2, height: 3 }), { cx: 1.5, cy: -2, height: 3 })
check(savedView2d({ cx: 1.5, cy: -2, height: 3, extra: 1 }), { cx: 1.5, cy: -2, height: 3 })
for (const bad of [undefined, null, 3, 'x', [], {}, { cx: 1, cy: 2 }, { cx: 1, cy: 2, height: 0 }, { cx: 1, cy: 2, height: -1 }, { cx: '1', cy: 2, height: 1 },
  { cx: NaN, cy: 0, height: 1 }, { cx: 0, cy: Infinity, height: 1 }, { cx: 0, cy: 0, height: Infinity }]) {
  ok(savedView2d(bad) === undefined, `壊れた view2d ${JSON.stringify(bad)}`)
}

// ---- 書く桁: 丸めの差は幅の 1/2000 以下 ----
for (const w of [1e-7, 3.3e-5, 0.02, 0.1, 1, 1.72, 7.3, 10, 99.9, 100, 1234, 66000, 1e9]) {
  for (const x of [-3.21374, 0, 2.0000123, 999.1414, -33000.77, 1e-7 * 1.234]) {
    ok(Math.abs(roundEnd(x, w) - x) <= w / 2000 + 1e-15 * Math.abs(x), `丸め ${x} 幅 ${w} → ${roundEnd(x, w)}`)
  }
}
check([viewDecimals(7.3), viewDecimals(10), viewDecimals(0.02), viewDecimals(1234), viewDecimals(0)], [3, 2, 5, 0, 0])
check(endText(-3.21374, 7.3), '−3.214')
check(endText(-0.0001, 7.3), '0.000')
check(endText(4.07, 7.3), '4.070')

// ---- 「今の画面を表示範囲にする」（D12）: 欄の 4 つの数が画面の範囲と一致し、3D の箱がその範囲になる ----
const home: Domain = { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 }
const view: Rect = { x0: -3.21374, x1: 4.07117, y0: -1.10004, y1: 5.36999 }
for (const plane of [2, 0, 1] as FlatPlane[]) {
  const d = domainWithView(home, view, plane)
  // 画面の（横, 縦）に並べ直した箱の横・縦 = 画面の範囲（書く桁に丸めた数）
  const s = cycleDomain(d, plane)
  const w = view.x1 - view.x0
  const t = view.y1 - view.y0
  check([s.xmin, s.xmax, s.ymin, s.ymax], [roundEnd(view.x0, w), roundEnd(view.x1, w), roundEnd(view.y0, t), roundEnd(view.y1, t)])
  ok(Math.abs(s.xmin - view.x0) <= w / 2000 && Math.abs(s.xmax - view.x1) <= w / 2000, '横の端')
  ok(Math.abs(s.ymin - view.y0) <= t / 2000 && Math.abs(s.ymax - view.y1) <= t / 2000, '縦の端')
  // 平面に垂直な座標（断面を動かす範囲・色の範囲）はそのまま
  const before = cycleDomain(home, plane)
  check([s.zmin, s.zmax], [before.zmin, before.zmax])
  // 欄に書かれる数と「今の画面」の文字が同じ数
  const [h, v] = screenAxes(plane)
  check(viewText(view, h, v), `${String(d[`${h}min`].toFixed(3)).replace('-', '−')} ≤ ${h} ≤ ${d[`${h}max`].toFixed(3)}、${String(d[`${v}min`].toFixed(3)).replace('-', '−')} ≤ ${v} ≤ ${d[`${v}max`].toFixed(3)}`)
  // 3D に切り替えると、依頼に渡す箱（3D は巡回させない）の横・縦の座標がその範囲
  const box = flatRequestSpace([0, 1, 2], d, { flatPlane: plane }, false, false).domain
  check([box[`${h}min`], box[`${h}max`], box[`${v}min`], box[`${v}max`]], [s.xmin, s.xmax, s.ymin, s.ymax])
}
check(screenAxes(2), ['x', 'y'])
check(screenAxes(0), ['y', 'z'])
check(screenAxes(1), ['z', 'x'])
check(domainWithView(home, view, 2), { xmin: -3.214, xmax: 4.071, ymin: -1.1, ymax: 5.37, zmin: -6, zmax: 6 })
check(viewText(view, 'x', 'y'), '−3.214 ≤ x ≤ 4.071、−1.100 ≤ y ≤ 5.370')
// 丸めても最小 < 最大（狭い画面でも）
for (const r of rects) {
  const d = domainWithView(home, r, 2)
  ok(d.xmin < d.xmax && d.ymin < d.ymax, `最小 < 最大 ${JSON.stringify(d)}`)
}

// 縦の倍率（文書 25 の FV23a）
for (const [x, want] of [[20, 20], [0.05, 0.05], [0, 1], [-3, 1], [NaN, 1], ['2', 1], [undefined, 1], [Infinity, 1]] as const) ok(savedAspect(x) === want, `savedAspect ${x}`)
for (const [x, want] of [[1, 1], [123.4, 120], [0.0379, 0.037], [9.99, 9.9], [20, 20], [0, 1], [NaN, 1]] as const) ok(niceAspect(x) === want, `niceAspect ${x} → ${niceAspect(x)}`)
{
  // 横 0〜100・縦 60 の画面に、高さ 0〜1 の図形: 60 / 1.2 = 50 倍。画面の縦は 60 / 50 = 1.2 で、真ん中は 0.5
  const f = fitAspect({ x0: 0, x1: 100, y0: -30, y1: 30 }, 1, 0, 1)!
  ok(f.aspect === 50 && Math.abs(f.view.y0 + 0.1) < 1e-12 && Math.abs(f.view.y1 - 1.1) < 1e-12 && f.view.x0 === 0 && f.view.x1 === 100, JSON.stringify(f))
  // 合わせた後にもう一度押しても変わらない
  const g = fitAspect(f.view, f.aspect, 0, 1)!
  ok(g.aspect === 50 && Math.abs(g.view.y1 - 1.1) < 1e-9, JSON.stringify(g))
  ok(fitAspect({ x0: 0, x1: 1, y0: 0, y1: 1 }, 1, 2, 2) === null, '水平な線')
}

console.log('view2dSave.test.ts: ok')
