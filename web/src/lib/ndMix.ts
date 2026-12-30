// 射影の奥行きの向き: 4 次元以上の見方で、見えない座標（画面に出していない座標）の 1 次結合を、透視の奥行きにする。
//   奥行き d = Σ cₖ xₖ（k は見えない座標。Σ cₖ² = 1）、像 y = v / (1 − d/D)
// 係数は角度で決める: 奥行きの座標の向き e から始めて、ほかの見えない座標 r₁, r₂, … の順に c ← cos θ·c + sin θ·e_r。
// どの角度でも長さは 1 のまま。全部 0° なら、もとの射影（奥行きの座標だけ）と同じ。
// 中身は、世界の回転 W の後の、見えない座標の中だけの直交変換 R（画面の 3 行は変えない）。式の点・計算した値は変えず、像の倍率だけが変わる。

import type { NdView } from './ndView.ts'

export interface DepthMix {
  /** 座標の番号 → 角度（度）。奥行きの座標そのものは、180 なら逆向き（見えない座標が 1 つだけの 4 次元で使う） */
  at: Record<string, number>
  /** 向きを選ぶ前は、隠れた座標を落とすだけだった（もとの射影に戻すとき、そこへ戻す） */
  from?: 'keep'
}

/** 保存データから。読めない・全部 0 なら undefined */
export function savedMix(raw: unknown): DepthMix | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined
  const { at, from } = raw as Record<string, unknown>
  if (typeof at !== 'object' || at === null) return undefined
  const kept = Object.entries(at).filter((e): e is [string, number] => /^\d{1,2}$/.test(e[0]) && typeof e[1] === 'number' && Number.isFinite(e[1]) && e[1] !== 0)
  return kept.length > 0 ? { at: Object.fromEntries(kept), ...(from === 'keep' ? { from } : {}) } : undefined
}

/** ちょうど 90° の倍数は、丸めの誤差なしに */
const cos = (deg: number) => (deg % 90 === 0 ? [1, 0, -1, 0][(((deg / 90) % 4) + 4) % 4] : Math.cos((deg * Math.PI) / 180))
const sin = (deg: number) => cos(deg - 90)

/** 見えない座標の中の直交変換 R を、世界の回転の行列 world の行に掛ける。hidden は見えない座標（1 つ目が奥行き） */
export function mixWorld(world: readonly (readonly number[])[], hidden: readonly number[], mix: DepthMix | undefined): number[][] {
  const out = world.map((r) => [...r])
  if (!mix || hidden.length === 0) return out
  const [depth, ...rest] = hidden
  if (mix.at[depth] === 180) out[depth] = out[depth].map((v) => (v === 0 ? 0 : -v))
  for (const k of [...rest].sort((a, b) => a - b)) {
    const deg = mix.at[k] ?? 0
    if (deg === 0) continue
    const [c, s, p, q] = [cos(deg), sin(deg), out[depth], out[k]]
    out[depth] = p.map((v, j) => c * v + s * q[j])
    out[k] = q.map((v, j) => c * v - s * p[j])
  }
  return out
}

/** 奥行きの向きの係数（n 個。世界を回す前の行）。shown は画面の座標で、混ぜない */
export function mixRow(n: number, depth: number, shown: readonly number[], mix: DepthMix | undefined): number[] {
  let out: number[] = Array.from({ length: n }, (_, k) => (k === depth ? 1 : 0))
  for (const k of Object.keys(mix?.at ?? {}).map(Number).sort((a, b) => a - b)) {
    if (k >= n || k === depth || shown.includes(k)) continue
    const [c, s] = [cos(mix!.at[k]), sin(mix!.at[k])]
    out = out.map((v, j) => c * v + (j === k ? s : 0))
  }
  return mix?.at[depth] === 180 ? out.map((v, j) => (j === depth && v !== 0 ? -v : v)) : out
}

/** 今の見方で、向きを変えているか */
export const isMixed = (view: Pick<NdView, 'mix'> | undefined, hidden: readonly number[]): boolean =>
  hidden.some((k, i) => (i === 0 ? view?.mix?.at[k] === 180 : (view?.mix?.at[k] ?? 0) !== 0))

const digits = (v: number) => String(+Math.abs(v).toFixed(3))
/** 奥行きの向きの式「d = 0.866w + 0.5w₂」。係数は、世界の座標（式の座標）で書く。at は視点の移動。3 桁に丸めたら ≈ */
export function depthText(row: readonly number[], name: (k: number) => string, at: readonly number[] = []): string {
  const terms = row.map((c, k): [number, string] => [c, name(k)])
  terms.push([-row.reduce((s, c, k) => s + (c === 0 ? 0 : c * (at[k] ?? 0)), 0), ''])
  const shown = terms.filter(([c]) => digits(c) !== '0')
  const exact = terms.every(([c]) => Math.abs(Math.abs(c) - Number(digits(c))) < 1e-9)
  const text = shown.map(([c, x], i) => `${c < 0 ? (i ? ' − ' : '−') : i ? ' + ' : ''}${x && digits(c) === '1' ? '' : digits(c)}${x}`).join('')
  return `d ${exact ? '=' : '≈'} ${text || '0'}`
}
