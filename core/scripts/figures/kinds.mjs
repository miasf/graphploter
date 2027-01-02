// 図の点検のうち、曲線・面・領域のほかの種類（微分方程式・矢印・点の列・像集合・重ねた領域・複素数の色・射影）の行を作る。
//
//   node --experimental-strip-types --no-warnings core/scripts/figures/kinds.mjs samples <出力.tsv>   サンプルの全部の行（初期値・範囲・回転・複素数の見方つき）
//   node --experimental-strip-types --no-warnings core/scripts/figures/kinds.mjs own <出力.tsv>       答えの分かる自分の式（正しい形つき）
//   node … core/scripts/figures/kinds.mjs random <出力.tsv> [種] [行の数]                            決まりから作る式（独立の計算と比べる。正しい形は付けない）
//
// 欄は row_digest の 7 つと、8 つ目の設定と正しい形（書き方は core/examples/figure_check/kinds.rs の頭）
import { writeFileSync } from 'node:fs'

const [what, out, seed = '1', count = '300'] = process.argv.slice(2)
if (!out) throw Error('使い方: kinds.mjs samples|own|random <出力.tsv> [種] [行の数]')
const SEP = '␞'
const lines = []

// ───────── サンプル ─────────

async function samples() {
  const { SAMPLE_GROUPS } = await import('../../../web/src/lib/samples.ts')
  const { sampleRowText } = await import('../../../web/src/lib/sampleChecks.ts')
  const { latexToText, setRegions } = await import('../../../web/src/lib/latex.ts')
  const clean = (s) => s.replace(/[\t\r\n]+/g, ' ')
  const text = (v) => clean(latexToText(String(v)))
  const mode = { off: 0, abs: 1, re: 2, im: 3, arg: 4, param: 5 }
  for (const g of SAMPLE_GROUPS)
    for (const s of g.samples) {
      setRegions(s.regions ?? {})
      const rows = s.items.map((i) => ({ i, text: clean(sampleRowText(i)), param: i.param !== undefined }))
      const half = s.view?.half ?? 10
      const xy = s.view?.xy ?? [-half, half, -half, half]
      const params = rows.filter((r) => r.param).map((r) => r.text)
      const defs = rows.filter((r) => !r.param).map((r) => r.text)
      rows.forEach((r, k) => {
        if (r.param) return
        const o = r.i.options ?? {}
        const more = []
        try {
          for (const [name, v] of Object.entries(o.ranges ?? {})) more.push(`range=${name};${text(v.min ?? v[0])};${text(v.max ?? v[1])}`)
          if (o.ode?.init) more.push(`init=${o.ode.init.map(text).join('␟')}`)
          if (o.ode?.start) more.push(`start=${text(o.ode.start)}`)
        } catch { /* 読めない設定は付けない */ }
        for (const [pair, deg] of Object.entries(s.view?.rotation ?? {})) if (deg) more.push(`turn=${pair};${deg}`)
        for (const [c, v] of Object.entries(s.view?.sliceAt ?? {})) more.push(`at=${c};${v}`)
        if (mode[o.complexMode]) more.push(`mode=${mode[o.complexMode]}`)
        if (s.slice) more.push('cut')
        lines.push([clean(`${g.title}/${s.label}#${k + 1}`), s.view?.dims ?? s.dims ?? 3, s.flat || s.slice ? 1 : 0, [...xy, -half, half].join(','), params.join(SEP), defs.join(SEP), r.text, more.join(SEP)].join('\t'))
      })
    }
}

// ───────── 自分の式 ─────────

/** 1 行。opt: half・xy・flat・dims・params・defs・set（設定）・truth（正しい形の並び） */
const add = (kind, src, truth = [], opt = {}) => {
  const h = opt.half ?? 5
  const view = [...(opt.xy ?? [-h, h, -h, h]), -h, h].join(',')
  const n = lines.filter((l) => l.startsWith(`${kind}:`)).length + 1
  lines.push([`${kind}:${n} ${src}`.slice(0, 90), opt.dims ?? 3, opt.flat === false ? 0 : 1, view, (opt.params ?? []).join(SEP), (opt.defs ?? [src]).join(SEP), src, [...(opt.set ?? []), ...truth].join(SEP)].join('\t'))
}
const line = (a, b, ...c) => `line=${[a, b, ...c].join(';')}`
const dots = (list) => list.map((p) => `dots=${p.map((v) => Number(v).toFixed(12)).join(';')}`)
const ints = (a, b) => Array.from({ length: b - a + 1 }, (_, k) => a + k)

