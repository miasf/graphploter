// 分割の行（文書 28 の 2.2）の LaTeX の、点の並び `[…]`・`\operatorname{partition}(…)` に点を足す・消す。
// ほかの点の書き方（\frac13・スライダー）はそのまま残す。足す所の番号は計算エンジンが決める（core/src/views/partition.rs）

/** 点の並びの場所: 中身の始まりと終わり、点ごとの [始まり, 終わり) */
interface ListPlace {
  from: number
  to: number
  items: [number, number][]
}

const OPEN = /^(?:\\left\s*)?([[(])|^\\lbrack/
const SPACE = /^(?:\\[,;: !]|\s|~)+/

/** 行の右辺が、点を 3 つ以上（`[…]` なら 2 つ以上）並べた 1 つの括弧なら、その場所。ほか（`partition([0,1],n)`・鎖・{x_k}）は null */
function listPlace(latex: string): ListPlace | null {
  const eq = latex.indexOf('=')
  if (eq < 0) return null
  let at = eq + 1
  const skip = () => {
    at += SPACE.exec(latex.slice(at))?.[0].length ?? 0
  }
  skip()
  const name = /^\\operatorname\s*\{partition\}/.exec(latex.slice(at))
  if (name) at += name[0].length
  skip()
  let open = OPEN.exec(latex.slice(at))
  if (!open || (!name && open[1] === '(')) return null
  // partition([0, 0.3, 1]) は中の角括弧
  if (name) {
    const inner = at + open[0].length
    const second = OPEN.exec(latex.slice(inner))
    if (second && second[1] !== '(') {
      const place = itemsFrom(latex, inner + second[0].length)
      return place && place.items.length > 2 && /^\s*(?:\\right\s*)?(?:\]|\\rbrack)\s*(?:\\right\s*)?\)\s*$/.test(latex.slice(place.to)) ? place : null
    }
  }
  const place = itemsFrom(latex, at + open[0].length)
  open = null
  return place && place.items.length > 1 && /^\s*(?:\\right\s*)?(?:\]|\\rbrack|\))\s*$/.test(latex.slice(place.to)) ? place : null
}

/** 位置 from から、対の閉じ括弧までを、いちばん外のカンマで分ける */
function itemsFrom(latex: string, from: number): ListPlace | null {
  const items: [number, number][] = []
  let depth = 0
  let start = from
  for (let k = from; k < latex.length; k++) {
    const rest = latex.slice(k)
    const command = /^\\(?:[A-Za-z]+|.)/.exec(rest)
    if (command) {
      if (command[0] === '\\left') {
        depth++
        // \left の次の括弧は、もう数えた
        k += command[0].length + (/^\s*/.exec(latex.slice(k + command[0].length))?.[0].length ?? 0)
        continue
      }
      if (command[0] === '\\right' || command[0] === '\\rbrack') {
        if (depth === 0) {
          items.push([start, k])
          return { from, to: k, items }
        }
        depth--
        if (command[0] === '\\right') k += command[0].length + (/^\s*/.exec(latex.slice(k + command[0].length))?.[0].length ?? 0)
        else k += command[0].length - 1
        continue
      }
      if (command[0] === '\\lbrack') depth++
      k += command[0].length - 1
      continue
    }
    const c = latex[k]
    if (c === '(' || c === '[' || c === '{') depth++
    else if (c === ')' || c === ']' || c === '}') {
      if (depth === 0) {
        items.push([start, k])
        return { from, to: k, items }
      }
      depth--
    } else if (c === ',' && depth === 0) {
      items.push([start, k])
      start = k + 1
    }
  }
  return null
}

/** k 番目（0 から）の点の前に、数の文を入れた LaTeX。点の並びの行でなければ null */
export function putItem(latex: string, k: number, text: string): string | null {
  const place = listPlace(latex)
  if (!place || k < 0 || k > place.items.length) return null
  if (k === place.items.length) return `${latex.slice(0, place.to)},${text}${latex.slice(place.to)}`
  const at = place.items[k][0]
  return `${latex.slice(0, at)}${text},${latex.slice(at)}`
}

/** k 番目の点を消した LaTeX。点の並びの行でない・点が 2 つしか無いときは null */
export function dropItem(latex: string, k: number): string | null {
  const place = listPlace(latex)
  if (!place || k < 0 || k >= place.items.length || place.items.length <= 2) return null
  const [from, to] = place.items[k]
  // 終わりの点は前のカンマごと、ほかは後ろのカンマごと
  return k === place.items.length - 1 ? latex.slice(0, from - 1) + latex.slice(to) : latex.slice(0, from) + latex.slice(to + 1)
}

/** 図をたたいて点を足せる行か */
export const canPutItem = (latex: string) => listPlace(latex) !== null

/** 増える順の点 `nodes` の中で、値 v を入れる番号。もうある点と同じなら null */
export function cutIndex(nodes: ArrayLike<number>, v: number): number | null {
  let k = 0
  while (k < nodes.length && nodes[k] < v) k++
  // 絵の座標は 32 ビットの数なので、その丸めの分だけ近ければ同じ点
  const near = (a: number | undefined) => a !== undefined && Math.abs(a - v) <= 1e-6 * Math.max(1e-6, Math.abs(v))
  return !Number.isFinite(v) || near(nodes[k]) || near(nodes[k - 1]) ? null : k
}
