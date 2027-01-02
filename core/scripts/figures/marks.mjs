// 図の点検のうち、値の塗り・矢印・数列・分布・媒介変数・極座標と球座標・高校の幾何・印（注目する点）の行を作る（答えの分かる自分の式）。
//
//   node --experimental-strip-types --no-warnings core/scripts/figures/marks.mjs <出力.tsv> [種類の一部]
//   node --experimental-strip-types --no-warnings core/scripts/figures/marks.mjs <出力.tsv> random [種] [行の数]   決まりから作る式（答えは、この台本の計算か、式の別の書き方）
//
// 欄は row_digest の 7 つと、8 つ目の設定と正しい形（書き方は core/examples/figure_check/kinds.rs・marks.rs の頭）
import { writeFileSync } from 'node:fs'
import { autoCoord, autoRadius, defaultAngleRange } from '../../../web/src/lib/coords.ts'

const [out, only = '', seed = '1', count = '300'] = process.argv.slice(2)
if (!out) throw Error('使い方: marks.mjs <出力.tsv> [種類の一部]')
const SEP = '␞'
const lines = []
const counts = new Map()

/** 1 行。opt: half・xy・flat・dims・params・defs・set（設定）・title */
const add = (kind, src, truth = [], opt = {}) => {
  const h = opt.half ?? 5
  const view = [...(opt.xy ?? [-h, h, -h, h]), ...(opt.z ?? [-h, h])].join(',')
  const n = (counts.get(kind) ?? 0) + 1
  counts.set(kind, n)
  const name = `${kind}:${n} ${opt.title ?? src}`.slice(0, 90)
  lines.push([name, opt.dims ?? 3, opt.flat === false ? 0 : 1, view, (opt.params ?? []).join(SEP), (opt.defs ?? [src]).join(SEP), src, [...(opt.set ?? []), ...truth].join(SEP)].join('\t'))
}
/** 数は小数で書く（1e-7 の e は、自然対数の底と読まれる） */
const plain = (v) => (typeof v === 'number' && !Number.isInteger(v) ? v.toFixed(15) : v)
const line = (a, b, ...c) => `line=${[a, b, ...c].map(plain).join(';')}`
const dot = (...p) => `dots=${p.map(plain).join(';')}`
const arrow = (...p) => `arrow=${p.join(';')}`
const ints = (a, b) => Array.from({ length: b - a + 1 }, (_, k) => a + k)
const seg = (a, b) => line(0, 1, `${a[0]}+(${b[0]}-(${a[0]}))t`, `${a[1]}+(${b[1]}-(${a[1]}))t`)

// ───────── 値の塗り ─────────

function paints() {
  // 2D の z = f(x, y)（表示範囲 ±2）の値と、同じ値の別の書き方
  const list = [
    ['x+y', 'y+x'], ['x^2+y^2', 'x x+y y'], ['x y', '((x+y)^2-(x-y)^2)/4'], ['x^2-y^2', '(x-y)(x+y)'], ['sin(x)cos(y)', '(sin(x+y)+sin(x-y))/2'], ['e^(-x^2-y^2)', '1/e^(x^2+y^2)'], ['1/(1+x^2+y^2)', '(1+x x+y y)^(-1)'],
    ['sqrt(x^2+y^2)', 'abs(x+i y)'], ['abs(x)+abs(y)', 'max(x,-x)+max(y,-y)'], ['max(x,y)', '(x+y+abs(x-y))/2'], ['min(x,y)', '(x+y-abs(x-y))/2'], ['x^3-3x y^2', 'x(x^2-3y^2)'], ['x', 'x'], ['y^2', 'y y'], ['x^2', 'x x'], ['cosh(x)', '(e^(x)+e^(-x))/2'],
    ['x e^(-x^2-y^2)', 'x/e^(x^2+y^2)'], ['sin(x y)', 'sin(y x)'], ['cos(x+y)', 'cos(x)cos(y)-sin(x)sin(y)'], ['tanh(x-y)', '1-2/(1+e^(2(x-y)))'], ['(x^2-1)^2+y^2', 'x^4-2x^2+1+y^2'], ['ln(1+x^2+y^2)', '-ln(1/(1+x^2+y^2))'],
    ['x^2+2x y+y^2', '(x+y)^2'], ['sqrt(4-x^2)', '(4-x^2)^(1/2)'], ['1000x', '1000x'], ['0.001x y', 'x y/1000'], ['x^2+y^2-4', 'x^2+y^2-2^2'], ['-x^2-y^2', '-(x^2+y^2)'], ['abs(x-y)', 'sqrt((x-y)^2)'], ['sin(x)^2', '(1-cos(2x))/2'],
    ['arctan(y)', 'arctan(y)'], ['x^4+y^4', '(x^2+y^2)^2-2x^2 y^2'],
  ]
  for (const [f, g] of list) add('値の塗り', `z=${f}`, [`paint=${g}`], { half: 2, z: [-1e6, 1e6] })
  for (const [f, g] of [list[1], list[3], list[4], list[9]]) add('値の塗り', `z=${f}`, [`paint=${g}`], { xy: [3, 3.02, -1, -0.98], z: [-1e6, 1e6] })
  for (const [f, g] of [list[2], list[5], list[6], list[21]]) add('値の塗り', `z=${f}`, [`paint=${g}`], { half: 50, z: [-1e6, 1e6] })
  add('値の塗り', 'z=a x+b y', ['paint=2x-3y'], { half: 2, z: [-1e6, 1e6], params: ['a=2', 'b=-3'] })
  add('値の塗り', 'z=f(x,y)', ['paint=x^2 y'], { half: 2, z: [-1e6, 1e6], defs: ['f(x,y)=x^2y', 'z=f(x,y)'] })
  // 3 変数の関数: 2D は断面 z = 0 の値。色の範囲は、設定の箱の全体の値の 1 %〜99 %
  for (const [f, g] of [['x+y+z', 'x+y'], ['x y z', '0'], ['x^2+y^2+z^2', 'x^2+y^2'], ['e^(-x^2-y^2-z^2)', 'e^(-x^2-y^2)'], ['x y+z', 'x y']]) add('値の塗り', f, [`tint=${g}`], { half: 2 })
}

// ───────── ベクトル・行列・線型写像 ─────────

function vectors() {
  const two = [
    ['(2,1)', [2, 1]], ['(-1,3)', [-1, 3]], ['(0,-2)', [0, -2]], ['(3,0)', [3, 0]], ['(1/2,-3/4)', [0.5, -0.75]], ['(sqrt(2),-sqrt(3))', ['sqrt(2)', '-sqrt(3)']], ['(cos(1),sin(1))', ['cos(1)', 'sin(1)']],
    ['(1,2)+(2,-1)', [3, 1]], ['(1,2)-(2,-1)', [-1, 3]], ['2(1,2)', [2, 4]], ['-(1,2)', [-1, -2]], ['3(1,0)+2(0,1)', [3, 2]], ['(1,2)/2', [0.5, 1]], ['(3,4)/abs((3,4))', [0.6, 0.8]],
  ]
  for (const [f, v] of two) add('ベクトル', `{vec_a}=${f}`, [arrow(...v)], { defs: [`{vec_a}=${f}`] })
  const ab = ['{vec_a}=(3,1)', '{vec_b}=(1,2)']
  for (const [f, v] of [['{vec_a}+{vec_b}', [4, 3]], ['{vec_a}-{vec_b}', [2, -1]], ['2{vec_a}-3{vec_b}', [3, -4]], ['({vec_a}+{vec_b})/2', [2, 1.5]], ['(({vec_a}*{vec_b})/({vec_b}*{vec_b})){vec_b}', [1, 2]], ['{vec_a}-(({vec_a}*{vec_b})/({vec_b}*{vec_b})){vec_b}', [2, -1]], ['-{vec_b}', [-1, -2]], ['{vec_a}/@norm({vec_a})', ['3/sqrt(10)', '1/sqrt(10)']], ['({vec_a}+2{vec_b})/3', ['5/3', '5/3']]])
    add('ベクトル', `{vec_c}=${f}`, [arrow(...v)], { defs: [...ab, `{vec_c}=${f}`] })
  for (const [f, v] of [['(1,2,3)', [1, 2, 3]], ['(0,0,-2)', [0, 0, -2]], ['(1,0,0)×(0,1,0)', [0, 0, 1]], ['(1,2,3)×(2,0,1)', [2, 5, -4]], ['(1,1,1)-(0,2,1)', [1, -1, 0]], ['(-1,-2,2)/3', ['-1/3', '-2/3', '2/3']]]) add('ベクトル', `{vec_a}=${f}`, [arrow(...v)], { flat: false })
  // 行列の列
  for (const [m, ...c] of [['⟦1,0;0,1⟧', [1, 0], [0, 1]], ['⟦2,1;0,3⟧', [2, 0], [1, 3]], ['⟦0,-1;1,0⟧', [0, 1], [-1, 0]], ['⟦1,2;3,4⟧', [1, 3], [2, 4]], ['⟦1,2;2,4⟧', [1, 2], [2, 4]], ['⟦cos(0.5),-sin(0.5);sin(0.5),cos(0.5)⟧', ['cos(0.5)', 'sin(0.5)'], ['-sin(0.5)', 'cos(0.5)']], ['⟦1,0,2;0,1,-1⟧', [1, 0], [0, 1], [2, -1]], ['⟦2,1;1,1⟧⟦1,1;0,1⟧', [2, 1], [3, 2]], ['⟦2,1;1,1⟧^(-1)', [1, -1], [-1, 2]], ['⟦1,2;3,4⟧^(T)', [1, 2], [3, 4]], ['2⟦1,0;0,-1⟧', [2, 0], [0, -2]]])
    add('行列', `A=${m}`, c.map((v) => arrow(...v)), {})
  for (const [m, ...c] of [['⟦1,0,0;0,2,0;0,0,3⟧', [1, 0, 0], [0, 2, 0], [0, 0, 3]], ['⟦1,2,0;0,1,1;1,0,1⟧', [1, 0, 1], [2, 1, 0], [0, 1, 1]], ['⟦1,0;0,1;1,1⟧', [1, 0, 1], [0, 1, 1]]]) add('行列', `A=${m}`, c.map((v) => arrow(...v)), { flat: false })
  const maps = [
    ['⟦2,0;0,1⟧', [2, 0, 0, 1]], ['⟦1,1;0,1⟧', [1, 1, 0, 1]], ['⟦0,-1;1,0⟧', [0, -1, 1, 0]], ['⟦1,2;2,1⟧', [1, 2, 2, 1]], ['⟦1,2;2,4⟧', [1, 2, 2, 4]], ['⟦0,0;0,0⟧', [0, 0, 0, 0]], ['⟦1,1;0,1⟧⟦0,-1;1,0⟧', [1, -1, 1, 0]], ['⟦0,-1;1,0⟧⟦1,1;0,1⟧', [0, -1, 1, 1]], ['⟦2,1;1,1⟧^(-1)', [1, -1, -1, 2]], ['⟦1,1;0,1⟧^(3)', [1, 3, 0, 1]], ['⟦1,2;3,4⟧^(T)', [1, 3, 2, 4]], ['-⟦1,0;0,1⟧', [-1, 0, 0, -1]], ['⟦cos(1),-sin(1);sin(1),cos(1)⟧', ['cos(1)', '-sin(1)', 'sin(1)', 'cos(1)']],
  ]
  for (const [m, [a, b, c, d]] of maps) add('線型写像', `@linear(${m})`, [`map=${a};${b};0;${c};${d};0;0;0;1`])
  add('線型写像', '@linear(A)', ['map=2;3;0;1;-1;0;0;0;1'], { params: ['k=3'], defs: ['A=⟦2,k;1,-1⟧', '@linear(A)'] })
  add('線型写像', '@linear(A B)', ['map=3;1;0;1;1;0;0;0;1'], { defs: ['A=⟦2,1;1,0⟧', 'B=⟦1,1;1,-1⟧', '@linear(A B)'] })
  add('線型写像', '@linear(⟦1,0,2;0,1,0;0,0,1⟧)', ['map=1;0;2;0;1;0;0;0;1'], { flat: false })
}

