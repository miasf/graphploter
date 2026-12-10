/**
 * リーマン面の分岐点・分岐指数・種数・描いた面の位相を、式の下の表と文にする（文書 1 docs/plan-riemann-topology.md の R3）。
 * 計算エンジンは数だけ返す（MeshResult.riemann_info。R2 の並びの後ろに R3 の並び）。文は画面側で組み立てる。
 *
 * - 分岐点: 周りを 1 周すると値が入れ替わる点。分岐指数は、1 周で順に入れ替わる値の数（√z の原点は 2）
 * - 種数: リーマン面を閉じたとき（無限遠も足したとき）の穴の数。リーマン・フルヴィッツの式 2g − 2 = −2n + Σ(e − 1)
 */
import { topologyComponents } from './topologyText.ts'
import type { TopologyComponent } from './types'

/** 分岐点の場所（エンジンの Place） */
export type RiemannPlace = 'inside' | 'edge' | 'outside' | 'infinity'

export interface RiemannPoint {
  /** 位置（無限遠は null） */
  z: [number, number] | null
  place: RiemannPlace
  /** 対数の分岐点（枚数は無限） */
  log: boolean
  /** 1 周できず、分岐指数が分からない */
  unknown: boolean
  /** 巡回の長さ（長い順。分岐しない枚の 1 も含む） */
  cycles: number[]
}

export interface RiemannSummary {
  /** 枝の数（枚数） */
  sheets: number
  /** 枚数を打ち切った関数か */
  truncated: boolean
  genus: number | null
  /** 種数を出さない理由（エンジンの Why。0 なら出した） */
  why: number
  /** 閉じた面の成分の数 */
  components: number | null
  /** 全部の分岐点（無限遠を含む）の Σ(e − 1) */
  sum: number | null
  points: RiemannPoint[]
  /** 描いた面（範囲の中）の位相 */
  topology: TopologyComponent[]
}

const PLACES: RiemannPlace[] = ['inside', 'edge', 'outside', 'infinity']

/** エンジンの並びを読む。R3 の並びが無い・壊れていれば null */
export function riemannSummary(info: ArrayLike<number> | undefined): RiemannSummary | null {
  if (!info || info.length < 6) return null
  const count = (k: number) => {
    const v = info[k]
    return Number.isInteger(v) && v >= 0 ? v : -1
  }
  const k0 = 6 + 2 * count(5)
  if (count(5) < 0 || info.length < k0 + 5) return null
  const num = (v: number) => (Number.isFinite(v) ? v : null)
  const rows = count(k0 + 4)
  if (rows < 0) return null
  let k = k0 + 5
  const points: RiemannPoint[] = []
  for (let r = 0; r < rows; r++) {
    const c = count(k + 4)
    if (c < 0 || k + 5 + c > info.length) return null
    const place = PLACES[info[k + 2]] ?? 'inside'
    const flags = info[k + 3]
    points.push({
      z: place === 'infinity' ? null : [info[k], info[k + 1]],
      place,
      log: (flags & 1) !== 0,
      unknown: (flags & 2) !== 0,
      cycles: Array.from({ length: c }, (_, i) => info[k + 5 + i]),
    })
    k += 5 + c
  }
  const q = count(k)
  if (q < 0 || k + 1 + 8 * q > info.length) return null
  const flat = Array.from({ length: 8 * q }, (_, i) => info[k + 1 + i])
  return {
    sheets: info[0],
    truncated: info[1] === 1,
    genus: num(info[k0]),
    why: info[k0 + 1],
    components: num(info[k0 + 2]),
    sum: num(info[k0 + 3]),
    points,
    topology: topologyComponents(flat),
  }
}

/** 負の数は − で */
function minus(s: string): string {
  return s.replace(/^-/, '−')
}

/** 実数を有効数字 `digits` 桁で（末尾の 0 は落とす） */
function real(v: number, digits: number): string {
  if (v === 0) return '0'
  const s = Number(v.toPrecision(digits)).toString()
  return minus(s)
}

/** 複素数 a + bi（大きさの `tiny` 倍より小さい部分は 0 とみなす） */
export function complexText(re: number, im: number, digits = 4, tiny = 1e-9): string {
  const scale = Math.max(Math.abs(re), Math.abs(im), 1)
  tiny *= scale
  const a = Math.abs(re) < tiny ? 0 : re
  const b = Math.abs(im) < tiny ? 0 : im
  if (b === 0) return real(a, digits)
  const mag = real(Math.abs(b), digits)
  const imag = mag === '1' ? 'i' : `${mag}i`
  if (a === 0) return b < 0 ? `−${imag}` : imag
  return `${real(a, digits)} ${b < 0 ? '−' : '+'} ${imag}`
}

