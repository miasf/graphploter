// 点のドラッグ（文書 6 の N4）のテスト: カーソルの下の点 → スライダー（欄）の値。npm test で実行する
import { alongValue, classHandle, complexValueAt, decodeHandles, fieldText, fixedNote, odeFieldHandle, valuesFor, type Handle, type Vec3 } from './dragPoints.ts'

function check(ok: boolean, what: string) {
  if (!ok) throw new Error(what)
}
const near = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol

/** パラメータ a を [lo, hi] で n 点動かした曲線の取っ手（計算エンジンの Along と同じ形） */
function along(f: (a: number) => Vec3, lo: number, hi: number, now: number, n = 256): Handle {
  const curve = new Float64Array(4 * n)
  for (let k = 0; k < n; k++) {
    const a = lo + ((hi - lo) * k) / (n - 1)
    curve.set([a, ...f(a)], 4 * k)
  }
  return { kind: 'along', param: 'a', at: f(now), curve }
}

// ---- 商の類の点（文書 27 の NQ4）----
{
  const names = new Set(['a', 'b'])
  const h = classHandle([1, 0, 0], [{ turn: 'a' }, { turn: 'b' }, null], names)
  check(h?.kind === 'class' && h.glued && h.names.join() === 'a,b', '貼った形の上の点')
  const g = classHandle([1, 0, 0], [null, { param: 'b' }, null], names)
  check(g?.kind === 'class' && !g.glued && g.names[0] === null && g.names[1] === 'b', '1 つだけ動く点')
  check(classHandle([0, 0, 0], [{ param: 'c' }, null, null], names) === null, '動かせないスライダーなら、つかめない')
  check(classHandle([0, 0, 0], [null, null, null], names) === null, 'スライダーが無ければ、つかめない')
}

// ---- 自由に動く点（D5 の (2)）----
{
  // A=(a,b) を (1.5, −0.5) に動かすと a = 1.5、b = −0.5
  const h: Handle = { kind: 'free', params: ['a', 'b'], at: [0.5, 0.25, 0], values: [0.5, 0.25], jacobian: [1, 0, 0, 1, 0, 0] }
  const v = valuesFor(h, [1.5, -0.5, 0], { a: 0.5, b: 0.25 }, 0.01)!
  check(near(v.a, 1.5, 1e-12) && near(v.b, -0.5, 1e-12), `A=(a,b): a = ${v.a}, b = ${v.b}`)
}
{
  // (a+1, 2b) なら a = 0.5、b = −0.25
  const h: Handle = { kind: 'free', params: ['a', 'b'], at: [1.5, 0.5, 0], values: [0.5, 0.25], jacobian: [1, 0, 0, 2, 0, 0] }
  const v = valuesFor(h, [1.5, -0.5, 0], { a: 0.5, b: 0.25 }, 0.01)!
  check(near(v.a, 0.5, 1e-12) && near(v.b, -0.25, 1e-12), `(a+1, 2b): a = ${v.a}, b = ${v.b}`)
}
{
  // 同じ向きにしか動かない点 (a + b, 0) でも値が出る（一番小さい動き）
  const h: Handle = { kind: 'free', params: ['a', 'b'], at: [0, 0, 0], values: [0, 0], jacobian: [1, 1, 0, 0, 0, 0] }
  const v = valuesFor(h, [1, 0, 0], {}, 0.01)!
  check(near(v.a + v.b, 1, 1e-6) && near(v.a, 0.5, 1e-6), `(a+b, 0): a = ${v.a}, b = ${v.b}`)
}

// ---- 曲線に沿って動く点（D5 の (1)）----
{
  // P=(cos a, sin a)（a ∈ [0, 2π]）を (−1, 0) に動かすと a = π（折れ線の補間で 10⁻²）
  const h = along((a) => [Math.cos(a), Math.sin(a), 0], 0, 2 * Math.PI, 1)
  const v = valuesFor(h, [-1, 0, 0], { a: 1 }, 0.01)!
  check(near(v.a, Math.PI, 1e-2), `P=(cos a, sin a): a = ${v.a}`)
}
{
  // 自分と交わる曲線 (sin 2a, sin 3a): a = π − 0.2 の点から a = π + 0.2 の点まで、原点（a = 0・2π の枝と交わる所）を通る線分の上を
  // 80 歩でまっすぐ動かしても、a が連続に変わる（1 回の動きで 1/8 周より大きく飛ばない）
  const f = (a: number): Vec3 => [Math.sin(2 * a), Math.sin(3 * a), 0]
  const h = along(f, 0, 2 * Math.PI, Math.PI - 0.2)
  const p0 = f(Math.PI - 0.2)
  const p1 = f(Math.PI + 0.2)
  let a = Math.PI - 0.2
  const pixel = 6 / 800
  for (let k = 1; k <= 80; k++) {
    const s = k / 80
    const p: Vec3 = [p0[0] + s * (p1[0] - p0[0]), p0[1] + s * (p1[1] - p0[1]), 0]
    const v = valuesFor(h, p, { a }, pixel)!
    check(Math.abs(v.a - a) < (2 * Math.PI) / 8, `交点で飛んだ: ${a} → ${v.a}（${k} 歩目）`)
    a = v.a
  }
  check(a > Math.PI && a < Math.PI + 0.3, `動かし終えた a = ${a}`)
}
{
  // 今の値の近くに無いほど離れた所へは、全体から一番近い点へ
  const h = along((a) => [Math.cos(a), Math.sin(a), 0], 0, 2 * Math.PI, 0.5)
  const v = alongValue((h as Extract<Handle, { kind: 'along' }>).curve, [0, -1, 0], 0.5, 0.01)!
  check(near(v, (3 * Math.PI) / 2, 1e-2), `遠くへ: a = ${v}`)
}
{
  // 線の切れ目（NaN）をまたいで補間しない: (1, 0.5) は切れ目の上（(1,0)–(1,1) は結ばない）
  const curve = Float64Array.from([0, 0, 0, 0, 1, 1, 0, 0, NaN, NaN, NaN, NaN, 2, 1, 1, 0, 3, 2, 1, 0])
  const v = alongValue(curve, [1, 0.5, 0], 1, 0.001)!
  check(v === 1 || v === 2, `切れ目: ${v}`)
}

