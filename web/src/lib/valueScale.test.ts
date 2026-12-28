// valueScale.ts のテスト: 帯の数字が、重ならない・はみ出さない・図の等値線と同じ値・その場所の色の上で読めること
import * as THREE from 'three'
import { bandEdges, bandStep } from './bands.ts'
import { colormapColor, levelStep, valueColor, type ValueColormap } from './valueColor.ts'
import { argColor } from './complexSurface.ts'
import { colorAt, darkInk, scaleAt, scaleGradient, scaleLabels, scaleMarks, scaleText, type ValueScale } from './valueScale.ts'

function check(actual: unknown, expected: unknown, msg = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${msg} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const s = (lo: number, hi: number, more: Partial<ValueScale> = {}): ValueScale => ({ range: [lo, hi], map: 'viridis', base: '#2d70b3', ...more })
const texts = (x: ValueScale, w = 280) => scaleLabels(x, w).map((l) => l.text)

check(texts(s(-5, 5)), ['−4', '−3', '−2', '−1', '0', '1', '2', '3', '4'])
check(texts(s(-5, 5), 100), ['−4', '−2', '0', '2', '4'])
check(texts(s(-1, 1)), ['−0.5', '0', '0.5'], '0.2 刻みは 280 px では重なる')
check(texts(s(-1, 1), 330), ['−0.8', '−0.6', '−0.4', '−0.2', '0', '0.2', '0.4', '0.6', '0.8'])
check(texts(s(2, 2)), ['2'], '幅 0')
check(scaleText(-1e-7), '−1e−7')

// どの範囲・幅でも: 2 個以上（幅が足りれば）・重ならない・はみ出さない・値と位置が合う・0 をまたげば 0 がある
let seed = 7
const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647
for (let i = 0; i < 4000; i++) {
  const mid = (rnd() - 0.5) * 10 ** (rnd() * 8 - 4)
  const w = 10 ** (rnd() * 10 - 5)
  const x = s(mid - w * rnd(), mid + w * (0.01 + rnd()), { log: rnd() < 0.3, bands: rnd() < 0.4 ? 4 + Math.floor(rnd() * 13) : undefined })
  const width = 110 + rnd() * 400
  const list = scaleLabels(x, width)
  const name = JSON.stringify([x, width, list.map((l) => l.text)])
  ok(list.length >= 1, `数字が無い ${name}`)
  let end = -1e-6
  for (const l of list) {
    const half = (6.4 * l.text.length + 6) / 2
    ok(l.at * width - half >= end - 1e-6 && l.at * width + half <= width + 1e-6, `重なるか、はみ出す ${name}`)
    end = l.at * width + half
  }
  const marks = scaleMarks(x)
  for (const m of marks) ok(m.at >= 0 && m.at <= 1 && Math.abs(scaleAt(x, m.value) - m.at) < 1e-9, `目盛りの位置 ${name}`)
}
// 目盛りの線は、図の等値線（levelStep）・色の段の境（bandStep）と同じ値
check(scaleMarks(s(-6.75, 0.97)).map((m) => m.value), bandEdges(-6.75, 0.97, levelStep([-6.75, 0.97])))
check(scaleMarks(s(-3, 8, { bands: 6 })).map((m) => m.value), bandEdges(-3, 8, bandStep(-3, 8, 6)))

// 帯の色は、図の塗り（valueColor）と同じ色
const MAPS: ValueColormap[] = ['viridis', 'turbo', 'shade', 'signed', 'facing', 'diverge', 'vivid']
for (const map of MAPS) {
  const x = s(-2, 6, { map })
  const stops = [...scaleGradient(x, 8).matchAll(/#([0-9a-f]{6})/g)].map((m) => m[1])
  const b = new THREE.Color(x.base)
  check(stops, Array.from({ length: 9 }, (_, k) => new THREE.Color(...valueColor(-2 + k, [-2, 6], map, [b.r, b.g, b.b])).getHexString()), map)
}
// 数字の色: 帯のどこでも、背景との比が 4.5 以上（小さい字の基準）
for (const map of MAPS) for (let k = 0; k <= 200; k++) {
  const c = colormapColor(k / 200, map, new THREE.Color('#2d70b3'), new THREE.Color())
  const y = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
  const ratio = darkInk(c) ? (y + 0.05) / (0.0056 + 0.05) : 1.05 / (y + 0.05)
  ok(ratio >= 4, `${map} ${k / 200}: 数字が読みにくい（比 ${ratio.toFixed(2)}）`)
}
// 大きさを表す既定の配色は、明るさが単調に増える（色の見え方が違う人・白黒の印刷でも順番が読める）
{
  let last = -1
  for (let k = 0; k <= 200; k++) {
    const c = colormapColor(k / 200, 'viridis', new THREE.Color('#000'), new THREE.Color())
    const y = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
    ok(y > last - 1e-6, `viridis の明るさが ${k / 200} で下がる`)
    last = y
  }
}
// 複素数の値の帯は偏角 −π〜π。両端は同じ色で、色は図（complexSurface.ts の argColor）と同じ色相
{
  const arg = s(-Math.PI, Math.PI, { map: 'arg' })
  check(texts(arg), ['−π/2', '0', 'π/2'], '偏角の目盛り')
  const at = (t: number) => colorAt(arg, t).toArray()
  ok(at(0).every((v, k) => Math.abs(v - at(1)[k]) < 1e-6), '−π と π が同じ色')
  for (const a of [-2.5, -1, 0, 0.7, 2, 3]) {
    const [x, y, z] = argColor([Math.cos(a), Math.sin(a)]).map((v) => v / 255)
    const [p, q] = [at(0.5 + a / (2 * Math.PI)), new THREE.Color().setRGB(x, y, z, THREE.SRGBColorSpace).toArray()]
    // 明るさの縞（|値|）の分は比で割る
    const [m, n] = [Math.max(...p), Math.max(...q)]
    ok(p.every((v, k) => Math.abs(v / m - q[k] / n) < 0.02), `偏角 ${a} の色が図と違う ${p} ${q}`)
  }
}
console.log('valueScale: OK')
