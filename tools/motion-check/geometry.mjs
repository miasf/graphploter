// node tools/motion-check/geometry.mjs web/before-geometry web/src/wasm-core
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

const dirs = process.argv.slice(2)
if (!dirs.length) dirs.push('web/src/wasm-core')
const cores = await Promise.all(dirs.map(async path => {
  const dir = pathToFileURL(path + '/')
  const api = await import(new URL('graph_core.js', dir))
  await api.default({ module_or_path: readFileSync(new URL('graph_core_bg.wasm', dir)) })
  return api
}))
const cases = [
  [true, 'x^2+y^2=4+a'],
  [true, 'sin(6*x)*cos(7*y)=a'],
  [true, '1/(x-a)=y'],
  [true, '(x^2+y^2-1-a)^2=0'],
  [true, '(x^2+y^2-1-a)*(1+x^2+y^2)*(2+sin(x+y))=0'],
  [false, 'x^2+y^2+z^2=4+a'],
  [false, '(z-sin(x)*cos(y)-a)*(1+x^2+y^2+z^2)=0'],
  [false, 'sin(3*x)*cos(3*y)+sin(3*y)*cos(3*z)+sin(3*z)*cos(3*x)=a'],
  [false, '((2+cos(t_2))*cos(t_1),(2+cos(t_2))*sin(t_1),sin(t_2)+a)', true],
]
console.log(process.version, dirs)
for (const [flat, expr, param] of cases) {
  const times = cores.map(() => [])
  let vertices
  for (let frame = -4; frame < 20; frame++) {
    let ref
    for (let j = 0; j < cores.length; j++) {
      const i = frame % 2 ? cores.length - 1 - j : j
      const start = performance.now()
      const m = cores[i].plot(expr, [-3,3,-3,3,-3,3], 150, flat ? 160 : 64,
        param ? 't1,t2' : '', param ? [0,2*Math.PI,0,2*Math.PI] : [],
        'a', [0.127 + frame/1024,0], '', 3, [0,1,2], [0,0,0], Array(6).fill(NaN),
        '', [], 16, Array(10).fill(0), Array(5).fill(0), 0, 0, false, flat, 1, false, 0)
      const buffers = [m.take_positions(), m.take_indices(), m.take_normals()]
      m.free()
      if (frame >= 0) times[i].push(performance.now()-start)
      vertices = buffers[0].length/3
      if (!vertices || !buffers[0].some(Number.isFinite)) throw Error('empty: '+expr)
      if (ref && buffers.some((b,k) => b.length !== ref[k].length || b.some((x,n) => !Object.is(x,ref[k][n])))) {
        throw Error('mesh changed: '+expr+' frame '+frame)
      }
      ref = buffers
    }
  }
  console.log(expr, vertices, ...times.map(a => {
    a.sort((x,y) => x-y)
    return [(a[9]+a[10])/2,a[18],a[19]].map(x => x.toFixed(2)).join('/')
  }))
}
