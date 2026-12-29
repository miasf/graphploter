// 点線の模様の位置（lineDashes.ts）。端で大きく飛ぶ線でも、見えている所の長さの桁が残る
import { dashDistances } from './lineDashes.ts'

const failures: string[] = []
const period = 0.4
// y = 1 − e^{−x} を x = −28 から。短い線分の長さが、単精度で足した長さでは消える
const at = (k: number) => [-28 + k * 0.05, 1 - Math.exp(28 - k * 0.05), 0]
const ends = Array.from({ length: 1000 }, (_, k) => [...at(k), ...at(k + 1)]).flat()
const d = dashDistances(ends, period)
let whole = 0
for (let k = 0; k < 1000; k++) {
  const [a, b] = [at(k), at(k + 1)]
  const length = Math.hypot(b[0] - a[0], b[1] - a[1])
  if (k > 600) {
    if (Math.abs(d[2 * k + 1] - d[2 * k] - length) > 1e-5) failures.push(`線分 ${k}: 長さ ${length} が ${d[2 * k + 1] - d[2 * k]}`)
    if (d[2 * k] < 0 || d[2 * k] > period) failures.push(`線分 ${k}: 始まり ${d[2 * k]} が周期の外`)
    // 前の線分の終わりと、周期の余りでつながる
    const gap = Math.abs(d[2 * k] - (d[2 * k - 1] % period))
    if (Math.min(gap, period - gap) > 1e-4) failures.push(`線分 ${k}: 模様がつながらない（${gap}）`)
  }
  whole += length
}
if (whole < 1e11) failures.push('例の線が短すぎる')
if (dashDistances([], period).length !== 0) failures.push('空の線')
if (dashDistances([0, 0, 0, Infinity, 0, 0, 0, 0, 0, 1, 0, 0], period)[2] !== 0) failures.push('無限大の線分の後で、数でなくなる')
if (failures.length > 0) throw new Error(`${failures.length} 件失敗\n${failures.slice(0, 8).join('\n')}`)
console.log('ok lineDashes')
