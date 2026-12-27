// 押した点に重なっている元の点の文と探し方（ndFiber.ts）。計算エンジンの答えの形で、式の値は手で書いた関数から
import { along, ownSpace, search, sectionOf, tell, type NdOrigins, type Told } from './ndFiber.ts'
import { pairs } from './params.ts'

let bad = 0
const check = (name: string, ok: boolean, got?: unknown) => { if (!ok) { bad++; console.error('不合格:', name, got) } }
const unit = (n: number) => Array.from({ length: n }, (_, k) => [0, ...Array.from({ length: n }, (_, j) => (j === k ? 1 : 0))])
const at = (p: number[], more: Partial<NdOrigins['found'][0]> = {}) => ({ p, vars: [], touch: false, outside: false, ...more })
/** n 次元を、残りの座標に沿ってまっすぐ見た答え */
const plainView = (n: number, y: [number, number, number], more: Partial<NdOrigins>): NdOrigins => {
  const free = Array.from({ length: n - 3 }, (_, k) => k + 3)
  return { id: 1, y, base: [...y, ...free.map(() => 0)], dirs: free.map((f) => Array.from({ length: n }, (_, k) => (k === f ? 1 : 0))), free, rows: unit(n), front: null, near: 0.05, how: 'roots', cells: 0, op: '', names: [], found: [], ...more }
}
const run = (o: NdOrigins, f: (p: number[]) => number, half = 2): Told | null => {
  const it = search(o, [0, 1, 2], () => [-half, half], (id, ts) => {
    if (id !== 1) return new Float64Array(0)
    const n = o.free.length
    return Float64Array.from({ length: ts.length / n }, (_, k) => f(along(o, Array.from(ts.slice(n * k, n * k + n)))))
  })
  for (;;) { const r = it.next(); if (r.done) return r.value }
}
const square = (p: number[]) => p.reduce((s, v) => s + v * v, 0) - 1

// ---- 求め終えた答え ----
const two = tell(plainView(4, [0.8, 0, 0], { found: [at([0.8, 0, 0, 0.6]), at([0.8, 0, 0, -0.6])] }), [0, 1, 2])!
check('球面の 2 点', two.head === '重なっている元の点 2 つ' && two.items.map((i) => i.label).join() === 'w = 0.6,w = −0.6', two)
check('全部の座標も', two.items[1].detail === '(0.8, 0, 0, −0.6)', two.items[1])
const one = tell(plainView(4, [1, 0, 0], { found: [at([1, 0, 0, 0], { touch: true })] }), [0, 1, 2])!
check('縁は 1 つで、触れるだけ', one.head === '元の点は 1 つ' && one.items[0].detail.includes('触れるだけ'), one)
check('近似は「約」', tell(plainView(4, [1, 0, 0], { found: [at([1, 0, 0, Math.sqrt(3)])] }), [0, 1, 2])!.items[0].label === 'w = 約 1.73')
const close = tell(plainView(4, [1, 0, 0], { found: [at([1, 0, 0, 0.500001]), at([1, 0, 0, 0.5])] }), [0, 1, 2])!
check('近い 2 点の字が同じにならない', new Set(close.items.map((i) => i.label)).size === 2, close.items)
check('0 個でも「無い」と言わない', tell(plainView(4, [1, 0, 0], { how: 'grid', names: ['t'], cells: 2048 }), [0, 1, 2])!.head.includes('無いとは限らない'))
check('円柱は、w のどの値も', tell(plainView(4, [1, 0, 0], { how: 'whole' }), [0, 1, 2])!.head === 'w がどの値の点も、ここに重なる')
check('箱の外の印', tell(plainView(4, [0, 0, 0], { found: [at([0, 0, 0, 5], { outside: true })] }), [0, 1, 2])!.items[0].detail.includes('箱の外'))

// 媒介変数: 同じ点に来る値は 1 つの点にまとめ、見つけた数と探した細かさを言う
const curve = tell(plainView(4, [0, 0, 0], { how: 'grid', cells: 2048, names: ['t'], found: [at([0, 0, 0, 1], { vars: [[1.5], [7.75]] }), at([0, 0, 0, -1], { vars: [[4.5]] })] }), [0, 1, 2])!
check('媒介変数の値', curve.head === '重なっている元の点を 2 つ見つけた' && curve.items[0].detail.endsWith('t = 1.5 と 7.75') && curve.note.includes('2048 等分'), curve)
const once = tell(plainView(4, [0, 0, 0], { how: 'grid', cells: 2048, names: ['t'], found: [at([0, 0, 0, 1], { vars: [[1.5], [7.75]] })] }), [0, 1, 2])!
check('格子からの 1 点は「見つかった」', once.head.startsWith('見つかった元の点は 1 つ'), once.head)

// 世界を xw 90° 回して見る: 2 点の w は同じで、x が違う。名前は動く座標で
const side = tell({ ...plainView(4, [0, 0.8, 0], {}), base: [0, 0.8, 0, 0], dirs: [[1, 0, 0, 0]], free: [0], found: [at([0.6, 0.8, 0, 0]), at([-0.6, 0.8, 0, 0])] }, [0, 1, 2])!
check('違う座標で呼ぶ', side.items.map((i) => i.label).join() === 'x = 0.6,x = −0.6', side.items)
// 画面の 3 本が y, z, w なら、隠れた座標は x
check('軸の順', tell(plainView(4, [0, 0, 0], { found: [at([0.6, 1, 0, 0])] }), [1, 2, 3])!.items[0].label === 'x = 0.6')

