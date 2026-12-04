// sectionGraph.ts のテスト（文書 12 の IV7: 断面積 A(x) の小さなグラフ）。実行: npm test
import { SECTION_POINTS, fillArea, miniGraphShapes, sectionAt, sectionXs } from './sectionGraph.ts'

let failures = 0
function check(name: string, ok: boolean, detail = '') {
  if (!ok) {
    failures++
    console.log(`NG  ${name} ${detail}`)
  }
}

// 65 点（64 等分）。両端はちょうど a・b
{
  const xs = sectionXs(0, 1)
  check('点の数', xs.length === SECTION_POINTS && SECTION_POINTS === 65)
  check('両端', xs[0] === 0 && xs[64] === 1)
  check('等間隔', Math.abs(xs[32] - 0.5) < 1e-15 && Math.abs(xs[1] - 1 / 64) < 1e-15)
  const down = sectionXs(1, 0)
  check('下がる並び', down[0] === 1 && down[64] === 0 && down[1] < down[0])
}

// ∫_0^1 ∫_0^x xy dy dx: A(x) = x³/2。塗りの面積（台形）が途中までの積分 x₀⁴/8 と合う（x₀ = 1 で 1/8）
{
  const xs = sectionXs(0, 1)
  const ys = xs.map((x) => x ** 3 / 2)
  const full = fillArea(xs, ys, 1)
  check('塗りの面積 x₀ = 1 は 1/8', Math.abs(full - 0.125) < 1e-4, String(full))
  // 台形の誤差は h²/12 · ∫A″ ほど（h = 1/64）。点の間の x₀ も 1 次式で補う
  for (const at of [0, 0.3, 0.5, 0.77]) {
    const got = fillArea(xs, ys, at)
    check(`塗りの面積 x₀ = ${at}`, Math.abs(got - at ** 4 / 8) < 1e-4, `${got} ≠ ${at ** 4 / 8}`)
  }
  check('点の間の値', Math.abs((sectionAt(xs, ys, 0.5) ?? NaN) - 0.0625) < 1e-12)
  check('範囲の外は null', sectionAt(xs, ys, 1.5) === null)
  // 下の端から下へ（∫_1^0）: 符号が逆
  const down = sectionXs(1, 0)
  const back = fillArea(down, down.map((x) => x ** 3 / 2), 0)
  check('下がる並びは負', Math.abs(back + 0.125) < 1e-4, String(back))
}

// 長方形の上の x + y: A(x) = 2x + 2（1 次式なので台形がちょうど）
{
  const xs = sectionXs(0, 1)
  const got = fillArea(xs, xs.map((x) => 2 * x + 2), 0.5)
  check('1 次式はちょうど', Math.abs(got - 1.25) < 1e-12, String(got))
}

// 値の無い点（null）は足さず、折れ線を切る。まだ求めていない点ばかりでも落ちない
{
  const xs = sectionXs(0, 1, 5)
  const ys = [1, 1, null, 1, 1]
  check('null をはさむ区間は足さない', Math.abs(fillArea(xs, ys, 1) - 0.5) < 1e-12, String(fillArea(xs, ys, 1)))
  const g = miniGraphShapes(xs, ys, 0.9, 200, 72)
  check('折れ線は 2 本', (g.line.match(/M/g) ?? []).length === 2, g.line)
  check('塗りも 2 つ', (g.fill.match(/Z/g) ?? []).length === 2, g.fill)
  const empty = miniGraphShapes(xs, xs.map(() => null), 0.5, 200, 72)
  check('値が無ければ空', empty.line === '' && empty.fill === '' && empty.marker === null)
}

// 縦の範囲は値の最小〜最大に 0 を含める。点は今の x₀ の値（別に求めた値があればそれ）
{
  const xs = sectionXs(0, 1)
  const ys = xs.map((x) => x ** 3 / 2 + 1)
  const g = miniGraphShapes(xs, ys, 0.5, 260, 72, 6, 1.0625)
  check('縦の範囲に 0', g.lo === 0 && Math.abs(g.hi - 1.5) < 1e-12, `${g.lo} ${g.hi}`)
  check('0 の線は下の端', Math.abs(g.zeroY - 66) < 1e-9, String(g.zeroY))
  check('点の位置', g.marker !== null && Math.abs(g.marker.x - 130) < 1e-9 && Math.abs(g.marker.y - (6 + (1 - 1.0625 / 1.5) * 60)) < 1e-9, JSON.stringify(g.marker))
  check('縦の線', Math.abs(g.atX - 130) < 1e-9)
  const neg = miniGraphShapes(xs, xs.map((x) => -x), 1, 100, 72)
  check('負の値は 0 が上の端', neg.hi === 0 && Math.abs(neg.lo + 1) < 1e-12 && Math.abs(neg.zeroY - 4) < 1e-9)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('sectionGraph.ts: すべて成功')
