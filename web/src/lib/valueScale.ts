// 値の色の目盛り: 色で値を表す図（2D の塗り・断面・重ね描き・霧・曲面の色・積分の図・流れ）が、みな同じ帯を使うための計算。
// 帯は 1 行で、数字を帯の色の上に直接書く（この色 = この値、と読める）。目盛りは、図の等値線・色の段と同じきりの良い値。
// 描くのは ValueBar.svelte
import * as THREE from 'three'
import { bandEdges, bandStep, bandT, bandValue } from './bands.ts'
import { valueT } from './surfaceMaterial.ts'
import { colormapColor, levelStep, type ValueColormap } from './valueColor.ts'
import { rampColor, type ValueColors } from './valueRamp.ts'

/** 図が実際に使っている色の範囲と色（Viewer が行に知らせる。帯はこれだけから描くので、図と食い違わない） */
export interface DrawnScale {
  range: readonly [number, number]
  /** 色の対応表（heat は、2D の塗り分けの既定の、式の色の濃淡。arg は、複素数の値の偏角 −π〜π の色相） */
  map: ValueColormap | 'heat' | 'arg'
  /** 選んだ配色（あれば map の代わり） */
  colors?: ValueColors
  bands?: number
  log?: boolean
  /** 透かしの殻の値（帯に印を出す） */
  shells?: readonly number[]
  /** 殻の値が不等間隔のときの、殻ごとの帯の場所（0〜1。間は直線） */
  places?: readonly number[]
}
export interface ValueScale {
  range: readonly [number, number]
  map: ValueColormap | 'heat' | 'arg'
  colors?: ValueColors
  /** 式の色（CSS。「式の色の明暗」に使う） */
  base: string
  shells?: readonly number[]
  places?: readonly number[]
  /** 色の段のおよその数（無ければなめらか） */
  bands?: number
  /** 対数の目盛り */
  log?: boolean
}
export interface ScaleMark {
  value: number
  /** 帯の左からの割合（0〜1） */
  at: number
}
export interface ScaleLabel extends ScaleMark {
  text: string
  /** 数字の色（帯のその場所の色の上で読めるほう） */
  dark: boolean
}

const MINUS = '−'
/** 偏角の帯の目盛り（両端 ±π は、帯の端と同じ色） */
const ARG_MARKS = [{ value: -Math.PI / 2, text: `${MINUS}π/2` }, { value: 0, text: '0' }, { value: Math.PI / 2, text: 'π/2' }]
/** 目盛りの数（きりの良い値なので、丸め誤差だけを取る） */
export function scaleText(v: number): string {
  if (v === 0) return '0'
  const s = String(Number(v.toPrecision(12)))
  return s.replace(/e\+?/, 'e').replace(/-/g, MINUS)
}
/** 途中の値（押した点・範囲の端）: 有効 4 桁 */
export const readText = (v: number) => (Math.abs(v) < 1e-12 ? '0' : scaleText(Number(v.toPrecision(4))))

/** 値 v の、帯の左からの割合（図の色と同じ直し方。範囲の外は端） */
export function scaleAt(s: ValueScale, v: number): number {
  if (s.shells && s.places) {
    let [v0, t0] = [s.range[0], 0]
    for (let k = 0; k <= s.shells.length; k++) {
      const [v1, t1] = k < s.shells.length ? [s.shells[k], s.places[k]] : [s.range[1], 1]
      if (v <= v1 || k === s.shells.length) return v1 > v0 ? t0 + (t1 - t0) * Math.min(1, Math.max(0, (v - v0) / (v1 - v0))) : t1
      ;[v0, t0] = [v1, t1]
    }
  }
  return valueT(v, [s.range[0], s.range[1]], s.log)
}

