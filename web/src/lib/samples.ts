// サンプル（タップすると式が一覧に追加される例）

import type { CoordPreset, CutStyle, PlotItem } from './types'
import type { CompareView } from './compareView.ts'
// 文書 23 の新しい欄（1 欄 1 ファイル。D6）
import { COMPLEX_SOURCES } from './samples/complexSources.ts'
import { GROUP as CURVE_IMPLICIT } from './samples/curveImplicit.ts'
import { GROUP as CURVE_PARAMETRIC } from './samples/curveParametric.ts'
import { GROUP as GROUP_SURFACES } from './samples/surfaces.ts'
import { GROUP as GROUP_EXPLICIT } from './samples/explicit.ts'
import { GROUP as GROUP_MEASURE } from './samples/measure.ts'
import { GROUP as GROUP_GENERAL } from './samples/general.ts'
import { GROUP as GROUP_RIEMANN } from './samples/riemannSum.ts'
import { GROUP as GROUP_CONVEX } from './samples/convex.ts'
// 文書 23 の ST13（欄「代数曲線と特異点」「対称性と群」）
import { GROUP as GROUP_ALGEBRAIC } from './samples/algebraic.ts'
import { GROUP as GROUP_SYMMETRY } from './samples/symmetry.ts'
// 文書 23 の ST9（欄「論理」「離散数学」）
import { GROUP as LOGIC } from './samples/logic.ts'
import { SET_WRITING_SAMPLES } from './samples/sets26.ts'
import { GROUP as DISCRETE } from './samples/discrete.ts'
// 文書 23 の ST11（欄「確率・統計・情報」「数値計算と信号」）
import { GROUP as GROUP_PROBABILITY } from './samples/probability.ts'
import { GROUP as GROUP_NUMERICS } from './samples/numerics.ts'
import { GROUP as GROUP_KNOTS } from './samples/knots.ts'
import { FOUR_CUT, HIDDEN_SOLUTIONS, WHOLE_SWEEPS } from './samples/fourSections.ts'
import { ANCHORS } from './samples/anchors.ts'
import { COMPLEX_SHADOWS } from './samples/complexShadow.ts'
import { BUILT, DECLARED, PASSED } from './samples/declared.ts'
import { MEASURED, NUMBERED } from './samples/countable.ts'
// 文書 23 の ST15（欄「特殊関数と直交多項式」「数論と保型形式」）
import { GROUP as GROUP_SPECIAL } from './samples/special.ts'
import { GROUP as GROUP_NUMBER_THEORY } from './samples/numberTheory.ts'
import { GROUP as GROUP_PDE } from './samples/pde.ts'
import { GROUP as GROUP_PHYSICS } from './samples/physics.ts'
import { GROUP as GROUP_APPLIED } from './samples/applied.ts'
import { FV16A_COORDS, FV16A_LIMIT, FV16A_TOPOLOGY } from './samples/fv16a.ts'
// 分野ごとの見方（文書 25）のサンプル: 機能ごとのファイル（samples/views/）が、欄の題名ごとに終わりに足す
import { withViewSamples } from './samples/views/index.ts'
import { regroup } from './samples/placement.ts'
import { FV17A_COMPLEX, FV17A_FOURIER } from './samples/fv17a.ts'
import { FV16B_COORD, FV16B_SURFACE, FV16B_HYPERBOLIC, FV16B_FRACTAL } from './samples/fv16b.ts'
import { FV17B_ODE } from './samples/fv17b.ts'
import { RG3_FOURIER, RG3_LIMIT } from './samples/rg3.ts'
import { DERIVATIVE_SAMPLES } from './samples/derivatives.ts'
import { FV16C_RELATION, FV16C_MATRIX, FV16C_TOPOLOGY } from './samples/fv16c.ts'
import { knob, hidden, RED, BLUE, GREEN, PURPLE, ORANGE, GRAY, BLACK } from './samples/live.ts'

export interface SampleItem {
  /** 数式欄の LaTeX */
  latex: string
  /** 見た目などの設定 */
  options?: Partial<PlotItem>
  /** パラメータの定義（a = 1 など）なら、その名前。同じ名前がすでにあれば追加しない */
  param?: string
  /** 座標系に使う写像の行を、この例の何番目の式（0 から）にするか（文書 4 の C2） */
  mapRow?: number
}

export interface Sample {
  label: string
  /** 開いたときに式の上に置くメモ。無ければ題の「題 — 説明」「題（説明）」から作る（noteText.ts の sampleNote）。空なら置かない */
  note?: string
  /** 必要な次元（足りなければ自動で増やす） */
  dims?: number
  items: SampleItem[]
  /** 初項や係数をすぐ操作できるよう、追加したフォルダを開いておく。 */
  openFolder?: boolean
  /** 式を追加するだけでなく、次元・回転・表示範囲も設定する例（今ある式は非表示にする） */
  view?: SampleView
  /** 2D の縦の倍率（文書 25 の FV23a。view のある 2D の例だけ。無ければ 1） */
  aspect?: number
  /** 2D の対数の軸（横・縦。文書 25 の FV23b）。view の範囲は本当の値で書く */
  log?: [boolean, boolean]
  /** 追加したら、このパラメータを再生する（値を自動で動かす） */
  play?: string
  /** 追加したら、点の群を動かす行（⚙ の見せ方「動き」。文書 3 の F5）の回数 t の ▶ を、結果が届いてから始める（文書 3 の I2） */
  playIterate?: boolean
  /** 追加したら、線形写像の行の移行 s の ▶ を始める（文書 14 の LX8。0 から最後まで写す） */
  playLinear?: boolean
  /** 追加したら、分野ごとの見方の絵（時間発展・反復の歩みなど）の ▶ を、絵が届いてから始める（文書 25。`samples/views/` の例は、`play` が無ければ既定で true） */
  playFrames?: boolean
  /** 2D 表示にする */
  flat?: boolean
  /** 4D 以上の空間から見て、2 つの見方を並べて開く例（ndView.ts・compareView.ts）。n は見る次元 */
  beside?: { n: number; compare: CompareView }
  /**
   * 座標系で描く例（計画 9 章）。追加する式を、この座標系（用意した座標系。同じものがあれば使い回す）で描く。
   * morph は移行のスライダーの値、play なら移行を再生する、flat なら 2D 表示にする
   */
  /** 追加したら、積分のある式の「∫ 積分を描く」を押して、進み具合をこの値（0〜1）にする */
  integral?: number
  /** 積分の図を出すとき、定積分の近似（リーマン和など）も出す */
  riemann?: { method: 'left' | 'right' | 'mid' | 'trap' | 'simpson'; n: number }
  /** 追加したら、式の「z = f」の行を持ち上げる動き（0 → 1）を再生する（文書 12 の IV3） */
  playLift?: boolean
  /** 積分の図を、見どころの状態で開く（文書 12 の IV9。積分の図を出して、これらの設定にする。進み具合は integral（無ければ 1）） */
  integralView?: IntegralViewSetting
  /** integral のとき、図を出す式の番号（items の何番目か）。省略なら積分のある式の全部 */
  integralRows?: number[]
  /** 範囲の欄の中身（名前 → LaTeX。例: { D: '\\{(x,y)\\mid x^2+y^2\\le1\\}' }）。同じ名前の範囲は上書きする */
  regions?: Record<string, string>
  /** 範囲の欄で「向きを逆にする」を入れておく範囲の名前（文書 11 の BD6） */
  reversed?: string[]
  coord?: { preset: CoordPreset; morph: number; play?: boolean; flat?: boolean; ranges?: [[string, string], [string, string], [string, string]] }
  /** 2D の切り口で開く例（文書 10 の SL11。群「断面」）。flat は要らない（いつも 2D） */
  slice?: SampleSlice
  /**
   * 開いたら、全体の数の欄（鍵は fieldExprs.ts の表のとおり。例: 2D の切り口の位置は `flat.pos.2`）をこの式で決める
   * （式の名前のスライダーを先に足しておく。`play` で動かす）。式は前の例の断面の欄の式を外してから結ぶ
   */
  fieldExprs?: Record<string, string>
  /**
   * 3D の立体を平面で切って開く例（⚙ 設定の「切り口」と同じ）。入れ子の面の内側を見せる（ガウスの発散定理の殻: 外の球面が
   * 内の球面を隠す。2026-12-09）
   */
  cut?: Partial<CutStyle>
  /** 表示範囲の形（⚙ 設定の「表示範囲」。regionShape.ts）。view のある例で、無ければ直方体に戻す */
  region?: Partial<import('./regionShape.ts').RegionSpec>
}

/**
 * サンプルを開いたときの 2D の断面（文書 10 の SL11）。App.svelte の addSample が、2D・切り口にしてから、この平面・位置・傾き・座標面にする。
 * slice の無い view の例は、断面の状態を既定（投影・xy 平面・位置 0・傾き 0・平面で切る）に戻す
 */
export interface SampleSlice {
  /** 平面（2 = xy、0 = yz、1 = zx。flatSlice.ts の planeOf と同じ）。座標面なら固定する座標の番号（座標系の順）。無ければ 2（座標面は 0） */
  plane?: 0 | 1 | 2
  /** 位置 c（無ければ 0。座標面は作る範囲の中ほど） */
  pos?: number
  /** 開いたら位置の ▶（往復）を始める */
  play?: boolean
  /** 面の傾き [θ, φ]（度。SL10。座標面では使わない） */
  tilt?: [number, number]
  /** 開いたら傾きの ▶（θ を 0° → 90° → 0° で往復）を始める */
  playTilt?: boolean
  /** 座標系の座標面で切る（SL12）: 用意した座標系（式・範囲が初めのままのものがあれば使い回す。無ければ格子を切って作る） */
  coord?: CoordPreset
  /** 座標面の横と奥を入れ替える（⇄） */
  swap?: boolean
  /** 座標面の「長さで開く」を切る（無ければ既定の入。SL13） */
  unroll?: false
}

/** 積分の図を開くときの設定（App.svelte の PlotItem の同名の項目へ写す。保存しない値も、開いたときの値として渡せる） */
export interface IntegralViewSetting {
  /** 何番目の積分を描くか（0 から。#198） */
  target?: number
  /** 色の段の数（無ければなめらか） */
  bands?: number
  /** 図の持ち上げ λ（0〜1） */
  lift?: number
  /** 幕を広げる割合 μ（0〜1） */
  unroll?: number
  /** 被積分関数の曲面の濃さ（0〜1） */
  surface?: number
  /** 累積関数の x₀ */
  accumAt?: number
  /** 面積分の曲面を平らに広げる割合（0〜1） */
  flatten?: number
  /** 面積分の曲面の色の種類（f・面積の伸び J・f · J） */
  valueKind?: 'f' | 'stretch' | 'both'
  /** 図が描けたら、通して再生を始める */
  story?: boolean
  /** 開いたら、この動きを再生する（広げる・持ち上げ・平らに広げる・累積関数の x₀） */
  play?: 'unroll' | 'lift' | 'flatten' | 'accum'
}

/** サンプルと一緒に設定する見え方 */
export interface SampleView {
  /** 次元 */
  dims: number
  /** 回転角（度）。座標の組の番号（(0,1), (0,2), (0,3), (0,4), (1,2), … の順）→ 角度 */
  rotation?: Record<number, number>
  /** 4次元の遠近感（0〜100） */
  perspective?: number
  /** 表示範囲（−half 〜 half） */
  half: number
  /** 横・縦に別の表示範囲が必要な例の端（x 最小・最大、y 最小・最大） */
  xy?: [number, number, number, number]
  /** 再生する回転（座標の組の番号） */
  play?: number
  /** 開いたら値を ▶ で動かす、表示していない座標の番号（3 = w。断面のスライダー） */
  playSlice?: number
  /** 断面のスライダーの範囲（無ければ既定の −5〜5）。▶ はこの範囲を 4 秒で動く */
  sliceRange?: [number, number]
  /** 開いたときの、表示していない座標の値（座標の番号 → 値。無ければ 0） */
  sliceAt?: Record<number, number>
}

// 回転の組の番号（5次元までの回転。params.ts の pairs と同じ並び）
const XW = 2
const YZ = 4
const YW = 5
const YW2 = 6
const ZW = 7

export interface SampleGroup {
  field: string
  title: string
  samples: Sample[]
}

const TWO_PI = ['0', '2\\pi'] as [string, string]

/** 群「積分定理」の範囲（範囲の欄の中身） */
const DISK_2D = '\\left\\{\\left(x,y\\right)\\mid x^2+y^2\\le1\\right\\}'
const DISK_3D = '\\left\\{\\left(x,y,z\\right)\\mid z=0,x^2+y^2\\le1\\right\\}'

/** n 次元の立方体 (t₁, …, tₙ)（各 −1〜1）。媒介変数が n 個なので、面をまとめて描く */
function cube(n: number, color: string, opacity: number): SampleItem {
  const vars = Array.from({ length: n }, (_, k) => k + 1)
  return {
    latex: `\\left(${vars.map((k) => `t_${k}`).join(',')}\\right)`,
    options: {
      color,
      opacity,
      solidSeen: true,
      grid: { enabled: true, x: 1, y: 1, z: 0, u: 1, v: 1, w: 1, width: 1.5 },
      ranges: Object.fromEntries(vars.map((k) => [`t${k}`, ['-1', '1'] as [string, string]])),
    },
  }
}


// ---- 位相幾何（文書 1 の U1・U2）: 正方形の辺を貼り合わせる ----
// 貼り具合 s（0 で平らな正方形、1 で貼り終わった形）。円柱 → トーラスなどの 2 段階の形は、前半 s₁ = min(2s, 1) で巻き、後半 s₂ = max(2s − 1, 0) で曲げる。
// 半径 1/k の円に巻く式 sin(kφ)/k・(1 − cos(kφ))/k は、k → 0 で平らになる（k = 0 の割り算を避けて k ≥ 0.001 にする）

const S1 = '\\min\\left(2s,1\\right)'
const S2 = '\\max\\left(2s-1,0\\right)'
/** 前半の巻く曲がり具合（0.001〜1） */
const K1 = `\\max\\left(${S1},0.001\\right)`
/** 後半の曲げる曲がり具合（0.001〜1） */
const K2 = '\\max\\left(2s-1,0.001\\right)'
/** 1 段階だけの形の曲がり具合 */
const K = '\\max\\left(s,0.001\\right)'
const paren = (x: string) => `\\left(${x}\\right)`
const tuple = (...xs: string[]) => `\\left(${xs.join(',')}\\right)`
/** 幅 φ を半径 r の円に巻いたときの横の位置 r sin(kφ)/k */
const rollX = (r: string, k: string, phi: string) => `${r}\\frac{\\sin\\left(${k}${phi}\\right)}{${k}}`
/** 巻いたときの縦の位置（円の中心が 0 になるよう、巻き終わった分 r·s₁ を引く） */
const rollZ = (r: string, k: string, phi: string, done: string) => `${r}\\left(\\frac{1-\\cos\\left(${k}${phi}\\right)}{${k}}-${done}\\right)`
/** 長さの向き t を、半径 R_f/k の円に曲げる: [cos 側, sin 側]（radial は円の外向きのずれ）。k → 0 で (radial, R_f t) */
function bend(rf: string, k: string, t: string, radial: string, done: string): [string, string] {
  const big = `\\frac{${rf}}{${k}}`
  return [
    `\\left(${big}+${radial}\\right)\\cos\\left(${k}${t}\\right)-${big}+${rf}${done}`,
    `\\left(${big}+${radial}\\right)\\sin\\left(${k}${t}\\right)`,
  ]
}

const SLIDER_S: SampleItem = { latex: 's=0', param: 's', options: { slider: { min: 0, max: 1, complex: false, stack: false } } }
const PI_RANGE = ['0', '\\pi'] as [string, string]
const HALF_PI = ['-\\frac{\\pi}{2}', '\\frac{\\pi}{2}'] as [string, string]
const surfaceStyle = (color: string, ranges: Record<string, [string, string]>): Partial<PlotItem> => ({
  color,
  opacity: 0.85,
  topology: true,
  grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 16, w: 16, width: 1 },
  ranges: { t: TWO_PI, ...ranges },
})

/**
 * 正方形の辺の矢印の図（貼り方の図）。辺は下・右・上・左の順で、1 本ずつ 1 行の折れ線（矢じりも同じ線でなぞる）。
 * letter の無い辺は灰色（貼らない縁・1 点につぶれる辺）。dir は矢印の向き: 下・上の辺は +1 で右向き、右・左の辺は +1 で上向き。
 * b の辺は矢じりを 2 つにする（色が見分けにくくても分かるように）
 */
interface DiagramEdge {
  letter?: 'a' | 'b'
  dir?: 1 | -1
}
const EDGE_COLOR = { a: '#c74440', b: '#2d70b3', none: '#888888' }
/** 頂点 V₀, V₁, …, Vₙ を順に結ぶ折れ線（t は 0〜n）の 1 つの成分: V₀ + Σ (V_{k+1} − V_k)·clamp(t − k, 0, 1)。clamp は (|t − k| − |t − k − 1| + 1)/2 */
function polyline(vs: number[]): string {
  const num = (v: number) => String(Number(v.toFixed(3)))
  let out = num(vs[0])
  for (let k = 0; k + 1 < vs.length; k++) {
    const d = vs[k + 1] - vs[k]
    if (Math.abs(d) < 1e-9) continue
    const ramp = `\\frac{\\left|t-${k}\\right|-\\left|t-${k + 1}\\right|+1}{2}`
    out += `${d < 0 ? '-' : '+'}${num(Math.abs(d))}${ramp.replace('t-0', 't')}`
  }
  return out
}
function edgeDiagram(edges: [DiagramEdge, DiagramEdge, DiagramEdge, DiagramEdge], at: [number, number, number] = [0, 0, -4], h = 1.5): SampleItem[] {
  const [cx, cy, cz] = at
  // 辺の始め（+1 の向きで）と、辺に沿った単位の向き
  const sides: { from: [number, number]; d: [number, number] }[] = [
    { from: [-h, -h], d: [1, 0] },
    { from: [h, -h], d: [0, 1] },
    { from: [-h, h], d: [1, 0] },
    { from: [-h, -h], d: [0, 1] },
  ]
  return edges.map((e, i) => {
    const { from, d } = sides[i]
    const at2 = (along: number, side = 0): [number, number] => [cx + from[0] + d[0] * along - d[1] * side, cy + from[1] + d[1] * along + d[0] * side]
    // 始め → 矢じりの先 →（左の羽 → 先 → 右の羽 → 先）→ 終わり。b は矢じりを 2 つ
    const pts: [number, number][] = [at2(0)]
    if (e.letter) {
      const dir = e.dir ?? 1
      const tips = (e.letter === 'b' ? [0.12 * h, -0.12 * h] : [0]).map((o) => h + dir * (0.15 * h + o)).sort((p, q) => p - q)
      for (const tip of tips) {
        const back = tip - dir * 0.3 * h
        pts.push(at2(tip), at2(back, 0.2 * h), at2(tip), at2(back, -0.2 * h), at2(tip))
      }
    }
    pts.push(at2(2 * h))
    const n = pts.length - 1
    return {
      latex: tuple(polyline(pts.map((p) => p[0])), polyline(pts.map((p) => p[1])), String(cz)),
      options: {
        color: EDGE_COLOR[e.letter ?? 'none'],
        lineWidth: 3,
        ranges: { t: ['0', String(n)] as [string, string] },
      },
    }
  })
}

/** 正方形 → 円柱 → トーラス（半径 0.8 の管を、半径 1.6 の円に曲げる） */
function gluedTorus(uu = 'u', vv = 'v'): string {
  const phi = `\\left(${vv}-\\pi\\right)`
  const t = `\\left(${uu}-\\pi\\right)`
  const radial = rollX('0.8', K1, phi)
  const [x, y] = bend('1.6', K2, t, radial, S2)
  return tuple(x, y, rollZ('0.8', K1, phi, S1))
}

/** 正方形の帯 → メビウスの帯（幅 v は −0.7〜0.7。曲げながら、半回転ねじる） */
function gluedMoebius(uu = 'u', vv = 'v'): string {
  const t = `\\left(${uu}-\\pi\\right)`
  const tw = `\\frac{s${t}}{2}`
  const [x, y] = bend('1.5', K, t, `${paren(vv)}\\cos${paren(tw)}`, 's')
  return tuple(x, y, `${paren(vv)}\\sin${paren(tw)}`)
}

/**
 * 区間 [0, 1] → 円周（文書 13 の QT1）: 長さ 1 の線分を、周の長さ 1（半径 1/2π）の円に巻く。tt は [0, 1] の位置、s = 0 で平ら、s = 1 で円（中心 (0.5, 0.45)）
 */
function glueInterval(tt: string): string {
  const phi = `2\\pi\\left(${tt}-0.5\\right)`
  const r = '\\frac{1}{2\\pi}'
  return tuple(`0.5+${rollX(r, K, phi)}`, `0.45+${rollZ(r, K, phi, 's')}`)
}

/** 点の行（類の代表・貼り合わせで 1 点になる点）の見た目 */
const classPoint = (latex: string, color: string): SampleItem => ({ latex, options: { color } })

/** 正方形 → 円柱 → クラインの壺（4 次元。曲げながら、管の断面を 4 つ目の座標 w の向きへ半回転） */
function gluedKlein4(): string {
  const phi = '\\left(v-\\pi\\right)'
  const t = '\\left(u-\\pi\\right)'
  const side = rollX('0.8', K1, phi)
  const radial = rollZ('0.8', K1, phi, S1)
  const tw = `\\frac{${S2}${t}}{2}`
  const [z, y] = bend('1.6', K2, t, radial, S2)
  return tuple(`${side}\\cos${paren(tw)}`, y, z, `${side}\\sin${paren(tw)}`)
}

/** 正方形 → 8 の字の管 → 8 の字型のクラインの壺（3 次元。自分と交わる） */
function gluedKlein8(): string {
  const phi = '\\left(v-\\pi\\right)'
  const t = '\\left(u-\\pi\\right)'
  // 断面: 線分（s₁ = 0）から 8 の字 (sin φ, sin 2φ)（s₁ = 1）へ
  const p = `0.6\\left(\\left(1-${S1}\\right)${phi}+${S1}\\sin${phi}\\right)`
  const q = `0.6\\cdot${S1}\\sin\\left(2${phi}\\right)`
  const tw = `\\frac{${S2}${t}}{2}`
  const radial = `${paren(p)}\\cos${paren(tw)}-${paren(q)}\\sin${paren(tw)}`
  const up = `${paren(p)}\\sin${paren(tw)}+${paren(q)}\\cos${paren(tw)}`
  const [x, y] = bend('1.6', K2, t, paren(radial), S2)
  return tuple(x, y, up)
}

/** 正方形 → 球（左右の辺を貼り、上下の辺を 1 点に縮める。半径 1.5） */
function gluedSphere(): string {
  const phi = '\\left(u-\\pi\\right)'
  const r = `1.5\\left(1-s+s\\sin v\\right)`
  return tuple(rollX(r, K, phi), rollZ(r, K, phi, 's'), `1.5\\left(\\left(1-s\\right)\\left(\\frac{\\pi}{2}-v\\right)+s\\cos v\\right)`)
}

/** 平らな正方形 flat から、射影平面の模型 model へまっすぐ動かす（(1 − s)·flat + s·model） */
function straight(flat: string[], model: string[]): string {
  return tuple(...flat.map((f, k) => `${f === '0' ? '' : `\\left(1-s\\right)${paren(f)}+`}s${paren(model[k])}`))
}

/** 射影平面の模型（左右の辺は 1 点につぶれ、上下の辺は逆向きに貼る）: u, v は 0〜π（ボーイ曲面だけ −π/2〜π/2 で、u と v の役が逆） */
const ROMAN = ['2\\sin\\left(2u\\right)\\sin v', '2\\sin\\left(2u\\right)\\cos v', '2\\sin^2u\\sin\\left(2v\\right)']
const CROSS_CAP = ['\\sin^2u\\sin\\left(2v\\right)', '4\\cos u\\sin u\\cos v', '2\\cos^2u-2\\sin^2u\\cos^2v']
const BOY_DEN = '2-\\sqrt{2}\\sin\\left(3u\\right)\\sin\\left(2v\\right)'
const BOY = [
  `1.2\\frac{\\sqrt{2}\\cos^2v\\cos\\left(2u\\right)+\\cos u\\sin\\left(2v\\right)}{${BOY_DEN}}`,
  `1.2\\frac{\\sqrt{2}\\cos^2v\\sin\\left(2u\\right)-\\sin u\\sin\\left(2v\\right)}{${BOY_DEN}}`,
  `1.2\\frac{3\\cos^2v}{${BOY_DEN}}-2.5`,
]
const FLAT_PI = ['1.2\\left(u-\\frac{\\pi}{2}\\right)', '1.2\\left(v-\\frac{\\pi}{2}\\right)', '0']
const FLAT_BOY = ['1.2v', '1.2u', '0']

/**
 * コーヒーカップ → トーラス（文書 1 の U2。陰関数）。前半（s₁）でカップの中の空洞を埋め、後半（s₂）で本体を取っ手とつながる点 (1.05, 0, 0) へ縮める。
 * 取っ手は全体を通して太く・大きくなり、最後は原点を中心にしたトーラス。本体と取っ手は多項式のなめらかな最小（つなぎ目の幅 0.15）でつなぐ。
 * 壁が格子より薄くならないので、途中で小さなかけらが出ず、χ = 0 のまま。
 * 式は 4 行に分ける: K（大きさ 1 のカップ。外側の円柱 − 中の空洞）、B（K を縮めて動かした本体）、H（取っ手のトーラス）、
 * それらのなめらかな最小。1 行にまとめると LaTeX で 1800 字ほどになり、式の欄で矢印キーを押し続けると MathLive の組み直しが
 * 追いつかなかった（1 回 50 ms ほど）。関数は引数 3 つなので、定義の行そのものは描かれない
 */
function cupToTorus(): SampleItem[] {
  const lam = `\\left(1-0.95${S2}\\right)`
  const cavity = `0.85\\left(1-${S1}\\right)-0.05`
  const rho = '\\sqrt{x^2+y^2}'
  const cup = `K\\left(x,y,z\\right)=\\max\\left(\\max\\left(${rho}-1.1,\\left|z\\right|-1\\right),-\\max\\left(${rho}-${paren(cavity)},-0.8-z\\right)\\right)`
  const body = `B\\left(x,y,z\\right)=${lam}K\\left(\\frac{x+1.8${S2}-1.05}{${lam}}+1.05,\\frac{y}{${lam}},\\frac{z}{${lam}}\\right)`
  const rh = '\\left(0.45+0.35s\\right)'
  const handle = `H\\left(x,y,z\\right)=\\sqrt{\\left(\\sqrt{\\left(x+1.8${S2}-1-${rh}\\right)^2+z^2}-${rh}\\right)^2+y^2}-\\left(0.1+0.2s\\right)`
  const [b, h] = ['B\\left(x,y,z\\right)', 'H\\left(x,y,z\\right)']
  const main = `\\min\\left(${b},${h}\\right)-\\frac{\\max\\left(0.15-\\left|${b}-${h}\\right|,0\\right)^2}{0.6}=0`
  return [{ latex: cup }, { latex: body }, { latex: handle }, { latex: main, options: { color: '#b5651d', topology: true } }]
}

/**
 * 球の裏返し（折り目も裂け目も作らずに、自分とのすり抜けだけを許して表と裏を入れ替える動き）。
 * 式は Bednorz & Bednorz「Analytic sphere eversion using ruled surfaces」（arXiv:1711.10466）の、対称の次数 2 の場合。
 * 数で確かめたこと（s = −4〜4 を 1/8 ごと・300 × 300 点）: 接平面がつぶれる所は無い（面積の倍率はいつも 0.15 以上。p₈ を除く）、外向きの法線は
 * s = −4 で全部外・s = 4 で全部内、両端は球。
 * p₁〜p₇ は s だけの量: 帯のねじれ p₁・ずらす向き p₂・残り p₃、両端で球に丸める割合 p₄・p₅、球へ写すときの係数 p₆・p₇
 * （p₇ は原文の 1 次の補間を指数の補間に変えた。s = ±2 のすぐ外で急に縮むのをならすため。上の確かめはこの形で行った）・大きさをそろえる倍率 p₈
 */
function sphereEversion(): SampleItem[] {
  const hide = { visible: false } as const
  const uv = '\\left(u,v\\right)'
  const ramp = (x: string) => `\\max\\left(0,\\min\\left(1,${x}\\right)\\right)`
  const num = (latex: string): SampleItem => ({ latex })
  const fun = (latex: string): SampleItem => ({ latex, options: hide })
  return [
    { latex: 's=-4', param: 's', options: { slider: { min: -4, max: 4, complex: false, stack: false } } },
    num('p_1=1.5\\max\\left(-1,\\min\\left(1,s\\right)\\right)'),
    num(`p_2=\\frac{2}{3}${ramp('\\left|s\\right|-1')}`),
    num('p_3=1-\\left|p_1\\cdot p_2\\right|'),
    num(`p_4=1-${ramp('\\left|s\\right|-3')}`),
    num(`p_5=${ramp('\\left|s\\right|-2')}`),
    num('p_6=\\max\\left(1-p_5,0.001\\right)'),
    num('p_7=25^{p_5-1}'),
    num('p_8=3^{p_5^4}'),
    fun('a\\left(u\\right)=\\frac{p_1\\cdot\\left(1-p_4+p_4\\cdot\\cos^2u\\right)}{\\cos^2u}'),
    fun('b\\left(u\\right)=\\frac{2p_4\\cdot\\sin u}{\\cos^2u}'),
    fun(`X${uv}=a\\left(u\\right)\\cos v+\\left(p_3-b\\left(u\\right)\\right)\\sin v`),
    fun(`Y${uv}=a\\left(u\\right)\\sin v+\\left(p_3+b\\left(u\\right)\\right)\\cos v`),
    fun(`Z${uv}=b\\left(u\\right)\\left(\\sin\\left(2v\\right)-p_1\\cdot p_2\\right)-\\frac{p_1\\cdot p_4}{2}\\cos\\left(2v\\right)-\\left(1-p_4\\right)\\cdot p_1\\cdot\\sqrt{\\left|p_1\\right|}\\cdot\\frac{\\sin u}{\\cos^4u}`),
    fun(`D${uv}=1-p_5+X${uv}^2+Y${uv}^2`),
    fun(`g${uv}=\\frac{X${uv}^2+Y${uv}^2}{\\sqrt{D${uv}}}`),
    fun(`h${uv}=\\frac{e^{2\\sqrt{p_6\\cdot p_7}\\cdot\\frac{Z${uv}}{D${uv}}}}{p_6+p_7\\cdot g${uv}}`),
    {
      latex: `\\left(p_8\\cdot\\frac{X${uv}h${uv}}{D${uv}^{1/4}},p_8\\cdot\\frac{Y${uv}h${uv}}{D${uv}^{1/4}},p_8\\cdot\\frac{\\left(p_6-p_7\\cdot g${uv}\\right)h${uv}-\\frac{p_6-p_7}{p_6+p_7}}{2\\sqrt{p_6\\cdot p_7}}+2${ramp('3-\\left|s\\right|')}\\right)`,
      options: {
        color: '#2d70b3', backColor: '#fa7e19',
        ranges: { t: TWO_PI, u: ['-1.55', '1.55'], v: ['-\\pi', '\\pi'] },
      },
    },
  ]
}

/** 辺の貼り方の分類の行（\operatorname{surface}）。`model` が false なら標準の形は描かない（貼る動きのサンプルで、形が重ならないように） */
const surfaceRow = (word: string, model = false): SampleItem => ({
  latex: `\\operatorname{surface}\\left(${word}\\right)`,
  options: model ? {} : { surfaceModel: false },
})

const integerSlider = (name: string, value: number, min: number, max: number): SampleItem => ({
  latex: `${name}=${value}`,
  param: name,
  options: { slider: { min, max, complex: false, stack: false, stepExpr: '1', step: 1 } },
})

/** 群「線形写像」（文書 14 の LX8）の共通の行: 行列の定義は薄い灰色（隠すと定義が使われず誤りになる。列ベクトルの矢印は基底の行き先と重なる）、x ↦ M x の行（M は行列の式）は色と ⚙ の設定を付ける */
const LIN_DEF = (latex: string): SampleItem => ({ latex, options: { color: '#888888', opacity: 0.3 } })
const LIN_ROW = (matrix: string, color: string, linear?: PlotItem['linear'], opacity?: number): SampleItem => ({
  latex: String.raw`\vec{x}\mapsto ${matrix}\vec{x}`,
  options: { color, ...(linear ? { linear } : {}), ...(opacity !== undefined ? { opacity } : {}) },
})

/** 群「フラクタル」（文書 3 の I2）の共通の行: IFS の写像の定義は、ベクトル場の矢印・曲線を描くので隠す（ifs の行は隠した定義も使う） */
const hiddenMap = (latex: string): SampleItem => ({ latex, options: { visible: false } })
/** シェルピンスキーの三角形の 3 つの写像（頂点 (0, 0)・(1, 0)・(1/2, √3/2) へ半分だけ近づく） */
const SIERPINSKI_MAPS: SampleItem[] = [
  hiddenMap(String.raw`S_1\left(x,y\right)=\left(\frac{x}{2},\frac{y}{2}\right)`),
  hiddenMap(String.raw`S_2\left(x,y\right)=\left(\frac{x+1}{2},\frac{y}{2}\right)`),
  hiddenMap(String.raw`S_3\left(x,y\right)=\left(\frac{x+\frac{1}{2}}{2},\frac{y+\frac{\sqrt{3}}{2}}{2}\right)`),
]
/** シェルピンスキーのカーペットの 8 つの写像（[0, 1]² を 1/3 に縮めて、真ん中以外の 8 か所へ） */
const CARPET_MAPS: SampleItem[] = [
  [0, 0],
  [1, 0],
  [2, 0],
  [0, 1],
  [2, 1],
  [0, 2],
  [1, 2],
  [2, 2],
].map(([a, b], k) => hiddenMap(String.raw`a_${k + 1}\left(x,y\right)=\left(\frac{x${a ? `+${a}` : ''}}{3},\frac{y${b ? `+${b}` : ''}}{3}\right)`))
/** マンデルブロ集合の初項と規則（脱出時間の行は escape(z_0, N)） */
const MANDELBROT_ROWS: SampleItem[] = [
  { latex: 'z_0=0', param: 'z0' },
  { latex: 'z_{n+1}=z_n^2+x+iy', options: { color: '#888888' } },
]
/** ニュートン法・割線法の f(z) = z³ − 1（フラクタルの行だけが使う定義なので、曲線は描かない） */
const CUBIC: SampleItem = { latex: String.raw`f\left(z\right)=z^3-1` }

// ---- 双曲幾何（文書 3 の Y3）の部品 ----

/** 円板の模型の表示範囲（既定の ±10 では円板が小さく見える） */
const DISK_VIEW: SampleView = { dims: 3, half: 1.2 }
/** 境の円 |z| = 1（無限遠。描く行は自動では描かない） */
const RIM: SampleItem = { latex: 'x^2+y^2=1', options: { color: '#444444', lineWidth: 1.5 } }
/** 上半平面の模型の境（実軸） */
const REAL_AXIS: SampleItem = { latex: 'y=0', options: { color: '#444444', lineWidth: 1.5 } }
/** 三角形 PQR の角の和（hangle は真ん中の点での角。p・q・r は点の LaTeX） */
const angleSum = (p: string, q: string, r: string) =>
  `\\operatorname{hangle}\\left(${q},${p},${r}\\right)+\\operatorname{hangle}\\left(${p},${q},${r}\\right)+\\operatorname{hangle}\\left(${p},${r},${q}\\right)`
/** 自己同型の例の測地線の格子: 実軸・虚軸に直角に交わる所（原点からの距離 d で sinh² d < 1 なら縦と横が全部交わる。t = 0.4 で sinh d ≈ 0.95） */
const GRID_T = ['0', '0.2', '-0.2', '0.4', '-0.4']
/**
 * 図の上でドラッグできる点の 2 つの実数のスライダー p_1・p_2（取っ手は実数のスライダーの 1 次式の点だけで、複素数のスライダーの点はつかめない）。
 * 範囲は目安（ドラッグは範囲の外へも動く。描く行が誤りになる所へは、条件の行で出さない）
 */