function equations() {
  // 1 階: 右辺・初期値・解（t の式）・解の続く範囲・初期時刻
  const first = [
    ['y', '1', 'e^(t)', -5, 5], ['-y', '2', '2e^(-t)', -5, 5], ['x', '0', 't^2/2', -5, 5], ['y^2', '1', '1/(1-t)', -5, 1], ['1+y^2', '0', 'tan(t)', '-pi/2', 'pi/2'],
    ['-x/y', '2', 'sqrt(4-t^2)', -2, 2], ['2x y', '1', 'e^(t^2)', -5, 5], ['-2x y', '3', '3e^(-t^2)', -5, 5], ['x-y', '0', 't-1+e^(-t)', -5, 5], ['cos(x)', '0', 'sin(t)', -5, 5],
    ['y(1-y)', '0.5', '1/(1+e^(-t))', -5, 5], ['y(1-y)', '2', '1/(1-e^(-t)/2)', '-ln(2)', 5], ['y^3', '1', '1/sqrt(1-2t)', -5, 0.5], ['1/(2y)', '1', 'sqrt(1+t)', -1, 5], ['-y/(x+1)', '1', '1/(1+t)', -1, 5],
    ['y/x', '2', '2t', 0, 5, '1'], ['1/x', '0', 'ln(t)', 0, 5, '1'], ['abs(x)', '0', 't abs(t)/2', -5, 5], ['sign(x)', '0', 'abs(t)', -5, 5], ['floor(x)', '0', 'floor(t) t-floor(t)(floor(t)+1)/2', -5, 5],
    ['e^(-y)', '0', 'ln(1+t)', -1, 5], ['y^2 cos(x)', '0.5', '1/(2-sin(t))', -5, 5], ['y tan(x)', '1', '1/cos(t)', '-pi/2', 'pi/2'], ['x^2-y', '0', 't^2-2t+2-2e^(-t)', -5, 5], ['y sin(x)', '1', 'e^(1-cos(t))', -5, 5],
    ['-10y', '1', 'e^(-10t)', -5, 5], ['-y^2', '1', '1/(1+t)', -1, 5], ['x^2 y^2', '1', '1/(1-t^3/3)', -5, '3^(1/3)'], ['e^x', '1', 'e^(t)', -5, 5], ['1/(1+x^2)', '0', 'arctan(t)', -5, 5],
    ['-y/x', '2', '2/t', 0, 5, '1'], ['y ln(y)', '2', 'e^(ln(2)e^(t))', -5, 5], ['3x^2 y', '1', 'e^(t^3)', -5, 5], ['y^2', '-1', '-1/(1+t)', -1, 5], ['y^2-1', '0', '-tanh(t)', -5, 5],
    ['y^2-4', '3', '2(5+e^(4t))/(5-e^(4t))', -5, 'ln(5)/4'], ['cos(x)/y', '1', 'sqrt(1+2sin(t))', '-pi/6', 5 > 7 ? 5 : '7pi/6'], ['x/y', '1', 'sqrt(1+t^2)', -5, 5], ['-y+2', '0', '2-2e^(-t)', -5, 5], ['sqrt(1+y^2)', '0', 'sinh(t)', -5, 5],
    ['y/(x-2)', '1', '1-t/2', -5, 2], ['2sqrt(abs(x))', '0', '(4/3)sign(t)abs(t)^(3/2)', -5, 5], ['y cos(x)', '-2', '-2e^(sin(t))', -5, 5], ['1000cos(1000x)', '0', 'sin(1000t)', -5, 5], ['-100(y-1)', '3', '1+2e^(-100t)', -5, 5],
  ]
  for (const [f, y0, sol, a, b, start] of first) add('微分方程式', `y'=${f}`, [line(a, b, 't', sol)], { set: [`init=${y0}`, ...(start ? [`start=${start}`] : [])] })
  add('微分方程式', "y'=y", [line(-5, 5, 't', 'e^(t)'), line(-5, 5, 't', '2e^(t)'), line(-5, 5, 't', '-e^(t)')], { set: ['init=[1,2,-1]'] })
  add('微分方程式', "y'=x y", [line(-5, 5, 't', 'e^(t^2/2)'), line(-5, 5, 't', '-3e^(t^2/2)')], { set: ['init=[1,-3]'] })
  add('微分方程式', "y'=a y", [line(-5, 5, 't', '2e^(-0.7t)')], { set: ['init=2'], params: ['a=-0.7'], defs: ["y'=a y"] })
  for (const [f, sol, a, b] of [['y^2', '1/(1-t)', -50, 1], ['-x/y', '', 0, 0], ['cos(x)', '1+sin(t)', -50, 50]]) if (sol) add('微分方程式', `y'=${f}`, [line(a, b, 't', sol)], { half: 50, set: ['init=1'] })
  add('微分方程式', "y'=y", [line(-0.01, 0.01, 't', '0.005e^(t)')], { half: 0.01, set: ['init=0.005'] })
  add('微分方程式', "y'=y^2", [line(-5, 1.005, 't', '1/(1.005-t)')], { xy: [0.9, 1.1, 0, 200], set: ['init=1/1.005'] })
  // 2 階・高階
  for (const [eq, init, sol, a, b] of [
    ["y''=-y", '1␟0', 'cos(t)', -5, 5], ["y''=y", '1␟0', 'cosh(t)', -5, 5], ["y''=-4y", '0␟1', 'sin(2t)/2', -5, 5], ["y''+2y'+y=0", '0␟1', 't e^(-t)', -5, 5], ["y''=1", '0␟0', 't^2/2', -5, 5],
    ["y''=2y^3", '1␟1', '1/(1-t)', -5, 1], ["y''=6y^2", '1␟2', '1/(1-t)^2', -5, 1], ["y''''=y", '1␟0␟-1␟0', 'cos(t)', -5, 5], ["y'''=6", '0␟0␟0', 't^3', -5, 5], ["y''+y'=0", '1␟1', '2-e^(-t)', -5, 5],
    ["y''-3y'+2y=0", '1␟1', 'e^(t)', -5, 5], ["y''=-y+x", '0␟1', 't', -5, 5], ["y''+0.2y'+1.01y=0", '1␟-0.1', 'e^(-0.1t)cos(t)', -5, 5], ["y''=-1/y^3", '2␟0', 'sqrt(4-t^2/4)', -4, 4], ["y''=2y y'", '0␟1', 'tan(t)', '-pi/2', 'pi/2'],
  ]) add('微分方程式', eq, [line(a, b, 't', sol)], { set: [`init=${init}`] })
  // 連立
  const t = (a, b) => `range=t;${a};${b}`
  for (const [eq, init, range, comps, opt] of [
    ["x'=-y,y'=x", '1␟0', [0, '2pi'], ['cos(t)', 'sin(t)']], ["x'=y,y'=-x", '0␟2', [0, '2pi'], ['2sin(t)', '2cos(t)']], ["x'=x,y'=-y", '1␟1', [-2, 2], ['e^(t)', 'e^(-t)']], ["x'=x,y'=2y", '1␟1', [-3, 1], ['e^(t)', 'e^(2t)']],
    ["x'=-x+y,y'=-y", '0␟1', [-1, 5], ['t e^(-t)', 'e^(-t)']], ["x'=y,y'=-4x", '1␟0', [0, 4], ['cos(2t)', '-2sin(2t)']], ["x'=x^2,y'=1", '1␟0', [-3, 1], ['1/(1-t)', 't']], ["x'=cos(t),y'=sin(t)", '0␟0', [0, 7], ['sin(t)', '1-cos(t)']],
    ["x'=1,y'=2t", '0␟0', [-3, 3], ['t', 't^2']], ["x'=-x,y'=-3y", '2␟2', [-0.5, 5], ['2e^(-t)', '2e^(-3t)']], ["x'=x-y,y'=x+y", '1␟0', [-4, 1.5], ['e^(t)cos(t)', 'e^(t)sin(t)']], ["x'=0,y'=y", '1␟1', [-4, 2], ['1', 'e^(t)']],
    ["x'=-y,y'=x,z'=1", '1␟0␟0', [-4, 4], ['cos(t)', 'sin(t)', 't'], { flat: false }], ["x'=x,y'=y,z'=-z", '1␟2␟1', [-1, 1], ['e^(t)', '2e^(t)', 'e^(-t)'], { flat: false }], ["x'=y z,y'=-x z,z'=0", '1␟0␟2', [0, 3], ['cos(2t)', '-sin(2t)', '2'], { flat: false }],
  ]) add('微分方程式', eq, [line(range[0], range[1], ...comps)], { set: [`init=${init}`, t(range[0], range[1])], ...opt })
  // 手で解けないもの（独立に解いて比べる）
  for (const [eq, init, range, opt] of [
    ["y'=x^2+y^2", '0'], ["y'=x-y^2", '[0,1,-0.5]'], ["y'=sin(x y)", '[1,2,3]'], ["y'=cos(x+y)", '0'], ["y'=e^(-x^2)-y^3", '1'], ["y'=sin(x)/(1+y^2)", '[0,-2]'], ["y'=y sin(y)-x/4", '[1,-1]'], ["y'=ln(1+x^2+y^2)", '0'], ["y''=-sin(y)", '3␟0'], ["y''=(1-y^2)y'-y", '0.5␟0'],
    ["x'=y,y'=5(1-x^2)y-x", '0.5␟0', [0, 30]], ["x'=x(1-y),y'=y(x-1)", '2␟1', [0, 20]], ["x'=y,y'=-sin(x)-0.2y", '-4␟3', [0, 30]], ["x'=y,y'=x-x^3", '[0.5,1.5]␟0', [0, 15]], ["x'=10(y-x),y'=x(28-z)-y,z'=x y-8z/3", '1␟1␟20', [0, 8], { half: 50, flat: false }],
    ["x'=-y-z,y'=x+0.2y,z'=0.2+z(x-5.7)", '1␟1␟0', [0, 20], { half: 20, flat: false }], ["x'=1,y'=1/(x^2+y^2)", '-4␟0.5', [0, 9]], ["x'=x^2-y^2,y'=2x y", '0.5␟0.5', [-5, 20]], ["x'=-x/(x^2+y^2)^(3/2)+0 y,y'=-y/(x^2+y^2)^(3/2)", '3␟1', [0, 3]],
  ]) add('微分方程式', eq, [], { set: [`init=${init}`, ...(range ? [t(...range)] : [])], ...opt })
}