// ---- 欄の取っ手（D5 の (3)）----
{
  // 2D の x′ = …, y′ = … の初期値の欄が数なら、欄を書き換える（表示範囲の幅の 10⁻³ の刻み）
  const h = odeFieldHandle(['x', 'y'], 't', ['1', '0.5'], '', 0, ['x', 'y'], true)!
  check(JSON.stringify(h) === JSON.stringify({ kind: 'field', at: [1, 0.5, 0], fields: ['init:0', 'init:1', null] }), `欄の取っ手 ${JSON.stringify(h)}`)
  const v = valuesFor(h, [0.1234, -0.98765, 0], {}, 0.01, 6)
  check(JSON.stringify(v) === JSON.stringify({ 'init:0': 0.123, 'init:1': -0.988 }), `欄の値 ${JSON.stringify(v)}`)
}
{
  // y′ = f(x, y) は (初期時刻, 初期値)。空の欄は既定の値（初期値 1、初期時刻は解いた値）
  const h = odeFieldHandle(['y'], 'x', [''], '', 0.5, ['x', 'y'], true)
  check(JSON.stringify(h) === JSON.stringify({ kind: 'field', at: [0.5, 1, 0], fields: ['t0', 'init:0', null] }), `1 本の形 ${JSON.stringify(h)}`)
}
{
  // 欄が式（パラメータ・リスト）なら取っ手なし。表示中の座標に対応する欄が足りなくても
  check(odeFieldHandle(['x', 'y'], 't', ['a', '1'], '', 0, ['x', 'y'], true) === null, 'パラメータの欄')
  check(odeFieldHandle(['x', 'y'], 't', ['[1,2]', '1'], '', 0, ['x', 'y'], true) === null, 'リストの欄')
  check(odeFieldHandle(['y'], 't', ['1'], '', 0, ['x', 'y'], true) === null, '欄が足りない')
}
check(fieldText(1.23456, 6) === '1.235' && fieldText(-0.0001, 6) === '0.000' && fieldText(123.456, 600) === '123.5', '欄に書く文字')

// ---- 計算エンジンの取っ手の列を読む ----
{
  const data = [1, 0.5, 0.25, 0, 2, 0, 1, 8, 0.5, 0.25, 1, 0, 0, 1, 0, 0, 0, 1, 2, 0, 1, 1, 8, 0, 1, 2, 0, 1, 1, 2, 0, 2, 0, 0, 0, 2, 0, 1, 0]
  const hs = decodeHandles(data, ['a', 'b'])
  check(hs.map((h) => h.kind).join() === 'free,along,fixed', `種類 ${hs.map((h) => h.kind).join()}`)
  const free = hs[0] as Extract<Handle, { kind: 'free' }>
  check(free.params.join() === 'a,b' && free.values.join() === '0.5,0.25' && free.jacobian.join() === '1,0,0,1,0,0', '自由の中身')
  const al = hs[1] as Extract<Handle, { kind: 'along' }>
  check(al.param === 'b' && al.at.join() === '1,2,0' && al.curve.length === 8, '曲線に沿っての中身')
  check(fixedNote(hs[2]) === '動かせません（a と b の両方を使う曲がった式のため）', '動かせない理由')
  check(fixedNote(hs[0]) === null, '動かせる点には理由なし')
}

// 複素数のスライダーの点（文書 3 の Y3 で見つけた）: カーソルの下の横・奥が実部・虚部。刻みにそろえる
{
  const v = complexValueAt([1.2999, -1.0004, 0], 0.1)!
  check(Math.abs(v[0] - 1.3) < 1e-12 && Math.abs(v[1] + 1) < 1e-12, `複素数の点: ${v}`)
  check(complexValueAt([NaN, 0, 0], 0.1) === null, '複素数の点: 読めない位置')
  check(valuesFor({ kind: 'complex', param: 'c', at: [0, 0, 0] }, [1, 1, 0], {}, 0.01) === null, '複素数の点は画面側で動かす')
}

console.log('dragPoints: ok')