const pointSliders = (sub: string, x: number, y: number, xs: [number, number], ys: [number, number]): SampleItem[] =>
  [x, y].map((v, k) => ({
    latex: `${sub}_${k + 1}=${v}`,
    param: `${sub}${k + 1}`,
    options: { slider: { min: (k ? ys : xs)[0], max: (k ? ys : xs)[1], complex: false, stack: false } },
  }))
/** 点 (p_1, p_2) の LaTeX（描く行・値の行に直接書く。点の定義の行 P = (p_1, p_2) は原点からの矢印で描かれ、円板では直径（測地線）に見えて紛らわしいので使わない） */
const pt = (sub: string) => `\\left(${sub}_1,${sub}_2\\right)`
/** 点の行 (p_1, p_2)（図の上でドラッグできる） */
const pointRow = (sub: string, color = '#c74440'): SampleItem => ({ latex: pt(sub), options: { color, lineWidth: 4 } })
/** 円板の点の範囲（四隅でも |z| ≈ 0.976 で円板の中） */
const DISK_RANGE: [number, number] = [-0.69, 0.69]
/** 点 (p_1, p_2) を円板の外へ出さない条件の行（外へ出すと描く行が「双曲平面の点は |p| < 1 にしてください」になる） */
const keepInDisk = (subs: string[]): SampleItem => ({ latex: subs.map((s) => `${s}_1^2+${s}_2^2<0.98`).join(',\\ ') })
/** 敷き詰め・自己同型を動かす点 s = s_1 + s_2 i（図の上の点 (s_1, s_2) をドラッグする） */
const MOVE = 's_1+s_2i'
const moveItems = (range: [number, number], disk: boolean): SampleItem[] => [
  ...pointSliders('s', 0, 0, range, range),
  ...(disk ? [keepInDisk(['s'])] : []),
]
/** 円板の敷き詰め {p, q}（s をドラッグすると流れる） */
function tilingSample(label: string, p: number, q: number, color: string): Sample {
  return {
    label,
    flat: true,
    openFolder: true,
    view: DISK_VIEW,
    items: [
      ...moveItems(DISK_RANGE, true),
      RIM,
      { latex: `\\operatorname{tiling}\\left(${p},${q},${MOVE}\\right)`, options: { color } },
      pointRow('s', '#000000'),
    ],
  }
}