function fields() {
  // 成分と、同じ場の別の書き方（手で直したもの）
  const flat = [
    ['(-y,x)', '0-y', 'x'], ['(x,y)', 'x', 'y'], ['(y,x)', 'y', 'x'], ['(x^2,y^2)', 'x x', 'y y'], ['(1,0)', '1', '0'], ['(0,-2)', '0', '-2'], ['(x+y,x-y)', 'y+x', '-y+x'], ['(sin(y),cos(x))', 'sin(y)', 'cos(x)'],
    ['(x/(x^2+y^2),y/(x^2+y^2))', 'x(x^2+y^2)^(-1)', 'y(x^2+y^2)^(-1)'], ['(-y/(x^2+y^2),x/(x^2+y^2))', '-y(x^2+y^2)^(-1)', 'x(x^2+y^2)^(-1)'], ['(1,sin(x))', '1', 'sin(x)'], ['(x y,-y)', 'y x', '-y'], ['(e^x,e^(-x))', 'e^(x)', '1/e^(x)'], ['(abs(x),y)', 'max(x,-x)', 'y'],
    ['(y,-sin(x)-0.2y)', 'y', '-(sin(x)+y/5)'], ['(1,x-y)', '1', 'x-y'], ['(sqrt(x),0)', 'x^(1/2)', '0'], ['(ln(x),y)', 'ln(x)', 'y'], ['(floor(x),1)', 'floor(x)', '1'], ['2(x,y)', '2x', '2y'], ['(x,y)+(1,1)', 'x+1', 'y+1'], ['(x^2-y^2,2x y)', '(x-y)(x+y)', '2x y'],
    ['@grad (x^2+y^2)', '2x', '2y'], ['@grad (x y)', 'y', 'x'], ['@grad (x^3-3x y^2)', '3x^2-3y^2', '-6x y'], ['@grad (sin(x)cos(y))', 'cos(x)cos(y)', '-sin(x)sin(y)'], ['@grad (ln(x^2+y^2))', '2x/(x^2+y^2)', '2y/(x^2+y^2)'], ['@grad (e^(x y))', 'y e^(x y)', 'x e^(x y)'], ['@grad (sqrt(x^2+y^2))', 'x/sqrt(x^2+y^2)', 'y/sqrt(x^2+y^2)'],
  ]
  for (const [src, p, q] of flat) add('矢印', src, [`field=${p};${q}`])
  for (const [src, p, q] of flat.slice(0, 8)) add('矢印', src, [`field=${p};${q}`], { half: 50 })
  for (const [src, p, q] of [flat[0], flat[8], flat[22]]) add('矢印', src, [`field=${p};${q}`], { xy: [2, 2.02, -1, -0.98], half: 0.01 })
  const solid = [
    ['(x,y,z)', 'x', 'y', 'z'], ['(-y,x,0)', '-y', 'x', '0'], ['(y z,z x,x y)', 'z y', 'x z', 'y x'], ['(0,0,1)', '0', '0', '1'], ['(z,0,-x)', 'z', '0', '-x'], ['(-y,x,1)', '-y', 'x', '1'], ['(x,y,-2z)', 'x', 'y', '-2z'], ['(sin(z),cos(x),sin(y))', 'sin(z)', 'cos(x)', 'sin(y)'],
    ['(x/(x^2+y^2+z^2)^(3/2),y/(x^2+y^2+z^2)^(3/2),z/(x^2+y^2+z^2)^(3/2))', 'x(x^2+y^2+z^2)^(-1.5)', 'y(x^2+y^2+z^2)^(-1.5)', 'z(x^2+y^2+z^2)^(-1.5)'], ['@grad (x^2+y^2+z^2)', '2x', '2y', '2z'], ['@grad (x y z)', 'y z', 'x z', 'x y'], ['@grad (x^2-z)', '2x', '0', '-1'],
    ['@rot (-y,x,0)', '0', '0', '2'], ['@rot (y z,0,0)', '0', 'y', '-z'], ['@rot (0,0,x y)', 'x', '-y', '0'], ['@rot (z^2,x^2,y^2)', '2y', '2z', '2x'], ['(1,2,3)×(x,y,z)', '2z-3y', '3x-z', 'y-2x'],
  ]
  for (const [src, ...c] of solid) add('矢印', src, [`field=${c.join(';')}`], { flat: false })
  for (const [name, c] of [['F(x,y)=(y,-x)', ['y', '-x']], ['F(x,y)=(x^2,1)', ['x^2', '1']], ['F(x,y)=(a y,x/a)', ['2y', 'x/2']], ['F(x,y)=(x-a,y+a)', ['x-2', 'y+2']]]) add('矢印', name, [`field=${c.join(';')}`], { params: ['a=2'] })
}

