// 座標面のゆがみ（文書 10 の SL13）の、画面側の決まり（読み方・長さで開く倍率・軸の名前・1 行・印・隅の図の面の補間）
import {
  distortionText,
  infoAt,
  layerAt,
  readSurfaceInfo,
  SURFACE_INFO_LEN,
  SURFACE_LAYER_SIDE,
  SURFACE_LAYERS,
  surfaceMarks,
  surfaceNodes,
  unrollable,
  unrolledName,
  unrollScale,
  type SurfaceInfo,
  type SurfaceShapeData,
} from './surfaceShape.ts'

/** 小さな expect（このリポジトリのテストは node で直に流すスクリプト） */
function expect(a: unknown) {
  const fail = (m: string) => {
    throw new Error(`${JSON.stringify(a)}: ${m}`)
  }
  return {
    toBe: (b: unknown) => void (Object.is(a, b) || fail(`→ ${JSON.stringify(b)}`)),
    toEqual: (b: unknown) => void (JSON.stringify(a) === JSON.stringify(b) || fail(`→ ${JSON.stringify(b)}`)),
    toBeNull: () => void (a === null || fail('→ null')),
    toBeCloseTo: (b: number, d: number) => void (Math.abs((a as number) - b) < 10 ** -d / 2 || fail(`→ ${b}`)),
    toBeGreaterThan: (b: number) => void ((a as number) > b || fail(`> ${b}`)),
    toBeLessThan: (b: number) => void ((a as number) < b || fail(`< ${b}`)),
    toContain: (b: string) => void ((a as string).includes(b) || fail(`∋ ${b}`)),
  }
}
const describe = (_: string, f: () => void) => f()
const it = (name: string, f: () => void) => {
  try {
    f()
  } catch (e) {
    throw new Error(`${name}: ${e instanceof Error ? e.message : e}`)
  }
}

const base: SurfaceInfo = { seam: [false, false], pole: [false, false, false, false], collapsed: false, scale: null, conformal: false, equalArea: false, distance: true }

/** 円柱 ρ = c（ρ ∈ [0, 2]）: 横の倍率は c、奥は 1。c = 0 はつぶれ */
function cylinder(): SurfaceShapeData {
  const cs = surfaceNodes(0, 2)
  const infos = cs.map((c): SurfaceInfo => (c === 0 ? { ...base, collapsed: true } : { ...base, seam: [true, false], scale: [c, 1], equalArea: true }))
  return { cs, infos, layers: null, lo: 0, hi: 2 }
}

