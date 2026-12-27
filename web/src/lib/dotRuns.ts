// 曲線の点の列（NaN で区切った一続きの点 [x, y, z, …]）のうち、長さの無い部分 = 点として描くもの。
// Viewer.ts が点の印を作るのと、式の行の説明の「孤立した点 n 個」を数えるのに使う（three.js を読まない純粋な関数）

/**
 * 曲線の点の列のうち、長さの無い部分（NaN で区切られた一続きの点がすべて同じ位置）を、点として描く位置の列 [x, y, z, …] にする。
 * 複素平面の点（1 + 2i など）や組 (1, 2, 3) は、同じ位置の点の列として届く
 */
export function dotPositions(pts: Float32Array): number[] {
  const out: number[] = []
  const ok = (k: number) => Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2])
  let k = 0
  while (k + 2 < pts.length) {
    if (!ok(k)) {
      k += 3
      continue
    }
    // 一続きの点 [k, end) が、最初の点からどれだけ離れているか
    const [x, y, z] = [pts[k], pts[k + 1], pts[k + 2]]
    let end = k
    let same = true
    while (end + 2 < pts.length && ok(end)) {
      const d = Math.abs(pts[end] - x) + Math.abs(pts[end + 1] - y) + Math.abs(pts[end + 2] - z)
      if (d > 1e-9 * (1 + Math.abs(x) + Math.abs(y) + Math.abs(z))) same = false
      end += 3
    }
    if (same) out.push(x, y, z)
    k = end
  }
  return out
}

/**
 * 線の無い、点だけの並び（sup S の点・連立方程式の解）なら、点の数。線があれば有限な頂点の数（線の切れ目・値の無い所は数えない。全部が値なしなら 0）。点 1 つは同じ位置の頂点 2 つと区切りで届くので、
 * 頂点を数えると 1 点が「3 個の点」になっていた（文書 33 の TI13）
 */
export function pointCount(pts: Float32Array): number {
  // 点だけの並びは、どの点にも区切りがある。長い曲線は初めの一続きで分かる
  const head = dotPositions(pts.subarray(0, 9)).length / 3
  const dots = head === 0 || pts.length < 6 ? [] : dotPositions(pts)
  let [runs, points] = [0, 0]
  for (let k = 0, inside = false; k + 2 < pts.length; k += 3) {
    const ok = Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2])
    if (ok) points++
    if (ok && !inside) runs++
    inside = ok
  }
  return runs === dots.length / 3 ? runs : points
}

/**
 * 媒介変数を使わない組 (p, q)・(1, 2) の行か（計算エンジンの種類の文「点」「点 × 2」「点（不等式で切り取り）」。文書 18 の区切りの決めごと 10）。
 * 計算エンジンでは t の定数の曲線なので、説明に「401 個の点」の大きさは書かない。「点の列の…」「点ごとの…」は当たらない
 */
export function pointKind(kind: string | undefined): boolean {
  return /^点(?:$|[（ ])/.test(kind ?? '')
}

/** 点の数が文にある、数え上げた像集合「像集合（入力 44 組 → 点 23 個）」か。頂点の並びの長さ 69 は点の数ではないので、大きさは書かない */
export function countedKind(kind: string | undefined): boolean {
  return /^像集合（[^）]*入力 [^）]* 組 → 点 [^）]* 個）/.test(kind ?? '')
}

/**
 * 集合の行の種類の文か。描く点の印・線の折れ点の数は、集合の要素の数ではないので、大きさ「3 個の点」を書かない（文書 33 の TI13）。
 * 要素の数・長さが分かるものは、計算エンジンが種類の文に書いてある（「有限集合（2 個: 1, 3）」「長さ 4」）。
 * 定義の行「S の定義」は、式が集合の書き方（`setRow`）のときだけ
 */
export function setKind(kind: string | undefined, setRow: boolean): boolean {
  const k = kind ?? ''
  return /^(?:像集合|点の列の|有限集合|空集合|数直線の集合)/.test(k) || (setRow && /^[^（]+ の定義(?:（|$)/.test(k))
}

/**
 * 曲線の行の説明の大きさ「1,200 個の点」。添えの点の列 `extra` に長さの無い部分（孤立した点。x² + y² = 0 の原点）があれば
 * 「孤立した点 n 個」も書く。曲線が無く点だけなら、点だけを書く（前は描いているのに「0 個の点」と出ていた）。
 * 何も無ければ、図が空なのを書く（値の無い所しか調べていない細い山かもしれないので、「無い」とは言い切らない）
 */
export function curveSizeText(vertices: number, extra?: Float32Array): string {
  const dots = extra ? dotPositions(extra).length / 3 : 0
  const isolated = `孤立した点 ${dots.toLocaleString()} 個`
  if (vertices === 0) return dots > 0 ? isolated : '描ける点が見つかりません'
  const line = `${vertices.toLocaleString()} 個の点`
  return dots > 0 ? `${line} · ${isolated}` : line
}