/** 旧い欄のままの並び。分け直し（文書 38）の表 samples/placement.ts は、この欄の題名で行き先を書く */
export const OLD_SAMPLE_GROUPS: SampleGroup[] = withViewSamples([
  CURVE_IMPLICIT,
  CURVE_PARAMETRIC,
  {
    field: 'グラフと座標',
    title: '曲面・曲線',
    samples: [
      {
        label: 'ガウス曲面（格子のみ・a で高さ）',
        items: [
          { latex: 'a=1', param: 'a' },
          {
            latex: 'z=2ae^{-\\frac{x^2+y^2}{4}}-1',
            options: {
              color: '#3fb6c8',
              opacity: 0,
              grid: { enabled: true, x: 0.25, y: 0.25, z: 0, u: 24, v: 24, width: 1 },
            },
          },
        ],
      },
      { label: '鞍形 z = (x² − y²)/4', items: [{ latex: 'z=\\frac{x^2-y^2}{4}' }] },
      {
        label: '階段 z = ⌊x⌋/2 + ⌊y⌋/4（段差の壁つき）',
        items: [
          {
            latex: 'z=\\frac{\\left\\lfloor x\\right\\rfloor}{2}+\\frac{\\left\\lfloor y\\right\\rfloor}{4}',
            options: { color: '#1a9ea0', walls: true },
          },
        ],
      },
      {
        label: 'らせん（曲線）',
        items: [
          {
            latex: '\\left(4\\cos t,4\\sin t,\\frac{t}{5}\\right)',
            options: { color: '#c74440', ranges: { t: ['-4\\pi', '4\\pi'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '伸びるらせん（0 ≤ t ≤ b の b を再生）',
        play: 'b',
        items: [
          { latex: 'b=0.1', param: 'b', options: { slider: { min: 0, max: 24, complex: false, stack: false } } },
          {
            latex: '\\left(3\\cos t,3\\sin t,\\frac{t}{4}-3\\right)',
            options: { color: '#c74440', lineWidth: 4, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '広がるトーラス（0 ≤ u ≤ c の c を再生）',
        play: 'c',
        items: [
          { latex: 'c=0.1', param: 'c', options: { slider: { min: 0, max: 6.3, complex: false, stack: false } } },
          {
            latex: '\\left(\\left(3+\\cos v\\right)\\cos u,\\left(3+\\cos v\\right)\\sin u,\\sin v\\right)',
            options: { color: '#6042a6', ranges: { t: TWO_PI, u: ['0', 'c'], v: TWO_PI } },
          },
        ],
      },
      {
        label: '中身の詰まったトーラス（媒介変数3つの立体）',
        items: [
          {
            latex:
              '\\left(\\left(3+t\\cos v\\right)\\cos u,\\left(3+t\\cos v\\right)\\sin u,t\\sin v\\right)',
            options: {
              color: '#fa7e19',
              ranges: { t: ['0', '1.5'], u: ['\\frac{\\pi}{6}', '\\frac{5\\pi}{3}'], v: TWO_PI },
              grid: { enabled: true, x: 1, y: 1, z: 0, u: 24, v: 12, w: 3, width: 1 },
            },
          },
        ],
      },
      {
        label: 'トーラス（媒介変数の曲面）',
        items: [
          {
            latex: '\\left(\\left(3+\\cos v\\right)\\cos u,\\left(3+\\cos v\\right)\\sin u,\\sin v\\right)',
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: 'トーラスの上の測地線（向きを 4 つ。⚙ で始点・向き・長さ）',
        items: [
          {
            latex: '\\left(\\left(3+\\cos v\\right)\\cos u,\\left(3+\\cos v\\right)\\sin u,\\sin v\\right)',
            options: { color: '#6042a6', geodesic: { start: ['0', '0'], theta: '\\left[0.3,0.6,0.9,1.2\\right]', length: '40' } },
          },
        ],
      },
      {
        label: '鞍 z = (x² − y²)/4 の曲率（ガウス曲率 K）と測地線',
        items: [
          {
            latex: 'z=\\frac{x^2-y^2}{4}',
            options: { color: '#2d70b3', curvature: 'gauss', geodesic: { start: ['0', '0'], theta: '\\left[0,\\frac{\\pi}{6},\\frac{\\pi}{3},\\frac{\\pi}{2}\\right]', length: '' } },
          },
        ],
      },
      {
        // 文書 6 の L7: 交点が 2 つある点の軌跡は、枝を追って、2 つの交点が合流する所（重解）でつなぐ
        label: '円と直線 y = t の交点 Q の軌跡（2 つの交点は t = ±1 の接する所でつながり、1 つの円になる。t のスライダーで直線を動かす）',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [
          { latex: 't=0.4', param: 't', options: { slider: { min: -1.5, max: 1.5, complex: false, stack: false } } },
          { latex: 'y=t', options: { color: '#888888' } },
          { latex: 'Q=\\operatorname{meet}\\left(x^2+y^2=1,y=t\\right)', options: { color: '#2d70b3' } },
          { latex: '\\operatorname{locus}\\left(Q,t,-1.5,1.5\\right)', options: { color: '#c74440' } },
        ],
      },
      // ---- 文書 23 の ST8: 枝を追う曲線・空間曲線と結び目の式・名前のある媒介変数の曲面・媒介変数 3 つ以上 ----
      {
        label: '√z の枝を円に沿って追う — z = eⁱᵗ が 1 周しても √z は半周で −1、2 周でやっと 1 に戻る（b を再生）',
        flat: true,
        play: 'b',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'b=0.1', param: 'b', options: { slider: { min: 0, max: 12.57, complex: false, stack: false } } },
          { latex: String.raw`(\cos t,\sin t)`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos(t/2),\sin(t/2))`, options: { color: '#c74440', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: '∛z の 3 つの枝 — z = eⁱᵗ が 1 周する間に、どの枝も 1/3 周進んで隣の枝の始まりへ移る（b を再生）',
        flat: true,
        play: 'b',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'b=0.1', param: 'b', options: { slider: { min: 0, max: 6.29, complex: false, stack: false } } },
          { latex: String.raw`(\cos t,\sin t)`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos(t/3),\sin(t/3))`, options: { color: '#c74440', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos((t+2\pi)/3),\sin((t+2\pi)/3))`, options: { color: '#2d70b3', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos((t+4\pi)/3),\sin((t+4\pi)/3))`, options: { color: '#388c46', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: '原点の周りを回る回数 — 円 (a + cos t, sin t) は a < 1 なら原点を 1 回囲み、a > 1 で外れて 0 回（a を動かす）',
        flat: true,
        view: { dims: 3, half: 2.5, xy: [-2, 4, -2, 2] },
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 2.5, complex: false, stack: false } } },
          { latex: String.raw`(a+\cos t,\sin t)`, options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: '\\left(0,0\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: '単位球面と円柱 x² + y² = r² の交わり — r < 1 で円 2 つ、r = 1 で赤道の 1 つ、r > 1 で無し（r を動かす）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'r=0.6', param: 'r', options: { slider: { min: 0, max: 1.2, complex: false, stack: false } } },
          { latex: String.raw`x^2+y^2+z^2=1`, options: { color: '#2d70b3', opacity: 0.5 } },
          { latex: String.raw`x^2+y^2=r^2`, options: { color: '#fa7e19', opacity: 0.6 } },
        ],
      },
      {
        label: '三葉結び目を式 1 本で (sin t + 2 sin 2t, cos t − 2 cos 2t, −sin 3t)',
        view: { dims: 3, half: 3.5 },
        items: [{ latex: String.raw`\left( \sin t + 2\sin(2t), \cos t - 2\cos(2t), -\sin(3t) \right)`, options: { color: '#c74440', lineWidth: 4 } }],
      },
      {
        label: '8 の字結び目を式 1 本で ((2 + cos 2t) cos 3t, (2 + cos 2t) sin 3t, sin 4t)',
        view: { dims: 3, half: 3.5 },
        items: [{ latex: String.raw`\left( (2 + \cos(2t))\cos(3t), (2 + \cos(2t))\sin(3t), \sin(4t) \right)`, options: { color: '#388c46', lineWidth: 4 } }],
      },
      {
        label: '空間のリサージュ曲線 (sin 3t, sin(4t + π/4), sin 5t)（振動数 3・4・5 の 3 つの向きの往復）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`(\sin(3t), \sin(4t + \pi/4), \sin(5t))`, options: { color: '#6042a6', lineWidth: 3 } }],
      },
      {
        label: 'リサージュ結び目 (cos 3t, cos(5t + 0.7), cos(7t + 0.2))（位相をずらすと曲線が自分と交わらず、結び目になる）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`(\cos(3t), \cos(5t + 0.7), \cos(7t + 0.2))`, options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: '上下に波打つ輪 (cos t, sin t + 0.3 cos 2t, 0.3 sin 3t)（ボロミアン環の 1 本に使う形）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`(\cos t, \sin t + 0.3\cos(2t), 0.3\sin(3t))`, options: { color: '#2d70b3', lineWidth: 4 } }],
      },
      {
        label: 'ディニの曲面 — 擬球をねじりながら軸の向きに伸ばす（u で 2 周）',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`\left( \cos u \sin v, \sin u \sin v, \cos v + \ln\left(\tan\frac{v}{2}\right) + 0.2 u \right)`,
            options: { color: '#1a9ea0', ranges: { t: TWO_PI, u: ['0', '4\\pi'], v: ['0.05', '2'] } },
          },
        ],
      },
      {
        label: 'エンネパー曲面を多項式の式で (u − u³/3 + uv², v − v³/3 + u²v, u² − v²)（範囲を広げると縁が自分と交わる）',
        view: { dims: 3, half: 5 },
        items: [
          {
            latex: String.raw`\left( u - \frac{u^3}{3} + u v^2, v - \frac{v^3}{3} + u^2 v, u^2 - v^2 \right)`,
            options: { color: '#2d70b3', ranges: { t: TWO_PI, u: ['-2', '2'], v: ['-2', '2'] } },
          },
        ],
      },
      {
        label: '螺旋面から懸垂面へ曲げる — a = 0 でヘリコイド、a = π/2 でカテノイド（面の長さを変えない変形。a を再生）',
        play: 'a',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=0', param: 'a', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false } } },
          {
            latex: String.raw`\left( \cos a \sinh v \sin u + \sin a \cosh v \cos u, -\cos a \sinh v \cos u + \sin a \cosh v \sin u, u \cos a + v \sin a \right)`,
            options: { color: '#c74440', ranges: { t: TWO_PI, u: ['-\\pi', '\\pi'], v: ['-1.5', '1.5'] } },
          },
        ],
      },
      {
        label: 'ボーイ曲面（アペリの式）— 射影平面を自分と交わりながら空間に置いた面',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( \frac{\sqrt{2}\cos^2 v \cos(2u) + \cos u \sin(2v)}{2 - \sqrt{2}\sin(3u)\sin(2v)}, \frac{\sqrt{2}\cos^2 v \sin(2u) - \sin u \sin(2v)}{2 - \sqrt{2}\sin(3u)\sin(2v)}, \frac{3\cos^2 v}{2 - \sqrt{2}\sin(3u)\sin(2v)} \right)`,
            options: { color: '#6042a6', ranges: { t: TWO_PI, u: ['0', '\\pi'], v: ['0', '\\pi'] } },
          },
        ],
      },
      {
        label: 'クロスキャップ (sin u sin 2v, sin 2u sin²v, cos 2u sin²v) — 自分と交わる線分と、その端のつまんだ点',
        view: { dims: 3, half: 1.2 },
        items: [
          {
            latex: String.raw`\left( \sin u \sin(2v), \sin(2u) \sin^2 v, \cos(2u) \sin^2 v \right)`,
            options: { color: '#fa7e19', ranges: { t: TWO_PI, u: ['0', '\\pi'], v: ['0', '\\pi'] } },
          },
        ],
      },
      {
        label: 'ねじれた角柱 (u cos t − v sin t, u sin t + v cos t, t) — 正方形の断面を高さ t だけ回す（媒介変数 3 つの立体）',
        view: { dims: 3, half: 3.5 },
        items: [
          {
            latex: String.raw`(u \cos t - v \sin t, u \sin t + v \cos t, t)`,
            options: { color: '#388c46', ranges: { t: ['-\\pi', '\\pi'], u: ['-1', '1'], v: ['-1', '1'] } },
          },
        ],
      },
      {
        label: '媒介変数 4 つで 3 次元へ (t₁ cos t₂, t₁ sin t₂, t₃ cos t₄ + t₄ sin t₃) — (t₁, t₂) が円板、(t₃, t₄) が高さを受け持って円柱を埋める',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`\left( t_1 \cos t_2, t_1 \sin t_2, t_3 \cos t_4 + t_4 \sin t_3 \right)`,
            options: { color: '#2d70b3', opacity: 0.6, ranges: { t1: ['0', '2'], t2: TWO_PI, t3: ['0', '1'], t4: ['0', '1'] } },
          },
        ],
      },
      {
        label: '符号の市松 (u, v, sign(sin u sin v)) — 値が ±1 で跳ぶ所で面を切り、縦の壁を張らない',
        view: { dims: 3, half: 6.5 },
        items: [
          {
            latex: String.raw`\left( u, v, \operatorname{sign}(\sin(u)\sin(v)) \right)`,
            options: { color: '#1a9ea0', ranges: { t: TWO_PI, u: ['-2\\pi', '2\\pi'], v: ['-2\\pi', '2\\pi'] } },
          },
        ],
      },
      {
        label: '懸垂面 (cosh u cos v, cosh u sin v, u) — 懸垂線を軸の周りに回した面（平均曲率 0）',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`(\cosh(u)\cos(v), \cosh(u)\sin(v), u)`,
            options: { color: '#1a9ea0', ranges: { t: TWO_PI, u: ['-1.5', '1.5'], v: TWO_PI } },
          },
        ],
      },
      {
        label: 'ガブリエルのラッパ (u, cos v / u, sin v / u) — y = 1/x を x ≥ 1 で回す。中の体積は π なのに、面の広さは限りが無い',
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: String.raw`\left( u, \frac{\cos v}{u}, \frac{\sin v}{u} \right)`,
            options: { color: '#fa7e19', ranges: { t: TWO_PI, u: ['1', '8'], v: TWO_PI } },
          },
        ],
      },
      ...FV16B_SURFACE,
    ],
  },
  // 文書 23 の ST8: 欄「陽関数のグラフと特異点」（samples/explicit.ts）
  GROUP_EXPLICIT,
  {
    field: 'グラフと座標',
    title: '陰関数',
    samples: [
      { label: '球 x² + y² + z² = 4', items: [{ latex: 'x^2+y^2+z^2=4' }] },
      {
        label: 'リストで3つの球 x² + y² + z² = [1, 4, 9]',
        items: [
          {
            latex: 'x^2+y^2+z^2=\\left[1,4,9\\right]',
            options: { color: '#2d70b3', opacity: 0.45 },
          },
        ],
      },
      {
        label: '接するだけ (x² + y² − 4)²(z − 1)² = 0',
        items: [{ latex: '\\left(x^2+y^2-4\\right)^2\\left(z-1\\right)^2=0', options: { color: '#6042a6' } }],
      },
      {
        label: 'ジャイロイド',
        items: [{ latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0', options: { color: '#c74440' } }],
      },
      // 画素ごとの描き方（GPU の光線。計画 12 章）でよく描ける式。メッシュでは崩れる・消える
      {
        label: 'tan x = z y（極に偽の壁が出ない）',
        items: [{ latex: '\\tan\\left(x\\right)=zy', options: { color: '#388c46' } }],
      },
      {
        label: '細い輪（管の太さ 0.02。メッシュでは消える）',
        items: [{ latex: '\\left(\\sqrt{x^2+y^2}-3\\right)^2+z^2=0.01^2', options: { color: '#fa7e19' } }],
      },
      {
        label: '⌊x⌋ + ⌊y⌋ + ⌊z⌋ = 0（解が体積を持つ）',
        items: [{ latex: '\\left\\lfloor x\\right\\rfloor+\\left\\lfloor y\\right\\rfloor+\\left\\lfloor z\\right\\rfloor=0', options: { color: '#2d70b3' } }],
      },
      // ---- 文書 23 の ST7: 楕円体・周期的な極小曲面の近似・符号の変わらない式・max と mod で作る形・平面の陰関数の曲線 ----
      {
        label: '楕円体 x²/a² + y²/b² + z²/c² = 1（a・b・c で軸の長さ。そろえると球）',
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`a=2`, param: 'a', options: { slider: { min: 0.3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`b=1`, param: 'b', options: { slider: { min: 0.3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`c=1`, param: 'c', options: { slider: { min: 0.3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`\frac{x^2}{a^2}+\frac{y^2}{b^2}+\frac{z^2}{c^2}=1`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'ジャイロイドを x = 0 で切る — 面が空間を 2 つの迷路に分ける',
        view: { dims: 3, half: 5 },
        cut: { axis: 0, pos: 0 },
        items: [{ latex: String.raw`\sin(x)\cos(y) + \sin(y)\cos(z) + \sin(z)\cos(x) = 0`, options: { color: '#c74440' } }],
      },
      {
        label: 'シュワルツの P 曲面の近似 cos x + cos y + cos z = 0',
        view: { dims: 3, half: 5 },
        items: [{ latex: String.raw`\cos(x) + \cos(y) + \cos(z) = 0`, options: { color: '#1a9ea0' } }],
      },
      {
        label: 'シュワルツの P 曲面を x = 0 で切る（±2π の箱。管が立方格子の 3 方向に伸びる）',
        view: { dims: 3, half: 6.3 },
        cut: { axis: 0, pos: 0 },
        items: [{ latex: String.raw`\cos x+\cos y+\cos z=0`, options: { color: '#1a9ea0' } }],
      },
      {
        label: 'シュワルツの D 曲面の近似（sin と cos の積 4 つの和 = 0）',
        view: { dims: 3, half: 5 },
        items: [
          {
            latex: String.raw`\sin(x)\sin(y)\sin(z) + \sin(x)\cos(y)\cos(z) + \cos(x)\sin(y)\cos(z) + \cos(x)\cos(y)\sin(z) = 0`,
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: 'シュワルツの D 曲面を x = 0 で切る（±2π の箱。ダイヤモンドの格子の向きに管が伸びる）',
        view: { dims: 3, half: 6.3 },
        cut: { axis: 0, pos: 0 },
        items: [
          { latex: String.raw`\sin x\sin y\sin z+\sin x\cos y\cos z+\cos x\sin y\cos z+\cos x\cos y\sin z=0`, options: { color: '#6042a6' } },
        ],
      },
      {
        label: 'ネオヴィウス曲面の近似 3(cos x + cos y + cos z) + 4 cos x cos y cos z = 0',
        view: { dims: 3, half: 5 },
        items: [{ latex: String.raw`3(\cos x + \cos y + \cos z) + 4\cos x \cos y \cos z = 0`, options: { color: '#388c46' } }],
      },
      {
        label: 'シェーンの I-WP 曲面の近似（cos の積の和と cos 2x の和の差 = 0）',
        view: { dims: 3, half: 6.3 },
        items: [{ latex: String.raw`2(\cos x\cos y+\cos y\cos z+\cos z\cos x)-(\cos(2x)+\cos(2y)+\cos(2z))=0`, options: { color: '#fa7e19' } }],
      },
      {
        label: '2 乗した球の式 (x² + y² + z² − 4)² = 0 — 符号が変わらなくても球が出る',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`(x^2 + y^2 + z^2 - 4)^2 = 0`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'F = 0 と F² = 0 を重ねる（F = x² + y² + z² − 1。どちらも同じ球）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: String.raw`x^2+y^2+z^2-1=0`, options: { color: '#2d70b3', opacity: 0.5 } },
          { latex: String.raw`\left(x^2+y^2+z^2-1\right)^2=0`, options: { color: '#c74440', opacity: 0.5 } },
        ],
      },
      {
        label: '0 以上の項の和 = 0 で空間の曲線 — 円柱 x² + y² = 1（灰色）と平面 z = x（青）の交わり',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`(x^2 + y^2 - 1)^2 + (z - x)^2 = 0`, options: { color: '#c74440', lineWidth: 4 } },
          { latex: String.raw`x^2+y^2=1`, options: { color: '#888888', opacity: 0.2 } },
          { latex: String.raw`z=x`, options: { color: '#2d70b3', opacity: 0.2 } },
        ],
      },
      {
        label: 'max で共通部分 — 球と立方体の重なり（辺と角が鋭いまま）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`\max\left(x^2 + y^2 + z^2 - 2.2, \max(|x|, |y|, |z|) - 1.2\right) = 0`, options: { color: '#fa7e19' } }],
      },
      {
        label: 'max(A, −B) で差 — 立方体から球をくり抜く',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`\max\left(\max(|x|, |y|, |z|) - 1.2, -(x^2 + y^2 + z^2 - 1.5)\right) = 0`, options: { color: '#388c46' } }],
      },
      {
        label: 'mod でくり返す球 — 1 つの球の式を周期 2 で並べる',
        view: { dims: 3, half: 5 },
        items: [
          {
            latex: String.raw`\left(\operatorname{mod}(x+1, 2)-1\right)^2 + \left(\operatorname{mod}(y+1, 2)-1\right)^2 + \left(\operatorname{mod}(z+1, 2)-1\right)^2 = 0.6^2`,
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: 'トロピカルな曲面 — max だけの式は平らな面のつぎはぎになる',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\max(0, x, y, z, x+y-1, y+z-1) = \max(x+z, 0.5)`, options: { color: '#1a9ea0' } }],
      },
      {
        label: 'チェビシェフ多項式で作る 4 次曲面 T₄(x) + T₄(y) + T₄(z) = −1',
        view: { dims: 3, half: 1.3 },
        items: [{ latex: String.raw`8(x^4+y^4+z^4)-8(x^2+y^2+z^2)+4=0`, options: { color: '#c74440' } }],
      },
      {
        label: '平面 x = 1（灰色）を原点で反転すると球 — x/(x² + y² + z²) = 1',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`\frac{x}{x^2+y^2+z^2}=1`, options: { color: '#2d70b3' } },
          { latex: String.raw`x=1`, options: { color: '#888888', opacity: 0.25 } },
        ],
      },
      {
        label: 'z = tan x — 漸近線の所で面をつながない',
        view: { dims: 3, half: 4 },
        items: [{ latex: String.raw`z=\tan x`, options: { color: '#388c46' } }],
      },
      {
        label: 'デカルトの葉線 x³ + y³ = 3xy（原点で自分と交わる。平面）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x^3 + y^3 - 3 x y = 0`, options: { color: '#c74440' } }],
      },
      {
        label: 'カッシーニの卵形線 — レムニスケートの少し外で 1 つにつながった形（平面）',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`(x^2 + y^2)^2 - 2(x^2 - y^2) = 1.05^4 - 1`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'クラインの 4 次曲線を平面で x³y + y³ + x = 0',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x^3 y + y^3 + x = 0`, options: { color: '#6042a6' } }],
      },
      {
        label: '原点でとがる曲線 4x³ + 27y² = 0（3 次式が重根を持つ係数の所。平面）',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [{ latex: String.raw`4x^3+27y^2=0`, options: { color: '#fa7e19' } }],
      },
    ],
  },
  GROUP_SURFACES,
  // ---- 断面（文書 10 の SL11）: どれも 2D の切り口で開き、断面の ▶（往復）を始める。(9)〜(11) は座標系の座標面で切る（SL12・SL13） ----
  {
    field: 'グラフと座標',
    title: '断面',
    samples: [
      {
        label: '球の中の密度 — 3 重積分の断面の塗りと、断面の積分のグラフ A(z)（∫A dz = 64π/15）',
        view: { dims: 3, half: 3 },
        items: [{ latex: '\\iiint_{x^2+y^2+z^2\\le4}\\left(1-\\frac{x^2+y^2+z^2}{4}\\right)dV' }],
        integral: 1,
        slice: { play: true },
      },
      {
        label: 'トーラスの断面 — yz 平面で切ると、2 つの円板がつながって 1 つに（x = 1 で 8 の字）',
        view: { dims: 3, half: 3.5 },
        items: [{ latex: '\\left(\\sqrt{x^2+y^2}-2\\right)^2+z^2\\le1', options: { color: '#c74440' } }],
        slice: { plane: 0, play: true },
      },
      {
        label: 'z = x² − y² の等高線 — c の符号で双曲線の向きが変わる（c = 0 で 2 本の直線）',
        view: { dims: 3, half: 3 },
        items: [{ latex: 'z=x^2-y^2', options: { color: '#2d70b3', lineWidth: 4 } }],
        slice: { play: true },
      },
      {
        label: 'ジャイロイド — 断面の迷路が、位置とともに組み替わる',
        view: { dims: 3, half: 4 },
        items: [{ latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0', options: { color: '#388c46', lineWidth: 4 } }],
        slice: { play: true },
      },
      {
        label: '円錐曲線 — 円錐を傾けた面で切る（円 → 楕円 → 放物線（θ = 45°）→ 双曲線）',
        view: { dims: 3, half: 3 },
        items: [{ latex: 'x^2+y^2=z^2', options: { color: '#6042a6', lineWidth: 4 } }],
        slice: { pos: 1, playTilt: true },
      },
      {
        label: '3 変数の関数 sin x cos y · z — 断面の値の塗り（z = 0 で全部 0、z の符号で色が反転）',
        view: { dims: 3, half: 4 },
        items: [{ latex: '\\sin x\\cos y\\cdot z' }],
        slice: { play: true },
      },
      {
        label: 'ベクトル場 (−yz, xz, 0) — z = c の面の中で回る（c の符号で向きが反転）',
        view: { dims: 3, half: 3 },
        items: [{ latex: '\\left(-yz,xz,0\\right)', options: { color: '#2d70b3' } }],
        slice: { play: true },
      },
      {
        label: '4 変数 f(x, y, z, t) — 時刻 t のスライダーで動く密度（t も ▶ で再生）',
        view: { dims: 3, half: 3 },
        openFolder: true,
        play: 't',
        items: [
          { latex: 't=0', param: 't', options: { slider: { min: 0, max: 6.2832, complex: false, stack: false } } },
          { latex: 'e^{-\\left(\\left(x-1.5\\cos t\\right)^2+\\left(y-1.5\\sin t\\right)^2+\\left(z-\\sin t\\right)^2\\right)}' },
        ],
        slice: { play: true },
      },
      {
        label: '球の上の地図 — 球座標の r 一定（横 φ・奥 θ）。緯線・経線と、赤道の丸い球・北極の横に伸びた球',
        view: { dims: 3, half: 3 },
        openFolder: true,
        items: [
          { latex: 'z=\\left[-1.5,-1,-0.5,0,0.5,1,1.5\\right]', options: { color: '#2d70b3', lineWidth: 3 } },
          { latex: 'y=x', options: { color: '#388c46', lineWidth: 3 } },
          { latex: 'x^2+\\left(y-2\\right)^2+z^2\\le0.25', options: { color: '#c74440' } },
          { latex: 'x^2+y^2+\\left(z-2\\right)^2\\le0.25', options: { color: '#fa7e19' } },
        ],
        slice: { coord: 'sphere', plane: 0, swap: true, pos: 2, play: true },
      },
      {
        label: '円柱を開く — 円柱座標の r 一定を長さで開く（z = x が 1 周期の波 z = r cos(s/r)、y = 1 は r < 1 で消える）',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'z=x', options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: 'y=1', options: { color: '#c74440', lineWidth: 4 } },
        ],
        slice: { coord: 'cylinder', plane: 0, play: true },
      },
      {
        label: '電子の雲を同心球で見る — 2p 軌道の密度 z²e^{−r}。濃い球面は r = 2、A(r) = 4πr⁴e^{−r}/3 の山は r = 4',
        view: { dims: 3, half: 8 },
        // 色の範囲は 0〜0.55（いちばん濃い所 4e^{−2} ≈ 0.54 まで。自動の 1 %〜99 % では r = 2 の極の近くが色の端に張り付く）
        items: [{ latex: 'z^2e^{-\\sqrt{x^2+y^2+z^2}}', options: { sliceGraph: true, paintRange: [0, 0.55] } }],
        slice: { coord: 'sphere', plane: 0, swap: true, play: true },
      },
      {
        label: '断面の位置を a で — 球の切り口の円と、半径 √(4 − a²) が一緒に動く',
        view: { dims: 3, half: 3 },
        openFolder: true,
        play: 'a',
        items: [
          { latex: 'a=0', param: 'a', options: { slider: { min: -2, max: 2, complex: false, stack: false } } },
          { latex: 'x^2+y^2+z^2=4', options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: '\\sqrt{4-a^2}' },
        ],
        slice: { plane: 2 },
        fieldExprs: { 'flat.pos.2': 'a' },
      },
    ],
  },
  {
    field: '式と計算',
    title: '関数・Σ',
    samples: [
      {
        label: '関数の定義と合成 f(x) = x²、z = f(x) − f(y)',
        items: [
          { latex: 'f\\left(x\\right)=\\frac{x^2}{4}', options: { color: '#c74440', visible: false } },
          { latex: 'z=f\\left(x\\right)-f\\left(y\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '矩形波のフーリエ級数（N を再生）',
        play: 'N',
        items: [
          { latex: 'N=1', param: 'N', options: { slider: { min: 1, max: 30, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          {
            latex: 'y=\\frac{4}{\\pi}\\sum_{n=1}^{N}\\frac{\\sin\\left(\\left(2n-1\\right)x\\right)}{2n-1}',
            options: { color: '#388c46' },
          },
        ],
      },
    ],
  },
  {
    // 文書 19（plan-ellipsis.md）の EL9。「…」の略記。書いた項から計算エンジンが規則を読み、「読み方: …」の行に出す。
    // ⚙ の「明示の形に書き直す」で Σ・Π・漸化式の式に置き換えられる
    field: '式と計算',
    title: '… の略記',
    samples: [
      {
        label: '1 + 2 + ⋯ + n（n を動かす）',
        play: 'n',
        flat: true,
        view: { dims: 3, half: 6 },
        items: [
          { latex: 'n=5', param: 'n', options: { slider: { min: 1, max: 12, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: '1+2+\\cdots+n', options: { color: '#c74440' } },
          { latex: 'y=1+x+x^2+\\cdots+x^n', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '1 + ½ + ¼ + ⋯ = 2 と 1 + x + x² + ⋯（|x| < 1）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: '1+\\frac{1}{2}+\\frac{1}{4}+\\cdots', options: { color: '#c74440' } },
          { latex: 'y=1+x+x^2+\\cdots', options: { color: '#2d70b3' } },
          { latex: 'y=\\frac{1}{1-x}', options: { color: '#888888', visible: false } },
        ],
      },
      {
        label: 'ライプニッツの級数 4(1 − ⅓ + ⅕ − ⋯) = π',
        flat: true,
        view: { dims: 3, half: 6, xy: [-1, 14, -1, 5] },
        items: [{ latex: '4\\left(1-\\frac{1}{3}+\\frac{1}{5}-\\cdots\\right)', options: { color: '#388c46' } }],
      },
      {
        label: 'ウォリスの積 2(2/1 · 2/3 · 4/3 · 4/5 ⋯) = π',
        flat: true,
        view: { dims: 3, half: 6, xy: [-1, 14, -1, 5] },
        items: [{ latex: '2\\left(\\frac{2}{1}\\cdot\\frac{2}{3}\\cdot\\frac{4}{3}\\cdot\\frac{4}{5}\\cdots\\right)', options: { color: '#6042a6' } }],
      },
      {
        label: '黄金比の連分数 1 + 1/(1 + 1/(1 + ⋯))',
        flat: true,
        view: { dims: 3, half: 5, xy: [-1, 10, -1, 3] },
        items: [{ latex: '1+\\cfrac{1}{1+\\cfrac{1}{1+\\cdots}}', options: { color: '#fa7e19' } }],
      },
      {
        label: '√2 の塔 √2^√2^⋯ と 2 つの不動点（階段図）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: 'p_1=1', param: 'p1' },
          { latex: 'h(x)=\\sqrt{2}^{x}', options: { color: '#2d70b3' } },
          { latex: 'y=x', options: { color: '#888888' } },
          { latex: '\\operatorname{cobweb}\\left(h,p_1,14\\right)', options: { color: '#c74440', lineWidth: 3 } },
          { latex: '\\sqrt{2}^{\\sqrt{2}^{\\sqrt{2}^{\\cdots}}}', options: { color: '#388c46' } },
        ],
      },
      {
        label: 'x の塔 x^x^⋯ の収束域（⚙ の段 m で打ち切る）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: 'y=x^{x^{x^{\\cdots}}}', options: { color: '#c74440', nestStage: 3 } }],
      },
      {
        label: 'ラマヌジャンの入れ子の根号 √(1 + 2√(1 + 3√(1 + ⋯))) = 3',
        flat: true,
        view: { dims: 3, half: 5, xy: [-1, 10, -1, 4] },
        items: [{ latex: '\\sqrt{1+2\\sqrt{1+3\\sqrt{1+4\\sqrt{1+\\cdots}}}}', options: { color: '#6042a6' } }],
      },
      {
        label: 'e の連分数 [2; 1, 2, 1, 1, 4, 1, 1, 6, …]',
        flat: true,
        view: { dims: 3, half: 5, xy: [-1, 10, -1, 4] },
        items: [{ latex: '\\left[2;1,2,1,1,4,1,1,6,\\ldots\\right]', options: { color: '#388c46' } }],
      },
      {
        label: '0.999… = 1',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -0.6, 1.8] },
        items: [
          { latex: '0.999\\ldots', options: { color: '#c74440' } },
          { latex: '0.\\overline{142857}', options: { color: '#2d70b3' } },
        ],
      },
    ],
  },
  {
    // 文書 19（plan-ellipsis.md）の EL16。無限積と総積 Π（素数の上の積・q-ポッホハマー記号も）。「… の略記」の後ろ（欄は「式と計算」）。
    // どれも明示の Π で書き、収束・値・図は Σ と同じ道（座標を含む行の ⚙ の「段 m」は m 項の部分積）
    field: '式と計算',
    title: '無限積',
    samples: [
      {
        label: 'sin x の無限積（⚙ の段 m の部分積が sin x に近づく）',
        flat: true,
        view: { dims: 3, half: 7 },
        items: [
          { latex: 'y=\\sin x', options: { color: '#888888' } },
          {
            latex: 'y=x\\prod_{k=1}^{\\infty}\\left(1-\\frac{x^2}{k^2\\pi^2}\\right)',
            options: { color: '#c74440', nestStage: 4 },
          },
        ],
      },
      {
        label: '1/Γ(x) のワイエルシュトラウスの積',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: 'y=\\frac{1}{\\Gamma\\left(x\\right)}', options: { color: '#888888' } },
          {
            latex: 'y=xe^{\\operatorname{eulergamma}x}\\prod_{k=1}^{\\infty}\\left(1+\\frac{x}{k}\\right)e^{-x/k}',
            options: { color: '#2d70b3' },
          },
        ],
      },
      {
        label: 'オイラー積 ∏ 1/(1 − p⁻ˢ) = ζ(s)（s を動かす）',
        play: 's',
        flat: true,
        view: { dims: 3, half: 6 },
        items: [
          { latex: 's=2', param: 's', options: { slider: { min: 2, max: 10, complex: false, stack: false, stepExpr: '0.5', step: 0.5 } } },
          { latex: '\\prod_{p\\ \\text{素数}}\\frac{1}{1-p^{-s}}', options: { color: '#c74440' } },
          { latex: '\\zeta\\left(s\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'ウォリスの積を 3 通りで（Π・⋯・閉じた形の極限）= π',
        flat: true,
        view: { dims: 3, half: 6, xy: [-1, 14, -1, 5] },
        items: [
          { latex: '2\\prod_{k=1}^{\\infty}\\frac{4k^2}{4k^2-1}', options: { color: '#c74440' } },
          { latex: '2\\left(\\frac{2}{1}\\cdot\\frac{2}{3}\\cdot\\frac{4}{3}\\cdot\\frac{4}{5}\\cdots\\right)', options: { color: '#6042a6' } },
          { latex: '\\lim_{n\\to\\infty}\\frac{16^n}{n\\binom{2n}{n}^2}', options: { color: '#388c46' } },
        ],
      },
      {
        label: '∏ cos(x/2ᵏ) = sin x / x',
        flat: true,
        view: { dims: 3, half: 12, xy: [-14, 14, -0.8, 1.6] },
        aspect: 6,
        items: [
          { latex: 'y=\\frac{\\sin x}{x}', options: { color: '#888888' } },
          { latex: 'y=\\prod_{k=1}^{\\infty}\\cos\\frac{x}{2^k}', options: { color: '#fa7e19' } },
        ],
      },
      {
        label: '分割数の母関数 1/(x; x)∞ と級数 1 + x + 2x² + 3x³ + 5x⁴ + ⋯',
        flat: true,
        view: { dims: 3, half: 2, xy: [-1.6, 1.6, -0.5, 4] },
        items: [
          { latex: 'y=\\frac{1}{\\left(x;x\\right)_{\\infty}}', options: { color: '#c74440' } },
          { latex: 'y=1+x+2x^2+3x^3+5x^4+7x^5+11x^6+15x^7+22x^8', options: { color: '#888888' } },
        ],
      },
      {
        label: 'オイラー関数 (x; x)∞ と五角数定理 1 − x − x² + x⁵ + x⁷ − ⋯',
        flat: true,
        view: { dims: 3, half: 1.2, xy: [-1.2, 1.2, -0.3, 1.5] },
        items: [
          { latex: 'y=\\left(x;x\\right)_{\\infty}', options: { color: '#388c46' } },
          { latex: 'y=1-x-x^2+x^5+x^7-x^{12}-x^{15}+x^{22}+x^{26}', options: { color: '#888888' } },
        ],
      },
    ],
  },
  {
    field: '式と計算',
    title: '数学の記法',
    samples: [
      {
        label: '場合分け',
        items: [{ latex: 'z=\\begin{cases}x^2-y^2 & x<0\\\\ \\sin\\left(xy\\right) & \\text{otherwise}\\end{cases}', options: { color: '#c74440' } }],
      },
      {
        label: '定積分で定義した関数 ∫₀ˣ e^(−t²) dt',
        flat: true,
        view: { dims: 3, half: 3, xy: [-3, 3, -1.5, 1.5] },
        items: [{ latex: 'y=\\int_{0}^{x}e^{-t^{2}}\\,dt', options: { color: '#2d70b3' } }],
      },
      {
        label: 'ベクトル場の線積分 ∮ F · dr（らせん。スライダーで t を進める）',
        items: [
          { latex: '\\vec{F}\\left(x,y,z\\right)=\\left(-y,x,1\\right)', options: { color: '#6042a6', opacity: 0.8 } },
          { latex: '\\oint_{\\left\\{\\left(3\\cos t,3\\sin t,t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\vec{F}\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
        ],
        integral: 0.3,
      },
      {
        label: 'ベクトル場の面積分 ∬ F · dS とガウスの発散定理 ∭ ∇ · F dV（球面）',
        items: [
          { latex: '\\vec{G}\\left(x,y,z\\right)=\\left(x,y,z\\right)', options: { color: '#6042a6', opacity: 0.8 } },
          {
            latex: '\\iint_{\\left\\{\\left(3\\sin u\\cos v,3\\sin u\\sin v,3\\cos u\\right)\\mid0\\le u\\le\\pi,0\\le v\\le2\\pi\\right\\}}\\vec{G}\\cdot d\\mathbf{S}',
            options: { color: '#388c46' },
          },
        ],
        integral: 0.5,
      },
      {
        label: 'スカラー場の線積分 ∫ f ds（平面の曲線の上の幕）',
        items: [
          {
            latex: '\\int_{\\left\\{\\left(4\\cos t,2\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}1+\\frac{x^2}{8}\\,ds',
            options: { color: '#fa7e19' },
          },
        ],
        integral: 0.4,
      },
      {
        label: '等式で書いた曲線・曲面の上の積分 ∮ F · dr・∯ f dS（媒介変数なし）',
        items: [
          { latex: '\\oint_{\\left\\{\\left(x,y\\right)\\mid x^2+y^2=4\\right\\}}\\left(-y,x\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2=4,z\\ge0\\right\\}}z\\,dS', options: { color: '#fa7e19' } },
        ],
      },
      {
        label: '集合 {(x, y, z) | x² + y² ≤ 4, 0 ≤ z ≤ x}',
        items: [{ latex: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2\\le4,0\\le z\\le x\\right\\}', options: { color: '#388c46', opacity: 0.6 } }],
      },
      {
        label: '球が通る領域 ∃a ∈ [0, 3]',
        items: [{ latex: '\\exists a\\in\\left[0,3\\right],x^2+y^2+\\left(z-a\\right)^2\\le1', options: { color: '#6042a6', opacity: 0.6 } }],
      },
      {
        label: 'ワイエルシュトラウス関数（連続だがどこでも微分できない。条件 ab > 1 + 3π/2 でスライダーを制限）',
        flat: true,
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          { latex: 'b=13', param: 'b', options: { slider: { min: 1, max: 21, complex: false, stack: false, stepExpr: '2', step: 2 } } },
          { latex: '0<a<1,\\ ab>1+\\frac{3\\pi}{2}', options: { color: '#6042a6' } },
          { latex: 'y=\\sum_{n=0}^{\\infty}a^n\\cos\\left(b^n\\pi x\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'リーマン和と定積分 ∫₀³ (x²/3 + 1) dx（近似の方法と n を変える）',
        flat: true,
        integral: 1,
        riemann: { method: 'left', n: 6 },
        items: [{ latex: '\\int_{0}^{3}\\frac{x^2}{3}+1\\,dx', options: { color: '#c74440' } }],
      },
      {
        label: 'テイラー多項式 sin x の近似（N を再生して次数を上げる）',
        flat: true,
        play: 'N',
        items: [
          { latex: 'N=1', param: 'N', options: { slider: { min: 0, max: 19, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: 'y=\\sin x', options: { color: '#2d70b3' } },
          { latex: 'y=\\operatorname{Taylor}\\left(\\sin x,x,0,N\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: '接平面と 2 次近似 Taylor(f, (x, y), (a, b), n)',
        items: [
          { latex: 'f\\left(x,y\\right)=\\sin x\\cos y+1', options: { color: '#2d70b3', opacity: 0.7 } },
          { latex: 'z=\\operatorname{Taylor}\\left(f,\\left(x,y\\right),\\left(1,0.5\\right),1\\right)', options: { color: '#c74440', opacity: 0.6 } },
          { latex: 'z=\\operatorname{Taylor}\\left(f,\\left(x,y\\right),\\left(1,0.5\\right),2\\right)', options: { color: '#388c46', opacity: 0.6 } },
        ],
      },
      {
        label: '停留点の分類 crit f（極大・極小・鞍点）',
        items: [
          { latex: 'z=x^3-3x+y^2', options: { color: '#2d70b3', opacity: 0.7 } },
          { latex: '\\operatorname{crit}\\left(x^3-3x+y^2\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: '最大公約数 z = gcd(x, y)/3',
        items: [{ latex: 'z=\\frac{\\gcd\\left(x,y\\right)}{3}', options: { color: '#fa7e19', walls: true } }],
      },
      // ---- 文書 23 の ST9: 関数の定義・変換・関係の書き方 ----
      {
        label: '指示関数を場合分けで定義 𝟏_[a,b](x)（a・b で区間の両端を動かす）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=-1', param: 'a', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: 'b=1.5', param: 'b', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`\mathbf{1}_{[a, b]}(x) = \begin{cases} 1 & (a \le x \le b) \\ 0 & (\text{otherwise}) \end{cases}`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '符号関数をガウスでならす ∫ e^(−t²) sign(x − t) dt（灰色の √π erf x と重なる）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`y=\sqrt{\pi}\operatorname{erf}\left(x\right)`, options: { color: '#888888', lineWidth: 6 } },
          { latex: String.raw`y=\int_{-\infty}^{\infty} e^{-t^2} \operatorname{sign}(x - t)\,dt`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'ラプラス変換の定義式 𝓛{f}(s) = ∫₀^∞ f(t)e^(−st) dt を確かめる（f と s を変える）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: 's=1', param: 's', options: { slider: { min: 0.2, max: 5, complex: false, stack: false } } },
          { latex: String.raw`f\left(t\right)=\sin t` },
          { latex: String.raw`\mathcal{L}\{f\}(s) = \int_{0}^{\infty} f(t) e^{-s t}\,dt` },
        ],
      },
      {
        label: 'ヘヴィサイド関数 H(x) と幅 ε のガウス δ_ε(x)（ε を小さくすると高く細い山）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`\varepsilon=0.5`, param: 'varepsilon', options: { slider: { min: 0.05, max: 2, complex: false, stack: false } } },
          { latex: String.raw`H(x) = \frac{1 + \operatorname{sign}(x)}{2}`, options: { color: '#2d70b3' } },
          { latex: String.raw`\delta_\varepsilon(x) = \frac{1}{\varepsilon\sqrt{\pi}}e^{-(x/\varepsilon)^2}`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '動く点の軌跡 locus((cos t + ½cos 2t, sin t + ½sin 2t), t)',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\operatorname{locus}\left( \left(\cos t + \frac{1}{2}\cos(2t), \sin t + \frac{1}{2}\sin(2t)\right), t \right)`,
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: '関係を ⇔ で定義 x R y ⇔ x² + y² ≤ 1（関係のグラフは円板）',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`x\,R\,y \iff x^2 + y^2 \le 1`, options: { color: '#388c46', opacity: 0.35 } }],
      },
    ],
  },
  {
    // 文書 13 の RL10。二項関係・写像・同値類・順序・凸性（計画 docs/plan-relations.md）。書き方 → 判定 → 図 → 有限集合 → 順序・凸性の順。
    // 貼り合わせて商にする 3 つ（商 ℝ/ℤ → 円周・商 ℝ²/ℤ² → トーラス・商 メビウスの帯）は、貼り具合 s の 3D の絵が群「位相幾何」の
    // メビウスの帯・クラインの壺の流れの中にあるので、そちらに置いたまま、ここの「同値類と類ごとの塗り」から案内する
    field: '式と計算',
    title: '関係と写像',
    samples: [
      {
        label: '円板の関係 R と逆関係 R⁻¹（(x, y) ∈ R ⇔ (y, x) ∈ R⁻¹。R は (1, 0) を中心とする円板で、R⁻¹ は (0, 1) を中心とする円板）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`R=\left\{\left(x,y\right)\mid\left(x-1\right)^2+y^2\le1\right\}`, options: { color: '#2d70b3', opacity: 0.35 } },
          { latex: String.raw`R^{-1}`, options: { color: '#c74440', opacity: 0.35 } },
        ],
      },
      {
        label: '関係 x ≼ y ⇔ x ≤ y（反射・反対称・推移が ✓ で完全も ✓ なので全順序。判定は情報の行）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x\preceq y\iff x\le y`, options: { color: '#2d70b3', opacity: 0.35 } }],
      },
      {
        label: '関係 x ≺ y ⇔ x < y（非反射・推移。反射律は ✗ で、反例は (a, a)）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x\prec y\iff x<y`, options: { color: '#388c46', opacity: 0.35 } }],
      },
      {
        label: '関係 |x − y| ≤ 1（反射・対称は ✓、推移律は ✗。「✗」の語を押すと、(a, b)・(b, c) は入るのに (a, c) は入らない例を図に出す）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x\,B\,y\iff\left|x-y\right|\le1`, options: { color: '#c74440', opacity: 0.35 } }],
      },
      {
        label: '同値関係 x ∼ y ⇔ x − y ∈ ℤ と同値類 [a]（a を動かすと類の点が動く。⚙「類ごとに塗る」の縞。類を 1 点に貼ると円周になる → 群「位相幾何」の「商 ℝ/ℤ → 円周」）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=0.3', param: 'a', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          { latex: String.raw`x\sim y\iff x-y\in\mathbb{Z}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`\left[a\right]_{\sim}`, options: { color: '#c74440', classPaint: true } },
        ],
      },
      {
        label: '矢印の書き方の写像 f: ℝ → [0, ∞), x ↦ x² と f(x)（y = f(x − 1) のように関数として使える）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`f\colon\mathbb{R}\to\left[0,\infty\right),\ x\mapsto x^2`, options: { color: '#2d70b3' } },
          { latex: String.raw`y=f\left(x-1\right)-1`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '「写像か」の色分け（縦線テスト。k: ℝ → [0, 1], x ↦ x² は |x| > 1 で値が無く灰色の帯、円は |x| < 1 で y が 2 つあって赤の帯）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`k\colon\mathbb{R}\to\left[0,1\right],\ x\mapsto x^2`, options: { color: '#2d70b3' } },
          { latex: String.raw`C=\left\{\left(x,y\right)\in\mathbb{R}\times\mathbb{R}\mid x^2+y^2=1\right\}`, options: { color: '#388c46' } },
        ],
      },
      {
        label: '式で解けない写像 {(x, y) | x = y³ + y}（どの x にも y がちょうど 1 つ。f(x) は y を数で解く。f(2) = 1）',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: String.raw`f=\left\{\left(x,y\right)\mid x=y^3+y\right\}`, options: { color: '#2d70b3' } },
          { latex: String.raw`y=f\left(x\right)+1`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '関係の合成 Q∘P（P で行ってから Q）と P∘Q（順番を替えると別の関係。直線 y = 2x + 2 と y = 2x + 1）',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: String.raw`P=\left\{\left(x,y\right)\mid y=x+1\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`Q=\left\{\left(x,y\right)\mid y=2x\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`Q\circ P`, options: { color: '#2d70b3' } },
          { latex: String.raw`P\circ Q`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '像と逆像（h(x) = x²。像 h[X] は [0, 4]、逆像 h⁻¹[Y] は [−2, −1] ∪ [1, 2]。数直線の集合）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`h\left(x\right)=x^2`, options: { color: '#aaaaaa' } },
          { latex: String.raw`X=\left\{x\mid-1\le x\le2\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`Y=\left\{y\mid1\le y\le4\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`h\left[X\right]`, options: { color: '#2d70b3', lineWidth: 5 } },
          { latex: String.raw`h^{-1}\left[Y\right]`, options: { color: '#c74440', lineWidth: 5 } },
        ],
      },
      {
        label: '像の重なり（極座標の θ ∈ [0, b]。b が 2π を超えると 2 重に覆い、濃く塗る。b = 4π で全部 2 重）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2 },
        items: [
          { latex: 'b=12.5', param: 'b', options: { slider: { min: 0.1, max: 12.56, complex: false, stack: false } } },
          { latex: String.raw`\left\{\left(r\cos\theta,r\sin\theta\right)\mid0\le r\le1,0\le\theta\le b\right\}`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '逆関数の枝（sin x を増減の区間に分けて塗り、折り返した破線が各枝の逆関数。[−π/2, π/2] の枝が arcsin x）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`s\left(x\right)=\sin x`, options: { color: '#2d70b3', inverseBranches: true } },
          { latex: String.raw`y=\arcsin x`, options: { color: '#c74440', lineWidth: 4 } },
        ],
      },
      {
        label: '整除のハッセ図（A = {1, …, 12}、a ⊑ b ⇔ a ∣ b。半順序で、極小元 1・極大元 7〜12。反例の組は「✗」の語を押すと図に出る）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`D=\left\{1,\dots,12\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`a\,H\,b\iff\left(a,b\right)\in D\times D\land a\mid b`, options: { color: '#2d70b3', relation: { view: 'hasse' } } },
        ],
      },
      {
        label: '有限集合の矢印図（E = {1, 2, 3, 4} から G = {0, 1, 2} への m(a) = ⌊a/2⌋。右の 1 に 2 本来るので赤。全射だが単射でない）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`E=\left\{1,2,3,4\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`G=\left\{0,1,2\right\}`, options: { color: '#aaaaaa', visible: false, view: { line: true } } },
          { latex: String.raw`m\colon E\to G,\ a\mapsto\left\lfloor a/2\right\rfloor`, options: { color: '#2d70b3', relation: { view: 'arrows' } } },
        ],
      },
      {
        label: '成分ごとの順序と上界・上限・極大元（単位円板 W。上界の集合 ub(W)・上限 sup W = (1, 1)・極大元のパレート前線。最大元は無い）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`W=\left\{\left(x,y\right)\mid x^2+y^2\le1\right\}`, options: { color: '#2d70b3', opacity: 0.3 } },
          { latex: String.raw`\operatorname{ub}\left(W\right)`, options: { color: '#388c46', opacity: 0.2 } },
          { latex: String.raw`\operatorname{maximal}\left(W\right)`, options: { color: '#c74440', lineWidth: 5 } },
          { latex: String.raw`\sup W`, options: { color: '#6042a6' } },
        ],
      },
      {
        // 文書 13 の PO1・D16。⚙「凸か調べる」を入れた状態で開く（1 変数の関数の定義の行と、エピグラフの集合の定義の行）。
        // 名前はほかのサンプルと被りにくい文字にする（同じ名前は全部の式で同じものになる）
        label: '凸関数とエピグラフ epi k（m を動かすと k(x) = x⁴ − m x² が凸でなくなる。「凸でない ✗」を押すと、はみ出る弦を描く）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2.5, xy: [-2.5, 2.5, -1.5, 3.5] },
        items: [
          { latex: 'm=1', param: 'm', options: { slider: { min: -1, max: 3, complex: false, stack: false } } },
          { latex: 'k\\left(x\\right)=x^4-mx^2', options: { color: '#c74440', convex: true } },
          { latex: 'K=\\operatorname{epi}k', options: { color: '#2d70b3', opacity: 0.25, convex: true } },
        ],
      },
      ...FV16C_RELATION,
    ],
  },
  GROUP_GENERAL,
  LOGIC,
  SET_WRITING_SAMPLES,
  DISCRETE,
  {
    field: '解析',
    title: '積分の見せ方',
    samples: [
      {
        label: '線積分の幕を広げる — 半円の上の x² + y（値は π/2 + 2。▶ 通して再生で、平面を塗る → 経路 → 持ち上げ → 幕 → 広げる）',
        flat: false,
        view: { dims: 3, half: 1.5, xy: [-1.5, 3.5, -1.5, 1.5] },
        integralView: { bands: 8, surface: 0.6 },
        items: [{ latex: '\\int_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le\\pi\\right\\}}x^2+y\\,ds', options: { color: '#fa7e19' } }],
      },
      {
        label: 'ベクトル場の線積分を広げる — 円と F = (−y, x)（高さ 1・長さ 2π の長方形。値は 2π）',
        flat: false,
        view: { dims: 3, half: 2, xy: [-2, 7, -2, 2] },
        integralView: { unroll: 1 },
        items: [{ latex: '\\oint_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\left(-y,x\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } }],
      },
      {
        label: 'ベクトル場の線積分を広げる — 円と F = (1, 0)（正と負が打ち消す。符号の色。値は 0）',
        flat: false,
        view: { dims: 3, half: 2, xy: [-2, 7, -2, 2] },
        integralView: { unroll: 1 },
        items: [{ latex: '\\oint_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\left(1,0\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } }],
      },
      {
        label: '折れ線の経路（角が開く）— {(t, |t|)} の上の x² + 1（▶ で広げる）',
        flat: false,
        view: { dims: 3, half: 2.5 },
        integralView: { bands: 8, play: 'unroll' },
        items: [{ latex: '\\int_{\\left\\{\\left(t,\\left|t\\right|\\right)\\mid-1\\le t\\le1\\right\\}}x^2+1\\,ds', options: { color: '#fa7e19' } }],
      },
      {
        label: '持ち上げる — z = sin x cos y（平面の色が曲面になる。viridis・帯・持ち上げを再生）',
        flat: false,
        view: { dims: 3, half: 4 },
        playLift: true,
        items: [{ latex: 'z=\\sin x\\cos y', options: { color: '#2d70b3', heightColor: 'viridis', bands: 8 } }],
      },
      {
        label: '累積関数 F(x) = ∫₀ˣ sin t dt（x₀ を再生。F = 1 − cos x）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-1, 7, -2, 2] },
        integralView: { play: 'accum' },
        items: [{ latex: 'y=\\int_0^x\\sin t\\,dt', options: { color: '#c74440' } }],
      },
      {
        label: '累積関数 F(x) = ∫₁ˣ 1/t dt（x ≤ 0 は穴。F = ln x）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-3, 6, -3, 3] },
        integralView: { accumAt: 3 },
        items: [{ latex: 'y=\\int_1^x\\frac{1}{t}\\,dt', options: { color: '#2d70b3' } }],
      },
      {
        label: '累積関数 F(x) = ∫₀ˣ cos(t²) dt（フレネル積分。式で書けない累積関数）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -1.5, 1.5] },
        integralView: { accumAt: 3 },
        items: [{ latex: 'y=\\int_0^x\\cos\\left(t^2\\right)dt', options: { color: '#6042a6' } }],
      },
      {
        label: '1 行に複数の積分から選ぶ — ∫₀¹ t dt + ∫₀² t dt の 2 つ目（値は 2。式全体は 2.5）',
        flat: true,
        view: { dims: 3, half: 3, xy: [-0.5, 2.5, -0.5, 2.5] },
        integralView: { target: 1 },
        items: [{ latex: '\\int_0^1t\\,dt+\\int_0^2t\\,dt', options: { color: '#388c46' } }],
      },
      {
        label: '薄切り — ∫₀¹∫₀ˣ xy dy dx（断面積 A(x) の小さなグラフ。進み具合 50 %）',
        flat: false,
        view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
        integral: 0.5,
        integralView: {},
        items: [{ latex: '\\int_0^1\\int_0^xxy\\,dy\\,dx', options: { color: '#6042a6' } }],
      },
      {
        label: '平らに広げる — 球の上の z² dS（色は f · J。値は 4π/3）',
        flat: false,
        view: { dims: 3, half: 3.5 },
        integralView: { valueKind: 'both', flatten: 1 },
        items: [
          {
            latex: '\\iint_{\\left\\{\\left(\\sin u\\cos v,\\sin u\\sin v,\\cos u\\right)\\mid0\\le u\\le\\pi,0\\le v\\le2\\pi\\right\\}}z^2\\,dS',
            options: { color: '#fa7e19' },
          },
        ],
      },
      // 文書 23 の ST14
      {
        label: '∫₀^π sin x dx = 2 — 正弦の山 1 つ分の面積（塗った所）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-0.5, 3.6, -0.5, 1.5] },
        integral: 1,
        items: [{ latex: String.raw`\int_{0}^{\pi} \sin(x)\,dx`, options: { color: '#2d70b3' } }],
      },
      {
        label: '円板の上の ∬(2 − x² − y²) dx dy = 3π/2 — 単位円板に立てた、上が丸い屋根の柱の体積',
        view: { dims: 3, half: 2.2 },
        integral: 1,
        items: [{ latex: String.raw`\iint_{x^2+y^2 \le 1} (2 - x^2 - y^2)\,dx\,dy`, options: { color: '#fa7e19' } }],
      },
    ],
  },
  {
    // 文書 11 の BD8（#166）。境界の上の積分（左辺）と中の積分（右辺）を同じ値で並べる。範囲は範囲の欄（regions）に入れ、
    // 向きを逆にした例は reversed に入れる。範囲の名前は同じ名前が全部の式で同じ範囲になるので、例ごとに別の文字にする。
    // 縁・境界の積分（左辺）の図は、名前のベクトル場 \vec{F} を式の中に入れると描けない（等式で書いた曲線・曲面の図の前からの限り。docs/debug-log.md）ので、
    // グリーン・ガウスの左辺は成分を書く（ストークスの縁の図は名前でよい）
    field: '解析',
    title: '積分定理',
    samples: [
      {
        label: 'グリーンの定理 ∮_{∂D} F · dr = ∬_D ∇×F dA（単位円板。両辺 2π）',
        flat: true,
        view: { dims: 3, half: 3 },
        integral: 1,
        regions: { D: DISK_2D },
        items: [
          { latex: '\\vec{F}\\left(x,y\\right)=\\left(-y,x\\right)', options: { color: '#6042a6', opacity: 0.8 } },
          { latex: '\\oint_{\\partial D}\\left(-y,x\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{D}\\nabla\\times\\vec{F}\\,dA', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'グリーンの定理（円環 1 ≤ r ≤ 2。外が反時計回り +8π・内が時計回り −2π、両辺 6π）',
        flat: true,
        view: { dims: 3, half: 3 },
        integral: 1,
        regions: { A: '\\left\\{\\left(x,y\\right)\\mid1\\le x^2+y^2\\le4\\right\\}' },
        items: [
          { latex: '\\vec{E}\\left(x,y\\right)=\\left(-y,x\\right)', options: { color: '#6042a6', opacity: 0.8 } },
          { latex: '\\oint_{\\partial A}\\left(-y,x\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{A}\\nabla\\times\\vec{E}\\,dA', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ストークスの定理 ∮_{∂S} F · dr = ∬_S (∇×F) · dS（円板 z = 0、法線 +z。両辺 2π）',
        flat: false,
        view: { dims: 3, half: 2 },
        integral: 1,
        regions: { S: DISK_3D },
        items: [
          { latex: '\\vec{H}\\left(x,y,z\\right)=\\left(-y,x,0\\right)', options: { color: '#6042a6', opacity: 0.8, visible: false } },
          { latex: '\\oint_{\\partial S}\\vec{H}\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{S}\\left(\\nabla\\times\\vec{H}\\right)\\cdot d\\mathbf{S}', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ストークスの定理（向きを逆に。法線 −z で縁は時計回り、両辺 −2π）',
        flat: false,
        view: { dims: 3, half: 2 },
        integral: 1,
        regions: { T: DISK_3D },
        reversed: ['T'],
        // 向きを逆にした面積分（右辺）の図はまだ描けないので、図は縁の積分（左辺）だけ。値は両辺とも計算する
        integralRows: [1],
        items: [
          { latex: '\\vec{K}\\left(x,y,z\\right)=\\left(-y,x,0\\right)', options: { color: '#6042a6', opacity: 0.8, visible: false } },
          { latex: '\\oint_{\\partial T}\\vec{K}\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{T}\\left(\\nabla\\times\\vec{K}\\right)\\cdot d\\mathbf{S}', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ストークスの定理（半球 x²+y²+z²=1, z ≥ 0。円板と同じ縁なので同じ値 2π）',
        flat: false,
        view: { dims: 3, half: 2 },
        integral: 1,
        regions: { H: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2=1,z\\ge0\\right\\}' },
        items: [
          { latex: '\\vec{L}\\left(x,y,z\\right)=\\left(-y,x,0\\right)', options: { color: '#6042a6', opacity: 0.8, visible: false } },
          { latex: '\\oint_{\\partial H}\\vec{L}\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{H}\\left(\\nabla\\times\\vec{L}\\right)\\cdot d\\mathbf{S}', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ガウスの発散定理 ∯_{∂V} G · dS = ∭_V ∇·G dV（殻 1 ≤ r ≤ 2。外 +32π・内 −4π、両辺 28π）',
        flat: false,
        view: { dims: 3, half: 2.5 },
        integral: 1,
        // 外の球面（外向き・赤）が内の球面（内向き・青）を隠すので、x = 0 で切って両方を見せる
        cut: { axis: 0, pos: 0 },
        regions: { V: '\\left\\{\\left(x,y,z\\right)\\mid1\\le x^2+y^2+z^2\\le4\\right\\}' },
        items: [
          { latex: '\\vec{W}\\left(x,y,z\\right)=\\left(x,y,z\\right)', options: { color: '#6042a6', opacity: 0.8, visible: false } },
          { latex: '\\oiint_{\\partial V}\\left(x,y,z\\right)\\cdot d\\mathbf{S}', options: { color: '#388c46' } },
          { latex: '\\iiint_{V}\\nabla\\cdot\\vec{W}\\,dV', options: { color: '#c74440' } },
        ],
      },
    ],
  },
  GROUP_RIEMANN,
  GROUP_MEASURE,
  GROUP_CONVEX,
  {
    // 文書 11 の PT4。⚙ の項目（塗り分け setPaint・点を調べる setProbe・位相を調べる topology）を入れた状態で開く。
    // 集合の名前は、ほかの群と被りにくい文字にする（同じ名前は全部の式で同じものになる）。7 の説明（弧状連結）はエンジンが判定しないので、名前に固定の文で書く
    field: '幾何と位相',
    title: '点集合位相',
    samples: [
      {
        label: '開・閉・どちらでもない（開いた円板・閉じた円板・左半分の縁だけ含まない円板。塗り分け）',
        flat: true,
        view: { dims: 3, half: 4.5, xy: [-4.6, 4.6, -1.8, 1.8] },
        items: [
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\left(x+3\\right)^2+y^2<1\\right\\}', options: { color: '#c74440' } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid x^2+y^2\\le1\\right\\}', options: { color: '#2d70b3', setPaint: true } },
          {
            latex: '\\left\\{\\left(x,y\\right)\\mid\\left(x-3\\right)^2+y^2<1\\right\\}\\cup\\left\\{\\left(x,y\\right)\\mid\\left(x-3\\right)^2+y^2\\le1,x\\ge3\\right\\}',
            options: { color: '#388c46' },
          },
        ],
      },
      {
        label: '境界は「= 0 の線」とは限らない（y² ≥ 0 は境界なし・(r² − 1)² ≤ 0 は集合が境界そのもの・0 < r² ≤ 1 は境界が円と原点）',
        flat: true,
        view: { dims: 3, half: 3.5, xy: [-3.6, 3.6, -1.6, 1.6] },
        items: [
          { latex: '\\left\\{\\left(x,y\\right)\\mid y^2\\ge0\\right\\}', options: { color: '#6042a6', opacity: 0.25 } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\left(\\left(x+2\\right)^2+y^2-1\\right)^2\\le0\\right\\}', options: { color: '#c74440', setPaint: true } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid0<\\left(x-2\\right)^2+y^2\\le1\\right\\}', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'U と ∂U・閉包・内部（円環 1 < r² ≤ 4。表示を切り替えて見比べる）',
        flat: true,
        view: { dims: 3, half: 2.5 },
        items: [
          // ∂U・閉包・内部は隠して開く（全部の線が実線の ∂U を重ねると、U の内側の破線が見えなくなる）。表示を切り替えて見比べる
          { latex: 'U=\\left\\{\\left(x,y\\right)\\mid1<x^2+y^2\\le4\\right\\}', options: { color: '#2d70b3', opacity: 0.5, setPaint: true } },
          { latex: '\\partial U', options: { color: '#c74440', visible: false } },
          { latex: '\\overline{U}', options: { color: '#388c46', visible: false } },
          { latex: 'U^{\\circ}', options: { color: '#6042a6', visible: false } },
        ],
      },
      {
        label: '近傍 B(p, ε)（角 (0, 0) を除いた正方形。点 p = (a, b) と ε をスライダーで。p が角なら境界点で、集合に入らない）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 1.2, xy: [-0.7, 1.7, -0.7, 1.7] },
        items: [
          { latex: 'a=0', param: 'a', options: { slider: { min: -0.5, max: 1.5, complex: false, stack: false } } },
          { latex: 'b=0', param: 'b', options: { slider: { min: -0.5, max: 1.5, complex: false, stack: false } } },
          { latex: '\\varepsilon=0.3', param: 'varepsilon', options: { slider: { min: 0.05, max: 1.5, step: 0.05, complex: false, stack: false } } },
          {
            latex: '\\left\\{\\left(x,y\\right)\\mid0\\le x\\le1,0\\le y\\le1,x^2+y^2\\ne0\\right\\}',
            options: { color: '#2d70b3', setPaint: true, setProbe: { point: '\\left(a,b\\right)', eps: '\\varepsilon', metric: 2 } },
          },
        ],
      },
      {
        label: '距離で球の形が変わる |x|ᵖ + |y|ᵖ < 1（p を ▶。d₁ のひし形 ⊂ d₂ の円 ⊂ d∞ の正方形と、1/√2 倍の円・1/2 倍の正方形の入れ子 = 同じ開集合を作る）',
        flat: true,
        openFolder: true,
        play: 'p',
        view: { dims: 3, half: 1.4 },
        items: [
          { latex: 'p=1', param: 'p', options: { slider: { min: 1, max: 20, complex: false, stack: false } } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\left|x\\right|^p+\\left|y\\right|^p<1\\right\\}', options: { color: '#c74440', opacity: 0.35 } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\max\\left(\\left|x\\right|,\\left|y\\right|\\right)<1\\right\\}', options: { color: '#6042a6', opacity: 0.12 } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\left|x\\right|+\\left|y\\right|<1\\right\\}', options: { color: '#2d70b3', opacity: 0.12 } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid x^2+y^2<\\frac{1}{2}\\right\\}', options: { color: '#388c46', opacity: 0.2 } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\max\\left(\\left|x\\right|,\\left|y\\right|\\right)<\\frac{1}{2}\\right\\}', options: { color: '#6042a6', opacity: 0.2 } },
        ],
      },
      {
        label: '数列の集積点（{(1/n, 0)} と閉包、{((−1)ⁿ(1 + 1/n), 0)}。集積点は白丸、閉包で足した点は塗った丸）',
        flat: true,
        view: { dims: 3, half: 2.4, xy: [-2.4, 2.4, -1, 1] },
        items: [
          { latex: '\\left\\{\\left(\\frac{1}{n},0\\right)\\mid n\\in\\mathbb{N}\\right\\}', options: { color: '#2d70b3' } },
          { latex: '\\overline{\\left\\{\\left(\\frac{1}{n},0\\right)\\mid n\\in\\mathbb{N}\\right\\}}', options: { color: '#c74440' } },
          { latex: '\\left\\{\\left(\\left(-1\\right)^n\\left(1+\\frac{1}{n}\\right),0\\right)\\mid n\\in\\mathbb{N}\\right\\}', options: { color: '#388c46' } },
        ],
      },
      {
        label: '位相幾何学者の正弦曲線 S と閉包（S は連結で、弧状連結でもある。閉包も連結だが、弧状連結でない: 線分の点から曲線の点へ、途切れずに行く道が無い）',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-0.25, 1.1, -1.3, 1.3] },
        items: [
          { latex: '\\left\\{\\left(x,\\sin\\frac{1}{x}\\right)\\mid0<x\\le1\\right\\}', options: { color: '#2d70b3' } },
          { latex: '\\overline{\\left\\{\\left(x,\\sin\\frac{1}{x}\\right)\\mid0<x\\le1\\right\\}}', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'カントール集合（深さ n: 区間 2ⁿ 個・長さ (2/3)ⁿ。深さを増やすと内部が無くなるが、点は残る: 閉集合で、内部が空で、孤立点が無い）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 0.6, xy: [-0.1, 1.1, -0.6, 0.6] },
        items: [
          { latex: 'n=3', param: 'n', options: { slider: { min: 0, max: 6, step: 1, stepExpr: '1', complex: false, stack: false } } },
          {
            latex: '\\left\\{\\left(x,y\\right)\\mid0\\le x\\le1\\right\\}\\cap\\bigcap_{k=0}^{n-1}\\left\\{\\left(x,y\\right)\\mid\\left|\\operatorname{mod}\\left(3^{k+1}x,3\\right)-\\frac{3}{2}\\right|\\ge\\frac{1}{2}\\right\\}',
            options: { color: '#2d70b3' },
          },
        ],
      },
      {
        label: '集合の境界と曲面の縁（球面は縁 0 本・半球は縁 1 本 = 円。⚙「位相を調べる」で数える。ℝ³ の集合としての境界は、どちらも曲面そのもの）',
        view: { dims: 3, half: 2.4 },
        // 縁の数は ⚙「位相を調べる」（文書 1 の U0）で出す。不等式で切り取った陰関数の曲面は調べられないので、半球は媒介変数で書く
        items: [
          { latex: '\\left(x+1.2\\right)^2+y^2+z^2=1', options: { color: '#2d70b3', opacity: 0.6, topology: true } },
          {
            latex: '\\left(1.2+\\sin u\\cos v,\\sin u\\sin v,\\cos u\\right)',
            options: { color: '#c74440', opacity: 0.85, topology: true, ranges: { u: ['0', '\\frac{\\pi}{2}'], v: TWO_PI } },
          },
        ],
      },
      // ---- 文書 23 の ST12 で足した例 ----
      {
        label: 'ハワイの耳飾り（原点で接する半径 1/n の円を n = 1〜10 まで。原点のどんな近くにも、まるごと入る円がある）',
        flat: true,
        view: { dims: 3, half: 1.2, xy: [-0.3, 2.3, -1.2, 1.2] },
        items: [
          {
            latex: String.raw`\bigcup_{n=1}^{10} \left\{ (x, y) \in \mathbb{R}^2 \;\middle|\; \left(x - \frac{1}{n}\right)^2 + y^2 = \frac{1}{n^2} \right\}`,
            options: { color: '#2d70b3' },
          },
        ],
      },
      {
        label: 'x² + y² = sin z の集合（f(x, y) = x² + y² と g(z) = sin z の値がそろう所 = ファイバー積。sin z ≥ 0 の区間ごとに玉が 1 つ）',
        view: { dims: 3, half: 5 },
        items: [{ latex: String.raw`\{ (x, y, z) \in \mathbb{R}^3 \mid x^2 + y^2 = \sin z \}`, options: { color: '#fa7e19' } }],
      },
      {
        label: 'なめらかな山 ψ（|x| < 1 で e^(−1/(1−x²))、外では 0。継ぎ目の ±1 でも何回でも微分できる）',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-1.6, 1.6, -0.3, 0.6] },
        items: [
          {
            latex: String.raw`\psi(x) = \begin{cases} e^{-\frac{1}{1 - x^2}} & (|x| < 1) \\ 0 & (|x| \ge 1) \end{cases}`,
            options: { color: '#c74440' },
          },
        ],
      },
      {
        label: 'sin(1/x) のグラフと 0 < x ≤ 1 の部分（x → 0 で振れがいくらでも速くなる。細い線は x < 0 の側も含むグラフで、x = 0 には値が無い）',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-0.6, 1.1, -1.3, 1.3] },
        items: [
          { latex: String.raw`y = \sin\left(\frac{1}{x}\right)`, options: { color: '#888888', lineWidth: 1 } },
          { latex: String.raw`\{(x, \sin(1/x)) \mid 0 < x \le 1\}`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'リプシッツ条件 |f(x) − f(y)| ≤ L|x − y| が成り立つ (x, y)（f(x) = sin 2x。L を ▶ で上げると、L = 2 で平面が埋まる）',
        flat: true,
        play: 'L',
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`f(x)=\sin(2x)`, options: { color: '#888888' } },
          { latex: 'L=0.5', param: 'L', options: { slider: { min: 0, max: 3, complex: false, stack: false } } },
          { latex: String.raw`|f(x) - f(y)| \le L |x - y|`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '円環を円へ縮める変形（s を ▶。1 ≤ r ≤ 2 の環の点が半径の向きにまっすぐ動き、s = 1 で単位円に重なる）',
        flat: true,
        play: 's',
        openFolder: true,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: 's=0', param: 's', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          {
            latex: String.raw`\left(\left(\left(1-s\right)+\frac{s}{u}\right)u\cos v,\left(\left(1-s\right)+\frac{s}{u}\right)u\sin v\right)\ \left(1\le u\le2,0\le v\le2\pi\right)`,
            options: { color: '#2d70b3', opacity: 0.6 },
          },
          { latex: String.raw`x^2+y^2=1`, options: { color: '#c74440' } },
        ],
      },
      // 文書 23 の ST16
      {
        label: '8 個の円の積 = 0（ハワイの耳飾りの有限の段）— 因子のどれかが 0 の所が和集合。中心 (1/k, 0)・半径 1/k の円はみな原点で y 軸に接し、どの 2 つも原点の 1 点だけで交わる',
        flat: true,
        view: { dims: 3, half: 1.2, xy: [-0.2, 2.2, -1.2, 1.2] },
        items: [{ latex: String.raw`\prod_{k=1}^{8}\left((x-1/k)^2+y^2-1/k^2\right)=0`, options: { color: '#2d70b3' } }],
      },
      ...FV16A_TOPOLOGY,
    ],
  },
  {
    field: '式と計算',
    title: 'ベクトル・行列',
    samples: [
      { label: '回転する場 (−y, x, 0)', items: [{ latex: '\\left(-y,x,0\\right)', options: { color: '#2d70b3' } }] },
      {
        label: '勾配の場 ∇(x² + y² − z) と等位面',
        items: [
          { latex: '\\nabla\\left(x^2+y^2-z\\right)', options: { color: '#c74440' } },
          { latex: 'x^2+y^2-z=0', options: { color: '#2d70b3', opacity: 0.4 } },
        ],
      },
      {
        label: '行列のせん断で円を変形（a を再生）',
        play: 'a',
        items: [
          { latex: 'a=1', param: 'a', options: { slider: { min: -2, max: 2, complex: false, stack: false } } },
          { latex: 'A=\\begin{pmatrix}1 & a\\\\ 0 & 1\\end{pmatrix}', options: { color: '#c74440' } },
          { latex: 'A\\left(\\cos t,\\sin t\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '回転する場と流線',
        items: [{ latex: '\\left(-y,x,0.3\\right)', options: { color: '#2d70b3', field: { stream: 3 } } }],
      },
      { label: '零空間 ker (1 1 1)（平面）', items: [{ latex: '\\ker\\begin{pmatrix}1 & 1 & 1\\end{pmatrix}', options: { color: '#6042a6' } }] },
      // 張る空間（文書 23 の ST4・D11）: v = u + a(0, 1, a) なので span{u, v} = span{u, (0, 1, a)}（法線 (a, −a, 1)）は a で傾き、
      // a = 0 で v が u に重なって直線に潰れる。法線が既定の視点の向きとなす内積は 2.6a + 0.9 > 0 で、面を真横から見ない
      {
        label: '張る空間 span{u, v} — a で平面が傾き、a = 0（つまみの左端）で v が u に重なって直線に潰れる',
        play: 'a',
        openFolder: true,
        view: { dims: 3, half: 2 },
        items: [
          { latex: 'a=1', param: 'a', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          { latex: '\\vec{u}=\\left(1,1,0\\right)', options: { color: '#c74440' } },
          { latex: '\\vec{v}=\\left(1,1+a,a^2\\right)', options: { color: '#388c46' } },
          { latex: '\\operatorname{span}\\left\\{\\vec{u},\\vec{v}\\right\\}', options: { color: '#2d70b3', opacity: 0.5 } },
        ],
      },
      ...FV16C_MATRIX,
    ],
  },
  {
    // 線形写像の図（文書 14 の LX8）。行列 A の定義の行は薄い灰色（列ベクトルの矢印は基底の行き先と重なる）、x ↦ A x の行が格子・単位正方形・単位円・基底を写す。
    // 動く絵は移行 s の ▶（playLinear）で始める。隠した部品（固有ベクトル・特異値の軸・F の字）は linear.show のビット（1 << 役。linearKeys.ts の ROLE）で入れる
    field: '式と計算',
    title: '線形写像',
    samples: [
      {
        label: 'せん断 (1 a; 0 1) — 面積が変わらない（det = 1。a を再生）',
        flat: true,
        openFolder: true,
        play: 'a',
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'a=1', param: 'a', options: { slider: { min: -2, max: 2, complex: false, stack: false } } },
          LIN_DEF('A=\\begin{pmatrix}1 & a\\\\ 0 & 1\\end{pmatrix}'),
          LIN_ROW('A', '#2d70b3'),
        ],
      },
      {
        label: '回転 — 自動（回転として。縮まずに回る）と まっすぐ（途中で縮む）を並べる',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'b=2.6', param: 'b', options: { slider: { min: 0, max: 3.14, complex: false, stack: false } } },
          LIN_DEF('A=\\begin{pmatrix}\\cos b & -\\sin b\\\\ \\sin b & \\cos b\\end{pmatrix}'),
          LIN_ROW('A', '#2d70b3'),
          LIN_ROW('A', '#c74440', { path: 'straight' }),
        ],
      },
      {
        label: '−I — 自動は 180° 回る。まっすぐは s = 0.5 で 1 点に潰れる',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [
          LIN_DEF('A=\\begin{pmatrix}-1 & 0\\\\ 0 & -1\\end{pmatrix}'),
          LIN_ROW('A', '#2d70b3'),
          LIN_ROW('A', '#c74440', { path: 'straight' }),
        ],
      },
      {
        label: '鏡映 (0 1; 1 0) — 裏返る（s = 0.5 で潰れる。F の字を出す）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}0 & 1\\\\ 1 & 0\\end{pmatrix}'), LIN_ROW('A', '#2d70b3', { show: 1 << 7 })],
      },
      {
        label: '固有ベクトル (2 1; 1 2) — 向きの変わらない直線（紫）の上を動く',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}2 & 1\\\\ 1 & 2\\end{pmatrix}'), LIN_ROW('A', '#2d70b3', { show: 1 << 8, path: 'straight' })],
      },
      {
        label: '特異値 (1 1; 0 1) — 単位円が楕円になる（楕円の軸を出す）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 1\\\\ 0 & 1\\end{pmatrix}'), LIN_ROW('A', '#2d70b3', { show: 1 << 9 })],
      },
      {
        label: '階数 1 (1 2; 2 4) — 平面が直線に潰れる（核と像）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 2\\\\ 2 & 4\\end{pmatrix}'), LIN_ROW('A', '#2d70b3')],
      },
      {
        label: '自分の図形を写す — y = sin x と円板を (1 1; −1 1) で（座標系に線形写像を選ぶ）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 5 },
        items: [
          LIN_DEF('A=\\begin{pmatrix}1 & 1\\\\ -1 & 1\\end{pmatrix}'),
          LIN_ROW('A', '#2d70b3', undefined, 0.35),
          { latex: 'y=\\sin x', options: { color: '#c74440', lineWidth: 4 }, mapRow: 1 },
          { latex: 'x^2+y^2<1', options: { color: '#388c46', opacity: 0.5 }, mapRow: 1 },
        ],
      },
      {
        label: 'AB と BA — 順番が違うと別の写像（A はせん断、B は 90° の回転）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [
          LIN_DEF('A=\\begin{pmatrix}1 & 1\\\\ 0 & 1\\end{pmatrix}'),
          LIN_DEF('B=\\begin{pmatrix}0 & -1\\\\ 1 & 0\\end{pmatrix}'),
          LIN_ROW('AB', '#2d70b3'),
          LIN_ROW('BA', '#c74440'),
        ],
      },
      {
        label: 'A⁻¹A — 行って戻る（2 段目の終わりで元の形）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}2 & 1\\\\ 1 & 1\\end{pmatrix}'), LIN_ROW('A^{-1}A', '#2d70b3')],
      },
      {
        label: 'べき (1 1; 1 0)⁵ と軌道 — 固有ベクトルの向きへ寄っていく',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 14 },
        items: [
          LIN_DEF('A=\\begin{pmatrix}1 & 1\\\\ 1 & 0\\end{pmatrix}'),
          LIN_ROW('A^{5}', '#2d70b3'),
          { latex: '\\operatorname{orbit}\\left(A,\\left(1,2\\right),4\\right)', options: { color: '#c74440', lineWidth: 3 } },
        ],
      },
      {
        label: '3×3 — 立方体と球が楕円体になる（球 x² + y² + z² = 1 も写す）',
        flat: false,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [
          LIN_DEF('A=\\begin{pmatrix}2 & 1 & 0\\\\ 1 & 2 & 0\\\\ 0 & 0 & 1\\end{pmatrix}'),
          LIN_ROW('A', '#2d70b3', { show: 1 << 8 }, 0.35),
          { latex: 'x^2+y^2+z^2=1', options: { color: '#c74440', opacity: 0.6 }, mapRow: 1 },
        ],
      },
      {
        label: '2×3 — 空間を床の平面へ写す（影を落とすように潰れる）',
        flat: false,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 3 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 0 & 1\\\\ 0 & 1 & 1\\end{pmatrix}'), LIN_ROW('A', '#2d70b3')],
      },
      {
        label: '3×2 — 平面を空間の中へ写す',
        flat: false,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 3 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 0\\\\ 0 & 1\\\\ 1 & 1\\end{pmatrix}'), LIN_ROW('A', '#2d70b3')],
      },
      {
        // 2 次形式（文書 14 の LX10）: 写す行ではなく陰関数の曲線。式の下に種類（楕円・双曲線）と半軸、図に主軸（紫）と半軸の端の点。
        // b を再生すると、|b| < √2 の楕円から平行な 2 直線を通って双曲線に変わり、主軸が回る
        label: '2 次形式 xᵀA x = 1 — b を動かすと楕円が双曲線に変わり、主軸（紫）が回る',
        flat: true,
        openFolder: true,
        play: 'b',
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'b=0.5', param: 'b', options: { slider: { min: -2, max: 2, complex: false, stack: false } } },
          LIN_DEF('A=\\begin{pmatrix}2 & b\\\\ b & 1\\end{pmatrix}'),
          { latex: '\\vec{x}^{T}A\\vec{x}=1', options: { color: '#2d70b3', lineWidth: 4 } },
        ],
      },
    ],
  },
  {
    field: '解析',
    title: '極限',
    samples: [
      { label: 'ε–δ　2x の極限', flat: true, items: [{ latex: '\\lim_{x\\to1}2x' }] },
      { label: 'ε–N　1/n の極限', flat: true, items: [{ latex: 'a_n=\\frac{1}{n}' }, { latex: '\\lim_{n\\to\\infty}a_n' }] },
      { label: 'ε–N　交互に振動する数列', flat: true, items: [{ latex: '\\lim_{n\\to\\infty}(-1)^n' }] },
      { label: '積分の上端を無限遠に動かす', flat: true, items: [{ latex: '\\lim_{x\\to\\infty}\\int_0^x e^{-t}\\,dt' }] },
      { label: 'ずらした導関数の極限', flat: true, items: [
        { latex: 'a=2', param: 'a' }, { latex: 'f(x)=x^3' }, { latex: '\\lim_{x\\to0}f\\prime(x+a)' },
      ] },
      // ---- 文書 23 の ST11: 一様でない収束・テイラー展開の限界・多変数の極限・半分の合成 ----
      {
        label: 'xⁿ の各点収束 — n を上げると [0, 1) では 0 へ、x = 1 では 1 のまま（極限は段になり、収束は一様でない）',
        flat: true,
        openFolder: true,
        play: 'n',
        view: { dims: 3, half: 1.5, xy: [-0.25, 1.4, -0.25, 1.25] },
        items: [
          { latex: String.raw`n=1`, param: 'n', options: { slider: { min: 1, max: 40, step: 1, complex: false, stack: false } } },
          { latex: String.raw`y=x^n`, options: { color: '#2d70b3' } },
          { latex: String.raw`y=0`, options: { color: '#888888' } },
          { latex: String.raw`(1,1)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'テイラー展開が元に戻らない関数 e^{−1/x²} — 原点ではどの階の導関数も 0 なので、展開は 0 のまま（eˣ と 3 次の展開は近くで合う）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-3, 3, -0.5, 3] },
        items: [
          { latex: String.raw`y=e^x`, options: { color: '#888888' } },
          { latex: String.raw`y=1+x+\frac{x^2}{2}+\frac{x^3}{6}`, options: { color: '#388c46' } },
          { latex: String.raw`y=e^{-1/x^2}`, options: { color: '#c74440' } },
          { latex: String.raw`(0,0)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '場合分けで定義した e^{−1/x²}（0 では 0）と、原点での 4 次のテイラー多項式 T₄(x) = 0',
        flat: true,
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: String.raw`f\left(x\right)=\begin{cases}e^{-\frac{1}{x^2}}&x\ne0\\0&x=0\end{cases}`, options: { color: '#888888', visible: false } },
          { latex: String.raw`y=f\left(x\right)`, options: { color: '#c74440' } },
          { latex: String.raw`y=\operatorname{Taylor}\left(f,x,0,4\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '2 変数の極限 xy²/(x² + y⁴)（(0, 0) へ直線で近づけば 0、放物線 x = y² に沿えば 1/2。極限は無い）',
        flat: true,
        view: { dims: 3, half: 1 },
        items: [{ latex: String.raw`\lim_{(x, y) \to (0, 0)} \frac{x y^2}{x^2 + y^4}`, options: { color: '#c74440' } }],
      },
      {
        label: '面 x²y/(x⁴ + y²) と原点での極限 — 直線で近づけば 0、放物線 y = x² の上では 1/2 の尾根（極限は無い）',
        view: { dims: 3, half: 1 },
        items: [
          { latex: String.raw`z=\frac{x^2y}{x^4+y^2}`, options: { color: '#2d70b3', heightColor: 'viridis' } },
          { latex: String.raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y}{x^4+y^2}`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '2 次の判定が効かない停留点 — x⁴ + y⁴（極小）・x⁴ − y⁴（鞍点）・−(x⁴ + y⁴)（極大）は原点のヘッセ行列がどれも 0',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: String.raw`z=x^4+y^4`, options: { color: '#2d70b3', opacity: 0.7 } },
          { latex: String.raw`z=x^4-y^4`, options: { color: '#388c46', opacity: 0.7 } },
          { latex: String.raw`z=-\left(x^4+y^4\right)`, options: { color: '#c74440', opacity: 0.7 } },
          { latex: String.raw`\operatorname{crit}\left(x^4-y^4\right)` },
        ],
      },
      {
        label: '「半分だけ合成」— f(x) = 2x + 1 の t 回の合成 2ᵗ(x + 1) − 1（t = 1 で f、t = 2 で f∘f に重なる。間の t もつなぐ）',
        flat: true,
        openFolder: true,
        play: 't',
        view: { dims: 3, half: 4 },
        items: [
          { latex: String.raw`t=0.5`, param: 't', options: { slider: { min: 0, max: 2, step: 0.05, complex: false, stack: false } } },
          { latex: String.raw`f\left(x\right)=2x+1`, options: { color: '#388c46' } },
          { latex: String.raw`y=2^t\left(x+1\right)-1`, options: { color: '#c74440' } },
          { latex: String.raw`y=f\left(f\left(x\right)\right)`, options: { color: '#888888' } },
        ],
      },
      ...FV16A_LIMIT,
      ...RG3_LIMIT,
      // 微分の種類（文書 41 の CG2）
      ...DERIVATIVE_SAMPLES,
    ],
  },
  GROUP_PROBABILITY,
  GROUP_NUMERICS,
  {
    field: '解析',
    title: '数列',
    samples: [
      {
        label: '複素数列の軌道（初期値を複素平面で動かす）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'Z_0=2+i', param: 'Z0', options: { slider: { min: -3, max: 3, complex: true, stack: false } } },
          { latex: 'P=28', param: 'P', options: { slider: { min: 0, max: 64, step: 1, stepExpr: '1', complex: false, stack: false } } },
          { latex: 'Z_{n+1}=(0.86+0.36i)Z_n', options: { visible: false } },
          { latex: '\\operatorname{orbit}\\left(Z_0,P\\right)', options: { color: '#2d70b3', lineWidth: 3 } },
        ],
      },
      {
        label: '数直線上のステップ移動（倍率 k、歩幅 b、反復数 M）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 5, xy: [-5, 5, -2, 2] },
        items: [
          { latex: 'm_0=2', param: 'm0' },
          { latex: 'k=-0.7', param: 'k', options: { slider: { min: -1, max: 1, step: 0.1, complex: false, stack: false } } },
          { latex: 'b=0', param: 'b', options: { slider: { min: -1, max: 1, step: 0.1, complex: false, stack: false } } },
          { latex: 'M=5', param: 'M', options: { slider: { min: 0, max: 24, step: 1, stepExpr: '1', complex: false, stack: false } } },
          { latex: 'm_{n+1}=km_n+b', options: { visible: false } },
          { latex: '\\operatorname{orbit}\\left(m_0,M\\right)', options: { color: '#2d70b3', lineWidth: 4 } },
        ],
      },
      {
        label: '連立漸化式の軌道（初期値と反復回数を動かす）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'p_0=3', param: 'p0', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: 'q_0=0', param: 'q0', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: 'N=24', param: 'N', options: { slider: { min: 0, max: 64, step: 1, stepExpr: '1', complex: false, stack: false } } },
          { latex: 'p_{n+1}=0.88p_n-0.42q_n', options: { visible: false } },
          { latex: 'q_{n+1}=0.42p_n+0.88q_n', options: { visible: false } },
          { latex: '\\operatorname{orbit}\\left(p_0,q_0,N\\right)', options: { color: '#2d70b3', lineWidth: 4 } },
        ],
      },
      {
        label: '階段図で固定点を調べる（q を −1 にすると？）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'j_1=2', param: 'j1' },
          { latex: 'q=-0.5', param: 'q', options: { slider: { min: -1.2, max: 1.2, step: 0.05, complex: false, stack: false } } },
          { latex: 'h(x)=1+q(x-1)', options: { color: '#2d70b3' } },
          { latex: 'y=x', options: { color: '#888888' } },
          { latex: 'J=12', param: 'J', options: { slider: { min: 1, max: 32, step: 1, stepExpr: '1', complex: false, stack: false } } },
          { latex: '\\operatorname{cobweb}\\left(h,j_1,J\\right)', options: { color: '#c74440', lineWidth: 4 } },
        ],
      },
      {
        label: '3項間漸化式（隣接 2 項の軌道）',
        flat: true,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: 'D_0=2', param: 'D0' },
          { latex: 'D_1=1', param: 'D1' },
          { latex: 'D_{n+2}=0.7D_{n+1}-0.81D_n', options: { visible: false } },
          { latex: '\\operatorname{orbit}\\left(D_1,D_0,32\\right)', options: { color: '#388c46', lineWidth: 3 } },
        ],
      },
      {
        label: '行列を反復する軌道（固有ベクトルと比較）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'Y=\\begin{pmatrix}1.04&0.18\\\\0.18&0.84\\end{pmatrix}', options: { color: '#888888', opacity: 0.3 } },
          { latex: '\\operatorname{eig}\\left(Y\\right)', options: { color: '#888888', opacity: 0.5 } },
          { latex: '\\operatorname{orbit}\\left(Y,\\left(1,-1\\right),20\\right)', options: { color: '#2d70b3', lineWidth: 3 } },
          { latex: '\\operatorname{orbit}\\left(Y,\\left(0.6,0.6\\right),10\\right)', options: { color: '#c74440', lineWidth: 3 } },
        ],
      },
      {
        label: '4項間漸化式（隣接 3 項の軌道と固有値）',
        flat: false,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: 'H_0=2', param: 'H0' },
          { latex: 'H_1=1', param: 'H1' },
          { latex: 'H_2=-0.5', param: 'H2' },
          { latex: 'H_{n+3}=0.5H_{n+2}-0.64H_{n+1}+0.32H_n', options: { visible: false } },
          { latex: '\\operatorname{eig}\\left(\\begin{pmatrix}0.5&-0.64&0.32\\\\1&0&0\\\\0&1&0\\end{pmatrix}\\right)', options: { color: '#888888', opacity: 0.55 } },
          { latex: '\\operatorname{orbit}\\left(H_2,H_1,H_0,27\\right)', options: { color: '#6042a6', lineWidth: 3 } },
        ],
      },
      {
        label: '3元連立漸化式（安定な平面と不安定な軸）',
        flat: false,
        view: { dims: 3, half: 2.7 },
        items: [
          { latex: 'S_0=1', param: 'S0' },
          { latex: 'T_0=1', param: 'T0' },
          { latex: 'U_0=0.06', param: 'U0' },
          { latex: 'S_{n+1}=0.88S_n-0.4T_n', options: { visible: false } },
          { latex: 'T_{n+1}=0.4S_n+0.88T_n', options: { visible: false } },
          { latex: 'U_{n+1}=1.16U_n', options: { visible: false } },
          { latex: 'z=0', options: { color: '#388c46', opacity: 0.15 } },
          { latex: '\\left(0,0,t\\right)', options: { color: '#c74440', opacity: 0.45, ranges: { t: ['-2.7', '2.7'] } } },
          { latex: '\\operatorname{orbit}\\left(S_0,T_0,24\\right)', options: { color: '#388c46', lineWidth: 3 } },
          { latex: '\\operatorname{orbit}\\left(S_0,T_0,U_0,24\\right)', options: { color: '#c74440', lineWidth: 3 } },
        ],
      },
      {
        label: '線形漸化式のリカレンスネットワーク（倍率と近接距離を動かす）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 12, xy: [-1, 21, -3, 6] },
        items: [
          { latex: 'L_0=2', param: 'L0' },
          { latex: 'K=-0.86', param: 'K', options: { slider: { min: -1, max: 1, step: 0.02, complex: false, stack: false } } },
          { latex: '\\varepsilon=0.22', param: 'varepsilon', options: { slider: { min: 0, max: 1, step: 0.01, complex: false, stack: false } } },
          { latex: 'L_{n+1}=KL_n+0.1', options: { visible: false } },
          { latex: '\\operatorname{recurrence}\\left(L_0,20,\\varepsilon\\right)', options: { color: '#6042a6', lineWidth: 1.5 } },
        ],
      },
      {
        label: 'ロジスティック写像の分岐図（周期倍化・周期窓・カオス）',
        flat: true,
        view: { dims: 3, half: 1, xy: [2.44, 4.06, -0.03, 1.03] },
        items: [
          { latex: 'F(x,r)=rx(1-x)', options: { visible: false } },
          { latex: '\\operatorname{bifurcation}\\left(F,0.2,2.5,4\\right)', options: { color: '#2d70b3', lineWidth: 1 } },
        ],
      },
      {
        label: 'ロジスティック写像のリカレンスネットワーク（R を動かす）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 14, xy: [83, 110, -1, 5] },
        items: [
          { latex: 'Q_0=0.2', param: 'Q0' },
          { latex: 'R=3.5', param: 'R', options: { slider: { min: 2.8, max: 4, step: 0.005, complex: false, stack: false } } },
          { latex: 'Q_{n+1}=RQ_n(1-Q_n)', options: { visible: false } },
          { latex: '\\operatorname{recurrence}\\left(Q_{84},24,0.03\\right)', options: { color: '#2d70b3', lineWidth: 1.5 } },
        ],
      },
      {
        label: 'グモースキー・ミラ写像（軌道の点群）',
        flat: true,
        view: { dims: 3, half: 31 },
        items: [
          { latex: 'V_0=0.1', param: 'V0' },
          { latex: 'W_0=0.1', param: 'W0' },
          { latex: 'G(x)=-0.8x+\\frac{3.6x^2}{1+x^2}', options: { visible: false } },
          { latex: 'V_{n+1}=0.999W_n+G(V_n)', options: { visible: false } },
          { latex: 'W_{n+1}=G(V_{n+1})-V_n', options: { visible: false } },
          { latex: '\\operatorname{orbitpoints}\\left(V_0,W_0,8000\\right)', options: { color: '#6042a6', lineWidth: 1 } },
        ],
      },
      {
        label: 'ホパロン・アトラクタ（軌道の点群）',
        flat: true,
        view: { dims: 3, half: 1.35 },
        items: [
          { latex: 'B_0=0', param: 'B0' },
          { latex: 'C_0=0', param: 'C0' },
          { latex: 'B_{n+1}=C_n-\\operatorname{sign}\\left(B_n\\right)\\sqrt{\\left|B_n\\right|}', options: { visible: false } },
          { latex: 'C_{n+1}=0.4-B_n', options: { visible: false } },
          { latex: '\\operatorname{orbitpoints}\\left(B_0,C_0,8000\\right)', options: { color: '#c74440', lineWidth: 1 } },
        ],
      },
      {
        label: 'コラッツ数列（初項を変えて 1 に着くまでを比べる）',
        flat: true,
        view: { dims: 3, half: 24 },
        items: [
          { latex: 'c_1=6', param: 'c1', options: { slider: { min: 1, max: 20, stepExpr: '1', step: 1, complex: false, stack: false } } },
          { latex: 'c_{n+1}=\\begin{cases}c_n/2&\\operatorname{mod}\\left(c_n,2\\right)=0\\\\3c_n+1&\\text{otherwise}\\end{cases}', options: { color: '#c74440', lineWidth: 6 } },
        ],
      },
      {
        label: '偶数項と奇数項を別々に定義する（a₁ を動かす）',
        flat: true,
        view: { dims: 3, half: 12 },
        items: [
          { latex: 'a_0=0', param: 'a0' },
          { latex: 'a_1=1', param: 'a1' },
          { latex: 'a_{2n}=a_n+a_1', options: { color: '#2d70b3', lineWidth: 6 } },
          { latex: 'a_{2n+1}=a_n^2+a_1', options: { color: '#c74440', lineWidth: 6 } },
        ],
      },
      {
        label: 'a₁ を変えると、どちら側から 2 に近づく？',
        flat: true,
        view: { dims: 3, half: 12, xy: [-1, 14, -11, 11] },
        items: [
          { latex: 'a_1=8', param: 'a1', options: { slider: { min: -10, max: 10, complex: false, stack: false } } },
          { latex: 'a_{n+1}=\\frac{a_n}{2}+1', options: { color: '#c74440', lineWidth: 6 } },
          { latex: 'y=2', options: { color: '#888888', lineWidth: 1.5 } },
        ],
      },
      {
        label: '1/n と 1/n² の部分和はどう違う？',
        flat: true,
        view: { dims: 3, half: 30 },
        items: [
          { latex: 's_n=\\sum_{k=1}^n\\frac{1}{k}', options: { color: '#2d70b3', lineWidth: 5 } },
          { latex: 'p_n=\\sum_{k=1}^n\\frac{1}{k^2}', options: { color: '#c74440', lineWidth: 5 } },
        ],
      },
      {
        label: 'マンデルブロ集合の縁 |z₂₀| = 2（2D）',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [
          { latex: 'z_0=0', param: 'z0' },
          { latex: 'z_{n+1}=z_n^2+x+iy', options: { color: '#888888' } },
          { latex: '\\left|z_{20}\\right|=2', options: { color: '#2d70b3' } },
        ],
      },
    ],
  },
  {
    field: '微分方程式と力学系',
    title: '常微分方程式',
    samples: [
      {
        label: 'ローレンツ・アトラクター — b を小さくすると、2 枚の羽の間を飛び回っていた道が、片方の羽の真ん中に吸い込まれて止まる（境目は b ≈ 24.7）',
        openFolder: true,
        play: 'b',
        view: { dims: 3, half: 50, xy: [-28, 28, -28, 28] },
        items: [
          knob('b', 28, 12, 32, 0.1),
          {
            latex: "x'=10\\left(y-x\\right),\\ y'=x\\left(b-z\\right)-y,\\ z'=xy-\\frac{8z}{3}",
            options: { color: '#c74440', ranges: { t: ['0', '40'] } },
          },
        ],
      },
      {
        label: '減衰振動 x″ = −x − x′/5（初期値を 3 通り）',
        items: [
          {
            latex: "x''=-x-\\frac{x'}{5},\\ y'=1",
            options: { color: '#2d70b3', ranges: { t: ['0', '20'] }, ode: { init: ['\\left[1,2,3\\right]', '0', '-10'] } },
          },
        ],
      },
      {
        label: "傾きの場 y′ = x − y と解曲線",
        items: [{ latex: "y'=x-y", options: { color: '#388c46', ode: { init: ['\\left[-4,-2,0,2,4\\right]'] } } }],
      },
      // 初期条件・境界条件を式に書く（#168）
      {
        label: 'ロジスティック y′ = y(1 − y) − h、y(0) = 0.2, 0.5, 0.8（初期条件を式に書く）— 毎年とる量 h を ▶ で増やすと、落ち着く高さ（灰色の上の線）が下がり、少ないところから始めた解から順に滅びる。h が 1/4 を超えると、どの解も落ちていく',
        flat: true,
        openFolder: true,
        play: 'h',
        view: { dims: 3, half: 4, xy: [-1, 9, -1.5, 2] },
        items: [
          knob('h', 0, 0, 0.35, 0.005),
          { latex: "y'=y\\left(1-y\\right)-h,\\ y\\left(0\\right)=\\left\\{0.2,0.5,0.8\\right\\}", options: { color: '#388c46' } },
          { latex: 'y\\left(1-y\\right)=h', options: { color: GRAY } },
        ],
      },
      {
        label: '境界値問題: 解が 1 つ（y″ + y = 0、y(0) = 1、y(π/2) = 0 は y = cos x）— 初めの傾き a を ▶ で変えて撃つと（橙）、右の的（黒い点）に当たるのは a = 0 の 1 回だけ',
        flat: true,
        openFolder: true,
        play: 'a',
        view: { dims: 3, half: 4, xy: [-0.7, 2.6, -1.4, 2] },
        items: [
          knob('a', 1, -1.5, 1.5, 0.01),
          { latex: "y''+y=0,\\ y\\left(0\\right)=1,\\ y\\left(\\frac{\\pi}{2}\\right)=0", options: { color: '#2d70b3', lineWidth: 5 } },
          { latex: "y''+y=0,\\ y\\left(0\\right)=1,\\ y'\\left(0\\right)=a", options: { color: ORANGE } },
          { latex: '\\left(0,1\\right),\\left(\\frac{\\pi}{2},0\\right)', options: { color: BLACK } },
        ],
      },
      {
        label: '境界値問題: 解が無数（y(0) = 0、y(π) = 0 は c sin x。何本か重ねる）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-1, 4, -2.5, 2.5] },
        items: [{ latex: "y''+y=0,\\ y\\left(0\\right)=0,\\ y\\left(\\pi\\right)=0", options: { color: '#2d70b3' } }],
      },
      {
        label: '境界値問題: 解が無い（y(0) = 0、y(π) = 1。1 行目の説明に理由）— 右端を b に替えると解はある（赤）。b を ▶ で π に近づけると、波の高さ 1/sin b が限りなく伸びて、π ではなくなる',
        flat: true,
        openFolder: true,
        play: 'b',
        view: { dims: 3, half: 4, xy: [-1, 6.5, -4.5, 6.5] },
        items: [
          knob('b', 2.6, 1, 5.5, 0.02),
          { latex: "y''+y=0,\\ y\\left(0\\right)=0,\\ y\\left(\\pi\\right)=1", options: { color: '#2d70b3' } },
          { latex: "y''+y=0,\\ y\\left(0\\right)=0,\\ y\\left(b\\right)=1", options: { color: RED } },
          { latex: '\\left(0,0\\right),\\left(b,1\\right)', options: { color: BLACK } },
          { latex: 'x=\\pi', options: { color: GRAY, lineWidth: 1.5 } },
        ],
      },
      // 文書 23 の ST14
      {
        label: '傾きの場 dy/dx = x² − y — どの解も、しばらくすると放物線 y = x² − 2x + 2（灰色）に沿う（ずれは e^{−x} で消える）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: String.raw`\frac{dy}{dx} = x^2 - y`, options: { color: '#388c46', ode: { init: ['\\left[-4,-2,0,2,4\\right]'] } } },
          { latex: String.raw`y=x^2-2x+2`, options: { color: '#888888', lineWidth: 6, opacity: 0.5 } },
        ],
      },
      {
        label: 'ファン・デル・ポール振動子 ẍ − μ(1 − x²)ẋ + x = 0 — 1 本の式の解は x の動く範囲（x 軸の上の赤）。相平面 (x, ẋ)（青）では内側から巻いて 1 つの輪（リミットサイクル）に落ち着き、μ を上げると輪が角ばる（緩和振動）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4.5 },
        items: [
          { latex: String.raw`\mu=1`, param: 'mu', options: { slider: { min: 0, max: 8, step: 0.1, complex: false, stack: false } } },
          { latex: String.raw`\ddot{x} - \mu(1 - x^2)\dot{x} + x = 0`, options: { color: '#c74440', lineWidth: 5, ranges: { t: ['0', '40'] }, ode: { init: ['0.5', '0'] } } },
          { latex: String.raw`x'=y,\ y'=\mu\left(1-x^2\right)y-x`, options: { color: '#2d70b3', ranges: { t: ['0', '40'] }, ode: { init: ['0.5', '0'] } } },
        ],
      },
      {
        label: '強制ダフィング振動子 ẍ + δẋ − x + x³ = γ cos ωt — 相平面 (x, ẋ)（青）で、x = ±1 の 2 つの井戸の間を不規則に行き来する（赤は x の動く範囲）。γ を 0.2 ほどに下げると片方の井戸で揺れるだけ',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: String.raw`\delta=0.3`, param: 'delta', options: { slider: { min: 0, max: 1, step: 0.01, complex: false, stack: false } } },
          { latex: String.raw`\gamma=0.5`, param: 'gamma', options: { slider: { min: 0, max: 1, step: 0.01, complex: false, stack: false } } },
          { latex: String.raw`\omega=1.2`, param: 'omega', options: { slider: { min: 0.5, max: 2, step: 0.01, complex: false, stack: false } } },
          { latex: String.raw`\ddot{x} + \delta\dot{x} - x + x^3 = \gamma \cos(\omega t)`, options: { color: '#c74440', lineWidth: 5, ranges: { t: ['0', '100'] }, ode: { init: ['1', '0'] } } },
          { latex: String.raw`x'=y,\ y'=-\delta y+x-x^3+\gamma\cos\left(\omega t\right)`, options: { color: '#2d70b3', lineWidth: 1.5, ranges: { t: ['0', '100'] }, ode: { init: ['1', '0'] } } },
        ],
      },
      {
        label: '振り子の相図 ẋ = y, ẏ = −sin x — 閉じた輪（左右に揺れる）と、上下に波打って流れる線（回り続ける）。境目の線（セパラトリクス）が (±π, 0) を結ぶ',
        flat: true,
        view: { dims: 3, half: 4, xy: [-7, 7, -3.5, 3.5] },
        items: [
          {
            latex: String.raw`\begin{cases} \dot{x} = y \\ \dot{y} = -\sin x \end{cases}`,
            options: { color: '#2d70b3', ranges: { t: ['0', '20'] }, ode: { init: ['0', '\\left[0.5,1,1.5,1.95,2.05,2.5,-2.05,-2.5\\right]'] } },
          },
        ],
      },
      ...FV17B_ODE,
    ],
  },
  {
    field: '微分方程式と力学系',
    title: '流れの絵',
    samples: [
      // 吸引域
      {
        label: '吸引域: 二重井戸 x″ = x − x³ − c x′（c のスライダーで、2 つの井戸の吸引域の縞が変わる）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'c=0.3', param: 'c', options: { slider: { min: 0.05, max: 1, complex: false, stack: false } } },
          { latex: "x'=y,\\ y'=x-x^3-cy", options: { color: '#2d70b3', basin: { time: 30 } } },
        ],
      },
      {
        label: '吸引域: 振り子 x″ = −sin x − c x′（c のスライダーで、谷ごとの渦の縞が変わる）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 10, xy: [-10, 10, -6, 6] },
        items: [
          { latex: 'c=0.5', param: 'c', options: { slider: { min: 0.1, max: 1.5, complex: false, stack: false } } },
          { latex: "x'=y,\\ y'=-\\sin x-cy", options: { color: '#2d70b3', basin: { time: 30 } } },
        ],
      },
      {
        label: '吸引域: ダフィング x″ = x − x³ − 0.3 x′（広い範囲。2 つの井戸の縞が細く巻く）',
        flat: true,
        view: { dims: 3, half: 10, xy: [-10, 10, -6, 6] },
        items: [{ latex: "x'=y,\\ y'=x-x^3-0.3y", options: { color: '#2d70b3', basin: { time: 30 } } }],
      },
      {
        label: '吸引域: ファン・デル・ポール x″ = (1 − x²) x′ − x（原点以外は全部 1 つの輪に落ちる）',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [{ latex: "x'=y,\\ y'=\\left(1-x^2\\right)y-x", options: { color: '#2d70b3', basin: { time: 40 } } }],
      },
      // FTLE
      {
        label: 'FTLE: ダブルジャイア（流れの分かれ目と、点のかたまりを流す。⚙ の ▶）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 1 },
        items: [
          {
            latex: '\\left(-0.1\\pi\\sin\\left(\\pi x\\right)\\cos\\left(\\pi y\\right),0.1\\pi\\cos\\left(\\pi x\\right)\\sin\\left(\\pi y\\right)\\right)',
            options: { color: '#2d70b3', field: { count: 6 }, ftle: { time: 15 } },
          },
        ],
      },
      {
        label: 'FTLE: 時間で動くダブルジャイア（ε のスライダーで渦の左右の揺れ。T = 15。市松の点を流す。⚙ の ▶）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 1, xy: [0, 2, 0, 1] },
        items: [
          { latex: '\\varepsilon=0.25', param: '\\varepsilon', options: { slider: { min: 0, max: 0.5, complex: false, stack: false } } },
          {
            latex:
              "x'=-0.1\\pi\\sin\\left(\\pi\\left(\\varepsilon\\sin\\left(0.2\\pi t\\right)x^2+\\left(1-2\\varepsilon\\sin\\left(0.2\\pi t\\right)\\right)x\\right)\\right)\\cos\\left(\\pi y\\right),\\ " +
              "y'=0.1\\pi\\cos\\left(\\pi\\left(\\varepsilon\\sin\\left(0.2\\pi t\\right)x^2+\\left(1-2\\varepsilon\\sin\\left(0.2\\pi t\\right)\\right)x\\right)\\right)\\sin\\left(\\pi y\\right)\\left(2\\varepsilon\\sin\\left(0.2\\pi t\\right)x+1-2\\varepsilon\\sin\\left(0.2\\pi t\\right)\\right)",
            options: { color: '#2d70b3', ftle: { time: 15, blobLayout: 'sheet' } },
          },
        ],
      },
      {
        label: 'FTLE: 鞍点 x′ = y, y′ = x − x³（前向きと後ろ向きの分かれ目の線が、鞍点で交わる。市松の点を流す。⚙ の ▶）',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: '\\left(y,x-x^3\\right)',
            options: { color: '#2d70b3', field: { count: 6 }, ftle: { time: 10, dir: 'both', ridge: true, blobLayout: 'sheet' } },
          },
        ],
      },
      // LIC
      {
        label: 'LIC: 減衰のある振り子の場 (y, −sin x − 0.2y)（流れの筋と矢印。2D）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [{ latex: '\\left(y,-\\sin x-0.2y\\right)', options: { color: '#2d70b3', field: { draw: 'both', count: 12 } } }],
      },
      {
        label: 'LIC: 同じ向きに回る 2 つの渦（流れの筋）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          {
            latex:
              '\\left(-\\frac{y}{\\left(x-1\\right)^2+y^2+0.1}-\\frac{y}{\\left(x+1\\right)^2+y^2+0.1},\\frac{x-1}{\\left(x-1\\right)^2+y^2+0.1}+\\frac{x+1}{\\left(x+1\\right)^2+y^2+0.1}\\right)',
            options: { color: '#2d70b3', field: { draw: 'lic' } },
          },
        ],
      },
      {
        label: 'LIC: ローレンツの場の z = c の断面（(σ(y − x), x(ρ − c) − y)。c のスライダー）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 30 },
        items: [
          { latex: 'c=10', param: 'c', options: { slider: { min: 0, max: 50, complex: false, stack: false } } },
          { latex: '\\left(10\\left(y-x\\right),x\\left(28-c\\right)-y\\right)', options: { color: '#2d70b3', field: { draw: 'lic' } } },
        ],
      },
      // ポアンカレ断面
      {
        label: 'ポアンカレ断面: ローレンツ（z = 27 を上向きに横切る点。ストレンジアトラクタの断面）',
        flat: true,
        view: { dims: 3, half: 30 },
        items: [
          {
            latex: "x'=10\\left(y-x\\right),\\ y'=x\\left(28-z\\right)-y,\\ z'=xy-\\frac{8z}{3}",
            options: { color: '#c74440', ranges: { t: ['0', '1000'] }, section: { kind: 'plane', coord: 'z', value: '27', skip: '20' } },
          },
        ],
      },
      {
        label: 'ポアンカレ断面: 上田の方程式 x″ + 0.05 x′ + x³ = 7.5 cos t（周期 2π ごと）',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: "x'=y,\\ y'=-0.05y-x^3+7.5\\cos t",
            options: { color: '#c74440', ranges: { t: ['0', '20000'] }, section: { kind: 'period', skip: '100' } },
          },
        ],
      },
      {
        label: 'ポアンカレ断面: エノン・ハイレス（4 次元の状態。エネルギー h のスライダーで、輪から砂のような模様へ）',
        flat: true,
        openFolder: true,
        view: { dims: 4, half: 0.7 },
        items: [
          { latex: 'h=0.08', param: 'h', options: { slider: { min: 0.03, max: 0.16, complex: false, stack: false } } },
          {
            latex: "x'=y,\\ y'=-x-z^2+x^2,\\ z'=w,\\ w'=-z-2zx",
            options: {
              color: '#c74440',
              ranges: { t: ['0', '10000'] },
              ode: { init: ['-0.1', '0', '0', '\\sqrt{2h-\\frac{4}{375}}'] },
              section: { kind: 'plane', coord: 'z', value: '0' },
            },
          },
        ],
      },
      // 文書 23 の ST14
      {
        label: '空間のベクトル場 (−y, x, 0.2z) — z 軸のまわりを回りながら、xy 平面から上下へゆっくり離れていく（流線はらせん）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\bm{F}(x, y, z) = (-y, x, 0.2 z)`, options: { color: '#2d70b3', field: { count: 5 } } }],
      },
    ],
  },
  GROUP_PDE,
  GROUP_PHYSICS,
  GROUP_APPLIED,
  {
    field: '式と計算',
    title: '連立方程式・不等式',
    samples: [
      {
        label: 'ヴィヴィアーニの曲線（球と円柱の交わり）',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'x^2+y^2+z^2=4', options: { color: '#2d70b3', opacity: 0.3 } },
          { latex: 'x^2+y^2=2x', options: { color: '#388c46', opacity: 0.3 } },
          { latex: 'x^2+y^2+z^2=4,x^2+y^2=2x', options: { color: '#c74440', lineWidth: 6 } },
        ],
      },
      {
        label: 'sin x = cos y = tan z（交わる線）',
        items: [{ latex: '\\sin x=\\cos y=\\tan z', options: { color: '#6042a6', lineWidth: 4 } }],
      },
      { label: '領域 x ≤ y ≤ z', items: [{ latex: 'x\\le y\\le z', options: { color: '#c74440' } }] },
      {
        label: 'シュタインメッツの立体（2 本の円柱の共通部分）',
        items: [{ latex: 'x^2+y^2\\le9,x^2+z^2\\le9', options: { color: '#fa7e19' } }],
      },
      {
        label: '領域 0 ≤ z ≤ sin x cos y',
        items: [{ latex: '0\\le z\\le\\sin x\\cos y', options: { color: '#2d70b3' } }],
      },
      { label: '半球 x² + y² + z² = 4, z ≥ 0', items: [{ latex: 'x^2+y^2+z^2=4,z\\ge0', options: { color: '#388c46' } }] },
      {
        label: '線分 y = x, z = 0, 0 ≤ x ≤ 1 と、点 x = y = z = 1',
        items: [
          { latex: 'y=x,z=0,0\\le x\\le1', options: { color: '#c74440', lineWidth: 5 } },
          { latex: 'x=y=z=1', options: { color: '#2d70b3', lineWidth: 6 } },
        ],
      },
      // ---- 文書 23 の ST9: 波括弧で並べた連立・集合の書き方 ----
      {
        label: '球と 2 枚の平面の交わり（波括弧の連立 3 本。答えは 2 点）',
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'x^2+y^2+z^2=9', options: { color: '#2d70b3', opacity: 0.2 } },
          { latex: String.raw`\begin{cases} x^2 + y^2 + z^2 = 9 \\ x + y + z = 3 \\ x - y = 0 \end{cases}`, options: { color: '#c74440', lineWidth: 8 } },
        ],
      },
      {
        label: '円柱の中身 x² + y² ≤ 1, 0 ≤ z ≤ 2（波括弧の連立不等式）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\begin{cases} x^2 + y^2 \le 1 \\ 0 \le z \le 2 \end{cases}`, options: { color: '#fa7e19' } }],
      },
      {
        label: '楕円体の上半分 x²/4 + y²/2 + z² ≤ 1, z ≥ 0',
        view: { dims: 3, half: 2.5 },
        items: [{ latex: String.raw`\begin{cases} \frac{x^2}{4} + \frac{y^2}{2} + z^2 \le 1 \\ z \ge 0 \end{cases}`, options: { color: '#388c46' } }],
      },
      {
        label: '座標が全部 0 以上で和が 1 以下の四面体（不等式 4 本）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`\begin{cases} x \ge 0 \\ y \ge 0 \\ z \ge 0 \\ x + y + z \le 1 \end{cases}`, options: { color: '#6042a6' } }],
      },
      {
        label: '集合の内包表記で書いた平面 {(x, y, z) ∈ ℝ³ | 2x − y + 3z = 1}',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\left\{ (x, y, z) \in \mathbb{R}^3 \;\middle|\; 2x - y + 3z = 1 \right\}`, options: { color: '#2d70b3' } }],
      },
      {
        label: '閉じた球を名前で定義 B̄₂(0) = {x ∈ ℝ³ | ‖x‖ ≤ 2}（太字の x は (x, y, z)）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\overline{B}_2(\bm{0}) = \left\{ \bm{x} \in \mathbb{R}^3 \;\middle|\; \|\bm{x}\| \le 2 \right\}`, options: { color: '#c74440' } }],
      },
      {
        label: '区間の直積で作る直方体 Q = [−1, 1] × [0, 2] × [−0.5, 1.5]',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`Q = [-1, 1] \times [0, 2] \times [-0.5, 1.5]`, options: { color: '#fa7e19' } }],
      },
      {
        label: '1 点だけの集合 {(1, −2, 0.5)}',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\{ (1, -2, 0.5) \}`, options: { color: '#c74440', lineWidth: 8 } }],
      },
    ],
  },
  {
    // 文書 15 の PI7。2D の曲線を押すと注目する点が出る（⚙「操作」の 2D の設定が入のとき）。選ぶ行は 1 本目（相手の行は 2 本目）
    field: 'グラフと座標',
    title: '注目する点',
    samples: [
      {
        label: '極大・極小・零点 y = x³ − 3x（曲線を押す）',
        flat: true,
        items: [{ latex: 'y=x^3-3x', options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: '円と直線の交点 x² + y² = 4 と y = x（円を選ぶと交点が出る）',
        flat: true,
        items: [
          { latex: 'x^2+y^2=4', options: { color: '#c74440', lineWidth: 3 } },
          { latex: 'y=x', options: { color: '#2d70b3', lineWidth: 3 } },
        ],
      },
      {
        label: 'リサジュー図形 (cos t, sin 2t)（x・y の極値と自分と交わる点）',
        flat: true,
        items: [{ latex: '\\left(\\cos t,\\sin 2t\\right)', options: { color: '#6042a6', lineWidth: 3, ranges: { t: TWO_PI } } }],
      },
      {
        label: 'リマソン r = 1 + 0.5 cos θ（極座標の x・y・r の極値）',
        flat: true,
        items: [{ latex: 'r=1+0.5\\cos\\theta', options: { color: '#388c46', lineWidth: 3 } }],
      },
      {
        label: '範囲つきの放物線 y = x²｛0 < x ≤ 1｝（端点は ○ と ●）',
        flat: true,
        items: [{ latex: 'y=x^2\\left\\{0<x\\le1\\right\\}', options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: '領域 y ≤ x, y ≥ x²（角は ●）',
        flat: true,
        items: [{ latex: 'y\\le x,y\\ge x^2', options: { color: '#2d70b3' } }],
      },
      {
        label: '領域 y < x, y > x²（角は ○）',
        flat: true,
        items: [{ latex: 'y<x,y>x^2', options: { color: '#fa7e19' } }],
      },
      {
        label: '重なる線 y = |x| と y = x（x ≥ 0 は重なり。押すと「式 N と重なっている」）',
        flat: true,
        items: [
          { latex: 'y=\\left|x\\right|', options: { color: '#c74440', lineWidth: 3 } },
          { latex: 'y=x', options: { color: '#2d70b3', lineWidth: 3 } },
        ],
      },
    ],
  },
  {
    field: 'グラフと座標',
    title: '座標系',
    samples: [
      {
        label: 'アルキメデスのらせん r = θ（θ を使うと自動で極座標）',
        items: [{ latex: 'r=\\theta', options: { color: '#c74440', lineWidth: 4 } }],
        flat: true,
      },
      {
        label: 'でこぼこの球 r = 1 + sin 3θ sin 4φ / 3（自動で球座標）',
        items: [{ latex: 'r=1+\\frac{\\sin\\left(3\\theta\\right)\\sin\\left(4\\phi\\right)}{3}', options: { color: '#2d70b3' } }],
      },
      {
        label: '球座標の (t, t, t)（まっすぐな線がらせんに）',
        items: [{ latex: '\\left(t,t,t\\right)', options: { color: '#c74440', lineWidth: 4, ranges: { t: ['0', '5'] } } }],
        coord: { preset: 'sphere', morph: 0, play: true },
      },
      {
        label: '球座標の x = 2（平面が球に）',
        items: [{ latex: 'x=2', options: { color: '#2d70b3' } }],
        coord: { preset: 'sphere', morph: 1 },
      },
      {
        label: '円柱座標の x = 1 + cos 3y',
        items: [{ latex: 'x=1+\\cos\\left(3y\\right)', options: { color: '#388c46' } }],
        coord: { preset: 'cylinder', morph: 1 },
      },
      {
        label: '極座標のバラ曲線 x = cos 2y（2D 表示）',
        items: [{ latex: 'x=\\cos\\left(2y\\right)', options: { color: '#6042a6', lineWidth: 4 } }],
        // 半径の負の側も描く（r < 0 の所が残りの 2 枚の花びら）
        coord: { preset: 'cylinder', morph: 0, play: true, flat: true, ranges: [['-5', '5'], ['0', '2\\pi'], ['-5', '5']] },
      },
      {
        label: 'トーラス座標の τ = 1（入れ子のトーラスの 1 枚）',
        items: [{ latex: '\\tau=1', options: { color: '#fa7e19' } }],
        coord: { preset: 'toroidal', morph: 0, play: true },
      },
      {
        label: '楕円座標の μ = 1 と、曲がった方眼（2D 表示）',
        items: [{ latex: '\\mu=1', options: { color: '#c74440', lineWidth: 4 } }],
        coord: { preset: 'ellipticCylinder', morph: 0, play: true, flat: true },
      },
      // ---- 文書 23 の ST8: θ・φ・ρ で自動で極・円柱・球座標になる式と、曲がった方眼の媒介変数の面 ----
      {
        label: '5 枚の花びら r = cos 5θ（係数が奇数なら花びらはその数、偶数なら 2 倍）',
        flat: true,
        view: { dims: 3, half: 1.2 },
        items: [{ latex: String.raw`r = \cos(5\theta)`, options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: 'カージオイド r = 1 − cos θ（θ = 0 で r = 0 になり、原点でとがる）',
        flat: true,
        view: { dims: 3, half: 2.2, xy: [-2.6, 0.9, -1.6, 1.6] },
        items: [{ latex: String.raw`r = 1 - \cos\theta`, options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: '円柱座標の z = θ — 1 周で高さが 2π 上がる螺旋面（θ を使うと 3D では自動で円柱座標）',
        view: { dims: 3, half: 6.5 },
        items: [{ latex: String.raw`z = \theta`, options: { color: '#6042a6' } }],
      },
      {
        label: '円柱座標の z = sin 4θ / (1 + r²) — 1 周で 4 回波打ち、中心から離れるほど平らになる（中心では向きで高さが違い、面がとがる）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z = \frac{\sin(4\theta)}{1 + r^2}`, options: { color: '#1a9ea0' } }],
      },
      {
        label: '球座標の ρ = sin 2φ — z ≥ 0 の側のドーナツ（φ = 0 の真上と φ = π/2 の水平の向きで ρ = 0。ρ を使うと自動で球座標）',
        view: { dims: 3, half: 1.2 },
        items: [{ latex: String.raw`\rho = \sin(2\phi)`, options: { color: '#fa7e19' } }],
      },
      {
        label: '放物線座標の方眼 ((u² − v²)/2, uv) — u 一定の放物線と v 一定の放物線が直角に交わる',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: String.raw`\left( \frac{u^2 - v^2}{2}, u v, 0 \right)`,
            options: { color: '#2d70b3', opacity: 0.15, ranges: { t: TWO_PI, u: ['0', '2.5'], v: ['-2.5', '2.5'] }, grid: { enabled: true, x: 0, y: 0, z: 0, u: 10, v: 20, width: 1.5 } },
          },
        ],
      },
      {
        label: '楕円座標の方眼 (cosh u cos v, sinh u sin v) — 焦点 (±1, 0) を共有する楕円（u 一定）と双曲線（v 一定）',
        flat: true,
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`\left( \cosh u \cos v, \sinh u \sin v, 0 \right)`,
            options: { color: '#c74440', opacity: 0.15, ranges: { t: TWO_PI, u: ['0', '1.5'], v: TWO_PI }, grid: { enabled: true, x: 0, y: 0, z: 0, u: 8, v: 24, width: 1.5 } },
          },
        ],
      },
      ...FV16B_COORD,
      ...FV16A_COORDS,
    ],
  },
  {
    field: '複素解析とフラクタル',
    title: '複素数・特殊関数',
    samples: [
      {
        label: '複素平面の eⁱᵗ（単位円）と、t で持ち上げたらせん',
        items: [
          { latex: 'e^{it}', options: { color: '#c74440', lineWidth: 4, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
          {
            latex: 'e^{it}',
            options: { color: '#2d70b3', lineWidth: 3, complexMode: 'param', ranges: { t: ['0', '4\\pi'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '複素平面の点 c, c², 1/c（c をドラッグ）と単位円',
        items: [
          { latex: 'c=0.8+0.6i', param: 'c' },
          { latex: 'c', options: { color: '#c74440', lineWidth: 4 } },
          { latex: 'c^2', options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: '\\frac{1}{c}', options: { color: '#388c46', lineWidth: 4 } },
          { latex: 'e^{it}', options: { color: '#000000', lineWidth: 1.5, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: '複素平面の等角写像 (u + iv)²（格子線の像）',
        items: [
          {
            latex: '\\left(u+iv\\right)^2',
            options: { color: '#388c46', opacity: 0.35, ranges: { t: TWO_PI, u: ['0', '1.5'], v: ['-1.5', '1.5'] } },
          },
        ],
      },
      {
        label: '複素積分とコーシーの定理 ∮_{|z|=a} (z + 1)/(z(z − 2)) dz（半径 a を広げて極 2 をまたぐと −πi から 2πi に飛ぶ。▶ で途中までの値）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -4, 7] },
        integral: 1,
        items: [
          { latex: 'a=1', param: 'a', options: { slider: { min: 0.5, max: 3.5, complex: false, stack: false } } },
          { latex: '\\oint_{\\left|z\\right|=a}\\frac{z+1}{z\\left(z-2\\right)}\\,dz', options: { color: '#c74440' } },
        ],
      },
      {
        label: '実積分 ∫_{−∞}^{∞} dx/(1 + x²) = π を半円の経路で（中の極 i の留数 −i/2。R を広げても値は π）',
        flat: true,
        view: { dims: 3, half: 4 },
        integral: 1,
        items: [
          { latex: 'R=3', param: 'R', options: { slider: { min: 1.5, max: 6, complex: false, stack: false } } },
          {
            latex: '\\gamma\\left(t\\right)=\\begin{cases}R\\left(\\frac{2t}{\\pi}-1\\right) & t\\le\\pi\\\\ R\\cdot e^{i\\left(t-\\pi\\right)} & t>\\pi\\end{cases}',
            // 定義の行は y = γ(x)（実数の部分）を描くので隠す（経路は積分の図が描く）
            options: { color: '#2d70b3', visible: false },
          },
          { latex: '\\oint_{\\gamma}\\frac{1}{1+z^2}\\,dz', options: { color: '#c74440' } },
        ],
      },
      {
        label: '多価関数の複素積分 ∮_{|z|=1} √z dz = −4/3（√ を経路に沿って続けると、1 周で符号が変わる。主値のままだと −4i/3。▶ で途中までの値）',
        flat: true,
        view: { dims: 3, half: 2 },
        integral: 1,
        items: [{ latex: '\\oint_{\\left|z\\right|=1}\\sqrt{z}\\,dz', options: { color: '#c74440' } }],
      },
      {
        label: 'z̄ の積分は道の途中で決まる — 半径 R・角 T までの弧の上で ∫ z̄ dz = R²T i（R と T のスライダー。▶ で弧をたどる。等式の行が真偽を言う）',
        flat: true,
        view: { dims: 3, half: 3.6 },
        integral: 3,
        items: [
          { latex: 'R=1', param: 'R', options: { slider: { min: 0.5, max: 3, complex: false, stack: false } } },
          { latex: 'T=3', param: 'T', options: { slider: { min: 0.5, max: 6, complex: false, stack: false } } },
          // 定義の行は実数の部分を描くので隠す（経路は積分の図が描く）
          { latex: '\\Gamma_R\\left(t\\right)=Re^{it},\\ 0\\le t\\le T', options: { color: '#2d70b3', visible: false } },
          { latex: '\\int_{\\Gamma_R}\\bar z\\,dz', options: { color: '#c74440' } },
          { latex: '\\int_{\\Gamma_R}\\bar z\\,dz=R^2Ti', options: { color: '#c74440' } },
          { latex: '\\int_{\\Gamma_R}\\bar z\\,dz=R^2T', options: { color: '#c74440' } },
        ],
      },
      {
        label: '主値の対数の跳び — e^{ia} を回すと、2Log z（青）は虚軸をまっすぐ上るが、Log(z²)（赤）は a = π/2 を越えた所で 2πi だけ下へ跳ぶ（a を ▶）',
        flat: true,
        view: { dims: 3, half: 7 },
        items: [
          { latex: 'a=2', param: 'a', options: { slider: { min: 0, max: 3.1, complex: false, stack: false } } },
          { latex: 'e^{it}', options: { color: '#000000', lineWidth: 1.5, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
          { latex: 'e^{ia}', options: { color: '#000000', lineWidth: 4 } },
          { latex: '2\\operatorname{Log}\\left(e^{ia}\\right)', options: { color: '#2d70b3', lineWidth: 6 } },
          { latex: '\\operatorname{Log}\\left(\\left(e^{ia}\\right)^2\\right)', options: { color: '#c74440', lineWidth: 4 } },
          { latex: '\\operatorname{Log}\\left(z^2\\right)=2\\operatorname{Log}z', options: { color: '#6042a6' } },
          { latex: 'e^{\\operatorname{Log}z}=z', options: { color: '#6042a6' } },
        ],
      },
      {
        label: '複素平面の Γ(1 + it)（縦は |Γ|）',
        items: [
          {
            latex: '\\Gamma\\left(1+it\\right)',
            options: { color: '#6042a6', lineWidth: 4, complexMode: 'abs', ranges: { t: ['-4', '4'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '複素数の陰関数 e^{ix} = y + iz（らせん）と (x + iy)² = z（放物線 2 本）',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'e^{ix}=y+iz', options: { color: '#c74440', lineWidth: 4 } },
          { latex: '\\left(x+iy\\right)^2-z=0', options: { color: '#2d70b3', lineWidth: 4 } },
        ],
      },
      { label: '|Γ(x + iy)|', items: [{ latex: 'z=\\left|\\Gamma\\left(x+iy\\right)\\right|', options: { color: '#fa7e19' } }] },
      {
        label: 'Γ(x + iy) の色分け（高さ |Γ|、色は偏角）',
        items: [{ latex: 'z=\\Gamma\\left(x+iy\\right)', options: { complexMode: 'abs' } }],
      },
      {
        // リーマン面（文書 1 の R2）: 2 つの値 ±√z を 2 枚の面にして、原点の周りでつなげる。高さ Re √z、隠れた座標 w に Im √z。
        // z と w の回転を再生すると、3 次元で交わって見える所（負の実軸の上）が 4 次元では離れているのが見える
        label: '√(x + iy) のリーマン面（2 枚の面が原点の周りでつながる。4 次元で回す）',
        view: { dims: 4, half: 3, play: ZW },
        items: [{ latex: 'z=\\sqrt{x+iy}', options: { complexMode: 're', riemannSurface: true } }],
      },
      {
        // 3 枚・分岐点 3 つ（1・ω・ω²）。リーマン・フルヴィッツで χ = 3 − 3·2 = −3
        label: '∛((x + iy)³ − 1) のリーマン面（3 枚・分岐点 3 つ）',
        // 分岐点は |z| = 1 の上なので、狭い範囲で見る（既定の ±10 では 3 枚の平面に見える）
        view: { dims: 3, half: 2 },
        items: [{ latex: 'z=\\sqrt[3]{\\left(x+iy\\right)^3-1}', options: { complexMode: 're', riemannSurface: true } }],
      },
      {
        // ⚙「z を複素数 x + iy として読む」（文書 6 の Z6）: 式の欄は f(z) のまま、z = f(x + iy) として色分けする。
        // 2D は偏角の色の塗り（複素積分の図の下敷きと同じ）。極 ±i の周りで虹色が 1 周する（向きは零点と逆）
        label: '1/(1 + z²) を複素関数 f(z) として（⚙「z を複素数として読む」。極 ±i、色は偏角）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: '\\frac{1}{1+z^2}', options: { complexZ: true, complexMode: 'abs' } }],
      },
      {
        // 同じ ⚙ でリーマン面（文書 1 の R2）も使える: 2 枚・分岐点 ±1（e = 2）。無限遠では枝が入れ替わらないので、閉じた面は球（種数 0）
        label: '√(z² − 1) のリーマン面（⚙「z を複素数として読む」。2 枚・分岐点 ±1・種数 0）',
        view: { dims: 3, half: 2.5 },
        items: [{ latex: '\\sqrt{z^2-1}', options: { complexZ: true, complexMode: 're', riemannSurface: true } }],
      },
      {
        // 方程式で書くリーマン面（文書 1 の R4・D5）: w³ + w = z は w を z の主値の式で書けない。3 枚・分岐点 ±2i/(3√3)（e = 2）。
        // 無限遠で 3 枚が巡回する（e = 3）ので、閉じた面は球（種数 0）
        label: '{(z, w) | w³ + w = z} のリーマン面（主値の式が無い 3 枚の面）',
        view: { dims: 3, half: 2 },
        items: [{ latex: '\\left\\{\\left(z,w\\right)\\mid w^3+w=z\\right\\}', options: { riemannSurface: true } }],
      },
      { label: '|ζ(x + iy)|', items: [{ latex: 'z=\\left|\\zeta\\left(x+iy\\right)\\right|', options: { color: '#2d70b3' } }] },
      {
        label: 'ベッセル関数 J₀ の膜',
        items: [{ latex: 'z=2\\operatorname{besselJ}\\left(0,2\\sqrt{x^2+y^2}\\right)', options: { color: '#c74440' } }],
      },
      {
        label: '球面調和関数 Y₃² の形',
        items: [
          {
            latex:
              '\\left(5\\left|\\operatorname{Re}\\left(\\operatorname{sphericalHarmonicY}\\left(3,2,u,v\\right)\\right)\\right|\\sin u\\cos v,5\\left|\\operatorname{Re}\\left(\\operatorname{sphericalHarmonicY}\\left(3,2,u,v\\right)\\right)\\right|\\sin u\\sin v,5\\left|\\operatorname{Re}\\left(\\operatorname{sphericalHarmonicY}\\left(3,2,u,v\\right)\\right)\\right|\\cos u\\right)',
            options: { color: '#388c46', ranges: { t: TWO_PI, u: ['0', '\\pi'], v: TWO_PI } },
          },
        ],
      },
      {
        label: 'エアリー関数 Ai と Bi',
        items: [
          { latex: '\\left(t,\\operatorname{airyAi}\\left(t\\right),0\\right)', options: { color: '#c74440', lineWidth: 4, ranges: { t: ['-5', '3'], u: TWO_PI, v: TWO_PI } } },
          { latex: '\\left(t,\\operatorname{airyBi}\\left(t\\right),0\\right)', options: { color: '#2d70b3', lineWidth: 4, ranges: { t: ['-5', '2'], u: TWO_PI, v: TWO_PI } } },
        ],
      },
      // 文書 23 の ST15（複素数の点・曲線・方程式の解、複素関数の大きさ・偏角・枝の切れ目、特異点、リーマン面、留数）
      {
        label: '複素数 1 + 2i を平面の点 (1, 2) に — 2 乗 (1 + 2i)² = −3 + 4i（青）と共役 1 − 2i（緑）も点で',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: String.raw`1 + 2i`, options: { color: '#c74440', lineWidth: 4 } },
          { latex: String.raw`\left(1+2i\right)^2`, options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: String.raw`\overline{1+2i}`, options: { color: '#388c46', lineWidth: 4 } },
        ],
      },
      {
        // 2 行目は足した行（比べる単位円）
        label: '1 の 3 乗根 — z³ = 1 の解は、単位円（灰色）の上に 120° ずつ並ぶ 3 点',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 1.6 },
        items: [
          { latex: String.raw`z\in\mathbb C` },
          { latex: 'z^3=1', options: { color: '#c74440', lineWidth: 4 } },
          { latex: 'x^2+y^2=1', options: { color: '#888888', lineWidth: 1.5 } },
        ],
      },
      {
        label: 'eᶻ = z の解 — 実数の解は無いが、複素平面では共役の組が虚部およそ 2π おきに並び、上下へ無限に続く',
        flat: true,
        view: { dims: 3, half: 16, xy: [-6, 8, -16, 16] },
        items: [{ latex: String.raw`z\in\mathbb C` }, { latex: 'e^z=z', options: { color: '#c74440', lineWidth: 4 } }],
      },
      {
        label: '3 つの回る円の和 e^{it} + ½e^{3it} + ¼e^{−5it} — 大きい矢印の先に、3 倍の速さで回る矢印、その先に逆向きに 5 倍で回る矢印をつなぐと、先が紫の曲線を描く（▶ で時刻 s）。速さ 1, 3, −5 の差がどれも 2 の倍数なので、180° 回しても同じ形',
        flat: true,
        openFolder: true,
        play: 's',
        view: { dims: 3, half: 2 },
        items: [
          knob('s', 0.5, 0, 6.28, 0.01),
          { latex: String.raw`e^{it} + \frac{1}{2}e^{3it} + \frac{1}{4}e^{-5it}`, options: { color: PURPLE, lineWidth: 3, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`e^{is}+\frac12e^{it}`, options: { color: '#bbbbbb', lineWidth: 1, ranges: { t: TWO_PI } } },
          { latex: String.raw`e^{is}+\frac12e^{3is}+\frac14e^{it}`, options: { color: '#bbbbbb', lineWidth: 1, ranges: { t: TWO_PI } } },
          { latex: String.raw`te^{is}`, options: { color: RED, lineWidth: 3, ranges: { t: ['0', '1'] } } },
          { latex: String.raw`e^{is}+\frac{t}{2}e^{3is}`, options: { color: BLUE, lineWidth: 3, ranges: { t: ['0', '1'] } } },
          { latex: String.raw`e^{is}+\frac12e^{3is}+\frac{t}{4}e^{-5is}`, options: { color: GREEN, lineWidth: 3, ranges: { t: ['0', '1'] } } },
          { latex: String.raw`e^{is}+\frac12e^{3is}+\frac14e^{-5is}`, options: { color: BLACK } },
        ],
      },
      {
        label: 'ジューコフスキーの翼 — 点 1 を通る円（灰色）を ζ + 1/ζ で写した曲線（赤）。点 1 の像 2 で後ろの縁がとがる。円の中心 −0.1 + bi を ▶ で上げると翼が反り、a を 0 にすると厚みが消えて 1 本の弧になる',
        flat: true,
        openFolder: true,
        play: 'b',
        view: { dims: 3, half: 2.5 },
        items: [
          knob('b', 0, 0, 0.5, 0.005),
          knob('a', 0.1, 0, 0.3, 0.005),
          { latex: String.raw`f\left(t\right)=-a+bi+\sqrt{\left(1+a\right)^2+b^2}e^{it}`, options: hidden },
          { latex: String.raw`f\left(t\right)+\frac{1}{f\left(t\right)}`, options: { color: RED, lineWidth: 3, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`f\left(t\right)`, options: { color: GRAY, lineWidth: 1.5, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`-a+bi`, options: { color: GRAY } },
        ],
      },
      {
        label: '1/(z² + 1) の大きさ |1/((x + iy)² + 1)| — 極 ±i の上で面が細い柱になって伸びる',
        view: { dims: 3, half: 2.5 },
        items: [{ latex: String.raw`z = \left| \frac{1}{(x + iy)^2 + 1} \right|`, options: { color: '#2d70b3' } }],
      },
      {
        label: '除ける特異点と極 — (z² − 1)/(z − 1) は z = 1 で式が無いが値は z + 1 のまま続く（−1 を頂点にした円錐）、1/(z − 1) は z = 1 で無限大（1 の上の柱）。高さは大きさ、色は偏角',
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`z=\frac{\left(x+iy\right)^2-1}{\left(x+iy\right)-1}`, options: { color: '#388c46', complexMode: 'abs' } },
          { latex: String.raw`z=\frac{1}{\left(x+iy\right)-1}`, options: { color: '#c74440', complexMode: 'abs' } },
        ],
      },
      {
        label: '真性特異点 e^{1/z} の実部の塗り分け — 値が 0 の線は原点で実軸に接する円で、原点に近づくほど細かく詰まり、間ではどんな値の近くも通る',
        flat: true,
        view: { dims: 3, half: 0.6 },
        items: [{ latex: String.raw`z = \operatorname{Re}\left(e^{\frac{1}{x+iy}}\right)`, options: { color: '#6042a6', heightColor: 'signed', bands: 12 } }],
      },
      {
        // 2・3 行目は足した行（円環の内と外の極）
        label: '円環 1 < |z| < 2 — 極 1 と 2（点）の間の帯で、1/((z − 1)(z − 2)) のローラン展開が収束する',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: String.raw`\begin{cases} 1 < x^2 + y^2 < 4 \end{cases}`, options: { color: '#2d70b3' } },
          { latex: String.raw`\left(1,0\right)`, options: { color: '#c74440', lineWidth: 4 } },
          { latex: String.raw`\left(2,0\right)`, options: { color: '#c74440', lineWidth: 4 } },
        ],
      },
      {
        label: 'Re sin z に Arg(z̄ + 1) を足した面 — 偏角の切れ目（実軸の x < −1）で高さが 2π 跳ぶ',
        view: { dims: 3, half: 4, xy: [-4, 2, -1.5, 1.5] },
        items: [
          {
            latex: String.raw`z = \operatorname{Re}\left(\sin(x + iy)\right) + \operatorname{Arg}\left(\overline{x + iy} + 1\right)`,
            options: { color: '#fa7e19' },
          },
        ],
      },
      {
        label: 'Im √(z² − 1) の塗り分け — 主値の √ の切れ目（実軸の −1 < x < 1 と虚軸）を横切ると、色が反対の符号へ跳ぶ',
        flat: true,
        view: { dims: 3, half: 2.5 },
        items: [{ latex: String.raw`z = \operatorname{Im}\left(\sqrt{(x+iy)^2 - 1}\right)`, options: { color: '#1a9ea0', heightColor: 'signed', bands: 12 } }],
      },
      {
        label: '単位円板のポアソン核 (1 − |z|²)/|1 − z|² — 円の上の点 1 に向かって山が細く高くなる（円の上の他の点では 0、外では負）',
        view: { dims: 3, half: 3, xy: [-1.5, 1.5, -1.5, 1.5] },
        items: [{ latex: String.raw`z = \frac{1 - (x^2+y^2)}{1 - 2x + x^2 + y^2}`, options: { color: '#c74440' } }],
      },
      {
        label: '|(z − 1)/(z + 1)| の塗り分け — 色の段の境は、1 と −1 からの距離の比が一定の円（アポロニウスの円）。1 で 0、−1 で無限大',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z = \left| \frac{(x+iy) - 1}{(x+iy) + 1} \right|`, options: { color: '#2d70b3', heightColor: 'viridis', bands: 10 } }],
      },
      {
        label: 'ケイリー変換 (z − i)/(z + i) の偏角の塗り分け — 偏角が同じ所は ±i を通る円の弧。上半平面は単位円板へ写る',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z = \operatorname{Arg}\left(\frac{(x+iy) - i}{(x+iy) + i}\right)`, options: { color: '#6042a6', heightColor: 'signed', bands: 12 } }],
      },
      {
        label: 'メビウス変換 z ↦ (z − 1)/(z + 1) の格子の像 — 縦と横の直線は、点 1（無限遠の像）を通る円に写る',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z\mapsto\frac{z-1}{z+1}`, options: { color: '#2d70b3' } }],
      },
      {
        label: '∮_{|z|=1} dz/(z − a) — 極 a が円の中なら 2πi、a を円の外へ動かすと 0（a のスライダー。▶ で途中までの値）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2 },
        integral: 1,
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: -2, max: 2, complex: false, stack: false } } },
          { latex: String.raw`\oint_{\left|z\right|=1}\frac{1}{z-a}\,dz`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '√z のリーマン面を実部で (r cos θ, r sin θ, √r cos(θ/2)) — θ を 0〜4π まで回すと、2 枚の葉が 1 つの面につながる',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( r\cos\theta, r\sin\theta, \sqrt{r}\cos\frac{\theta}{2} \right)`,
            options: { color: '#2d70b3', ranges: { r: ['0', '2'], theta: ['0', '4\\pi'] } },
          },
        ],
      },
      {
        label: 'log z のリーマン面 (r cos θ, r sin θ, θ) — 高さを偏角にすると、1 周ごとに 2π 上がるらせん階段（ヘリコイド）が上下に続く',
        view: { dims: 3, half: 6 },
        items: [
          {
            latex: String.raw`\left( r\cos\theta, r\sin\theta, \theta \right)`,
            options: { color: '#388c46', ranges: { r: ['0', '3'], theta: ['-2\\pi', '2\\pi'] } },
          },
        ],
      },
      {
        label: '複素数の円 (x + iw)² + (y + iw₂)² = 1 — 座標を複素数にした 4 次元の面を、縦に w を見る向き（z–w を 90° 回す）・w₂ = 0 で切ると、実の円 x² + y² = 1 と双曲線 y² − w² = 1（x = 0）が (0, ±1) で交わる',
        view: { dims: 5, half: 2, rotation: { [ZW]: 90 } },
        items: [{ latex: String.raw`(x + iw)^2 + (y + iw_2)^2 = 1`, options: { color: '#6042a6' } }],
      },
      ...FV17A_COMPLEX,
    ],
  },
  GROUP_SPECIAL,
  GROUP_NUMBER_THEORY,
  {
    field: '高次元',
    title: '4次元',
    samples: [
      {
        label: '超球の断面（w を動かす）',
        dims: 4,
        items: [{ latex: 'x^2+y^2+z^2+w^2=4', options: { color: '#2d70b3' } }],
      },
      {
        label: 'w = x² + y² + z² を等値面で（w の値ごとに 6 枚）',
        view: { dims: 4, half: 3 },
        items: [
          {
            latex: 'w=x^2+y^2+z^2',
            options: {
              opacity: 0.35,
              hidden: { mode: 'layers', count: 6, colormap: 'viridis', opacity: 'flat', density: 0.5 },
              ranges: { w: ['0.5', '8'] },
            },
          },
        ],
      },
      {
        label: 'w = sin x sin y sin z を、切らずに中まで見る（透かし）',
        view: { dims: 4, half: 3 },
        items: [
          {
            latex: 'w=\\sin x\\sin y\\sin z',
            options: {
              volumeLook: 'shells', hidden: { mode: 'volume', count: 4, colormap: 'turbo', opacity: 'bands', density: 0.5 },
              ranges: { w: ['-1', '1'] },
            },
          },
        ],
      },
      {
        label: 'w = sin x sin y sin z + cos(2x + y)/3 の最大値投影',
        view: { dims: 4, half: 3 },
        items: [
          {
            latex: 'w=\\sin x\\sin y\\sin z+\\frac{1}{3}\\cos(2x+y)',
            options: {
              hidden: { mode: 'volume', count: 4, colormap: 'turbo', opacity: 'high', density: 0.5, blend: 'max' },
              ranges: { w: ['-1.3', '1.3'] },
            },
          },
        ],
      },
      {
        label: 'ジャイロイドの F をぼやけた面で（F の値の霧）',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0',
            options: {
              hidden: { mode: 'field', count: 3, colormap: 'shade', opacity: 'zero', density: 0.6 },
            },
          },
        ],
      },
      {
        label: '(x + iy)³ − z² = 1/2 の F = 0 を管で（複素数の F の値の霧。色は偏角）',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: '\\left(x+iy\\right)^3-z^2=\\frac{1}{2}',
            options: {
              hidden: { mode: 'field', count: 3, colormap: 'shade', opacity: 'zero', density: 0.6 },
            },
          },
        ],
      },
      {
        label: 'w = sin(x + iy) + z の最小値投影（|w| が小さい所。色は偏角）',
        view: { dims: 4, half: 3 },
        items: [
          {
            latex: 'w=\\sin\\left(x+iy\\right)+z',
            options: {
              hidden: { mode: 'volume', count: 3, colormap: 'turbo', opacity: 'low', density: 0.5, blend: 'min' },
              ranges: { w: ['-1', '1'] },
            },
          },
        ],
      },
      {
        label: 'w = sin x + cos y + z の断面の塗り分け',
        view: { dims: 4, half: 3 },
        items: [
          {
            latex: 'w=\\sin x+\\cos y+z',
            options: {
              opacity: 0.6,
              hidden: { mode: 'planes', count: 2, colormap: 'turbo', opacity: 'flat', density: 0.5 },
              ranges: { w: ['-3', '3'] },
            },
          },
        ],
      },
      {
        label: 'クリフォードトーラス',
        dims: 4,
        items: [
          {
            latex: '\\left(2\\cos u,2\\sin u,\\cos v,\\sin v\\right)',
            options: { color: '#6042a6', opacity: 0.6 },
          },
        ],
      },
      {
        label: '正八胞体（4次元の立方体）の回転',
        // 辺 32 本: (t₁, t₂, t₃, t₄) を「辺だけ描く」で、1つの媒介変数だけを動かした線（残りは ±1）にする
        items: [
          {
            latex: '\\left(t_1,t_2,t_3,t_4\\right)',
            options: {
              color: '#2d70b3',
              lineWidth: 2.5,
              edges: true,
              ranges: Object.fromEntries([1, 2, 3, 4].map((k) => [`t${k}`, ['-1', '1'] as [string, string]])),
            },
          },
        ],
        view: { dims: 4, rotation: { [XW]: 20, [YZ]: 20 }, perspective: 40, half: 2.5, play: XW },
      },
      // ---- 文書 23 の ST16: 4 次元の図形を w の断面で（w の値は ▶ で動かして開く。範囲は view.sliceRange） ----
      {
        label: '単位の 3 次元球面 x² + y² + z² + w² = 1 を w で切る — ▶ で w が −1.2 → 1.2。切り口は半径 √(1 − w²) の球で、w = ±1 で 1 点に縮み、その外では何も無い',
        view: { dims: 4, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: 'x^2+y^2+z^2+w^2=1', options: { color: '#2d70b3', opacity: 0.85 } }],
      },
      {
        label: '4 次元の単体（x, y, z, w ≥ 0 と x + y + z + w ≤ 1 の連立）— w で切ると四面体 x + y + z ≤ 1 − w。▶ で w が 0 から 1 へ進むと縮んで 1 点になり、w < 0 と w > 1 では空（斜めの面が手前に来るよう xy を −90° 回してある）',
        view: { dims: 4, rotation: { 0: -90 }, half: 1.2, playSlice: 3, sliceRange: [-0.1, 1.1] },
        items: [
          {
            latex: String.raw`\begin{cases} x \ge 0 \\ y \ge 0 \\ z \ge 0 \\ w \ge 0 \\ x + y + z + w \le 1 \end{cases}`,
            options: { color: '#fa7e19', opacity: 0.8 },
          },
        ],
      },
      {
        label: '正十六胞体（4 つの座標の絶対値の和が 2）— w で切ると、x, y, z の絶対値の和が 2 − |w| の正八面体。▶ で w を動かすと大きさだけが変わり、|w| = 2 で 1 点',
        view: { dims: 4, half: 2.5, playSlice: 3, sliceRange: [-2.4, 2.4] },
        items: [{ latex: '|x| + |y| + |z| + |w| = 2', options: { color: '#6042a6', opacity: 0.85 } }],
      },
      {
        label: '正八胞体（座標の絶対値の最大が 1。4 次元の立方体）を長い対角線に垂直に切る — ▶ で切る位置を動かすと、頂点の近くでは正四面体、真ん中では正八面体',
        view: { dims: 4, rotation: { [XW]: 30, [YW]: 35.26, [ZW]: 45 }, perspective: 0, half: 2.2, playSlice: 3, sliceRange: [-2.1, 2.1] },
        items: [{ latex: String.raw`\max(|x|, |y|, |z|, |w|) = 1`, options: { color: '#2d70b3', opacity: 0.85 } }],
      },
      {
        label: 'デュオシリンダーの境界 max(x² + y², z² + w²) = 1 — w で切ると半径 1・高さ 2√(1 − w²) の円柱。▶ で平たくなり、|w| = 1 で円板',
        view: { dims: 4, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: String.raw`\max(x^2+y^2, z^2+w^2) = 1`, options: { color: '#fa7e19', opacity: 0.85 } }],
      },
      {
        label: '4 次元の錐 x² + y² − z² − w² = 0 — w で切ると一葉双曲面 x² + y² − z² = w²。▶ で w が 0 を通る時だけ、くびれが閉じて円錐になる',
        view: { dims: 4, half: 3, playSlice: 3, sliceRange: [-2, 2] },
        items: [{ latex: 'x^2 + y^2 - z^2 - w^2 = 0', options: { color: '#388c46', opacity: 0.85 } }],
      },
      {
        label: 'クリフォードトーラスを連立の式で（x² + y² = 1 と z² + w² = 1）— w で切ると高さ z = ±√(1 − w²) の 2 つの円。▶ で寄って |w| = 1 で重なり、その外で消える',
        view: { dims: 4, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: String.raw`\begin{cases} x^2 + y^2 = 1 \\ z^2 + w^2 = 1 \end{cases}`, options: { color: '#c74440', lineWidth: 4 } }],
      },
      {
        label: 'クリフォードトーラスを媒介変数で (cos t₁, sin t₁, cos t₂, sin t₂)（2 つの単位円の積）— 4 次元の遠近で 3 次元に写すと輪に見え、xw を回すと輪が傾きながら厚みを変える',
        view: { dims: 4, rotation: { [YZ]: 20 }, perspective: 30, half: 2, play: XW },
        items: [
          {
            latex: String.raw`(\cos t_1, \sin t_1, \cos t_2, \sin t_2)`,
            options: { color: '#6042a6', opacity: 0.7, grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 16, w: 16, width: 1 }, ranges: { t1: TWO_PI, t2: TWO_PI } },
          },
        ],
      },
      {
        label: '重なって見える 2 つの輪 — w だけが a と −a で違う。左の透視では大きさが分かれ、右の「透視なし」ではぴったり重なる（a を動かす）',
        view: { dims: 4, half: 3 },
        beside: { n: 4, compare: { v: 1, with: 'look' } },
        items: [
          { latex: 'a=2', param: 'a', options: { slider: { min: 0, max: 3, step: 0.1, stepExpr: '0.1', complex: false, stack: false } } },
          { latex: String.raw`\left(2\cos t,2\sin t,\sin 2t,a\right)`, options: { color: '#c74440', lineWidth: 4, ranges: { t: TWO_PI } } },
          { latex: String.raw`\left(2\cos t,2\sin t,\sin 2t,-a\right)`, options: { color: '#2d70b3', lineWidth: 4, ranges: { t: TWO_PI } } },
        ],
      },
    ],
  },
  {
    field: '高次元',
    title: '多次元の図形・関数',
    samples: [
      {
        label: 'クラインの壺（4次元では自分と交わらない）',
        items: [
          {
            latex:
              '\\left(\\left(2+\\cos v\\right)\\cos u,\\left(2+\\cos v\\right)\\sin u,\\sin v\\cos\\frac{u}{2},\\sin v\\sin\\frac{u}{2}\\right)',
            options: { color: '#1a9ea0', opacity: 0.75, grid: { enabled: true, x: 1, y: 1, z: 0, u: 24, v: 12, w: 12, width: 1 } },
          },
        ],
        view: { dims: 4, rotation: { [ZW]: 0, [YZ]: 25 }, perspective: 30, half: 4, play: ZW },
      },
      {
        label: 'ホップのトーラス（3次元球面 S³ の中の入れ子のトーラス）',
        // S³ の点 (cos a·e^{iu}, sin a·e^{iv})。a を変えると、S³ を埋めつくすトーラスの族になる
        items: [
          ['0.35', '#c74440'],
          ['0.785', '#388c46'],
          ['1.2', '#2d70b3'],
        ].map(([a, color]) => ({
          latex: `\\left(\\cos\\left(${a}\\right)\\cos u,\\cos\\left(${a}\\right)\\sin u,\\sin\\left(${a}\\right)\\cos v,\\sin\\left(${a}\\right)\\sin v\\right)`,
          options: { color, opacity: 0.6, grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 16, w: 16, width: 1 } },
        })),
        view: { dims: 4, rotation: { [XW]: 0, [YZ]: 20 }, perspective: 55, half: 2.2, play: XW },
      },
      {
        label: 'リーマン面 √z（複素関数 z = w² のグラフ。4次元の曲面）',
        // w = u + iv として (Re w², Im w², Re w, Im w)。3次元では自分と交わって見えるが、4次元では交わらない
        items: [
          {
            latex: '\\left(u^2-v^2,2uv,u,v\\right)',
            options: {
              color: '#6042a6',
              opacity: 0.8,
              grid: { enabled: true, x: 1, y: 1, z: 0, u: 12, v: 12, w: 12, width: 1 },
              ranges: { u: ['-1.5', '1.5'], v: ['-1.5', '1.5'] },
            },
          },
        ],
        view: { dims: 4, rotation: { [ZW]: 0, [YZ]: 15 }, perspective: 0, half: 2.5, play: ZW },
      },
      {
        label: 'フェルマー曲面 z₁³ + z₂³ = 1（カラビ・ヤウ多様体の絵でおなじみの形。9 枚）',
        // z₁ = e^{2πik₁/3} cos(u + iv)^{2/3}, z₂ = e^{2πik₂/3} sin(u + iv)^{2/3} の (Re z₁, Re z₂, Im z₁, Im z₂)。
        // k₁, k₂ = 0, 1, 2 の 9 枚で1つの曲面になる
        items: [0, 1, 2].flatMap((k1) =>
          [0, 1, 2].map((k2) => {
            const phase = (k: number) => (k === 0 ? '' : `e^{\\frac{${2 * k}\\pi i}{3}}`)
            const z1 = `${phase(k1)}\\left(\\cos\\left(u+iv\\right)\\right)^{\\frac{2}{3}}`
            const z2 = `${phase(k2)}\\left(\\sin\\left(u+iv\\right)\\right)^{\\frac{2}{3}}`
            const re = (z: string) => `\\operatorname{Re}\\left(${z}\\right)`
            const im = (z: string) => `\\operatorname{Im}\\left(${z}\\right)`
            return {
              latex: `\\left(${re(z1)},${re(z2)},${im(z1)},${im(z2)}\\right)`,
              options: {
                color: ['#c74440', '#fa7e19', '#388c46', '#1a9ea0', '#2d70b3', '#6042a6', '#c74440', '#fa7e19', '#388c46'][(k1 * 3 + k2 * 4) % 9],
                grid: { enabled: true, x: 1, y: 1, z: 0, u: 8, v: 8, w: 8, width: 1 },
                ranges: { u: ['0', '\\frac{\\pi}{2}'], v: ['-1', '1'] } as Record<string, [string, string]>,
              },
            }
          }),
        ),
        view: { dims: 4, rotation: { [ZW]: 35, [YZ]: 20 }, perspective: 0, half: 2, play: ZW },
      },
      {
        label: '3変数の関数 w = sin x + sin y + sin z の等値面（w を動かす）',
        dims: 4,
        items: [{ latex: 'w=\\sin x+\\sin y+\\sin z', options: { color: '#fa7e19' } }],
      },
      {
        label: '5次元の超球の断面（w と w₂ を動かす）',
        dims: 5,
        items: [{ latex: 'x^2+y^2+z^2+w^2+w_2^2=9', options: { color: '#2d70b3' } }],
      },
      // ---- 文書 23 の ST16 ----
      {
        label: 'ホップ・ファイブレーションのトーラス（S³ を立体射影）— 格子の v が一定の線がホップの繊維の円で、どの 2 本も 1 回ずつ絡む。a を ▶ で動かすと、a が小さい時の穴の細い大きな輪から、a → π/2 で単位円に沿った細い輪へ縮む',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=0.785', param: 'a', options: { slider: { min: 0.3, max: 1.45, complex: false, stack: false } } },
          {
            latex: String.raw`\left( \frac{\cos(u + v)\sin a}{1 - \sin(u - v)\cos a}, \frac{\sin(u + v)\sin a}{1 - \sin(u - v)\cos a}, \frac{\cos(u - v)\cos a}{1 - \sin(u - v)\cos a} \right)`,
            options: { color: '#1a9ea0', opacity: 0.8, grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 16, w: 16, width: 1 }, ranges: { u: TWO_PI, v: TWO_PI } },
          },
        ],
        play: 'a',
      },
      {
        label: 'z ↦ z² のグラフ (u, v, u² − v², 2uv)（ℂ² の中の曲面）— zw を回すと、3 次元の影の高さが実部の鞍 u² − v² から虚部の鞍 2uv へ移る',
        view: { dims: 4, rotation: { [YZ]: 0 }, perspective: 0, half: 2.5, play: ZW },
        items: [
          {
            latex: String.raw`(u, v, u^2 - v^2, 2 u v)`,
            options: { color: '#c74440', opacity: 0.8, grid: { enabled: true, x: 1, y: 1, z: 0, u: 12, v: 12, w: 12, width: 1 }, ranges: { u: ['-1.5', '1.5'], v: ['-1.5', '1.5'] } },
          },
        ],
      },
      {
        label: 'SU(2) を |x + iw|² + |y + iw₂|² = 1 で（5 次元。z を使わない）— 切り口は円柱 x² + y² = 1 − w² − w₂²。▶ で w を動かすと細くなって消える',
        view: { dims: 5, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: '|x + iw|^2 + |y + iw_2|^2 = 1', options: { color: '#388c46', opacity: 0.85 } }],
      },
      {
        label: '6 次元のフェルマー型 (x + iw)³ + (y + iw₂)³ + (z + iw₃)³ = 1 — 切り口は実部と虚部がともに 0 の曲線。w ≠ 0 では虚部が 0 の所が 2 枚の平面 x = ±w/√3 なので曲線は 2 本で、▶ で w を動かすと寄ったり離れたりする',
        view: { dims: 6, half: 3, playSlice: 3, sliceRange: [-1, 1] },
        items: [{ latex: '(x + iw)^3 + (y + iw_2)^3 + (z + iw_3)^3 = 1', options: { color: '#6042a6', opacity: 0.85 } }],
      },
      // ---- 多変数関数の定義の行の見方（文書 44 の CN11） ----
      {
        label: '4 変数の関数の、値が c の面 — w と c のつまみを動かすと、面が 2 枚に割れたり、1 枚につながったりする',
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: String.raw`f\left(x,y,z,w\right)=x^2+y^2-z^2+w`,
            options: { color: '#2d70b3', opacity: 0.85, multiRow: { view: 'level', c: [2], at: [1], part: 0 } },
          },
        ],
      },
      {
        label: '2 つの数を返す関数を、両方とも決める — 残る点は 1 本の線。成分 1 か成分 2 だけを決めると、線をふくむ面になる',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`F\left(x,y,z\right)=\left(x^2+y^2,x+y+z\right)`,
            options: { color: '#c74440', lineWidth: 5, multiRow: { view: 'curve', c: [4, 0], at: [], part: 0 } },
          },
        ],
      },
      {
        label: '交わって見える 8 の字 — 4 つ目の成分を色にすると、真ん中で重なる 2 点の色が違う。4 次元では触れていない',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`p\left(t\right)=\left(\frac{3\sin t}{2},\sin2t,\frac{\cos2t}{5},\cos t\right)`,
            options: { lineWidth: 6, multiRow: { view: 'path', c: [], at: [], part: 3 } },
          },
        ],
      },
    ],
  },
  {
    field: '高次元',
    title: '多変数（媒介変数4つ以上）',
    samples: [
      {
        label: '4次元の立方体の面 24 枚 (t₁, t₂, t₃, t₄) の回転',
        items: [cube(4, '#2d70b3', 0.3)],
        view: { dims: 4, rotation: { [XW]: 20, [YZ]: 20 }, perspective: 40, half: 2.5, play: XW },
      },
      {
        label: '4次元の立方体の影（外側の境界。xw を回す）',
        items: [{ ...cube(4, '#2d70b3', 0.45), options: { ...cube(4, '#2d70b3', 0.45).options, apparent: 'outline' } }],
        view: { dims: 4, rotation: { [XW]: 20 }, perspective: 0, half: 2.5, play: XW },
      },
      {
        label: '4 次元の立方体を xw で 20° 回した影（上）と断面 w = 0（下）— 同じ立方体でも幅が違う: 影の x の半幅は cos 20° + sin 20° ≈ 1.28、断面は 1/cos 20° ≈ 1.06。▶ で回すと、0° と 45° でだけ同じ幅になる',
        // z をずらして上下に並べる（xw の回転で z は動かないので、並びは崩れない）
        items: [
          {
            latex: '\\left(t_1,t_2,t_3+1.4,t_4\\right)',
            options: { ...cube(4, '#2d70b3', 0.6).options, apparent: 'outline' },
          },
          { latex: String.raw`\max(|x|,|y|,|z+1.4|,|w|)=1`, options: { color: '#fa7e19', opacity: 0.85 } },
        ],
        view: { dims: 4, rotation: { [XW]: 20 }, perspective: 0, half: 2.6 },
      },
      {
        label: '5 次元の球と多面体を番号の座標で — |x₁|ᵖ + … + |x₅|ᵖ = 1 の切り口。p = 1 で正軸体、p = 2 で球、p が大きいと立方体に近づく（p の ▶ と、w・w₂ のスライダーで動かす）',
        items: [
          { latex: String.raw`x\in\mathbb{R}^5` },
          { latex: 'p=2', param: 'p', options: { slider: { min: 1, max: 8, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
          { latex: String.raw`\sum_{j=1}^{5}|x_j|^p=1`, options: { color: '#388c46', opacity: 0.85 } },
        ],
        view: { dims: 5, half: 1.4 },
      },
      {
        label: '影の 1 点の上に、値は何個ある？ — 式の下の「断面」を押して左の影をつつくと、その上にある w が並ぶ。真ん中は 3 個、少し外は 4 個、ふちの外は 0 個。▶ で切る場所を変えると、球がふくらんでは縮む',
        items: [{ latex: 'x^2+y^2+z^2+\\left(w^2-1\\right)^2=1', options: { color: '#2d70b3', opacity: 0.85 } }],
        view: { dims: 4, half: 1.6, playSlice: 3, sliceRange: [-1.5, 1.5] },
      },
      ...COMPLEX_SOURCES,
      {
        label: '同じ w = z² − 1 を、実数と複素数で読みくらべる — (x, y, z, w) ∈ ℝ⁴ と決めた行の下では 2 枚の板（赤）、(z, w) ∈ ℂ² と決めた行の下では 2 本の放物線（紫）。上の 1 行が変わるだけで、式の意味が変わる',
        openFolder: true,
        items: [
          { latex: String.raw`\left(x,y,z,w\right)\in\mathbb{R}^4` },
          { latex: 'w=z^2-1', options: { color: '#c74440', opacity: 0.35 } },
          { latex: String.raw`\left(z,w\right)\in\mathbb{C}^2` },
          { latex: 'w=z^2-1', options: { color: '#6042a6', lineWidth: 5 } },
        ],
        view: { dims: 4, half: 3 },
      },
      {
        label: 'いきなり現れて、いきなり消える球 — x² + y² + z² ≤ 1 と w² ≤ 1 を両方満たす所。▶ で w を動かすと、−1 から 1 の間はずっと同じ大きさで、出た瞬間に何もなくなる',
        items: [{ latex: String.raw`x^2+y^2+z^2\le1,\ w^2\le1`, options: { color: '#388c46' } }],
        view: { dims: 4, half: 1.6, playSlice: 3, sliceRange: [-1.6, 1.6] },
      },
      {
        label: '進むほど広くなるらせん階段 — 曲面の下に、u と v の範囲を 1 行ずつ書く。v の端を u/4 にすると、階段の幅が回るほど広がる（a を ▶ で上へ伸びる）',
        openFolder: true,
        items: [
          { latex: 'a=9', param: 'a', options: { slider: { min: 0.5, max: 12.5, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
          { latex: String.raw`P\left(u,v\right)=\left(v\cos u,v\sin u,\frac{u}{4}\right)`, options: { color: '#fa7e19' } },
          { latex: String.raw`0\le u\le a` },
          { latex: String.raw`0\le v\le\frac{u}{4}` },
        ],
        view: { dims: 3, half: 3.4 },
        play: 'a',
      },
      {
        label: '2 つの複素数の座標で見る曲線 w² = z³ − a z — 1 行目の (z, w) ∈ ℂ² で、z と w を複素数と決める。曲線は 4 つの実の座標の中の面で、見えているのは Im w を止めた切り口の線。球 |z|² + |w|² = R² と一緒に切っている（a・R の ▶ と、次元の設定の w = Im w のスライダーで動かす）',
        items: [
          { latex: String.raw`\left(z,w\right)\in\mathbb{C}^2` },
          { latex: 'a=1', param: 'a', options: { slider: { min: -2, max: 2, complex: false, stack: false, step: 0.02, stepExpr: '0.02' } } },
          { latex: 'R=1.6', param: 'R', options: { slider: { min: 0.4, max: 2, complex: false, stack: false, step: 0.02, stepExpr: '0.02' } } },
          { latex: 'w^2=z^3-az', options: { color: '#c74440', lineWidth: 4 } },
          { latex: String.raw`\left|z\right|^2+\left|w\right|^2=R^2`, options: { color: '#2d70b3', opacity: 0.3 } },
        ],
        view: { dims: 4, half: 2.2 },
      },
      {
        label: 'デュオシリンダーの影（w の向きに写すと円柱）',
        // 外側の境界で描くと、回転なしの影は円柱（r ≤ 1・|z| ≤ 1）の表面だけ。内側の面は無い
        items: [
          {
            latex: '\\left(t_3\\cos t_1,t_3\\sin t_1,t_4\\cos t_2,t_4\\sin t_2\\right)',
            options: {
              color: '#fa7e19',
              opacity: 0.45,
              solidSeen: true,
              apparent: 'outline',
              ranges: { t1: TWO_PI, t2: TWO_PI, t3: ['0', '1'], t4: ['0', '1'] },
            },
          },
        ],
        view: { dims: 4, rotation: {}, perspective: 0, half: 2, play: XW },
      },
      {
        label: '4次元の立方体の断面（w を動かす）',
        // w のスライダーで切った立体（xw 45° なので w = 0 で x の半幅 √2）。w の ▶ は利用者が押す（今のサンプルと同じ）
        items: [{ ...cube(4, '#2d70b3', 0.45), options: { ...cube(4, '#2d70b3', 0.45).options, apparent: 'section' } }],
        view: { dims: 4, rotation: { [XW]: 45 }, perspective: 0, half: 2.5 },
      },
      {
        label: '5次元の立方体の面 80 枚 (t₁, …, t₅) の回転',
        items: [cube(5, '#6042a6', 0.2)],
        view: { dims: 5, rotation: { [XW]: 20, [YZ]: 20, [YW2]: 35 }, perspective: 40, half: 3.5, play: XW },
      },
      {
        label: 'デュオシリンダー（円板 × 円板。半径2つと角度2つ）',
        // (t₃ e^{i t₁}, t₄ e^{i t₂}): 2つの円板の直積。表面は2つの「中身の詰まったトーラス」でできている
        items: [
          {
            latex: '\\left(t_3\\cos t_1,t_3\\sin t_1,t_4\\cos t_2,t_4\\sin t_2\\right)',
            options: {
              color: '#fa7e19',
              opacity: 0.35,
              solidSeen: true,
              grid: { enabled: true, x: 1, y: 1, z: 0, u: 8, v: 8, w: 8, width: 1 },
              ranges: { t1: TWO_PI, t2: TWO_PI, t3: ['0', '1'], t4: ['0', '1'] },
            },
          },
        ],
        view: { dims: 4, rotation: { [XW]: 30, [YZ]: 25 }, perspective: 50, half: 2, play: XW },
      },
      {
        label: '4次元の球の中身（半径 t₁ と3つの角度）',
        dims: 4,
        items: [
          {
            latex:
              '\\left(t_1\\sin t_2\\sin t_3\\cos t_4,t_1\\sin t_2\\sin t_3\\sin t_4,t_1\\sin t_2\\cos t_3,t_1\\cos t_2\\right)',
            options: {
              color: '#388c46',
              opacity: 0.4,
              layers: 2,
              grid: { enabled: true, x: 1, y: 1, z: 0, u: 6, v: 6, w: 6, width: 1 },
              ranges: { t1: ['0', '2'], t2: ['0', '\\pi'], t3: ['0', '\\pi'], t4: TWO_PI },
            },
          },
        ],
      },
    ],
  },
  {
    field: '幾何と位相',
    title: '極小曲面',
    samples: [
      {
        label: 'エンネパー（閉じた式の格子の線と、weierstrass(2, z) の面が重なる）',
        items: [
          {
            latex: '\\operatorname{weierstrass}\\left(2,z\\right)',
            options: { color: '#2d70b3', curvature: 'mean', ranges: { t: TWO_PI, u: ['-1.5', '1.5'], v: ['-1.5', '1.5'] } },
          },
          {
            latex: '\\left(u-\\frac{u^3}{3}+uv^2,v-\\frac{v^3}{3}+vu^2,u^2-v^2\\right)',
            options: {
              color: '#333333',
              opacity: 0,
              grid: { enabled: true, x: 1, y: 1, z: 0, u: 12, v: 12, w: 12, width: 1.5 },
              ranges: { t: TWO_PI, u: ['-1.5', '1.5'], v: ['-1.5', '1.5'] },
            },
          },
        ],
        view: { dims: 3, half: 5 },
      },
      {
        label: 'カテノイド（f = 1/z², g = z。極の格子）',
        items: [
          {
            latex: '\\operatorname{weierstrass}\\left(\\frac{1}{z^2},z\\right)',
            options: { color: '#1a9ea0', curvature: 'mean', weierstrassPolar: true, ranges: { t: TWO_PI, u: ['0.2', '5'], v: TWO_PI } },
          },
        ],
        view: { dims: 3, half: 3 },
      },
      {
        label: 'ヘリコイド（f = i/z², g = z。2 周）',
        items: [
          {
            latex: '\\operatorname{weierstrass}\\left(\\frac{i}{z^2},z\\right)',
            options: { color: '#6042a6', curvature: 'mean', weierstrassPolar: true, ranges: { t: TWO_PI, u: ['0.2', '5'], v: ['-2\\pi', '2\\pi'] } },
          },
        ],
        view: { dims: 3, half: 7 },
      },
      {
        label: '同伴族（f = e^{iα}/z²。α を ▶ でカテノイドからヘリコイドへ）',
        play: 'alpha',
        openFolder: true,
        items: [
          { latex: '\\alpha=0', param: 'alpha', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false } } },
          {
            latex: '\\operatorname{weierstrass}\\left(\\frac{e^{i\\alpha}}{z^2},z\\right)',
            options: { color: '#c74440', curvature: 'mean', weierstrassPolar: true, ranges: { t: TWO_PI, u: ['0.2', '5'], v: TWO_PI } },
          },
        ],
        view: { dims: 3, half: 4 },
      },
      {
        label: 'シェルクの曲面を平均曲率で塗る（陰関数 e^z cos y = cos x。どこも 0 なので 1 色）',
        items: [{ latex: 'e^z\\cos y=\\cos x', options: { color: '#388c46', curvature: 'mean' } }],
        view: { dims: 3, half: 4.5 },
      },
      {
        label: 'ヘネベルク（f = 2 − 2z⁻⁴, g = z。0.5 ≤ |z| ≤ 1 の部分。極の格子）',
        items: [
          {
            latex: '\\operatorname{weierstrass}\\left(2-2z^{-4},z\\right)',
            options: { color: '#b5651d', curvature: 'mean', weierstrassPolar: true, ranges: { t: TWO_PI, u: ['0.5', '1'], v: TWO_PI } },
          },
        ],
        view: { dims: 3, half: 7 },
      },
      // ---- 文書 23 の ST12 で足した例: 閉じた式の極小曲面と、比べるためのガウス曲率が負で一定の面 ----
      {
        label: '同伴族を閉じた式で（a = 0 がカテノイド、a = π/2 がヘリコイド。ガウス曲率の色が、曲げている間も面の同じ点で変わらない = 長さを変えない曲げ。a を ▶）',
        play: 'a',
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=0', param: 'a', options: { slider: { min: 0, max: 1.5708, complex: false, stack: false } } },
          {
            latex: String.raw`(\cos a\cosh v\cos u+\sin a\sinh v\sin u,\cos a\cosh v\sin u-\sin a\sinh v\cos u,\cos a\,v+\sin a\,u)`,
            options: { color: '#c74440', curvature: 'gauss', ranges: { u: ['-\\pi', '\\pi'], v: ['-1.2', '1.2'] } },
          },
        ],
      },
      {
        label: 'ヘリコイド (v cos u, v sin u, u)（u を止めた格子の線はまっすぐな線分。直線を回しながら持ち上げた面）',
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: String.raw`(v\cos u,v\sin u,u)`,
            options: { color: '#6042a6', grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 8, w: 8, width: 1.5 }, ranges: { u: ['-2\\pi', '2\\pi'], v: ['-2', '2'] } },
          },
        ],
      },
      {
        label: 'エンネパー曲面をガウス曲率で塗る（原点がいちばん強く曲がり、外へ行くほど平らに近づく）',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`(u-u^3/3+uv^2,v-v^3/3+u^2v,u^2-v^2)`,
            options: { color: '#2d70b3', curvature: 'gauss', ranges: { u: ['-1.6', '1.6'], v: ['-1.6', '1.6'] } },
          },
        ],
      },
      {
        label: 'ヘネベルク曲面を閉じた式で（|u| ≤ 0.9 の全体。自分と交わりながら広がる極小曲面）',
        view: { dims: 3, half: 6 },
        items: [
          {
            latex: String.raw`(2\sinh u\cos v-2\sinh(3u)\cos(3v)/3,2\sinh u\sin v-2\sinh(3u)\sin(3v)/3,2\cosh(2u)\cos(2v))`,
            options: { color: '#b5651d', opacity: 0.9, ranges: { u: ['-0.9', '0.9'], v: TWO_PI } },
          },
        ],
      },
      {
        label: 'カタランの極小曲面（v = 0 の赤い線はサイクロイドで、面の上の測地線になっている）',
        view: { dims: 3, half: 7 },
        items: [
          {
            latex: String.raw`(u-\sin u\cosh v,1-\cos u\cosh v,4\sin(u/2)\sinh(v/2))`,
            options: { color: '#1a9ea0', opacity: 0.85, ranges: { u: ['-2\\pi', '2\\pi'], v: ['-1', '1'] } },
          },
          { latex: String.raw`\left(t-\sin t,1-\cos t,0\right)`, options: { color: '#c74440', lineWidth: 4, ranges: { t: ['-2\\pi', '2\\pi'] } } },
        ],
      },
      {
        label: '擬球 (cos u / cosh v, sin u / cosh v, v − tanh v)（トラクトリクスを回した面。ガウス曲率がどこも −1 で、塗ると 1 色）',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`(\cos u/\cosh v,\sin u/\cosh v,v-\tanh v)`,
            options: { color: '#1a9ea0', curvature: 'gauss', ranges: { u: TWO_PI, v: ['0.02', '4'] } },
          },
        ],
      },
      {
        label: 'ディニの曲面をガウス曲率で塗る（擬球をねじって伸ばしても、曲率は −1/(1 + 0.2²) で一定の 1 色）',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`(\cos u\sin v,\sin u\sin v,\cos v+\ln(\tan(v/2))+0.2u)`,
            options: { color: '#388c46', curvature: 'gauss', ranges: { u: ['0', '4\\pi'], v: ['0.03', '1.5'] } },
          },
        ],
      },
      {
        label: 'クエンの曲面（ガウス曲率が −1 で一定の面の 1 つ。花びらのように広がり、塗ると 1 色）',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`(\frac{2\cosh v(\cos u+u\sin u)}{\cosh^2v+u^2},\frac{2\cosh v(\sin u-u\cos u)}{\cosh^2v+u^2},v-\frac{2\sinh v\cosh v}{\cosh^2v+u^2})`,
            options: { color: '#6042a6', curvature: 'gauss', ranges: { u: ['-7', '7'], v: ['-3', '3'] } },
          },
        ],
      },
    ],
  },
  {
    field: '幾何と位相',
    title: '位相幾何',
    samples: [
      {
        label: '正方形 → 円柱 → トーラス（s で貼る。辺 a・b を同じ向きに）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: gluedTorus(), options: surfaceStyle('#6042a6', { u: TWO_PI, v: TWO_PI }) },
          ...edgeDiagram([{ letter: 'a' }, { letter: 'b' }, { letter: 'a' }, { letter: 'b' }]),
          surfaceRow('aba^{-1}b^{-1}'),
        ],
        view: { dims: 3, half: 5 },
      },
      {
        label: '正方形 → メビウスの帯（向かい合う辺を逆向きに貼る）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: gluedMoebius(), options: surfaceStyle('#1a9ea0', { u: TWO_PI, v: ['-0.7', '0.7'] }) },
          ...edgeDiagram([{ letter: 'a' }, {}, { letter: 'a', dir: -1 }, {}]),
        ],
        view: { dims: 3, half: 5 },
      },
      {
        label: '商 ℝ/ℤ → 円周（x − y ∈ ℤ の類の縞。区間 [0, 1] の両端 0 ~ 1 を貼ると円。類を 1 点に潰す = 貼り合わせる。s で貼る）',
        play: 's',
        openFolder: true,
        flat: true,
        items: [
          SLIDER_S,
          { latex: 'a=0.3', param: 'a', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          { latex: 'x\\sim y\\iff x-y\\in\\mathbb{Z}', options: { color: '#aaaaaa' } },
          { latex: '\\left[a\\right]_{\\sim}', options: { color: '#c74440', classPaint: true } },
          { latex: glueInterval('t'), options: { color: '#6042a6', lineWidth: 4, ranges: { t: ['0', '1'] } } },
          classPoint(glueInterval('0'), '#c74440'),
          classPoint(glueInterval('1'), '#c74440'),
        ],
        view: { dims: 3, half: 2 },
      },
      {
        label: '商 ℝ²/ℤ² → トーラス（(x, y) ~ (u, v) ⇔ x − u ∈ ℤ かつ y − v ∈ ℤ。左右の辺の点 2 つが同じ類で、貼ると 1 点。s で筒からトーラスへ）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: 'b=1.5', param: 'b', options: { slider: { min: 0, max: 6.28, complex: false, stack: false } } },
          { latex: gluedTorus(), options: surfaceStyle('#6042a6', { u: TWO_PI, v: TWO_PI }) },
          classPoint(gluedTorus('0', 'b'), '#c74440'),
          classPoint(gluedTorus('2\\pi', 'b'), '#c74440'),
          ...edgeDiagram([{ letter: 'a' }, { letter: 'b' }, { letter: 'a' }, { letter: 'b' }]),
        ],
        view: { dims: 3, half: 5 },
      },
      {
        label: '商 メビウスの帯（(x, y) ~ (x + 1, −y)。帯の左右の辺の点 (0, b) と (1, −b) が同じ類で、半回転ねじって貼ると 1 点）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: 'b=0.5', param: 'b', options: { slider: { min: -0.7, max: 0.7, complex: false, stack: false } } },
          { latex: gluedMoebius(), options: surfaceStyle('#1a9ea0', { u: TWO_PI, v: ['-0.7', '0.7'] }) },
          classPoint(gluedMoebius('0', 'b'), '#c74440'),
          classPoint(gluedMoebius('2\\pi', '-b'), '#c74440'),
          ...edgeDiagram([{ letter: 'a' }, {}, { letter: 'a', dir: -1 }, {}]),
        ],
        view: { dims: 3, half: 5 },
      },
      {
        label: '正方形 → クラインの壺（4次元。b は同じ向き、a は逆向き）',
        play: 's',
        openFolder: true,
        dims: 4,
        items: [
          SLIDER_S,
          { latex: gluedKlein4(), options: surfaceStyle('#1a9ea0', { u: TWO_PI, v: TWO_PI }) },
          ...edgeDiagram([{ letter: 'a' }, { letter: 'b' }, { letter: 'a', dir: -1 }, { letter: 'b' }]),
          surfaceRow('abab^{-1}'),
        ],
        view: { dims: 4, rotation: { [ZW]: 0, [YZ]: 25 }, perspective: 30, half: 5 },
      },
      {
        label: '正方形 → 8 の字型のクラインの壺（3次元では自分と交わる）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: gluedKlein8(), options: surfaceStyle('#388c46', { u: TWO_PI, v: TWO_PI }) },
          ...edgeDiagram([{ letter: 'a' }, { letter: 'b' }, { letter: 'a', dir: -1 }, { letter: 'b' }]),
          surfaceRow('abab^{-1}'),
        ],
        view: { dims: 3, half: 5 },
      },
      {
        label: '正方形 → 球（左右の辺を貼り、上下の辺を 1 点に縮める）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: gluedSphere(), options: surfaceStyle('#c74440', { u: TWO_PI, v: PI_RANGE }) },
          ...edgeDiagram([{}, { letter: 'a' }, {}, { letter: 'a' }]),
          surfaceRow('aa^{-1}'),
        ],
        view: { dims: 3, half: 5 },
      },
      ...(
        [
          ['射影平面: ローマ曲面（シュタイナー）', ROMAN, FLAT_PI, { u: PI_RANGE, v: PI_RANGE }, '#2d70b3'],
          ['射影平面: クロスキャップ', CROSS_CAP, FLAT_PI, { u: PI_RANGE, v: PI_RANGE }, '#6042a6'],
          ['射影平面: ボーイ曲面（アペリーの式）', BOY, FLAT_BOY, { u: HALF_PI, v: HALF_PI }, '#c74440'],
        ] as [string, string[], string[], Record<string, [string, string]>, string][]
      ).map(([label, model, flat, ranges, color]) => ({
        label: `${label}（左右の辺は 1 点に、上下の辺 a は逆向きに貼る）`,
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          { latex: straight(flat, model), options: surfaceStyle(color, ranges) },
          ...edgeDiagram([{ letter: 'a' }, {}, { letter: 'a', dir: -1 }, {}]),
          surfaceRow('aa'),
        ],
        view: { dims: 3, half: 5 },
      })),
      {
        label: '辺の貼り方の分類 surface(aba⁻¹b⁻¹cdc⁻¹d⁻¹)（穴 2 個のトーラス。標準の形も描く）',
        items: [surfaceRow('aba^{-1}b^{-1}cdc^{-1}d^{-1}', true)],
        view: { dims: 3, half: 3.5 },
      },
      {
        label: 'コーヒーカップ → トーラス（s を ▶。穴の数は変わらず χ = 0 のまま）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          ...cupToTorus(),
        ],
        view: { dims: 3, half: 2.5 },
      },
      {
        label: '球の裏返し（s を ▶。折り目も裂け目も無しに、青い表とオレンジの裏が入れ替わる）',
        play: 's',
        openFolder: true,
        items: sphereEversion(),
        view: { dims: 3, half: 2.9 },
      },
      {
        label: '球 → トーラス（s = 0.4 で中心に穴が開き、χ が 2 → 0）',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          {
            latex: '\\left(\\sqrt{x^2+y^2}-2s\\right)^2+z^2=\\left(1-0.5s\\right)^2',
            options: { color: '#2d70b3', opacity: 0.85, topology: true },
          },
        ],
        view: { dims: 3, half: 3 },
      },
      // ---- 文書 23 の ST12 で足した例: 高さの関数の停留点・特異点と、名前のある曲面を式で（結び目・絡み目は欄「結び目と絡み目」へ移した） ----
      {
        label: '猿の鞍 z = x³ − 3xy²（谷が 3 つ。原点は 2 次の項が無く det H = 0。crit は 3 次の項 r³ cos 3θ を見て、極値でないと答える）',
        view: { dims: 3, half: 1 },
        items: [
          { latex: String.raw`z = x^3 - 3 x y^2`, options: { color: '#b5651d', opacity: 0.85 } },
          { latex: String.raw`\operatorname{crit}\left(x^3-3xy^2\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'z = Re((x + iy)⁴)（谷が 4 つの鞍。高さ 0 の平面との交わりは原点で交わる 4 本の直線で、45° ごとに上と下が入れ替わる）',
        view: { dims: 3, half: 1 },
        items: [
          { latex: String.raw`z = \operatorname{Re}\left((x + iy)^4\right)`, options: { color: '#6042a6', opacity: 0.85 } },
          { latex: 'z=0', options: { color: '#888888', opacity: 0.3 } },
        ],
      },
      {
        label: '立てたトーラスの高さ z（平面 z = c を ▶ で動かす。c = ±2.6, ±1.4 の 4 回だけ切り口のつながり方が変わる = 停留点が 4 つ）',
        play: 'c',
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'c=0', param: 'c', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`(\sqrt{x^2+z^2} - 2)^2 + y^2 = 0.6^2`, options: { color: '#6042a6', opacity: 0.85 } },
          { latex: 'z=c', options: { color: '#c74440', opacity: 0.3 } },
        ],
      },
      {
        label: '立体射影の逆 — 平面の (u, v) を単位球へ送る（範囲 ±R を ▶ で広げると北極のまわりの穴が縮むが、ふさがらない。格子の線は ±5 の方眼の像で、北極に集まる）',
        play: 'R',
        openFolder: true,
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'R=0.5', param: 'R', options: { slider: { min: 0.2, max: 12, complex: false, stack: false } } },
          {
            latex: String.raw`\left( \frac{2u}{u^2+v^2+1}, \frac{2v}{u^2+v^2+1}, \frac{u^2+v^2-1}{u^2+v^2+1} \right)`,
            options: { color: '#2d70b3', opacity: 0.85, ranges: { u: ['-R', 'R'], v: ['-R', 'R'] } },
          },
          {
            latex: String.raw`(2u/(1+u^2+v^2),2v/(1+u^2+v^2),(u^2+v^2-1)/(1+u^2+v^2))`,
            options: {
              color: '#333333',
              opacity: 0,
              grid: { enabled: true, x: 1, y: 1, z: 0, u: 20, v: 20, w: 20, width: 1 },
              ranges: { u: ['-5', '5'], v: ['-5', '5'] },
            },
          },
        ],
      },
      {
        label: '尖り y² − x³ = 0 と、まわりの等高線 y² − x³ = c（c ≠ 0 ならなめらかな曲線で、c = 0 のときだけ原点が尖る。c を ▶）',
        flat: true,
        play: 'c',
        openFolder: true,
        view: { dims: 3, half: 2 },
        items: [
          { latex: 'c=0.3', param: 'c', options: { slider: { min: -1, max: 1, complex: false, stack: false } } },
          { latex: String.raw`y^2 - x^3 = 0`, options: { color: '#c74440', lineWidth: 3 } },
          { latex: String.raw`y^2-x^3=c`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '3 次の停留点 z = x³ + xy²（高さ 0 の平面との交わりは x = 0 の 1 本だけ）',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`z = x^3 + x y^2`, options: { color: '#1a9ea0', opacity: 0.85 } },
          { latex: 'z=0', options: { color: '#888888', opacity: 0.3 } },
        ],
      },
      {
        label: '3 次の停留点 z = x³ − xy²（高さ 0 の平面との交わりが x = 0 と y = ±x の 3 本）',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`z = x^3 - x y^2`, options: { color: '#2d70b3', opacity: 0.85 } },
          { latex: 'z=0', options: { color: '#888888', opacity: 0.3 } },
        ],
      },
      {
        label: 'E₆ 型の特異点 x³ + y⁴ + z² = 0（原点で面がつままれて尖る。x ≤ 0 の側にだけ広がる）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`x^3 + y^4 + z^2 = 0`, options: { color: '#fa7e19' } }],
      },
      {
        label: '穴 2 つの閉曲面を 1 本の多項式で ((x² + y²)² − x² + y²)² + z² = 0.04（⚙ 位相を調べると χ = −2）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`\left((x^2 + y^2)^2 - x^2 + y^2\right)^2 + z^2 = 0.04`, options: { color: '#388c46', topology: true } }],
      },
      {
        label: 'ベクトル場 F = (2xz, 2yz, z² − x² − y²) と単位球（球の上では F = 2z(x, y, z) − (0, 0, 1)。球に沿った成分は北極と南極だけで 0 になり、指数 1 ずつで和 2 = 球の χ）',
        view: { dims: 3, half: 1.6 },
        items: [
          { latex: String.raw`\bm{F}(x, y, z) = (2xz, 2yz, z^2 - x^2 - y^2)`, options: { color: '#2d70b3', field: { count: 6, unit: true } } },
          { latex: 'x^2+y^2+z^2=1', options: { color: '#888888', opacity: 0.6 } },
        ],
      },
      {
        label: 'メビウスの帯を式で（赤い縁をたどると 2 周で元に戻る 1 本の輪。⚙ 位相: χ = 0・縁 1 本・向き付け不可）',
        view: { dims: 3, half: 1.6 },
        items: [
          {
            latex: String.raw`((1+v\cos(u/2))\cos u,(1+v\cos(u/2))\sin u,v\sin(u/2))`,
            options: { color: '#1a9ea0', topology: true, ranges: { u: TWO_PI, v: ['-0.45', '0.45'] } },
          },
          {
            latex: String.raw`\left(\left(1+0.45\cos\frac{t}{2}\right)\cos t,\left(1+0.45\cos\frac{t}{2}\right)\sin t,0.45\sin\frac{t}{2}\right)`,
            options: { color: '#c74440', lineWidth: 4, ranges: { t: ['0', '4\\pi'] } },
          },
        ],
      },
      {
        label: '8 の字型のクラインの壺を式で（断面の 8 の字を半回転ねじりながら 1 周させる。⚙ 位相: χ = 0・縁 0 本・向き付け不可）',
        view: { dims: 3, half: 3.5 },
        items: [
          {
            latex: String.raw`((2+\cos(u/2)\sin v-\sin(u/2)\sin(2v))\cos u,(2+\cos(u/2)\sin v-\sin(u/2)\sin(2v))\sin u,\sin(u/2)\sin v+\cos(u/2)\sin(2v))`,
            options: { color: '#388c46', opacity: 0.85, topology: true, ranges: { u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: 'トーラスの中心の円の半径 a を縮める（a = 1 で真ん中の穴が 1 点に閉じ、a < 1 では内側が自分と交わる。a を ▶）',
        play: 'a',
        openFolder: true,
        view: { dims: 3, half: 3.5 },
        items: [
          { latex: 'a=1.3', param: 'a', options: { slider: { min: 0.3, max: 2.5, complex: false, stack: false } } },
          { latex: String.raw`((a+\cos v)\cos u,(a+\cos v)\sin u,\sin v)`, options: { color: '#fa7e19', opacity: 0.85, ranges: { u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: 'S³ の上の平らなトーラス (cos u, sin u, cos v, sin v)/√2（2 つの円の半径が等しい。x–w の回転を ▶）',
        dims: 4,
        items: [
          {
            latex: String.raw`(\cos u/\sqrt2,\sin u/\sqrt2,\cos v/\sqrt2,\sin v/\sqrt2)`,
            options: { color: '#6042a6', opacity: 0.7, ranges: { u: TWO_PI, v: TWO_PI } },
          },
        ],
        view: { dims: 4, rotation: { [YZ]: 25 }, perspective: 30, half: 1.2, play: XW },
      },
      ...FV16C_TOPOLOGY,
    ],
  },
  // 文書 23 の ST12: 欄「結び目と絡み目」（samples/knots.ts。欄「位相幾何」の結び目・絡み目 7 個を移した）
  GROUP_KNOTS,
  FOUR_CUT,
  HIDDEN_SOLUTIONS,
  WHOLE_SWEEPS,
  COMPLEX_SHADOWS,
  DECLARED, BUILT, PASSED,
  ANCHORS,
  NUMBERED,
  MEASURED,
  {
    field: '複素解析とフラクタル',
    title: '等角写像',
    samples: [
      {
        label: 'z² — 方眼を 2 乗で移す（原点で角が 2 倍。移行 s を ▶ で動かす）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [{ latex: 'z\\mapsto z^2', options: { color: '#2d70b3' } }],
      },
      {
        label: 'eᶻ — 帯が円環になる（極の格子の log z と並べる）',
        flat: true,
        view: { dims: 3, half: 8 },
        items: [
          { latex: 'z\\mapsto e^z', options: { color: '#2d70b3', ranges: { re: ['-2', '2'], im: ['-3', '3'] } } },
          { latex: 'z\\mapsto\\ln z', options: { color: '#c74440', conformal: { polar: true }, ranges: { r: ['0.2', '2'], theta: ['-3', '3'] } } },
        ],
      },
      {
        label: '1/z — 反転（極 z = 0 は白丸。像は無限遠）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [{ latex: 'z\\mapsto\\frac{1}{z}', options: { color: '#6042a6', ranges: { re: ['-2', '2'], im: ['-2', '2'] } } }],
      },
      {
        label: 'sin z — 帯が平面になる',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [{ latex: 'z\\mapsto\\sin z', options: { color: '#1a9ea0', ranges: { re: ['-1.5', '1.5'], im: ['-2', '2'] } } }],
      },
      {
        label: '√z — 負の実軸で枝が切れて線が切れる（切れずにつないだ形は、欄「リーマン面と複素数の曲線」）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: 'z\\mapsto\\sqrt{z}', options: { color: '#b5651d', ranges: { re: ['-2', '2'], im: ['-2', '2'] } } }],
      },
      {
        label: '円板の自己同型 (z − a)/(1 − āz)（a を複素平面で動かす。単位円は単位円のまま）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: -0.9, max: 0.9, complex: true, stack: false } } },
          { latex: 'z\\mapsto\\frac{z-a}{1-\\overline{a}z}', options: { color: '#2d70b3', ranges: { re: ['-1', '1'], im: ['-1', '1'] } } },
          { latex: 'x^2+y^2=1', options: { color: '#c74440' }, mapRow: 1 },
        ],
      },
      {
        label: 'ジューコフスキー変換 z + 1/z — 円が翼の形になる（円は点 1 を通る）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'z\\mapsto z+\\frac{1}{z}', options: { color: '#2d70b3', opacity: 0.35 } },
          { latex: '\\left(x+0.08\\right)^2+\\left(y-0.08\\right)^2=1.08^2+0.08^2', options: { color: '#c74440', lineWidth: 4 }, mapRow: 0 },
        ],
      },
      // 文書 23 の ST13
      {
        label: '単位円での反転 z ↦ z/|z|² — 原点を通る円 (x − 1)² + y² = 1（青）は直線 x = 1/2（灰色）に、反転の式で写した像（赤）も同じ直線',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: String.raw`\left(1+\cos t,\sin t\right)`, options: { color: '#2d70b3', lineWidth: 3 } },
          { latex: String.raw`\left(\frac{1+\cos t}{\left(1+\cos t\right)^2+\sin^2t},\frac{\sin t}{\left(1+\cos t\right)^2+\sin^2t}\right)`, options: { color: '#c74440', lineWidth: 4 } },
          { latex: String.raw`x=\frac12`, options: { color: '#9a9aa2', lineWidth: 1.5 } },
          { latex: 'x^2+y^2=1', options: { color: '#444444', lineWidth: 1, opacity: 0.5 } },
        ],
      },
    ],
  },
  {
    // 双曲幾何（文書 3 の Y3）。どれも 2D。描く行は境の円（上半平面では実軸）を自動では描かないので、境の行を入れる（2026-12-11 に利用者が決めた）
    field: '幾何と位相',
    title: '双曲幾何',
    samples: [
      {
        label: '円板の中の三角形（3 点をドラッグ。角の和は π より小さく、足りない分 π − (角の和) が面積）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [
          ...pointSliders('a', 0.5, 0.1, DISK_RANGE, DISK_RANGE),
          ...pointSliders('b', -0.4, 0.45, DISK_RANGE, DISK_RANGE),
          ...pointSliders('c', -0.1, -0.6, DISK_RANGE, DISK_RANGE),
          keepInDisk(['a', 'b', 'c']),
          RIM,
          { latex: `\\operatorname{hpolygon}\\left(${pt('a')},${pt('b')},${pt('c')}\\right)`, options: { color: '#2d70b3', lineWidth: 3 } },
          pointRow('a'),
          pointRow('b'),
          pointRow('c'),
          { latex: angleSum(pt('a'), pt('b'), pt('c')) },
          { latex: `\\pi-\\left(${angleSum(pt('a'), pt('b'), pt('c'))}\\right)` },
        ],
      },
      {
        label: '自己同型で動かす — T(z) = (z + s)/(1 + s̄z) は原点を s へ運び、距離と角を変えない（点 s をドラッグすると測地線の格子が測地線のまま流れる）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [
          ...pointSliders('s', 0.3, 0.2, DISK_RANGE, DISK_RANGE),
          keepInDisk(['s']),
          RIM,
          // 関数の名前は、ほかのサンプルと重ならない T・S にする（前に開いた例の隠れた f(x) = … があると、後の f(z) = … は定義にならず、
          // 測地線の行が前の f を使う。φ・ψ は座標の名前と重なって関数にできない）
          { latex: 'T\\left(z\\right)=\\frac{z+s_1+s_2i}{1+\\left(s_1-s_2i\\right)z}' },
          // S(t) は、実軸に点 t で直角に交わる測地線の上の点（虚軸の点 0.5i を、実軸に沿って t へ運んだ先）
          { latex: 'S\\left(t\\right)=\\frac{t+0.5i}{1+0.5ti}' },
          ...GRID_T.map((t) => ({
            latex: `\\operatorname{hline}\\left(T\\left(${t}\\right),T\\left(S\\left(${t}\\right)\\right)\\right)`,
            options: { color: '#2d70b3' },
          })),
          ...GRID_T.map((t) => ({
            latex: `\\operatorname{hline}\\left(T\\left(${t}i\\right),T\\left(iS\\left(${t}\\right)\\right)\\right)`,
            options: { color: '#c74440' },
          })),
          pointRow('s', '#000000'),
        ],
      },
      tilingSample('敷き詰め {7, 3} — 正 7 角形が頂点に 3 枚（点 s をドラッグすると流れる）', 7, 3, '#2d70b3'),
      tilingSample('敷き詰め {4, 5} — 正方形が頂点に 5 枚（平面では 4 枚）', 4, 5, '#388c46'),
      tilingSample('敷き詰め {6, 4} — 正六角形が頂点に 4 枚（平面では 3 枚）', 6, 4, '#6042a6'),
      {
        label: '平面の敷き詰め {4, 4}（1/p + 1/q = 1/2。点 s で平行移動）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2 },
        items: [...moveItems([-1, 1], false), { latex: `\\operatorname{tiling}\\left(4,4,${MOVE}\\right)`, options: { color: '#b5651d' } }, pointRow('s', '#000000')],
      },
      {
        label: '球の敷き詰め {3, 5} — 正二十面体を立体射影で平面に（1/p + 1/q > 1/2。点 s で球を回す）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [...moveItems([-2, 2], false), { latex: `\\operatorname{tiling}\\left(3,5,${MOVE}\\right)`, options: { color: '#1a9ea0' } }, pointRow('s', '#000000')],
      },
      {
        label: '{8, 8} と穴 2 個のトーラス — 真ん中の正八角形の辺を aba⁻¹b⁻¹cdc⁻¹d⁻¹ と貼ると穴 2 個のトーラス（8 つの角が 1 点に集まり、角の和 2π・面積 4π = −2πχ）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [
          RIM,
          { latex: '\\operatorname{tiling}\\left(8,8\\right)', options: { color: '#6042a6' } },
          // {8, 8} の頂点 ω(k) は偏角 π/8 + kπ/4、半径 tanh(R/2) = 2^{−1/4}（cosh R = cot²(π/8) = 3 + 2√2）
          { latex: '\\omega\\left(k\\right)=2^{-\\frac{1}{4}}e^{\\frac{\\left(2k+1\\right)\\pi i}{8}}' },
          {
            latex: `\\operatorname{hpolygon}\\left(${[0, 1, 2, 3, 4, 5, 6, 7].map((k) => `\\omega\\left(${k}\\right)`).join(',')}\\right)`,
            options: { color: '#c74440', lineWidth: 4 },
          },
          surfaceRow('aba^{-1}b^{-1}cdc^{-1}d^{-1}'),
        ],
      },
      {
        label: '上半平面の模型の三角形（測地線は実軸に直角な半円か縦の線。3 点をドラッグ）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3, xy: [-1.5, 3.5, -0.4, 2.8] },
        items: [
          ...pointSliders('k', 0.5, 1.8, [-1, 3], [0.1, 2.5]),
          ...pointSliders('l', 2.2, 0.6, [-1, 3], [0.1, 2.5]),
          ...pointSliders('m', 0.4, 0.5, [-1, 3], [0.1, 2.5]),
          // 実軸の下へ出すと「上半平面の模型の点は Im w > 0 にしてください」になる
          { latex: 'k_2>0.02,\\ l_2>0.02,\\ m_2>0.02' },
          REAL_AXIS,
          { latex: `\\operatorname{hline}\\left(${pt('k')},${pt('l')}\\right)`, options: { color: '#888888', lineWidth: 1.5, hyperbolicModel: 'upper' } },
          { latex: `\\operatorname{hpolygon}\\left(${pt('k')},${pt('l')},${pt('m')}\\right)`, options: { color: '#2d70b3', lineWidth: 3, hyperbolicModel: 'upper' } },
          pointRow('k'),
          pointRow('l'),
          pointRow('m'),
          { latex: angleSum(pt('k'), pt('l'), pt('m')), options: { hyperbolicModel: 'upper' } },
          { latex: `\\pi-\\left(${angleSum(pt('k'), pt('l'), pt('m'))}\\right)`, options: { hyperbolicModel: 'upper' } },
        ],
      },
      {
        label: '上半平面の {7, 3}（円板の {7, 3} をケイリー変換で写したもの。実軸に近いほど小さく見える）',
        flat: true,
        view: { dims: 3, half: 3, xy: [-3, 3, -0.3, 3.7] },
        items: [REAL_AXIS, { latex: '\\operatorname{tiling}\\left(7,3\\right)', options: { color: '#2d70b3', hyperbolicModel: 'upper' } }],
      },
      {
        label: '{p, q} を変える（1/p + 1/q < 1/2 で双曲、= で平面、> で球）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [
          integerSlider('p', 5, 3, 12),
          integerSlider('q', 4, 3, 12),
          RIM,
          { latex: '\\operatorname{tiling}\\left(p,q\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'アポロニウスのガスケット（外の円が単位円。n を上げると隙間に接する円が増える）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [integerSlider('n', 5, 0, 8), { latex: '\\operatorname{apollonius}\\left(n\\right)', options: { color: '#2d70b3', lineWidth: 1.5 } }],
      },
      // ---- 文書 23 の ST13: 測地線とホロサイクルを式で・一定の曲率の回転面・上半空間 ----
      {
        label: '円板の測地線を円の式で — 中心 (1.5, 1.5)、半径² 3.5 = 1.5² + 1.5² − 1 の円は単位円と直角に交わり、円板の中の弧が測地線',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [RIM, { latex: String.raw`\begin{cases} (x - 1.5)^2 + (y - 1.5)^2 = 3.5 \\ x^2 + y^2 < 1 \end{cases}`, options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: 'ホロサイクル (x − 1/2)² + y² = 1/4 — 縁の点 (1, 0) で単位円に内側から接する円（縁の 1 点へ向かう測地線の束に直角）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [RIM, { latex: String.raw`\left(x - \frac{1}{2}\right)^2 + y^2 = \frac{1}{4}`, options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: 'クラインの円板の測地線はただの弦 — 直線 y = x/2 + 0.2 を円板の中だけで切る（角は正しく見えないが、線はまっすぐ）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [RIM, { latex: String.raw`\begin{cases} y = 0.5x + 0.2 \\ x^2 + y^2 < 1 \end{cases}`, options: { color: '#388c46', lineWidth: 3 } }],
      },
      {
        label: '上半平面の測地線 (x − 1)² + y² = 4, y > 0 — 中心が実軸の上にある半円',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3, xy: [-2, 4, -0.5, 3.5] },
        items: [REAL_AXIS, { latex: String.raw`\begin{cases} (x - 1)^2 + y^2 = 4 \\ y > 0 \end{cases}`, options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: '原点からの双曲の距離 z = 2 artanh √(x² + y²) — 円板の縁に近づくと高さが限りなく伸びる（高さ d の等高線は半径 tanh(d/2) の円）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`z = 2\operatorname{artanh}\left(\sqrt{x^2 + y^2}\right)`, options: { color: '#6042a6' } }],
      },
      {
        // 2 行目は足した行（床の平面）
        label: '上半空間の測地面 x² + y² + z² = 4, z > 0 — 床 z = 0（灰色）に直角に立つ半球',
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`\begin{cases} x^2 + y^2 + z^2 = 4 \\ z > 0 \end{cases}`, options: { color: '#2d70b3' } },
          { latex: 'z=0', options: { color: '#9a9aa2', opacity: 0.3 } },
        ],
      },
      {
        label: '双曲放物面 (u + v, u − v, 4uv) — u 一定・v 一定の線はどちらも面に乗る直線で、曲率が負の面の漸近線になる',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`(u + v, u - v, 4 u v)`,
            options: { color: '#1a9ea0', ranges: { u: ['-1', '1'], v: ['-1', '1'] }, grid: { enabled: true, x: 0, y: 0, z: 0, u: 10, v: 10, width: 1 } },
          },
        ],
      },
      {
        label: 'ガウス曲率 +1 の紡錘形の回転面 — 球の半径を 0.7 倍に縮めて縦に伸ばした形で、曲率は球と同じまま両極がとがる',
        view: { dims: 3, half: 2.8 },
        items: [
          {
            latex: String.raw`\left( 0.7\sin u \cos v, 0.7\sin u \sin v, \int_0^u \sqrt{1 - 0.49\cos^2 t}\,dt \right)`,
            options: { color: '#fa7e19', ranges: { u: ['0', String.raw`\pi`], v: ['0', String.raw`2\pi`] } },
          },
        ],
      },
      {
        label: 'ガウス曲率 −1 の回転面（輪の形）— 擬球とは別の形で、上下の縁で面が水平に寝て終わる',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( 1.2\cosh u \cos v, 1.2\cosh u \sin v, \int_0^u \sqrt{1 - 1.44\sinh^2 t}\,dt \right)`,
            options: { color: '#c74440', ranges: { u: ['-0.73', '0.73'], v: ['0', String.raw`2\pi`] } },
          },
        ],
      },
      {
        label: 'ガウス曲率 −1 の回転面（円錐の形）— 軸の上の点でとがり、外の縁で面が水平に寝る',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( 0.5\sinh u \cos v, 0.5\sinh u \sin v, \int_0^u \sqrt{1 - 0.25\cosh^2 t}\,dt \right)`,
            options: { color: '#388c46', ranges: { u: ['-1.31', '1.31'], v: ['0', String.raw`2\pi`] } },
          },
        ],
      },
      ...FV16B_HYPERBOLIC,
      {
        label: '半径 r の円の周の長さ — 平面で 2πr、単位球面の上で 2π sin r、双曲平面で 2π sinh r（r が小さいうちは 3 つとも同じ）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-0.5, 3.5, -0.5, 8] },
        items: [
          { latex: String.raw`y=2\pi x\left\{0\le x\le3\right\}`, options: { color: '#2d70b3' } },
          { latex: String.raw`y=2\pi\sin x\left\{0\le x\le3\right\}`, options: { color: '#c74440' } },
          { latex: String.raw`y=2\pi\sinh x\left\{0\le x\le3\right\}`, options: { color: '#388c46' } },
        ],
      },
    ],
  },
  GROUP_ALGEBRAIC,
  GROUP_SYMMETRY,
  {
    field: '解析',
    title: 'フーリエ',
    samples: [
      {
        label: '矩形波 — 跳びの近くの約 9 % の行き過ぎ（ギブズ現象）は、N を増やしても消えない',
        flat: true,
        openFolder: true,
        play: 'N',
        view: { dims: 3, half: 4, xy: [-7, 7, -1.6, 1.6] },
        items: [
          { latex: 'N=1', param: 'N', options: { slider: { min: 1, max: 60, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: 'y=\\operatorname{sign}\\left(\\sin x\\right)', options: { color: '#9a9aa2', lineWidth: 2 } },
          { latex: '\\operatorname{fourier}\\left(\\operatorname{sign}\\left(\\sin x\\right),N\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'のこぎり波 x（周期 2π）— 係数 bₖ = 2(−1)ᵏ⁺¹/k',
        flat: true,
        openFolder: true,
        play: 'N',
        view: { dims: 3, half: 4, xy: [-10, 10, -4, 4] },
        items: [
          { latex: 'N=1', param: 'N', options: { slider: { min: 1, max: 60, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: 'y=x-2\\pi\\left\\lfloor\\frac{x+\\pi}{2\\pi}\\right\\rfloor', options: { color: '#9a9aa2', lineWidth: 2 } },
          { latex: '\\operatorname{fourier}\\left(x,N\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '三角波 |x| — 角があるだけなので、係数は 1/k² で減って速く近づく',
        flat: true,
        openFolder: true,
        play: 'N',
        view: { dims: 3, half: 4, xy: [-10, 10, -1, 4] },
        items: [
          { latex: 'N=1', param: 'N', options: { slider: { min: 1, max: 30, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: 'y=\\left|x-2\\pi\\left\\lfloor\\frac{x+\\pi}{2\\pi}\\right\\rfloor\\right|', options: { color: '#9a9aa2', lineWidth: 2 } },
          { latex: '\\operatorname{fourier}\\left(\\left|x\\right|,N\\right)', options: { color: '#388c46' } },
        ],
      },
      {
        label: '周期 P を変える — fourier(f, N, P) は [−P/2, P/2) をくり返す（ここでは x²、P = 4）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4, xy: [-6, 6, -1, 5] },
        items: [
          { latex: 'N=3', param: 'N', options: { slider: { min: 0, max: 30, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: '\\operatorname{fourier}\\left(x^2,N,4\\right)', options: { color: '#6042a6' } },
        ],
      },
      {
        label: '周転円 — 円 e^{it} と高調波 0.3e^{−4it}（τ を ▶ で動かすと、円が回りながら曲線をなぞる）',
        flat: true,
        openFolder: true,
        play: 'tau',
        view: { dims: 3, half: 2 },
        items: [
          { latex: '\\tau=0', param: 'tau', options: { slider: { min: 0, max: 6.2832, complex: false, stack: false } } },
          { latex: '\\operatorname{epicycles}\\left(e^{it}+0.3e^{-4it},2,\\tau\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '周転円 — 星形の折れ線（点のリスト。N で円の数を変える）',
        flat: true,
        openFolder: true,
        play: 'tau',
        view: { dims: 3, half: 1.6 },
        items: [
          { latex: 'N=20', param: 'N', options: { slider: { min: 1, max: 100, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: '\\tau=0', param: 'tau', options: { slider: { min: 0, max: 6.2832, complex: false, stack: false } } },
          {
            latex:
              '\\operatorname{epicycles}\\left(\\left[\\left(0,1\\right),\\left(0.225,0.309\\right),\\left(0.951,0.309\\right),\\left(0.363,-0.118\\right),\\left(0.588,-0.809\\right),\\left(0,-0.382\\right),\\left(-0.588,-0.809\\right),\\left(-0.363,-0.118\\right),\\left(-0.951,0.309\\right),\\left(-0.225,0.309\\right)\\right],N,\\tau\\right)',
            options: { color: '#c74440' },
          },
        ],
      },
      {
        label: '周転円 — ハートの曲線 (16 sin³t, 13 cos t − 5 cos 2t − 2 cos 3t − cos 4t)',
        flat: true,
        openFolder: true,
        play: 'tau',
        view: { dims: 3, half: 20 },
        items: [
          { latex: 'N=8', param: 'N', options: { slider: { min: 1, max: 20, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: '\\tau=0', param: 'tau', options: { slider: { min: 0, max: 6.2832, complex: false, stack: false } } },
          {
            latex: '\\operatorname{epicycles}\\left(\\left(16\\sin^3t,13\\cos t-5\\cos2t-2\\cos3t-\\cos4t\\right),N,\\tau\\right)',
            options: { color: '#c74440' },
          },
        ],
      },
      {
        label: '周転円 — 手で描いた線（点のリスト P_1。⚙ の「✎ なぞって描く」で自分の線に描き直せる）',
        flat: true,
        openFolder: true,
        play: 'tau',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'N=30', param: 'N', options: { slider: { min: 1, max: 120, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: '\\tau=0', param: 'tau', options: { slider: { min: 0, max: 6.2832, complex: false, stack: false } } },
          {
            latex:
              'P_1=\\left[\\left(-2,0\\right),\\left(-1.4,0.9\\right),\\left(-0.3,1.2\\right),\\left(0.8,0.7\\right),\\left(1.6,0\\right),\\left(2.3,0.8\\right),\\left(2.3,-0.8\\right),\\left(1.6,0\\right),\\left(0.8,-0.7\\right),\\left(-0.3,-1.2\\right),\\left(-1.4,-0.9\\right)\\right]',
          },
          { latex: '\\operatorname{epicycles}\\left(P_1,N,\\tau\\right)', options: { color: '#1a9ea0' } },
        ],
      },
      ...FV17A_FOURIER,
      {
        // 3 行目は足した値の行（1 周の面積は N によらず 2π）
        label: 'フェイェール核 (1/N)(sin(Nx/2)/sin(x/2))² — 0 より下に行かず、N を増やすと x = 0 に集まる（1 周の面積は 2π のまま）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -1, 11] },
        items: [
          { latex: 'N=5', param: 'N', options: { slider: { min: 1, max: 10, step: 1, stepExpr: '1', complex: false, stack: false } } },
          { latex: String.raw`y = \frac{1}{N} \left(\frac{\sin(N x / 2)}{\sin(x / 2)}\right)^2`, options: { color: '#c74440' } },
          { latex: String.raw`\int_{-\pi}^{\pi}\frac{1}{N}\left(\frac{\sin(Nx/2)}{\sin(x/2)}\right)^2dx`, options: { color: '#388c46' } },
        ],
      },
      ...RG3_FOURIER,
    ],
  },
  {
    // 用意したフラクタル（文書 3 の I2）。並びは 線と点（L システム・IFS）→ 脱出時間 → ニュートン法の仲間 → 色の付け方 → 次元 → 3D → 深い拡大の名所。
    // どれも 2D・3D の表示範囲を決めて開く（今ある式は隠す）。L システムは 5 つ目の引数（1 歩の長さ）で、n を変えても大きさがそろうようにした
    field: '複素解析とフラクタル',
    title: 'フラクタル',
    samples: [
      {
        label: 'コッホ雪片（L システム。n を 0〜7 で動かす。1 歩の長さ 3⁻ⁿ で大きさをそろえる）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.2, 1.2, -1, 0.45] },
        items: [
          integerSlider('n', 4, 0, 7),
          { latex: String.raw`\operatorname{lsystem}\left(\text{F--F--F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n,\ 3^{-n}\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'シェルピンスキーの三角形（IFS の深さ n。3 つの頂点へ半分だけ近づく写像 S₁・S₂・S₃ を n 回当てた 3ⁿ 点）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 0.97] },
        items: [
          ...SIERPINSKI_MAPS,
          integerSlider('n', 6, 0, 8),
          { latex: String.raw`\operatorname{ifs}\left(S_1,S_2,S_3,n\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'シェルピンスキーの矢じり曲線（L システム。同じ三角形を 1 本の線で。角度 (−1)ⁿ · 60° で n の偶奇の向きをそろえる）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 0.97] },
        items: [
          integerSlider('n', 6, 0, 8),
          {
            latex: String.raw`\operatorname{lsystem}\left(\text{F},\ \text{F=G-F-G,G=F+G+F},\ 60^{\circ}\cdot\left(-1\right)^n,\ n,\ 2^{-n}\right)`,
            options: { color: '#c74440' },
          },
        ],
      },
      {
        label: 'シェルピンスキーのカーペット（IFS の深さ n。1/3 に縮めて 8 か所へ。点を当てた写像の並びで配色に塗る）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [
          ...CARPET_MAPS,
          integerSlider('n', 4, 0, 5),
          { latex: String.raw`\operatorname{ifs}\left(a_1,a_2,a_3,a_4,a_5,a_6,a_7,a_8,n\right)`, options: { color: '#6042a6', fractal: { ifsPaint: true, palette: 'viridis' } } },
        ],
      },
      {
        label: 'カントール集合（1 次元の IFS。x ↦ x/3 と x ↦ x/3 + 2/3 を n 回。2ⁿ 点が横の軸の上に並ぶ）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.35, 0.35] },
        items: [
          { latex: String.raw`k_1\left(x\right)=\frac{x}{3}`, options: { visible: false } },
          { latex: String.raw`k_2\left(x\right)=\frac{x}{3}+\frac{2}{3}`, options: { visible: false } },
          integerSlider('n', 5, 0, 12),
          { latex: String.raw`\operatorname{ifs}\left(k_1,k_2,n\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'ドラゴン曲線（L システム。n を 0〜16。1 歩の長さ 2^(−n/2) で、両端の距離はいつも 1）',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-1.3, 1.3, -1.3, 1.3] },
        items: [
          integerSlider('n', 10, 0, 16),
          { latex: String.raw`\operatorname{lsystem}\left(\text{FX},\ \text{X=X+YF+,Y=-FX-Y},\ 90^{\circ},\ n,\ 2^{-\frac{n}{2}}\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ヒルベルト曲線（L システム。正方形を埋める曲線。n を 1〜8。n = 0 は線を引く文字が無く何も描かない）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [
          integerSlider('n', 5, 1, 8),
          { latex: String.raw`\operatorname{lsystem}\left(\text{A},\ \text{A=+BF-AFA-FB+,B=-AF+BFB+FA-},\ 90^{\circ},\ n,\ 2^{-n}\right)`, options: { color: '#388c46' } },
        ],
      },
      {
        label: 'バーンズリーのシダ（IFS のカオス・ゲーム。4 つのアフィン写像を、面積を何倍にするかに比例した確率で選ぶ。⚙ で点の数）',
        flat: true,
        view: { dims: 3, half: 5, xy: [-3, 3.5, -0.5, 10.5] },
        items: [
          { latex: String.raw`f_1\left(x,y\right)=\left(0,0.16y\right)`, options: { visible: false } },
          { latex: String.raw`f_2\left(x,y\right)=\left(0.85x+0.04y,-0.04x+0.85y+1.6\right)`, options: { visible: false } },
          { latex: String.raw`f_3\left(x,y\right)=\left(0.2x-0.26y,0.23x+0.22y+1.6\right)`, options: { visible: false } },
          { latex: String.raw`f_4\left(x,y\right)=\left(-0.15x+0.28y,0.26x+0.24y+0.44\right)`, options: { visible: false } },
          { latex: String.raw`\operatorname{ifs}\left(f_1,f_2,f_3,f_4\right)`, options: { color: '#388c46' } },
        ],
      },
      {
        label: 'マンデルブロ集合（脱出時間。回数 N を 50〜2000 で動かす）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.5, 1, -1.25, 1.25] },
        items: [integerSlider('N', 200, 50, 2000), ...MANDELBROT_ROWS, { latex: String.raw`\operatorname{escape}\left(z_0,N\right)`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'ジュリア集合（c を平面でドラッグ。c がマンデルブロ集合の中ならつながった 1 つの形、外なら粉のようにばらばら）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-1.8, 1.8, -1.2, 1.2] },
        items: [
          { latex: 'c=-0.8+0.156i', param: 'c', options: { slider: { min: -1.5, max: 1.5, complex: true, stack: false } } },
          integerSlider('N', 200, 50, 2000),
          { latex: 'z_{n+1}=z_n^2+c', options: { color: '#888888' } },
          { latex: 'z_0=x+iy', options: { color: '#888888' } },
          { latex: String.raw`\operatorname{escape}\left(z_0,N\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'マンデルブロ集合の点 c とジュリア集合（⚙ の「ジュリア集合の小窓」。カーソルの点 c の J_c を右下に。クリックで固定）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.5, 1, -1.25, 1.25] },
        items: [...MANDELBROT_ROWS, { latex: String.raw`\operatorname{escape}\left(z_0,300\right)`, options: { color: '#2d70b3', fractal: { julia: true } } }],
      },
      {
        label: 'ニュートン法 z³ − 1（始点ごとに、着いた根で色を分け、回数で明るさを変える。N を 10〜100）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [CUBIC, integerSlider('N', 40, 10, 100), { latex: String.raw`\operatorname{newton}\left(f,N\right)`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'ニュートン法の点が根へ動く（⚙ の見せ方「動き」。正方形に並べた始点を z ↦ z − f/f′ で 1 回ずつ。▶ で再生）',
        flat: true,
        playIterate: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [CUBIC, { latex: String.raw`\operatorname{newton}\left(f,20\right)`, options: { color: '#2d70b3', fractal: { motion: true, color: 'root' } } }],
      },
      {
        label: '一般化ニュートン法 z − a f/f′（緩和係数 a。|1 − a| < 1 では 1 次の収束になり、着くまでの回数の段が縞になる。段の輪郭で暗く）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [
          CUBIC,
          { latex: 'a=0.5', param: 'a', options: { slider: { min: 0.1, max: 1.9, complex: false, stack: false } } },
          { latex: String.raw`\operatorname{newton}\left(f,100,a\right)`, options: { color: '#2d70b3', fractal: { outline: 0.6 } } },
        ],
      },
      {
        label: '2 変数のニュートン法 — 放物線 y = 1 − x² と x = y² の交点 2 つ（X + iY が正則でないので、左に筋のような乱れた境目が広がる）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 3, -3, 3] },
        items: [
          { latex: String.raw`X\left(x,y\right)=x^2+y-1` },
          { latex: String.raw`Y\left(x,y\right)=y^2-x` },
          { latex: String.raw`\operatorname{newton}\left(\left(X,Y\right),40\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'Nova z − (z³ − 1)/(3z²) − 0.4 を収束の回数・淡い青で（converge。境目が明るく光る銀色の絵）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [
          { latex: String.raw`q_{n+1}=q_n-\frac{q_n^3-1}{3q_n^2}-0.4`, options: { color: '#888888' } },
          { latex: 'q_0=x+iy', options: { color: '#888888' } },
          { latex: String.raw`\operatorname{converge}\left(q_0,100\right)`, options: { color: '#2d70b3', fractal: { speed: true, palette: 'paleblue' } } },
        ],
      },
      {
        label: '割線法 z³ − 1（前の 2 項を使う漸化式。初項 z₀ と z₁ の 2 つ。converge で着いた根ごとに塗る）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [
          CUBIC,
          { latex: String.raw`s_{n+1}=s_n-\frac{f\left(s_n\right)\left(s_n-s_{n-1}\right)}{f\left(s_n\right)-f\left(s_{n-1}\right)}`, options: { color: '#888888' } },
          { latex: 's_0=x+iy', options: { color: '#888888' } },
          { latex: 's_1=x+iy+0.01', options: { color: '#888888' } },
          { latex: String.raw`\operatorname{converge}\left(s_0,60\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'バーニング・シップ（実数の組 (u, v) の漸化式 2 本。|uv| の絶対値で複素数の式にならない形も、組の状態で描ける）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.3, 1.3, -1.1, 2] },
        items: [
          { latex: 'u_0=0', param: 'u0' },
          { latex: 'v_0=0', param: 'v0' },
          { latex: 'u_{n+1}=u_n^2-v_n^2+x', options: { color: '#888888' } },
          { latex: String.raw`v_{n+1}=-2\left|u_nv_n\right|+y`, options: { color: '#888888' } },
          { latex: String.raw`\operatorname{escape}\left(u_0,v_0,200\right)`, options: { color: '#c74440', fractal: { palette: 'fire', period: 48 } } },
        ],
      },
      {
        label: 'ジュリア集合を軌道の罠で塗る（軌道 z₁, z₂, … が十字（実軸・虚軸）に最も近づいた距離。配色「海」）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-1.6, 1.6, -1.1, 1.1] },
        items: [
          { latex: 'c=-0.4+0.6i', param: 'c', options: { slider: { min: -1.5, max: 1.5, complex: true, stack: false } } },
          { latex: 'z_{n+1}=z_n^2+c', options: { color: '#888888' } },
          { latex: 'z_0=x+iy', options: { color: '#888888' } },
          { latex: String.raw`\operatorname{escape}\left(z_0,300\right)`, options: { color: '#2d70b3', fractal: { outer: 'trap', trap: 'cross', palette: 'sea', bands: 3 } } },
        ],
      },
      {
        label: 'マンデルブロ集合を縞の平均で塗る（外は偏角の縞の平均・配色「夕焼け」、内側は周期（カージオイド 1・左の円 2・上の芽 3））',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.5, 1, -1.25, 1.25] },
        items: [
          ...MANDELBROT_ROWS,
          {
            latex: String.raw`\operatorname{escape}\left(z_0,500\right)`,
            options: { color: '#2d70b3', fractal: { outer: 'stripe', palette: 'sunset', inner: 'period', insidePalette: 'pastel' } },
          },
        ],
      },
      {
        label: '次元を測る — シェルピンスキーの三角形のカオス・ゲーム 100 万点（ボックス計数と、相似次元 log 3 / log 2 ≈ 1.585）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 0.97] },
        items: [...SIERPINSKI_MAPS, { latex: String.raw`\operatorname{ifs}\left(S_1,S_2,S_3\right)`, options: { color: '#c74440', ifsPoints: 1000000, dimension: true } }],
      },
      {
        label: 'メンガーのスポンジ（3D。立方体を 27 個に分けて真ん中と面の中心の 7 個を抜く、を n 回。光線の歩数を配色で塗る）',
        view: { dims: 3, half: 1.2 },
        items: [
          integerSlider('n', 3, 0, 5),
          { latex: String.raw`\operatorname{menger}\left(n\right)`, options: { color: '#b0b8c0', fractal: { paint3d: 'steps', palette: 'magma', period: 64, reverse: true, clamp: true } } },
        ],
      },
      {
        label: 'マンデルバルブ（3D。マンデルブロ集合の z² を、3 次元の極座標で「角度を p 倍・長さを p 乗」に替えたもの。軌道の罠を配色で塗る）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'p=8', param: 'p', options: { slider: { min: 2, max: 12, complex: false, stack: false } } },
          { latex: String.raw`\operatorname{mandelbulb}\left(p,10\right)`, options: { color: '#c08040', fractal: { paint3d: 'trap', palette: 'fire', bands: 1 } } },
        ],
      },
      // ---- 文書 23 の ST16: 集合の差で書いた有限の段（深い拡大の名所を最後に置く決まり（samples.test.ts）なので、その前に） ----
      {
        label: 'シェルピンスキーのカーペットを集合の差で — 正方形から真ん中の穴を抜いた 1 段目（薄く）と、さらに 8 つの小さな穴を抜いた 2 段目を重ねる。小さな穴は 1 段目の薄い色だけが残る。残る面積は 8/9 と 64/81',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [
          { latex: String.raw`\{(x,y)\mid 0\le x\le1,0\le y\le1\}\setminus\{(x,y)\mid 1/3<x<2/3,1/3<y<2/3\}`, options: { color: '#6042a6', opacity: 0.3 } },
          {
            latex: String.raw`\{(x,y)\mid 0\le x\le1,0\le y\le1\}\setminus(\{(x,y)\mid 1/3<x<2/3,1/3<y<2/3\}\cup\{(x,y)\mid 1/3<\operatorname{mod}(3x,1)<2/3,1/3<\operatorname{mod}(3y,1)<2/3\})`,
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: 'シェルピンスキーの三角形の 1 段目を集合の差で — 2 本の座標軸と直線 x + y = 1 で囲む直角三角形から、辺の中点を結ぶ真ん中の三角形を抜くと、角の 3 つが残る',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [{ latex: String.raw`\{(x,y)\mid x\ge0,y\ge0,x+y\le1\}\setminus\{(x,y)\mid x<1/2,y<1/2,x+y>1/2\}`, options: { color: '#c74440' } }],
      },
      // 集合の差で作る段（文書 23 の ST5）。差の否定は「または」のかたまりを掛け算で増やすが、矛盾するかたまり（y = 0 と y ≠ 0、
      // x ≤ 1/3 と x ≥ 2/3）を捨ててから数えるので、上限 64 に入る（3D の 1 段目は 64 → 20 個、2D の 2 段目は 27 → 4 個）
      {
        label: 'スポンジの 1 段目を集合の差で書く（箱 [0, 1]³ から、2 つの座標が真ん中の 3 分の 1 の開区間に入る点を抜く。小さな立方体 20 個が残る）',
        view: { dims: 3, half: 1.2 },
        items: [
          {
            latex: String.raw`\left\{\left(x,y,z\right)\mid0\le x\le1,0\le y\le1,0\le z\le1\right\}\setminus\left(\left\{\left(x,y,z\right)\mid\frac13<x<\frac23,\frac13<y<\frac23\right\}\cup\left\{\left(x,y,z\right)\mid\frac13<y<\frac23,\frac13<z<\frac23\right\}\cup\left\{\left(x,y,z\right)\mid\frac13<z<\frac23,\frac13<x<\frac23\right\}\right)`,
            options: { color: '#b0b8c0' },
          },
        ],
      },
      {
        label: 'カントール集合を 2 回削った段（[0, 1] から開区間 (1/3, 2/3) を、残った 2 本から (1/9, 2/9)・(7/9, 8/9) を抜く。端の点は残り、長さの和は 4/9）',
        flat: true,
        view: { dims: 3, half: 0.6, xy: [-0.1, 1.1, -0.3, 0.3] },
        items: [
          {
            latex: String.raw`\left\{\left(x,y\right)\mid y=0,0\le x\le1\right\}\setminus\left(\left\{\left(x,y\right)\mid y=0,\frac13<x<\frac23\right\}\cup\left\{\left(x,y\right)\mid y=0,\frac19<x<\frac29\right\}\cup\left\{\left(x,y\right)\mid y=0,\frac79<x<\frac89\right\}\right)`,
            options: { color: '#2d70b3' },
          },
        ],
      },
      {
        label: '削る幅を縮めたカントール集合の 2 回目（まず幅 1/4、次に幅 1/16 を 2 か所。幅を縮め続けると、穴だらけなのに長さ 1/2 が残る）',
        flat: true,
        view: { dims: 3, half: 0.6, xy: [-0.1, 1.1, -0.3, 0.3] },
        items: [
          {
            latex: String.raw`\left\{\left(x,y\right)\mid y=0,0\le x\le1\right\}\setminus\left(\left\{\left(x,y\right)\mid y=0,\frac38<x<\frac58\right\}\cup\left\{\left(x,y\right)\mid y=0,\frac{5}{32}<x<\frac{7}{32}\right\}\cup\left\{\left(x,y\right)\mid y=0,\frac{25}{32}<x<\frac{27}{32}\right\}\right)`,
            options: { color: '#6042a6' },
          },
        ],
      },
      ...FV16B_FRACTAL,
      // ---- 文書 33: 専用の命令を使わず、∀n・∃M で定義どおりに書いた集合 ----
      {
        label: '「ずっと 2 以下にとどまる」と定義どおりに書いた集合（規則 z² + b z̄ + c の b を動かすと、マンデルブロ集合が崩れていく）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.6, 1.8, -1.6, 1.6] },
        items: [
          { latex: 'b=0', param: 'b', options: { slider: { min: -1, max: 1, complex: false, stack: false } } },
          { latex: 'z_0=0', param: 'z0' },
          { latex: String.raw`z_{n+1}=z_n^2+b\overline{z_n}+c`, options: { color: '#888888' } },
          { latex: String.raw`\left\{c\in\mathbb{C}\mid\forall n\in\mathbb{N},\ \left|z_n\right|\le2\right\}`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'エノン写像で、いつまでも遠くへ飛んでいかない初めの点の集合（ある M で全部の |uₙ| ≤ M。a を動かす）',
        flat: true,
        view: { dims: 3, half: 2.5 },
        items: [
          { latex: 'a=0.9', param: 'a', options: { slider: { min: 0.2, max: 1.4, complex: false, stack: false } } },
          { latex: 'u_0=x', options: { color: '#888888' } },
          { latex: 'v_0=y', options: { color: '#888888' } },
          { latex: 'u_{n+1}=1-au_n^2+v_n', options: { color: '#888888' } },
          { latex: 'v_{n+1}=0.3u_n', options: { color: '#888888' } },
          { latex: String.raw`\left\{\left(x,y\right)\mid\exists M\in\mathbb{R}\ \forall n\in\mathbb{N},\ \left|u_n\right|\le M\right\}`, options: { color: '#c74440' } },
        ],
      },
      // 深い拡大の名所（文書 3 の K4）。スライダー d が幅の指数（幅 = 10^{−d}）で、▶ で中心に向かって拡大する（1 秒に 1.5 桁）。
      // 中心は 10 進の文字列（何百桁でもよい）で、脱出時間の行の fractal.zoom に持つ
      deepSample('深い拡大: ミシュレヴィッチ点 c = i の周りの渦（幅 10⁻⁵⁰・▶ で拡大）', '0', '1', 50, 50),
      deepSample('深い拡大: 集合の左端 c = −2 の周り（幅 10⁻³⁰）', '-2', '0', 30, 30),
      // タツノオトシゴの谷: 指示書の −0.7436438870371587 + 0.1318259042053120 i（よく使われる座標）は、幅 10⁻²³ で回数が 5,000 ほどでは
      // どの画素も飛んでいかず真っ黒になる。そこから 6.8 × 10⁻⁴ の所にある前周期 24・周期 2 のミシュレヴィッチ点（f^{24}(c) = f^{26}(c)。
      // mpmath のニュートン法で 100 桁）にした。どの深さでも形が続き、10⁻³⁰ でも描ける
      deepSample(
        '深い拡大: タツノオトシゴの谷（幅 10⁻¹⁰・▶ で 10⁻³⁰ まで）',
        '-0.74329189085243020293162432597251075717634855812077658183',
        '0.13124055230879760477084590658147814307711415115858400673',
        10,
        30,
      ),
    ],
  },
  // 群「パラメータの平面」（文書 18 の PP7）。平面の点 (a, b) を動かす（⚙ の「この点で小窓を動かす」）と、その値のときの図を小窓に出す。
  // 小窓の行は place で書いておく（自動の判定に頼らない）。2D 表示の例だけ（3D 表示では小窓は出ない）
  {
    field: '複素解析とフラクタル',
    title: 'パラメータの平面',
    samples: [
      {
        label: '線形の系 x′ = y, y′ = −qx + py の相図（平面は (p, q) = (トレース, 行列式)。点を動かすと小窓の平衡点の種類が変わる）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -3, 3] },
        items: [
          { latex: 'p=0', param: 'p', options: { slider: { min: -4, max: 4, complex: false, stack: false } } },
          { latex: 'q=-1', param: 'q', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: '\\left(p,q\\right)', options: { color: '#c74440', lineWidth: 4, pane: { on: true, range: ['-4', '4', '-3', '3'], size: 'm' } } },
          { latex: 'y=\\frac{x^2}{4}', options: { color: '#888888', lineWidth: 1.5, place: 'main' } },
          { latex: 'x=0,\\ y>0', options: { color: '#388c46', lineWidth: 1.5, place: 'main' } },
          { latex: '\\left(y,-qx+py\\right)', options: { color: '#2d70b3', place: 'pane' } },
          {
            latex: "x'=y,\\ y'=-qx+py",
            options: { color: '#c74440', place: 'pane', ode: { init: ['\\left[-4,-2,0,2,4\\right]', '\\left[-3,-1.5,0,1.5,3\\right]'] } },
          },
        ],
      },
      {
        label: 'ロジスティック写像: 分岐図の上で s を動かすと、小窓にくもの巣図（F(x, s) = sx(1 − x)。s = 3.2 は周期 2、3.5 は周期 4、3.8 はカオス）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 1, xy: [2.44, 4.06, -0.76, 1.54] },
        items: [
          { latex: 'F(x,s)=sx(1-x)', options: { visible: false } },
          { latex: 's=3.2', param: 's', options: { slider: { min: 2.5, max: 4, step: 0.05, complex: false, stack: false } } },
          { latex: '\\left(s,0\\right)', options: { color: '#c74440', lineWidth: 4, pane: { on: true, range: ['0', '1', '0', '1'], size: 'm' } } },
          { latex: '\\operatorname{bifurcation}\\left(F,0.2,2.5,4\\right)', options: { color: '#2d70b3', lineWidth: 1, place: 'main' } },
          { latex: 'j_1=0.2', param: 'j1', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          { latex: 'j_{n+1}=F(j_n,s)', options: { visible: false } },
          { latex: '\\operatorname{cobweb}\\left(j_1,50\\right)', options: { color: '#c74440', lineWidth: 2, place: 'pane' } },
          { latex: 'y=F(x,s)', options: { color: '#2d70b3', place: 'pane' } },
          { latex: 'y=x', options: { color: '#888888', place: 'pane' } },
        ],
      },
      {
        label: '二次曲線 x² + bxy + cy² = 1: 平面 (b, c) の放物線 c = b²/4（判別式 b² − 4c = 0）の上下で、楕円・双曲線・平行な 2 直線が変わる',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -2, 4] },
        items: [
          { latex: 'b=0', param: 'b', options: { slider: { min: -4, max: 4, complex: false, stack: false } } },
          { latex: 'c=1', param: 'c', options: { slider: { min: -2, max: 4, complex: false, stack: false } } },
          { latex: '\\left(b,c\\right)', options: { color: '#c74440', lineWidth: 4, pane: { on: true, range: ['-3', '3', '-2.25', '2.25'], size: 'm' } } },
          { latex: 'y=\\frac{x^2}{4}', options: { color: '#888888', lineWidth: 1.5, place: 'main' } },
          { latex: 'x^2+bxy+cy^2=1', options: { color: '#2d70b3', place: 'pane' } },
        ],
      },
      {
        label: 'マンデルブロ集合とジュリア集合（行 2 つで）: 上の図の点 (p, q) を c にして、小窓に J_c。p, q のスライダーで動かす',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.5, 1, -1.25, 1.25] },
        items: [
          { latex: 'p=-1', param: 'p', options: { slider: { min: -2.5, max: 1, complex: false, stack: false } } },
          { latex: 'q=0', param: 'q', options: { slider: { min: -1.25, max: 1.25, complex: false, stack: false } } },
          { latex: '\\left(p,q\\right)', options: { color: '#c74440', lineWidth: 4, pane: { on: true, range: ['-2', '2', '-1.5', '1.5'], size: 's' } } },
          ...MANDELBROT_ROWS,
          { latex: '\\operatorname{escape}\\left(z_0,300\\right)', options: { color: '#2d70b3', place: 'main' } },
          { latex: 'u_{n+1}=u_n^2+p+qi', options: { color: '#888888', place: 'main' } },
          { latex: 'u_0=x+iy', options: { color: '#888888', place: 'main' } },
          { latex: '\\operatorname{escape}\\left(u_0,300\\right)', options: { color: '#c74440', place: 'pane' } },
        ],
      },
      // 文書 14 の線形写像の行を小窓に（PP8）。行列は直に書く（定義の名前 A は群「線形写像」のサンプルとぶつかるため。#280）
      {
        label: '行列 (1 a; b 1) の成分の平面: 点 (a, b) を動かすと小窓の格子の写り方が変わる（曲線 ab = 1 の上で det = 1 − ab = 0 に潰れ、その向こうで裏返る）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3, xy: [-3, 3, -3, 3] },
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: 'b=-0.5', param: 'b', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: '\\left(a,b\\right)', options: { color: '#c74440', lineWidth: 4, pane: { on: true, range: ['-3', '3', '-2.25', '2.25'], size: 'm' } } },
          { latex: 'xy=1', options: { color: '#888888', lineWidth: 1.5, place: 'main' } },
          { latex: String.raw`\vec{x}\mapsto\begin{pmatrix}1 & a\\ b & 1\end{pmatrix}\vec{x}`, options: { color: '#2d70b3', place: 'pane' } },
        ],
      },
    ],
  },
])