// ───────── 数列と級数の点 ─────────

function sequences() {
  const view = { xy: [-0.5, 20.5, -5, 5] }
  const n = ints(0, 20)
  const dots = (f, from = 0) => n.filter((k) => k >= from).map((k) => [k, f(k)]).filter((p) => Number.isFinite(p[1]) && Math.abs(p[1]) < 1e6).map((p) => dot(p[0], p[1].toFixed(12)))
  const sum = (a, b, f) => ints(a, b).reduce((s, k) => s + f(k), 0)
  const fact = (k) => (k < 2 ? 1 : k * fact(k - 1))
  const prod = (a, b, f) => ints(a, b).reduce((s, k) => s * f(k), 1)
  for (const [src, f, from] of [
    ['S_(n)=@sum(k,1,n) ((1)/(2^(k)))', (m) => 1 - 2 ** -m], ['S_(n)=@sum(k,0,n) ((1)/(k!))', (m) => sum(0, m, (k) => 1 / fact(k))], ['S_(n)=@sum(k,1,n) (((-1)^(k+1))/(k))', (m) => sum(1, m, (k) => (-1) ** (k + 1) / k)], ['S_(n)=@sum(k,1,n) ((1)/(k(k+1)))', (m) => 1 - 1 / (m + 1)],
    ['S_(n)=@sum(k,1,n) ((1)/(k))- ln(n)', (m) => sum(1, m, (k) => 1 / k) - Math.log(m), 1], ['S_(n)=@sum(k,0,n) (0.8)^(k)', (m) => (1 - 0.8 ** (m + 1)) / 0.2], ['P_(n)=@prod(k,1,n) (1-((1)/((k+1)^(2))))', (m) => prod(1, m, (k) => 1 - 1 / (k + 1) ** 2)], ['P_(n)=@prod(k,1,n) ((2k)/(2k+1))', (m) => prod(1, m, (k) => (2 * k) / (2 * k + 1))],
    ['S_(n)=@sum(k,1,n) ((sin(k))/(k))', (m) => sum(1, m, (k) => Math.sin(k) / k)], ['S_(n)=4@sum(k,0,n) (((-1)^(k))/(2k+1))', (m) => 4 * sum(0, m, (k) => (-1) ** k / (2 * k + 1))], ['a_(n)=@sum(k,n,2n) ((1)/(k+1))', (m) => sum(m, 2 * m, (k) => 1 / (k + 1))], ['a_(n)=((n!)/(n^(n)))', (m) => fact(m) / m ** m],
    ['a_(n)=((n^(2)+1)/(2n^(2)-n+3))', (m) => (m * m + 1) / (2 * m * m - m + 3)], ['a_(n)=(1-((1)/(n)))^(n)', (m) => (1 - 1 / m) ** m, 1], ['a_(n)= sqrt(n+1)- sqrt(n)', (m) => Math.sqrt(m + 1) - Math.sqrt(m)], ['a_(n)=n sin(((1)/(n)))', (m) => m * Math.sin(1 / m), 1], ['a_(n)=((2n+1)/(n-4))', (m) => (2 * m + 1) / (m - 4)], ['a_(n)=ln(n-2)', (m) => Math.log(m - 2), 3],
    ['a_(n)= max(3-n,0)', (m) => Math.max(3 - m, 0)], ['a_(n)=2cos(((2pi n)/(5)))', (m) => 2 * Math.cos((2 * Math.PI * m) / 5)], ['a_(n)= ceil(((n)/(3)))-2', (m) => Math.ceil(m / 3) - 2], ['a_(n)=(-1)^(floor(((n)/(2))))', (m) => (-1) ** Math.floor(m / 2)], ['a_(n)=((3^(n)-2^(n))/(3^(n)+2^(n)))', (m) => (3 ** m - 2 ** m) / (3 ** m + 2 ** m)], ['a_(n)=@cases(n, n<=3; 4-((n)/(5)))', (m) => (m <= 3 ? m : 4 - m / 5)],
  ]) add('数列', src, dots(f, from ?? 0), view)
  // ずっと遠くの番号・拡大した所
  add('数列', 'a_(n)=sin(n)', ints(1000, 1020).map((k) => dot(k, Math.sin(k).toFixed(12))), { xy: [999.5, 1020.5, -2, 2] })
  add('数列', 'a_(n)=((1)/(n))', ints(50, 99).map((k) => dot(k, (1 / k).toFixed(12))), { xy: [49.5, 99.5, 0, 0.03] })
  const iterate = (first, x, f) => { const v = []; for (let k = first; k <= 20; k++) { v.push(dot(k, x.toFixed(12))); x = f(x, k) } return v }
  for (const [src, init, list] of [
    ['a_(n+1)=2a_(n)-3', 'a_1=3', iterate(1, 3, (x) => 2 * x - 3)], ['a_(n+1)=((a_(n))/(1+a_(n)))', 'a_1=2', iterate(1, 2, (x) => x / (1 + x))], ['a_(n+1)=-0.9a_(n)', 'a_0=4', iterate(0, 4, (x) => -0.9 * x)], ['a_(n+1)=((n)/(n+1))a_(n)', 'a_1=4', iterate(1, 4, (x, k) => (k / (k + 1)) * x)], ['a_(n+1)=3.9a_(n)(1-a_(n))', 'a_0=0.2', iterate(0, 0.2, (x) => 3.9 * x * (1 - x))], ['a_(n+1)=a_(n)+(-1)^(n)', 'a_0=0', iterate(0, 0, (x, k) => x + (-1) ** k)],
    ['a_(n+1)= sin(a_(n))', 'a_1=3', iterate(1, 3, Math.sin)], ['a_(n)=((a_(n-1)+3)/(2))', 'a_0=-4', iterate(0, -4, (x) => (x + 3) / 2)],
  ]) add('数列', src, list, { ...view, params: [init], defs: [src] })
  add('数列', 'a_(n+2)=a_(n+1)-a_(n)', ints(0, 20).map((k) => dot(k, [1, 2, 1, -1, -2, -1][k % 6])), { ...view, params: ['a_0=1', 'a_1=2'], defs: ['a_(n+2)=a_(n+1)-a_(n)'] })
  add('数列', 'a_(n+2)=((a_(n+1)+a_(n))/(2))', ints(0, 20).map((k) => dot(k, ((8 - 8 * (-0.5) ** k) / 3).toFixed(12))), { ...view, params: ['a_0=0', 'a_1=4'], defs: ['a_(n+2)=((a_(n+1)+a_(n))/(2))'] })
  // 点の集合として書いた数列・部分和
  add('数列', '⦃(n,((n)/(n+1)))∣n∈ℕ,n<=20⦄', ints(1, 20).map((k) => dot(k, k / (k + 1))), view)
  add('数列', '⦃(k,nCr(6,k)/10)∣k∈ℤ,0<=k,k<=6⦄', ints(0, 6).map((k) => dot(k, [1, 6, 15, 20, 15, 6, 1][k] / 10)), view)
}

// ───────── 確率の分布 ─────────