/** 2D の塗り分けの既定の濃淡（surfaceMaterial.ts の uHeat・value2dMaterial.ts の HEAT_SHADE と同じ式） */
const heat = (c: number, t: number) => 0.25 * c * (1 - t) + (c + 0.75 * (1 - c)) * t
const tmp = new THREE.Color()
const base = new THREE.Color()
/** 帯の割合 t の色（線形）。段があれば、その段の色 */
export function colorAt(s: ValueScale, t: number): THREE.Color {
  base.set(s.base)
  const [lo, hi] = s.range
  if (s.bands && s.bands > 0) {
    if (s.log) t = Math.min(1 - 1e-9, bandT(Math.min(1 - 1e-9, t), s.bands))
    else if (hi > lo) t = (bandValue(lo + t * (hi - lo), bandStep(lo, hi, s.bands)) - lo) / (hi - lo)
  }
  // 複素数の色（volumeMaterial.ts の argColor）の色相。明るさの縞は |値| なので、帯では真ん中の明るさ
  if (s.map === 'arg') {
    const h = 6 * (t - 0.5)
    const part = (d: number) => 0.86 * (0.15 + 0.85 * Math.min(1, Math.max(0, Math.abs(((((h + d) % 6) + 6) % 6) - 3) - 1)))
    return tmp.setRGB(part(0), part(4), part(2))
  }
  if (s.colors) return rampColor(s.colors, t, tmp)
  if (s.map === 'heat') return tmp.setRGB(heat(base.r, t), heat(base.g, t), heat(base.b, t))
  return colormapColor(t, s.map, base, tmp)
}

/** 帯の色（CSS）。段があれば、図と同じ境で切り替わる */
export function scaleGradient(s: ValueScale, n = 32): string {
  const css = (t: number) => `#${colorAt(s, t).getHexString(THREE.SRGBColorSpace)}`
  const pct = (t: number) => `${(100 * t).toFixed(2)}%`
  const cuts = bandCuts(s)
  if (!cuts) return `linear-gradient(to right, ${Array.from({ length: n + 1 }, (_, k) => `${css(k / n)} ${pct(k / n)}`).join(', ')})`
  return `linear-gradient(to right, ${cuts.slice(1).map((b, k) => `${css((cuts[k] + b) / 2)} ${pct(cuts[k])} ${pct(b)}`).join(', ')})`
}
/** 段の境（割合。両端を含む）。なめらかなら null */
function bandCuts(s: ValueScale): number[] | null {
  if (!s.bands || !(s.bands > 0)) return null
  if (s.log) return Array.from({ length: s.bands + 1 }, (_, k) => k / s.bands!)
  const [lo, hi] = s.range
  const step = bandStep(lo, hi, s.bands)
  if (!(step > 0)) return null
  return [0, ...bandEdges(lo, hi, step).map((v) => (v - lo) / (hi - lo)).filter((t) => t > 1e-9 && t < 1 - 1e-9), 1]
}

/** 帯に引く細い線: 色の段があれば段の境、無ければ図の等値線と同じ値 */
export function scaleMarks(s: ValueScale): ScaleMark[] {
  const [lo, hi] = s.range
  if (!(hi > lo) || s.places) return [] // 不等間隔の目盛りは、殻の印だけ
  if (s.map === 'arg') return ARG_MARKS.map((m) => ({ value: m.value, at: scaleAt(s, m.value) }))
  if (s.log) return logValues(s.range).map((value) => ({ value, at: scaleAt(s, value) })).filter((m) => m.at > 0 && m.at < 1)
  const step = s.bands ? bandStep(lo, hi, s.bands) : levelStep(s.range)
  return bandEdges(lo, hi, step).map((value) => ({ value, at: (value - lo) / (hi - lo) }))
}

