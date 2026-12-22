// 等間隔に並ぶ見出し（表・格子の行と列の番号）を見つける。画面で重なるときに 2 個・4 個…おきに間引くため（間引くのは glyphText.ts のシェーダー）

/** 並びの中の番号と、隣までの間隔（図形の座標）、並びの中でいちばん長い字 */
export interface Thin {
  k: number
  gap: readonly [number, number]
  widest: string
}

interface At {
  text: string
  at: readonly [number, number, number]
}

/** これより短い並びは間引かない（座標の札・数個の点の名前を消さない） */
const MIN_RUN = 6

/** 続いた見出しのうち、横か縦にまっすぐ等間隔に並ぶもの（ほかは null） */
export function evenRuns(labels: readonly At[]): (Thin | null)[] {
  const out: (Thin | null)[] = labels.map(() => null)
  const step = (i: number) => [0, 1, 2].map((c) => labels[i + 1].at[c] - labels[i].at[c])
  for (let i = 0; i + 1 < labels.length; ) {
    const d = step(i)
    const size = Math.hypot(...d)
    let j = i + 1
    while (j + 1 < labels.length && step(j).every((v, c) => Math.abs(v - d[c]) <= 1e-6 * size)) j++
    const straight = size > 0 && d[2] === 0 && (d[0] === 0 || d[1] === 0)
    if (straight && j - i + 1 >= MIN_RUN) {
      let widest = ''
      for (let k = i; k <= j; k++) if (labels[k].text.length > widest.length) widest = labels[k].text
      for (let k = i; k <= j; k++) out[k] = { k: k - i, gap: [Math.abs(d[0]), Math.abs(d[1])], widest }
      i = j + 1
    } else i++
  }
  return out
}