function sequences() {
  const n = ints(0, 20)
  const fib = [1, 1]
  while (fib.length < 30) fib.push(fib.at(-1) + fib.at(-2))
  const fact = (k) => (k < 2 ? 1 : k * fact(k - 1))
  const view = { xy: [-0.5, 20.5, -5, 5] }
  const plain = [
    ['a_(n)=1/n', (k) => 1 / k], ['a_(n)=(-1)^(n)', (k) => (-1) ** k], ['a_(n)=(-1)^(n)/n', (k) => (-1) ** k / k], ['a_(n)=(1+1/n)^(n)', (k) => (k ? (1 + 1 / k) ** k : NaN)], ['a_(n)=sin(n)', Math.sin], ['a_(n)=n/(n+1)', (k) => k / (k + 1)], ['a_(n)=sqrt(n)', Math.sqrt],
    ['a_(n)=2^(-n)', (k) => 2 ** -k], ['a_(n)=ln(n)', Math.log], ['a_(n)=n^(1/n)', (k) => (k ? k ** (1 / k) : NaN)], ['a_(n)=cos(n pi/3)', (k) => Math.cos((k * Math.PI) / 3)], ['a_(n)=mod(n,3)', (k) => k % 3], ['a_(n)=floor(n/4)', (k) => Math.floor(k / 4)], ['a_(n)=gcd(n,4)', (k) => (k % 4 === 0 ? 4 : k % 2 === 0 ? 2 : 1)],
    ['a_(n)=@sum(k,1,n) 1/k', (k) => ints(1, k).reduce((s, j) => s + 1 / j, 0)], ['a_(n)=@sum(k,1,n) 1/k^(2)', (k) => ints(1, k).reduce((s, j) => s + 1 / j ** 2, 0)], ['a_(n)=@sum(k,0,n) 1/k!', (k) => ints(0, k).reduce((s, j) => s + 1 / fact(j), 0)], ['a_(n)=@prod(k,1,n) (1-1/(k+1))', (k) => 1 / (k + 1)], ['a_(n)=n!/n^(n)', (k) => fact(k) / k ** k],
    ['a_(n)=@cases(1, mod(n,2)=0; -2)', (k) => (k % 2 === 0 ? 1 : -2)], ['a_(n)=(n-5)(n-9)/10', (k) => ((k - 5) * (k - 9)) / 10],
  ]
  for (const [src, f] of plain) add('数列', src, dots(n.map((k) => [k, f(k)]).filter((p) => Number.isFinite(p[1]))), view)
  // 漸化式（初項の番号つき）
  const iterate = (first, x0, f, count = 21) => { const v = [[first, x0]]; while (v.length < count) { const [k, x] = v.at(-1); v.push([k + 1, f(x, k)]) } return v.filter((p) => p[0] <= 20 && Number.isFinite(p[1])) }
  for (const [src, init, list] of [
    ['a_(n+1)=a_(n)/2', 'a_1=4', iterate(1, 4, (x) => x / 2)], ['a_(n+1)=a_(n)/2', 'a_0=4', iterate(0, 4, (x) => x / 2)], ['a_(n+1)=(a_(n)+2/a_(n))/2', 'a_1=3', iterate(1, 3, (x) => (x + 2 / x) / 2)], ['a_(n+1)=cos(a_(n))', 'a_0=0', iterate(0, 0, Math.cos)], ['a_(n+1)=-a_(n)', 'a_1=2', iterate(1, 2, (x) => -x)],
    ['a_(n+1)=a_(n)+1/n', 'a_1=-2', iterate(1, -2, (x, k) => x + 1 / k)], ['a_(n+1)=3.2a_(n)(1-a_(n))', 'a_0=0.3', iterate(0, 0.3, (x) => 3.2 * x * (1 - x))], ['a_(n+1)=sqrt(2+a_(n))', 'a_1=0', iterate(1, 0, (x) => Math.sqrt(2 + x))], ['a_(n+1)=a_(n)^(2)-1', 'a_0=0.5', iterate(0, 0.5, (x) => x * x - 1)], ['a_(n+1)=n a_(n)/(n+1)', 'a_1=3', iterate(1, 3, (x, k) => (k * x) / (k + 1))],
    ['a_(n)=a_(n-1)/2+1', 'a_1=-3', iterate(1, -3, (x) => x / 2 + 1)], ['a_(n)=-a_(n-1)+1', 'a_0=3', iterate(0, 3, (x) => 1 - x)],
  ]) add('数列', src, dots(list), { ...view, params: [init], defs: [src] })
  add('数列', 'f_(n+2)=f_(n+1)+f_(n)', dots(ints(1, 20).map((k) => [k, fib[k - 1]]).filter((p) => p[1] <= 400)), { xy: [-0.5, 20.5, -10, 400], params: ['f_1=1', 'f_2=1'], defs: ['f_(n+2)=f_(n+1)+f_(n)'] })
  add('数列', 'a_(n+2)-3a_(n+1)+2a_(n)=0', dots(ints(0, 8).map((k) => [k, 2 ** k - 1])), { xy: [-0.5, 8.5, -10, 300], params: ['a_0=0', 'a_1=1'], defs: ['a_(n+2)-3a_(n+1)+2a_(n)=0'] })
  add('数列', 'a_(n)=2', dots(n.map((k) => [k, 2])), view)
  // 複素数の列: 順に結んだ軌道
  const orbit = (pts) => pts.slice(1).map((p, k) => line(0, 1, `${pts[k][0]}+(${p[0] - pts[k][0]})t`, `${pts[k][1]}+(${p[1] - pts[k][1]})t`))
  // 点の集合
  const box = { half: 2 }
  const sets = [
    ['⦃(1/n,0)∣n∈ℕ,n<=30⦄', ints(1, 30).map((k) => [1 / k, 0])], ['⦃(n,n^(2))∣n∈ℤ,-1<=n,n<=1⦄', [[-1, 1], [0, 0], [1, 1]]], ['⦃(cos(2pi k/7),sin(2pi k/7))∣k∈ℕ,1<=k,k<=7⦄', ints(1, 7).map((k) => [Math.cos((2 * Math.PI * k) / 7), Math.sin((2 * Math.PI * k) / 7)])],
    ['⦃(k/3,(-1)^(k)/2)∣k∈⦃1,2,3,4⦄⦄', ints(1, 4).map((k) => [k / 3, (-1) ** k / 2])], ['⦃(m,n)∣m∈ℤ,n∈ℤ,abs(m)<=1,abs(n)<=1⦄', ints(-1, 1).flatMap((a) => ints(-1, 1).map((b) => [a, b]))], ['⦃(m/2,n/2)∣m∈ℤ,n∈ℤ,0<=m,m<=3,0<=n,n<=m⦄', ints(0, 3).flatMap((a) => ints(0, a).map((b) => [a / 2, b / 2]))],
    ['⦃(1,1),(0,1),(-1,0.5)⦄', [[1, 1], [0, 1], [-1, 0.5]]], ['⦃(x,y)∣x^(2)=1,y^(2)=1⦄', [[1, 1], [1, -1], [-1, 1], [-1, -1]]], ['(1,1.5)', [[1, 1.5]]], ['(sqrt(2),-1)', [[Math.SQRT2, -1]]], ['[(0,0),(1,1)]', [[0, 0], [1, 1]]], ['([-1,0,1],1)', [[-1, 1], [0, 1], [1, 1]]],
    ['⦃z∣(z∈ℂ)∧(z^(3)=1)⦄', ints(0, 2).map((k) => [Math.cos((2 * Math.PI * k) / 3), Math.sin((2 * Math.PI * k) / 3)])], ['⦃z∣(z∈ℂ)∧(z^(4)=-1)⦄', ints(0, 3).map((k) => [Math.cos((Math.PI * (2 * k + 1)) / 4), Math.sin((Math.PI * (2 * k + 1)) / 4)])], ['⦃z∣(z∈ℂ)∧(z^(2)=i)⦄', [[Math.SQRT1_2, Math.SQRT1_2], [-Math.SQRT1_2, -Math.SQRT1_2]]],
    ['⦃(a,b)∣a∈⦃-1,0,1⦄,b∈⦃0,1⦄,a<=b⦄', [[-1, 0], [0, 0], [-1, 1], [0, 1], [1, 1]]], ['⦃(mod(k,3)-1,floor(k/3)/2)∣k∈ℕ,1<=k,k<=8⦄', ints(1, 8).map((k) => [(k % 3) - 1, Math.floor(k / 3) / 2])], ['⦃(n/10,1/n)∣n∈ℕ,n<=15⦄', ints(1, 15).map((k) => [k / 10, 1 / k])],
    ['⦃((-1)^(n)(1+1/n),0)∣n∈ℕ,n<=40⦄', ints(1, 40).map((k) => [(-1) ** k * (1 + 1 / k), 0])], ['⦃(e^(-k/5)cos(k),e^(-k/5)sin(k))∣k∈ℕ,k<=40⦄', ints(1, 40).map((k) => [Math.exp(-k / 5) * Math.cos(k), Math.exp(-k / 5) * Math.sin(k)])],
  ]
  for (const [src, pts] of sets) add('点の集合', src, dots(pts), box)
  const z = [[1, 0]]
  while (z.length < 101) { const [a, b] = z.at(-1); z.push([0.9 * (a * Math.cos(0.5) - b * Math.sin(0.5)), 0.9 * (a * Math.sin(0.5) + b * Math.cos(0.5))]) }
  add('数列', 'p_(n+1)=0.9⟦cos(0.5),-sin(0.5);sin(0.5),cos(0.5)⟧p_(n)', orbit(z.slice(0, 60)), { half: 2, defs: ['p_0=(1,0)', 'p_(n+1)=0.9⟦cos(0.5),-sin(0.5);sin(0.5),cos(0.5)⟧p_(n)'] })
}