/** 対数の目盛りの値: 正だけの範囲なら 1・2・5 × 10ᵏ、0 や負を含めば 0 と ±10ᵏ */
function logValues([lo, hi]: readonly [number, number]): number[] {
  const out: number[] = []
  if (lo > 0) {
    for (let e = Math.floor(Math.log10(lo)); e <= Math.ceil(Math.log10(hi)); e++) for (const m of [1, 2, 5]) out.push(Number(`${m}e${e}`))
    return out.filter((v) => v >= lo && v <= hi)
  }
  const top = Math.max(Math.abs(lo), Math.abs(hi))
  for (let e = Math.floor(Math.log10(top)); e > Math.log10(top) - 4; e--) out.push(Number(`1e${e}`), Number(`-1e${e}`))
  return [0, ...out].filter((v) => v >= lo && v <= hi).sort((a, b) => a - b)
}

/** 数字 1 つの幅（px）の見積もり */
const textWidth = (t: string) => 6.4 * t.length + 6

/**
 * 帯に書く数字: 幅 width に、重ならず・はみ出さずに入る、いちばん細かいきりの良い間隔。0 が範囲にあれば必ず入る（間隔が 0 の倍数なので）。
 * 1 つも入らない（範囲がとても狭い・桁が多い）ときは、両端の値
 */
export function scaleLabels(s: ValueScale, width: number): ScaleLabel[] {
  const [lo, hi] = s.range
  const label = (value: number, at: number, text = scaleText(value)): ScaleLabel => ({ value, at, text, dark: darkInk(colorAt(s, at)) })
  if (!(hi > lo)) return [label(lo, 0.5, readText(lo))]
  if (s.map === 'arg') return ARG_MARKS.map((m) => label(m.value, scaleAt(s, m.value), m.text))
  const fits = (list: ScaleLabel[]) => {
    let end = 0
    for (const l of list) {
      const w = textWidth(l.text)
      const x = l.at * width
      if (x - w / 2 < end - 1e-9 || x + w / 2 > width + 1e-9) return false
      end = x + w / 2
    }
    return true
  }
  const inside = (list: ScaleLabel[]) => list.filter((l) => { const w = textWidth(l.text) / 2; return l.at * width >= w && l.at * width <= width - w })
  let best: ScaleLabel[] = []
  if (s.shells && s.places) {
    const all = inside(s.shells.map((v, k) => label(v, s.places![k])))
    // 入りきらなければ、1 つおき・2 つおき
    for (let step = 1; step <= all.length; step++) {
      const list = all.filter((_, k) => k % step === 0)
      if (fits(list)) return list
    }
  }
  if (s.log) {
    const all = inside(logValues(s.range).map((v) => label(v, scaleAt(s, v))))
    const tens = all.filter((l) => l.value === 0 || Math.abs(Math.log10(Math.abs(l.value)) % 1) < 1e-9)
    // 0 と大きい順に、入る所だけ
    if (fits(all)) best = all
    else for (const l of [...tens].sort((a, b) => (a.value === 0 ? -1 : b.value === 0 ? 1 : Math.abs(b.value) - Math.abs(a.value)))) {
      const next = [...best, l].sort((a, b) => a.at - b.at)
      if (fits(next)) best = next
    }
  } else {
    const steps = s.bands ? [1, 2, 4].map((k) => k * bandStep(lo, hi, s.bands!)) : [10, 5, 4, 3, 2].map((n) => levelStep(s.range, n))
    for (const step of steps) {
      const list = inside(bandEdges(lo, hi, step).map((v) => label(v, (v - lo) / (hi - lo))))
      if (list.length >= 2 && fits(list)) { best = list; break }
    }
  }
  if (best.length >= 2) return best
  const [a, b] = [readText(lo), readText(hi)]
  const ends = [label(lo, textWidth(a) / 2 / width, a), label(hi, 1 - textWidth(b) / 2 / width, b)]
  return fits(ends) ? ends : [ends[1]]
}

/** 色の上の数字を黒にするか（相対輝度の比が大きいほう。白と黒で同じになる輝度は 0.179） */
export const darkInk = (c: THREE.Color) => 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b > 0.179