function chances() {
  const view = (a, b, top = 1.2) => ({ xy: [a, b, -0.1, top] })
  const gauss = (m, s) => `e^(-(t-${m})^2/(2*${s}^2))/(${s}sqrt(2pi))`
  // 密度の式の曲線
  for (const [src, truth, v] of [
    ['y=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))', [line(-5, 5, 't', gauss(0, 1))], view(-5, 5, 0.6)], ['y=((1)/(0.1 sqrt(2 pi)))e^(-((x^(2))/(0.02)))', [line(-2, 2, 't', gauss(0, 0.1))], view(-2, 2, 5)], ['y=@cases(2e^(-2x), x>=0; 0)', [line(-1, -1e-9, 't', 0), line(0, 4, 't', '2e^(-2t)')], view(-1, 4, 2.3)],
    ['y=@cases(((1)/(2)), 1<=x<=3; 0)', [line(-1, 0.999999, 't', 0), line(1, 3, 't', 0.5), line(3.000001, 5, 't', 0)], view(-1, 5)], ['y=@cases(x, 0<=x<1; 2-x, 1<=x<2; 0)', [line(-1, 0, 't', 0), line(0, 2, 't', '1-abs(t-1)'), line(2, 3, 't', 0)], view(-1, 3)], ['y=6x(1-x), 0<=x<=1', [line(0, 1, 't', '6t(1-t)')], view(-0.5, 1.5, 2)],
    ['y=((1)/(pi sqrt(x(1-x)))), 0<x<1', [line(1e-7, 0.9999999, 't', '1/(pi sqrt(t(1-t)))')], view(-0.5, 1.5, 4)], ['y=((1)/(pi (1+x^(2))))', [line(-5, 5, 't', '1/(pi(1+t^2))')], view(-5, 5, 0.5)], ['y=((1)/(2))e^(-abs(x))', [line(-5, 5, 't', 'e^(-sqrt(t^2))/2')], view(-5, 5, 0.6)],
  ]) add('分布', src, truth, v)
  // 分布関数: 段の開いた端・閉じた端
  for (const [src, truth, v, pois] of [
    ['y=((floor(x))/(6)), 0<=x<7', ints(0, 6).map((k) => line(k, k + 0.9999999, 't', k / 6)), view(-1, 8)], ['y=@cases(0, x<0; 1-e^(-x))', [line(-2, 0, 't', 0), line(0, 5, 't', '1-e^(-t)')], view(-2, 5)], ['y=((1)/(2))+((1)/(pi)) arctan(x)', [line(-5, 5, 't', '1/2+arctan(t)/pi')], view(-5, 5)], ['y= min(max(x,0),1)', [line(-2, 0, 't', 0), line(0, 1, 't', 't'), line(1, 3, 't', 1)], view(-2, 3)],
    ['y=@cases(0, x<0; 1/2, x<1; 1)', [line(-2, -1e-7, 't', 0), line(0, 0.9999999, 't', 0.5), line(1, 3, 't', 1)], view(-2, 3)],
  ]) add('分布', src, truth, v, pois)
  // 二項・ポアソン・幾何の確率（棒の先の点）
  const fact = (k) => (k < 2 ? 1 : k * fact(k - 1))
  const nCr = (n, k) => fact(n) / fact(k) / fact(n - k)
  add('分布', '⦃(k,nCr(10,k)0.3^(k)0.7^(10-k))∣k∈ℤ,0<=k,k<=10⦄', ints(0, 10).map((k) => dot(k, nCr(10, k) * 0.3 ** k * 0.7 ** (10 - k))), view(-1, 11, 0.4))
  add('分布', '⦃(k,((3^(k))/(k!))e^(-3))∣k∈ℤ,0<=k,k<=10⦄', ints(0, 10).map((k) => dot(k, (3 ** k / fact(k)) * Math.exp(-3))), view(-1, 11, 0.4))
  // 乱数の行: 標本の図に重ねる、正確な密度と確率・分布関数
  const x = (law, truth, v, set = []) => add('分布', `X∼${law}`, truth, { ...v, defs: [`X∼${law}`], set })
  x('N(0,1)', [`layer=密度;-5;5;t;${gauss(0, 1)}`], view(-4, 4, 0.6))
  x('N(1,4)', [`layer=密度;-7;9;t;${gauss(1, 2)}`], view(-6, 8, 0.4))
  x('U(0,2)', ['layer=密度;-2;4;t;floor((sign(t)+sign(2-t))/2)/2'], view(-1, 3))
  x(' {Exp} (2)', ['layer=密度;-2;5;t;(1+sign(t+0.000000001))/2 2e^(-2t)'], view(-1, 4, 2.3))
  x(' {Bin} (6,0.5)', ints(1, 5).map((k) => `spots=確率;${k};${nCr(6, k) / 64}`), view(-1, 7, 0.5))
  x(' {Po} (2)', ints(0, 5).map((k) => `spots=確率;${k};${(2 ** k / fact(k)) * Math.exp(-2)}`), view(-1, 9, 0.5))
  x(' {Geom} (0.5)', ints(1, 4).map((k) => `spots=確率;${k};${0.5 ** k}`), view(-1, 9, 0.7))
  x(' {chi} ^(2)(4)', ['layer=密度;-2;13;t;max(t,0) e^(-t/2)/4'], view(-1, 12, 0.3))
  x(' {Beta} (2,2)', ['layer=密度;-1;2;t;max(6t(1-t),0)'], view(-0.5, 1.5, 2))
  x(' {Gamma} (2,1)', ['layer=密度;-2;9;t;max(t,0) e^(-t)'], view(-1, 8, 0.6))
  // 乱数の確率を x の関数として
  for (const [law, f, v] of [['N(0,1)', '(1+erf(t/sqrt(2)))/2', view(-4, 4)], ['U(0,2)', 'min(max(t/2,0),1)', view(-1, 3)], [' {Exp} (1)', 'max(1-e^(-t),0)', view(-1, 5)], ['N(1,4)', '(1+erf((t-1)/(2sqrt(2))))/2', view(-6, 8)]]) {
    add('分布', 'y=@prob(@cases(1,X<=x;0))', [line(v.xy[0], v.xy[1], 't', f)], { ...v, title: `P(X<=x) ${law}`, defs: [`X∼${law}`, 'y=@prob(@cases(1,X<=x;0))'] })
  }
  for (const [law, steps, v] of [[' {Bin} (3,0.5)', [[-1, 0, 0], [0, 1, 1 / 8], [1, 2, 4 / 8], [2, 3, 7 / 8], [3, 5, 1]], view(-1, 4)], [' {Geom} (0.5)', [[-1, 1, 0], [1, 2, 0.5], [2, 3, 0.75], [3, 4, 0.875], [4, 5, 0.9375]], view(-1, 4)], [' {Po} (1)', [[-1, 0, 0], [0, 1, Math.exp(-1)], [1, 2, 2 * Math.exp(-1)], [2, 3, 2.5 * Math.exp(-1)], [3, 4, (8 / 3) * Math.exp(-1)]], view(-1, 3)]]) {
    add('分布', 'y=@prob(@cases(1,X<=x;0))', steps.map(([a, b, h]) => line(a, b - 1e-7, 't', h)), { ...v, title: `P(X<=x) ${law}`, defs: [`X∼${law}`, 'y=@prob(@cases(1,X<=x;0))'] })
  }
}

// ───────── 媒介変数の曲線と曲面 ─────────

