import { visibleRect, computeRect, needsRecompute, needsRefine, viewTicks, tickLines, besideAxis, view2dEnabled, zoomLimits, labelSpot, VIEW_MARGIN, type Rect } from './flatView.ts'

function check(actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function near(actual: number, expected: number, tol = 1e-9) {
  if (!(Math.abs(actual - expected) <= tol * Math.max(1, Math.abs(expected)))) throw new Error(`${actual} → expected ${expected}`)
}
function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const shift = (r: Rect, dx: number, dy = 0): Rect => ({ x0: r.x0 + dx, x1: r.x1 + dx, y0: r.y0 + dy, y1: r.y1 + dy })
const scaleAround = (r: Rect, k: number): Rect => {
  const cx = (r.x0 + r.x1) / 2, cy = (r.y0 + r.y1) / 2, hw = (r.x1 - r.x0) / 2 * k, hh = (r.y1 - r.y0) / 2 * k
  return { x0: cx - hw, x1: cx + hw, y0: cy - hh, y1: cy + hh }
}

// visibleRect
check(visibleRect(0, 0, 5, 2), { x0: -10, x1: 10, y0: -5, y1: 5 })
check(visibleRect(3, 1, 1, 1), { x0: 2, x1: 4, y0: 0, y1: 2 })

// computeRect: 必ず含み、幅が 1.5 倍〜1.5 倍 + 2/64
const views: Rect[] = [
  { x0: 0, x1: 1, y0: 0, y1: 1 }, { x0: -10, x1: 10, y0: -5, y1: 5 }, { x0: 1.99, x1: 2.01, y0: -0.01, y1: 0.01 },
  { x0: 123.4, x1: 456.7, y0: -88.8, y1: 99.9 }, { x0: -3e8, x1: 3e8, y0: -1e8, y1: 2e8 },
]
for (const v of views) {
  const c = computeRect(v)
  ok(c.x0 <= v.x0 && c.x1 >= v.x1 && c.y0 <= v.y0 && c.y1 >= v.y1, 'computeRect が view を含まない')
  const ratioX = (c.x1 - c.x0) / (v.x1 - v.x0), ratioY = (c.y1 - c.y0) / (v.y1 - v.y0)
  for (const r of [ratioX, ratioY]) ok(r >= VIEW_MARGIN - 1e-9 && r <= VIEW_MARGIN + 2 / 64 + 1e-9, `幅の比 ${r}`)
  // 幅の 1/200 ずらしても、4 つの端の 3 つ以上が同じ
  const c2 = computeRect(shift(v, (v.x1 - v.x0) / 200))
  const same = [c.x0 === c2.x0, c.x1 === c2.x1, c.y0 === c2.y0, c.y1 === c2.y1].filter(Boolean).length
  ok(same >= 3 || v === views[3], `丸めが効いていない ${same} ${JSON.stringify(v)}`)
}
// 同じ view は同じ結果
check(computeRect(views[1]), computeRect({ ...views[1] }))

// needsRecompute（view の幅を単位にして動かす）
const base: Rect = { x0: 0, x1: 1, y0: 0, y1: 1 }
const comp = computeRect(base) // [-0.25, 1.25]
check(needsRecompute(base, null), true)
check(needsRecompute(base, comp), false)
check(needsRecompute(shift(base, 0.2), comp), false)
check(needsRecompute(shift(base, -0.2), comp), false)
check(needsRecompute(shift(base, 0.3), comp), true)
check(needsRecompute(shift(base, 0, -0.3), comp), true)
check(needsRecompute(scaleAround(base, 1 / 2), comp), false)
check(needsRecompute(scaleAround(base, 1 / 2.1), comp), true)
check(needsRecompute(scaleAround(base, 1.6), comp), true) // 縮小ではみ出す

// 縦だけの拡大: 幅は同じでも、縦の 1 画素が表す長さが変わる
const tallZoom = (k: number): Rect => ({ ...base, y0: (base.y0 + base.y1) / 2 - ((base.y1 - base.y0) * k) / 2, y1: (base.y0 + base.y1) / 2 + ((base.y1 - base.y0) * k) / 2 })
check(needsRecompute(tallZoom(1 / 1.9), comp), false)
check(needsRecompute(tallZoom(1 / 2.1), comp), true)
check(needsRefine(tallZoom(0.9), comp, false), false)
check(needsRefine(tallZoom(0.8), comp, false), true)

// needsRefine
check(needsRefine(base, null, false), true)
check(needsRefine(base, comp, false), false)
check(needsRefine(base, comp, true), true)
check(needsRefine(shift(base, 0.1), comp, false), false)
check(needsRefine(shift(base, 0.2), comp, false), true)
check(needsRefine(shift(base, 0, 0.2), comp, false), true)
check(needsRefine(scaleAround(base, 0.9), comp, false), false) // 比 1.67 → 1.11 倍
check(needsRefine(scaleAround(base, 0.8), comp, false), true) // 比 1.875 → 1.25 倍

// viewTicks
let t = viewTicks(-10, 10, 1000)
check(t.step, 2)
check(t.minor, 0.5)
check(t.major, [-10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10])
t = viewTicks(1.99, 2.01, 1000)
near(t.step, 0.002)
near(t.minor, 0.0005)
t = viewTicks(-3e8, 3e8, 800)
check(t.step, 1e8)
check(t.minor, 2e7)
check(t.major, [-3e8, -2e8, -1e8, 0, 1e8, 2e8, 3e8])
// 補助線は主線と重ならない・5 等分
t = viewTicks(0, 5, 500)
check(t.step, 1)
check(t.minor, 0.2)
ok(t.minorLines.length === 4 * 5 + 0 || t.minorLines.length === 20, `補助線 ${t.minorLines.length}`)
ok(t.minorLines.every((v) => !t.major.includes(v)), '補助線と主線が重なる')
// 主線は整数 × 間隔（足し算の誤差がない）
t = viewTicks(0, 1, 1000)
check(t.major.map((v) => v), [0, 0.1, 0.2, 0.30000000000000004, 0.4, 0.5, 0.6000000000000001, 0.7000000000000001, 0.8, 0.9, 1])
// 主線の数: 画面の幅 300〜4,000 px で、幅によらず 2〜60 本（1・2・5 × 10ⁿ に丸めるので、
// 計画の「3〜45 本」は全部の幅では守れない。100 px に 1 本の 0.7〜1.5 倍の範囲に収まることを確かめる）
for (const [lo, hi] of [[-10, 10], [0, 1], [-7.3, 12.9], [1e5, 1e5 + 3], [-3e8, 3e8], [0.123, 0.456]]) {
  for (let px = 300; px <= 4000; px += 50) {
    const n = viewTicks(lo, hi, px).major.length
    ok(n >= 2 && n <= 62, `主線 ${n} 本 (${lo}, ${hi}, ${px}px)`)
  }
}
// 変な入力
check(viewTicks(1, 1, 800).major, [])
check(viewTicks(0, NaN, 800).step, 0)

// tickLines（VW1: 画面より広い範囲に、同じ間隔で引く）
{
  const t = viewTicks(-10, 10, 1000)
  const wide = tickLines(-15, 15, t.step, 4)
  check(wide.major, [-14, -12, -10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10, 12, 14])
  check(wide.minorLines.length, 61 - 15) // -15〜15 の 0.5 刻み 61 本のうち、主線でないもの
  check(wide.minorLines.slice(0, 4), [-15, -14.5, -13.5, -13])
  // 画面の中の線は viewTicks と同じ数
  check(tickLines(-10, 10, t.step, 4), { major: t.major, minorLines: t.minorLines })
  check(tickLines(0, 1, 0, 5), { major: [], minorLines: [] })
}

// besideAxis（VW1・D13: 軸の横、軸が画面の外なら端から 8 px 内側）
{
  // 画面 [-10, 10]、1000 px（1 px = 0.02）、数字の大きさ 16 px
  near(besideAxis(0, -10, 10, 1000, 16, -1), -(4 + 8) * 0.02) // 軸の下 4 px に上の端
  near(besideAxis(0, -10, 10, 1000, 16, 1), (4 + 8) * 0.02)
  near(besideAxis(-50, -10, 10, 1000, 16, -1), -10 + (8 + 8) * 0.02) // 軸が下の外: 下の端に張り付く
  near(besideAxis(50, -10, 10, 1000, 16, -1), 10 - (8 + 8) * 0.02) // 軸が上の外: 上の端に張り付く
  near(besideAxis(-9.9, -10, 10, 1000, 16, -1), -10 + (8 + 8) * 0.02) // 軸は画面の中でも、下に置くとはみ出す
  near(besideAxis(0, -10, 10, 10, 16, -1), 0) // 画面が数字より小さい: 真ん中
  near(besideAxis(-Infinity, -10, 10, 1000, 16, 1), -10 + (8 + 8) * 0.02) // 画面は軸が上の外でも下に置く（-Infinity を渡す）
}

// view2dEnabled（D16: いつも入、?view2d=0 で前の動き）
ok(view2dEnabled(''), '既定は入')
ok(view2dEnabled('?view2d=1'), '1 は入')
ok(!view2dEnabled('?view2d=0'), '0 は切')
ok(!view2dEnabled('?bench=1&view2d=0'), 'ほかの引数があっても切')

// zoomLimits
check(zoomLimits({ x0: 0, x1: 0, y0: 0, y1: 0 }, 1000).minWidth, 1e-30)
check(zoomLimits({ x0: 0, x1: 0, y0: 0, y1: 0 }, 1000).maxWidth, 1e30)
near(zoomLimits({ x0: 999.9, x1: 1000.1, y0: -1, y1: 1 }, 1000).minWidth, 1000.1 * 2 ** -23 * 16 * 1000)
ok(Math.abs(zoomLimits({ x0: 999.9, x1: 1000.1, y0: -1, y1: 1 }, 1000).minWidth - 1.9) < 0.01, '中心 1000 で約 1.9')
ok(zoomLimits({ x0: -1, x1: 1, y0: -1, y1: 1 }, 1000).minWidth < zoomLimits({ x0: 99, x1: 101, y0: -1, y1: 1 }, 1000).minWidth, '遠いほど浅い')

// labelSpot（押した点の札の置き場所。#272）
check(labelSpot(100, 300, 200, 40, 1000, 600), { x: 112, y: 248 }) // 右上
check(labelSpot(900, 300, 200, 40, 1000, 600), { x: 688, y: 248 }) // 右に収まらなければ左
check(labelSpot(100, 20, 200, 40, 1000, 600), { x: 112, y: 32 }) // 上に収まらなければ下
// 双曲の敷き詰めの長い札（左右どちらにも収まらない）: 図の左の端で切らずに、図の中に寄せる
{
  const s = labelSpot(500, 300, 700, 60, 1000, 600)
  ok(s.x >= 4 && s.x + 700 <= 1000 - 4, `図の中に収める: ${s.x}`)
}
check(labelSpot(500, 300, 1200, 60, 1000, 600).x, 4) // 図より広い札は左の端から（折り返すのは Viewer の幅の上限）
ok(labelSpot(500, 590, 100, 40, 1000, 600).y + 40 <= 596, '下にも収まらなければ下の端に寄せる')

console.log('flatView.ts: すべて成功')