// ---- 断面 ----
check('通る断面', JSON.stringify(sectionOf(plainView(5, [0, 0, 0], {}), [0, 1, 2], [1, 2, 3, 0.6, -0.8])) === '[{"k":3,"v":0.6},{"k":4,"v":-0.8}]')
// 行を中心 (1, 0, 0, 0) で xw 90° 回した行: x' = 1 − w、w' = x − 1
const rowTurned = { ...plainView(4, [0, 0, 0], {}), rows: [[1, 0, 0, 0, -1], [0, 0, 1, 0, 0], [0, 0, 0, 1, 0], [-1, 1, 0, 0, 0]] }
check('行を回していれば、回した後の座標', JSON.stringify(sectionOf(rowTurned, [0, 1, 2], [-0.6, 0, 0, -0.8])) === '[{"k":3,"v":-1.6}]', sectionOf(rowTurned, [0, 1, 2], [-0.6, 0, 0, -0.8]))

// ---- 値を聞いて探す ----
const wave = run(plainView(4, [0, 0, 0.5], { how: 'search', op: '=' }), (p) => p[2] - Math.cos(p[3]))!
check('z = cos w の z = 0.5 は w = ±π/3', wave.head === '見つかった元の点は 2 つ' && wave.items.map((i) => i.p[3]).every((w, k) => Math.abs(w - ((k ? -1 : 1) * Math.PI) / 3) < 1e-9), wave)
check('範囲と近似を言う', wave.note.includes('−2 〜 2') && wave.note.includes('近似'), wave.note)
const none = run(plainView(4, [0, 0, 3], { how: 'search', op: '=' }), (p) => p[2] - Math.cos(p[3]))!
check('見つからないとき', none.items.length === 0 && none.head.includes('無いとは限らない'), none)
const ball = run(plainView(4, [0.8, 0, 0], { how: 'search', op: '≤' }), square)!
check('球の中は区間', ball.head === '重なっている元の点は −0.6 ≤ w ≤ 0.6', ball)
// 透視（D = 4）の視点の後ろは探さない: 視点の後ろの根 w = 5 は、範囲 ±10 でも数えない
const eye = run({ ...plainView(4, [0, 0, 0], { how: 'search', op: '=' }), front: [0, 0, 0, 0, 0.25] }, (p) => (p[3] - 1) * (p[3] - 5), 10)!
check('視点の後ろ', eye.items.length === 1 && Math.abs(eye.items[0].p[3] - 1) < 1e-9, eye)

const ring = run(plainView(5, [0.8, 0, 0], { how: 'search', op: '=' }), square)!
check('5 次元の球面の内側は円（曲線）', ring.head === '重なっている元の点: (w, w₂) は曲線' && Math.abs(square(ring.items[0].p)) < 1e-9 && ring.note.includes('−0.6 〜 0.6'), ring)
const pole = run(plainView(5, [1, 0, 0], { how: 'search', op: '=' }), square)!
check('縁は、見つかった 1 点', pole.head.includes('見つかった (w, w₂) は 1 点') && Math.hypot(pole.items[0].p[3], pole.items[0].p[4]) < 1e-6, pole)
// 縁の点の座標が丸めでずれていても（|y|² = 1 + 2⁻⁵²）、触れる点を見つける
const rounded = run(plainView(5, [Math.sqrt(1 + 2 ** -52) + 2 ** -52, 0, 0], { how: 'search', op: '=' }), square)!
check('丸めのある縁', rounded.items.length === 1, rounded)
// 探しても見つからない形でも、押した断面の点はある
const lone = search(plainView(5, [0, 0, 0], { how: 'search', op: '=' }), [0, 1, 2], () => [-2, 2], (_, ts) => new Float64Array(ts.length / 2).fill(1), [0, 0, 0, 0.3, 0])
let last = lone.next()
while (!last.done) last = lone.next()
check('見つからなくても、今の断面の点は出す', last.value?.head === '見つかった元の点は 1 つ（今の断面の点）' && last.value.items[0].p.join() === '0,0,0,0.3,0', last.value)
check('答えの番号が古ければ答えない', run({ ...plainView(5, [0.8, 0, 0], { how: 'search', op: '=' }), id: 9 }, square) === null)

// ---- 見る次元で足した座標を外す ----
const wide = pairs(6)
const own = ownSpace({ dims: 6, slice: [0, 0, 0, 1, 2, 3], rotation: wide.map(([i, j]) => 10 * i + j), center: [1, 2, 3, 4, 5, 6] }, 4)
check('角は同じ座標の組のもの', own.dims === 4 && own.rotation.join() === pairs(5).map(([i, j]) => 10 * i + j).join() && own.slice.join() === '0,0,0,1' && own.center.join() === '1,2,3,4,5', own)

if (bad > 0) throw new Error(`${bad} 件失敗`)
console.log('ndFiber: 全部通過')