function traced() {
  const t = (a, b) => ({ set: [`range=t;${a};${b}`] })
  for (const [src, a, b, x, y, opt] of [
    ['(cos(t),sin(t))', 0, '2pi', 'cos(t)', 'sin(t)'], ['(3cos(t),2sin(t))', 0, '2pi', '3cos(t)', '2sin(t)'], ['(t-sin(t),1-cos(t))', -5, 5, 't-sin(t)', '1-cos(t)'], ['(cos(t)^(3),sin(t)^(3))', 0, '2pi', '(3cos(t)+cos(3t))/4', '(3sin(t)-sin(3t))/4'], ['(t^(2),t^(3))', -2, 2, 't^2', 't^3'], ['(t^(3)-3t,t^(2)-2)', -3, 3, 't(t^2-3)', 't^2-2'],
    ['(sin(3t),sin(2t))', 0, '2pi', 'sin(3t)', '2sin(t)cos(t)'], ['(sin(5t),cos(4t))', 0, '2pi', 'sin(5t)', 'cos(4t)'], ['(e^(t)/10 cos(3t),e^(t)/10 sin(3t))', 0, 4, 'e^(t)cos(3t)/10', 'e^(t)sin(3t)/10'], ['(1/t,t)', -5, 5, '1/t', 't'], ['(tan(t),1/cos(t))', 0, '2pi', 'sin(t)/cos(t)', '1/cos(t)'], ['(2t/(1+t^(2)),(1-t^(2))/(1+t^(2)))', -50, 50, '2t/(1+t^2)', '(1-t^2)/(1+t^2)'],
    ['(floor(t),t)', -3, 3, 'floor(t)', 't', 'steps'], ['(abs(t),t)', -4, 4, 'sqrt(t^2)', 't'], ['(t,abs(abs(t)-1))', -4, 4, 't', 'abs(abs(t)-1)'], ['(sqrt(t),t)', -1, 4, 'sqrt(t)', 't'], ['(ln(t),t)', 0, 5, 'ln(t)', 't'], ['(t,t sin(1/t))', -1, 1, 't', 't sin(1/t)'], ['(2+t,1-2t)', -3, 3, '2+t', '1-2t'],
    ['(cos(t)(1+cos(t)),sin(t)(1+cos(t)))', 0, '2pi', 'cos(t)+cos(t)^2', 'sin(t)+sin(t)cos(t)'], ['(3t/(1+t^(3)),3t^(2)/(1+t^(3)))', -20, 20, '3t/(1+t^3)', '3t^2/(1+t^3)'], ['(cos(t)+cos(20t)/5,sin(t)+sin(20t)/5)', 0, '2pi', 'cos(t)+cos(20t)/5', 'sin(t)+sin(20t)/5'], ['(t,@cases(1,t>0;-1))', -3, 3, 't', 'sign(t)', 'steps'],
  ]) if (opt !== 'steps') add('媒介曲線', src, [line(a, b, x, y)], t(a, b))
  add('媒介曲線', '(floor(t),t)', ints(-3, 2).map((k) => line(k, k + 0.9999999, k, 't')), t(-3, 2.9999999))
  add('媒介曲線', '(t,@cases(1,t>0;-1))', [line(-3, 0, 't', -1), line(1e-7, 3, 't', 1)], t(-3, 3))
  add('媒介曲線', '(a cos(t),b sin(t))', [line(0, '2pi', '3cos(t)', 'sin(t)')], { ...t(0, '2pi'), params: ['a=3', 'b=1'] })
  add('媒介曲線', '(cos(t)+[0,1,2],sin(t))', [0, 1, 2].map((k) => line(0, '2pi', `cos(t)+${k}`, 'sin(t)')), t(0, '2pi'))
  add('媒介曲線', '(t,t^(2))', [line(0.999, 1.001, 't', 't^2')], { ...t(0.999, 1.001), xy: [0.999, 1.001, 0.998, 1.002] })
  for (const [src, a, b, x, y, z] of [['(cos(t),sin(t),t/3)', -9, 9, 'cos(t)', 'sin(t)', 't/3'], ['(t,t^(2),t^(3))', -1.5, 1.5, 't', 't^2', 't^3'], ['((2+cos(3t))cos(2t),(2+cos(3t))sin(2t),sin(3t))', 0, '2pi', '(2+cos(3t))cos(2t)', '(2+cos(3t))sin(2t)', 'sin(3t)'], ['(sin(t),sin(t)cos(t),cos(t)^(2))', 0, '2pi', 'sin(t)', 'sin(2t)/2', '(1+cos(2t))/2'], ['(1/t,t,0)', -4, 4, '1/t', 't', '0'], ['(t,0,sqrt(t))', -1, 4, 't', '0', 'sqrt(t)']]) add('媒介曲線', src, [line(a, b, x, y, z)], { ...t(a, b), flat: false })
  const uv = (a, b, c, d) => ({ flat: false, half: 3, set: [`range=u;${a};${b}`, `range=v;${c};${d}`] })
  for (const [src, r, x, y, z] of [
    ['(cos(u)sin(v),sin(u)sin(v),cos(v))', [0, '2pi', 0, 'pi'], 'cos(u)sin(v)', 'sin(u)sin(v)', 'cos(v)'], ['((2+cos(v))cos(u),(2+cos(v))sin(u),sin(v))', [0, '2pi', 0, '2pi'], '(2+cos(v))cos(u)', '(2+cos(v))sin(u)', 'sin(v)'], ['(u,v,u v)', [-1, 1, -1, 1], 'u', 'v', 'u v'], ['(v cos(u),v sin(u),u/3)', [-6, 6, -1, 1], 'v cos(u)', 'v sin(u)', 'u/3'], ['(u cos(v),u sin(v),u)', [-2, 2, 0, '2pi'], 'u cos(v)', 'u sin(v)', 'u'],
    ['((1+v/2 cos(u/2))cos(u),(1+v/2 cos(u/2))sin(u),v/2 sin(u/2))', [0, '2pi', -1, 1], '(1+v cos(u/2)/2)cos(u)', '(1+v cos(u/2)/2)sin(u)', 'v sin(u/2)/2'], ['(u,v,1/u)', [-2, 2, -1, 1], 'u', 'v', '1/u'], ['(u,v,sqrt(1-u^(2)-v^(2)))', [-1.5, 1.5, -1.5, 1.5], 'u', 'v', 'sqrt(1-u^2-v^2)'], ['(u^(2),u v,v^(2))', [-1, 1, -1, 1], 'u^2', 'u v', 'v^2'], ['(cosh(v)cos(u),cosh(v)sin(u),v)', [0, '2pi', -1, 1], 'cosh(v)cos(u)', 'cosh(v)sin(u)', 'v'], ['(cos(u),v,sin(2u))', [0, '2pi', -1, 1], 'cos(u)', 'v', '2sin(u)cos(u)'],
  ]) add('媒介曲面', src, [`face=${r.join(';')};${x};${y};${z}`], uv(...r))
}

// ───────── 極座標・球座標 ─────────

const reaches = (v) => Number(Math.hypot(v, v).toFixed(6))
/** 画面の自動の座標系（web/src/lib/coords.ts）と同じ座標系・作る範囲を付けて足す */
function coordinate(kind, src, truth, opt = {}) {
  const flat = opt.flat !== false
  const h = opt.half ?? 5
  const defined = new Set((opt.params ?? []).map((p) => p.split('=')[0]))
  const auto = autoCoord(src, flat, defined)
  if (!auto) throw Error(`座標系にならない: ${src}`)
  const number = (s) => Number(eval(String(s).replaceAll('\\pi', '*Math.PI').replace(/^(-?)\*/, '$11*').replaceAll('pi', 'Math.PI').replace(/(\d)\s*Math/g, '$1*Math')))
  const ranges = auto.names.map((n, k) => {
    if (n === 'z') return [-h, h]
    if (k === 0) return autoRadius(auto.kind, [[-h, h], [-h, h], [-h, h]], auto.signedRadius).map(Number)
    const d = defaultAngleRange(src, n)
    return [number(auto.written[n]?.lo ?? d[0]), number(auto.written[n]?.hi ?? d[1])]
  })
  add(kind, src, truth, { ...opt, set: [`coord=${auto.map};${auto.names.join(',')};${ranges.flat().join(';')}`, ...(opt.set ?? [])] })
}

function polars() {
  const turn = (r, a = 0, b = '2pi') => [line(a, b, `(${r})cos(t)`, `(${r})sin(t)`)]
  for (const [src, r, a, b] of [
    ['r=2', '2'], ['r=1+cos(theta)', '1+cos(t)'], ['r=1+2cos(theta)', '1+2cos(t)'], ['r=2cos(theta)', '2cos(t)'], ['r=3sin(theta)', '3sin(t)'], ['r=3sin(3theta)', '3sin(3t)'], ['r=3cos(2theta)', '3cos(2t)'], ['r=4sin(5theta)', '4sin(5t)'], ['r=((theta)/(5))', 't/5', 0, '12pi'], ['r=e^(((theta)/(10)))', 'e^(t/10)', 0, '12pi'], ['r=((1)/(1+cos(theta)))', '1/(1+cos(t))'], ['r=((2)/(1+0.5cos(theta)))', '2/(1+cos(t)/2)'], ['r=((3)/(1-2cos(theta)))', '3/(1-2cos(t))'],
    ['r=((1)/(cos(theta)))', '1/cos(t)'], ['r=((2)/(sin(theta)))', '2/sin(t)'], ['r=abs(2cos(2theta))', '2sqrt(cos(2t)^2)'], ['r=-2', '-2'], ['r=2+sin(8theta)', '2+sin(8t)'], ['r=1+2sin(theta), 0<=theta<=pi', '1+2sin(t)', 0, 'pi'], ['r=theta, 0<=theta<=pi', 't', 0, 'pi'], ['r=sqrt(4cos(2theta))', '2sqrt(cos(2t))'], ['r=2tan(theta)', '2tan(t)'], ['r=((1)/(theta))', '1/t', 1e-9, '12pi'], ['r=3, 0<=theta<=pi/2', '3', 0, 'pi/2'], ['r=4sin(theta)cos(theta)', '2sin(2t)'],
  ]) coordinate('極座標', src, turn(r, a, b))
  coordinate('極座標', 'r=a+cos(theta)', turn('2+cos(t)'), { params: ['a=2'] })
  coordinate('極座標', 'theta=1', [line(-10, 10, 't cos(1)', 't sin(1)')])
  coordinate('極座標', 'r^(2)=4cos(2theta)', [line(0, '2pi', '2sqrt(cos(2t))cos(t)', '2sqrt(cos(2t))sin(t)')])
  for (const [src, g] of [['r<=2', 'x^2+y^2-4'], ['1<=r<=3', 'max(1-x^2-y^2,x^2+y^2-9)'], ['r<=1+cos(theta)', 'x^2+y^2-sqrt(x^2+y^2)-x'], ['r<=2cos(theta)', 'x^2+y^2-2x'], ['r<=3sin(theta)', 'x^2+y^2-3y'], ['r<3, 0<=theta<=pi/4', 'max(x^2+y^2-9,max(-y,y-x))'], ['r>=2', '4-x^2-y^2']]) coordinate('極座標', src, [`in=${g}`])
  const solid = { flat: false, half: 3 }
  const ball = (r) => `face=0;2pi;0;pi;(${r})sin(v)cos(u);(${r})sin(v)sin(u);(${r})cos(v)`
  for (const [src, r] of [['rho=2', '2'], ['rho=1+cos(phi)', '1+cos(v)'], ['rho=2sin(phi)', '2sin(v)'], ['rho=2+sin(3theta)sin(4phi)/3', '2+sin(3u)sin(4v)/3'], ['rho=2abs(cos(2phi))', '2sqrt(cos(2v)^2)'], ['rho=2cos(phi)', '2cos(v)'], ['rho=1+sin(phi)cos(theta)', '1+sin(v)cos(u)']]) coordinate('球座標', src, [ball(r)], solid)
  coordinate('球座標', 'phi=((pi)/(4))', [`face=0;2pi;0;${reaches(3) * 1.25};v cos(u)/sqrt(2);v sin(u)/sqrt(2);v/sqrt(2)`], solid)
  for (const [src, r, x, y, z] of [
    ['z=r', [0, '2pi', 0, 4.25], 'v cos(u)', 'v sin(u)', 'v'], ['z=r^(2)', [0, '2pi', 0, 2], 'v cos(u)', 'v sin(u)', 'v^2'], ['z=sin(r)', [0, '2pi', 0, 4.25], 'v cos(u)', 'v sin(u)', 'sin(v)'], ['r=2', [0, '2pi', -3, 3], '2cos(u)', '2sin(u)', 'v'], ['r=1+cos(theta)', [0, '2pi', -3, 3], '(1+cos(u))cos(u)', '(1+cos(u))sin(u)', 'v'], ['z=theta', [0, '12pi', 0, 4.25], 'v cos(u)', 'v sin(u)', 'u'], ['z=r cos(2theta)', [0, '2pi', 0, 4.25], 'v cos(u)', 'v sin(u)', 'v cos(2u)'], ['r=z', [0, '2pi', 0, 3], 'v cos(u)', 'v sin(u)', 'v'], ['z=((sin(3theta))/(1+r^(2)))', [0, '2pi', 0, 4.25], 'v cos(u)', 'v sin(u)', 'sin(3u)/(1+v^2)'],
  ]) coordinate('球座標', src, [`face=${r.join(';')};${x};${y};${z}`], solid)
}

