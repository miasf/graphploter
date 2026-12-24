// 点の集まりの濃さの図（views/densityGlow.ts）の、明るさの曲線と色。実行: npm test
import { densityColors, densityTone, strokeSegments } from './views/densityGlow.ts'

function ok(cond: boolean, what: string) {
  if (!cond) throw new Error(what)
}
const light = (c: readonly number[]) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]

ok(densityTone(0, 800) === 0, '点の無い所は 0')
ok(densityTone(800, 800) === 1 && densityTone(5000, 800) === 1, '1 点に集まった所は 1')
for (let d = 0.1; d < 400; d *= 1.5) ok(densityTone(1.5 * d, 800) > densityTone(d, 800), `濃いほど明るい（${d}）`)
// 1 画面の高さの半分に散らばった所（カオスの帯）が、消えずに見える
ok(densityTone(2, 800) > 0.3 && densityTone(2, 800) < 0.6, `帯の明るさ ${densityTone(2, 800)}`)

const blue = [0.18, 0.44, 0.7] as [number, number, number]
const paper = densityColors(blue, [0.97, 0.97, 0.95])
ok(light(paper[0]) > light(paper[1]) && light(paper[1]) > light(paper[2]), '明るい背景では、濃いほど暗い')
const night = densityColors(blue, [0.07, 0.08, 0.1])
ok(light(night[0]) < light(night[1]) && light(night[1]) < light(night[2]), '暗い背景では、濃いほど明るい')
const gray = densityColors([0.5, 0.5, 0.5], [1, 1, 1])
ok(gray.every((c) => Math.abs(c[0] - c[1]) < 1e-6 && Math.abs(c[1] - c[2]) < 1e-6), '灰色の行は灰色のまま')
for (const c of [...paper, ...night]) ok(c.every((v) => v >= 0 && v <= 1), `範囲の中 ${c}`)
// 折れ線は、切れ目をまたがない線分に分ける（始点・終点・両端の明るさ）
const cut = [...strokeSegments([0, 1, 0, 2, 3, 0, NaN, NaN, NaN, 4, 5, 0, 6, 7, 0, 8, 9, 0], [0.5, 0.25, 0, 1, 0.75, 0.125])]
ok(cut.join() === [0, 1, 0, 2, 3, 0, 0.5, 0.25, 4, 5, 0, 6, 7, 0, 1, 0.75, 6, 7, 0, 8, 9, 0, 0.75, 0.125].join(), `線分 ${cut}`)
console.log('densityGlow.test.ts: 通った')