function images() {
  const tests = [
    // 領域（G ≤ 0 の形で答えの分かるもの）
    ['⦃(x,y)∣x^(2)+y^(2)<=4⦄', ['in=x^2+y^2-4']], ['⦃(2x,y)∣x^(2)+y^(2)<=4⦄', ['in=x^2/4+y^2-4']], ['⦃(x+y,x-y)∣0<=x<=1,0<=y<=1⦄', ['in=max(max(abs(x-1),abs(y))+min(abs(x-1),abs(y))-1,abs(x-1)+abs(y)-1)']], ['⦃(r cos(s),r sin(s))∣1<=r<=2,0<=s<=pi⦄', ['in=max(max(1-sqrt(x^2+y^2),sqrt(x^2+y^2)-2),-y)']],
    ['⦃(u,u v)∣0<=u<=2,0<=v<=1⦄', ['in=max(max(-y,y-x),x-2)']], ['⦃(u^(2),v)∣-2<=u<=1,-1<=v<=1⦄', ['in=max(max(-x,x-4),abs(y)-1)']], ['⦃(u+v,u v)∣-1<=u<=1,-1<=v<=1⦄', ['in=max(max(y-x^2/4,abs(x)-1-y),abs(x)-2)']], ['⦃(u^(2)-v^(2),2u v)∣0<=u<=1,0<=v<=1⦄', ['in=max(max(-y,y^2/4-1+x),y^2/4-1-x)']],
    ['⦃(s+t,s-t)∣s^(2)+t^(2)<=1,abs(s)<=1,abs(t)<=1⦄', ['in=x^2+y^2-2']], ['⦃(x+1,y-2)∣abs(x)+abs(y)<=2⦄', ['in=abs(x-1)+abs(y+2)-2']], ['⦃(3s,2t)∣0<s<1,0<t<1⦄', ['in=max(max(-x,x-3),max(-y,y-2))']], ['⦃s(1,0)+t(1,2)∣s>=0,t>=0,s+t<=2⦄', ['in=max(max(-y,y/2-x),x-2)']],
    ['⦃(x,y)∣x^(2)<=y,y<=2⦄∪⦃(x,y)∣(x-3)^(2)+y^(2)<=1⦄', ['in=min(max(x^2-y,y-2),(x-3)^2+y^2-1)']], ['⦃(x,y)∣x^(2)+y^(2)<=4⦄∖⦃(x,y)∣x>0⦄', ['in=max(x^2+y^2-4,x)']], ['⦃(x,y)∣x^(2)+y^(2)<=9⦄∩⦃(x,y)∣y>=x⦄', ['in=max(x^2+y^2-9,x-y)']], ['⦃z∣(z∈ℂ)∧(abs(z-1)<=2)⦄', ['in=(x-1)^2+y^2-4']],
    ['⦃z^(2)∣z∈ℂ,abs(z)<=1.5⦄', ['in=x^2+y^2-1.5^4']], ['⦃1/z∣z∈ℂ,1<=abs(z)<=2⦄', ['in=max(1/2-sqrt(x^2+y^2),sqrt(x^2+y^2)-1)']], ['⦃i z∣z∈ℂ,0<=Re(z)<=1,0<=Im(z)<=2⦄', ['in=max(max(-x-2,x),max(-y,y-1))']], ['⦃(a-b,b)∣0<=b<=a,a<=3⦄', ['in=max(max(-x,-y),x+y-3)']],
    ['⦃(t^(3),s)∣-1<=t<=1,0<=s<=1⦄', ['in=max(abs(x)-1,max(-y,y-1))']], ['⦃(e^(s),t)∣0<=s<=1,abs(t)<=1⦄', ['in=max(max(1-x,x-e),abs(y)-1)']], ['⦃(sin(s),t)∣0<=s<=pi,0<=t<=1⦄', ['in=max(max(-x,x-1),max(-y,y-1))']], ['⦃(x,y)∣max(abs(x),abs(y))<=2,x y>=0⦄', ['in=max(max(abs(x),abs(y))-2,-x y)']],
    // 曲線
    ['⦃(t,t^(2))∣-2<=t<=2⦄', [line(-2, 2, 't', 't^2')]], ['⦃(cos(t),sin(t))∣0<=t<=pi⦄', [line(0, 'pi', 'cos(t)', 'sin(t)')]], ['⦃(t^(2),t^(3))∣abs(t)<=1.5⦄', [line(-1.5, 1.5, 't^2', 't^3')]], ['⦃(x+y,x y)∣x^(2)+y^(2)=1⦄', [line(0, '2pi', 'cos(t)+sin(t)', 'cos(t)sin(t)')]], ['⦃(1+2t,3-t)∣0<=t<=1⦄', [line(0, 1, '1+2t', '3-t')]],
    ['⦃(x,x^(2))∣x>=0⦄', [line(0, 5, 't', 't^2')]], ['⦃e^(i t)∣0<=t<=pi/2⦄', [line(0, 'pi/2', 'cos(t)', 'sin(t)')]], ['⦃(t,1/t)∣t>0⦄', [line(0.01, 5, 't', '1/t')]], ['⦃(t,floor(t))∣0<=t<3⦄', [line(0, 0.9999999, 't', '0'), line(1, 1.9999999, 't', '1'), line(2, 2.9999999, 't', '2')]], ['⦃(t,sin(1/t))∣0.05<=t<=1⦄', [line(0.05, 1, 't', 'sin(1/t)')]],
    ['⦃(s,k)∣0<=s<=1,k∈⦃0,1,2⦄⦄', [0, 1, 2].map((k) => line(0, 1, 't', k)).flat()], ['⦃(k s,s)∣0<=s<=1,k∈⦃1,2⦄⦄', [line(0, 1, 't', 't'), line(0, 1, '2t', 't')]], ['⦃(2x,3y)∣x^(2)+y^(2)=1⦄', [line(0, '2pi', '2cos(t)', '3sin(t)')]], ['⦃z^(2)∣z∈ℂ,abs(z)=1.5⦄', [line(0, '2pi', '2.25cos(t)', '2.25sin(t)')]], ['⦃z+1/z∣z∈ℂ,abs(z)=2⦄', [line(0, '2pi', '2.5cos(t)', '1.5sin(t)')]],
    ['⦃t∣1<=t<=3⦄', [line(1, 3, 't', 0)]], ['⦃t^(2)∣-1<=t<=2⦄', [line(0, 4, 't', 0)]], ['⦃sin(t)∣t∈ℝ⦄', [line(-1, 1, 't', 0)]], ['⦃x∣x^(2)<4⦄', [line(-2, 2, 't', 0)]], ['⦃1/x∣1<=x<=4⦄', [line(0.25, 1, 't', 0)]], ['⦃x∣x^(2)>=4⦄', [line(-5, -2, 't', 0), line(2, 5, 't', 0)]], ['⦃x+y∣0<=x<=1,0<=y<=2⦄', [line(0, 3, 't', 0)]],
  ]
  for (const [src, truth] of tests) add('像集合', src, truth)
  for (const [src, truth] of [tests[0], tests[3], tests[6], tests[24], tests[29]]) add('像集合', src, truth, { half: 20 })
  for (const [src, truth] of [tests[0], tests[7], tests[16], tests[27]]) add('像集合', src, truth, { half: 1 })
  // 空間
  const solid = { flat: false, half: 3 }
  add('像集合', '⦃(cos(s),sin(s),t)∣0<=s<=2pi,0<=t<=1⦄', ['face=0;2pi;0;1;cos(u);sin(u);v'], solid)
  add('像集合', '⦃(s,t,s t)∣abs(s)<=1,abs(t)<=1⦄', ['face=-1;1;-1;1;u;v;u v'], solid)
  add('像集合', '⦃(cos(t),sin(t),t/3)∣-6<=t<=6⦄', [line(-6, 6, 'cos(t)', 'sin(t)', 't/3')], solid)
  add('像集合', '⦃(x,y,x^(2)-y^(2))∣x^(2)+y^(2)<=1⦄', ['face=0;1;0;2pi;u cos(v);u sin(v);u^2 cos(2v)'], solid)
  // 範囲で重ねた領域・量化
  const stack = (src, set, truth, opt) => add('重ねた領域', src, truth, { set, defs: [src], ...opt })
  for (const [src, set, g] of [
    ['(x-a)^(2)+y^(2)=1', ['stack=a;-1;1'], 'max((max(abs(x)-1,0))^2+y^2-1,1-(abs(x)+1)^2-y^2)'], ['y=a x', ['stack=a;0;1'], 'y(y-x)'], ['y=x^(2)+a', ['stack=a;0;2'], 'max(x^2-y,y-x^2-2)'], ['x^(2)+y^(2)=a^(2)', ['stack=a;1;2'], 'max(1-x^2-y^2,x^2+y^2-4)'], ['y=a', ['stack=a;-1;2'], 'max(-1-y,y-2)'],
    ['x+a y=1', ['stack=a;-1;1'], '(x+y-1)(x-y-1)'], ['y=sin(x)+a', ['stack=a;0;1'], 'max(sin(x)-y,y-sin(x)-1)'], ['x y=a', ['stack=a;1;3'], 'max(1-x y,x y-3)'], ['y=a x^(2)', ['stack=a;-1;1'], 'abs(y)-x^2'], ['y=2a x-a^(2)', ['stack=a;-3;3'], ''],
    ['y=a^(2)', ['stack=a;-1;2'], 'max(-y,y-4)'], ['(x-a)^(2)+(y-a)^(2)=1', ['stack=a;-2;2'], ''],
  ]) { stack(src, set, [], {}); if (g) stack(src, set, [`in=${g}`], {}) }
  for (const [src, g] of [
    ['@exists(a,0,1) x^(2)+y^(2)<=a', 'x^2+y^2-1'], ['@exists(a,-1,1) (x-a)^(2)+y^(2)<=1', '(max(abs(x)-1,0))^2+y^2-1'], ['@forall(a,-1,1) (x-a)^(2)+y^(2)<=4', '(abs(x)+1)^2+y^2-4'], ['@exists(a,0,2) y=a x', 'y(y-2x)'], ['@forall(a,0,1) y>=a x', 'max(x,0)-y'],
    ['@exists(t) (x=t∧y>=t^(2))', 'x^2-y'], ['@exists(a∈⦃0,2⦄) (x-a)^(2)+y^(2)<=1', 'min(x^2+y^2,(x-2)^2+y^2)-1'], ['@forall(t) y>=2t x-t^(2)', 'x^2-y'], ['@exists(t) y=2t x-t^(2)', 'y-x^2'], ['@exists(a,1,2) x^(2)+y^(2)=a^(2)', 'max(1-x^2-y^2,x^2+y^2-4)'],
    ['@exists(s,0,1) @exists(t,0,1) (x=s+t∧y=s-t)', 'abs(x-1)+abs(y)-1'], ['@exists(a,0,1) (y=a x∧x>=0)', 'max(max(-y,y-x),-x)'],
  ]) add('重ねた領域', src, [`in=${g}`])
  for (const [src, set] of [['(x-a)^(2)+y^(2)+z^(2)=1', ['stack=a;-1;1']], ['z=a(x^(2)+y^(2))', ['stack=a;0;1']], ['x^(2)+y^(2)+z^(2)=a^(2)', ['stack=a;1;2']], ['x^(2)+y^(2)=a z', ['stack=a;0.5;2']], ['z=sin(x)+a y', ['stack=a;-1;1']]]) stack(src, set, [], { flat: false, half: 3 })
}