// ───────── 高校の幾何 ─────────

function shapes() {
  const abc = ['A=(0,0)', 'B=(4,0)', 'C=(1,3)']
  const at = (src, x, y, defs = abc) => add('幾何', src, [dot(x, y)], { defs: [...defs, src] })
  for (const [src, x, y] of [
    ['((A+B)/(2))', 2, 0], ['((A+B+C)/(3))', '5/3', 1], ['((2A+B)/(3))', '4/3', 0], ['((B+2C)/(3))', 2, 2], ['@mid(B,C)', 2.5, 1.5], ['@centroid(A,B,C)', '5/3', 1], ['@orthocenter(A,B,C)', 1, 1], ['@circumcenter(A,B,C)', 2, 1], ['@foot(C,A,B)', 1, 0], ['@foot(A,B,C)', 2, 2], ['@mid(@mid(A,B),C)', 1.5, 1.5],
    ['A+2(C-A)/3', '2/3', 2], ['B+((C-B)*(A-B))/((A-B)*(A-B))(A-B)', 1, 0],
  ]) at(src, x, y)
  add('幾何', '2C-B', [dot(-2, 6)], { half: 8, defs: [...abc, '2C-B'] })
  at('@incenter(A,B,C)', '(4*sqrt(10)+1*4)/(4+sqrt(10)+3sqrt(2))', '12/(4+sqrt(10)+3sqrt(2))')
  for (const [src, x, y] of [['@meet(x+y=3,x-y=1)', 2, 1], ['@meet(y=2x,y=-x+3)', 1, 2]]) at(src, x, y, [])
  add('幾何', '@meet(x^(2)+y^(2)=4,y=x)', [dot('sqrt(2)', 'sqrt(2)'), dot('-sqrt(2)', '-sqrt(2)')])
  // 直線・円・接線
  const far = 9
  for (const [src, truth] of [
    ['2x+3y=6', [line(-far, far, 't', '2-2t/3')]], ['x=2', [line(-far, far, '2', 't')]], ['y=-3', [line(-far, far, 't', '-3')]], ['((x)/(2))+((y)/(3))=1', [line(-far, far, 't', '3-3t/2')]], ['y-1=2(x-1)', [line(-far, far, 't', '2t-1')]], ['(x-1)^(2)+(y+2)^(2)=4', [line(0, '2pi', '1+2cos(t)', '-2+2sin(t)')]],
    ['x^(2)+y^(2)-4x+2y=4', [line(0, '2pi', '2+3cos(t)', '-1+3sin(t)')]], ['((x^(2))/(9))+((y^(2))/(4))=1', [line(0, '2pi', '3cos(t)', '2sin(t)')]], ['((x^(2))/(4))-y^(2)=1', [line(-3, 3, '2cosh(t)', 'sinh(t)'), line(-3, 3, '-2cosh(t)', 'sinh(t)')]], ['y^(2)=4x', [line(-5, 5, 't^2/4', 't')]], ['x^(2)+y^(2)=0', [dot(0, 0)]], ['x^(2)=y^(2)', [line(-far, far, 't', 't'), line(-far, far, 't', '-t')]],
    ['abs(x)+abs(y)=3', [seg([3, 0], [0, 3]), seg([0, 3], [-3, 0]), seg([-3, 0], [0, -3]), seg([0, -3], [3, 0])]], ['y=2x+1,-1<=x<=1', [line(-1, 1, 't', '2t+1')]], ['x y=2', [line(0.1, 9, 't', '2/t'), line(-9, -0.1, 't', '2/t')]], ['sqrt((x+2)^(2)+y^(2))+sqrt((x-2)^(2)+y^(2))=6', [line(0, '2pi', '3cos(t)', 'sqrt(5)sin(t)')]], ['abs(sqrt((x+2)^(2)+y^(2))-sqrt((x-2)^(2)+y^(2)))=2', [line(-3, 3, 'cosh(t)', 'sqrt(3)sinh(t)'), line(-3, 3, '-cosh(t)', 'sqrt(3)sinh(t)')]],
    ['(x-y)(x+y-2)=0', [line(-far, far, 't', 't'), line(-far, far, 't', '2-t')]],
  ]) add('幾何', src, truth)
  // ベクトルの書き方の直線・線分・円
  const p = (src, truth, defs = [], set = []) => add('幾何', src, truth, { defs: [...defs, src], set })
  p('(1,2)+t(2,-1)', [line(-4, 4, '1+2t', '2-t')], [], ['range=t;-4;4'])
  p('(1-t)A+tB', [line(0, 1, '-3+5t', '1+2t')], ['A=(-3,1)', 'B=(2,3)'], ['range=t;0;1'])
  p('⦃(1-s)A+sB∣0<=s<=1⦄', [line(0, 1, '-3+5t', '1+2t')], ['A=(-3,1)', 'B=(2,3)'])
  p('⦃sA+tB∣s>=0,t>=0,s+t<=1⦄', ['in=max(max(-y,y-3x),x+y-4)'], ['A=(4,0)', 'B=(1,3)'])
  p('⦃P∣abs(P-A)=2⦄', [line(0, '2pi', '1+2cos(t)', '1+2sin(t)')], ['A=(1,1)'])
  // 点と直線を名前で
  add('幾何', '(3,-2)', [dot(3, -2)])
  add('幾何', '[(0,0),(1,2),(3,1)]', [dot(0, 0), dot(1, 2), dot(3, 1)])
  for (const [src, g] of [['x+y<=2,x>=0,y>=0', 'max(x+y-2,max(-x,-y))'], ['x^(2)+y^(2)<=9,y>=x', 'max(x^2+y^2-9,x-y)'], ['abs(x)<=2,abs(y)<=1', 'max(abs(x)-2,abs(y)-1)'], ['y>x^(2)', 'x^2-y'], ['x y>0', '-x y'], ['(x-1)(y+2)<=0', '(x-1)(y+2)'], ['1<=x^(2)+y^(2)<=4', 'max(1-x^2-y^2,x^2+y^2-4)']]) add('幾何', src, [`in=${g}`])
}

// ───────── 交点・極値・切片・端点の印 ─────────

