// 式と設定の保存・共有。
// - ブラウザ（localStorage）のグラフの一覧（lib/library.ts）に自動で保存し、次に開いたときは最後に開いたグラフに戻す
// - 「共有リンク」: 状態を圧縮して URL の # の後ろに入れる（サーバーは使わない）。開くと、一覧に新しいグラフとして入る

import { importGraph, lastGraphId, loadGraph, migrate, newId, setCurrent } from './library.ts'
import { savedView2d, type View2d } from './view2dSave.ts'
import { savedDeep, type DeepSaved } from './deepView.ts'
import { validFieldExprs, type FieldExprs } from './fieldExprs.ts'
import type { RiemannMethod } from './latex'
import type { ApparentMode, ComplexMode, FractalOptions, MultiplicityOptions, PaneOptions, CoordSystem, CutStyle, Domain, Folder, GridStyle, HiddenStyle, OdeBasin, FtleOptions, OdeSection, PaletteSpec, ParamRanges, RotationGroup, SliderStyle, Space } from './types'

/** 保存する式1つ分（計算結果などは保存しない） */
export interface SavedItem {
  latex: string
  /** 文章だけの行（メモ）の文 */
  note?: string
  color: string
  visible: boolean
  limitSourceHidden?: boolean
  conformalThin?: boolean
  limitValueHidden?: boolean
  opacity: number
  /** 曲面の裏側の色（無ければ表の色を暗くした色） */
  backColor?: string
  grid: GridStyle
  lineWidth: number
  ranges: ParamRanges
  vertical: boolean
  slider: SliderStyle
  complexMode?: ComplexMode
  /** 表示していない座標の見せ方（古い保存データには無い。無ければ断面） */
  hidden?: HiddenStyle
  /** 値の塗りの色の範囲を手で書いたもの（文書 10 の SL3。無ければ自動） */
  paintRange?: [number, number]
  /** 断面の積分のグラフの入・切（文書 10 の SL6。無ければ既定） */
  sliceGraph?: boolean
  /** 座標を複素数にするか（古い保存データには無い） */
  complexCoords?: boolean
  /** 複素数まで広げた解の影と、その 1 点（lib/complexShadow.ts） */
  complexShadow?: import('./complexShadow').ComplexShadow
  /** 使っていた変数の宣言（文字 → 宣言の行の文。lib/declarations.ts の Bound） */
  declared?: Record<string, string>
  /** 使った範囲の行 0 ≤ u ≤ 2（lib/spanRows.ts）: 名前 → 行の文 */
  spanned?: Record<string, string>
  /** ほかの行と 1 つの曲線に合わせた座標の行（lib/jointRows.ts） */
  joined?: boolean
  /** 複素数として評価するか（#135。古い保存データには無い） */
  complexEval?: boolean
  /** z を複素数 x + iy として読むか（文書 6 の Z6。古い保存データには無い。無ければ読まない） */
  complexZ?: boolean
  /** 行の「ℂ」の見方・押した点・元の見た目（complexRow.ts。古い保存データには無い） */
  complexRow?: import('./complexRow').ComplexRow
  /** 多変数関数の定義の行の見方（multiRow.ts。古い保存データには無い） */
  multiRow?: import('./multiRow').MultiRow
  /** 射影と断面の札の状態（shadowState.ts。古い保存データには無い） */
  shadow?: import('./shadowState').ShadowState
  /** 定義域に描いた線（lineImage.ts。古い保存データには無い） */
  lines?: import('./lineImage').Lines
  /** この式だけの断面の値（古い保存データには無い） */
  slice?: Record<string, number>
  walls?: boolean
  /** ブール代数として読む（文書 9 の BL1。古い保存データには無い） */
  boolean?: boolean
  /** ベクトル場の矢印の設定（古い保存データには無い） */
  field?: { count?: number; unit?: boolean; stream?: number; draw?: 'arrows' | 'lic' | 'both'; licLength?: number; licMono?: boolean; normalOff?: boolean }
  /** 常微分方程式の初期値と初期時刻（LaTeX。初期時刻は #131 から。古い保存データには無い） */
  ode?: { init: string[]; t0?: string }
  /** 回転のグループの番号（無ければこの式だけの回転。ただし rotOwn の無い古い保存データでは全体の回転） */
  rotGroup?: number
  /** この式だけの回転角と中心（古い保存データには無い） */
  rotation?: number[]
  center?: number[]
  /** この式だけの回転の、再生の速さの比（1 でない組だけ） */
  rotRates?: Record<string, number>
  /** 媒介変数が4つ以上の図形の、面を描く所の分割数（古い保存データには無い） */
  layers?: number
  /** 媒介変数が3つ以上の図形を辺だけで描くか（古い保存データには無い。無ければ面） */
  edges?: boolean
  /** 媒介変数が 4 つの図形の描き方（文書 16。古い保存データには無い。無ければ標本の面。edges が勝つ） */
  apparent?: ApparentMode
  /** 曲率の色分け（古い保存データには無い。無ければしない） */
  curvature?: 'gauss' | 'mean'
  /** 曲面の位相を調べるか（文書 1 の U0。古い保存データには無い。無ければ調べない） */
  topology?: boolean
  /** 次元を測るか（文書 3 の I4。古い保存データには無い。無ければ測らない） */
  dimension?: boolean
  /** 2D 表示で空間の曲線を結び目の図で描くか（文書 1 の U4。古い保存データには無い。無ければ描かない） */
  knotDiagram?: boolean
  /** 複素数の色分けの陽関数をリーマン面（全部の枝をつなげた面）で描くか（文書 1 の R2。古い保存データには無い。無ければ描かない） */
  riemannSurface?: boolean
  /** リーマン面の、log のように枚数が無限の関数の枚数（D2。1〜9。古い保存データには無い。無ければ 3） */
  riemannSheets?: number
  /** 方向微分の学習表示（文書 2 の W2。古い保存データには無い。無ければ出さない）。theta は向き（ラジアン。無ければ式の向き） */
  directionalLesson?: { theta?: number }
  /** 2D の領域の内部・境界・外部を塗り分けるか（文書 11 の PT0。古い保存データには無い。無ければしない） */
  setPaint?: boolean
  /** 点を調べる欄（文書 11 の PT1。古い保存データには無い。無ければ調べない） */
  setProbe?: { point: string; eps: string; metric: 2 | 1 | 0 }
  /** 2D の領域の連結成分を数えて色分けするか（文書 11 の PT2。古い保存データには無い。無ければしない） */
  setComponents?: boolean
  /** 点の列の項の数（文書 11 の PT3。古い保存データには無い。無ければ既定の 2,000） */
  setTerms?: number
  /** 像集合の重なりの回数の色分け（文書 13 の MP0。古い保存データには無い。無ければ自動・向きなし） */
  multiplicity?: MultiplicityOptions
  /** 逆関数の枝（文書 13 の MP1。古い保存データには無い。無ければ切） */
  inverseBranches?: boolean
  /** 座標を使う入れ子の … を描く段 m（文書 19 の D13。古い保存データには無い。無ければ極限） */
  nestStage?: number
  /** 凸か調べる（文書 13 の PO1。古い保存データには無い。無ければ切。反例の弦の印は保存しない） */
  convex?: boolean
  /**
   * 関係の判定（文書 13 の RL7。古い保存データには無い。無ければ自動。反例の印は保存しない）と、
   * 「写像か」の色分け（RL8。無ければ自動）・有限集合の見せ方（FN1。無ければ格子の点）
   */
  relation?: { judge?: 'on' | 'off'; counts?: 'x' | 'y' | 'off'; view?: 'digraph' | 'closure' | 'hasse' | 'arrows' }
  /** 同値類の行の「類ごとに塗る」（文書 13 の QT0。古い保存データには無い。無ければ切） */
  classPaint?: boolean
  surfaceModel?: boolean
  /** 極小曲面の格子を極にするか（文書 4 の J0。古い保存データには無い。無ければ長方形） */
  weierstrassPolar?: boolean
  /** 周転円を k の順に並べるか（文書 4 の E1。古い保存データには無い。無ければ半径の大きい順） */
  epicyclesByK?: boolean
  /** 分野ごとの見方の ⚙ の値（文書 25。古い保存データには無い。views/settings.ts の savedViewSettings で読む） */
  view?: Record<string, number | string | boolean>
  /** 式の下のボタン・欄で出した見た目（rowLook.ts の表。古い保存データには無い。無ければ既定） */
  looks?: import('./rowLook').RowLooks
  /** 「定義を開く」を押した行の、戻す前の式と足した行（rowLook.ts。古い保存データには無い） */
  definition?: import('./rowLook').SavedDefinition
  /** 分野ごとの見方の定義の行の名前（文書 25。隠したまま開いても、使う行に渡せるように） */
  viewDef?: string
  /** 脱出時間の図の脱出半径・色の周期・ずれ・内側の色（文書 3 の F2。古い保存データには無い。無い項目は既定） */
  fractal?: FractalOptions
  /** IFS のカオス・ゲームの点の数（文書 3 の I1。古い保存データには無い。無ければ既定の 100,000） */
  ifsPoints?: number
  /** 双曲平面の模型（文書 3 の Y0。古い保存データには無い。無ければポアンカレ円板） */
  hyperbolicModel?: 'upper'
  /** 軌跡の行の残像・作図の線（文書 6 の L2。古い保存データには無い。無ければどちらも出す） */
  locusTrail?: boolean
  locusConstruction?: boolean
  /** 軌跡の方程式を求めるか（文書 6 の L4。古い保存データには無い。無ければ求める） */
  locusEquation?: boolean
  /** 常微分方程式のポアンカレ断面（文書 4 の B6。古い保存データには無い。無ければ描かない） */
  section?: OdeSection
  /** 常微分方程式の吸引域（文書 4 の B5。古い保存データには無い。無ければ描かない） */
  basin?: OdeBasin
  ftle?: FtleOptions
  /** 写像の行 z ↦ f(z) の格子と移行（文書 4 の C0。古い保存データには無い。無ければ長方形・16 等分・s = 1） */
  conformal?: { polar?: boolean; lines?: number; morph?: number }
  /** 線形写像の行 x ↦ A x の移行と部品（文書 14 の LX1。古い保存データには無い。無ければ s = 1・全部出す） */
  linear?: { morph?: number; hide?: number; show?: number; path?: 'auto' | 'straight' | 'turn'; staged?: boolean }
  /** 曲面の上の測地線の欄（LaTeX。古い保存データには無い。無ければ描かない） */
  geodesic?: { start: string[]; theta: string; length: string }
  /** 描画の方法（古い保存データには無い。無ければ自動） */
  render?: 'auto' | 'mesh' | 'gpu'
  /** 入っているフォルダの番号（古い保存データには無い） */
  folder?: number
  /** 座標系の番号（古い保存データには無い。無ければ直交座標） */
  coordSys?: number
  /** 座標系に使う写像の行の、保存した式の並びでの位置（文書 4 の C2。古い保存データには無い） */
  mapCoordRow?: number
  /** 自動の座標系（極座標など）の角度の範囲（書き換えたものだけ） */
  angleRanges?: Record<string, [string, string]>
  /** 定積分の近似の方法と分割数（古い保存データには無い。無ければ近似しない） */
  riemann?: { method: RiemannMethod; n: number }
  /** 積分の図の進み具合（0〜1。図を出していて 1 より小さいときだけ。無ければ 1） */
  integralProgress?: number
  /** 積分の図を出すために、図のほうで非表示にした式か（図を消したら表示に戻す。古い保存データには無い） */
  integralAutoHidden?: boolean
  /** 線積分の図を、図形（幕）の代わりに値の色で塗った曲線で描くか（古い保存データには無い。無ければ図形） */
  integralColor?: boolean
  /**
   * 積分記号の下に直接書いた範囲のうち、「範囲を表示」で描いているものの、式の中の番号（出てきた順に 0, 1, …。#180。
   * 古い保存データには無い。無ければ描かない）
   */
  inlineRegionsShown?: number[]
  /** 数列の行の「項の表」を開いているか（#180。古い保存データには無い。無ければ閉じる） */
  showSequenceTable?: boolean
  /** 図・途中の値・近似を当てる積分の番号（0 から。1 つ目なら無い。古い保存データには無い。#198） */
  integralTarget?: number
  /** 色の段（文書 12 の IV2）: およその段の数（古い保存データには無い。無ければなめらか） */
  bands?: number
  /** 積分の図の値の色の段（IV2）: およその段の数（古い保存データには無い。無ければなめらか） */
  integralBands?: number
  /** 積分の図の矢印（ベクトル場・接線・向きなど）を消しているか（false のときだけ保存する） */
  integralArrows?: boolean
  /** 面積分の曲面の色の種類（文書 12 の IV8。f・stretch・both。古い保存データには無い。無ければ f） */
  integralValueKind?: 'f' | 'stretch' | 'both'
  /** 高さの色（文書 12 の IV3。viridis・shade・signed。古い保存データには無い。無ければ今までの塗り方） */
  heightColor?: string
  /** 値で塗る図の配色（valueRamp.ts の savedColors で検査して読む） */
  volumeLook?: 'shells' | 'cut' | 'grains' | 'slices' | 'fog'
  cutDepth?: number
  valueColors?: { palette: PaletteSpec; reverse?: boolean; zero?: boolean }
  /** z = f の行の持ち上げ λ（IV3。0〜1。古い保存データには無い。無ければ 1 で、高さを広く作らない） */
  lift?: number
  /** 点の行の小窓（文書 18 の PP3。入れたときだけ。古い保存データには無い。無ければ出さない。読むときは paramPane の savedPane で検査する） */
  pane?: PaneOptions
  /** 小窓を出す点があるときの行の出す場所（PP3。選んだときだけ。古い保存データには無い。無ければ自動） */
  place?: 'pane' | 'main'
  /** この式の ⚙ の数の欄に書いた式（文書 20 の D6。鍵 → LaTeX。数は今の所に今の値で残す。古い保存データには無い） */
  fieldExprs?: FieldExprs
}

