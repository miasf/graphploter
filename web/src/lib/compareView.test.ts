// 2 つの見方を並べて比べる（compareView.ts・comparePane.ts）。期待値は手計算。正しいものと、違うものを対で確かめる。実行: npm test -- compareView
import * as THREE from 'three'
import { aimRight, edgeAt, paneAt, paneLayout } from './comparePane.ts'
import { images, PoseMemory, rightFrom, rightPerspective, rightView, savedCompare, shownWith, swapPair, swapped, type CompareView, type CompareWith } from './compareView.ts'
import { wideLens } from './manyAxes.ts'
import { projectNd, type NdLens } from './ndFrame.ts'
import { placement, placePoint } from './ndPlace.ts'
import { enter, observedAxes, worldMatrix, type NdView } from './ndView.ts'

let bad = 0
const check = (name: string, ok: boolean, got?: unknown) => { if (!ok) { bad++; console.error('不合格:', name, JSON.stringify(got)) } }
const same = (name: string, got: unknown, want: unknown) => check(name, JSON.stringify(got) === JSON.stringify(want), got)
const near = (name: string, got: readonly number[] | null, want: readonly number[]) => check(name, !!got && got.length === want.length && got.every((v, k) => Math.abs(v - want[k]) < 1e-12), got)
const far = (name: string, got: readonly number[] | null, not: readonly number[]) => check(name, !!got && got.some((v, k) => Math.abs(v - not[k]) > 1e-3), got)
const space = { axes: [0, 1, 2] as [number, number, number] }
const c = (w: CompareWith, more: Partial<CompareView> = {}): CompareView => ({ v: 1, with: w, ...more })
const lens = (view: NdView, distance: number, size = view.n): NdLens => ({ world: worldMatrix(space, view, size), axes: space.axes, depth: observedAxes(space, view.n, view.depth)[3], distance, at: Array.from({ length: size }, (_, k) => view.eye?.[k] ?? 0) })

// ---- 窓の分け方 ----
{
  const wide = paneLayout(1002, 600, false, 0.5)
  same('横長は左右', wide.stacked, false)
  same('左の窓', wide.view[0], { x: 0, y: 0, w: 500, h: 600 })
  same('右の窓', wide.view[1], { x: 502, y: 0, w: 500, h: 600 })
  // 全体の縦横比 1.67 → 窓 500/600: 縦長なので、その分だけ視野を広げる
  same('左右の仕切りの線', edgeAt(wide, 1002, 600), 0.5)
  check('横に切れない分だけ広げる', Math.abs(wide.widen - 600 / 500) < 1e-12, wide.widen)
  const tall = paneLayout(390, 502, false, 0.5)
  same('縦長は上下', tall.stacked, true)
  same('下の窓', tall.view[1], { x: 0, y: 252, w: 390, h: 250 })
  // 全体 390/502 = 0.777 の分だけ遠くから見ている。窓は横長なので、その分だけ視野を狭める（図が窓いっぱいになる）
  check('上下に並べると、視野を狭める', Math.abs(tall.widen - 390 / 502) < 1e-12, tall.widen)
  // 上の欄 140 と下の帯 52 を空ける: (540 − 140 − 52 − 2) / 2 = 173
  const spared = paneLayout(390, 540, false, 0.5, [140, 52])
  same('上の欄を空けた上の窓', spared.view[0], { x: 0, y: 140, w: 390, h: 173 })
  same('下の帯を空けた下の窓', spared.view[1], { x: 0, y: 315, w: 390, h: 173 })
  same('仕切りの線は 2 つの間', edgeAt(spared, 390, 540), 314 / 540)
  same('低い画面では空けない', paneLayout(300, 380, false, 0.5, [140, 52]).view[0].y, 0)
  same('左右に並べるときは空けない', paneLayout(1002, 600, false, 0.5, [140, 52]).view, wide.view)
  // 仕切り: 図の写る所はどちらも全体（同じ視点のまま境目で替わる）
  const cut = paneLayout(1000, 600, true, 0.3)
  same('仕切りの左右は同じ所に写る', cut.view[0], cut.view[1])
  same('仕切りの左', cut.clip[0], { x: 0, y: 0, w: 300, h: 600 })
  same('仕切りの右', cut.clip[1], { x: 300, y: 0, w: 700, h: 600 })
  same('仕切りでは視野を変えない', cut.widen, 1)
  for (const [at, w] of [[-1, 0], [2, 1000]]) same(`端の外 ${at}`, paneLayout(1000, 600, true, at).clip[0].w, w)
  // 2 つの窓は重ならず、隙間も無い（0〜1 のどこでも）
  for (let k = 0; k <= 20; k++) { const l = paneLayout(777, 333, true, k / 20); check(`境目 ${k}`, l.clip[0].w + l.clip[1].w === 777 && l.clip[1].x === l.clip[0].w) }
  same('点のある窓', [paneAt(cut, 299, 10), paneAt(cut, 300, 10), paneAt(tall, 380, 100), paneAt(tall, 10, 300)], [0, 1, 0, 1])
}

