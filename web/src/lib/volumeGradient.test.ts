import { DataUtils } from 'three'
import { valueUnit, volumeGradient } from './volumeGradient.ts'

function check(ok: boolean, label: string) {
  if (!ok) throw Error(label)
}

const cube = Float32Array.from({ length: 27 }, (_, i) => i)
const packed = volumeGradient(cube, 3)!
check(packed.length === 108, '値と3方向の差分')
for (const i of [0, 13, 26]) {
  const factor = i === 13 ? 2 : 1
  const expected = [i, factor, factor * 3, factor * 9]
  check(expected.every((v, j) => DataUtils.fromHalfFloat(packed[4 * i + j]) === v), '中心と箱の端 ' + i)
}
const tiny = new Float32Array(8).fill(1)
tiny[0] = 1.0008
check(volumeGradient(tiny, 2)![1] === 0, '元の半精度で同値なら差はゼロ')
check(volumeGradient(new Float32Array(16), 2) === null, '複素数は補間後に絶対値を取る')
for (const v of [NaN, Infinity, -Infinity, 70000]) {
  cube[0] = v
  check(volumeGradient(cube, 3) === null, '未定義・範囲外 ' + v)
}
cube[0] = -60000
cube[2] = 60000
check(volumeGradient(cube, 3) === null, '差だけが半精度を超える')
// とても小さい・大きい値も、単位で割って渡せば、半精度の相対の誤差（切り捨てで 2⁻¹⁰）で戻る
for (const k of [1e-30, 1e-9, 1e6, 1e25]) {
  const v = Float32Array.from({ length: 27 }, (_, i) => k * (i + 1))
  const unit = valueUnit(v)
  const half = volumeGradient(v, 3, unit)!
  check(!!half && v.every((x, i) => Math.abs(DataUtils.fromHalfFloat(half[4 * i]) * unit - x) <= x / 1000), '単位 ' + k)
}
check(valueUnit(Float32Array.from([0.5, 3, NaN, 100])) === 1, 'ふつうの大きさはそのまま')
check(valueUnit(new Float32Array(9)) === 1, 'すべて 0')
console.log('volumeGradient: 成功')
