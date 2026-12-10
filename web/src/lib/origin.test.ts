// origin.ts のテスト（文書 3 の K0。頂点を送る基準点）。core/src/origin.rs の決まりと同じ値になること
// - ふつうの表示範囲（中心が幅の 10³ 倍まで）は 0
// - 遠い中心は 10^(⌈log₁₀ w⌉ + 1) の倍数に丸めた値（core の tests/relative_origin.rs と同じ例）
// - 2D は縦が 0
import { axisOrigin, chooseOrigin, isZeroOrigin } from './origin.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}

ok(axisOrigin(-10, 10) === 0, 'ふつうの範囲は 0')
ok(axisOrigin(999.5, 1000.5) === 0, '中心 1000・幅 1 は 0（ちょうど 10³ 倍）')
ok(axisOrigin(1000 - 0.5e-3, 1000 + 0.5e-3) === 1000, '中心 1000・幅 10⁻³ は 1000')
ok(axisOrigin(1e6 - 5e-4, 1e6 + 5e-4) === 1e6, '中心 10⁶・幅 10⁻³ は 10⁶')
ok(axisOrigin(-1e6 - 5e-4, -1e6 + 5e-4) === -1e6, '負の中心')
ok(axisOrigin(1234.5, 1234.75) === 1230, '10 の倍数に丸める（幅 0.25 → q = 10）')
ok(axisOrigin(-98765.4321 - 5e-5, -98765.4321 + 5e-5) === -98765.43, '幅が 10⁻⁴ を少し超える → q = 10⁻²')
ok(axisOrigin(NaN, 1) === 0 && axisOrigin(1e6, 1e6) === 0 && axisOrigin(0, Infinity) === 0, '幅 0・有限でない範囲は 0')
const flat = chooseOrigin({ xmin: 1e6, xmax: 1e6 + 1e-3, ymin: -1, ymax: 1, zmin: 1e6, zmax: 1e6 + 1e-3 }, true)
ok(flat[0] === 1e6 && flat[1] === 0 && flat[2] === 0, `2D は縦が 0: ${flat}`)
const deep = chooseOrigin({ xmin: 1e6 - 5e-4, xmax: 1e6 + 5e-4, ymin: -1e6 - 5e-4, ymax: -1e6 + 5e-4, zmin: 1e6 - 5e-4, zmax: 1e6 + 5e-4 }, false)
ok(deep[0] === 1e6 && deep[1] === -1e6 && deep[2] === 1e6, `3D は 3 つとも: ${deep}`)
ok(isZeroOrigin(chooseOrigin({ xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -10, zmax: 10 }, false)), '既定の範囲は 0')
ok(isZeroOrigin(undefined) && isZeroOrigin([0, 0, 0]) && !isZeroOrigin([0, 0, 1]), 'isZeroOrigin')

console.log('origin.test.ts: 基準点の決まりが計算エンジンと同じ')