/** 表の 1 行の「分岐点」の欄 */
export function pointText(p: RiemannPoint): string {
  if (p.place === 'infinity' || !p.z) return '∞'
  if (p.place === 'outside') return `≈ ${complexText(p.z[0], p.z[1], 3, 5e-3)}（範囲の外）`
  const z = complexText(p.z[0], p.z[1])
  return p.place === 'edge' ? `${z}（範囲の縁）` : z
}

/** 表の 1 行の「分岐指数」の欄（「2」「2（2 組）」「3・2」「2（ほかの 2 枚は分岐しない）」） */
export function indexText(p: RiemannPoint): string {
  if (p.unknown) return '分からない（1 周できなかった）'
  if (p.log) return '対数の分岐点（枚数は無限）'
  const big = p.cycles.filter((l) => l > 1)
  const fixed = p.cycles.length - big.length
  if (big.length === 0) return '分岐しない'
  const same = big.every((l) => l === big[0])
  const notes: string[] = []
  if (same && big.length > 1) notes.push(`${big.length} 組`)
  if (fixed > 0) notes.push(`ほかの ${fixed} 枚は分岐しない`)
  const head = same ? String(big[0]) : big.join('・')
  return notes.length > 0 ? `${head}（${notes.join('。')}）` : head
}

/** 表に出す行の数の上限 */
const MAX_ROWS = 10

/** 表の行（分岐点・分岐指数）。無限遠は分岐しなくても最後に出す */
export function riemannRows(s: RiemannSummary): { point: string; index: string }[] {
  const finite = s.points.filter((p) => p.place !== 'infinity')
  const rows = finite.slice(0, MAX_ROWS).map((p) => ({ point: pointText(p), index: indexText(p) }))
  if (finite.length > MAX_ROWS) rows.push({ point: `ほか ${finite.length - MAX_ROWS} 個`, index: '' })
  const inf = s.points.find((p) => p.place === 'infinity')
  if (inf) rows.push({ point: pointText(inf), index: indexText(inf) })
  return rows
}

/** 種数の文（出さないときは理由） */
export function genusText(s: RiemannSummary): string {
  if (s.genus !== null && s.why === 0) {
    const g = s.genus
    const shape = g === 0 ? '球' : `穴が ${g} 個のドーナツ`
    const formula = s.sum !== null ? `（2g − 2 = −2·${s.sheets} + ${s.sum}）` : ''
    return `種数 ${g}: リーマン面を閉じると${shape}${formula}`
  }
  switch (s.why) {
    case 1:
      return s.points.some((p) => p.log) ? '枚数が無限（対数の分岐点がある）なので、種数はありません' : '枚数を打ち切った関数なので、種数は出しません'
    case 2:
      return '描いた面のつながりが分岐指数と合わないので、種数は出しません（値に掛かる極がマスの内側にあるときなど。細かさを変えると直ることがあります）'
    case 3:
      return '分岐点の周りを 1 周できなかったので、種数は出しません'
    case 4:
      return '範囲の外（無限遠まで）を調べきれなかったので、種数は出しません（値が速く大きくなる関数・分岐点が多すぎる関数）'
    case 5:
      return `閉じた面が ${s.components ?? 2} つに分かれるので、種数は 1 つに決まりません（範囲の 1 万倍より遠い分岐点は数えていません）`
    default:
      return '分岐指数の数が合わないので、種数は出しません'
  }
}

/** 描いた面（範囲の中）の位相の文（「描いた面（範囲の中）: χ = −1 · 縁 1 本」） */
export function drawnTopologyText(s: RiemannSummary): string | null {
  const cs = s.topology
  if (cs.length === 0) return null
  const chi = cs.reduce((a, c) => a + c.chi, 0)
  const b = cs.reduce((a, c) => a + c.boundaries, 0)
  const parts = cs.length > 1 ? [`${cs.length} つの部分`] : []
  parts.push(`χ = ${minus(String(chi))}`, `縁 ${b} 本`)
  return `描いた面（範囲の中）: ${parts.join(' · ')}`
}

/** 表の下の文（種数・描いた面の位相） */
export function riemannLines(s: RiemannSummary): string[] {
  const lines = [genusText(s)]
  const t = drawnTopologyText(s)
  if (t) lines.push(t)
  return lines
}