/** 保存する状態全体 */
export interface SavedState {
  version: 1
  /** グラフの名前（古い保存データには無い。無ければ「無題のグラフ」） */
  title?: string
  items: SavedItem[]
  domain: Domain
  resolution: number
  implicitResolution: number
  /** 陰関数で、格子より小さい図形を念入りに探すか（古い保存データには無い。無ければ探さない） */
  findSmall?: boolean
  /** 3次元の遠近感（0〜100） */
  perspective: number
  dark: boolean
  space: Space
  /** 立体の切り口（古い保存データには無い） */
  cut?: CutStyle
  /** 2D 表示（古い保存データには無い） */
  flat?: boolean
  /** 4D 以上の空間から見る（lib/ndView.ts。無ければ 2D・3D。読めない版なら無視する） */
  ndView?: unknown
  /** 計測: 遠近感を全部外して見る（強さ・見方は元の値のまま） */
  measuring?: boolean
  /** 2 つの見方を並べて比べる（lib/compareView.ts。比べていなければ無い。読めない形なら 1 枚で開く） */
  compare?: unknown
  /** 表示範囲の形（lib/regionShape.ts。直方体だけなら無い。形の合わないものは直方体で開く） */
  region?: unknown
  /** 3D・2D で見ている間の、前の 4D 以上の見方（名前を付けた向きを持つときだけ） */
  ndKept?: unknown
  /**
   * 2D で拡大・移動した画面（画面の中心と、映っている高さ。文書 10 の VW4・D11）。2D で設定の箱の長方形から動かしたときだけ。
   * 古い保存データ・⟲ の後には無い（無ければ設定の箱の長方形で開く）
   */
  view2d?: View2d
  /** 2D の縦の倍率（文書 25 の FV23a。縦の 1 目盛りが横の何倍の長さに映るか）。1 なら無し */
  aspect2d?: number
  /** 2D の対数の軸（横・縦。文書 25 の FV23b。どちらもふつうなら書かない） */
  log2d?: [boolean, boolean]
  /**
   * 深い拡大（文書 3 の K1）: 中心の 10 進の文字列と、画面の高さ h · 10^k。深い拡大の間だけ（view2d はその f64 の近似。古い版はそれで開く）
   */
  deep?: DeepSaved
  /** 回転のグループ（古い保存データには無い） */
  groups?: RotationGroup[]
  /** 全体の回転の、再生の速さの比（1 でない組だけ） */
  rotRates?: Record<string, number>
  /** 座標系（古い保存データには無い） */
  coordSystems?: CoordSystem[]
  /** 2D 表示を切り口で描くか（古い保存データには無い。無ければ投影） */
  flatSlice?: boolean
  /** どこの断面かの小さな 3D の図を畳んだか（文書 10 の SL7。畳んだときだけ false。無ければ開く） */
  sliceInset?: boolean
  /** フォルダ（古い保存データには無い） */
  folders?: Folder[]
  /** 名前で書いた積分の範囲（∬_D の D → 範囲の LaTeX。古い保存データには無い） */
  regions?: Record<string, string>
  /** グラフに描いている積分の範囲の名前（古い保存データには無い） */
  regionsShown?: string[]
  /** 範囲の欄で「向きを逆にする」を入れた範囲の名前（文書 11 の BD6。古い保存データには無い） */
  reversedRegions?: string[]
  /** 積分を描いている式の番号（items の中の位置。古い保存データには無い） */
  integralsShown?: number[]
  /** マウスの操作モード（古い保存データには無い） */
  controlMode?: 'A' | 'B'
  /** 式の回転の標準が「この式だけ」になった後の保存データか（古いものは、グループに入っていない式が全体の回転） */
  rotOwn?: boolean
  /** 常微分方程式の初期時刻の欄ができた後の保存データか（#131。古いものは、欄が空なら前の規則で初期時刻を決める） */
  odeT0?: boolean
  /**
   * 全体の設定の数の欄に書いた式（文書 20 の D6。'domain.xmin' → '-a' など）。数（domain など）は今の所に今の値で残すので、
   * 古い版はこれを読まずに保存した時の数で開く。古い保存データには無い
   */
  fieldExprs?: FieldExprs
}