function complexes() {
  // f(z) と、x・y の実部と虚部で書いた同じ値
  const list = [
    ['z^(2)', '(x^2-y^2)+2i x y'], ['z^(3)', '(x^3-3x y^2)+i(3x^2 y-y^3)'], ['1/z', '(x-i y)/(x^2+y^2)'], ['e^(z)', 'e^(x)(cos(y)+i sin(y))'], ['sin(z)', 'sin(x)cosh(y)+i cos(x)sinh(y)'], ['cos(z)', 'cos(x)cosh(y)-i sin(x)sinh(y)'], ['z^(2)-1', '(x^2-y^2-1)+2i x y'], ['conj(z)', 'x-i y'], ['(z-1)/(z+1)', '((x^2+y^2-1)+2i y)/((x+1)^2+y^2)'],
    ['z^(2)+1', '(x^2-y^2+1)+2i x y'], ['ln(z)', 'ln(x^2+y^2)/2+2i arctan(y/(x+sqrt(x^2+y^2)))'], ['sqrt(z)', 'sqrt((sqrt(x^2+y^2)+x)/2)+i(2floor((sign(y)+1)/2)-1)sqrt((sqrt(x^2+y^2)-x)/2)'], ['i z', '-y+i x'], ['z abs(z)', 'sqrt(x^2+y^2)(x+i y)'], ['sinh(z)', 'sinh(x)cos(y)+i cosh(x)sin(y)'], ['cosh(z)', 'cosh(x)cos(y)+i sinh(x)sin(y)'],
    ['1/(z^(2)+1)', '((x^2-y^2+1)-2i x y)/((x^2-y^2+1)^2+4x^2 y^2)'], ['z+1/z', 'x+x/(x^2+y^2)+i(y-y/(x^2+y^2))'], ['e^(1/z)', 'e^(x/(x^2+y^2))(cos(y/(x^2+y^2))-i sin(y/(x^2+y^2)))'], ['tan(z)', '(sin(2x)+i sinh(2y))/(cos(2x)+cosh(2y))'], ['(z^(2)-1)/(z^(2)+1)', '((x^2-y^2-1)+2i x y)((x^2-y^2+1)-2i x y)/((x^2-y^2+1)^2+4x^2 y^2)'],
  ]
  const spell = (f) => f.replace(/(?<![a-z])z(?![a-z])/g, '(x+i y)')
  for (const [f, v] of list) {
    add('複素数の色', `z=${spell(f)}`, [`value=${v}`], { half: 3, set: ['mode=4'] })
    add('複素数の色', `z=${spell(f)}`, [`value=${v}`], { xy: [0.4, 1.4, 0.3, 1.3], half: 3, set: ['mode=4'] })
    add('複素数の色', `z=${spell(f)}`, [], { half: 3, flat: false, set: [`mode=${1 + (f.length % 4)}`] })
  }
}