// ---- 右のカメラ: 注視点の所で見える大きさ（距離 × tan）は同じ ----
{
  const target = new THREE.Vector3(1, 2, 3)
  const cam = () => { const k = new THREE.PerspectiveCamera(); k.position.set(1, 2 - 6, 3 + 8); k.lookAt(target); return k }
  const a = cam()
  aimRight(a, target, undefined, 0.4, 0.001)
  check('平行投影: 距離 10 × 0.4 / 0.001', Math.abs(a.position.distanceTo(target) - 4000) < 1e-6, a.position)
  check('向きは変わらない', a.quaternion.angleTo(cam().quaternion) < 1e-9)
  const b = cam()
  aimRight(b, target, 'top', 0.4, 0.4)
  near('上から: 注視点の真上 10', b.position.toArray(), [1, 2, 13])
  const up = new THREE.Vector3(0, 1, 0).applyQuaternion(b.quaternion)
  near('上から: 画面の上は y', up.toArray().map((v) => +v.toFixed(12)), [0, 1, 0])
  const d = cam()
  aimRight(d, target, 'side', 0.4, 0.4)
  near('横から: x の正の側から', d.position.toArray(), [11, 2, 3])
  const e = cam()
  aimRight(e, target, 'front', 0.4, 0.4)
  near('正面から: y の負の側から', e.position.toArray(), [1, -8, 3])
}

// ---- 右の窓の変換（教科書の式そのままの計算と比べる） ----
const v4 = { ...enter(4), turn: { '0.3': 30 } } as NdView
const D = 6
const p = [1, 2, -1, 2]
{
  // 左: xw を 30° 回した透視。回転の向きは worldMatrix の決まり。奥行き a = W₃·p、像は v / (1 − a/D)
  const L = lens(v4, D)
  const row = (m: readonly (readonly number[])[], k: number, q: readonly number[]) => m[k].reduce((s, w, j) => s + w * q[j], 0)
  const by = (m: readonly (readonly number[])[], q: readonly number[], dist: number) => [0, 1, 2].map((k) => row(m, k, q) / (dist ? 1 - row(m, 3, q) / dist : 1))
  near('左の像は定義の式と同じ', projectNd(L, p), by(L.world, p, D))
  // 透視なし: 落とすだけ
  const flat = rightView(c('look'), v4, false)
  same('透視なし', flat.look, 'keep')
  const c30 = Math.cos(Math.PI / 6), s30 = 0.5
  const R = lens(flat.view, 0)
  const plain = projectNd(R, p)!
  near('透視なしの像: y, z は元のまま', plain.slice(1), [2, -1])
  check('透視なしの x は cos30·1 ∓ sin30·2', Math.min(Math.abs(plain[0] - (c30 - 2 * s30)), Math.abs(plain[0] - (c30 + 2 * s30))) < 1e-12, plain)
  far('透視なしは左の像とは違う', plain, projectNd(L, p)!)
  // 前の回転: 回す前（0°）の透視。a = w = 2、倍率 1/(1 − 2/6) = 3/2
  const before = rightView(c('before'), v4, false)
  near('前の回転（回していない）', projectNd(lens(before.view, D), p), [1.5, 3, -1.5])
  near('前の回転（xy を 90°）の y と z', projectNd(lens(rightView(c('before', { turn: { '1.2': 90 } }), v4, false).view, 0), p)!.slice(0, 1), [1])
  // 視点も前のもの: w を 1 だけ動かしていたら、a = 2 − 1 = 1、倍率 6/5
  near('前の回転は視点も戻す', projectNd(lens(rightView(c('before', { eye: { '3': 1 } }), v4, false).view, D), p), [1.2, 2.4, -1.2])
  // 覚えた向き: 視点は使わない
  same('覚えた向き', rightView(c('saved', { turn: { '0.1': 45 }, name: 'a' }), { ...v4, eye: { '3': 1 } }, false).view.turn, { '0.1': 45 })
  same('覚えた向きは視点を戻す', rightView(c('saved', { turn: { '0.1': 45 } }), { ...v4, eye: { '3': 1 } }, false).view.eye, undefined)
  // 計測している間の右は、元の見方
  same('計測の反対', rightView(c('flat'), v4, true).look, 'lens')
  same('計測していなければ外す', rightView(c('flat'), v4, false).look, 'keep')
  same('上からは、隠れた座標の扱いを変えない', [rightView(c('top'), v4, false).look, rightView(c('top'), v4, true).look], ['lens', 'keep'])
}

