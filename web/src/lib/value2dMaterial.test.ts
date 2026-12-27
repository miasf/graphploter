// value2dMaterial.ts のテスト（文書 10 の SL4）。
// - 等値線の太さ: 線の濃さの GLSL（VALUE2D_LINES_GLSL の vLine）を glslEval で計算し、密度 1 − (x² + y² + c²)/4 の円の等値線を
//   半径の向きに画素ごとに足した太さが、内側の円（勾配が小さい）でも外側の円（勾配が大きい）でも、設定の太さの ±0.5 画素以内
// - 見た目の決め方（value2dLook）: 色の範囲・等値線の間隔・色の段・格子線が、メッシュの塗りと同じ決まり
// 画素の色が Rust の値と合うかは tools/gpu-sl4（npm run test:gpu）で、本物の WebGL で確かめる
import { VALUE2D_LINES_GLSL, value2dFragment, value2dLook } from './value2dMaterial.ts'
import { COLORMAP_INDEX, levelStep } from './valueColor.ts'
import { bandStep } from './bands.ts'
import { glslProgram } from './glslEval.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}

/** 線の太さ width 画素の vLine（uniform を数に置き換える。glslEval は uniform を読まない） */
function lines(width: number) {
  const src = VALUE2D_LINES_GLSL.replace(/uniform float \w+;/g, '')
    .replaceAll('uGridWidth', width.toFixed(3))
    .replaceAll('uRatio', '1.0')
  return glslProgram(src)
}

// 等値線の太さ: 半径の向きに 1 画素ずつ進み、線の濃さを足す（= 画素で測った線の太さ）
{
  const h = 0.002 // 1 画素の大きさ
  for (const width of [1, 2, 3]) {
    const g = lines(width)
    for (const c of [0, 1]) {
      for (const scale of [1, 40]) {
        // v = scale · (1 − (r² + c²)/4)。間隔は色の範囲から（scale 倍）
        const step = 0.25 * scale
        const thick: number[] = []
        // 段 v = 0.75, 0.5, 0.25, 0, −0.25, −0.5（× scale）の円: 半径が小さい（勾配 r/2 が小さい）所から大きい所まで
        for (let k = 1; k <= 6; k++) {
          const level = (1 - (k * 0.25)) * scale
          const r2 = 4 * (1 - level / scale) - c * c
          if (!(r2 > 0.01)) continue
          const r0 = Math.sqrt(r2)
          let sum = 0
          for (let i = -40; i <= 40; i++) {
            const r = r0 + (i + 0.37) * h // 画素の中心（線の真ん中からずらす）
            const v = scale * (1 - (r * r + c * c) / 4)
            const grad = scale * (r / 2) * h // 1 画素での値の変化
            sum += g.call('vLine', v, grad, step) as number
          }
          thick.push(sum)
          ok(Math.abs(sum - width) <= 0.5, `太さ ${width}・c = ${c}・${scale} 倍: 半径 ${r0.toFixed(3)} の等値線の太さ ${sum.toFixed(3)}`)
        }
        ok(thick.length >= 3, '測った円が少ない')
        ok(Math.max(...thick) - Math.min(...thick) <= 0.2, `太さ ${width}: 場所で太さが変わる ${thick.map((t) => t.toFixed(3))}`)
      }
    }
    // 線どうしが近づいたら薄くし、2.8 画素より近い所には引かない（一様に塗ると、縮小したとき値の色が見えなくなる）
    const near = [0.05, 0.18, 0.2, 0.25, 0.4, 10].map((w) => g.call('vLine', 0, w, 1) as number)
    ok(near.every((v, i) => i === 0 || v <= near[i - 1]) && near[0] === Math.min(width, 1) && near[4] === 0 && near[5] === 0, `細かい等値線の濃さ ${near}`)
    // 間隔 0・勾配 0・NaN は引かない
    ok(g.call('vLine', 0.5, 0.01, 0) === 0, '間隔 0 で線を引いた')
    ok(g.call('vLine', 0.5, 0, 0.25) === 0, '勾配 0 で線を引いた')
  }
}

// 色の段の境の線（vBand）: 範囲の外には引かない
{
  const g = lines(1)
  ok((g.call('vBand', 0.5, 0.001, 0.25, [0, 1]) as number) > 0.5, '段の境の上で線が無い')
  ok(g.call('vBand', 0.62, 0.001, 0.25, [0, 1]) === 0, '段の真ん中に線がある')
  ok(g.call('vBand', 1.5, 0.001, 0.25, [0, 1]) === 0, '範囲の外に線がある')
}

// 見た目の決め方
{
  const style = { opacity: 1, grid: { enabled: true, x: 1, y: 1, z: 0, width: 1.5 } }
  const a = value2dLook([-4.46, 0.82], style)
  ok(a.range[0] === -4.46 && a.range[1] === 0.82, '計算エンジンの色の範囲')
  ok(a.level === levelStep([-4.46, 0.82]) && a.level > 0, `等値線の間隔は色の範囲から（D9）: ${a.level}`)
  ok(a.colormap === COLORMAP_INDEX.viridis, '既定の色の対応表は viridis')
  ok(a.grid[0] === 1 && a.grid[1] === 1 && a.gridWidth === 1.5 && a.fill === 1, '格子線・塗り')
  ok(a.bandStep === 0, '段なし')
  // 手で書いた色の範囲・z の間隔・色の段・turbo
  const b = value2dLook([-4.46, 0.82], { ...style, paintRange: [0, 1], bands: 5, hidden: { colormap: 'turbo' }, grid: { ...style.grid, z: 0.3 } })
  ok(b.range[0] === 0 && b.range[1] === 1, '手で書いた色の範囲を使う')
  ok(b.level === 0.3, 'z の間隔を手で書けばそれ')
  ok(b.bandStep === bandStep(0, 1, 5), '色の段は色の範囲を 5 段')
  ok(b.colormap === COLORMAP_INDEX.turbo, 'turbo')
  // 壊れた手書きの範囲は使わない。格子線を切れば等値線も引かない
  const c = value2dLook([-1, 1], { ...style, paintRange: [3, 2], grid: { ...style.grid, enabled: false } })
  ok(c.range[0] === -1 && c.range[1] === 1, '壊れた範囲は使わない')
  ok(c.level === 0 && c.grid[0] === 0 && c.grid[1] === 0, '格子線を切ったら線は無し')
  // 半透明: 塗りの濃さと、線の色・濃さはメッシュの塗りと同じ式
  const d = value2dLook([0, 1], { ...style, opacity: 0.4 })
  ok(d.fill === 0.4 && Math.abs(d.gridStrength - 0.9) < 1e-12 && Math.abs(d.gridShade - 0.72) < 1e-12, '半透明の線の色')
}

// フラグメントシェーダー: 計算エンジンの GLSL が先、塗りが後
{
  const f = value2dFragment('#define G_VALUE 1\n#define G_EQ 1\n')
  ok(f.indexOf('#define G_VALUE 1') < f.indexOf('vec3 valueColor(') && f.indexOf('vec3 valueColor(') < f.indexOf('void main()'), '並び')
}

console.log('value2dMaterial.test.ts: 等値線の太さ・見た目の決め方 OK')
