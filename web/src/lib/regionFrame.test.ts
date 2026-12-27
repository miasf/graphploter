// 画面に固定した範囲の文: 世界の見方で写した後の座標の式に置き換える
import { projectNd, type NdLens } from './ndFrame.ts'
import { screenText } from './regionFrame.ts'

let failures = 0
const check = (name: string, ok: boolean, got?: unknown) => {
  if (ok) return
  failures++
  console.log(`NG  ${name} ${JSON.stringify(got)}`)
}
const [c, s] = [Math.cos(0.7), Math.sin(0.7)]
const world = [[c, 0, 0, -s], [0, 1, 0, 0], [0, 0, 1, 0], [s, 0, 0, c]]
const run = (text: string, q: number[]) => new Function('x', 'y', 'z', 'w', `return ${text}`)(...q) as number
for (const distance of [0, 9]) {
  const l: NdLens = { world, axes: [0, 1, 2], depth: 3, distance, at: [0.5, 0, 0, 0.25] }
  const q = [1.3, -0.4, 2, -1.1]
  const p = projectNd(l, q)!
  for (const [k, name] of ['x', 'y', 'z'].entries()) check(`${name} は画面の座標（D=${distance}）`, Math.abs(run(screenText(name, l), q) - p[k]) < 1e-12, screenText(name, l))
}
const flat: NdLens = { world, axes: [0, 1, 2], depth: 3, distance: 0 }
check('関数の名前とスライダーはそのまま', /^exp\(\(.*\)\)<=ax\+x1$/.test(screenText('exp(x)<=ax+x1', flat)), screenText('exp(x)<=ax+x1', flat))
check('係数の付いた座標も', !/\dy/.test(screenText('2y<=1', flat)), screenText('2y<=1', flat))
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('regionFrame: すべて成功')
