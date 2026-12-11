// ジュリア集合の小窓（文書 3 の F4。juliaWindow.ts）の表示範囲・拡大縮小と、⚙ の保存（fractalStyle.ts）のテスト。実行: npm test
import { JULIA_COPIED, JULIA_DEFAULT_VIEW, JULIA_HALF_MAX, JULIA_HALF_MIN, juliaKey, juliaProgressive, juliaRange, juliaSize, zoomJuliaView } from './juliaWindow.ts'
import { savedFractal } from './fractalStyle.ts'
import { fractalMaterial, type FractalInfo } from './fractalMaterial.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}
const near = (a: number[], b: number[]) => a.length === b.length && a.every((v, i) => Math.abs(v - b[i]) < 1e-12)

// 大きさ（CSS px）: 既定 240 × 180、狭い画面 160 × 120（どちらも 4 : 3）
check('小窓の大きさ', juliaSize(false), { w: 240, h: 180 })
check('狭い画面の小窓の大きさ', juliaSize(true), { w: 160, h: 120 })
// 既定の表示範囲は [−2, 2] × [−1.5, 1.5]（縦は小窓の縦横の比）
check('既定の表示範囲', juliaRange(JULIA_DEFAULT_VIEW, 240, 180), [-2, 2, -1.5, 1.5])
check('狭い画面でも同じ範囲', juliaRange(JULIA_DEFAULT_VIEW, 160, 120), [-2, 2, -1.5, 1.5])
// 拡大縮小: カーソルの下の点は動かない
const zin = zoomJuliaView(JULIA_DEFAULT_VIEW, 0.5, 0.75, 0.5, 240, 180)
check('右寄りの点（x = 1）で 2 倍に拡大', near(juliaRange(zin, 240, 180), [-0.5, 1.5, -0.75, 0.75]), true)
const zout = zoomJuliaView(zin, 2, 0.5, 0.5, 240, 180)
check('真ん中で縮小（中心は動かない）', near(juliaRange(zout, 240, 180), [-1.5, 2.5, -1.5, 1.5]), true)
const corner = zoomJuliaView(JULIA_DEFAULT_VIEW, 0.1, 0, 0, 240, 180)
check('左下の角は動かない', near(juliaRange(corner, 240, 180).filter((_, i) => i % 2 === 0), [-2, -1.5]), true)
// 幅の上下限
let v = JULIA_DEFAULT_VIEW
for (let k = 0; k < 100; k++) v = zoomJuliaView(v, 0.5, 0.3, 0.6, 240, 180)
check('拡大の下限', v.half, JULIA_HALF_MIN)
for (let k = 0; k < 100; k++) v = zoomJuliaView(v, 2, 0.3, 0.6, 240, 180)
check('縮小の上限', v.half, JULIA_HALF_MAX)

// ⚙ の保存: 小窓の入り切り（入れたときだけ）と、固定した点 c（有限の数 2 つ）
check('保存: 小窓を出す', savedFractal({ julia: true }), { julia: true })
check('保存: 小窓を出さないのは既定', savedFractal({ julia: false }), undefined)
check('保存: 固定した c', savedFractal({ julia: true, juliaC: [-0.745, 0.113] }), { julia: true, juliaC: [-0.745, 0.113] })
check('保存: c がおかしければ落とす', savedFractal({ julia: true, juliaC: [NaN, 1] }), { julia: true })
check('保存: c が 2 つでなければ落とす', savedFractal({ juliaC: [1, 2, 3] }), undefined)
check('保存: c が文字なら落とす', savedFractal({ juliaC: ['1', 2] }), undefined)
check('保存: ほかの項目と一緒', savedFractal({ radius: 4, julia: true }), { radius: 4, julia: true })

// 小窓へ写す uniform は、元の行の材質（脱出時間・ニュートン法）に全部ある（F8 で段の数の uniform を uLevels にしたのに uSteps のままで、
// 小窓を描くたびに止まっていた。文書 3 の I2 のサンプルで見つけた）
const info = { glsl: '', maxIter: 10, radius: 2, degree: 2, params: [], values: [] } as unknown as FractalInfo
for (const kind of [undefined, 'newton'] as const) {
  const u = fractalMaterial({ ...info, kind } as FractalInfo).uniforms
  check(`写す uniform が材質にある（${kind ?? 'escape'}）`, JULIA_COPIED.filter((k) => !(k in u)), [])
}

// N が多い小窓は少しずつ描く（組 B2。本体の図と同じ N ≥ 50,000。浮動小数点のテクスチャに描けないときは今までの描き方）
check('少しずつ: N = 49,999 は今まで', juliaProgressive(49_999, true), false)
check('少しずつ: N = 50,000 から', juliaProgressive(50_000, true), true)
check('少しずつ: 描けないなら今まで', juliaProgressive(1_000_000, false), false)
// やり直す目印: c・N・R・次数・スライダーのどれかが変われば変わる
const k0 = juliaKey([-0.8, 0.156], 50_000, 256, 2, [1])
check('目印: 同じなら同じ', juliaKey([-0.8, 0.156], 50_000, 256, 2, [1]), k0)
for (const [name, k] of [
  ['c', juliaKey([-0.8, 0.157], 50_000, 256, 2, [1])],
  ['N', juliaKey([-0.8, 0.156], 50_001, 256, 2, [1])],
  ['R', juliaKey([-0.8, 0.156], 50_000, 4, 2, [1])],
  ['次数', juliaKey([-0.8, 0.156], 50_000, 256, 3, [1])],
  ['スライダー', juliaKey([-0.8, 0.156], 50_000, 256, 2, [2])],
] as const)
  check(`目印: ${name} が変われば変わる`, k !== k0, true)

if (failed > 0) throw new Error(`juliaWindow.test.ts: ${failed} 件が失敗`)
console.log('juliaWindow.test.ts: 全部通った')