const HASH_PREFIX = '#s='

/** バイト列 → URL に入れられる base64（+ / = を使わない形） */
function toBase64Url(bytes: Uint8Array): string {
  let s = ''
  for (const b of bytes) s += String.fromCharCode(b)
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
}

function fromBase64Url(text: string): Uint8Array {
  const s = atob(text.replace(/-/g, '+').replace(/_/g, '/'))
  return Uint8Array.from(s, (c) => c.charCodeAt(0))
}

/** 文字列を圧縮する（ブラウザ標準の deflate） */
async function compress(text: string): Promise<Uint8Array> {
  const stream = new Blob([text]).stream().pipeThrough(new CompressionStream('deflate-raw'))
  return new Uint8Array(await new Response(stream).arrayBuffer())
}

async function decompress(bytes: Uint8Array): Promise<string> {
  const stream = new Blob([bytes as BlobPart]).stream().pipeThrough(new DecompressionStream('deflate-raw'))
  return await new Response(stream).text()
}

export function isState(x: unknown): x is SavedState {
  const s = x as SavedState
  const ok = !!s && typeof s === 'object' && s.version === 1 && Array.isArray(s.items) && validDomain(s.domain) && !!s.space && typeof s.space === 'object'
  if (!ok) return false
  // 壊れた・別の版の保存データ（共有リンクは外から来る）でも、画面が壊れたままにならないようにする:
  // LaTeX の無い式は捨て、null の項目は「無い」にする（null のままだと、式の既定の設定を上書きしてしまう）
  const kept = s.items.map((it) => !!it && typeof it === 'object' && typeof it.latex === 'string')
  // 積分を描いている式の番号は、捨てた式の分だけ詰めて、同じ式を指すようにする（#209）
  const newIndex = kept.map((_, k) => kept.slice(0, k).filter(Boolean).length)
  s.items = s.items
    .filter((_, k) => kept[k])
    .map((it) => Object.fromEntries(Object.entries(it).filter(([, v]) => v !== null)) as unknown as SavedItem)
  // 描き方（文書 16）: 知らない値は捨てる（標本の面で開く）
  for (const it of s.items) if ('apparent' in it && it.apparent !== 'outline' && it.apparent !== 'section') delete it.apparent
  if (Array.isArray(s.integralsShown)) {
    s.integralsShown = s.integralsShown.flatMap((k) => (Number.isInteger(k) && kept[k] ? [newIndex[k]] : []))
  } else delete s.integralsShown
  // 設定の一部が壊れていても、式は開く: 形の違うものは「無い」（既定の値）にする
  if (typeof s.title !== 'string') delete s.title
  for (const key of ['groups', 'folders', 'coordSystems', 'regionsShown'] as const) {
    if (key in s && !Array.isArray(s[key])) delete s[key]
  }
  // 2D の画面（VW4）: 数が 3 つそろい、高さが正のときだけ残す
  if ('view2d' in s) {
    const v = savedView2d(s.view2d)
    if (v) s.view2d = v
    else delete s.view2d
  }
  // 深い拡大（K1）: 中心が 10 進の文字列・高さが正・k が整数のときだけ残す
  if ('deep' in s) {
    const d = savedDeep(s.deep)
    if (d) s.deep = d
    else delete s.deep
  }
  if ('sliceInset' in s && typeof s.sliceInset !== 'boolean') delete s.sliceInset
  // 数の欄の式（文書 20 の D6）: 鍵の形が合う文字の式だけ残す（壊れていれば無し。数のほうで開く）
  if ('fieldExprs' in s) {
    const f = validFieldExprs(s.fieldExprs, 'global')
    if (f) s.fieldExprs = f
    else delete s.fieldExprs
  }
  for (const it of s.items) {
    if (!('fieldExprs' in it)) continue
    const f = validFieldExprs(it.fieldExprs, 'item')
    if (f) it.fieldExprs = f
    else delete it.fieldExprs
  }
  if ('regions' in s && (typeof s.regions !== 'object' || s.regions === null || Array.isArray(s.regions))) delete s.regions
  if ('reversedRegions' in s) {
    if (Array.isArray(s.reversedRegions)) s.reversedRegions = s.reversedRegions.filter((n) => typeof n === 'string')
    else delete s.reversedRegions
  }
  // 座標の範囲: 古い保存データでは数値 [最小, 最大] だった。式（文字列）にそろえる。2 つそろっていないものは「範囲なし」
  if (Array.isArray(s.space.ranges)) {
    const end = (v: unknown) => typeof v === 'string' || (typeof v === 'number' && Number.isFinite(v))
    s.space.ranges = s.space.ranges.map((r) => (Array.isArray(r) && r.length === 2 && r.every(end) ? [String(r[0]), String(r[1])] : null))
  } else if ('ranges' in s.space) delete (s.space as Partial<Space>).ranges
  return true
}