// ---- 軸の入れ替え: 点の 2 つの座標を入れ替えてから、同じ変換で写したもの ----
{
  const L = lens(v4, D)
  const trade = (q: readonly number[], i: number, j: number) => q.map((v, k) => (k === i ? q[j] : k === j ? q[i] : v))
  for (const [i, j] of [[0, 3], [1, 2], [2, 3]]) {
    near(`軸 ${i}⇄${j}`, projectNd(swapped(L, i, j), p), projectNd(L, trade(p, i, j))!)
    near(`軸 ${i}⇄${j} を 2 回で元`, projectNd(swapped(swapped(L, i, j), i, j), p), projectNd(L, p)!)
    far(`軸 ${i}⇄${j} は元と違う`, projectNd(swapped(L, i, j), p), projectNd(L, p)!)
  }
  // 視点を動かしていても（基準点も一緒に入れ替わる）
  const E = lens({ ...v4, eye: { '3': 0.5, '1': -1 } }, D)
  near('視点つきの入れ替え', projectNd(swapped(E, 1, 3), p), projectNd({ ...E, at: E.at }, trade(p, 1, 3))!.map((_, k) => {
    const q = trade(p, 1, 3), at = E.at!
    const r = (n: number) => q.reduce((s, v, m) => s + E.world[n][m] * (v - at[m]), 0)
    return r(k) / (1 - r(3) / D)
  }))
  // 5 次元・名前の違う座標でも同じ
  const v5 = { ...enter(5), turn: { '1.4': 70, '0.3': -20 } } as NdView
  const q5 = [1, -1, 0.5, 2, -0.25]
  near('5 次元 y⇄w₂', projectNd(swapped(lens(v5, 9), 1, 4), q5), projectNd(lens(v5, 9), trade(q5, 1, 4))!)
  // 断面の図（w = 1.5 の面）: 断面の点を元の空間の点に直してから写したものと同じ
  const slice = [0, 0, 0, 1.5]
  const S = swapped(L, 0, 3)
  near('断面の図も同じ変換', placePoint(placement(S, slice), 1, 2, -1), projectNd(S, [1, 2, -1, 1.5])!)
  far('断面の値を忘れると違う', placePoint(placement(S, slice), 1, 2, -1), projectNd(S, [1, 2, -1, 0])!)
  same('入れ替えの既定は、画面の横と奥行き', swapPair(c('swap'), space, enter(4)), [0, 3])
  same('奥行きを替えていれば、その軸', swapPair(c('swap'), space, { ...enter(5), depth: 4 }), [0, 4])
  same('見ている空間に無い軸は使わない', swapPair(c('swap', { swap: [1, 6] }), space, enter(5)), [0, 3])
  // 100 次元: 画面の軸・奥行きを替えていれば、それを使う。変換の行は使う 4 本だけでも、入れ替えは同じ
  const many = { ...enter(100), many: { axes: [4, 9, 2] as [number, number, number], depth: 50 } } as NdView
  same('100 次元の既定', swapPair(c('swap'), space, many), [4, 50])
  const M = wideLens(space, { ...many, turn: { '4.50': 25 } }, 20)
  const far100 = Array.from({ length: 100 }, (_, k) => Math.sin(k + 1))
  near('100 次元の入れ替え', projectNd(swapped(M, 4, 50), far100), projectNd(M, trade(far100, 4, 50))!)
  near('100 次元: 画面に出ていない軸と', projectNd(swapped(M, 9, 77), far100), projectNd(M, trade(far100, 9, 77))!)
  same('選んだ軸', swapPair(c('swap', { swap: [1, 2] }), space, enter(5)), [1, 2])
}