function marks() {
  const MAX = 0, MIN = 1, ZERO = 3, YINT = 4, XINT = 6, XMAX = 7, XMIN = 8, YMAX = 9, YMIN = 10, RMAX = 11, CROSS = 13, END = 14, CORNER = 15, SELF = 16, ISOLATED = 17
  const poi = (k, x, y, fill) => `poi=${[k, x, y, ...(fill === undefined ? [] : [fill])].join(';')}`
  const list = [
    ['y=x^(2)-2x-3', [poi(ZERO, -1, 0), poi(ZERO, 3, 0), poi(MIN, 1, -4), poi(YINT, 0, -3), `nopoi=${MAX}`]], ['y=x^(3)-3x', [poi(ZERO, '-sqrt(3)', 0), poi(ZERO, 0, 0), poi(ZERO, 'sqrt(3)', 0), poi(MAX, -1, 2), poi(MIN, 1, -2)]], ['y=x^(3)', [poi(ZERO, 0, 0), `nopoi=${MAX}`, `nopoi=${MIN}`]], ['y=x^(4)-2x^(2)', [poi(MIN, -1, -1), poi(MIN, 1, -1), poi(MAX, 0, 0), poi(ZERO, 0, 0), poi(ZERO, '-sqrt(2)', 0), poi(ZERO, 'sqrt(2)', 0)]],
    ['y=abs(x-1)-2', [poi(MIN, 1, -2), poi(ZERO, -1, 0), poi(ZERO, 3, 0)]], ['y=abs(x^(2)-4)', [poi(MIN, -2, 0), poi(MIN, 2, 0), poi(MAX, 0, 4), poi(ZERO, -2, 0), poi(ZERO, 2, 0)]], ['y=((1)/(x))', [`nopoi=${ZERO}`, `nopoi=${MAX}`, `nopoi=${MIN}`, `nopoi=${YINT}`]], ['y=x+((1)/(x))', [poi(MIN, 1, 2), poi(MAX, -1, -2), `nopoi=${ZERO}`]], ['y=tan(x)', [poi(ZERO, 0, 0), poi(ZERO, 'pi', 0), poi(ZERO, '-pi', 0), `nopoi=${MAX}`, `nopoi=${MIN}`]],
    ['y=x e^(-x)', [poi(MAX, 1, '1/e'), poi(ZERO, 0, 0)]], ['y=((ln(x))/(x))', [poi(MAX, 'e', '1/e'), poi(ZERO, 1, 0)]], ['y=x ln(x)', [poi(MIN, '1/e', '-1/e'), poi(ZERO, 1, 0)]], ['y=e^(-x^(2))', [poi(MAX, 0, 1), `nopoi=${ZERO}`]], ['y=((x)/(1+x^(2)))', [poi(MAX, 1, 0.5), poi(MIN, -1, -0.5), poi(ZERO, 0, 0)]], ['y=((x^(2)-1)/(x^(2)+1))', [poi(MIN, 0, -1), poi(ZERO, 1, 0), poi(ZERO, -1, 0)]],
    ['y=((x^(2)-1)/(x-1))', [poi(ZERO, -1, 0), poi(END, 1, 2, 0), poi(YINT, 0, 1)]], ['y=sqrt(x)', [poi(ZERO, 0, 0), poi(END, 0, 0)]], ['y=sqrt(4-x^(2))', [poi(MAX, 0, 2), poi(END, -2, 0), poi(END, 2, 0)]], ['y=x^(2),-1<=x<2', [poi(MIN, 0, 0), poi(END, -1, 1), poi(END, 2, 4, 0)]], ['y=x+1,0<x<=3', [poi(END, 0, 1, 0), poi(END, 3, 4), `nopoi=${ZERO}`]], ['y=2', [`nopoi=${MAX}`, `nopoi=${MIN}`, `nopoi=${ZERO}`]], ['y=x^(1/3)', [poi(ZERO, 0, 0)]],
    ['y=x^(2/3)', [poi(ZERO, 0, 0)]], ['y=max(x,1-x)', [poi(MIN, 0.5, 0.5)]], ['y=abs(sin(x))', [poi(MIN, 0, 0), poi(MIN, 'pi', 0), poi(MIN, '-pi', 0), poi(MAX, 'pi/2', 1), poi(MAX, '-pi/2', 1), poi(MAX, '3pi/2', 1), poi(MAX, '-3pi/2', 1)]], ['y=abs(abs(x)-1)', [poi(MIN, 1, 0), poi(MIN, -1, 0), poi(MAX, 0, 1)]], ['y=1-abs(x-0.3)', [poi(MAX, 0.3, 1), poi(ZERO, -0.7, 0), poi(ZERO, 1.3, 0)]],
    ['y=@cases(x+1, x<=1; 4-2x)', [poi(MAX, 1, 2), poi(ZERO, 2, 0), poi(ZERO, -1, 0)]], ['y=arcsin(sin(x))', [poi(MAX, 'pi/2', 'pi/2'), poi(MIN, '-pi/2', '-pi/2'), poi(MIN, '3pi/2', '-pi/2'), poi(MAX, '-3pi/2', 'pi/2')]], ['y=min(x^(2),4-x)', [poi(MIN, 0, 0), poi(MAX, '(-1+sqrt(17))/2', '(9-sqrt(17))/2')]],
    ['y=x^(2)+floor(x)', [`nopoi=${MIN}`, `nopoi=${MAX}`]], ['y=x-floor(x)', [`nopoi=${MAX}`, `nopoi=${MIN}`]], ['y=((sin(x))/(x))', [`poi=3;pi;0`, `poi=3;-pi;0`, `nopoi=${MAX}`, `nopoi=${YINT}`]], ['y=sign(x)', [`nopoi=${MIN}`, `nopoi=${MAX}`]], ['y=max(abs(x),1)', [`nopoi=${MIN}`, `nopoi=${ZERO}`]],
    ['y=x^(2)(x-2)^(2)', [poi(MIN, 0, 0), poi(MIN, 2, 0), poi(MAX, 1, 1)]], ['y=sin(x)+cos(x)', [poi(MAX, 'pi/4', 'sqrt(2)'), poi(MIN, '-3pi/4', '-sqrt(2)'), poi(MIN, '5pi/4', '-sqrt(2)'), poi(ZERO, '-pi/4', 0), poi(ZERO, '3pi/4', 0), poi(ZERO, '-5pi/4', 0)]], ['y=x^(5)-5x+1', [poi(MAX, -1, 5), poi(MIN, 1, -3)], { half: 6 }],
    ['x=y^(2)-1', [poi(XINT, -1, 0), poi(YINT, 0, 1), poi(YINT, 0, -1), poi(MIN, -1, 0)]], ['x=abs(y)-2', [poi(XINT, -2, 0), poi(MIN, -2, 0), poi(YINT, 0, 2), poi(YINT, 0, -2)]], ['x^(2)+y^(2)=4', [poi(XINT, 2, 0), poi(XINT, -2, 0), poi(YINT, 0, 2), poi(YINT, 0, -2), poi(XMAX, 2, 0), poi(XMIN, -2, 0), poi(YMAX, 0, 2), poi(YMIN, 0, -2)]], ['(x-1)^(2)+(y-1)^(2)=4', [poi(XINT, '1+sqrt(3)', 0), poi(XINT, '1-sqrt(3)', 0), poi(YINT, 0, '1+sqrt(3)'), poi(YINT, 0, '1-sqrt(3)'), poi(YMAX, 1, 3), poi(YMIN, 1, -1), poi(XMAX, 3, 1), poi(XMIN, -1, 1)]], ['x^(2)-y^(2)=1', [poi(XINT, 1, 0), poi(XINT, -1, 0), poi(XMIN, 1, 0), poi(XMAX, -1, 0), `nopoi=${YINT}`]], ['y^(2)-x^(2)=1', [poi(YINT, 0, 1), poi(YINT, 0, -1), poi(YMIN, 0, 1), poi(YMAX, 0, -1), `nopoi=${XINT}`]], ['((x^(2))/(4))-y^(2)=1', [poi(XINT, 2, 0), poi(XINT, -2, 0), poi(XMIN, 2, 0)]], ['x^(2)-2y^(2)=1', [poi(XINT, 1, 0), poi(XINT, -1, 0)]], ['x^(2)-3x y+y^(2)=1', [poi(XINT, 1, 0), poi(XINT, -1, 0), poi(YINT, 0, 1), poi(YINT, 0, -1)]],
    ['y^(2)=x^(2)(x+1)', [poi(SELF, 0, 0), poi(XINT, 0, 0), poi(XINT, -1, 0), poi(XMIN, -1, 0), poi(YMAX, '-2/3', '2/(3sqrt(3))'), poi(YMIN, '-2/3', '-2/(3sqrt(3))')]], ['y^(2)=x^(2)(x-1)', [poi(ISOLATED, 0, 0), poi(XMIN, 1, 0)]], ['x^(3)+y^(3)=3x y', [poi(SELF, 0, 0), poi(XMAX, '4^(1/3)', '2^(1/3)'), poi(YMAX, '2^(1/3)', '4^(1/3)')]],
    ['x+y<=2,x>=0,y>=0', [poi(CORNER, 0, 0), poi(CORNER, 2, 0), poi(CORNER, 0, 2)]], ['x^(2)+y^(2)<4,y>x', [poi(CORNER, 'sqrt(2)', 'sqrt(2)', 0), poi(CORNER, '-sqrt(2)', '-sqrt(2)', 0)]],
  ]
  for (const [src, truth, opt] of list) add('印', src, truth, opt)
  // 拡大した所・広い所
  add('印', 'y=sin(x)', ints(-31, 31).map((k) => `poi=3;${k}*pi;0`).filter((s) => Math.abs(Number(s.split(';')[1].split('*')[0])) * Math.PI < 50), { half: 50 })
  add('印', 'y=x^(2)-0.0001', [poi(ZERO, 0.01, 0), poi(ZERO, -0.01, 0), poi(MIN, 0, -0.0001)], { half: 0.02 })
  add('印', 'y=x^(2)-0.0001', [poi(ZERO, 0.01, 0), poi(ZERO, -0.01, 0), poi(MIN, 0, -0.0001)])
  add('印', 'y=1000(x-1)(x-1.001)', [poi(ZERO, 1, 0), poi(ZERO, 1.001, 0), poi(MIN, 1.0005, -0.00025)])
  // 交点
  for (const [src, other, pts, opt] of [
    ['y=x^(2)', 'y=x+2', [[-1, 1], [2, 4]]], ['y=x^(2)', 'y=2x-1', [[1, 1]]], ['y=x^(2)', 'y=-1', []], ['y=sin(x)', 'y=cos(x)', [['pi/4', 'sqrt(2)/2'], ['-3pi/4', '-sqrt(2)/2'], ['5pi/4', '-sqrt(2)/2']]], ['y=e^(x)', 'y=x+1', [[0, 1]]], ['y=ln(x)', 'y=x-1', [[1, 0]]], ['x^(2)+y^(2)=4', 'y=x', [['sqrt(2)', 'sqrt(2)'], ['-sqrt(2)', '-sqrt(2)']]], ['x^(2)+y^(2)=4', 'y=2', [[0, 2]]],
    ['x^(2)+y^(2)=4', '(x-2)^(2)+y^(2)=4', [[1, 'sqrt(3)'], [1, '-sqrt(3)']]], ['y=((1)/(x))', 'y=x', [[1, 1], [-1, -1]]], ['y=abs(x)', 'y=2-x^(2)', [[1, 1], [-1, 1]]], ['y=x^(3)', 'y=x', [[0, 0], [1, 1], [-1, -1]]], ['y=sqrt(x)', 'y=x^(2)', [[0, 0], [1, 1]]], ['2x+y=3', 'x-y=0', [[1, 1]]], ['x=1', 'y=2', [[1, 2]]], ['y=x,0<=x<=1', 'y=1-x', [[0.5, 0.5]]], ['y=x,0<=x<=1', 'y=3-x', []], ['y=floor(x)', 'y=x-0.5', ints(-5, 4).map((k) => [k + 0.5, k])], ['y=tan(x)', 'y=1', [['pi/4', 1], ['-3pi/4', 1], ['5pi/4', 1]]], ['y=((1)/(x))', 'y=0', []], ['y=x^(3)', 'y=0', [[0, 0]]],
    ['x^(2)-y^(2)=1', 'y=0', [[-1, 0], [1, 0]]], ['x^(2)-y^(2)=1', 'x=1', [[1, 0]]], ['x^(2)-y^(2)=1', 'x^(2)+y^(2)=1', [[1, 0], [-1, 0]]], ['y=0', 'x^(2)-y^(2)=1', [[-1, 0], [1, 0]]], ['x^(2)-y^(2)=1', 'y=((x)/(2))', [['2/sqrt(3)', '1/sqrt(3)'], ['-2/sqrt(3)', '-1/sqrt(3)']]], ['x^(2)+y^(2)=4', 'x+y=2', [[2, 0], [0, 2]]], ['x^(2)+y^(2)=1', '(x-2)^(2)+y^(2)=1', [[1, 0]]],
    ['x^(2)+y^(2)=25', 'x y=12', [[3, 4], [4, 3], [-3, -4], [-4, -3]]], ['abs(x)+abs(y)=2', 'y=x', [[1, 1], [-1, -1]]], ['y=e^(x)', 'y=3-x', [['0.7920599684306770', '2.2079400315693230']]], ['y=2^(x)', 'y=x^(2)', [[2, 4], ['-0.7666646959621231', '0.5877747560138462']]], ['y=sin(x)', 'y=((x)/(2))', [[0, 0], ['1.895494267033981', '0.9477471335169905'], ['-1.895494267033981', '-0.9477471335169905']]],
    ['y=floor(x)', 'y=1.5', []], ['y=max(x,0)', 'y=2-x', [[1, 1]]], ['(x-1)^(2)+(y-1)^(2)=1', 'y=0', [[1, 0]]], ['(x-1)^(2)+(y-1)^(2)=1', 'x^(2)+y^(2)=1', [[1, 0], [0, 1]]], ['((x^(2))/(9))+((y^(2))/(4))=1', 'y=x+1', [['(-9+6sqrt(12))/13', '(4+6sqrt(12))/13'], ['(-9-6sqrt(12))/13', '(4-6sqrt(12))/13']]], ['y=x^(3)', 'y=3x-2', [[1, 1]]],
  ]) for (const half of [5, 4.37]) add('印', src, pts.length ? [`partner=${other}`, ...pts.filter((p) => !(Math.abs(p[0]) > half || Math.abs(p[1]) > half)).map((p) => poi(CROSS, ...p))] : [`partner=${other}`, `nopoi=${CROSS}`], { half, title: `${src} と ${other} ±${half}`, ...opt })
  // 媒介変数の曲線
  const t = (a, b) => ({ set: [`range=t;${a};${b}`] })
  add('印', '(cos(t),sin(t))', [poi(XMAX, 1, 0), poi(YMAX, 0, 1), poi(XINT, -1, 0), poi(XINT, 1, 0)], t(0, '2pi'))
  add('印', '(t^(2),t^(3)-t)', [poi(SELF, 1, 0), poi(XMIN, 0, 0), poi(END, 4, 6), poi(END, 2.25, -1.875)], { ...t(-1.5, 2), half: 8 })
  add('印', '(t,t^(2))', [poi(END, -1, 1), poi(END, 2, 4), poi(YMIN, 0, 0)], t(-1, 2))
}

