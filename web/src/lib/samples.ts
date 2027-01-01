// サンプル（タップすると式が一覧に追加される例）

import type { CoordPreset, CutStyle, PlotItem } from './types'
import type { NdView } from './ndView.ts'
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
  /** 4D 以上の空間から見て開く例（ndView.ts）。n は見る次元、turn は世界の回転、second は 2 段目の透視の奥行き、mix は奥行きの向き */
  nd?: Pick<NdView, 'n' | 'turn' | 'depth' | 'second' | 'strength' | 'strength2' | 'mix'>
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
        label: 'ガウス関数のグラフ（スライダー a と高さ）', view: { dims: 3, half: 5 },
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
      { label: '双曲放物面 z = (x² − y²)/4（鞍点）', items: [{ latex: 'z=\\frac{x^2-y^2}{4}' }] },
      {
        label: '床関数の階段状のグラフ（段差の表示つき）',
        items: [
          {
            latex: 'z=\\frac{\\left\\lfloor x\\right\\rfloor}{2}+\\frac{\\left\\lfloor y\\right\\rfloor}{4}',
            options: { color: '#1a9ea0', walls: true },
          },
        ],
      },
      {
        label: '円らせんの媒介変数表示',
        items: [
          {
            latex: '\\left(4\\cos t,4\\sin t,\\frac{t}{5}\\right)',
            options: { color: '#c74440', ranges: { t: ['-4\\pi', '4\\pi'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '円らせんの描画範囲（0 ≤ t ≤ b）',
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
        label: 'トーラスの描画範囲（0 ≤ u ≤ c）', view: { dims: 3, half: 5 },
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
        label: '中身のあるトーラス（媒介変数 3 つの立体）', view: { dims: 3, half: 5 },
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
        label: 'トーラスの媒介変数表示', view: { dims: 3, half: 5 },
        items: [
          {
            latex: '\\left(\\left(3+\\cos v\\right)\\cos u,\\left(3+\\cos v\\right)\\sin u,\\sin v\\right)',
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: 'トーラスの測地線（初期方向の比較）',
        items: [
          {
            latex: '\\left(\\left(3+\\cos v\\right)\\cos u,\\left(3+\\cos v\\right)\\sin u,\\sin v\\right)',
            options: { color: '#6042a6', geodesic: { start: ['0', '0'], theta: '\\left[0.3,0.6,0.9,1.2\\right]', length: '40' } },
          },
        ],
      },
      {
        label: '双曲放物面のガウス曲率と測地線',
        items: [
          {
            latex: 'z=\\frac{x^2-y^2}{4}',
            options: { color: '#2d70b3', curvature: 'gauss', geodesic: { start: ['0', '0'], theta: '\\left[0,\\frac{\\pi}{6},\\frac{\\pi}{3},\\frac{\\pi}{2}\\right]', length: '' } },
          },
        ],
      },
      {
        // 文書 6 の L7: 交点が 2 つある点の軌跡は、枝を追って、2 つの交点が合流する所（重解）でつなぐ
        label: '円と直線の交点の軌跡（y = t の平行移動）',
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
        label: '平方根の解析接続（単位円に沿う枝の変化）',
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
        label: '立方根 ∛z の 3 つの枝（単位円に沿う入れ替わり）',
        flat: true,
        play: 'b',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'b=0.1', param: 'b', options: { slider: { min: 0, max: 18.85, complex: false, stack: false } } },
          { latex: String.raw`(\cos t,\sin t)`, options: { color: '#888888', lineWidth: 2, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos(t/3),\sin(t/3))`, options: { color: '#c74440', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos((t+2\pi)/3),\sin((t+2\pi)/3))`, options: { color: '#2d70b3', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
          { latex: String.raw`(\cos((t+4\pi)/3),\sin((t+4\pi)/3))`, options: { color: '#388c46', lineWidth: 7, ranges: { t: ['0', 'b'], u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: '閉曲線の回転数（原点のまわり）',
        flat: true,
        view: { dims: 3, half: 2.5, xy: [-2, 4, -2, 2] },
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 2.5, complex: false, stack: false } } },
          { latex: String.raw`(a+\cos t,\sin t)`, options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: '\\left(0,0\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: '球面と円柱面の交線（半径 r による変化）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'r=0.6', param: 'r', options: { slider: { min: 0, max: 1.2, complex: false, stack: false } } },
          { latex: String.raw`x^2+y^2+z^2=1`, options: { color: '#2d70b3', opacity: 0.5 } },
          { latex: String.raw`x^2+y^2=r^2`, options: { color: '#fa7e19', opacity: 0.6 } },
        ],
      },
      {
        label: '三葉結び目の媒介変数表示',
        view: { dims: 3, half: 3.5 },
        items: [{ latex: String.raw`\left( \sin t + 2\sin(2t), \cos t - 2\cos(2t), -\sin(3t) \right)`, options: { color: '#c74440', lineWidth: 4 } }],
      },
      {
        label: '8 の字結び目の媒介変数表示',
        view: { dims: 3, half: 3.5 },
        items: [{ latex: String.raw`\left( (2 + \cos(2t))\cos(3t), (2 + \cos(2t))\sin(3t), \sin(4t) \right)`, options: { color: '#388c46', lineWidth: 4 } }],
      },
      {
        label: '空間のリサジュー曲線（振動数 3:4:5）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`(\sin(3t), \sin(4t + \pi/4), \sin(5t))`, options: { color: '#6042a6', lineWidth: 3 } }],
      },
      {
        label: 'リサージュ結び目（周波数 3・5・7）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`(\cos(3t), \cos(5t + 0.7), \cos(7t + 0.2))`, options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: '三角関数で表した空間の閉曲線（ボロミアン環の成分）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`(\cos t, \sin t + 0.3\cos(2t), 0.3\sin(3t))`, options: { color: '#2d70b3', lineWidth: 4 } }],
      },
      {
        label: 'ディニの曲面の媒介変数表示',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`\left( \cos u \sin v, \sin u \sin v, \cos v + \ln\left(\tan\frac{v}{2}\right) + 0.2 u \right)`,
            options: { color: '#1a9ea0', ranges: { t: TWO_PI, u: ['0', '4\\pi'], v: ['0.05', '2'] } },
          },
        ],
      },
      {
        label: 'エンネパー曲面の媒介変数表示（多項式）',
        view: { dims: 3, half: 5 },
        items: [
          {
            latex: String.raw`\left( u - \frac{u^3}{3} + u v^2, v - \frac{v^3}{3} + u^2 v, u^2 - v^2 \right)`,
            options: { color: '#2d70b3', ranges: { t: TWO_PI, u: ['-2', '2'], v: ['-2', '2'] } },
          },
        ],
      },
      {
        label: 'ヘリコイドからカテノイドへの等長変形',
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
        label: 'ボーイ曲面（アペリーの媒介変数表示）',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( \frac{\sqrt{2}\cos^2 v \cos(2u) + \cos u \sin(2v)}{2 - \sqrt{2}\sin(3u)\sin(2v)}, \frac{\sqrt{2}\cos^2 v \sin(2u) - \sin u \sin(2v)}{2 - \sqrt{2}\sin(3u)\sin(2v)}, \frac{3\cos^2 v}{2 - \sqrt{2}\sin(3u)\sin(2v)} \right)`,
            options: { color: '#6042a6', ranges: { t: TWO_PI, u: ['0', '\\pi'], v: ['0', '\\pi'] } },
          },
        ],
      },
      {
        label: 'クロスキャップの媒介変数表示（自己交差とピンチ点）',
        view: { dims: 3, half: 1.2 },
        items: [
          {
            latex: String.raw`\left( \sin u \sin(2v), \sin(2u) \sin^2 v, \cos(2u) \sin^2 v \right)`,
            options: { color: '#fa7e19', ranges: { t: TWO_PI, u: ['0', '\\pi'], v: ['0', '\\pi'] } },
          },
        ],
      },
      {
        label: 'ねじれた角柱（媒介変数 3 つの立体）',
        view: { dims: 3, half: 3.5 },
        items: [
          {
            latex: String.raw`(u \cos t - v \sin t, u \sin t + v \cos t, t)`,
            options: { color: '#388c46', ranges: { t: ['-\\pi', '\\pi'], u: ['-1', '1'], v: ['-1', '1'] } },
          },
        ],
      },
      {
        label: '媒介変数 4 つで表す円柱状の立体',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`\left( t_1 \cos t_2, t_1 \sin t_2, t_3 \cos t_4 + t_4 \sin t_3 \right)`,
            options: { color: '#2d70b3', opacity: 0.6, ranges: { t1: ['0', '2'], t2: TWO_PI, t3: ['0', '1'], t4: ['0', '1'] } },
          },
        ],
      },
      {
        label: '符号関数の市松模様 sign(sin u sin v)',
        view: { dims: 3, half: 6.5 },
        items: [
          {
            latex: String.raw`\left( u, v, \operatorname{sign}(\sin(u)\sin(v)) \right)`,
            options: { color: '#1a9ea0', ranges: { t: TWO_PI, u: ['-2\\pi', '2\\pi'], v: ['-2\\pi', '2\\pi'] } },
          },
        ],
      },
      {
        label: '懸垂面（カテノイド）の媒介変数表示',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`(\cosh(u)\cos(v), \cosh(u)\sin(v), u)`,
            options: { color: '#1a9ea0', ranges: { t: TWO_PI, u: ['-1.5', '1.5'], v: TWO_PI } },
          },
        ],
      },
      {
        label: 'ガブリエルのラッパ（体積は有限、表面積は無限）',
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
      { label: '球面 x² + y² + z² = 4', view: { dims: 3, half: 3 }, items: [{ latex: 'x^2+y^2+z^2=4' }] },
      {
        label: 'リストを使った同心球面 x² + y² + z² = [1, 4, 9]', view: { dims: 3, half: 4 },
        items: [
          {
            latex: 'x^2+y^2+z^2=\\left[1,4,9\\right]',
            options: { color: '#2d70b3', opacity: 0.45 },
          },
        ],
      },
      {
        label: '積の零点集合（円柱面と平面の合併）', view: { dims: 3, half: 4 },
        items: [{ latex: '\\left(x^2+y^2-4\\right)^2\\left(z-1\\right)^2=0', options: { color: '#6042a6' } }],
      },
      {
        label: 'ジャイロイドの近似曲面',
        items: [{ latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0', options: { color: '#c74440' } }],
      },
      // 画素ごとの描き方（GPU の光線。計画 12 章）でよく描ける式。メッシュでは崩れる・消える
      {
        label: 'tan x = yz の曲面と tan の極',
        items: [{ latex: '\\tan\\left(x\\right)=zy', options: { color: '#388c46' } }],
      },
      {
        label: '管の細いトーラス（半径 0.01）', view: { dims: 3, half: 4 },
        items: [{ latex: '\\left(\\sqrt{x^2+y^2}-3\\right)^2+z^2=0.01^2', options: { color: '#fa7e19' } }],
      },
      {
        label: '床関数の方程式 ⌊x⌋ + ⌊y⌋ + ⌊z⌋ = 0',
        items: [{ latex: '\\left\\lfloor x\\right\\rfloor+\\left\\lfloor y\\right\\rfloor+\\left\\lfloor z\\right\\rfloor=0', options: { color: '#2d70b3' } }],
      },
      // ---- 文書 23 の ST7: 楕円体・周期的な極小曲面の近似・符号の変わらない式・max と mod で作る形・平面の陰関数の曲線 ----
      {
        label: '楕円体の標準形と 3 本の軸',
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`a=2`, param: 'a', options: { slider: { min: 0.3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`b=1`, param: 'b', options: { slider: { min: 0.3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`c=1`, param: 'c', options: { slider: { min: 0.3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`\frac{x^2}{a^2}+\frac{y^2}{b^2}+\frac{z^2}{c^2}=1`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'ジャイロイドの近似曲面の断面（x = 0）',
        view: { dims: 3, half: 5 },
        cut: { axis: 0, pos: 0 },
        items: [{ latex: String.raw`\sin(x)\cos(y) + \sin(y)\cos(z) + \sin(z)\cos(x) = 0`, options: { color: '#c74440' } }],
      },
      {
        label: 'シュワルツの P 曲面の近似曲面',
        view: { dims: 3, half: 5 },
        items: [{ latex: String.raw`\cos(x) + \cos(y) + \cos(z) = 0`, options: { color: '#1a9ea0' } }],
      },
      {
        label: 'シュワルツの P 曲面の近似曲面の断面（x = 0）',
        view: { dims: 3, half: 6.3 },
        cut: { axis: 0, pos: 0 },
        items: [{ latex: String.raw`\cos x+\cos y+\cos z=0`, options: { color: '#1a9ea0' } }],
      },
      {
        label: 'シュワルツの D 曲面の近似曲面',
        view: { dims: 3, half: 5 },
        items: [
          {
            latex: String.raw`\sin(x)\sin(y)\sin(z) + \sin(x)\cos(y)\cos(z) + \cos(x)\sin(y)\cos(z) + \cos(x)\cos(y)\sin(z) = 0`,
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: 'シュワルツの D 曲面の近似曲面の断面（x = 0）',
        view: { dims: 3, half: 6.3 },
        cut: { axis: 0, pos: 0 },
        items: [
          { latex: String.raw`\sin x\sin y\sin z+\sin x\cos y\cos z+\cos x\sin y\cos z+\cos x\cos y\sin z=0`, options: { color: '#6042a6' } },
        ],
      },
      {
        label: 'ネオヴィウス曲面の近似曲面',
        view: { dims: 3, half: 5 },
        items: [{ latex: String.raw`3(\cos x + \cos y + \cos z) + 4\cos x \cos y \cos z = 0`, options: { color: '#388c46' } }],
      },
      {
        label: 'シェーンの I-WP 曲面の近似曲面',
        view: { dims: 3, half: 6.3 },
        items: [{ latex: String.raw`2(\cos x\cos y+\cos y\cos z+\cos z\cos x)-(\cos(2x)+\cos(2y)+\cos(2z))=0`, options: { color: '#fa7e19' } }],
      },
      {
        label: '球面の式を 2 乗した陰関数（重解の零点集合）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`(x^2 + y^2 + z^2 - 4)^2 = 0`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'F = 0 と F² = 0 の零点集合（単位球面）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: String.raw`x^2+y^2+z^2-1=0`, options: { color: '#2d70b3', opacity: 0.5 } },
          { latex: String.raw`\left(x^2+y^2+z^2-1\right)^2=0`, options: { color: '#c74440', opacity: 0.5 } },
        ],
      },
      {
        label: '2 乗の和 = 0 による空間曲線（円柱面と平面の交線）',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`(x^2 + y^2 - 1)^2 + (z - x)^2 = 0`, options: { color: '#c74440', lineWidth: 4 } },
          { latex: String.raw`x^2+y^2=1`, options: { color: '#888888', opacity: 0.2 } },
          { latex: String.raw`z=x`, options: { color: '#2d70b3', opacity: 0.2 } },
        ],
      },
      {
        label: 'max による共通部分（球と立方体）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`\max\left(x^2 + y^2 + z^2 - 2.2, \max(|x|, |y|, |z|) - 1.2\right) = 0`, options: { color: '#fa7e19' } }],
      },
      {
        label: 'max による差集合（立方体から球を除く）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`\max\left(\max(|x|, |y|, |z|) - 1.2, -(x^2 + y^2 + z^2 - 1.5)\right) = 0`, options: { color: '#388c46' } }],
      },
      {
        label: '剰余による球面の周期的な配置',
        view: { dims: 3, half: 5 },
        items: [
          {
            latex: String.raw`\left(\operatorname{mod}(x+1, 2)-1\right)^2 + \left(\operatorname{mod}(y+1, 2)-1\right)^2 + \left(\operatorname{mod}(z+1, 2)-1\right)^2 = 0.6^2`,
            options: { color: '#6042a6' },
          },
        ],
      },
      {
        label: '区分線形の曲面（max の等式・トロピカル多項式）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\max(0, x, y, z, x+y-1, y+z-1) = \max(x+z, 0.5)`, options: { color: '#1a9ea0' } }],
      },
      {
        label: 'チェビシェフ多項式の四次曲面（和が −1）',
        view: { dims: 3, half: 1.3 },
        items: [{ latex: String.raw`8(x^4+y^4+z^4)-8(x^2+y^2+z^2)+4=0`, options: { color: '#c74440' } }],
      },
      {
        label: '平面の反転（原点を通る球面）',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`\frac{x}{x^2+y^2+z^2}=1`, options: { color: '#2d70b3' } },
          { latex: String.raw`x=1`, options: { color: '#888888', opacity: 0.25 } },
        ],
      },
      {
        label: '2 変数関数としての z = tan x と漸近平面',
        view: { dims: 3, half: 4 },
        items: [{ latex: String.raw`z=\tan x`, options: { color: '#388c46' } }],
      },
      {
        label: 'デカルトの葉線の自己交点（原点）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x^3 + y^3 - 3 x y = 0`, options: { color: '#c74440' } }],
      },
      {
        label: 'カッシーニの卵形線（1 つの閉曲線になる場合）',
        flat: true,
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`(x^2 + y^2)^2 - 2(x^2 - y^2) = 1.05^4 - 1`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'クラインの 4 次曲線（実数の範囲）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x^3 y + y^3 + x = 0`, options: { color: '#6042a6' } }],
      },
      {
        label: '三次方程式の判別式の曲線 4x³ + 27y² = 0',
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
        label: '球の三重積分と断面積分 A(z)',
        view: { dims: 3, half: 3 },
        items: [{ latex: '\\iiint_{x^2+y^2+z^2\\le4}\\left(1-\\frac{x^2+y^2+z^2}{4}\\right)dV' }],
        integral: 1,
        slice: { play: true },
      },
      {
        label: '中身のあるトーラスの断面（x = c）',
        view: { dims: 3, half: 3.5 },
        items: [{ latex: '\\left(\\sqrt{x^2+y^2}-2\\right)^2+z^2\\le1', options: { color: '#c74440' } }],
        slice: { plane: 0, play: true },
      },
      {
        label: '双曲放物面 z = x² − y² の等高線',
        view: { dims: 3, half: 3 },
        items: [{ latex: 'z=x^2-y^2', options: { color: '#2d70b3', lineWidth: 4 } }],
        slice: { play: true },
      },
      {
        label: 'ジャイロイドの近似曲面の断面と切る位置',
        view: { dims: 3, half: 4 },
        items: [{ latex: '\\sin x\\cos y+\\sin y\\cos z+\\sin z\\cos x=0', options: { color: '#388c46', lineWidth: 4 } }],
        slice: { play: true },
      },
      {
        label: '円錐曲線の分類（円錐と平面の傾き）',
        view: { dims: 3, half: 3 },
        items: [{ latex: 'x^2+y^2=z^2', options: { color: '#6042a6', lineWidth: 4 } }],
        slice: { pos: 1, playTilt: true },
      },
      {
        label: 'sin x cos y · z の断面の色分け',
        view: { dims: 3, half: 4 },
        items: [{ latex: '\\sin x\\cos y\\cdot z' }],
        slice: { play: true },
      },
      {
        label: '高さで回る向きが変わる場 (−yz, xz, 0)',
        view: { dims: 3, half: 3 },
        items: [{ latex: '\\left(-yz,xz,0\\right)', options: { color: '#2d70b3' } }],
        slice: { play: true },
      },
      {
        label: '時刻 t で動く密度関数 f(x, y, z, t)',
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
        label: '球面の経度・緯度による展開図',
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
        label: '円柱面の展開図と平面の切り口',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'z=x', options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: 'y=1', options: { color: '#c74440', lineWidth: 4 } },
        ],
        slice: { coord: 'cylinder', plane: 0, play: true },
      },
      {
        label: '2p 軌道の密度 z²e⁻ʳ と球面での積分',
        view: { dims: 3, half: 8 },
        // 色の範囲は 0〜0.55（いちばん濃い所 4e^{−2} ≈ 0.54 まで。自動の 1 %〜99 % では r = 2 の極の近くが色の端に張り付く）
        items: [{ latex: 'z^2e^{-\\sqrt{x^2+y^2+z^2}}', options: { sliceGraph: true, paintRange: [0, 0.55] } }],
        slice: { coord: 'sphere', plane: 0, swap: true, play: true },
      },
      {
        label: '球面の水平な断面と円の半径',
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
        label: '関数の定義と合成（z = f(x) − f(y)）',
        items: [
          { latex: 'f\\left(x\\right)=\\frac{x^2}{4}', options: { color: '#c74440', visible: false } },
          { latex: 'z=f\\left(x\\right)-f\\left(y\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '矩形波のフーリエ級数（奇数次の正弦の部分和）',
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
        label: '1 から n までの和と多項式 1 + x + ⋯ + xⁿ',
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
        label: '無限等比級数の和（公比 1/2 と公比 x）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: '1+\\frac{1}{2}+\\frac{1}{4}+\\cdots', options: { color: '#c74440' } },
          { latex: 'y=1+x+x^2+\\cdots', options: { color: '#2d70b3' } },
          { latex: 'y=\\frac{1}{1-x}', options: { color: '#888888', visible: false } },
        ],
      },
      {
        label: 'ライプニッツの級数（円周率 π の交代級数）',
        flat: true,
        view: { dims: 3, half: 6, xy: [-1, 14, -1, 5] },
        items: [{ latex: '4\\left(1-\\frac{1}{3}+\\frac{1}{5}-\\cdots\\right)', options: { color: '#388c46' } }],
      },
      {
        label: 'ウォリスの積（円周率 π の無限積）',
        flat: true,
        view: { dims: 3, half: 6, xy: [-1, 14, -1, 5] },
        items: [{ latex: '2\\left(\\frac{2}{1}\\cdot\\frac{2}{3}\\cdot\\frac{4}{3}\\cdot\\frac{4}{5}\\cdots\\right)', options: { color: '#6042a6' } }],
      },
      {
        label: '黄金比の連分数展開',
        flat: true,
        view: { dims: 3, half: 5, xy: [-1, 10, -1, 3] },
        items: [{ latex: '1+\\cfrac{1}{1+\\cfrac{1}{1+\\cdots}}', options: { color: '#fa7e19' } }],
      },
      {
        label: '無限のテトレーション（√2 の塔と 2 つの不動点）',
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
        label: '無限のテトレーション x^x^⋯ の収束域',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: 'y=x^{x^{x^{\\cdots}}}', options: { color: '#c74440', nestStage: 3 } }],
      },
      {
        label: 'ラマヌジャンの多重根号（値が 3 になる式）',
        flat: true,
        view: { dims: 3, half: 5, xy: [-1, 10, -1, 4] },
        items: [{ latex: '\\sqrt{1+2\\sqrt{1+3\\sqrt{1+4\\sqrt{1+\\cdots}}}}', options: { color: '#6042a6' } }],
      },
      {
        label: 'ネイピア数 e の連分数展開',
        flat: true,
        view: { dims: 3, half: 5, xy: [-1, 10, -1, 4] },
        items: [{ latex: '\\left[2;1,2,1,1,4,1,1,6,\\ldots\\right]', options: { color: '#388c46' } }],
      },
      {
        label: '循環小数と分数（0.999… = 1）',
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
        label: 'sin x の無限積表示（零点と因数）',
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
        label: 'ガンマ関数の逆数とワイエルシュトラウスの積',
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
        label: 'オイラー積（素数にわたる積とゼータ関数）',
        play: 's',
        flat: true,
        view: { dims: 3, half: 6, xy: [-0.5, 10.5, -0.5, 4] },
        items: [
          { latex: 's=2', param: 's', options: { slider: { min: 2, max: 10, complex: false, stack: false, stepExpr: '0.5', step: 0.5 } } },
          { latex: '\\prod_{p\\ \\text{素数}}\\frac{1}{1-p^{-s}}', options: { color: '#c74440' } },
          { latex: '\\zeta\\left(s\\right)', options: { color: '#2d70b3' } },
          { latex: 'y=\\zeta\\left(x\\right)\\left\\{x>1\\right\\}', options: { color: '#2d70b3', lineWidth: 3 } },
          { latex: '\\left(s,\\prod_{p\\ \\text{素数}}\\frac{1}{1-p^{-s}}\\right)', options: { color: '#c74440', lineWidth: 8 } },
        ],
      },
      {
        label: 'ウォリスの積の 3 つの表示（Π・省略記号・極限）',
        flat: true,
        view: { dims: 3, half: 6, xy: [-1, 14, -1, 5] },
        items: [
          { latex: '2\\prod_{k=1}^{\\infty}\\frac{4k^2}{4k^2-1}', options: { color: '#c74440' } },
          { latex: '2\\left(\\frac{2}{1}\\cdot\\frac{2}{3}\\cdot\\frac{4}{3}\\cdot\\frac{4}{5}\\cdots\\right)', options: { color: '#6042a6' } },
          { latex: '\\lim_{n\\to\\infty}\\frac{16^n}{n\\binom{2n}{n}^2}', options: { color: '#388c46' } },
        ],
      },
      {
        label: '余弦の無限積（sin x / x の表示）',
        flat: true,
        view: { dims: 3, half: 12, xy: [-14, 14, -0.8, 1.6] },
        aspect: 6,
        items: [
          { latex: 'y=\\frac{\\sin x}{x}', options: { color: '#888888' } },
          { latex: 'y=\\prod_{k=1}^{\\infty}\\cos\\frac{x}{2^k}', options: { color: '#fa7e19' } },
        ],
      },
      {
        label: '分割数の母関数（無限積と 8 次までの級数）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-1.6, 1.6, -0.5, 4] },
        items: [
          { latex: 'y=\\frac{1}{\\left(x;x\\right)_{\\infty}}', options: { color: '#c74440' } },
          { latex: 'y=1+x+2x^2+3x^3+5x^4+7x^5+11x^6+15x^7+22x^8', options: { color: '#888888' } },
        ],
      },
      {
        label: 'オイラーの五角数定理（無限積の展開）',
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
        label: '場合分けで定義した関数（区分関数）',
        items: [{ latex: 'z=\\begin{cases}x^2-y^2 & x<0\\\\ \\sin\\left(xy\\right) & \\text{otherwise}\\end{cases}', options: { color: '#c74440' } }],
      },
      {
        label: 'ガウス関数の積分（誤差関数の定数倍）',
        flat: true,
        view: { dims: 3, half: 3, xy: [-3, 3, -1.5, 1.5] },
        items: [{ latex: 'y=\\int_{0}^{x}e^{-t^{2}}\\,dt', options: { color: '#2d70b3' } }],
      },
      {
        label: 'ベクトル場の線積分（らせんの経路）',
        items: [
          { latex: '\\vec{F}\\left(x,y,z\\right)=\\left(-y,x,1\\right)', options: { color: '#6042a6', opacity: 0.8 } },
          { latex: '\\oint_{\\left\\{\\left(3\\cos t,3\\sin t,t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\vec{F}\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
        ],
        integral: 0.3,
      },
      {
        label: 'ガウスの発散定理（球面を通る流束）',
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
        label: 'スカラー場の線積分（楕円上の 1 + x²/8）',
        items: [
          {
            latex: '\\int_{\\left\\{\\left(4\\cos t,2\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}1+\\frac{x^2}{8}\\,ds',
            options: { color: '#fa7e19' },
          },
        ],
        integral: 0.4,
      },
      {
        label: '線積分と面積分（等式で表した円と半球）',
        items: [
          { latex: '\\oint_{\\left\\{\\left(x,y\\right)\\mid x^2+y^2=4\\right\\}}\\left(-y,x\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } },
          { latex: '\\iint_{\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2+z^2=4,z\\ge0\\right\\}}z\\,dS', options: { color: '#fa7e19' } },
        ],
      },
      {
        label: '集合の内包的記法による立体', view: { dims: 3, half: 3 },
        items: [{ latex: '\\left\\{\\left(x,y,z\\right)\\mid x^2+y^2\\le4,0\\le z\\le x\\right\\}', options: { color: '#388c46', opacity: 0.6 } }],
      },
      {
        label: '存在量化と和集合（動く球が通る領域）', view: { dims: 3, half: 4.5 },
        items: [{ latex: '\\exists a\\in\\left[0,3\\right],x^2+y^2+\\left(z-a\\right)^2\\le1', options: { color: '#6042a6', opacity: 0.6 } }],
      },
      {
        label: 'ワイエルシュトラウス関数（連続でどこでも微分できない）',
        flat: true,
        items: [
          { latex: 'a=0.5', param: 'a', options: { slider: { min: 0, max: 1, complex: false, stack: false } } },
          { latex: 'b=13', param: 'b', options: { slider: { min: 1, max: 21, complex: false, stack: false, stepExpr: '2', step: 2 } } },
          { latex: '0<a<1,\\ ab>1+\\frac{3\\pi}{2}', options: { color: '#6042a6' } },
          { latex: 'y=\\sum_{n=0}^{\\infty}a^n\\cos\\left(b^n\\pi x\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'リーマン和による定積分の近似（分割の数と代表点）',
        flat: true,
        integral: 1,
        riemann: { method: 'left', n: 6 },
        items: [{ latex: '\\int_{0}^{3}\\frac{x^2}{3}+1\\,dx', options: { color: '#c74440' } }],
      },
      {
        label: 'sin x のテイラー多項式（次数と近似する範囲）',
        flat: true,
        play: 'N',
        items: [
          { latex: 'N=1', param: 'N', options: { slider: { min: 0, max: 19, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: 'y=\\sin x', options: { color: '#2d70b3' } },
          { latex: 'y=\\operatorname{Taylor}\\left(\\sin x,x,0,N\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: '2変数のテイラー展開（接平面と2次近似）',
        items: [
          { latex: 'f\\left(x,y\\right)=\\sin x\\cos y+1', options: { color: '#2d70b3', opacity: 0.7 } },
          { latex: 'z=\\operatorname{Taylor}\\left(f,\\left(x,y\\right),\\left(1,0.5\\right),1\\right)', options: { color: '#c74440', opacity: 0.6 } },
          { latex: 'z=\\operatorname{Taylor}\\left(f,\\left(x,y\\right),\\left(1,0.5\\right),2\\right)', options: { color: '#388c46', opacity: 0.6 } },
        ],
      },
      {
        label: '停留点の分類（極小点と鞍点）',
        items: [
          { latex: 'z=x^3-3x+y^2', options: { color: '#2d70b3', opacity: 0.7 } },
          { latex: '\\operatorname{crit}\\left(x^3-3x+y^2\\right)', options: { color: '#c74440' } },
        ],
      },
      {
        label: '最大公約数 gcd(x, y) のグラフ',
        items: [{ latex: 'z=\\frac{\\gcd\\left(x,y\\right)}{3}', options: { color: '#fa7e19', walls: true } }],
      },
      // ---- 文書 23 の ST9: 関数の定義・変換・関係の書き方 ----
      {
        label: '指示関数の定義（区間 [a, b] と場合分け）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'a=-1', param: 'a', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: 'b=1.5', param: 'b', options: { slider: { min: -3, max: 3, complex: false, stack: false } } },
          { latex: String.raw`\mathbf{1}_{[a, b]}(x) = \begin{cases} 1 & (a \le x \le b) \\ 0 & (\text{otherwise}) \end{cases}`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '符号関数とガウス関数の畳み込み（誤差関数）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`y=\sqrt{\pi}\operatorname{erf}\left(x\right)`, options: { color: '#888888', lineWidth: 6 } },
          { latex: String.raw`y=\int_{-\infty}^{\infty} e^{-t^2} \operatorname{sign}(x - t)\,dt`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'ラプラス変換の定義（sin t の変換）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: 's=1', param: 's', options: { slider: { min: 0.2, max: 5, complex: false, stack: false } } },
          { latex: String.raw`f\left(t\right)=\sin t` },
          { latex: String.raw`\mathcal{L}\{f\}(s) = \int_{0}^{\infty} f(t) e^{-s t}\,dt` },
        ],
      },
      {
        label: 'ヘヴィサイド関数とデルタ関数の近似（ガウス関数）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`\varepsilon=0.5`, param: 'varepsilon', options: { slider: { min: 0.05, max: 2, complex: false, stack: false } } },
          { latex: String.raw`H(x) = \frac{1 + \operatorname{sign}(x)}{2}`, options: { color: '#2d70b3' } },
          { latex: String.raw`\delta_\varepsilon(x) = \frac{1}{\varepsilon\sqrt{\pi}}e^{-(x/\varepsilon)^2}`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'カージオイド（2 つの円運動を合成した軌跡）',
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
        label: '関係のグラフ（x² + y² ≤ 1）',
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
        label: '逆関係（円板の y = x に関する対称移動）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`R=\left\{\left(x,y\right)\mid\left(x-1\right)^2+y^2\le1\right\}`, options: { color: '#2d70b3', opacity: 0.35 } },
          { latex: String.raw`R^{-1}`, options: { color: '#c74440', opacity: 0.35 } },
        ],
      },
      {
        label: '全順序（実数の大小関係 x ≤ y）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x\preceq y\iff x\le y`, options: { color: '#2d70b3', opacity: 0.35 } }],
      },
      {
        label: '狭義の順序（x < y と反射律）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x\prec y\iff x<y`, options: { color: '#388c46', opacity: 0.35 } }],
      },
      {
        label: '推移律を満たさない関係（|x − y| ≤ 1）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`x\,B\,y\iff\left|x-y\right|\le1`, options: { color: '#c74440', opacity: 0.35 } }],
      },
      {
        label: '同値類と商集合 ℝ/ℤ（差が整数の関係）',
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
        label: '写像の矢印記法とグラフの平行移動',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`f\colon\mathbb{R}\to\left[0,\infty\right),\ x\mapsto x^2`, options: { color: '#2d70b3' } },
          { latex: String.raw`y=f\left(x-1\right)-1`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '写像の条件と縦線テスト（x² と円）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`k\colon\mathbb{R}\to\left[0,1\right],\ x\mapsto x^2`, options: { color: '#2d70b3' } },
          { latex: String.raw`C=\left\{\left(x,y\right)\in\mathbb{R}\times\mathbb{R}\mid x^2+y^2=1\right\}`, options: { color: '#388c46' } },
        ],
      },
      {
        label: '陰関数で定める写像（x = y³ + y）',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [
          { latex: String.raw`f=\left\{\left(x,y\right)\mid x=y^3+y\right\}`, options: { color: '#2d70b3' } },
          { latex: String.raw`y=f\left(x\right)+1`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '関係の合成（Q∘P と P∘Q の違い）',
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
        label: '像と逆像（x² による区間の対応）',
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
        label: '極座標の写像と像の重なり',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2 },
        items: [
          { latex: 'b=12.5', param: 'b', options: { slider: { min: 0.1, max: 12.56, complex: false, stack: false } } },
          { latex: String.raw`\left\{\left(r\cos\theta,r\sin\theta\right)\mid0\le r\le1,0\le\theta\le b\right\}`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '正弦関数の逆関数の枝',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`s\left(x\right)=\sin x`, options: { color: '#2d70b3', inverseBranches: true } },
          { latex: String.raw`y=\arcsin x`, options: { color: '#c74440', lineWidth: 4 } },
        ],
      },
      {
        label: '整除関係のハッセ図（1 から 12 まで）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`D=\left\{1,\dots,12\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`a\,H\,b\iff\left(a,b\right)\in D\times D\land a\mid b`, options: { color: '#2d70b3', relation: { view: 'hasse' } } },
        ],
      },
      {
        label: '有限集合の写像の矢印図（全射と単射）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`E=\left\{1,2,3,4\right\}`, options: { color: '#aaaaaa' } },
          { latex: String.raw`G=\left\{0,1,2\right\}`, options: { color: '#aaaaaa', visible: false, view: { line: true } } },
          { latex: String.raw`m\colon E\to G,\ a\mapsto\left\lfloor a/2\right\rfloor`, options: { color: '#2d70b3', relation: { view: 'arrows' } } },
        ],
      },
      {
        label: '直積順序の上限と極大元（単位円板）',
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
        label: '凸関数とエピグラフ（x⁴ − mx²）',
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
        label: 'スカラー場の線積分（半円上の x² + y）',
        flat: false,
        view: { dims: 3, half: 1.5, xy: [-1.5, 3.5, -1.5, 1.5] },
        integralView: { bands: 8, surface: 0.6 },
        items: [{ latex: '\\int_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le\\pi\\right\\}}x^2+y\\,ds', options: { color: '#fa7e19' } }],
      },
      {
        label: 'ベクトル場の線積分（単位円と回転する場）',
        flat: false,
        view: { dims: 3, half: 2, xy: [-2, 7, -2, 2] },
        integralView: { unroll: 1 },
        items: [{ latex: '\\oint_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\left(-y,x\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } }],
      },
      {
        label: 'ベクトル場の線積分（単位円と一様な場）',
        flat: false,
        view: { dims: 3, half: 2, xy: [-2, 7, -2, 2] },
        integralView: { unroll: 1 },
        items: [{ latex: '\\oint_{\\left\\{\\left(\\cos t,\\sin t\\right)\\mid0\\le t\\le2\\pi\\right\\}}\\left(1,0\\right)\\cdot d\\mathbf{r}', options: { color: '#388c46' } }],
      },
      {
        label: '折れ線上の線積分（経路 (t, |t|)）',
        flat: false,
        view: { dims: 3, half: 2.5 },
        integralView: { bands: 8, play: 'unroll' },
        items: [{ latex: '\\int_{\\left\\{\\left(t,\\left|t\\right|\\right)\\mid-1\\le t\\le1\\right\\}}x^2+1\\,ds', options: { color: '#fa7e19' } }],
      },
      {
        label: 'sin x cos y の色分けと曲面表示',
        flat: false,
        view: { dims: 3, half: 4 },
        playLift: true,
        items: [{ latex: 'z=\\sin x\\cos y', options: { color: '#2d70b3', heightColor: 'viridis', bands: 8 } }],
      },
      {
        label: '積分関数 ∫₀ˣ sin t dt と 1 − cos x',
        flat: true,
        view: { dims: 3, half: 4, xy: [-1, 7, -2, 2] },
        integralView: { play: 'accum' },
        items: [{ latex: 'y=\\int_0^x\\sin t\\,dt', options: { color: '#c74440' } }],
      },
      {
        label: '自然対数の積分表示（∫₁ˣ 1/t dt）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-3, 6, -3, 3] },
        integralView: { accumAt: 3 },
        items: [{ latex: 'y=\\int_1^x\\frac{1}{t}\\,dt', options: { color: '#2d70b3' } }],
      },
      {
        label: 'フレネル積分（∫₀ˣ cos(t²) dt）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -1.5, 1.5] },
        integralView: { accumAt: 3 },
        items: [{ latex: 'y=\\int_0^x\\cos\\left(t^2\\right)dt', options: { color: '#6042a6' } }],
      },
      {
        label: '2 つの定積分の和（図に表示する積分の選択）',
        flat: true,
        view: { dims: 3, half: 3, xy: [-0.5, 2.5, -0.5, 2.5] },
        integralView: { target: 1 },
        items: [{ latex: '\\int_0^1t\\,dt+\\int_0^2t\\,dt', options: { color: '#388c46' } }],
      },
      {
        label: '累次積分と断面積（∫₀¹∫₀ˣ xy dy dx）',
        flat: false,
        view: { dims: 3, half: 1.2, xy: [-0.2, 1.2, -0.2, 1.2] },
        integral: 0.5,
        integralView: {},
        items: [{ latex: '\\int_0^1\\int_0^xxy\\,dy\\,dx', options: { color: '#6042a6' } }],
      },
      {
        label: '球面上の面積分（z² を角度の平面に広げる）',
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
        label: '正弦関数の定積分（0 から π までの面積）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-0.5, 3.6, -0.5, 1.5] },
        integral: 1,
        items: [{ latex: String.raw`\int_{0}^{\pi} \sin(x)\,dx`, options: { color: '#2d70b3' } }],
      },
      {
        label: '円板上の二重積分（放物面の下の体積）',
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
        label: 'グリーンの定理（単位円板と回転する場）',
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
        label: 'グリーンの定理（円環と 2 本の境界）',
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
        label: 'ストークスの定理（円板と上向きの法線）',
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
        label: 'ストークスの定理（円板と下向きの法線）',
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
        label: 'ストークスの定理（半球と円板の共通の縁）',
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
        label: 'ガウスの発散定理（球殻の 2 つの境界）',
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
        label: '開集合・閉集合・どちらでもない集合（円板）',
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
        label: '集合の境界と、不等式の等号が成り立つ点',
        flat: true,
        view: { dims: 3, half: 3.5, xy: [-3.6, 3.6, -1.6, 1.6] },
        items: [
          { latex: '\\left\\{\\left(x,y\\right)\\mid y^2\\ge0\\right\\}', options: { color: '#6042a6', opacity: 0.25 } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid\\left(\\left(x+2\\right)^2+y^2-1\\right)^2\\le0\\right\\}', options: { color: '#c74440', setPaint: true } },
          { latex: '\\left\\{\\left(x,y\\right)\\mid0<\\left(x-2\\right)^2+y^2\\le1\\right\\}', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '集合の内部・境界・閉包（円環）',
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
        label: 'ε 近傍と境界点（角の 1 点を除いた正方形）',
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
        label: '距離の同値性（開球の包含関係）',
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
        label: '点列の集積点と閉包（1/n と (−1)ⁿ(1 + 1/n)）',
        flat: true,
        view: { dims: 3, half: 2.4, xy: [-2.4, 2.4, -1, 1] },
        items: [
          { latex: '\\left\\{\\left(\\frac{1}{n},0\\right)\\mid n\\in\\mathbb{N}\\right\\}', options: { color: '#2d70b3' } },
          { latex: '\\overline{\\left\\{\\left(\\frac{1}{n},0\\right)\\mid n\\in\\mathbb{N}\\right\\}}', options: { color: '#c74440' } },
          { latex: '\\left\\{\\left(\\left(-1\\right)^n\\left(1+\\frac{1}{n}\\right),0\\right)\\mid n\\in\\mathbb{N}\\right\\}', options: { color: '#388c46' } },
        ],
      },
      {
        label: '位相幾何学者の正弦曲線（連結と弧状連結の違い）',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-0.25, 1.1, -1.3, 1.3] },
        items: [
          { latex: '\\left\\{\\left(x,\\sin\\frac{1}{x}\\right)\\mid0<x\\le1\\right\\}', options: { color: '#2d70b3' } },
          { latex: '\\overline{\\left\\{\\left(x,\\sin\\frac{1}{x}\\right)\\mid0<x\\le1\\right\\}}', options: { color: '#c74440' } },
        ],
      },
      {
        label: 'カントール集合の構成（中央の 1/3 の除去）',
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
        label: '曲面の縁と、集合としての境界（球面と半球面）',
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
        label: 'ハワイの耳飾りの部分和集合（10 個の円）',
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
        label: 'ファイバー積（x² + y² = sin z の曲面）',
        view: { dims: 3, half: 5 },
        items: [{ latex: String.raw`\{ (x, y, z) \in \mathbb{R}^3 \mid x^2 + y^2 = \sin z \}`, options: { color: '#fa7e19' } }],
      },
      {
        label: 'バンプ関数（有界な区間の外で 0 になる滑らかな関数）',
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
        label: 'sin(1/x) の原点での振動',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-0.6, 1.1, -1.3, 1.3] },
        items: [
          { latex: String.raw`y = \sin\left(\frac{1}{x}\right)`, options: { color: '#888888', lineWidth: 1 } },
          { latex: String.raw`\{(x, \sin(1/x)) \mid 0 < x \le 1\}`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'リプシッツ条件を満たす 2 点の組（sin 2x）',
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
        label: '円環から円周への変位レトラクション',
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
        label: 'ハワイの耳飾りの部分和集合（積の陰関数）',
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
      { label: '回転するベクトル場 (−y, x, 0)', items: [{ latex: '\\left(-y,x,0\\right)', options: { color: '#2d70b3' } }] },
      {
        label: '勾配ベクトル場と等位面の直交',
        items: [
          { latex: '\\nabla\\left(x^2+y^2-z\\right)', options: { color: '#c74440' } },
          { latex: 'x^2+y^2-z=0', options: { color: '#2d70b3', opacity: 0.4 } },
        ],
      },
      {
        label: 'せん断変換による単位円の像（面積の保存）', view: { dims: 3, half: 3 },
        play: 'a',
        items: [
          { latex: 'a=1', param: 'a', options: { slider: { min: -2, max: 2, complex: false, stack: false } } },
          { latex: 'A=\\begin{pmatrix}1 & a\\\\ 0 & 1\\end{pmatrix}', options: { color: '#c74440' } },
          { latex: 'A\\left(\\cos t,\\sin t\\right)', options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '回転するベクトル場の流線 (−y, x, 0.3)',
        items: [{ latex: '\\left(-y,x,0.3\\right)', options: { color: '#2d70b3', field: { stream: 3 } } }],
      },
      { label: '行列 (1 1 1) の核（原点を通る平面）', items: [{ latex: '\\ker\\begin{pmatrix}1 & 1 & 1\\end{pmatrix}', options: { color: '#6042a6' } }] },
      // 張る空間（文書 23 の ST4・D11）: v = u + a(0, 1, a) なので span{u, v} = span{u, (0, 1, a)}（法線 (a, −a, 1)）は a で傾き、
      // a = 0 で v が u に重なって直線に潰れる。法線が既定の視点の向きとなす内積は 2.6a + 0.9 > 0 で、面を真横から見ない
      {
        label: '2 本のベクトルが張る部分空間 span{u, v}',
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
        label: 'せん断変換と面積（行列式が 1 の線形写像）',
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
        label: '回転行列による平面の変形（回転と線形補間の比較）',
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
        label: '行列 −I による点対称（180° の回転と線形補間）',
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
        label: '直線 y = x に関する鏡映（行列式が −1 の線形写像）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}0 & 1\\\\ 1 & 0\\end{pmatrix}'), LIN_ROW('A', '#2d70b3', { show: 1 << 7 })],
      },
      {
        label: '固有ベクトルの向きと不変な直線（2 次の対称行列）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}2 & 1\\\\ 1 & 2\\end{pmatrix}'), LIN_ROW('A', '#2d70b3', { show: 1 << 8, path: 'straight' })],
      },
      {
        label: '特異値と単位円の像（せん断変換の楕円）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 1\\\\ 0 & 1\\end{pmatrix}'), LIN_ROW('A', '#2d70b3', { show: 1 << 9 })],
      },
      {
        label: '階数 1 の行列の核と像',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 2\\\\ 2 & 4\\end{pmatrix}'), LIN_ROW('A', '#2d70b3')],
      },
      {
        label: '線形写像による曲線と領域の像（正弦曲線と円板）',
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
        label: '線形写像の合成と行列の積（AB と BA の違い）',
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
        label: '逆行列と恒等写像（A⁻¹A = I）',
        flat: true,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 4 },
        items: [LIN_DEF('A=\\begin{pmatrix}2 & 1\\\\ 1 & 1\\end{pmatrix}'), LIN_ROW('A^{-1}A', '#2d70b3')],
      },
      {
        label: '行列のべき乗と固有方向（絶対値が最大の固有値）',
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
        label: '3 次の正方行列による立方体と球の像（楕円体）',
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
        label: '3次元から平面への線形写像（2×3 行列）',
        flat: false,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 3 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 0 & 1\\\\ 0 & 1 & 1\\end{pmatrix}'), LIN_ROW('A', '#2d70b3')],
      },
      {
        label: '平面から 3次元への線形写像（3×2 行列）',
        flat: false,
        openFolder: true,
        playLinear: true,
        view: { dims: 3, half: 3 },
        items: [LIN_DEF('A=\\begin{pmatrix}1 & 0\\\\ 0 & 1\\\\ 1 & 1\\end{pmatrix}'), LIN_ROW('A', '#2d70b3')],
      },
      {
        // 2 次形式（文書 14 の LX10）: 写す行ではなく陰関数の曲線。式の下に種類（楕円・双曲線）と半軸、図に主軸（紫）と半軸の端の点。
        // b を再生すると、|b| < √2 の楕円から平行な 2 直線を通って双曲線に変わり、主軸が回る
        label: '2 次形式と 2 次曲線の主軸（楕円と双曲線）',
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
      { label: 'ε–δ 論法（1次関数 2x の極限）', flat: true, items: [{ latex: '\\lim_{x\\to1}2x' }] },
      { label: 'ε–N 論法（1/n の極限）', flat: true, items: [{ latex: 'a_n=\\frac{1}{n}' }, { latex: '\\lim_{n\\to\\infty}a_n' }] },
      { label: '振動して発散する数列（(−1)ⁿ と ε–N 論法）', flat: true, items: [{ latex: '\\lim_{n\\to\\infty}(-1)^n' }] },
      { label: '無限区間の広義積分（∫₀^∞ e⁻ᵗ dt と上端の極限）', flat: true, items: [{ latex: '\\lim_{x\\to\\infty}\\int_0^x e^{-t}\\,dt' }] },
      { label: '導関数の極限と平行移動（f(x) = x³）', flat: true, items: [
        { latex: 'a=2', param: 'a' }, { latex: 'f(x)=x^3' }, { latex: '\\lim_{x\\to0}f\\prime(x+a)' },
      ] },
      // ---- 文書 23 の ST11: 一様でない収束・テイラー展開の限界・多変数の極限・半分の合成 ----
      {
        label: '関数列 xⁿ の各点収束と不連続な極限',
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
        label: 'テイラー級数が元の関数に一致しない例（e^{−1/x²}）',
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
        label: '場合分けで定義した e^{−1/x²} と 4 次のテイラー多項式',
        flat: true,
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: String.raw`f\left(x\right)=\begin{cases}e^{-\frac{1}{x^2}}&x\ne0\\0&x=0\end{cases}`, options: { color: '#888888', visible: false } },
          { latex: String.raw`y=f\left(x\right)`, options: { color: '#c74440' } },
          { latex: String.raw`y=\operatorname{Taylor}\left(f,x,0,4\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: '2変数関数の極限が存在しない例（xy²/(x² + y⁴)）',
        flat: true,
        view: { dims: 3, half: 1 },
        items: [{ latex: String.raw`\lim_{(x, y) \to (0, 0)} \frac{x y^2}{x^2 + y^4}`, options: { color: '#c74440' } }],
      },
      {
        label: '原点で極限をもたない曲面（x²y/(x⁴ + y²)）',
        view: { dims: 3, half: 1 },
        items: [
          { latex: String.raw`z=\frac{x^2y}{x^4+y^2}`, options: { color: '#2d70b3', heightColor: 'viridis' } },
          { latex: String.raw`\lim_{\left(x,y\right)\to\left(0,0\right)}\frac{x^2y}{x^4+y^2}`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ヘッセ行列で判定できない停留点（4次関数）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: String.raw`z=x^4+y^4`, options: { color: '#2d70b3', opacity: 0.7 } },
          { latex: String.raw`z=x^4-y^4`, options: { color: '#388c46', opacity: 0.7 } },
          { latex: String.raw`z=-\left(x^4+y^4\right)`, options: { color: '#c74440', opacity: 0.7 } },
          { latex: String.raw`\operatorname{crit}\left(x^4-y^4\right)` },
        ],
      },
      {
        label: '関数の反復合成（合成の回数を実数に広げる）',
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
        label: '複素数列の軌道（回転と縮小の反復）',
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
        label: '1次関数の反復（数直線上の軌道と不動点）',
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
        label: '2元連立漸化式の軌道（平面の回転と縮小）',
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
        label: '階段図と不動点の安定性（1次関数の反復）',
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
        label: '3項間漸化式の軌道（隣り合う 2 項の平面）',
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
        label: '行列の反復と固有ベクトル（2次の対称行列）',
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
        label: '4項間漸化式の軌道と固有値（隣り合う 3 項の空間）',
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
        label: 'リカレンスネットワーク（1 次漸化式の数列）',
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
        label: 'ロジスティック写像の分岐図（周期倍化と周期窓）',
        flat: true,
        view: { dims: 3, half: 1, xy: [2.44, 4.06, -0.03, 1.03] },
        items: [
          { latex: 'F(x,r)=rx(1-x)', options: { visible: false } },
          { latex: '\\operatorname{bifurcation}\\left(F,0.2,2.5,4\\right)', options: { color: '#2d70b3', lineWidth: 1 } },
        ],
      },
      {
        label: 'リカレンスネットワーク（ロジスティック写像の周期）',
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
        label: 'グモウスキー–ミラ写像の軌道',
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
        label: 'ホパロン写像の軌道（平方根を含む漸化式）',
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
        label: 'コラッツ数列（初項と 1 に達するまでの回数）',
        flat: true,
        view: { dims: 3, half: 24 },
        items: [
          { latex: 'c_1=6', param: 'c1', options: { slider: { min: 1, max: 20, stepExpr: '1', step: 1, complex: false, stack: false } } },
          { latex: 'c_{n+1}=\\begin{cases}c_n/2&\\operatorname{mod}\\left(c_n,2\\right)=0\\\\3c_n+1&\\text{otherwise}\\end{cases}', options: { color: '#c74440', lineWidth: 6 } },
        ],
      },
      {
        label: '偶数項と奇数項を別々に定める漸化式',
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
        label: '2項間漸化式の極限（aₙ₊₁ = aₙ/2 + 1）',
        flat: true,
        view: { dims: 3, half: 12, xy: [-1, 14, -11, 11] },
        items: [
          { latex: 'a_1=8', param: 'a1', options: { slider: { min: -10, max: 10, complex: false, stack: false } } },
          { latex: 'a_{n+1}=\\frac{a_n}{2}+1', options: { color: '#c74440', lineWidth: 6 } },
          { latex: 'y=2', options: { color: '#888888', lineWidth: 1.5 } },
        ],
      },
      {
        label: '調和級数の発散と Σ1/n² の収束',
        flat: true,
        view: { dims: 3, half: 30 },
        items: [
          { latex: 's_n=\\sum_{k=1}^n\\frac{1}{k}', options: { color: '#2d70b3', lineWidth: 5 } },
          { latex: 'p_n=\\sum_{k=1}^n\\frac{1}{k^2}', options: { color: '#c74440', lineWidth: 5 } },
        ],
      },
      {
        label: 'マンデルブロ集合の境界の近似（|z₂₀| = 2 の曲線）',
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
        label: 'ローレンツ方程式（カオスと安定な平衡点）',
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
        label: '減衰振動（初期変位の異なる 3 つの解）',
        items: [
          {
            latex: "x''=-x-\\frac{x'}{5},\\ y'=1",
            options: { color: '#2d70b3', ranges: { t: ['0', '20'] }, ode: { init: ['\\left[1,2,3\\right]', '0', '-10'] } },
          },
        ],
      },
      {
        label: "方向場と解曲線（y′ = x − y）",
        items: [{ latex: "y'=x-y", options: { color: '#388c46', ode: { init: ['\\left[-4,-2,0,2,4\\right]'] } } }],
      },
      // 初期条件・境界条件を式に書く（#168）
      {
        label: '収穫項のあるロジスティック方程式',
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
        label: '境界値問題とシューティング法（解が 1 つ）',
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
        label: '境界値問題（解が無数にある場合）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-1, 4, -2.5, 2.5] },
        items: [{ latex: "y''+y=0,\\ y\\left(0\\right)=0,\\ y\\left(\\pi\\right)=0", options: { color: '#2d70b3' } }],
      },
      {
        label: '境界値問題（解が存在しない場合）',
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
        label: '方向場と解の漸近挙動（dy/dx = x² − y）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [
          { latex: String.raw`\frac{dy}{dx} = x^2 - y`, options: { color: '#388c46', ode: { init: ['\\left[-4,-2,0,2,4\\right]'] } } },
          { latex: String.raw`y=x^2-2x+2`, options: { color: '#888888', lineWidth: 6, opacity: 0.5 } },
        ],
      },
      {
        label: 'ファン・デル・ポール方程式（リミットサイクル）',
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
        label: '強制ダフィング方程式（周期外力によるカオス）',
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
        label: '振り子の相図（セパラトリクス）',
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
        label: '二重井戸の吸引域（減衰係数 c による変化）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'c=0.3', param: 'c', options: { slider: { min: 0.05, max: 1, complex: false, stack: false } } },
          { latex: "x'=y,\\ y'=x-x^3-cy", options: { color: '#2d70b3', basin: { time: 30 } } },
        ],
      },
      {
        label: '減衰振り子の吸引域',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 10, xy: [-10, 10, -6, 6] },
        items: [
          { latex: 'c=0.5', param: 'c', options: { slider: { min: 0.1, max: 1.5, complex: false, stack: false } } },
          { latex: "x'=y,\\ y'=-\\sin x-cy", options: { color: '#2d70b3', basin: { time: 30 } } },
        ],
      },
      {
        label: 'ダフィング方程式の吸引域（広い範囲の縞模様）',
        flat: true,
        view: { dims: 3, half: 10, xy: [-10, 10, -6, 6] },
        items: [{ latex: "x'=y,\\ y'=x-x^3-0.3y", options: { color: '#2d70b3', basin: { time: 30 } } }],
      },
      {
        label: 'ファン・デル・ポール方程式の吸引域',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [{ latex: "x'=y,\\ y'=\\left(1-x^2\\right)y-x", options: { color: '#2d70b3', basin: { time: 40 } } }],
      },
      // FTLE
      {
        label: '有限時間リアプノフ指数（定常なダブルジャイア）',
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
        label: '有限時間リアプノフ指数（周期的に揺れる渦）',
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
        label: '有限時間リアプノフ指数と鞍点の安定・不安定多様体',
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
        label: '線積分畳み込み法（減衰振り子の流れ）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [{ latex: '\\left(y,-\\sin x-0.2y\\right)', options: { color: '#2d70b3', field: { draw: 'both', count: 12 } } }],
      },
      {
        label: '線積分畳み込み法（同じ向きに回る 2 つの渦）',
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
        label: 'ローレンツ方程式の水平断面の流れ（z = c）',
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
        label: 'ポアンカレ断面（ローレンツ方程式と平面 z = 27）',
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
        label: 'ストロボ写像（上田の方程式のカオス）',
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
        label: 'ポアンカレ断面（エノン–ハイレス系）',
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
        label: '上下へ広がるらせんの流線 (−y, x, 0.2z)',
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
        label: 'ヴィヴィアーニの曲線（球面と円柱面の交線）',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'x^2+y^2+z^2=4', options: { color: '#2d70b3', opacity: 0.3 } },
          { latex: 'x^2+y^2=2x', options: { color: '#388c46', opacity: 0.3 } },
          { latex: 'x^2+y^2+z^2=4,x^2+y^2=2x', options: { color: '#c74440', lineWidth: 6 } },
        ],
      },
      {
        label: '連立方程式 sin x = cos y = tan z の解曲線',
        items: [{ latex: '\\sin x=\\cos y=\\tan z', options: { color: '#6042a6', lineWidth: 4 } }],
      },
      { label: '連続する不等式の領域 x ≤ y ≤ z', items: [{ latex: 'x\\le y\\le z', options: { color: '#c74440' } }] },
      {
        label: 'シュタインメッツの立体（連立不等式・半径 3）', view: { dims: 3, half: 4 },
        items: [{ latex: 'x^2+y^2\\le9,x^2+z^2\\le9', options: { color: '#fa7e19' } }],
      },
      {
        label: '不等式の領域 0 ≤ z ≤ sin x cos y',
        items: [{ latex: '0\\le z\\le\\sin x\\cos y', options: { color: '#2d70b3' } }],
      },
      { label: '半球面 x² + y² + z² = 4, z ≥ 0', view: { dims: 3, half: 3 }, items: [{ latex: 'x^2+y^2+z^2=4,z\\ge0', options: { color: '#388c46' } }] },
      {
        label: '連立した条件による線分と点', view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'y=x,z=0,0\\le x\\le1', options: { color: '#c74440', lineWidth: 5 } },
          { latex: 'x=y=z=1', options: { color: '#2d70b3', lineWidth: 6 } },
        ],
      },
      // ---- 文書 23 の ST9: 波括弧で並べた連立・集合の書き方 ----
      {
        label: '連立方程式の解（球面と 2 枚の平面の共通点）',
        view: { dims: 3, half: 4 },
        items: [
          { latex: 'x^2+y^2+z^2=9', options: { color: '#2d70b3', opacity: 0.2 } },
          { latex: String.raw`\begin{cases} x^2 + y^2 + z^2 = 9 \\ x + y + z = 3 \\ x - y = 0 \end{cases}`, options: { color: '#c74440', lineWidth: 8 } },
        ],
      },
      {
        label: '円柱体の連立不等式（底面と高さの条件）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\begin{cases} x^2 + y^2 \le 1 \\ 0 \le z \le 2 \end{cases}`, options: { color: '#fa7e19' } }],
      },
      {
        label: '楕円体の上半分の連立不等式',
        view: { dims: 3, half: 2.5 },
        items: [{ latex: String.raw`\begin{cases} \frac{x^2}{4} + \frac{y^2}{2} + z^2 \le 1 \\ z \ge 0 \end{cases}`, options: { color: '#388c46' } }],
      },
      {
        label: '四面体の連立不等式（座標が 0 以上で和が 1 以下）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`\begin{cases} x \ge 0 \\ y \ge 0 \\ z \ge 0 \\ x + y + z \le 1 \end{cases}`, options: { color: '#6042a6' } }],
      },
      {
        label: '集合の内包的記法による平面 2x − y + 3z = 1',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\left\{ (x, y, z) \in \mathbb{R}^3 \;\middle|\; 2x - y + 3z = 1 \right\}`, options: { color: '#2d70b3' } }],
      },
      {
        label: '閉球の定義 B̄₂(0)（ノルムによる条件）',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`\overline{B}_2(\bm{0}) = \left\{ \bm{x} \in \mathbb{R}^3 \;\middle|\; \|\bm{x}\| \le 2 \right\}`, options: { color: '#c74440' } }],
      },
      {
        label: '区間の直積による直方体',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`Q = [-1, 1] \times [0, 2] \times [-0.5, 1.5]`, options: { color: '#fa7e19' } }],
      },
      {
        label: '1 点だけからなる集合',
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
        label: '三次関数の極大・極小と零点（y = x³ − 3x）', view: { dims: 3, half: 3.5 },
        flat: true,
        items: [{ latex: 'y=x^3-3x', options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: '円と直線の交点（x² + y² = 4 と y = x）', view: { dims: 3, half: 3 },
        flat: true,
        items: [
          { latex: 'x^2+y^2=4', options: { color: '#c74440', lineWidth: 3 } },
          { latex: 'y=x', options: { color: '#2d70b3', lineWidth: 3 } },
        ],
      },
      {
        label: 'リサジュー図形 1:2（極値と自己交点）', view: { dims: 3, half: 1.5 },
        flat: true,
        items: [{ latex: '\\left(\\cos t,\\sin 2t\\right)', options: { color: '#6042a6', lineWidth: 3, ranges: { t: TWO_PI } } }],
      },
      {
        label: 'パスカルの蝸牛形 r = 1 + 0.5 cos θ の極値', view: { dims: 3, half: 2 },
        flat: true,
        items: [{ latex: 'r=1+0.5\\cos\\theta', options: { color: '#388c46', lineWidth: 3 } }],
      },
      {
        label: '定義域を制限した放物線（端点の ○ と ●）', view: { dims: 3, half: 1.5 },
        flat: true,
        items: [{ latex: 'y=x^2\\left\\{0<x\\le1\\right\\}', options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: '連立不等式の領域（境界を含む）', view: { dims: 3, half: 1.5 },
        flat: true,
        items: [{ latex: 'y\\le x,y\\ge x^2', options: { color: '#2d70b3' } }],
      },
      {
        label: '連立不等式の領域（境界を含まない）', view: { dims: 3, half: 1.5 },
        flat: true,
        items: [{ latex: 'y<x,y>x^2', options: { color: '#fa7e19' } }],
      },
      {
        label: '絶対値関数と直線の重なり（y = |x| と y = x）',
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
        label: 'アルキメデスの螺旋（極方程式 r = θ）',
        items: [{ latex: 'r=\\theta', options: { color: '#c74440', lineWidth: 4 } }],
        flat: true,
      },
      {
        label: '球座標の曲面 r = 1 + (sin 3θ sin 4φ)/3', view: { dims: 3, half: 2 },
        items: [{ latex: 'r=1+\\frac{\\sin\\left(3\\theta\\right)\\sin\\left(4\\phi\\right)}{3}', options: { color: '#2d70b3' } }],
      },
      {
        label: '球座標での直線 (t, t, t) の像',
        items: [{ latex: '\\left(t,t,t\\right)', options: { color: '#c74440', lineWidth: 4, ranges: { t: ['0', '5'] } } }],
        coord: { preset: 'sphere', morph: 0, play: true },
      },
      {
        label: '球座標の座標曲面 r = 2（球面）', view: { dims: 3, half: 3 },
        items: [{ latex: 'x=2', options: { color: '#2d70b3' } }],
        coord: { preset: 'sphere', morph: 1 },
      },
      {
        label: '円柱座標の曲面 r = 1 + cos 3θ', view: { dims: 3, half: 3 },
        items: [{ latex: 'x=1+\\cos\\left(3y\\right)', options: { color: '#388c46' } }],
        coord: { preset: 'cylinder', morph: 1 },
      },
      {
        label: '四葉のバラ曲線（極座標の r = cos 2θ）', view: { dims: 3, half: 1.5 },
        items: [{ latex: 'x=\\cos\\left(2y\\right)', options: { color: '#6042a6', lineWidth: 4 } }],
        // 半径の負の側も描く（r < 0 の所が残りの 2 枚の花びら）
        coord: { preset: 'cylinder', morph: 0, play: true, flat: true, ranges: [['-5', '5'], ['0', '2\\pi'], ['-5', '5']] },
      },
      {
        label: 'トーラス座標の座標曲面 τ = 1', view: { dims: 3, half: 3 },
        items: [{ latex: '\\tau=1', options: { color: '#fa7e19' } }],
        coord: { preset: 'toroidal', morph: 0, play: true },
      },
      {
        label: '楕円座標の座標曲線 μ = 1', view: { dims: 3, half: 3 },
        items: [{ latex: '\\mu=1', options: { color: '#c74440', lineWidth: 4 } }],
        coord: { preset: 'ellipticCylinder', morph: 0, play: true, flat: true },
      },
      // ---- 文書 23 の ST8: θ・φ・ρ で自動で極・円柱・球座標になる式と、曲がった方眼の媒介変数の面 ----
      {
        label: '五葉のバラ曲線 r = cos 5θ',
        flat: true,
        view: { dims: 3, half: 1.2 },
        items: [{ latex: String.raw`r = \cos(5\theta)`, options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: 'カージオイド r = 1 − cos θ',
        flat: true,
        view: { dims: 3, half: 2.2, xy: [-2.6, 0.9, -1.6, 1.6] },
        items: [{ latex: String.raw`r = 1 - \cos\theta`, options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: '円柱座標の常螺旋面 z = θ',
        view: { dims: 3, half: 6.5 },
        items: [{ latex: String.raw`z = \theta`, options: { color: '#6042a6' } }],
      },
      {
        label: '円柱座標の曲面 z = sin 4θ / (1 + r²)',
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z = \frac{\sin(4\theta)}{1 + r^2}`, options: { color: '#1a9ea0' } }],
      },
      {
        label: '球座標の曲面 ρ = sin 2φ',
        view: { dims: 3, half: 1.2 },
        items: [{ latex: String.raw`\rho = \sin(2\phi)`, options: { color: '#fa7e19' } }],
      },
      {
        label: '放物線座標の格子線',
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
        label: '楕円座標の格子線（共焦点の楕円と双曲線）',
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
        label: 'オイラーの公式と単位円・らせん',
        items: [
          { latex: 'e^{it}', options: { color: '#c74440', lineWidth: 4, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
          {
            latex: 'e^{it}',
            options: { color: '#2d70b3', lineWidth: 3, complexMode: 'param', ranges: { t: ['0', '4\\pi'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '複素数の 2 乗と逆数（絶対値と偏角の変化）',
        items: [
          { latex: 'c=0.8+0.6i', param: 'c' },
          { latex: 'c', options: { color: '#c74440', lineWidth: 4 } },
          { latex: 'c^2', options: { color: '#2d70b3', lineWidth: 4 } },
          { latex: '\\frac{1}{c}', options: { color: '#388c46', lineWidth: 4 } },
          { latex: 'e^{it}', options: { color: '#000000', lineWidth: 1.5, ranges: { t: TWO_PI, u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: '2 乗写像による右半平面の格子の像（放物線）',
        items: [
          {
            latex: '\\left(u+iv\\right)^2',
            options: { color: '#388c46', opacity: 0.35, ranges: { t: TWO_PI, u: ['0', '1.5'], v: ['-1.5', '1.5'] } },
          },
        ],
      },
      {
        label: '留数定理（積分路の半径と極 0・2）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 4, -4, 7] },
        integral: 1,
        items: [
          { latex: 'a=1', param: 'a', options: { slider: { min: 0.5, max: 3.5, complex: false, stack: false } } },
          { latex: '\\oint_{\\left|z\\right|=a}\\frac{z+1}{z\\left(z-2\\right)}\\,dz', options: { color: '#c74440' } },
        ],
      },
      {
        label: '留数定理による実積分（半円の積分路）',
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
        label: '多価関数 √z の複素線積分（解析接続）',
        flat: true,
        view: { dims: 3, half: 2 },
        integral: 1,
        items: [{ latex: '\\oint_{\\left|z\\right|=1}\\sqrt{z}\\,dz', options: { color: '#c74440' } }],
      },
      {
        label: '共役複素数 z̄ の線積分（円弧に沿う値）',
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
        label: '対数の主値 Log(z²) と 2 Log z の違い',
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
        label: 'ガンマ関数の直線 1 + it 上の絶対値',
        items: [
          {
            latex: '\\Gamma\\left(1+it\\right)',
            options: { color: '#6042a6', lineWidth: 4, complexMode: 'abs', ranges: { t: ['-4', '4'], u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: '複素数の等式が表す空間曲線（らせんと放物線）',
        view: { dims: 3, half: 3 },
        items: [
          { latex: 'e^{ix}=y+iz', options: { color: '#c74440', lineWidth: 4 } },
          { latex: '\\left(x+iy\\right)^2-z=0', options: { color: '#2d70b3', lineWidth: 4 } },
        ],
      },
      { label: 'ガンマ関数の絶対値（複素平面の上のグラフ）', items: [{ latex: 'z=\\left|\\Gamma\\left(x+iy\\right)\\right|', options: { color: '#fa7e19' } }] },
      {
        label: 'ガンマ関数の偏角と絶対値',
        items: [{ latex: 'z=\\Gamma\\left(x+iy\\right)', options: { complexMode: 'abs' } }],
      },
      {
        // リーマン面（文書 1 の R2）: 2 つの値 ±√z を 2 枚の面にして、原点の周りでつなげる。高さ Re √z、隠れた座標 w に Im √z。
        // z と w の回転を再生すると、3 次元で交わって見える所（負の実軸の上）が 4 次元では離れているのが見える
        label: '√z のリーマン面の 4 次元表示',
        view: { dims: 4, half: 3, play: ZW },
        items: [{ latex: 'z=\\sqrt{x+iy}', options: { complexMode: 're', riemannSurface: true } }],
      },
      {
        // 3 枚・分岐点 3 つ（1・ω・ω²）。リーマン・フルヴィッツで χ = 3 − 3·2 = −3
        label: '∛(z³ − 1) のリーマン面（3 葉と 3 つの分岐点）',
        // 分岐点は |z| = 1 の上なので、狭い範囲で見る（既定の ±10 では 3 枚の平面に見える）
        view: { dims: 3, half: 2 },
        items: [{ latex: 'z=\\sqrt[3]{\\left(x+iy\\right)^3-1}', options: { complexMode: 're', riemannSurface: true } }],
      },
      {
        // ⚙「z を複素数 x + iy として読む」（文書 6 の Z6）: 式の欄は f(z) のまま、z = f(x + iy) として色分けする。
        // 2D は偏角の色の塗り（複素積分の図の下敷きと同じ）。極 ±i の周りで虹色が 1 周する（向きは零点と逆）
        label: '有理関数 1/(1 + z²) の偏角と 1 位の極',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: '\\frac{1}{1+z^2}', options: { complexZ: true, complexMode: 'abs' } }],
      },
      {
        // 同じ ⚙ でリーマン面（文書 1 の R2）も使える: 2 枚・分岐点 ±1（e = 2）。無限遠では枝が入れ替わらないので、閉じた面は球（種数 0）
        label: '√(z² − 1) のリーマン面（分岐点 ±1）',
        view: { dims: 3, half: 2.5 },
        items: [{ latex: '\\sqrt{z^2-1}', options: { complexZ: true, complexMode: 're', riemannSurface: true } }],
      },
      {
        // 方程式で書くリーマン面（文書 1 の R4・D5）: w³ + w = z は w を z の主値の式で書けない。3 枚・分岐点 ±2i/(3√3)（e = 2）。
        // 無限遠で 3 枚が巡回する（e = 3）ので、閉じた面は球（種数 0）
        label: '3 次方程式 w³ + w = z のリーマン面',
        view: { dims: 3, half: 2 },
        items: [{ latex: '\\left\\{\\left(z,w\\right)\\mid w^3+w=z\\right\\}', options: { riemannSurface: true } }],
      },
      { label: 'ゼータ関数の絶対値（複素平面の上のグラフ）', items: [{ latex: 'z=\\left|\\zeta\\left(x+iy\\right)\\right|', options: { color: '#2d70b3' } }] },
      {
        label: '円形膜の軸対称な振動（ベッセル関数 J₀）',
        items: [{ latex: 'z=2\\operatorname{besselJ}\\left(0,2\\sqrt{x^2+y^2}\\right)', options: { color: '#c74440' } }],
      },
      {
        label: '球面調和関数 Y₃² の実部（方向ごとの大きさ）',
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
        label: '複素平面の点と共役複素数・2 乗',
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
        label: '1 の 3 乗根（z³ = 1 の複素数解）',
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
        label: '超越方程式 eᶻ = z の複素数解',
        flat: true,
        view: { dims: 3, half: 16, xy: [-6, 8, -16, 16] },
        items: [{ latex: String.raw`z\in\mathbb C` }, { latex: 'e^z=z', options: { color: '#c74440', lineWidth: 4 } }],
      },
      {
        label: '回転するベクトルの和（振動数 1・3・−5）',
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
        label: 'ジューコフスキー翼（中心の位置と反り・厚み）',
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
        label: '有理関数 1/(z² + 1) の絶対値と極 ±i',
        view: { dims: 3, half: 2.5 },
        items: [{ latex: String.raw`z = \left| \frac{1}{(x + iy)^2 + 1} \right|`, options: { color: '#2d70b3' } }],
      },
      {
        label: '除去可能特異点と極',
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`z=\frac{\left(x+iy\right)^2-1}{\left(x+iy\right)-1}`, options: { color: '#388c46', complexMode: 'abs' } },
          { latex: String.raw`z=\frac{1}{\left(x+iy\right)-1}`, options: { color: '#c74440', complexMode: 'abs' } },
        ],
      },
      {
        label: '真性特異点の近くの値（e^(1/z) の実部）',
        flat: true,
        view: { dims: 3, half: 0.6 },
        items: [{ latex: String.raw`z = \operatorname{Re}\left(e^{\frac{1}{x+iy}}\right)`, options: { color: '#6042a6', heightColor: 'signed', bands: 12 } }],
      },
      {
        // 2・3 行目は足した行（円環の内と外の極）
        label: 'ローラン展開の収束する円環（1 < |z| < 2）',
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
        label: '偏角の主値の不連続（Arg(z̄ + 1) の項をもつ面）',
        view: { dims: 3, half: 4, xy: [-4, 2, -1.5, 1.5] },
        items: [
          {
            latex: String.raw`z = \operatorname{Re}\left(\sin(x + iy)\right) + \operatorname{Arg}\left(\overline{x + iy} + 1\right)`,
            options: { color: '#fa7e19' },
          },
        ],
      },
      {
        label: '分岐切断（√(z² − 1) の主値の虚部）',
        flat: true,
        view: { dims: 3, half: 2.5 },
        items: [{ latex: String.raw`z = \operatorname{Im}\left(\sqrt{(x+iy)^2 - 1}\right)`, options: { color: '#1a9ea0', heightColor: 'signed', bands: 12 } }],
      },
      {
        label: '単位円板のポアソン核',
        view: { dims: 3, half: 3, xy: [-1.5, 1.5, -1.5, 1.5] },
        items: [{ latex: String.raw`z = \frac{1 - (x^2+y^2)}{1 - 2x + x^2 + y^2}`, options: { color: '#c74440' } }],
      },
      {
        label: 'アポロニウスの円と絶対値 |(z − 1)/(z + 1)|',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z = \left| \frac{(x+iy) - 1}{(x+iy) + 1} \right|`, options: { color: '#2d70b3', heightColor: 'viridis', bands: 10 } }],
      },
      {
        label: 'ケイリー変換の偏角の等高線（±i を通る円弧）',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z = \operatorname{Arg}\left(\frac{(x+iy) - i}{(x+iy) + i}\right)`, options: { color: '#6042a6', heightColor: 'signed', bands: 12 } }],
      },
      {
        label: 'メビウス変換 (z − 1)/(z + 1) の格子の像',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: String.raw`z\mapsto\frac{z-1}{z+1}`, options: { color: '#2d70b3' } }],
      },
      {
        label: '複素線積分 ∮ dz/(z − a)（極と閉曲線の位置）',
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
        label: '√z のリーマン面の実部（2 枚の葉）',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( r\cos\theta, r\sin\theta, \sqrt{r}\cos\frac{\theta}{2} \right)`,
            options: { color: '#2d70b3', ranges: { r: ['0', '2'], theta: ['0', '4\\pi'] } },
          },
        ],
      },
      {
        label: 'log z のリーマン面（偏角を高さとする常らせん面）',
        view: { dims: 3, half: 6 },
        items: [
          {
            latex: String.raw`\left( r\cos\theta, r\sin\theta, \theta \right)`,
            options: { color: '#388c46', ranges: { r: ['0', '3'], theta: ['-2\\pi', '2\\pi'] } },
          },
        ],
      },
      {
        label: '複素数の円 x² + y² = 1 の断面（円と双曲線）',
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
        label: '4次元の超球の断面（w を固定）', view: { dims: 4, half: 3 },
        dims: 4,
        items: [{ latex: 'x^2+y^2+z^2+w^2=4', options: { color: '#2d70b3' } }],
      },
      {
        label: 'x² + y² + z² の等値面（同心球面）',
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
        label: 'sin x sin y sin z の透過表示',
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
        label: '3 変数関数の最大値投影',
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
        label: 'ジャイロイドの式の値の分布（霧による表示）',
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
        label: '複素数値の式の零点集合 (x + iy)³ − z² = 1/2',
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
        label: '複素数値関数の絶対値の最小値投影',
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
        label: 'sin x + cos y + z の断面の色分け',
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
        label: 'クリフォードトーラス（円の直積）の4次元回転', view: { dims: 4, half: 3 },
        dims: 4,
        items: [
          {
            latex: '\\left(2\\cos u,2\\sin u,\\cos v,\\sin v\\right)',
            options: { color: '#6042a6', opacity: 0.6 },
          },
        ],
      },
      {
        label: '正八胞体（4次元の立方体）の頂点と辺の投影',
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
        label: '3次元球面 S³ の断面（赤道から極まで）',
        view: { dims: 4, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: 'x^2+y^2+z^2+w^2=1', options: { color: '#2d70b3', opacity: 0.85 } }],
      },
      {
        label: '4次元の単体の断面（連立不等式）',
        view: { dims: 4, rotation: { 0: -90 }, half: 1.2, playSlice: 3, sliceRange: [-0.1, 1.1] },
        items: [
          {
            latex: String.raw`\begin{cases} x \ge 0 \\ y \ge 0 \\ z \ge 0 \\ w \ge 0 \\ x + y + z + w \le 1 \end{cases}`,
            options: { color: '#fa7e19', opacity: 0.8 },
          },
        ],
      },
      {
        label: '正十六胞体の断面（座標の絶対値の和が一定）',
        view: { dims: 4, half: 2.5, playSlice: 3, sliceRange: [-2.4, 2.4] },
        items: [{ latex: '|x| + |y| + |z| + |w| = 2', options: { color: '#6042a6', opacity: 0.85 } }],
      },
      {
        label: '正八胞体の断面（対角線に垂直に切る）',
        view: { dims: 4, rotation: { [XW]: 30, [YW]: 35.26, [ZW]: 45 }, perspective: 0, half: 2.2, playSlice: 3, sliceRange: [-2.1, 2.1] },
        items: [{ latex: String.raw`\max(|x|, |y|, |z|, |w|) = 1`, options: { color: '#2d70b3', opacity: 0.85 } }],
      },
      {
        label: 'デュオシリンダーの境界と円柱の断面（max の陰関数）',
        view: { dims: 4, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: String.raw`\max(x^2+y^2, z^2+w^2) = 1`, options: { color: '#fa7e19', opacity: 0.85 } }],
      },
      {
        label: '4次元の二次錐の断面（一葉双曲面と円錐面）',
        view: { dims: 4, half: 3, playSlice: 3, sliceRange: [-2, 2] },
        items: [{ latex: 'x^2 + y^2 - z^2 - w^2 = 0', options: { color: '#388c46', opacity: 0.85 } }],
      },
      {
        label: 'クリフォードトーラスの断面（連立方程式）',
        view: { dims: 4, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: String.raw`\begin{cases} x^2 + y^2 = 1 \\ z^2 + w^2 = 1 \end{cases}`, options: { color: '#c74440', lineWidth: 4 } }],
      },
      {
        label: 'クリフォードトーラスの媒介変数表示と透視投影',
        view: { dims: 4, rotation: { [YZ]: 20 }, perspective: 30, half: 2, play: XW },
        items: [
          {
            latex: String.raw`(\cos t_1, \sin t_1, \cos t_2, \sin t_2)`,
            options: { color: '#6042a6', opacity: 0.7, grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 16, w: 16, width: 1 }, ranges: { t1: TWO_PI, t2: TWO_PI } },
          },
        ],
      },
      {
        label: '4次元の透視投影と平行投影の比較',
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
        label: 'クラインの壺の4次元への埋め込み',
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
        label: '3次元球面 S³ の中の入れ子のトーラス（ホップ）',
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
        label: '√z のリーマン面（z = w² のグラフ）',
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
        label: 'フェルマー三次曲線の媒介変数表示（9 枚の面）',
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
        label: 'sin x + sin y + sin z の等値面',
        dims: 4,
        items: [{ latex: 'w=\\sin x+\\sin y+\\sin z', options: { color: '#fa7e19' } }],
      },
      {
        label: '5次元の超球の断面（w と w₂ を固定）', view: { dims: 5, half: 4 },
        dims: 5,
        items: [{ latex: 'x^2+y^2+z^2+w^2+w_2^2=9', options: { color: '#2d70b3' } }],
      },
      // ---- 文書 23 の ST16 ----
      {
        label: 'ホップファイブレーション（立体射影したトーラス）',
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
        label: '複素関数 z² のグラフ（4 次元の曲面）',
        view: { dims: 4, rotation: { [YZ]: 0 }, perspective: 0, half: 2.5, play: ZW },
        items: [
          {
            latex: String.raw`(u, v, u^2 - v^2, 2 u v)`,
            options: { color: '#c74440', opacity: 0.8, grid: { enabled: true, x: 1, y: 1, z: 0, u: 12, v: 12, w: 12, width: 1 }, ranges: { u: ['-1.5', '1.5'], v: ['-1.5', '1.5'] } },
          },
        ],
      },
      {
        label: 'SU(2) の断面（|α|² + |β|² = 1 と円柱面）',
        view: { dims: 5, half: 1.5, playSlice: 3, sliceRange: [-1.2, 1.2] },
        items: [{ latex: '|x + iw|^2 + |y + iw_2|^2 = 1', options: { color: '#388c46', opacity: 0.85 } }],
      },
      {
        label: 'フェルマー三次曲面の断面（3 つの複素変数）',
        view: { dims: 6, half: 3, playSlice: 3, sliceRange: [-1, 1] },
        items: [{ latex: '(x + iw)^3 + (y + iw_2)^3 + (z + iw_3)^3 = 1', options: { color: '#6042a6', opacity: 0.85 } }],
      },
      // ---- 多変数関数の定義の行の見方（文書 44 の CN11） ----
      {
        label: '4 変数関数の等位集合とその断面',
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: String.raw`f\left(x,y,z,w\right)=x^2+y^2-z^2+w`,
            options: { color: '#2d70b3', opacity: 0.85, multiRow: { view: 'level', c: [2], at: [1], part: 0 } },
          },
        ],
      },
      {
        label: 'ベクトル値関数の等位集合（円柱面と平面の交線）',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`F\left(x,y,z\right)=\left(x^2+y^2,x+y+z\right)`,
            options: { color: '#c74440', lineWidth: 5, multiRow: { view: 'curve', c: [4, 0], at: [], part: 0 } },
          },
        ],
      },
      {
        label: '4次元の 8 の字曲線（4 つ目の成分を色で表示）',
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
        label: '正八胞体の 24 枚の面の投影',
        items: [cube(4, '#2d70b3', 0.3)],
        view: { dims: 4, rotation: { [XW]: 20, [YZ]: 20 }, perspective: 40, half: 2.5, play: XW },
      },
      {
        label: '正八胞体の射影の外形（xw 平面での回転）',
        items: [{ ...cube(4, '#2d70b3', 0.45), options: { ...cube(4, '#2d70b3', 0.45).options, apparent: 'outline' } }],
        view: { dims: 4, rotation: { [XW]: 20 }, perspective: 0, half: 2.5, play: XW },
      },
      {
        label: '正八胞体の射影と断面の比較（xw 平面で 20° 回転）',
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
        label: '5次元の p ノルムの単位球面（番号つき座標と Σ）',
        items: [
          { latex: String.raw`x\in\mathbb{R}^5` },
          { latex: 'p=2', param: 'p', options: { slider: { min: 1, max: 8, complex: false, stack: false, step: 0.05, stepExpr: '0.05' } } },
          { latex: String.raw`\sum_{j=1}^{5}|x_j|^p=1`, options: { color: '#388c46', opacity: 0.85 } },
        ],
        view: { dims: 5, half: 1.4 },
      },
      {
        label: '3次元への射影とファイバー（射影の 1 点に対応する w の個数）',
        items: [{ latex: 'x^2+y^2+z^2+\\left(w^2-1\\right)^2=1', options: { color: '#2d70b3', opacity: 0.85 } }],
        view: { dims: 4, half: 1.6, playSlice: 3, sliceRange: [-1.5, 1.5] },
      },
      ...COMPLEX_SOURCES,
      {
        label: '変数の宣言 ℝ⁴ と ℂ² の比較（w = z² − 1）',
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
        label: '球と区間の直積の断面（連立不等式）',
        items: [{ latex: String.raw`x^2+y^2+z^2\le1,\ w^2\le1`, options: { color: '#388c46' } }],
        view: { dims: 4, half: 1.6, playSlice: 3, sliceRange: [-1.6, 1.6] },
      },
      {
        label: '螺旋階段状の曲面（幅が角に比例する範囲）',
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
        label: '楕円曲線 w² = z³ − az の ℂ² での断面',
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
        label: 'デュオシリンダーの射影（円板の直積と円柱）',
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
        label: '正八胞体の断面（45° 回転した立方体を w で切る）',
        // w のスライダーで切った立体（xw 45° なので w = 0 で x の半幅 √2）。w の ▶ は利用者が押す（今のサンプルと同じ）
        items: [{ ...cube(4, '#2d70b3', 0.45), options: { ...cube(4, '#2d70b3', 0.45).options, apparent: 'section' } }],
        view: { dims: 4, rotation: { [XW]: 45 }, perspective: 0, half: 2.5 },
      },
      {
        label: '5次元の立方体の 80 枚の面の投影',
        items: [cube(5, '#6042a6', 0.2)],
        view: { dims: 5, rotation: { [XW]: 20, [YZ]: 20, [YW2]: 35 }, perspective: 40, half: 3.5, play: XW },
      },
      {
        label: 'デュオシリンダー（円板の直積の媒介変数表示）',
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
        label: '4次元の球の極座標表示（半径と 3 つの角度）', view: { dims: 4, half: 3 },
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
        label: 'エンネパー曲面のワイエルシュトラス表現',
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
        label: 'カテノイドのワイエルシュトラス表現',
        items: [
          {
            latex: '\\operatorname{weierstrass}\\left(\\frac{1}{z^2},z\\right)',
            options: { color: '#1a9ea0', curvature: 'mean', weierstrassPolar: true, ranges: { t: TWO_PI, u: ['0.2', '5'], v: TWO_PI } },
          },
        ],
        view: { dims: 3, half: 3 },
      },
      {
        label: 'ヘリコイドのワイエルシュトラス表現',
        items: [
          {
            latex: '\\operatorname{weierstrass}\\left(\\frac{i}{z^2},z\\right)',
            options: { color: '#6042a6', curvature: 'mean', weierstrassPolar: true, ranges: { t: TWO_PI, u: ['0.2', '5'], v: ['-2\\pi', '2\\pi'] } },
          },
        ],
        view: { dims: 3, half: 7 },
      },
      {
        label: 'カテノイドの同伴族（ワイエルシュトラス表現）',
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
        label: 'シェルクの曲面の平均曲率（陰関数表示）',
        items: [{ latex: 'e^z\\cos y=\\cos x', options: { color: '#388c46', curvature: 'mean' } }],
        view: { dims: 3, half: 4.5 },
      },
      {
        label: 'ヘネベルク曲面のワイエルシュトラス表現',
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
        label: 'カテノイドの同伴族とガウス曲率（等長変形）',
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
        label: 'ヘリコイド（線織面としての極小曲面）',
        view: { dims: 3, half: 4 },
        items: [
          {
            latex: String.raw`(v\cos u,v\sin u,u)`,
            options: { color: '#6042a6', grid: { enabled: true, x: 1, y: 1, z: 0, u: 16, v: 8, w: 8, width: 1.5 }, ranges: { u: ['-2\\pi', '2\\pi'], v: ['-2', '2'] } },
          },
        ],
      },
      {
        label: 'エンネパー曲面のガウス曲率',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`(u-u^3/3+uv^2,v-v^3/3+u^2v,u^2-v^2)`,
            options: { color: '#2d70b3', curvature: 'gauss', ranges: { u: ['-1.6', '1.6'], v: ['-1.6', '1.6'] } },
          },
        ],
      },
      {
        label: 'ヘネベルク曲面の媒介変数表示（自己交差）',
        view: { dims: 3, half: 6 },
        items: [
          {
            latex: String.raw`(2\sinh u\cos v-2\sinh(3u)\cos(3v)/3,2\sinh u\sin v+2\sinh(3u)\sin(3v)/3,2\cosh(2u)\cos(2v))`,
            options: { color: '#b5651d', opacity: 0.9, ranges: { u: ['-0.9', '0.9'], v: TWO_PI } },
          },
        ],
      },
      {
        label: 'カタランの極小曲面（サイクロイドを含む曲面）',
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
        label: '擬球（トラクトリクスの回転面）',
        view: { dims: 3, half: 2.5 },
        items: [
          {
            latex: String.raw`(\cos u/\cosh v,\sin u/\cosh v,v-\tanh v)`,
            options: { color: '#1a9ea0', curvature: 'gauss', ranges: { u: TWO_PI, v: ['0.02', '4'] } },
          },
        ],
      },
      {
        label: 'ディニの曲面のガウス曲率',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`(\cos u\sin v,\sin u\sin v,\cos v+\ln(\tan(v/2))+0.2u)`,
            options: { color: '#388c46', curvature: 'gauss', ranges: { u: ['0', '4\\pi'], v: ['0.03', '1.5'] } },
          },
        ],
      },
      {
        label: 'クエンの曲面のガウス曲率',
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
        label: 'トーラスの展開図（正方形の辺の貼り合わせ）',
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
        label: 'メビウスの帯の展開図（向かい合う辺の逆向きの貼り合わせ）',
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
        label: '商空間 ℝ/ℤ の同値類と円周',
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
        label: '商空間 ℝ²/ℤ² の辺の点とトーラスへの変形',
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
        label: '商空間としてのメビウスの帯（同値な 2 点）',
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
        label: 'クラインの壺の展開図（4次元での貼り合わせ）',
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
        label: '8 の字型のクラインの壺の展開図（3次元へのはめ込み）',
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
        label: '球面の展開図（辺の貼り合わせと 1 点への収縮）',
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
          ['射影平面の展開図（ローマ曲面）', ROMAN, FLAT_PI, { u: PI_RANGE, v: PI_RANGE }, '#2d70b3'],
          ['射影平面の展開図（クロスキャップ）', CROSS_CAP, FLAT_PI, { u: PI_RANGE, v: PI_RANGE }, '#6042a6'],
          ['射影平面の展開図（ボーイ曲面）', BOY, FLAT_BOY, { u: HALF_PI, v: HALF_PI }, '#c74440'],
        ] as [string, string[], string[], Record<string, [string, string]>, string][]
      ).map(([label, model, flat, ranges, color]) => ({
        label,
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
        label: '閉曲面の分類と辺の語（種数 2 の閉曲面）',
        items: [surfaceRow('aba^{-1}b^{-1}cdc^{-1}d^{-1}', true)],
        view: { dims: 3, half: 3.5 },
      },
      {
        label: 'コーヒーカップとトーラスの同相',
        play: 's',
        openFolder: true,
        items: [
          SLIDER_S,
          ...cupToTorus(),
        ],
        view: { dims: 3, half: 2.5 },
      },
      {
        label: '球面の裏返し（スメールの定理）',
        play: 's',
        openFolder: true,
        items: sphereEversion(),
        view: { dims: 3, half: 2.9 },
      },
      {
        label: '球面からトーラスへの変化（オイラー標数）',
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
        label: '猿の鞍（退化した臨界点の判定）',
        view: { dims: 3, half: 1 },
        items: [
          { latex: String.raw`z = x^3 - 3 x y^2`, options: { color: '#b5651d', opacity: 0.85 } },
          { latex: String.raw`\operatorname{crit}\left(x^3-3xy^2\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: '4 次の鞍点（複素関数 z⁴ の実部）',
        view: { dims: 3, half: 1 },
        items: [
          { latex: String.raw`z = \operatorname{Re}\left((x + iy)^4\right)`, options: { color: '#6042a6', opacity: 0.85 } },
          { latex: 'z=0', options: { color: '#888888', opacity: 0.3 } },
        ],
      },
      {
        label: 'モース理論（トーラスの高さ関数と臨界点）',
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
        label: '立体射影の逆写像（平面から単位球面へ）',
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
        label: '3次曲線の尖点（y² − x³ の等高線）',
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
        label: 'D₄⁺ 型の退化した臨界点（x³ + xy²）',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`z = x^3 + x y^2`, options: { color: '#1a9ea0', opacity: 0.85 } },
          { latex: 'z=0', options: { color: '#888888', opacity: 0.3 } },
        ],
      },
      {
        label: 'D₄⁻ 型の退化した臨界点（x³ − xy²）',
        view: { dims: 3, half: 2 },
        items: [
          { latex: String.raw`z = x^3 - x y^2`, options: { color: '#2d70b3', opacity: 0.85 } },
          { latex: 'z=0', options: { color: '#888888', opacity: 0.3 } },
        ],
      },
      {
        label: 'E₆ 型特異点（x³ + y⁴ + z² = 0）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`x^3 + y^4 + z^2 = 0`, options: { color: '#fa7e19' } }],
      },
      {
        label: '種数 2 の閉曲面（多項式の陰関数）',
        view: { dims: 3, half: 1.5 },
        items: [{ latex: String.raw`\left((x^2 + y^2)^2 - x^2 + y^2\right)^2 + z^2 = 0.04`, options: { color: '#388c46', topology: true } }],
      },
      {
        label: 'ポアンカレ–ホップの定理（球面上のベクトル場）',
        view: { dims: 3, half: 1.6 },
        items: [
          { latex: String.raw`\bm{F}(x, y, z) = (2xz, 2yz, z^2 - x^2 - y^2)`, options: { color: '#2d70b3', field: { count: 6, unit: true } } },
          { latex: 'x^2+y^2+z^2=1', options: { color: '#888888', opacity: 0.6 } },
        ],
      },
      {
        label: 'メビウスの帯の媒介変数表示と縁',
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
        label: '8 の字型のクラインの壺の媒介変数表示',
        view: { dims: 3, half: 3.5 },
        items: [
          {
            latex: String.raw`((2+\cos(u/2)\sin v-\sin(u/2)\sin(2v))\cos u,(2+\cos(u/2)\sin v-\sin(u/2)\sin(2v))\sin u,\sin(u/2)\sin v+\cos(u/2)\sin(2v))`,
            options: { color: '#388c46', opacity: 0.85, topology: true, ranges: { u: TWO_PI, v: TWO_PI } },
          },
        ],
      },
      {
        label: 'トーラスの自己交差（中心の円の半径の変化）',
        play: 'a',
        openFolder: true,
        view: { dims: 3, half: 3.5 },
        items: [
          { latex: 'a=1.3', param: 'a', options: { slider: { min: 0.3, max: 2.5, complex: false, stack: false } } },
          { latex: String.raw`((a+\cos v)\cos u,(a+\cos v)\sin u,\sin v)`, options: { color: '#fa7e19', opacity: 0.85, ranges: { u: TWO_PI, v: TWO_PI } } },
        ],
      },
      {
        label: 'クリフォードトーラス（S³ の中の平坦トーラス）',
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
        label: '2 乗写像 z ↦ z² の格子の像',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [{ latex: 'z\\mapsto z^2', options: { color: '#2d70b3' } }],
      },
      {
        label: '指数関数と対数関数の写像（帯と円環）',
        flat: true,
        view: { dims: 3, half: 8 },
        items: [
          { latex: 'z\\mapsto e^z', options: { color: '#2d70b3', ranges: { re: ['-2', '2'], im: ['-3', '3'] } } },
          { latex: 'z\\mapsto\\ln z', options: { color: '#c74440', conformal: { polar: true }, ranges: { r: ['0.2', '2'], theta: ['-3', '3'] } } },
        ],
      },
      {
        label: '逆数の写像 1/z（極 z = 0）',
        flat: true,
        view: { dims: 3, half: 5 },
        items: [{ latex: 'z\\mapsto\\frac{1}{z}', options: { color: '#6042a6', ranges: { re: ['-2', '2'], im: ['-2', '2'] } } }],
      },
      {
        label: '正弦関数 sin z による帯の像',
        flat: true,
        view: { dims: 3, half: 4 },
        items: [{ latex: 'z\\mapsto\\sin z', options: { color: '#1a9ea0', ranges: { re: ['-1.5', '1.5'], im: ['-2', '2'] } } }],
      },
      {
        label: '平方根 √z の主値と分岐切断',
        flat: true,
        view: { dims: 3, half: 3 },
        items: [{ latex: 'z\\mapsto\\sqrt{z}', options: { color: '#b5651d', ranges: { re: ['-2', '2'], im: ['-2', '2'] } } }],
      },
      {
        label: '単位円板の自己同型（メビウス変換）',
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
        label: 'ジューコフスキー変換 z + 1/z による格子と円の像',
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
        label: '反転による円の像（直線になる場合）',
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
        label: 'ポアンカレ円板の双曲三角形（内角の和と面積）',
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
        label: 'ポアンカレ円板の等長変換と測地線',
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
      tilingSample('双曲平面の正七角形による敷き詰め {7, 3}', 7, 3, '#2d70b3'),
      tilingSample('双曲平面の正四角形による敷き詰め {4, 5}', 4, 5, '#388c46'),
      tilingSample('双曲平面の正六角形による敷き詰め {6, 4}', 6, 4, '#6042a6'),
      {
        label: 'ユークリッド平面の正方形による敷き詰め {4, 4}',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 2 },
        items: [...moveItems([-1, 1], false), { latex: `\\operatorname{tiling}\\left(4,4,${MOVE}\\right)`, options: { color: '#b5651d' } }, pointRow('s', '#000000')],
      },
      {
        label: '球面の敷き詰め {3, 5}（正二十面体の立体射影）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [...moveItems([-2, 2], false), { latex: `\\operatorname{tiling}\\left(3,5,${MOVE}\\right)`, options: { color: '#1a9ea0' } }, pointRow('s', '#000000')],
      },
      {
        label: '種数 2 の閉曲面と敷き詰め {8, 8}',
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
        label: '上半平面モデルの双曲三角形（内角の和と面積）',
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
        label: '上半平面モデルの敷き詰め {7, 3}（ケイリー変換）',
        flat: true,
        view: { dims: 3, half: 3, xy: [-3, 3, -0.3, 3.7] },
        items: [REAL_AXIS, { latex: '\\operatorname{tiling}\\left(7,3\\right)', options: { color: '#2d70b3', hyperbolicModel: 'upper' } }],
      },
      {
        label: 'シュレーフリ記号 {p, q} と敷き詰めの分類',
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
        label: 'アポロニウスのガスケット（互いに接する円の充填）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [integerSlider('n', 5, 0, 8), { latex: '\\operatorname{apollonius}\\left(n\\right)', options: { color: '#2d70b3', lineWidth: 1.5 } }],
      },
      // ---- 文書 23 の ST13: 測地線とホロサイクルを式で・一定の曲率の回転面・上半空間 ----
      {
        label: 'ポアンカレ円板の測地線（単位円に直交する円弧）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [RIM, { latex: String.raw`\begin{cases} (x - 1.5)^2 + (y - 1.5)^2 = 3.5 \\ x^2 + y^2 < 1 \end{cases}`, options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: 'ポアンカレ円板のホロサイクル（単位円に内接する円）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [RIM, { latex: String.raw`\left(x - \frac{1}{2}\right)^2 + y^2 = \frac{1}{4}`, options: { color: '#c74440', lineWidth: 3 } }],
      },
      {
        label: 'クライン模型の測地線（円板の弦）',
        flat: true,
        openFolder: true,
        view: DISK_VIEW,
        items: [RIM, { latex: String.raw`\begin{cases} y = 0.5x + 0.2 \\ x^2 + y^2 < 1 \end{cases}`, options: { color: '#388c46', lineWidth: 3 } }],
      },
      {
        label: '上半平面モデルの測地線（実軸に直交する半円）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 3, xy: [-2, 4, -0.5, 3.5] },
        items: [REAL_AXIS, { latex: String.raw`\begin{cases} (x - 1)^2 + y^2 = 4 \\ y > 0 \end{cases}`, options: { color: '#2d70b3', lineWidth: 3 } }],
      },
      {
        label: 'ポアンカレ円板の双曲距離（原点からの距離のグラフ）',
        view: { dims: 3, half: 2 },
        items: [{ latex: String.raw`z = 2\operatorname{artanh}\left(\sqrt{x^2 + y^2}\right)`, options: { color: '#6042a6' } }],
      },
      {
        // 2 行目は足した行（床の平面）
        label: '上半空間モデルの全測地的曲面（半球面）',
        openFolder: true,
        view: { dims: 3, half: 3 },
        items: [
          { latex: String.raw`\begin{cases} x^2 + y^2 + z^2 = 4 \\ z > 0 \end{cases}`, options: { color: '#2d70b3' } },
          { latex: 'z=0', options: { color: '#9a9aa2', opacity: 0.3 } },
        ],
      },
      {
        label: '双曲放物面の直線と漸近線',
        view: { dims: 3, half: 3 },
        items: [
          {
            latex: String.raw`(u + v, u - v, 4 u v)`,
            options: { color: '#1a9ea0', ranges: { u: ['-1', '1'], v: ['-1', '1'] }, grid: { enabled: true, x: 0, y: 0, z: 0, u: 10, v: 10, width: 1 } },
          },
        ],
      },
      {
        label: 'ガウス曲率 1 の回転面（紡錘形）',
        view: { dims: 3, half: 2.8 },
        items: [
          {
            latex: String.raw`\left( 0.7\sin u \cos v, 0.7\sin u \sin v, \int_0^u \sqrt{1 - 0.49\cos^2 t}\,dt \right)`,
            options: { color: '#fa7e19', ranges: { u: ['0', String.raw`\pi`], v: ['0', String.raw`2\pi`] } },
          },
        ],
      },
      {
        label: 'ガウス曲率 −1 の回転面（双曲面型）',
        view: { dims: 3, half: 2 },
        items: [
          {
            latex: String.raw`\left( 1.2\cosh u \cos v, 1.2\cosh u \sin v, \int_0^u \sqrt{1 - 1.44\sinh^2 t}\,dt \right)`,
            options: { color: '#c74440', ranges: { u: ['-0.73', '0.73'], v: ['0', String.raw`2\pi`] } },
          },
        ],
      },
      {
        label: 'ガウス曲率 −1 の回転面（円錐型）',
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
        label: '測地円の周の長さ（平面・球面・双曲平面の比較）',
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
        label: 'ギブズ現象（矩形波の部分和の行き過ぎ）',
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
        label: 'のこぎり波のフーリエ級数（周期 2π の x）',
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
        label: '三角波のフーリエ級数（|x| と係数の減り方）',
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
        label: 'フーリエ級数の周期の指定（x² と周期 4）',
        flat: true,
        openFolder: true,
        view: { dims: 3, half: 4, xy: [-6, 6, -1, 5] },
        items: [
          { latex: 'N=3', param: 'N', options: { slider: { min: 0, max: 30, complex: false, stack: false, stepExpr: '1', step: 1 } } },
          { latex: '\\operatorname{fourier}\\left(x^2,N,4\\right)', options: { color: '#6042a6' } },
        ],
      },
      {
        label: '周転円で描く曲線（e^(it) + 0.3e^(−4it)）',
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
        label: '周転円による折れ線の近似（星形）',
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
        label: '周転円で描く曲線（ハート形）',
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
        label: '周転円による手描きの線の近似（点のリスト）',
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
        label: 'フェイェール核（負にならない核と 1 周期の面積）',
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
        label: 'コッホ雪片（L システムによる n 段目の折れ線）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.2, 1.2, -1, 0.45] },
        items: [
          integerSlider('n', 4, 0, 7),
          { latex: String.raw`\operatorname{lsystem}\left(\text{F--F--F},\ \text{F=F+F--F+F},\ 60^{\circ},\ n,\ 3^{-n}\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'シェルピンスキーの三角形（反復関数系）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 0.97] },
        items: [
          ...SIERPINSKI_MAPS,
          integerSlider('n', 6, 0, 8),
          { latex: String.raw`\operatorname{ifs}\left(S_1,S_2,S_3,n\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'シェルピンスキーの矢じり曲線（L システム）',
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
        label: 'シェルピンスキーのカーペット（反復関数系）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [
          ...CARPET_MAPS,
          integerSlider('n', 4, 0, 5),
          { latex: String.raw`\operatorname{ifs}\left(a_1,a_2,a_3,a_4,a_5,a_6,a_7,a_8,n\right)`, options: { color: '#6042a6', fractal: { ifsPaint: true, palette: 'viridis' } } },
        ],
      },
      {
        label: '反復関数系によるカントール集合の近似',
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
        label: 'ドラゴン曲線（紙の折り目と L システム）',
        flat: true,
        view: { dims: 3, half: 1.3, xy: [-1.3, 1.3, -1.3, 1.3] },
        items: [
          integerSlider('n', 10, 0, 16),
          { latex: String.raw`\operatorname{lsystem}\left(\text{FX},\ \text{X=X+YF+,Y=-FX-Y},\ 90^{\circ},\ n,\ 2^{-\frac{n}{2}}\right)`, options: { color: '#c74440' } },
        ],
      },
      {
        label: 'ヒルベルト曲線（L システムによる近似）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [
          integerSlider('n', 5, 1, 8),
          { latex: String.raw`\operatorname{lsystem}\left(\text{A},\ \text{A=+BF-AFA-FB+,B=-AF+BFB+FA-},\ 90^{\circ},\ n,\ 2^{-n}\right)`, options: { color: '#388c46' } },
        ],
      },
      {
        label: 'バーンズリーのシダ（カオスゲーム）',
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
        label: 'マンデルブロ集合（脱出時間による塗り分け）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.5, 1, -1.25, 1.25] },
        items: [integerSlider('N', 200, 50, 2000), ...MANDELBROT_ROWS, { latex: String.raw`\operatorname{escape}\left(z_0,N\right)`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'ジュリア集合（連結な場合とカントール集合の場合）',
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
        label: 'マンデルブロ集合とジュリア集合の対応',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2.5, 1, -1.25, 1.25] },
        items: [...MANDELBROT_ROWS, { latex: String.raw`\operatorname{escape}\left(z_0,300\right)`, options: { color: '#2d70b3', fractal: { julia: true } } }],
      },
      {
        label: 'ニュートン法の吸引域（z³ − 1 の 3 つの根）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [CUBIC, integerSlider('N', 40, 10, 100), { latex: String.raw`\operatorname{newton}\left(f,N\right)`, options: { color: '#2d70b3' } }],
      },
      {
        label: 'ニュートン法による点の移動（z³ − 1 の根への収束）',
        flat: true,
        playIterate: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [CUBIC, { latex: String.raw`\operatorname{newton}\left(f,20\right)`, options: { color: '#2d70b3', fractal: { motion: true, color: 'root' } } }],
      },
      {
        label: '一般化ニュートン法（緩和係数 a と 1 次収束）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [
          CUBIC,
          { latex: 'a=0.5', param: 'a', options: { slider: { min: 0.1, max: 1.9, complex: false, stack: false } } },
          { latex: String.raw`\operatorname{newton}\left(f,100,a\right)`, options: { color: '#2d70b3', fractal: { outline: 0.6 } } },
        ],
      },
      {
        label: '2 変数のニュートン法（2 つの放物線の交点）',
        flat: true,
        view: { dims: 3, half: 4, xy: [-4, 3, -3, 3] },
        items: [
          { latex: String.raw`X\left(x,y\right)=x^2+y-1` },
          { latex: String.raw`Y\left(x,y\right)=y^2-x` },
          { latex: String.raw`\operatorname{newton}\left(\left(X,Y\right),40\right)`, options: { color: '#2d70b3' } },
        ],
      },
      {
        label: 'Nova フラクタル（定数を加えたニュートン法）',
        flat: true,
        view: { dims: 3, half: 2, xy: [-2, 2, -1.5, 1.5] },
        items: [
          { latex: String.raw`q_{n+1}=q_n-\frac{q_n^3-1}{3q_n^2}-0.4`, options: { color: '#888888' } },
          { latex: 'q_0=x+iy', options: { color: '#888888' } },
          { latex: String.raw`\operatorname{converge}\left(q_0,100\right)`, options: { color: '#2d70b3', fractal: { speed: true, palette: 'paleblue' } } },
        ],
      },
      {
        label: '割線法の吸引域（z³ − 1 の根）',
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
        label: 'バーニングシップ・フラクタル',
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
        label: 'ジュリア集合の軌道トラップ（十字形）',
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
        label: 'マンデルブロ集合の彩色（縞平均と周期）',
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
        label: 'ボックス次元と相似次元（シェルピンスキーの三角形）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 0.97] },
        items: [...SIERPINSKI_MAPS, { latex: String.raw`\operatorname{ifs}\left(S_1,S_2,S_3\right)`, options: { color: '#c74440', ifsPoints: 1000000, dimension: true } }],
      },
      {
        label: 'メンガーのスポンジ（n 段目の近似）',
        view: { dims: 3, half: 1.2 },
        items: [
          integerSlider('n', 3, 0, 5),
          { latex: String.raw`\operatorname{menger}\left(n\right)`, options: { color: '#b0b8c0', fractal: { paint3d: 'steps', palette: 'magma', period: 64, reverse: true, clamp: true } } },
        ],
      },
      {
        label: 'マンデルバルブ（球座標による 3 次元の反復）',
        view: { dims: 3, half: 1.5 },
        items: [
          { latex: 'p=8', param: 'p', options: { slider: { min: 2, max: 12, complex: false, stack: false } } },
          { latex: String.raw`\operatorname{mandelbulb}\left(p,10\right)`, options: { color: '#c08040', fractal: { paint3d: 'trap', palette: 'fire', bands: 1 } } },
        ],
      },
      // ---- 文書 23 の ST16: 集合の差で書いた有限の段（深い拡大の名所を最後に置く決まり（samples.test.ts）なので、その前に） ----
      {
        label: 'シェルピンスキーのカーペットの 2 段目（差集合）',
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
        label: 'シェルピンスキーの三角形の 1 段目（差集合）',
        flat: true,
        view: { dims: 3, half: 1, xy: [-0.1, 1.1, -0.1, 1.1] },
        items: [{ latex: String.raw`\{(x,y)\mid x\ge0,y\ge0,x+y\le1\}\setminus\{(x,y)\mid x<1/2,y<1/2,x+y>1/2\}`, options: { color: '#c74440' } }],
      },
      // 集合の差で作る段（文書 23 の ST5）。差の否定は「または」のかたまりを掛け算で増やすが、矛盾するかたまり（y = 0 と y ≠ 0、
      // x ≤ 1/3 と x ≥ 2/3）を捨ててから数えるので、上限 64 に入る（3D の 1 段目は 64 → 20 個、2D の 2 段目は 27 → 4 個）
      {
        label: 'メンガーのスポンジの 1 段目（差集合）',
        view: { dims: 3, half: 1.2 },
        items: [
          {
            latex: String.raw`\left\{\left(x,y,z\right)\mid0\le x\le1,0\le y\le1,0\le z\le1\right\}\setminus\left(\left\{\left(x,y,z\right)\mid\frac13<x<\frac23,\frac13<y<\frac23\right\}\cup\left\{\left(x,y,z\right)\mid\frac13<y<\frac23,\frac13<z<\frac23\right\}\cup\left\{\left(x,y,z\right)\mid\frac13<z<\frac23,\frac13<x<\frac23\right\}\right)`,
            options: { color: '#b0b8c0' },
          },
        ],
      },
      {
        label: 'カントール集合の 2 段目（開区間の差集合）',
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
        label: 'スミス–ヴォルテラ–カントール集合（2 段目）',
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
        label: 'マンデルブロ集合の定義と変形（z² + bz̄ + c）',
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
        label: 'エノン写像の有界な軌道（初めの点の集合）',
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
      deepSample('マンデルブロ集合の拡大（ミシュレヴィッチ点 c = i）', '0', '1', 50, 50),
      deepSample('マンデルブロ集合の拡大（左端 c = −2）', '-2', '0', 30, 30),
      // タツノオトシゴの谷: 指示書の −0.7436438870371587 + 0.1318259042053120 i（よく使われる座標）は、幅 10⁻²³ で回数が 5,000 ほどでは
      // どの画素も飛んでいかず真っ黒になる。そこから 6.8 × 10⁻⁴ の所にある前周期 24・周期 2 のミシュレヴィッチ点（f^{24}(c) = f^{26}(c)。
      // mpmath のニュートン法で 100 桁）にした。どの深さでも形が続き、10⁻³⁰ でも描ける
      deepSample(
        'マンデルブロ集合の拡大（タツノオトシゴの谷）',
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
        label: '線形系の平衡点の分類（トレースと行列式の平面）',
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
        label: 'ロジスティック写像の分岐図とクモの巣図',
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
        label: '二次曲線の分類と判別式（係数 b, c の平面）',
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
        label: 'パラメータ平面の点 p + qi とジュリア集合',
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
        label: '行列の成分平面と行列式（det = 1 − ab の符号）',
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