// ---- 選んだ点: 左で重なる 2 点が、右で分かれる ----
{
  const flat = lens(enter(4), 0)
  const two = [[1, 0, 0, 1], [1, 0, 0, -1]]
  same('透視なしでは重なる', images(flat, two), [[1, 0, 0], [1, 0, 0]])
  const apart = images(lens(enter(4), 4), two)
  near('透視では 4/3 倍と', apart[0], [4 / 3, 0, 0])
  near('4/5 倍に分かれる', apart[1], [4 / 5, 0, 0])
  same('視点の後ろの点は抜く', images(lens(enter(4), 4), [[1, 0, 0, 5]]), [])
  near('足りない座標は 0', images(lens(enter(4), 4), [[1, 2, 3]])[0], [1, 2, 3])
}

// ---- 遠近感 ----
same('3D: 外す', rightPerspective(c('flat'), undefined, false, 0.41), 0)
same('3D: 計測中なら、付けた側', rightPerspective(c('flat'), undefined, true, 0.3), 0.3)
same('3D: もともと 0 なら標準を付ける', rightPerspective(c('flat'), undefined, false, 0), 0.41)
same('上からは左と同じ強さ', [rightPerspective(c('top'), undefined, false, 0.3), rightPerspective(c('top'), undefined, true, 0.3)], [0.3, 0])
same('4D の透視だけのとき: 画面の遠近感は付けない', rightPerspective(c('flat'), enter(4), false, 0), 0)
same('4D の「透視なし」は、画面の遠近感を変えない', rightPerspective(c('look'), enter(4), false, 0.41), 0.41)
same('3D に戻すと、4D だけの選びは遠近感なしに', [shownWith(c('swap'), undefined), shownWith(c('top'), undefined), shownWith(c('swap'), enter(4))], ['flat', 'top', 'swap'])
same('向き', [rightFrom(c('front')), rightFrom(c('swap'))], ['front', undefined])

// ---- 前の回転: 1 回の操作の前 ----
{
  const m = new PoseMemory()
  check('初めの変化は覚える', m.note({ turn: { '0.3': 10 } }))
  check('同じ操作の続きは覚えない', !m.note({ turn: { '0.3': 11 } }))
  same('操作の前', m.before, { turn: { '0.3': 10 } })
  m.next()
  check('次の操作', m.note({ turn: { '0.3': 40 }, eye: { '3': 1 } }))
  same('次の操作の前', m.before, { turn: { '0.3': 40 }, eye: { '3': 1 } })
}

// ---- 保存・共有リンク ----
{
  const full: CompareView = { v: 1, with: 'swap', wipe: true, at: 0.25, swap: [0, 3] }
  same('そのまま戻る', savedCompare(JSON.parse(JSON.stringify(full))), full)
  const b: CompareView = { v: 1, with: 'before', turn: { '0.3': 30 }, eye: { '3': 0.5 } }
  same('前の回転も戻る', savedCompare(JSON.parse(JSON.stringify(b))), b)
  for (const [name, raw] of Object.entries({ 無し: undefined, 文字: 'top', 知らない版: { v: 2, with: 'top' }, 知らない見方: { v: 1, with: 'mirror' }, 見方なし: { v: 1 } })) same(`読めないもの: ${name}`, savedCompare(raw), undefined)
  same('壊れた項目だけ落とす', savedCompare({ v: 1, with: 'top', at: 3, swap: [1, 1], turn: { x: 3, '0.1': 'a' }, eye: 4, wipe: 'yes' }), { v: 1, with: 'top' })
}

if (bad) throw new Error(`${bad} 個の不合格`)
console.log('compareView: すべて成功')