// ───────── 絵（数直線の集合・軌道・階段図・凸包・反復の段） ─────────

function pictures() {
  const open = (...xs) => [...xs.map((x) => `spots=Open;${x};0`), `tally=Open;${xs.length}`]
  const closed = (...xs) => [...xs.map((x) => `spots=Closed;${x};0`), `tally=Closed;${xs.length}`]
  for (const [src, parts, o, c] of [
    ['V=(-1,2)', [[-1, 2]], [-1, 2], []], ['V=[-1,2)', [[-1, 2]], [2], [-1]], ['V=[-1,2]', [[-1, 2]], [], [-1, 2]], ['V=(-1,1)∪(2,3]', [[-1, 1], [2, 3]], [-1, 1, 2], [3]], ['V=(-2,1)∪(0,3)', [[-2, 3]], [-2, 3], []], ['V=(-2,1]∩[0,3)', [[0, 1]], [], [0, 1]], ['V=[-3,3]∖(-1,1)', [[-3, -1], [1, 3]], [], [-3, -1, 1, 3]], ['V=[-3,3]∖⦃1⦄', [[-3, 3]], [1], [-3, 3]], ['V=(-3,1)∪⦃2⦄', [[-3, 1]], [-3, 1], [2]], ['V=(-∞,1]', [[-5, 1]], [], [1]], ['V=(2,∞)', [[2, 5]], [2], []],
    ['V=⦃x∣x^(2)<4⦄', [[-2, 2]], [-2, 2], []], ['V=⦃x∣x^(2)>=1⦄', [[-5, -1], [1, 5]], [], [-1, 1]], ['V=⦃x∣(x-1)(x-3)<=0⦄', [[1, 3]], [], [1, 3]], ['V=⦃x∣abs(x-1)<2⦄', [[-1, 3]], [-1, 3], []], ['V=⦃x∣x^(3)>x⦄', [[-1, 0], [1, 5]], [-1, 0, 1], []], ['V=⦃x∣0<abs(x)<=2⦄', [[-2, 2]], [0], [-2, 2]], ['V=[0,1]∪[1,2]', [[0, 2]], [], [0, 2]], ['V=[0,1)∪(1,2]', [[0, 2]], [1], [0, 2]],
  ]) add('数直線', src, [...parts.map(([a, b]) => `run=${a};0;${b};0`), `total=${parts.map(([a, b]) => b - a).join('+')}`, ...open(...o), ...closed(...c)])
  // 軌道（点の列）と階段図
  const iterate = (x, f, n) => { const v = [x]; while (v.length <= n) v.push(f(v.at(-1))); return v }
  for (const [name, p0, f, n, half] of [['G(x,y)=(0.5x-y,x+0.5y)', [1, 0], ([x, y]) => [0.5 * x - y, x + 0.5 * y], 10, 5], ['G(x,y)=(1-1.4x^(2)+y,0.3x)', [0, 0], ([x, y]) => [1 - 1.4 * x * x + y, 0.3 * x], 30, 1.5], ['G(x,y)=(y,x)', [1, 2], ([x, y]) => [y, x], 5, 3], ['G(x,y)=(x/2,y/3+1)', [4, -4], ([x, y]) => [x / 2, y / 3 + 1], 12, 5]])
    add('軌道', `@orbit (G,(${p0.join(',')}),${n})`, iterate(p0, f, n).map((p) => `spots=;${p[0].toFixed(12)};${p[1].toFixed(12)}`), { half, defs: [name, `@orbit (G,(${p0.join(',')}),${n})`] })
  add('軌道', '@orbit (Y,(1,-1),8)', iterate([1, -1], ([x, y]) => [1.04 * x + 0.18 * y, 0.18 * x + 0.84 * y], 8).map((p) => `spots=;${p[0].toFixed(12)};${p[1].toFixed(12)}`), { half: 3, defs: ['Y=⟦1.04,0.18;0.18,0.84⟧', '@orbit (Y,(1,-1),8)'] })
  for (const [body, f, x0, n] of [['2.8x(1-x)', (x) => 2.8 * x * (1 - x), 0.15, 12], ['cos(x)', Math.cos, -1, 10], ['-0.8x+1', (x) => -0.8 * x + 1, 2, 9], ['x^(2)', (x) => x * x, 0.9, 6], ['((x+((2)/(x)))/(2))', (x) => (x + 2 / x) / 2, 4, 5], ['1.5x', (x) => 1.5 * x, 0.5, 5]]) {
    const v = iterate(x0, f, n)
    add('階段図', `@cobweb (f,${x0},${n})`, v.slice(0, -1).flatMap((x, k) => [`run=${x.toFixed(12)};${v[k].toFixed(12)};${x.toFixed(12)};${v[k + 1].toFixed(12)}`, `run=${x.toFixed(12)};${v[k + 1].toFixed(12)};${v[k + 1].toFixed(12)};${v[k + 1].toFixed(12)}`]).slice(1), { defs: [`f(x)=${body}`, `@cobweb (f,${x0},${n})`] })
  }
  // 凸包
  for (const [pts, hull] of [[[[0, 0], [2, 0], [2, 2], [0, 2], [1, 1]], [[0, 0], [2, 0], [2, 2], [0, 2]]], [[[-1, -1], [3, 0], [0, 3], [1, 1], [0, 0]], [[-1, -1], [3, 0], [0, 3]]], [[[0, 0], [1, 0], [2, 0], [1, 2]], [[0, 0], [2, 0], [1, 2]]]])
    add('凸包', ` {hull} ([${pts.map((p) => `(${p})`).join(',')}])`, hull.map((p, k) => { const q = hull[(k + 1) % hull.length]; return `run=${p[0]};${p[1]};${q[0]};${q[1]}` }))
  // 勾配降下法とニュートン法の点
  const descend = (p, g, h, n) => iterate(p, (q) => { const d = g(q); return [q[0] - h * d[0], q[1] - h * d[1]] }, n)
  add('軌道', ' {descent} (f,(-4,2.5),0.4,10)', descend([-4, 2.5], ([x, y]) => [x / 2, 2 * y], 0.4, 10).map((p) => `spots=;${p[0].toFixed(12)};${p[1].toFixed(12)}`), { defs: ['f(x,y)=((x^(2))/(4))+y^(2)', ' {descent} (f,(-4,2.5),0.4,10)'] })
  add('軌道', ' {descent} (f,(1,1),0.1,15)', descend([1, 1], ([x, y]) => [2 * x + y, x + 4 * y], 0.1, 15).map((p) => `spots=;${p[0].toFixed(12)};${p[1].toFixed(12)}`), { half: 2, defs: ['f(x,y)=x^(2)+x y+2y^(2)', ' {descent} (f,(1,1),0.1,15)'] })
  // 番号で決める関数の列の、今の段
  add('段', 'f_(n+1)(x)=@int(t,0,x)(f_(n)(t))', ['layer=今の段;-1;2;t;t^8/40320'], { half: 2, defs: ['f_0(x)=1', 'f_(n+1)(x)=@int(t,0,x)(f_(n)(t))'] })
  add('段', 'f_(n+1)(x)=cos(f_(n)(x))', ['layer=今の段;-2;2;t;cos(cos(cos(cos(cos(cos(cos(cos(t))))))))'], { half: 2, defs: ['f_0(x)=x', 'f_(n+1)(x)=cos(f_(n)(x))'] })
  add('段', 'f_(n+1)(x)=((f_(n)(x)+((2)/(f_(n)(x))))/(2))', ['layer=今の段;0.5;3;t;sqrt(2)+0t'], { half: 3, defs: ['f_0(x)=x', 'f_(n+1)(x)=((f_(n)(x)+((2)/(f_(n)(x))))/(2))'] })
  // 双曲直線（単位円板）: 単位円に直角に交わる円弧
  for (const [p, q] of [[[0.3, 0.2], [-0.4, 0.5]], [[0.5, 0], [0, 0.5]], [[0.1, -0.6], [0.6, 0.3]]]) {
    // |c|² = r² + 1 で p・q を通る円
    const [a, b, c, d, e, f] = [2 * p[0], 2 * p[1], p[0] ** 2 + p[1] ** 2 + 1, 2 * q[0], 2 * q[1], q[0] ** 2 + q[1] ** 2 + 1]
    const det = a * e - b * d
    const [cx, cy] = [(c * e - b * f) / det, (a * f - c * d) / det]
    const r = Math.sqrt(cx * cx + cy * cy - 1)
    const m = Math.atan2(-cy, -cx), w = Math.atan2(1, r)
    add('双曲直線', `@hline ((${p}),(${q}))`, [line(m - w, m + w, `${cx.toFixed(12)}+${r.toFixed(12)}cos(t)`, `${cy.toFixed(12)}+${r.toFixed(12)}sin(t)`)], { half: 1.2 })
  }
}

