// 文書 10 の VW2「画面の範囲で計算し直す」の、画面に依存しない決まり（flatView.ts の ViewWatch・FlatCompute・clampZoom など）
import {
  ViewWatch,
  FlatCompute,
  VIEW_SETTLE_MS,
  clampZoom,
  computeRect,
  imageRect,
  marginResolution,
  planeDomain,
  view2dEnabled,
  view2dRecompute,
  zoomLimits,
  type Rect,
  type ViewItem,
} from './flatView.ts'

function check(actual: unknown, expected: unknown, msg = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${msg} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
function near(actual: number, expected: number, tol = 1e-9) {
  if (!(Math.abs(actual - expected) <= tol * Math.max(1, Math.abs(expected)))) throw new Error(`${actual} → expected ${expected}`)
}
const shift = (r: Rect, dx: number, dy = 0): Rect => ({ x0: r.x0 + dx, x1: r.x1 + dx, y0: r.y0 + dy, y1: r.y1 + dy })
const scaleAround = (r: Rect, k: number): Rect => {
  const cx = (r.x0 + r.x1) / 2, cy = (r.y0 + r.y1) / 2, hw = ((r.x1 - r.x0) / 2) * k, hh = ((r.y1 - r.y0) / 2) * k
  return { x0: cx - hw, x1: cx + hw, y0: cy - hh, y1: cy + hh }
}
const contains = (outer: Rect, inner: Rect) => inner.x0 >= outer.x0 && inner.x1 <= outer.x1 && inner.y0 >= outer.y0 && inner.y1 <= outer.y1

// ---- ViewWatch: 画面の範囲の動きを見張り、知らせるコマを決める ----
{
  const w = new ViewWatch()
  const v: Rect = { x0: -10, x1: 10, y0: -8, y1: 8 }
  // 跳び（視点のリセット・2D への切り替え）は止まった状態で知らせる
  check(w.jump(v), { view: v, moving: false }, 'jump')
  // 同じ画面なら知らせない
  check(w.update(v, 1000, false, 0), null, '同じ画面')
  check(w.update(v, 1000, false, 1000), null, '同じ画面（時間がたっても）')
  // 1/100 画素より小さい動き（慣性の終わりのわずかな動き）は動きにしない（1 画素 = 0.02）
  check(w.update(shift(v, 0.0001), 1000, false, 1016), null, 'ごくわずかな動き')
  // 動いたコマは moving = true で知らせる
  let t = 2000
  for (let k = 1; k <= 10; k++) {
    t += 16
    const r = w.update(shift(v, k * 0.1), 1000, true, t)
    ok(r !== null && r.moving && r.view.x0 === v.x0 + k * 0.1, `動いたコマ ${k}`)
  }
  // 押したまま止めている間は、止まったことにしない
  check(w.update(shift(v, 1), 1000, true, t + 500), null, '押している間')
  // 離したら（最後の動きから VIEW_SETTLE_MS たっていれば）すぐ止まったと知らせる。1 回だけ
  const stop = w.update(shift(v, 1), 1000, false, t + 501)
  ok(stop !== null && !stop.moving, '離したら止まった')
  check(w.update(shift(v, 1), 1000, false, t + 600), null, '止まったのは 1 回だけ')
}
{
  // ホイール・慣性: 押していなくても、動きが続く間は moving。最後の動きから VIEW_SETTLE_MS で止まる
  const w = new ViewWatch()
  const v: Rect = { x0: 0, x1: 1, y0: 0, y1: 1 }
  w.jump(v)
  ok(w.update(scaleAround(v, 0.9), 100, false, 0)?.moving === true, 'ホイールで動いた')
  check(w.update(scaleAround(v, 0.9), 100, false, VIEW_SETTLE_MS - 1), null, 'まだ止まっていない')
  ok(w.update(scaleAround(v, 0.9), 100, false, VIEW_SETTLE_MS)?.moving === false, `${VIEW_SETTLE_MS} ms で止まる`)
  // ホイールのならしの残りがある間（held）は止まらない
  ok(w.update(scaleAround(v, 0.8), 100, true, 1000)?.moving === true, 'もう一度動いた')
  check(w.update(scaleAround(v, 0.8), 100, true, 2000), null, 'ならしの残りがある間')
  ok(w.update(scaleAround(v, 0.8), 100, false, 2001)?.moving === false, '残りが無くなったら止まる')
  // reset の後は、最初の画面を動きとして知らせる（2D をやめた後など）
  w.reset()
  ok(w.update(v, 100, false, 3000)?.moving === true, 'reset の後の最初の画面')
  // 変な画面（幅 0・NaN）は知らせない
  check(w.update({ x0: 1, x1: 1, y0: 0, y1: 1 }, 100, false, 4000), null, '幅 0')
  check(w.update({ x0: NaN, x1: 1, y0: 0, y1: 1 }, 100, false, 4000), null, 'NaN')
}

// ---- FlatCompute: 計算する範囲 R と、頼み直す式 ----
const items = (list: Partial<ViewItem>[]): (() => ViewItem[]) => () => list.map((it, k) => ({ id: k + 1, gpu: false, image: false, ...it }))

/** 画面を from から to まで frames コマで動かし（毎コマ知らせる）、止める。式ごとの依頼の数（動かしている間・止まった後） */
function simulate(fc: FlatCompute, from: Rect, to: Rect, frames: number, list: () => ViewItem[]) {
  const moving = new Map<number, number>()
  const after = new Map<number, number>()
  for (let k = 1; k <= frames; k++) {
    const s = k / frames
    const lerp = (a: number, b: number) => a + (b - a) * s
    // 拡大縮小は幅を対数で補間する（ホイールと同じ）
    const wa = from.x1 - from.x0, wb = to.x1 - to.x0, ha = from.y1 - from.y0, hb = to.y1 - to.y0
    const cx = lerp((from.x0 + from.x1) / 2, (to.x0 + to.x1) / 2), cy = lerp((from.y0 + from.y1) / 2, (to.y0 + to.y1) / 2)
    const w = wa * (wb / wa) ** s, h = ha * (hb / ha) ** s
    const v = { x0: cx - w / 2, x1: cx + w / 2, y0: cy - h / 2, y1: cy + h / 2 }
    const r = fc.onView(v, true, list)
    // 画面は、いつも計算した範囲の中（gpu2d の四角形・切る平面が画面を覆う）
    ok(fc.computed !== null && contains(fc.computed, v), `動かしている間、画面が計算した範囲の外 ${k}`)
    for (const id of r.ids) moving.set(id, (moving.get(id) ?? 0) + 1)
  }
  const r = fc.onView(to, false, list)
  for (const id of r.ids) after.set(id, (after.get(id) ?? 0) + 1)
  return { moving, after }
}

{
  const v0: Rect = { x0: -10, x1: 10, y0: -8, y1: 8 }
  // 最初（止まった画面）: R を作り、全部の式を頼む
  const fc = new FlatCompute()
  const first = fc.onView(v0, false, items([{}, { gpu: true }]))
  ok(first.again, '最初は作る')
  check(first.ids, [1, 2], '最初は全部の式')
  check(fc.computed, computeRect(v0))
  // 同じ画面をもう一度: 何も頼まない
  check(fc.onView(v0, false, items([{}, { gpu: true }])).ids, [], '同じ画面')

  // 画面の幅の 10 % の移動: 0 回（余白は片側 25 %）
  {
    const f = new FlatCompute()
    f.onView(v0, false, items([{}]))
    const r = simulate(f, v0, shift(v0, 2), 30, items([{}]))
    check([r.moving.get(1) ?? 0, r.after.get(1) ?? 0], [0, 0], '10 % の移動')
  }
  // 60 % の移動: 動かしている間 1〜2 回（細かいまま）。止まった画面が R の中心の近くなので、止まった後は頼まない（細かい計算を 2 回にしない）。
  // 画素ごとに描いている式は、動かしている間 0 回・止まった後 1 回（裏のメッシュ）
  {
    const f = new FlatCompute()
    f.onView(v0, false, items([{}, { gpu: true }]))
    const r = simulate(f, v0, shift(v0, 12), 60, items([{}, { gpu: true }]))
    const m = r.moving.get(1) ?? 0
    ok(m >= 1 && m <= 2, `60 % の移動で、動かしている間 ${m} 回`)
    check(r.after.get(1) ?? 0, 0, '60 % の移動で、止まった後')
    check(r.moving.get(2) ?? 0, 0, '画素ごとの式は動かしている間 0 回')
    check(r.after.get(2) ?? 0, 1, '画素ごとの式は止まった後 1 回')
    ok(!f.lastCoarse, '止まった後は細かい')
  }
  // 画面 3 つ分の移動: 止まった後、R が画面を含む
  {
    const f = new FlatCompute()
    f.onView(v0, false, items([{}]))
    const to = shift(v0, 60)
    simulate(f, v0, to, 120, items([{}]))
    ok(f.computed !== null && contains(f.computed, to), '3 画面の移動の後、R が画面を含む')
    near((f.computed!.x0 + f.computed!.x1) / 2, 60, 0.02)
  }
  // 100 倍の拡大: 動かしている間は R が画面の 3 倍を超えたときだけ（約 log(100/2)/log(2) ≈ 6 回まで）、止まったら 1 回
  {
    const f = new FlatCompute()
    f.onView(v0, false, items([{}]))
    const r = simulate(f, v0, scaleAround(v0, 0.01), 240, items([{}]))
    const m = r.moving.get(1) ?? 0
    ok(m >= 1 && m <= 7, `100 倍の拡大で、動かしている間 ${m} 回`)
    check(r.after.get(1) ?? 0, 1, '拡大の後')
    near((f.computed!.x1 - f.computed!.x0) / 0.2, 1.5, 0.04)
  }
  // 2 倍の拡大（R / 画面 = 3 で、ちょうど作り直さない）: 動かしている間 0 回、止まったら細かさが合わないので 1 回
  {
    const f = new FlatCompute()
    f.onView(v0, false, items([{}]))
    const r = simulate(f, v0, scaleAround(v0, 0.5), 30, items([{}]))
    check([r.moving.get(1) ?? 0, r.after.get(1) ?? 0], [0, 1], '2 倍の拡大')
  }
  // 100 倍の縮小: 毎回はみ出すので頼むが、止まったら 1 回で R が画面を含む
  {
    const f = new FlatCompute()
    f.onView(v0, false, items([{}]))
    const to = scaleAround(v0, 100)
    const r = simulate(f, v0, to, 240, items([{}]))
    ok((r.moving.get(1) ?? 0) >= 1, '縮小で頼む')
    check(r.after.get(1) ?? 0, 1, '縮小の後')
    ok(contains(f.computed!, to), '縮小の後、R が画面を含む')
  }
  // 動かしている間に R を作り直して止めたとき（検査の指摘: 前は止まると必ず全部の式を細かくもう一度頼み、重い陰関数で細かい計算が 2 回になっていた）
  {
    const list = items([{}, { gpu: true }, { image: true }])
    // (a) 止まった画面が R の中心の近く: R はそのまま。ふつうの式は頼まず、画素ごとの式（裏のメッシュ）と、はみ出した画像だけ
    const f = new FlatCompute()
    f.onView(v0, false, list)
    f.rectFor(3, true, v0, false)
    const moved = shift(v0, 12)
    const m = f.onView(moved, true, list)
    check([m.again, m.ids], [true, [1]], '動かしている間に R を作り直す（ふつうの式だけ）')
    const R = f.computed
    const a = f.onView(moved, false, list)
    check([a.again, a.ids], [true, [2, 3]], '止まったら、画素ごとの式と画像だけ')
    check(f.computed, R, 'R はそのまま')
    ok(!f.lastCoarse, '止まった後')
    f.rectFor(3, true, moved, false)
    check(f.onView(moved, false, list).ids, [], 'もう一度知らせても頼まない')
    // (b) R を作り直した後、R の中で中心から 15 % 以上ずらして止めた: R を作り直して全部の式
    const g = new FlatCompute()
    g.onView(v0, false, list)
    g.onView(moved, true, list)
    const far = shift(moved, 4)
    check(g.onView(far, true, list).again, false, 'R の中の移動では作り直さない')
    const b2 = g.onView(far, false, list)
    check([b2.again, b2.ids], [true, [1, 2, 3]], '中心から大きくずれて止めたら全部')
    check(g.computed, computeRect(far))
    // (c) R を作り直さない小さな移動の後: 画素ごとの式も頼まない（again も偽）
    const h = new FlatCompute()
    h.onView(v0, false, list)
    h.rectFor(3, true, v0, false)
    h.onView(shift(v0, 0.5), true, list)
    const c = h.onView(shift(v0, 0.5), false, list)
    check([c.again, c.ids], [false, [3]], '小さな移動は画像だけ（はみ出した分）')
  }
  // reset（2D をやめた・切り替えた）の後は R が無い
  fc.reset()
  check(fc.computed, null)
  check(fc.rectFor(1, false, v0, false), null, 'R が無ければ範囲も無い')
}

// ---- 画像の層（流れの絵）: 止まっているときは余白なし（R = 画面）、動かしている間は R ----
{
  const v0: Rect = { x0: -10, x1: 10, y0: -8, y1: 8 }
  const list = items([{ image: true }, {}])
  const fc = new FlatCompute()
  fc.onView(v0, false, list)
  // ふつうの式は R、画像の式は画面の範囲（幅の 1/64 以下の格子に外向きに丸める）
  check(fc.rectFor(2, false, v0, false), fc.computed)
  const img = fc.rectFor(1, true, v0, false)!
  check(img, imageRect(v0))
  ok(contains(img, v0), '画像の範囲が画面を含む')
  ok((img.x1 - img.x0) / (v0.x1 - v0.x0) <= 1 + 2 / 64 + 1e-9, '画像の範囲に余白が無い')
  // 少し（5 %）動かして止める: R は作り直さないが、画像は画面からはみ出したので頼み直す（端に空白を残さない）
  const v1 = shift(v0, 1)
  const r1 = fc.onView(v1, true, list)
  check(r1.ids, [], '動かしている間（R の中）')
  const r2 = fc.onView(v1, false, list)
  check([r2.again, r2.ids], [false, [1]], '止まったら画像だけ頼み直す')
  fc.rectFor(1, true, v1, false)
  check(fc.onView(v1, false, list).ids, [], '頼み直した後は何もしない')
  // 動かしている間は、R を作り直しても画像は頼まない（前の画像を残す。重いので止まってから細かく 1 回）。ふつうの式は頼む
  const v2 = shift(v0, 12)
  const r3 = fc.onView(v2, true, list)
  ok(r3.again && !r3.ids.includes(1) && r3.ids.includes(2), '動かしている間、R を作り直しても画像は頼まない')
  // 形が変わっている間（▶）に頼んだ画像（粗い）は R で頼む
  check(fc.rectFor(1, true, v2, true), fc.computed, '粗く頼む画像は R')
  ok(fc.onView(v2, false, list).ids.includes(1), '止まったら細かく頼み直す')
  // 拡大して止めたら（画面より 2 割以上広い画像）頼み直す
  fc.rectFor(1, true, v2, false)
  const r4 = fc.onView(scaleAround(v2, 0.8), false, list)
  ok(r4.ids.includes(1), '拡大して止めたら画像を頼み直す')
  // 消した式は忘れる
  fc.forget(1)
  ok(fc.onView(scaleAround(v2, 0.8), false, list).ids.includes(1), '忘れた画像は頼む')
}

// ---- 依頼に渡す範囲: 横・奥が R、縦は設定の箱（2.1） ----
check(planeDomain({ x0: -1, x1: 2, y0: -3, y1: 4 }, { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 }), {
  xmin: -1,
  xmax: 2,
  ymin: -3,
  ymax: 4,
  zmin: -6,
  zmax: 6,
})

// ---- 止まったときの細かさ（面積で重くなる種類は余白の分だけ上げる。上限あり。下げない） ----
check(marginResolution(150, 300), 225)
check(marginResolution(80, 160), 120)
check(marginResolution(250, 300), 300)
check(marginResolution(400, 300), 400)
check(marginResolution(100, 160), 150)
check(marginResolution(20, 300), 30)

// ---- 拡大・縮小の限度（zoomLimits）に収めた倍率。逆向きには動かさない ----
{
  const px = 1000
  // 原点の近く: そのまま
  near(clampZoom({ x0: -10, x1: 10, y0: -8, y1: 8 }, 0.5, px, [0, 0]), 0.5)
  near(clampZoom({ x0: -10, x1: 10, y0: -8, y1: 8 }, 2, px, [0, 0]), 2)
  // 原点の近くは深く拡大できる（1e-20 の幅でも、まだ 0.5 倍できる）
  near(clampZoom({ x0: -1e-20, x1: 1e-20, y0: -1e-20, y1: 1e-20 }, 0.5, px, [0, 0]), 0.5)
  // 中心 1000: 幅の下限は約 1.9。幅 4 を 0.25 倍にしようとしても、下限で止まる
  const v: Rect = { x0: 998, x1: 1002, y0: -1, y1: 1 }
  const f = clampZoom(v, 0.25, px, [1000, 0])
  const after = { x0: 1000 + (v.x0 - 1000) * f, x1: 1000 + (v.x1 - 1000) * f, y0: -f, y1: f }
  near(after.x1 - after.x0, zoomLimits(after, px).minWidth, 1e-3)
  ok(f > 0.25 && f < 1, `下限で止まる ${f}`)
  // もう下限より細かい所（遠くへ移動した後）: 拡大はしない（縮小に変えない）、縮小はできる
  const deep: Rect = { x0: 1000, x1: 1000.5, y0: 0, y1: 0.5 }
  check(clampZoom(deep, 0.5, px, [1000.25, 0.25]), 1)
  check(clampZoom(deep, 2, px, [1000.25, 0.25]), 2)
  // 縮小の上限（1e30）
  const huge: Rect = { x0: -4e29, x1: 4e29, y0: -4e29, y1: 4e29 }
  near(clampZoom(huge, 10, px, [0, 0]) * 8e29, 1e30, 1e-9)
}

// VW3: R を作ったときの画面の幅（ベクトル場の矢印の間隔の元）。R が変わらない間・同じ倍率の移動では変わらない
{
  const f = new FlatCompute()
  const items = (): ViewItem[] => [{ id: 1, gpu: false, image: false }]
  const v: Rect = { x0: -10, x1: 10, y0: -8, y1: 8 }
  check(f.viewWidth, null, 'まだ R が無い')
  f.onView(v, false, items)
  check(f.viewWidth, 20, '止まった画面の幅')
  // 余白の中の移動・少しの拡大（R を作り直さない）では変わらない
  f.onView(shift(v, 2), true, items)
  f.onView(scaleAround(v, 0.8), true, items)
  check(f.viewWidth, 20, 'R を作り直さない間は同じ')
  // はみ出す移動（同じ倍率）で R を作り直しても、幅は同じ
  f.onView(shift(v, 30), true, items)
  near(f.viewWidth ?? NaN, 20)
  // 拡大して止めると、その画面の幅
  f.onView(scaleAround(shift(v, 30), 0.25), false, items)
  near(f.viewWidth ?? NaN, 5)
  f.reset()
  check(f.viewWidth, null, 'reset で消える')
}

// D16（VW3 の後）: 何も無し = 目盛りも計算し直しも入、?view2d=0 = 両方前の動き。?view2d=1 は残っていても入
{
  check([view2dEnabled(''), view2dRecompute('')], [true, true], '既定: 両方入')
  check([view2dEnabled('?view2d=1'), view2dRecompute('?view2d=1')], [true, true], '?view2d=1: 両方入')
  check([view2dEnabled('?view2d=0'), view2dRecompute('?view2d=0')], [false, false], '?view2d=0: 両方切')
  check(view2dRecompute('?bench=1&set=view2d'), true, 'ほかの引数があっても入')
  check(view2dRecompute('?bench=1&view2d=0&set=view2d'), false, 'ほかの引数があっても 0 なら切')
}

console.log('flatCompute.test.ts: すべて成功')