/**
 * 描ける表示範囲の端の大きさ（#268）。図形の座標は GPU に 32 ビットの浮動小数点数（最大 約 3.4 × 10³⁸）で送るので、
 * 端がこれ以上だと座標が無限大・NaN になり、さらに大きい（10¹⁵⁰ ほど）とカメラの行列の逆が NaN になって毎コマ誤りが出る。
 * 利用者の値を黙って変えない: 欄では前の値に戻して理由を出し、保存データ・共有リンクでは既定の範囲で開く
 */
export const DOMAIN_DRAW_MAX = 1e38

/** 表示範囲の端が全部、描ける大きさ（DOMAIN_DRAW_MAX 未満）か */
export function drawableDomain(d: Domain): boolean {
  return [d.xmin, d.xmax, d.ymin, d.ymax, d.zmin, d.zmax].every((v) => Math.abs(v) < DOMAIN_DRAW_MAX)
}

/** 表示範囲が数値で、最小 < 最大か */
export function validDomain(d: unknown): d is Domain {
  if (!d || typeof d !== 'object') return false
  const v = d as Record<string, unknown>
  const num = (k: string) => typeof v[k] === 'number' && Number.isFinite(v[k])
  return ['x', 'y', 'z'].every((a) => num(a + 'min') && num(a + 'max') && (v[a + 'min'] as number) < (v[a + 'max'] as number))
}