// ───────── 決まりから作る式 ─────────

function random() {
  let state = Number(seed) * 7919 + 13
  const next = () => ((state = (state * 48271) % 2147483647) / 2147483647)
  const pick = (list) => list[Math.floor(next() * list.length)]
  const int = (a, b) => a + Math.floor(next() * (b - a + 1))
  const num = () => pick(['1', '2', '3', '0.5', '1.5', '0.7', '2.5'])
  const some = () => pick(['', '-']) + num()
  /** 1 変数の式。計算エンジンの書き方（v に文字の名前） */
  const f = (v, d) => {
    if (d <= 0) return pick([v, v, v, num()])
    const a = () => f(v, d - 1)
    return pick([
      () => `(${a()}+${a()})`, () => `(${a()}-${a()})`, () => `(${a()})(${a()})`, () => `((${a()})/(1+(${a()})^(2)))`, () => `sin(${a()})`, () => `cos(${a()})`, () => `abs(${a()})`, () => `(${a()})^(2)`, () => `e^(-(${a()})^(2))`,
      () => `max(${a()},${a()})`, () => `min(${a()},${a()})`, () => `sqrt(abs(${a()}))`, () => `((${a()})/(${a()}))`, () => `ln(${a()})`, () => `sqrt(${a()})`, () => `floor(${a()})`, () => `arctan(${a()})`, () => `(${a()})^(3)`,
    ])()
  }
  const has = (e, v) => new RegExp(`(?<![a-z])${v}(?![a-z])`).test(e)
  const full = (v, d) => { for (;;) { const e = f(v, d); if (has(e, v)) return e } }
  const put = (e, v, w) => e.replace(new RegExp(`(?<![a-z])${v}(?![a-z])`, 'g'), w)
  const kinds = [
    // 注目する点（--marks で、細かい標本と比べる）
    () => add('乱陽関数', `y=${full('x', int(1, 2))}`),
    () => add('乱陽関数', `x=${full('y', int(1, 2))}`),
    () => add('乱陽関数', `y=${full('x', 2)}`, [], { half: 2 }),
    () => { const g = full('t', int(1, 2)); const h = full('t', int(1, 2)); const [a, b] = [int(-3, 0), int(1, 4)]; add('乱媒介曲線', `(${g},${h})`, [], { set: [`range=t;${a};${b}`] }) },
    () => { const r = put(full('t', int(0, 1)), 't', pick(['theta', 'theta', '2theta', '3theta'])).replace(/theta/g, 'theta '); const src = `r=${num()}+${pick(['sin', 'cos'])}(${pick(['', '2', '3', '5'])}theta)${pick(['', ` ${num()}`, `^(2)`])}+${some()}cos(${r})`.replace('+-', '-'); const body = src.slice(2).replace(/theta/g, 't'); const turns = autoTurns(src); coordinate('乱極座標', src, [line(0, turns, `(${body})cos(t)`, `(${body})sin(t)`)]) },
    () => { const [a, b, c, d, p, q] = ints(1, 6).map(() => int(-3, 3)); add('乱行列', `A=⟦${a},${b};${c},${d}⟧⟦1,${p};0,${q}⟧`, [[a, c], [a * p + b * q, c * p + d * q]].filter((v) => v[0] || v[1]).map((v) => arrow(...v)), { half: 20 }) },
    () => { const [a, b, c, d, k] = ints(1, 5).map(() => int(-3, 3)); add('乱ベクトル', `{vec_c}=${k}{vec_a}-({vec_b}+{vec_a})/2`, [[k * a - (c + a) / 2, k * b - (d + b) / 2]].filter((v) => v[0] || v[1]).map((v) => arrow(...v)), { half: 12, defs: [`{vec_a}=(${a},${b})`, `{vec_b}=(${c},${d})`, `{vec_c}=${k}{vec_a}-({vec_b}+{vec_a})/2`] }) },
    () => { const [a, b, c, d] = ints(1, 4).map(() => int(-3, 3)); const n = int(1, 3); let m = [1, 0, 0, 1]; for (let k = 0; k < n; k++) m = [m[0] * a + m[1] * c, m[0] * b + m[1] * d, m[2] * a + m[3] * c, m[2] * b + m[3] * d]; add('乱線型写像', `@linear(⟦${a},${b};${c},${d}⟧^(${n}))`, [`map=${m[0]};${m[1]};0;${m[2]};${m[3]};0;0;0;1`]) },
    () => { const [p, q, c, x0] = [pick([-0.9, -0.5, 0.5, 0.8, 1.1, -1]), pick([-1, 0, 1, 2]), pick([0, 0.5, -0.5]), int(-3, 3)]; const pts = []; let x = x0; for (let n = 0; n <= 20; n++) { pts.push(dot(n, x)); x = p * x + q + c * (-1) ** n } add('乱数列', `a_(n+1)=${p}a_(n)+${q}+${c}(-1)^(n)`.replaceAll('+-', '-'), pts, { xy: [-0.5, 20.5, -60, 120], params: [`a_0=${x0}`], defs: [`a_(n+1)=${p}a_(n)+${q}+${c}(-1)^(n)`.replaceAll('+-', '-')] }) },
    () => { const [a, b] = [full('x', 1), full('y', 1)]; add('乱値の塗り', `z=${a}${pick(['+', '-'])}${b}`.replace(/$/, ''), [], { half: 2, z: [-1e6, 1e6] }); const l = lines.at(-1).split('\t'); lines[lines.length - 1] = [...l.slice(0, 7), `paint=${l[6].slice(2)}`].join('\t') },
  ]
  for (let k = 0; k < Number(count); k++) kinds[k % kinds.length]()
}
const autoTurns = (src) => defaultAngleRange(src, 'theta')[1].replace('\\', '')

const all = { random, 値の塗り: paints, 矢印: vectors, 数列: sequences, 分布: chances, 媒介: traced, 座標: polars, 幾何: shapes, 絵: pictures, 印: marks }
for (const [name, f] of Object.entries(all)) if (only === name || (only !== 'random' && name !== 'random' && name.includes(only))) f()
writeFileSync(out, lines.join('\n') + '\n')
console.log(`行 ${lines.length} ${[...counts].map(([k, n]) => `${k} ${n}`).join('・')}`)
