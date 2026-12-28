// 式の表（web/scripts/sample-rows.mjs の TSV）の 1 行を、画面と同じ入口（wasm の plot）で描く。run.mjs が使う。
//
// 計算エンジンが読む時計（performance.now）は、呼ぶたびに決まった分だけ進む作り物に替える。計算エンジンは時間で
// 細かさや仕事の区切りを変えるので、本物の時計のままだと、版によって（同じ版でも）仕事の量も結果も変わってしまう。
// 呼ぶ回数は計算の順で決まるから、作り物なら、どの版も全く同じ仕事をして、結果のビットまで比べられる。
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

const real = performance.now.bind(performance)
let fake = 0
/** 1 回読むたびに進む分（ms） */
const TICK = 0.02
globalThis.performance.now = () => (fake += TICK)
export const clock = real

export function readRows(file) {
  return readFileSync(file, 'utf8').split('\n').filter(Boolean).map((line) => {
    const [name, dims, flat, view, params, defs, src] = line.split('\t')
    return { name, dims: Number(dims), flat: flat === '1', view: Float64Array.from(view.split(','), Number), params: params.split('␞').filter(Boolean), defs: defs.replaceAll('␞', '\n'), src }
  })
}

let count = 0
/** 新しい実体（前の行の覚えを残さない）。翻訳した機械語は module が持つので、温まりは引きつがれる */
export async function fresh(glue, module) {
  const api = await import(`${pathToFileURL(glue).href}?n=${count++}`)
  api.initSync({ module })
  return api
}

const TAU = 2 * Math.PI
function draw(api, src, defs, names, values, r) {
  api.definitions(defs)
  return api.plot(src, r.view, 100, 60, 't,u,v', new Float64Array([0, TAU, 0, TAU, 0, TAU]), names.join(','), new Float64Array(values), '', r.dims,
    new Uint32Array([0, 1, 2]), new Float64Array(r.dims), new Float64Array(2 * r.dims).fill(NaN), '', new Float64Array(0), 16, new Float64Array(10), new Float64Array(5),
    0, 0, false, r.flat, 1, false, 0)
}

/** 欄か関数かによらず、結果の 1 つの値を読む */
const read = (m, key) => (typeof m[key] === 'function' ? m[key]() : m[key])

/** 1 行を描き、結果（MeshResult か、誤りの文）と、描いた時間（ms。本物の時計）を返す */
export function drawRow(api, r) {
  fake = 0
  const names = []
  const values = []
  const t0 = real()
  for (const p of r.params) {
    try {
      const m = draw(api, p, '', names, values, r)
      const [name, value] = [read(m, 'param_name'), read(m, 'param_value')]
      if (value.length === 2 && name !== '' && !names.includes(name)) {
        names.push(name)
        values.push(...value)
      }
      m.free()
    } catch (e) {
      if (e instanceof WebAssembly.RuntimeError) return { error: `止まった: ${e.message}`, ms: real() - t0 }
    }
  }
  try {
    const mesh = draw(api, r.src, r.defs, names, values, r)
    return { mesh, ms: real() - t0 }
  } catch (e) {
    return { error: `${e instanceof WebAssembly.RuntimeError ? '止まった: ' : ''}${e?.message ?? e}`, ms: real() - t0 }
  }
}

/**
 * 出力の全部の欄（座標・線・文・印）のビットの指紋を 2 つ返す: そのままのもの・境目の線（take_outline）を線の集まりとして見たもの。
 * std の HashMap の種は、wasm では番地から決まる。境目の線は HashMap をたどって並ぶので、中身が同じでも、
 * 組み立てが変わると線の順だけが変わる（ネイティブでは、同じ実行ファイルでも流すたびに変わる）
 */
export function fingerprint(out) {
  const values = []
  if (out.error !== undefined) values.push(['', out.error])
  else {
    const proto = Object.getPrototypeOf(out.mesh)
    for (const key of Object.getOwnPropertyNames(proto).sort()) {
      if (key === 'constructor' || key === 'free' || key.startsWith('__')) continue
      const d = Object.getOwnPropertyDescriptor(proto, key)
      if (d.get) values.push([key, d.get.call(out.mesh)])
      else if (typeof d.value === 'function' && d.value.length === 0) values.push([key, d.value.call(out.mesh)])
    }
  }
  return [hash(values.map((v) => v[1])), hash(values.map(([key, v]) => (key === 'take_outline' ? lineSet(v) : v)))].join('\t')
}

/** NaN の点で区切った線を、ビットの文字にして並べ替える */
function lineSet(v) {
  const bits = new Uint32Array(v.slice().buffer)
  const lines = []
  let line = []
  for (let i = 0; i < v.length; i += 3) {
    if (Number.isNaN(v[i])) {
      lines.push(line.join())
      line = []
    } else line.push(bits[i], bits[i + 1], bits[i + 2])
  }
  lines.push(line.join())
  return lines.sort()
}

function hash(values) {
  let [a, b] = [0x811c9dc5, 0x1000193]
  const eat = (x) => {
    a = Math.imul(a ^ x, 0x01000193)
    b = Math.imul(b ^ x ^ (a >>> 13), 0x5bd1e995)
  }
  const value = (v) => {
    if (typeof v === 'string') for (let i = 0; i < v.length; i++) eat(v.charCodeAt(i))
    else if (typeof v === 'boolean') eat(v ? 1 : 0)
    else if (typeof v === 'number') value(new Float64Array([v]))
    else if (ArrayBuffer.isView(v)) {
      const bytes = new Uint8Array(v.buffer, v.byteOffset, v.byteLength).slice()
      eat(v.length)
      const n = bytes.length >> 2
      const words = new Uint32Array(bytes.buffer, 0, n)
      for (let i = 0; i < n; i++) eat(words[i])
      for (let i = 4 * n; i < bytes.length; i++) eat(bytes[i])
    } else if (Array.isArray(v)) v.forEach((x) => (eat(1), value(x)))
  }
  value(values)
  return (a >>> 0).toString(16).padStart(8, '0') + (b >>> 0).toString(16).padStart(8, '0')
}
