// 複素数の行の 3D の小窓（complexSurface.ts）のテスト。実行: npm test -- complexSurface
import { cellsOf, drop4, heightOf, heightRange, project, turn4, valueScale, type Vec4 } from './complexSurface.ts'
import type { Point } from './complexRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const n = 32
const grid = (f: (x: number, y: number) => Point | null) => Array.from({ length: (n + 1) ** 2 }, (_, k) => f(((k % (n + 1)) / n) * 4 - 2, (Math.floor(k / (n + 1)) / n) * 4 - 1.9375))
const square = (x: number, y: number): Point => [x * x - y * y, 2 * x * y]
const root = (x: number, y: number): Point => {
  const [r, a] = [Math.sqrt(Math.hypot(x, y)), Math.atan2(y, x) / 2]
  return [r * Math.cos(a), r * Math.sin(a)]
}
check('滑らかな関数は全部張る', cellsOf(grid(square), n, 'abs', 4).length, n * n)
// 分岐点 0 のすぐそばの 1 つは、どちらでもよい
check('平方根の切れ目（負の実軸の 16 個）は張らない', [16, 17].includes(n * n - cellsOf(grid(root), n, 'im', 1).length), true)
check('値の無い点のまわりは張らない', cellsOf(grid((x, y) => (x === 0 && y === 0.0625 ? null : [1, 0])), n, 'abs', 1).length, n * n - 4)
check('偏角の −π と π はつながない', cellsOf(grid((x, y) => [x, y]), n, 'arg', 100).length < n * n, true)
check('高さ', [heightOf([3, 4], 'abs'), heightOf([3, 4], 're'), heightOf([3, 4], 'im'), heightOf([-1, 0], 'arg')], [5, 3, 4, Math.PI])
check('高さの枠は極に引かれない', heightRange([...Array(99).fill(1), 1e9], 'abs'), [0, 1])
check('真上から見ると平面', project([0.5, 0.25, 0.9], 0, Math.PI / 2).slice(0, 2).map((v) => Number(v.toFixed(6))), [0.34, 0.17])
// 4 次元の回転: 0° は高さが実部、90° は虚部。角度 30° は手計算（cos 30° = √3/2）
const at4: Vec4 = [1, 2, 3, 4]
const three = (v: readonly number[]) => v.map((c) => Number(c.toFixed(6)))
check('uv 0°', turn4(at4, 'uv', 0), [1, 2, 3, 4])
check('uv 90° は高さが虚部', turn4(at4, 'uv', 90), [1, 2, 4, -3])
check('uv 30°', three(turn4(at4, 'uv', 30)), three([1, 2, (3 * Math.sqrt(3)) / 2 + 2, 2 * Math.sqrt(3) - 1.5]))
check('xu 90° は横が実部', turn4(at4, 'xu', 90), [3, 2, -1, 4])
check('丸ごと 90° は床が値、高さと隠れた軸が −z', turn4(at4, 'both', 90), [3, 4, -1, -2])
for (const p of ['uv', 'xu', 'yv', 'xv', 'yu', 'both'] as const) check(`${p} の回転で原点からの距離は同じ`, Number(Math.hypot(...turn4(at4, p, 37)).toFixed(9)), Number(Math.sqrt(30).toFixed(9)))
// 平方根の 2 枚 (z, w) と (z, −w) は、z = −1 で高さ（実部 0）が同じでも、隠れた軸（虚部 ±1）で離れている。90° 回すと高さが離れる
const [up, down] = [[-1, 0, 0, 1], [-1, 0, 0, -1]] as const
check('√ の 2 枚: 0° では同じ所', [drop4(turn4(up, 'uv', 0)), drop4(turn4(down, 'uv', 0))], [[-1, 0, 0], [-1, 0, 0]])
check('√ の 2 枚: 90° では別の高さ', [turn4(up, 'uv', 90)[2], turn4(down, 'uv', 90)[2]], [1, -1])
check('遠近: 隠れた軸の手前ほど大きい', [drop4([1, 1, 1, 1], true)[0], drop4([1, 1, 1, -1], true)[0]], [1.5, 0.75])
check('値の縮尺: 極があっても 9 割の値で決める', [valueScale([...Array(99).fill(1), 1e9]), valueScale([1, 2, 3, 4])], [1, 4])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('complexSurface: すべて成功')