describe('座標面のゆがみ（SL13）', () => {
  it('チェビシェフ・ロバットの点は小さい順で、端はちょうど範囲の端', () => {
    const cs = surfaceNodes(0, 2)
    expect(cs.length).toBe(65)
    expect(cs[0]).toBe(0)
    expect(cs[64]).toBe(2)
    for (let k = 1; k < 65; k++) expect(cs[k]).toBeGreaterThan(cs[k - 1])
    expect(cs[32]).toBeCloseTo(1, 12)
  })

  it('計算担当の数の列を読む（13 個ずつ）', () => {
    const v = new Float64Array(2 * SURFACE_INFO_LEN)
    v.set([1, 0, 0, 0, 1, 1, 0, 1, 2, 1, 0, 1, 1], 0)
    v.set([0, 0, 0, 0, 0, 0, 1, 0, NaN, NaN, 0, 0, 1], SURFACE_INFO_LEN)
    const r = readSurfaceInfo(v, [1, 0])!
    expect(r[0]).toEqual({ seam: [true, false], pole: [false, false, true, true], collapsed: false, scale: [2, 1], conformal: false, equalArea: true, distance: true })
    expect(r[1].collapsed).toBe(true)
    expect(r[1].scale).toBeNull()
    expect(readSurfaceInfo(v, [1])).toBeNull()
  })

  it('長さで開く倍率は両隣の点の線形補間（円柱の横の幅は 2πc に合わせて変わる）', () => {
    const d = cylinder()
    expect(unrollable(d)).toBe(true)
    for (const c of [0.3, 0.77, 1, 1.5, 1.99]) {
      const s = unrollScale(d, c)!
      expect(s[0]).toBeCloseTo(c, 12)
      expect(s[1]).toBe(1)
    }
    // つぶれた c では開かない
    expect(unrollScale(d, 0)).toBeNull()
  })

  it('長さを保たない点があれば開けない', () => {
    const d = cylinder()
    d.infos[10] = { ...d.infos[10], scale: null }
    expect(unrollable(d)).toBe(false)
    expect(unrollable(null)).toBe(false)
  })

  it('開いた図の軸の名前: 倍率が固定した座標なら「ρθ」、1 なら元の名前', () => {
    const d = cylinder()
    expect(unrolledName(d, 0, 'θ', 'ρ')).toBe('ρθ')
    expect(unrolledName(d, 1, 'z', 'ρ')).toBe('z')
    const odd: SurfaceShapeData = { ...d, infos: d.infos.map((i) => (i.scale ? { ...i, scale: [3, 1] as [number, number] } : i)) }
    expect(unrolledName(odd, 0, 'θ', 'ρ')).toBe('θ（長さ）')
  })

  it('ゆがみの 1 行', () => {
    expect(distortionText({ ...base, scale: [2, 1] }, true, 'ρ')).toBe('長さ・角度・面積は本当の値（開いた図）')
    expect(distortionText({ ...base, scale: [2, 1] }, false, 'ρ')).toContain('長さで開く')
    expect(distortionText({ ...base, scale: [1, 1] }, false, 'z')).toBe('長さ・角度・面積は本当の値（開いた図）')
    expect(distortionText({ ...base, conformal: true }, false, 'a')).toBe('角度は正しい（長さ・面積はゆがむ）')
    expect(distortionText({ ...base, equalArea: true }, false, 'a')).toBe('面積の比は正しい（長さ・角度はゆがむ）')
    expect(distortionText(base, false, 'r')).toBe('長さ・角度・面積がゆがむ')
    expect(distortionText({ ...base, collapsed: true }, false, 'r')).toBe('この r では面がつぶれています')
  })

  it('印: 球 r = c（横 φ）は左右が継ぎ目、上下が極。つぶれていれば印なし', () => {
    const sphere: SurfaceInfo = { ...base, seam: [true, false], pole: [false, false, true, true] }
    expect(surfaceMarks(sphere)).toEqual({ seam: [true, false], pole: [false, false, true, true] })
    expect(surfaceMarks({ ...sphere, collapsed: true })).toBeNull()
    expect(surfaceMarks(base)).toBeNull()
    const d: SurfaceShapeData = { cs: [0, 1], infos: [base, sphere], layers: null, lo: 0, hi: 1 }
    expect(infoAt(d, 0.8)).toBe(sphere)
  })

  it('隅の図の面: 球 r = c の 17 枚の間の c でも、点の原点からの距離は c（1 % 以内）', () => {
    const lo = 0.5
    const hi = 2.5
    const per = SURFACE_LAYER_SIDE * SURFACE_LAYER_SIDE
    const layers = new Float32Array(SURFACE_LAYERS * per * 3)
    for (let k = 0; k < SURFACE_LAYERS; k++) {
      const r = lo + ((hi - lo) * k) / (SURFACE_LAYERS - 1)
      for (let j = 0; j < SURFACE_LAYER_SIDE; j++) {
        for (let i = 0; i < SURFACE_LAYER_SIDE; i++) {
          const ph = (2 * Math.PI * i) / (SURFACE_LAYER_SIDE - 1)
          const th = (Math.PI * j) / (SURFACE_LAYER_SIDE - 1)
          const o = 3 * (k * per + j * SURFACE_LAYER_SIDE + i)
          layers[o] = r * Math.sin(th) * Math.cos(ph)
          layers[o + 1] = r * Math.sin(th) * Math.sin(ph)
          layers[o + 2] = r * Math.cos(th)
        }
      }
    }
    const out = new Float32Array(per * 3)
    for (const c of [0.5, 0.61, 1.234, 2.0, 2.5, 9]) {
      layerAt(layers, lo, hi, c, out)
      const want = Math.min(hi, Math.max(lo, c))
      for (let j = 0; j < per; j++) {
        const r = Math.hypot(out[3 * j], out[3 * j + 1], out[3 * j + 2])
        expect(Math.abs(r - want)).toBeLessThan(0.01 * want)
      }
    }
  })
})

console.log('surfaceShape.test.ts: ok')