/** 分け直しの切り替え（文書 38）。画面の並びは samples/placement.ts の表の新しい欄。false にすると、ファイルに書いてある旧い欄（OLD_SAMPLE_GROUPS）の並びに戻る */
export const REGROUPED: boolean = true

export const SAMPLE_GROUPS: SampleGroup[] = REGROUPED ? regroup(OLD_SAMPLE_GROUPS) : OLD_SAMPLE_GROUPS

/**
 * 深い拡大の名所（文書 3 の K4）: マンデルブロ集合 z_{n+1} = z_n² + c を、中心 (re, im)・幅 10^{−d} で開く。スライダー d（0〜max）を動かすか ▶ で拡大を再生する。
 * 回数 N = 1000 は、深い拡大では ⚙ の「深さに合わせて増やす」（既定オン）で 64(1 + log₂(3/幅)) まで増える（幅 10⁻⁵⁰ で約 10,700 回）
 */
function deepSample(label: string, re: string, im: string, d: number, max: number): Sample {
  return {
    label,
    flat: true,
    items: [
      { latex: `d=${d}`, param: 'd', options: { slider: { min: 0, max, complex: false, stack: false } } },
      { latex: 'z_0=0', param: 'z0' },
      { latex: 'z_{n+1}=z_n^2+x+iy', options: { color: '#888888' } },
      { latex: '\\operatorname{escape}\\left(z_0,1000\\right)', options: { color: '#2d70b3', fractal: { zoom: { re, im, param: 'd' } } } },
    ],
  }
}
