// 値の色の配色のテスト: 種類の名前どおりに読めるか（大きさ = 明るさが一方向、正負 = 真ん中が中間の色、一周 = 両端がつながる）、逆順、保存データ
import * as THREE from 'three'
import { PALETTE_PRESETS } from './fractalColor.ts'
import { isDiverging, rampColor, savedColors } from './valueRamp.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
const c = new THREE.Color()
/** 見た目の明るさ（CIE L*。0〜100） */
const light = (palette: string, t: number, reverse = false) => {
  rampColor({ palette, reverse }, t, c)
  const y = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
  return y > 0.008856 ? 116 * Math.cbrt(y) - 16 : 903.3 * y
}
const bad: string[] = []
for (const p of PALETTE_PRESETS) {
  const L = Array.from({ length: 101 }, (_, k) => light(p.id, k / 100))
  const steps = L.slice(1).map((v, k) => v - L[k])
  if (p.kind === 'size') {
    const up = L[100] > L[0]
    if (!steps.every((d) => (up ? d : -d) > -0.3)) bad.push(`${p.id}: 明るさが一方向でない`)
    if (Math.abs(L[100] - L[0]) < 45) bad.push(`${p.id}: 明るさの差が ${Math.abs(L[100] - L[0]).toFixed(0)} しかない`)
  }
  if (p.kind === 'sign') {
    if (!isDiverging({ palette: p.id })) bad.push(`${p.id}: 正負の配色と判定されない`)
    rampColor({ palette: p.id }, 0.5, c)
    if (Math.max(c.r, c.g, c.b) - Math.min(c.r, c.g, c.b) > 0.08) bad.push(`${p.id}: 真ん中に色味がある`)
    // 両側それぞれで、真ん中から端へ明るさが一方向
    const side = (a: number[]) => a.every((d) => d > -0.3) || a.every((d) => d < 0.3)
    if (!side(steps.slice(0, 50)) || !side(steps.slice(50))) bad.push(`${p.id}: 片側の明るさが一方向でない`)
  } else if (p.kind === 'size' && isDiverging({ palette: p.id })) bad.push(`${p.id}: 大きさの配色が正負と判定される`)
  if (p.kind === 'cycle') {
    const [a, b] = [rampColor({ palette: p.id }, 0, new THREE.Color()), rampColor({ palette: p.id }, 1, new THREE.Color())]
    if (Math.hypot(a.r - b.r, a.g - b.g, a.b - b.b) > 1e-6) bad.push(`${p.id}: 両端がつながらない`)
  }
}
ok(bad.length === 0, bad.join('\n'))
ok(Math.abs(light('magma', 0.2) - light('magma', 0.8, true)) < 1e-6, '逆順')
ok(JSON.stringify(savedColors({ palette: 'magma', reverse: true, x: 1 })) === '{"palette":"magma","reverse":true}', '保存')
ok(savedColors({ palette: '無い配色' }) === undefined && savedColors(null) === undefined && savedColors({}) === undefined, '使えない保存データ')
ok(savedColors({ palette: { stops: [[0, '#000000'], [1, '#ffffff']] } }) !== undefined, '自分の配色')
console.log('valueRamp: OK')