function projections() {
  const solid = { flat: false, half: 3 }
  const C = Math.cos(Math.PI / 6).toFixed(15), S = '0.5'
  // 4 次元の曲線・面: 手で回した座標（組の番号 (0,1)=0 (0,2)=1 (0,3)=2 (0,4)=3 (1,2)=4 (1,3)=5 (1,4)=6 (2,3)=7 …）
  const curves = [['(t,t^2,t^3,1)', -1.4, 1.4], ['(cos(t),sin(t),cos(2t),sin(2t))', 0, '2pi'], ['(t,0,0,t)', -2, 2], ['(cos(t),sin(t),t/3,t/4)', -6, 6], ['(t,2t,-t,t^2)', -1, 1], ['(0,cos(t),0,sin(t))', 0, '2pi']]
  const part = (src) => { const v = []; let d = 0, from = 1; for (let k = 1; k < src.length; k++) { const c = src[k]; if (c === '(') d++; if (c === ')' && d-- === 0) { v.push(src.slice(from, k)); break } if (c === ',' && d === 0) { v.push(src.slice(from, k)); from = k + 1 } } return v }
  const turned = { none: (p) => p.slice(0, 3), 2: (p) => [`${C}(${p[0]})-${S}(${p[3]})`, p[1], p[2]], 5: (p) => [p[0], `${C}(${p[1]})-${S}(${p[3]})`, p[2]], 7: (p) => [p[0], p[1], `${C}(${p[2]})-${S}(${p[3]})`], 1: (p) => [`${C}(${p[0]})-${S}(${p[2]})`, p[1], `${S}(${p[0]})+${C}(${p[2]})`], 0: (p) => [`${C}(${p[0]})-${S}(${p[1]})`, `${S}(${p[0]})+${C}(${p[1]})`, p[2]] }
  for (const [src, a, b] of curves)
    for (const k of ['none', 2, 5, 7]) add('射影', src, [line(a, b, ...turned[k](part(src)))], { ...solid, dims: 4, set: [`range=t;${a};${b}`, ...(k === 'none' ? [] : [`turn=${k};30`])] })
  const faces = [['(cos(u),sin(u),cos(v),sin(v))', [0, '2pi', 0, '2pi']], ['(u,v,u v,u^2-v^2)', [-1, 1, -1, 1]], ['(u,v,u^2-v^2,2u v)', [-1, 1, -1, 1]], ['((2+cos(v))cos(u),(2+cos(v))sin(u),sin(v)cos(u/2),sin(v)sin(u/2))', [0, '2pi', 0, '2pi']]]
  for (const [src, r] of faces)
    for (const k of ['none', 2, 7]) add('射影', src, [`face=${r.join(';')};${turned[k](part(src)).join(';')}`], { ...solid, dims: 4, set: [`range=u;${r[0]};${r[1]}`, `range=v;${r[2]};${r[3]}`, ...(k === 'none' ? [] : [`turn=${k};30`])] })
  // 3 次元の回転
  for (const [src, r] of [['(u,v,u^2)', [-1, 1, -1, 1]], ['(cos(u)sin(v),sin(u)sin(v),2cos(v))', [0, '2pi', 0, 'pi']]])
    for (const k of [0, 1]) add('射影', src, [`face=${r.join(';')};${turned[k](part(src)).join(';')}`], { ...solid, set: [`range=u;${r[0]};${r[1]}`, `range=v;${r[2]};${r[3]}`, `turn=${k};30`] })
  // 4 次元の関係の断面 w = c（と、回した断面）。正しい形は、手で代入した面
  const sphere = (r) => `face=0;2pi;0;pi;${r}cos(u)sin(v);${r}sin(u)sin(v);${r}cos(v)`
  for (const [src, set, truth] of [
    ['x^(2)+y^(2)+z^(2)+w^(2)=4', [], sphere('2')], ['x^(2)+y^(2)+z^(2)+w^(2)=4', ['at=3;1'], sphere('sqrt(3)')], ['x^(2)+y^(2)+z^(2)+w^(2)=4', ['at=3;1', 'turn=2;30'], sphere('sqrt(3)')], ['x^(2)+y^(2)+z^(2)=w^(2)', ['at=3;2'], sphere('2')], ['z=x^(2)+y^(2)+w', ['at=3;-1'], 'face=-3;3;-3;3;u;v;u^2+v^2-1'],
    ['z=x y w', ['at=3;0.5'], 'face=-3;3;-3;3;u;v;u v/2'], ['x+y+z+w=1', ['at=3;2'], 'face=-3;3;-3;3;u;v;-1-u-v'], ['x+w=0', ['turn=2;30'], 'face=-3;3;-3;3;0;u;v'], ['z=w', ['turn=7;30'], 'face=-3;3;-3;3;u;v;0'], ['x^(2)+y^(2)=1+w', ['at=3;3'], 'face=0;2pi;-3;3;2cos(u);2sin(u);v'],
    ['w=x^(2)+y^(2)+z^(2)', ['at=3;4'], sphere('2')], ['w=x y z', ['at=3;0'], 'face=-3;3;-3;3;u;v;0␞face=-3;3;-3;3;0;u;v␞face=-3;3;-3;3;u;0;v'],
    // xw を 30° 回して x^2 + w^2/4 … の代わりに、1 次式 2x − w = 0: 回した先の (X, W=0) は x = X cos + W sin, w = −X sin + W cos
    ['2x-w=1', ['turn=2;30'], `face=-3;3;-3;3;1/(2${C}+${S});u;v`.replace(`2${C}`, `2*${C}`)],
  ]) add('射影', src, truth.split(SEP), { ...solid, dims: 4, set })
  // 2D の投影・切り口
  const flat = { half: 3 }
  add('射影', 'x^(2)+y^(2)+z^(2)=4', ['in=x^2+y^2-4'], flat)
  add('射影', 'x^(2)+y^(2)+z^(2)<=4', ['in=x^2+y^2-4'], flat)
  add('射影', 'x^(2)+y^(2)-z=0 z^(2)', ['in=x^2+y^2-3'], flat)
  add('射影', 'x^(2)+z^(2)=1', ['in=abs(x)-1'], flat)
  add('射影', 'x+y+z=0', ['in=abs(x+y)-3'], flat)
  add('射影', 'x^(2)+y^(2)-z^(2)=1', ['in=max(1-x^2-y^2,x^2+y^2-10)'], flat)
  add('射影', '(u,v,u v)', ['in=max(abs(x),abs(y))-1'], { ...flat, set: ['range=u;-1;1', 'range=v;-1;1'] })
  add('射影', '((2+cos(v))cos(u)/2,(2+cos(v))sin(u)/2,sin(v)/2)', ['in=max(0.5-sqrt(x^2+y^2),sqrt(x^2+y^2)-1.5)'], flat)
  add('射影', '(cos(t),sin(t),t)', [line(0, '2pi', 'cos(t)', 'sin(t)')], flat)
  const ring = (r) => line(0, '2pi', `${r}cos(t)`, `${r}sin(t)`)
  for (const [src, truth] of [['x^(2)+y^(2)+z^(2)=4', [ring('2')]], ['z=x^(2)+y^(2)-1', [ring('1')]], ['x+y+z=0', [line(-3, 3, 't', '-t')]], ['z=x y', [line(-3, 3, 't', 0), line(-3, 3, 0, 't')]], ['x^(2)+y^(2)-z^(2)=1', [ring('1')]], ['z=sin(x)-y', [line(-3, 3, 't', 'sin(t)')]], ['(u,v,u^2+v^2-1)', [ring('1')]]])
    add('射影', src, truth, { ...flat, set: ['cut', ...(src.includes('u') ? ['range=u;-2;2', 'range=v;-2;2'] : [])] })
}

