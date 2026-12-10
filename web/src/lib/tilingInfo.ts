/**
 * 敷き詰め {p, q}（文書 3 の Y1）の、計算エンジンの値の読み方（three.js を使わない。Worker も読む）。
 * 並びは core/src/hyperbolic.rs の TilingScene::info と同じ
 */
/** 計算エンジンの tiling_info（TilingScene::info）を読んだもの */
export interface TilingInfo {
  /** 計量の g（−1 双曲・0 平面・1 球） */
  g: number
  /** π/p・π/q */
  wp: number
  wq: number
  /** 3 本目の鏡の中心 (c, 0) と半径 r（平面では直線 Re z = c） */
  c: number
  r: number
  /** 多角形の頂点と、頂点の扇の向き a₁・s */
  v: [number, number]
  va: number
  vs: number
  /** 動かす点 a（円板の座標） */
  a: [number, number]
  /** 0 円板・1 上半平面 */
  model: number
  maxFold: number
  /** 内接円の半径（計量で測った長さ） */
  inradius: number
  /** 平面の敷き詰めの平行移動の格子 */
  l1: [number, number]
  l2: [number, number]
  p: number
  q: number
}

/** 計算エンジンの並び（20 個）を読む。長さが違えば undefined */
export function tilingInfo(v: ArrayLike<number>): TilingInfo | undefined {
  if (v.length !== 20) return undefined
  return {
    g: v[0],
    wp: v[1],
    wq: v[2],
    c: v[3],
    r: v[4],
    v: [v[5], v[6]],
    va: v[7],
    vs: v[8],
    a: [v[9], v[10]],
    model: v[11],
    maxFold: v[12],
    inradius: v[13],
    l1: [v[14], v[15]],
    l2: [v[16], v[17]],
    p: v[18],
    q: v[19],
  }
}