/** 状態 → 共有リンクの # の後ろに入れる文字（圧縮して base64） */
export async function encodeState(state: SavedState): Promise<string> {
  return toBase64Url(await compress(JSON.stringify(state)))
}

/** encodeState の逆（形は確かめない。isState で確かめる） */
export async function decodeState(text: string): Promise<unknown> {
  return JSON.parse(await decompress(fromBase64Url(text)))
}

/** 共有リンク（今のページの URL の # の後ろに状態を入れたもの）を作る */
export async function shareUrl(state: SavedState): Promise<string> {
  return `${location.origin}${location.pathname}${HASH_PREFIX}${await encodeState(state)}`
}

/** 最初に開くグラフ: id と状態（新しいグラフなら状態は null）。`shared` は共有リンクから開いたか */
export interface Initial {
  id: string
  state: SavedState | null
  shared: boolean
}

/**
 * 最初に読み込むグラフ。共有リンクで開いたなら、その状態を新しいグラフとして一覧に入れて開く。
 * そうでなければ、最後に開いたグラフ。どれも無い（または壊れている）なら、新しいグラフ（状態は null）
 */
export async function loadInitial(): Promise<Initial> {
  migrate()
  if (location.hash.startsWith(HASH_PREFIX)) {
    try {
      const s = await decodeState(location.hash.slice(HASH_PREFIX.length))
      // 共有リンクの状態は一度読み込んだら URL から消す（以後は一覧のグラフとして保存を続ける）
      history.replaceState(null, '', location.pathname + location.search)
      if (isState(s)) {
        const title = (s.title ?? '').trim() || '共有されたグラフ'
        const id = importGraph({ ...s, title }) ?? newId()
        setCurrent(id)
        return { id, state: { ...s, title }, shared: true }
      }
    } catch {
      // 壊れたリンクは無視する
    }
  }
  const id = lastGraphId()
  if (id) {
    const s = loadGraph(id)
    if (isState(s)) return { id, state: s, shared: false }
  }
  return { id: newId(), state: null, shared: false }
}