// ───────── 決まりから作る式 ─────────

function random() {
  let state = Number(seed) * 7919 + 13
  const next = () => {
    state = (state + 0x6d2b79f5) | 0
    let t = Math.imul(state ^ (state >>> 15), 1 | state)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const pick = (list) => list[Math.floor(next() * list.length)]
  const num = () => pick(['1', '2', '3', '0.5', '1.5', '0.3', '2.5'])
  const expr = (d, vars) => {
    if (d <= 0) return next() < 0.8 ? pick(vars) : num()
    const e = () => expr(d - 1, vars)
    return pick([
      () => `(${e()}+${e()})`, () => `(${e()}-${e()})`, () => `(${e()})(${e()})`, () => `(${e()})/(1+(${e()})^(2))`, () => `((${e()})/(${e()}))`, () => `(${e()})^(2)`, () => `${num()}(${e()})-${num()}`, () => `sin(${e()})`, () => `cos(${e()})`,
      () => `e^(-(${e()})^(2))`, () => `sqrt(${e()})`, () => `abs(${e()})`, () => `ln(${e()})`, () => `arctan(${e()})`, () => `max(${e()},${e()})`, () => `floor(${e()})`, () => `tan(${e()})`,
    ])()
  }
  const uses = (t, v) => (v.length > 1 ? t.includes(v) : new RegExp(`(?<![a-z])${v}(?![a-z])`).test(t))
  const full = (d, vars) => {
    for (let k = 0; k < 300; k++) {
      const t = expr(d, vars)
      if (vars.every((v) => uses(t, v))) return t
    }
    return vars.join('+')
  }
  const real = () => (4 * next() - 2).toFixed(2)
  const conds = (a, b) => pick([() => `${a}^(2)+${b}^(2)<=${num()}`, () => `0<=${a},${a}<=${num()},0<=${b},${b}<=${num()}`, () => `abs(${a})+abs(${b})<${num()}`, () => `0<=${a},${a}<=${b},${b}<=${num()}`, () => `abs(${a})<=1,${a}^(2)<=${b},${b}<=1.5`, () => `${num()}/4<=${a}^(2)+${b}^(2),${a}^(2)+${b}^(2)<=4,abs(${a})<=2,abs(${b})<=2`])()
  const kinds = [
    () => add('微分方程式', `y'=${full(2, ['x', 'y'])}`, [], { set: [`init=[${real()},${real()}]`, ...(next() < 0.3 ? [`start=${real()}`] : [])] }),
    () => add('微分方程式', `y''=${full(1, ['x', 'y'])}-0.3y'`, [], { set: [`init=${real()}␟${real()}`] }),
    () => add('微分方程式', `x'=${full(1, ['x', 'y'])},y'=${full(2, ['x', 'y'])}`, [], { set: [`init=${real()}␟${real()}`, 'range=t;-2;6'] }),
    () => add('矢印', `(${full(2, ['x', 'y'])},${full(1, ['x', 'y'])})`),
    () => add('矢印', `(${full(1, ['x', 'y'])},${full(1, ['y', 'z'])},${full(1, ['x', 'z'])})`, [], { flat: false }),
    () => add('像集合', `⦃(${full(1, ['s', 't'])},${full(1, ['s', 't'])})∣${conds('s', 't')},-3<=s,s<=3,-3<=t,t<=3⦄`),
    () => add('像集合', `⦃(${full(2, ['t'])},${full(1, ['t'])})∣${real()}<=t,t<=3⦄`),
    () => add('像集合', `⦃(${full(1, ['n'])},${full(1, ['n'])})∣n∈ℤ,-9<=n,n<=${pick(['9', '20'])}⦄`),
    () => add('像集合', `⦃${full(2, ['t'])}∣${real()}<=t,t<3⦄`),
    () => add('重ねた領域', `${full(1, ['x', 'a'])}=${full(1, ['y', 'a'])}`, [], { set: [`stack=a;${pick(['-1', '0'])};${num()}`] }),
    () => add('重ねた領域', `y=${full(2, ['x', 'a'])}`, [], { set: [`stack=a;-1;${num()}`] }),
    () => add('射影', `${full(1, ['x', 'z'])}+${full(1, ['y'])}=${num()}`, [], { half: 3 }),
    () => add('射影', `(${full(1, ['u', 'v'])},${full(1, ['u', 'v'])},${full(1, ['u', 'v'])},${full(1, ['u', 'v'])})`, [], { flat: false, half: 3, dims: 4, set: ['range=u;-1;1', 'range=v;0;2', `turn=${pick(['2', '5', '7'])};${Math.floor(next() * 90)}`] }),
    () => add('射影', `(${full(1, ['t'])},${full(1, ['t'])},${full(1, ['t'])},${full(1, ['t'])})`, [], { flat: false, half: 3, dims: 4, set: ['range=t;-2;3', `turn=${pick(['2', '5', '7'])};${Math.floor(next() * 90)}`] }),
    () => add('射影', `(${full(1, ['u', 'v'])},${full(1, ['u', 'v'])},${full(1, ['u', 'v'])})`, [], { half: 3, set: ['range=u;-1;1', 'range=v;0;2'] }),
    () => add('射影', `(t-1)(u,v,${full(1, ['u', 't'])})`, [], { half: 3, set: ['range=u;-1;1', 'range=v;0;2', 'range=t;0;1'] }),
    () => add('複素数の色', `z=${full(2, ['(x+i y)'])}`.replaceAll('max(', '(').replace(/\(([^()]*),([^()]*)\)/g, '($1+$2)').replaceAll('floor(', '('), [], { flat: next() < 0.5, half: 3, set: [`mode=${1 + Math.floor(4 * next())}`] }),
  ]
  for (let k = 0; k < Number(count); k++) kinds[k % kinds.length]()
}

if (what === 'samples') await samples()
else if (what === 'random') random()
else {
  equations()
  fields()
  sequences()
  images()
  complexes()
  projections()
}
writeFileSync(out, lines.join('\n') + '\n')
const tally = new Map()
if (what !== 'samples') for (const l of lines) tally.set(l.split(':')[0], (tally.get(l.split(':')[0]) ?? 0) + 1)
console.log(`行 ${lines.length}${[...tally].map(([k, n]) => ` ${k} ${n}`).join('・')}`)
