// Three.js を使った3D表示。
// 「座標軸・目盛り・枠」と「各式の曲面」を管理する。
// 座標は数学と同じく z 軸が上向き。

import { ndAxisColor, type NdFrame } from './ndFrame'
import * as THREE from 'three'
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js'
import { LineMaterial, type LineMaterialParameters } from 'three/examples/jsm/lines/LineMaterial.js'
import { LineSegments2 } from 'three/examples/jsm/lines/LineSegments2.js'
import { LineSegmentsGeometry } from 'three/examples/jsm/lines/LineSegmentsGeometry.js'
import { axisTicks, axisTickText } from './axisTicks'
import { anyLog, fromLog, LINEAR, logLines, logTicks, sameLog, toLog, type LogAxes, type LogTicks } from './logAxes'
import { besideAxis, clampZoom, labelSpot, tickLines, view2dEnabled, view2dRecompute, viewTicks, visibleRect, zoomLimits, VIEW_SETTLE_MS, ViewWatch, type Rect, type ViewTicks } from './flatView'
import { flatViewHeight } from './view2dSave'
import { mixPositions, vertexNormals, weldGroups, weldNormals } from './coords'
import { applyKeyFrom, isIdentityKey, keyAt, moveNormals, type Keys } from './linearKeys'
import { MotionQuality, fractalSampleCount, pickLod, type MotionMode, type Stage } from './motionQuality'
import { SurfaceTransparency } from './SurfaceTransparency'
import { deferLinkingProgramDeletes } from './programDelete'
import { HOME_VIEW_DIRECTION, INSET_MARGIN, SliceInset, type InsetPlane } from './sliceInset'
import { updateGrid } from './rotationGrid'
import { RotationSurfaceTrail, regionTrailTriangles } from './RotationSurfaceTrail'
import { dotPositions } from './dotRuns'
import { gpu2dMaterial, gpu2dMesh, setGpu2dRect, setGpu2dUniforms, type Gpu2dUniforms } from './gpu2dMaterial'
import { fractalMaterial, fractalTex, needsNewFractalMaterial, setFractalLook, setFractalUniforms, wantsProgressive, type FractalInfo, type FractalUniforms } from './fractalMaterial'
import { needsPaint, pointColors } from './fractalColor'
import { setTilingLook, setTilingUniforms, tilingMaterial, type TilingUniforms } from './tilingMaterial'
import { iterateMaterial, iterateTexture, needsNewIterateMaterial, setIterateGrid, setIterateInfo, setIterateLook, type IterateUniforms } from './iterateMaterial'
import { defaultIterateBox, iterateBox, iterateGrid } from './fractalStyle'
import { JULIA_DEFAULT_VIEW, JULIA_START_C, JuliaWindow, zoomJuliaView, type JuliaView } from './juliaWindow'
import { retiltAffine, type TiltFrame, type V3 } from './flatTilt'
import { heat2dLook, setValue2dLook, value2dLook, value2dMaterial, type Value2dUniforms } from './value2dMaterial'
import { setSliceVolumePlane, setSliceVolumeUniforms, sliceVolumeMaterial, sliceVolumeMesh, sliceVolumeQuad, sliceVolumeTexture, sliceVolumeUniforms, type SliceVolumeUniforms } from './sliceVolumeMaterial'
import { hiddenHas, hiddenOffsets, volumeBytes, volumeRect, type Plane, type SliceVolumeData } from './sliceVolume'
import { decideAuto, deviceAuto, EMPTY_MESH_LIMIT_MS, FRAME_BUDGET_MS, MOVING_LIMIT_MS, nextSize, perPixelCost, slowReason, STILL_LIMIT_MS, wantGpu, type AutoChoice } from './renderMode'
import { PROBE_LARGE_W, PROBE_SMALL_W, probeAborts, probeTime, type ProbeResult, type ProbeTarget, type ProbeView } from './gpuProbe'
import { fastRaycast, prepareRaycast } from './meshRay'
import { rasterDefaults, rasterMaterial, rasterMesh, rasterTexture, setRasterOptions, type RasterInfo } from './rasterMaterial'
import { flowStackMaterial, flowStackTexture, setFlowStackPos } from './flowStackMaterial'
import { stackSample, type FlowStackData } from './flowStack'
import { BLOB_FRAMES, FIBRE_GRAY, RASTER_COUNT, RASTER_STREAK, RASTER_VALUE, RIDGE_RED, SHEET_ORANGE, SHEET_WHITE, type RasterOptions } from './rasterColor'
import { applyShownRotation, createRaycastMaterial, createRaycastUniforms, RAY_MOVING, RAY_STILL, rayBoxKey, raycastMesh, setRayAffine, type RaycastUniforms } from './raycastMaterial'
import { COLORMAP_INDEX, colormapColor, valueT, logRange, createGridUniforms, createSurfaceMaterial, type GridUniforms } from './surfaceMaterial'
import { levelStep, validRange, type ValueColormap } from './valueColor'
import { RAMP, rampTexture, zeroed } from './valueRamp'
import type { DrawnScale } from './valueScale'
import { bandStep, bandValue, bandT } from './bands'
import { DOT_PX, POI_COLOR, type FlatDot, dotScaleFor, flatDotsInfo, makeFlatDots, pointDotPx, setAllDotColors, setAllDotSizes, setDotSize } from './flatDots'
import { POI_STRIDE } from './poiText'
import { fitRange, heightRange, liftBase, liftScale } from './lift'
import { buildCurtain, curtainMesh, unrollTarget, type Curtain, type CurtainMesh, type UnrollTarget } from './curtain'
import { grainHit, grainMesh, pickGrains, type Grains } from './grains'
import { createSolidMaterial, definedBounds, levelHit, openCorner, placeSheets, solidHit } from './solidMaterial'
import { createShellMaterial, emptyLevel, shellLevels, shellPlaces } from './shellMaterial'
import { crossOf } from './tripleSlices'
import { valueUnit } from './volumeGradient'
import { dropFilm, filmMaterial, filmScale, filmStyle, moveSheets, sheetFits, sheetMesh, type Mask } from './sightLayer'
import { sortedValues, applyVolumeStyle, createVolumeMaterial, createVolumeUniforms, gridRay, fogNormalsOn, fogStepMargin, regionBounds, regionNormalTexture, volumeTexture, type VolumeUniforms } from './volumeMaterial'
import { CUT_DEPTH, hiddenOf, volumeLookOf, type VolumeLook, type CapData, type CutRequest, type Domain, type LocusData, type MeshData, type ParamSpan, type PlotStyle } from './types'
import { addTrailPoint, trailBands, type ParamTrail } from './locusTrail'
import type { ContourDrawing } from './contourView'
import { HANDLE_HIT_PX, draggable, upright, type Handle, type Vec3 } from './dragPoints'
import { chooseOrigin, isZeroOrigin, type Origin } from './origin.ts'
import { RangeShell } from './rangeShell.ts'
import { LinearLayer, type LinearStyle } from './linearLayer'
import { pressHit } from './paramPane'
import { linearHiddenBits, quadraticLayerData } from './linearKeys'
import { deepTickText, deepZoomLimits, rebasePoint, rebaseRect, type Rebase } from './deepView.ts'
import { DeepGpu, PLAIN_PROGRESSIVE_ITER, type DeepStats, type PixelMap } from './deepGpu.ts'
import { createDeUniforms, deBox, deMaterial, deMesh, dePixel, deRayRange, DE_MOVING, DE_STILL, setDeInfo, setDePaint, type DeInfo, type DeUniforms } from './deMaterial'
import type { SceneData } from './views/scene'
import type { SceneStyle } from './views/sceneColors'
import { keepRowOrder, SceneLayers, type SceneHit } from './views/sceneLayer'
import { aimRight, ComparePane, edgeAt, paneAt, paneLayout, TWIN, type CompareSpec, type PaneRect } from './comparePane.ts'

/** 線積分の幕の節と、今の組み立て方（IV4・IV5） */
interface CurtainState {
  c: Curtain
  /** 座標軸の上に広げられるか（latex.ts の curtain.inPlane。曲線が座標の平面の上） */
  inPlane: boolean
  /** 2D 表示で平らに組み立てるか */
  flat: boolean
  /** 広げた先（null なら始点の接線の向き） */
  target: UnrollTarget | null
  /** 今の形の μ と upTo */
  mu: number
  upTo: number
}

/**
 * 目盛りの数字・軸の名前の文字。文字を描いた小さな画像（スプライト）として WebGL で描く。
 * （HTML の要素にすると、グラフを回すたびに全部の位置を書き換えることになって重い）
 * 画面上の大きさを一定にするため、`w`, `h`（CSS ピクセル）から毎回の描画前に大きさを決める。
 */
interface TextLabel {
  sprite: THREE.Sprite
  anchor: THREE.Vector3
  w: number
  h: number
  priority: number
  nudgeX: number
  /** 前回の配置候補。-1 は非表示、null は配置前。 */
  placement: number | null
  x: number
  y: number
  /** 3D の枠の数字: 字体・色・文字（同じなら、枠を作り直すとき使い回す） */
  key?: string
}

/** halo: 文字の周りを縁取る色（2D の数字は図形の上に重なるので、背景の色で縁取って読めるようにする。VW1） */
/**
 * 太い線の材質。両面にする: 線の四角形は画面の上で作るので、2D の地図を上下に反転した（root の倍率が負の）ときに
 * three.js が表と裏を入れ替えて、片面のままだと線が全部消える（Viewer.setFlatScale の flip）。3D・反転なしでは見た目は同じ
 */
function lineMaterial(p: LineMaterialParameters = {}): LineMaterial {
  return new LineMaterial({ side: THREE.DoubleSide, ...p })
}

function makeLabel(text: string, font: string, color: string, pos: THREE.Vector3, halo?: string): TextLabel {
  const dpr = 2 // くっきり見えるよう、2倍の細かさで描いておく
  const canvas = document.createElement('canvas')
  const ctx = canvas.getContext('2d')!
  ctx.font = font
  const size = Number(/(\d+)px/.exec(font)?.[1] ?? 12)
  const w = Math.ceil(ctx.measureText(text).width) + 4
  const h = Math.ceil(size * 1.4)
  canvas.width = w * dpr
  canvas.height = h * dpr
  ctx.scale(dpr, dpr)
  ctx.font = font
  ctx.fillStyle = color
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  if (halo) {
    ctx.strokeStyle = halo
    ctx.lineWidth = 3
    ctx.lineJoin = 'round'
    ctx.strokeText(text, w / 2, h / 2)
  }
  ctx.fillText(text, w / 2, h / 2)
  const tex = new THREE.CanvasTexture(canvas)
  tex.colorSpace = THREE.SRGBColorSpace
  const mat = new THREE.SpriteMaterial({ map: tex, sizeAttenuation: false, depthTest: false, depthWrite: false })
  const sprite = new THREE.Sprite(mat)
  sprite.position.copy(pos)
  sprite.renderOrder = 10 // いつも手前に描く
  return { sprite, anchor: pos, w, h, priority: 0, nudgeX: 0, placement: null, x: 0, y: 0 }
}

/** 数字を再表示する、または元の位置に戻すまでの余裕（CSS px）。 */
const LABEL_RESTORE_GAP = 5

/**
 * 2D の目盛りの数字・軸の名前（文書 10 の VW1）。置く場所は毎コマ画面の範囲から決める（kind と value）。
 * x: 横の軸の数字（軸のすぐ下）、y: 縦の軸の数字（軸のすぐ左）、zero: 原点の 0（左下）、xname・yname: 軸の名前（正の側の画面の端）
 */
interface FlatLabel {
  label: TextLabel
  kind: 'x' | 'y' | 'zero' | 'xname' | 'yname'
  value: number
  text: string
}
/** 使っていない 2D の数字を、この数を超えたら捨てる */
const FLAT_LABEL_CACHE = 200

interface Theme {
  background: number
  box: number
  grid: number
  /** 2D の方眼の補助線（主線の間の薄い線） */
  minor: number
  /** 目盛りの数字の色 */
  tick: string
  /** 軸の名前の色 */
  text: string
}
const LIGHT: Theme = { background: 0xf7f7f4, box: 0x9a9aa2, grid: 0xd6d6d2, minor: 0xe8e8e5, tick: '#6b6b75', text: '#1f1f24' }
const DARK: Theme = { background: 0x1b1c20, box: 0x6a6b72, grid: 0x34353b, minor: 0x26272c, tick: '#9a9aa3', text: '#e8e8ea' }
const TICK_FONT = "11px ui-monospace, 'SF Mono', Consolas, monospace"
const AXIS_FONT = "italic 600 15px 'Times New Roman', serif"
const EDGE_FONT = `600 ${TICK_FONT}`
/** 図の中の札（文書 13 の FN1。有向グラフの要素の名前） */
const PLOT_LABEL_FONT = "600 13px ui-sans-serif, system-ui, sans-serif"

/** 図の中の札 1 枚（文書 13 の FN1）: 文字と、点から外へずらす向き（平面の座標の単位の向き） */
interface PlotLabel {
  label: TextLabel
  text: string
  dir: [number, number]
}

/**
 * 媒介変数表示の立体の切り口のふた（ステンシルバッファを使う）。
 *
 * 切り口の平面上の点 P が立体の中にあるかは、カメラから P への視線が、残した側で立体の面を何回出入りしたかで分かる。
 * 1. inc: 視線が立体に「入る」向きの面を描き、その画素のステンシルを 1 増やす（色・奥行きは書かない）
 * 2. dec: 「出る」向きの面を描き、ステンシルを 1 減らす（0 より下には減らさない）
 * 3. quad: 切り口の平面（表示範囲の断面の長方形）を、ステンシルが 0 でない画素にだけ描き、ステンシルを 0 に戻す
 * カメラが切り落とした側にいるときは P から奥へ、残した側にいるときはカメラから P までを数えるので、
 * 「入る」面は前者なら裏面、後者なら表面になる（毎フレーム確かめて入れ替える）
 */
interface StencilCap {
  inc: THREE.Mesh
  dec: THREE.Mesh
  quad: THREE.Mesh
}

/** 押した所にあった式の点。poi は注目する点の種類（番号と名前は poiText.ts の POI_KIND_NAMES。文書 15 の 2.6） */
/** 複素数の行の印（setComplexMarks）: 線と、ひし形の点（big は押した点。round は複素数のスライダーの値で、丸）。label は横に書く名前 */
export interface ComplexMarks {
  /** 押した点を通る横線・縦線（色つき） */
  cross?: { points: Vec3[]; color: string }[]
  line: Vec3[]
  points: { at: Vec3; big: boolean; round?: boolean; label?: string; /** 名前の下の小さい文 */ sub?: string }[]
  /** つかめない印: 逆像の解（赤い丸）・枝分かれの起きる点（×）・道の始め（小さい丸） */
  dots?: { at: Vec3; kind: 'root' | 'branch' | 'start'; label?: string }[]
}

export interface PickResult {
  id: number
  point: [number, number, number]
  poi?: number
  /** 同じ点にある注目する点の種類（全部） */
  kinds?: number[]
  /** 注目する点の、並び（1 点 POI_STRIDE 個）の中の番号（乗った・押した様子に使う） */
  index?: number
  /** 注目する点の塗り（● なら true、○ なら false。文書 15 の 2.3） */
  filled?: boolean
  /** 交点の相手の行の id（同じ点の交点の全部。文書 15 の PI4） */
  partners?: number[]
  /** 分野ごとの見方の絵の、札の付いたかたまり・マス（文書 25）: 札の文と、設定（item.view）への書き込み */
  scene?: { text: string; set?: [string, number][] }
  /** 値の格子の図（切り欠き・粒）を押した: 格子から補間した値 */
  value?: number
  /** 見方を比べているとき、右の窓の写しを押した（point は右の窓の見方の座標） */
  right?: true
  /** 値の格子の図を通る視線（視点と向き。sight.ts） */
  sight?: { eye: [number, number, number]; dir: [number, number, number] }
  /** 押した所（clientX, clientY）。選んでいない行を押したとき、点が届いた後で近くの注目する点へ札を寄せる（D11） */
  screen?: [number, number]
  /** 脱出時間の図（文書 3 の F2）の平面を押した（札に、その点の回数を出す） */
  fractal?: boolean
  /** 指で押した（ジュリア集合の小窓の点 c を、押すたびにそこへ固定する。文書 3 の F4） */
  touch?: boolean
  /** 3D のフラクタル（文書 3 の I3）の光線が当たった: 種類・光線の歩数・マンデルバルブの脱出までの回数 n と上限 N */
  de?: { kind: 0 | 1; steps: number; n: number; max: number }
}

/** 内部・境界・外部の塗り分け（文書 11 の PT0）の外部の色（sRGB の灰色 #808080）と濃さ。メッシュと画素ごとの描き方で同じ */
const SET_OUTSIDE_COLOR = new THREE.Color().setRGB(0.5, 0.5, 0.5, THREE.SRGBColorSpace)
const SET_OUTSIDE_ALPHA = 0.25
/** 塗り分けのときの境界の線の太さ（ふつうの 2.5 の何倍か） */
const SET_PAINT_WIDTH = 1.5
/** 逆関数の枝（文書 13 の MP1）の暗い段: 式の色に黒を混ぜる割合（ExpressionItem.svelte の .info.branches .swatch.dark と同じ） */
const BRANCH_DARK = 0.4

/** 1つの式の描画物 */
type PlotObject = { isLimit?: boolean; faint?: boolean } & (
  | {
      kind: 'surface'
      group: THREE.Group // 曲面（と切り口のふた）
      /** 曲面の形（そのままの細かさ）。粗い版があれば geo.userData.lod に入っている（頂点のデータは共有） */
      geo: THREE.BufferGeometry
      grid: GridUniforms
      /** 媒介変数表示なら u, v（立体なら3つ目も）の範囲の長さ（格子線を媒介変数に沿って引く） */
      uvSpan: ParamSpan | null
      /** 媒介変数表示の立体か（切り口のふたをステンシルで作る） */
      solid: boolean
      /** 陰関数・範囲で重ねた立体の切り口のふた（計算担当が作ったもの） */
      cap: THREE.Mesh | null
      /** 表示範囲の形で切ったふたの縁の線 */
      capEdge?: LineSegments2 | null
      stencil: StencilCap | null
      /** ステンシルで描く順番を決める番号 */
      order: number
      /** 2D 表示の不等式の領域の境目の線（実線・点線。group の子）。ベクトル場では流線 */
      outlines: LineSegments2[]
      /** 内部・境界・外部の塗り分け（文書 11 の PT0）の、外部の灰色の塗り（group の子。メッシュの描き方のとき）と、塗り分けを頼んだか */
      outside?: THREE.Mesh | null
      setPaint?: boolean
      /** 連結成分の色分け（文書 11 の PT2）: 成分ごとの色の画像（raster）を置くので、領域の塗り（メッシュ・画素ごと）は隠し、線だけ残す */
      setComponents?: boolean
      /** ベクトル場（矢印・流線を、鮮やかな色の対応表で塗る） */
      vivid: boolean
      /** 曲率の色分け（0 を中心にした発散型の色の対応表で塗る。計画 N2） */
      diverging: boolean
      /** 伝達関数（表示範囲の箱。group の子）と、その材質の値 */
      volume: { box: THREE.Mesh; u: VolumeUniforms; look: VolumeLook | 'sight'; sheets?: THREE.Mesh; depth: number; mesh: NonNullable<MeshData['volume']>; grains: THREE.Mesh | null; /** 前の粒の材質（値が変わったときに使い回す） */ grainStuff?: THREE.ShaderMaterial; shells?: number[] } | null
      /** 2D の z = f(x, y) の塗り分け（MeshData.heat。格子用の座標の 3 つ目が値） */
      heat: boolean
      /**
       * 値の塗り（MeshData.valuePaint。文書 10 の SL3）なら、計算エンジンが設定の箱の全体で決めた色の範囲。⚙ で手で書いた範囲
       * （PlotStyle.paintRange）があれば、そちらを使う。2D では格子用の座標の 3 つ目が値（等値線。既定の間隔は色の範囲から。D9）
       */
      paint: [number, number] | null
    }
  | {
      kind: 'curve'
      line: LineSegments2
      /** 長さの無い曲線（点。複素平面の点 1 + 2i や組 (1, 2, 3)）を描く丸。line の子 */
      dots: Dots
    }
)

/** 点の印: 3D は光の当たった球（InstancedMesh）、2D は平らな円（flatDots。文書 15 の PI1） */
type Dots = THREE.InstancedMesh<THREE.BufferGeometry, THREE.MeshStandardMaterial> | THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>

function mainPlotVisible(plot: PlotObject | undefined, style: PlotStyle | undefined) {
  return style?.visible !== false && !(plot?.isLimit && style?.limitValueHidden)
}

type TrailFrame = { lines: Float32Array; dots: Float32Array }
type CurveTrail = {
  kind: 'curve'
  lines: THREE.LineSegments<THREE.BufferGeometry, THREE.LineBasicMaterial>
  dots: THREE.Points<THREE.BufferGeometry, THREE.PointsMaterial>
  frames: TrailFrame[]
  lastPoint?: number[]
}
type RotationTrail = {
  angles: number[]
  center: number[]
  at: number
} & (CurveTrail | { kind: 'surface'; surface: RotationSurfaceTrail })
/** 何も切らない遠くの切り取り面（広げている幕の、表示範囲の箱の面の代わり。IV5 の D11） */
const FAR_PLANE = new THREE.Plane(new THREE.Vector3(0, 0, 1), 1e30)
const TRAIL_FRAMES = 80 // 約 1 回転分（再生は毎秒 30°）
/** 軌跡の行の作図の点・線の色（文書 6 の L2） */
const LOCUS_GRAY = '#7b8190'
/** 複素積分の図（文書 6 の Z4）: 途中までの積分の値の点と軌跡（紫）・着く先 2πiΣRes（灰色）。特異点の × は文字の色 */
const CONTOUR_VALUE = '#7b3fbf'
const CONTOUR_TARGET = '#7b8190'
/** 動かせる点（取っ手）の輪の直径（CSS の画素。文書 6 の N4。点の行の点 8 px より大きく） */
const HANDLE_PX = 15

/** ホイールの1画素あたりの拡大縮小の量（距離の対数）。1目盛り（約 100 px）で e^0.22 ≈ 1.25 倍 */
/** 拡大で中心の点にここまで（図形の大きさに対する割合）近づいたら、そこからは一定の速さで前に進む（通り抜けられる） */
const NEAR_FRACTION = 0.08
/**
 * 2D 表示で拡大できる下限: 1 画素の大きさが、表示範囲の大きさのこの倍まで。
 * 座標は 32 ビット（刻みは値の大きさの約 6 × 10⁻⁸）で GPU に渡るので、これより先は線・軸が何画素ずつ飛んで動く
 * （表示範囲 ±10 なら 1 画素 3 × 10⁻⁶ で、座標 10 の近くの刻みはその 3 分の 1 画素）
 */
const FLAT_MIN_PIXEL = 1e-7
const WHEEL_PER_PIXEL = 0.0022
/** ホイールの拡大縮小をならす時間（秒） */
const WHEEL_SMOOTH_S = 0.1

/** 曲面の形を捨てる（粗い版があれば、それも） */
/** 値の塗り（文書 10 の SL3）なら、計算エンジンが決めた色の範囲（PlotObject の paint） */
function paintOf(mesh: MeshData): [number, number] | null {
  return mesh.valuePaint && mesh.valueRange ? [mesh.valueRange[0], mesh.valueRange[1]] : null
}

function disposeGeometry(geo: THREE.BufferGeometry) {
  ;(geo.userData.lod as THREE.BufferGeometry | undefined)?.dispose()
  geo.dispose()
}

/**
 * 描画の土台が WebGL2 か・描画の名前（自動の判定に使う。O2）。名前は RENDERER（Firefox などは本当の名前を返す）、
 * それが「WebKit WebGL」のような決まった文字なら WEBGL_debug_renderer_info で読む（Firefox でこの拡張を使うと警告が出るので、後に回す）。
 * 取れなければ null（ソフトウェア扱いにしない）
 */
function readGpuInfo(gl: WebGLRenderingContext | WebGL2RenderingContext): { webgl2: boolean; renderer: string | null } {
  const webgl2 = typeof WebGL2RenderingContext !== 'undefined' && gl instanceof WebGL2RenderingContext
  let name: string | null = null
  try {
    const r = gl.getParameter(gl.RENDERER)
    if (typeof r === 'string' && r !== '' && !/^webkit webgl$/i.test(r)) name = r
    if (name === null) {
      const ext = gl.getExtension('WEBGL_debug_renderer_info')
      const u = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : null
      if (typeof u === 'string' && u !== '') name = u
    }
  } catch {
    name = null
  }
  return { webgl2, renderer: name }
}

/**
 * 光線で描く式の GLSL がこの行数を超えたら「大きな式」として、スライダー・再生で形が変わっている間はメッシュの面で描く。
 * 光線は画素ごと・1 歩ごとに式全体を計算するので、式の大きさがそのまま 1 コマの重さになる（コーヒーカップ → トーラスは 395 行で、
 * SwiftShader で 1 コマ 413 ms。メッシュは粗い格子の点だけを計算するので 26 ms）。ふつうの陰関数は 120〜190 行
 */
const RAY_HEAVY_LINES = 300

/**
 * 自動の判定で、実際の大きさで続けて測るときの間（ms）。測る描画で GPU の時計が上がるので、間は短くする
 * （RTX 2060 で 300 ms 空けると、時計が下がって 1 回目と同じくらい遅いことがあった）。1 回ずつ別のタスクにして、長く止めない
 */
const PROBE_RETRY_MS = 50
/**
 * 試しに描いて測るのは、視点・スライダーに触らなくなってこれだけたってから（ms）。測る間は画面が止まるので、回している途中や
 * 手を離した直後（すぐ次に動かし始める）に測ると、急にカクッと止まって見える
 */
const PROBE_QUIET_MS = 700
/** 再生などでいつまでも静かにならないとき、これだけ待ったら測る（ms。指・マウスで触っている間は待ち続ける） */
const PROBE_WAIT_MS = 4000
/** メッシュに決まった式を測り直すまでの間（ms）。この回数だけ測り直す */
const GPU_RECHECK_MS = [4000, 20000, 90000]

/**
 * 見た目の切り替えで要る新しいシェーダーを裏で組み立てている間、前のコマの絵を残して待つ長さの上限（ms）。
 * 超えたら描く（組み立て終わるまで画面のスレッドが止まるが、絵がいつまでも変わらないよりよい）
 */
const SHADER_HOLD_MS = 4000
/**
 * ResizeObserver の知らせが無くても、描く所の大きさを測り直す間隔（コマ。60 コマ/秒で約 0.5 秒）。
 * 大きさは ResizeObserver で合わせるが、知らせを取りこぼすと（スマホの向き・シートの上下の後など、端末のブラウザによる）、
 * キャンバスが前の大きさのまま残り、シートを動かしても絵が動かず空白ができたままになる（2026-12-17 の報告）。
 * 測るのは container の clientWidth・clientHeight だけ（変わっていなければ resize はすぐ返る）
 */
const SIZE_CHECK_FRAMES = 30
/** 下が隠れていても、見えている所の高さはこれより小さくしない（CSS の画素。setBottomInset。ふつうはシートが上限で止まるので届かない） */
const MIN_SHOWN_PX = 40

/**
 * 画素ごとに描く 2D の平面・光線の箱。forced: ⚙ で画素ごと（GPU）を選んだ（自動の判定で測らない）。
 * deciding: 自動の判定の途中（測り直しを待っている。シーンには入れない）。
 * value: 値の塗り（value2dMaterial。文書 10 の SL4）。uPos は断面の位置（投影でも。paintPos）、色の範囲は paint
 */
type Gpu2dLayer = {
  mesh: THREE.Mesh
  mat: THREE.ShaderMaterial
  glsl: string
  key: string
  eq: number
  ready: boolean
  params: string[]
  forced: boolean
  deciding: boolean
  value: boolean
  /** 表示していない座標の速い道（文書 10 の SL5 の 5）: 計算エンジンの列・式の座標の数・今 uPb に足してある分 */
  hidden: number[]
  dims: number
  shift: number[]
  /** 届いた 1 次式（直す前）と、それを作った依頼の斜めの断面の傾き（文書 10 の SL10。今の傾きに画面で直す） */
  base: number[]
  frame: TiltFrame | null
}
/**
 * 2D 表示の脱出時間の図の平面（文書 3 の F2。fractalMaterial.ts）。glsl は計算エンジンの fStart・fStep（予備の画像なら空）、
 * key は四角形の範囲、ready はシェーダーを組み立て終えてシーンに入れたか
 */
type FractalLayer = {
  mesh: THREE.Mesh
  mat: THREE.ShaderMaterial
  glsl: string
  /** ニュートン法の図（F3）なら 'newton'（脱出時間とは塗り方が違うので、変わったら材質を作り直す） */
  kind?: FractalInfo['kind']
  /** 予備の画像を塗る材質か（GLSL があっても、GPU では画素が見分けられない表示範囲では画像。文書 3 の K1） */
  tex?: boolean
  /** 広げた塗り方の材質か（文書 3 の F8。#define F_PAINT。⚙ の塗り方で入り切りが変わったら作り直す） */
  paint?: boolean
  key: string
  ready: boolean
  /**
   * shown は ⚙ の表示（深い拡大の層は、まだ絵が無い間は隠すので、設定を覚えておく）
   */
  deep?: DeepGpu
  shown?: boolean
}
/**
 * 反復の写像で動かす点の群（文書 3 の F5。iterateMaterial.ts）。点は頂点のバッファを持たず、頂点の番号から始めの点を作る（描く数は drawRange）。
 * fixed は GLSL に移せない式の、前もって計算した軌道の範囲と数（GPU の道では null: ⚙ の値か、表示範囲に入る最大の正方形）
 */
type IterateLayer = {
  points: THREE.Points
  mat: THREE.ShaderMaterial
  glsl: string
  kind?: FractalInfo['kind']
  fixed: { rect: [number, number, number, number]; nx: number; ny: number } | null
  /** ⚙ の始めの点の範囲（無ければ表示範囲に入る最大の正方形） */
  box?: [number, number, number, number]
  ready: boolean
}
/**
 * ためた格子の層（文書 10 の SL5。道 3）。shown: App が出すと決めた（断面の位置を動かしていて、メッシュの塗りが古い）。
 * 出している間はメッシュの塗りを隠す。材質は式のメッシュと同じ光の当たり方・同じ格子線の uniform（grid。式のメッシュを作り直したら材質も作り直す）。
 * ready: シェーダーを組み立て終えた。key は App の鍵（確かめる用）
 */
type SliceVolumeLayer = {
  mesh: THREE.Mesh
  mat: THREE.MeshStandardMaterial
  u: SliceVolumeUniforms
  tex: THREE.Data3DTexture
  grid: GridUniforms | null
  data: SliceVolumeData
  key: string
  shown: boolean
  ready: boolean
}
/** 3D のフラクタルの光線の層（文書 3 の I3。deMaterial.ts） */
type DeLayer = {
  mesh: THREE.Mesh
  mat: THREE.MeshStandardMaterial
  u: DeUniforms
  info: DeInfo
  /** 箱（[-h, h]³ と表示範囲の重なり）の文字列。変わったら箱を作り直す */
  key: string
  ready: boolean
}
type Gpu3dLayer = {
  mesh: THREE.Mesh
  mat: THREE.MeshStandardMaterial
  ray: RaycastUniforms
  glsl: string
  key: string
  ready: boolean
  axes: number[]
  params: string[]
  heavy: boolean
  /** 今、代わりにメッシュの面を見せているか */
  asMesh: boolean
  forced: boolean
  deciding: boolean
  hidden: number[]
  dims: number
  shift: number[]
}

/** 今の値の切り口の図の番号 = CUT_ID + 行の id（行の id と重ならない大きさ） */
const CUT_ID = 2 ** 40
/** 今の値の切り口の見た目: 下の図の塗りと見分けられるように、式の色の不透明な面 */
const cutStyle = (s: PlotStyle): PlotStyle => ({ ...s, opacity: 1, lineWidth: s.lineWidth + 2, hidden: undefined, valueColors: undefined, paintRange: undefined, paintShared: undefined, valueSign: undefined })

/** 等式 F = 0 の F の値の図か（積分の図の被積分関数は、濃さが |値| なので違う） */
const equationField = (s: PlotStyle | undefined) => s?.hidden?.mode === 'field' && s.hidden.opacity === 'zero'

/** 範囲を包む面 */
export interface ShapeShell {
  positions: Float32Array
  indices: Uint32Array
}

export class Viewer {
  private renderer: THREE.WebGLRenderer
  /** 目盛りの数字・軸の名前 */
  private labels: TextLabel[] = []
  private positionedLabels: TextLabel[] = []
  private readonly labelProjection = new THREE.Vector3()
  private readonly labelView = new THREE.Matrix4()
  private lastLabelView = new THREE.Matrix4()
  private labelLayoutWidth = 0
  private labelLayoutHeight = 0
  private scene = new THREE.Scene()
  private camera = new THREE.PerspectiveCamera(45, 1, 0.01, 1000)
  private controls: OrbitControls
  private frame = new THREE.Group() // 軸・目盛り・枠
  /** 図形を置く入れ物（2D の長さで開く倍率を持つ。文書 10 の SL13。3D・ふつうの 2D では倍率 1 で、何も変えない） */
  private root = new THREE.Group()
  /**
   * 式の計算の結果でない、図の座標に置く物（取っ手・手描きの途中の線・軌跡の印と残像・切り替えの残像・点を調べる図など）。
   * 倍率はいつも root と同じ（長さで開く・縦の倍率・上下の反転。文書 25 の FV23a）。視点を合わせる・押した点を探すときの対象には入らない
   */
  private marks = new THREE.Group()
  private plots = new Map<number, PlotObject>() // 式ごとの曲面・曲線
  private rotationTrails = new Map<number, RotationTrail>()
  /**
   * 2D 表示で、画素ごとに描く曲線・領域（計画 12 章の G4）。式の番号 → 平面と材質と、その GLSL・表示範囲。
   * あるときは、plots の線・面を隠して（カーソルの下の点にはそれを使う）、こちらを描く
   */
  private gpu2d = new Map<number, Gpu2dLayer>()
  /** 2D 表示の脱出時間の図（文書 3 の F2）。式の番号 → 平面と材質。拡大縮小・スライダーでは作り直さない（uniform だけ） */
  private fractals = new Map<number, FractalLayer>()
  /** 脱出時間の材質を作った回数（GLSL が変わったときだけ増える。c のスライダー・回数・脱出半径では増えない。確かめる用） */
  fractalBuilds = 0
  /** 点の群を動かす層（文書 3 の F5）。式の番号 → 点と材質。回数 t・範囲・数・色では作り直さない（uniform だけ） */
  private iterates = new Map<number, IterateLayer>()
  /** 点の群の材質を作った回数（GLSL が変わったときだけ増える。t を動かしても増えない。確かめる用） */
  iterateBuilds = 0
  /** 最後に届いた脱出時間・ニュートン法・反復の写像の図（軌道の配列は除く。⚙ の見せ方の切り替えで、計算し直さずに層を作り直す） */
  private lastFractal = new Map<number, FractalInfo>()
  /** 点の群を描けなかった（テクスチャが大きすぎる・WebGL の文脈が失われた）とき。App が点の数を前の値に戻して理由を出す（F5 の決めたこと 3） */
  onIterateFail: ((id: number, reason: string, lost?: boolean) => void) | null = null
  /** ためた格子の層（文書 10 の SL5。2D 表示だけ。式ごとに 1 つ） */
  private volumes = new Map<number, SliceVolumeLayer>()
  /** ためた格子の層の平面（App の setFlatPlane。テクスチャの軸との対応） */
  private volumePlane: Plane = 2
  /** 式ごとの、表示していない座標の今の断面の値（速い道。setGpuSlice） */
  private gpuSlices = new Map<number, number[]>()

  /**
   * 3D の陰関数を光線で描く箱（計画 12 章の G5）。式の番号 → 箱と材質と、その GLSL・表示範囲。
   * あるときは、plots の面（メッシュ）を隠して（カーソルの下の点・切り口のふたにはそれを使う）、こちらを描く
   */
  /** 画素ごとの値の画像の層（文書 4 の B0。2D 表示だけ） */
  private rasters = new Map<number, { mesh: THREE.Mesh; mat: THREE.ShaderMaterial; tex: THREE.DataTexture; info: RasterInfo }>()
  /**
   * 流れの絵の断面の積み重ねの層（文書 10 の SL9。式ごと）。sample は色の範囲を決める画素（最初の段から間引いたもの。正確な 1 枚の層も、
   * 積み重ねがある間はこの範囲で塗る: 差し替えで色が跳ばない）。shown の間は画像の層を隠す。ready はシェーダーを組み立て終えたか
   */
  private flowStacks = new Map<number, { mesh: THREE.Mesh; mat: THREE.ShaderMaterial; tex: THREE.Data3DTexture; data: FlowStackData; sample: RasterInfo; defaults: Map<string, RasterOptions>; key: string; shown: boolean; ready: boolean }>()
  /**
   * 流した点のかたまり（文書 4 の B4。FTLE の見方を伝える絵）。式の番号 → 点（黒い縁の白い点: 大きい黒の上に小さい白）と、全部のコマの位置。
   * コマは setBlobFrame で選ぶ（計算し直さない）
   */
  private blobs = new Map<number, { group: THREE.Group; geo: THREE.BufferGeometry; data: Float32Array; n: number; frame: number }>()
  /** 式ごとの、かたまりを流した割合（計算し直して層を作り直しても、同じコマを見せる） */
  private blobFrames = new Map<number, number>()
  private gpu3d = new Map<number, Gpu3dLayer>()
  /** 3D のフラクタルの光線の層（文書 3 の I3） */
  private des = new Map<number, DeLayer>()
  /**
   * 3D のフラクタルの押した点の光線 1 本（App が画面のスレッドの WASM の de_ray を入れる。文書 3 の I3）。
   * 結果は [t, 歩数, x, y, z, 法線 3 つ, マンデルバルブの脱出までの回数]、当たらない・準備待ちなら null
   */
  deRay: ((info: number[], o: number[], d: number[], t0: number, t1: number, pixel: number) => ArrayLike<number> | null) | null = null

  /** 座標系を使う式の、計算エンジンが返した形（移す前の位置と移した先）と、継ぎ目の頂点の組（s = 1 で初めて作る） */
  private morphSources = new Map<number, { mesh: MeshData; weld: Int32Array | null }>()
  /** 式ごとの移行のスライダーの値（0〜1。無ければ 0） */
  private morphValues = new Map<number, number>()
  /** 座標系の格子（計画 S39。座標系の番号 → 線と、元の位置・移した先・移行の値） */
  private coordGrids = new Map<number, { line: THREE.LineSegments; q: Float32Array; target: Float32Array; s: number }>()
  /** 表示範囲の外を切り落とす6枚の平面 */
  private boxPlanes: THREE.Plane[] = []
  /** 切り口の平面（切らないなら null） */
  private cutPlane: THREE.Plane | null = null
  private cut: CutRequest = null
  /** 曲面・曲線を切り落とす平面（表示範囲 + 切り口） */
  private clipPlanes: THREE.Plane[] = []
  /** 広げている幕（IV5）の切り取り面: clipPlanes の箱の面を、何も切らない遠くの面に置き換えたもの（数は同じなのでシェーダーを作り直さない。切り口の面はそのまま） */
  private openPlanes: THREE.Plane[] = []
  private nextOrder = 0
  /** 2D 表示（真上から見て、回転させない） */
  private flat = false
  /** 2D の目盛り・方眼・軸を画面に合わせるか（`?view2d=0` で前の動き: 表示範囲の長方形に付いた目盛り・外枠。文書 10 の VW1・D16） */
  private readonly view2d = view2dEnabled()
  /**
   * 2D で画面の範囲で計算し直すか（文書 10 の VW2。D16: `?view2d=1` のときだけ入。VW3 で既定を入にする）。
   * 切なら、切る平面・画素ごとの四角形・拡大の限度・奥行きの範囲は前のまま（設定の表示範囲）
   */
  private readonly view2dCompute = view2dRecompute()
  /** 2D の枠（方眼・軸）を作ったときの目盛りの間隔と、線を引いた範囲（画面の 1.5 倍）。null なら次に描く前に作る */
  private flatFrame: { step: number; stepY: number; up: number; log: string; drawn: Rect } | null = null
  /** 今の 2D の数字・軸の名前 */
  private flatLabels: FlatLabel[] = []
  /** 2D の数字（種類と文字 → 数字）。枠を作り直しても、同じ文字はテクスチャを作り直さずに使い回す（置いた位置の記憶も残るので点滅しない） */
  private flatLabelCache = new Map<string, FlatLabel>()
  /** 2D の枠を作った回数・数字のテクスチャを作った数・枠の置き直しの時間（ms）とその回数（確かめる用。`?framestats` で window.__flatFrame） */
  private flatStats = { builds: 0, textures: 0, ms: 0, updates: 0 }
  /**
   * 2D で計算する範囲（文書 10 の VW2。App が画面の範囲から決めて setFlatCompute で渡す）。表示範囲の外を切る横・奥の平面と、
   * 画素ごとに描く四角形をここに置く。null なら設定の表示範囲（3D・`?view2d=1` でないとき・まだ決まっていないとき）
   */
  private flatCompute: Rect | null = null
  /** 2D の画面の範囲の動きを見張る（変わったコマ・止まったときに onViewRect を呼ぶ） */
  private readonly viewWatch = new ViewWatch()
  /**
   * 2D で画面の範囲が変わったとき（VW2）。moving は動かしている最中か（押している・ホイールのならしの残り・慣性。
   * 最後の動きから 150 ms で止まったとみなし、moving = false で 1 回呼ぶ）。視点のリセットは moving = false で、その場で呼ぶ
   */
  onViewRect: ((view: Rect, moving: boolean, jumped: boolean) => void) | null = null
  /**
   * 深い拡大（文書 3 の K1。deepView.ts）: capable は深い拡大に入れる 2D（拡大の限度を f64 の刻みまで広げる）、
   * k は深い拡大の座標の単位 10^k の指数（深い拡大の間だけ。画面の座標は「中心からのずれ ÷ 10^k」。目盛りは中心からのずれ）
   */
  private deep: { capable: boolean; k: number | null } = { capable: false, k: null }
  /** 深い拡大の間に描く式（それ以外は setStyle で見えなくする。D8）。null ならふつう */
  private deepKeep: Set<number> | null = null
  /** 積分の図の「矢印」を非表示にしている間、一緒に消すベクトル場の式 */
  private quietFields: ReadonlySet<number> = new Set()
  private domain: Domain | null = null
  /** 画面の横・奥・縦の軸の名前（4次元以上で w などを表示するとき変わる） */
  private axisNames = ['x', 'y', 'z']
  private theme: Theme
  /** 遠近感の強さ = tan(視野角 / 2)。小さいほど平行投影に近い */
  private perspective = Math.tan(THREE.MathUtils.degToRad(22.5))
  /**
   * 画面の下側が何 px 隠れているか（スマホで式のシート・⚙・キーボードが重なる分。文書 24 の ML1・D1 の重ねる方式）。
   * キャンバスは隠れた所も含めて全画面のまま（大きさを変えない）で、カメラのずらし（setViewOffset）で図の中心を見えている所の真ん中に置く
   */
  private bottomInset = 0
  private resizeObserver: ResizeObserver
  private resizePending = false
  /** 次に大きさを測り直すまでのコマの数（SIZE_CHECK_FRAMES） */
  private sizeCheckIn = SIZE_CHECK_FRAMES
  private resizePreviewUntil = 0
  private sheetDragging = false

  setSheetDragging(active: boolean) {
    if (this.sheetDragging === active) return
    this.sheetDragging = active
    if (!active) this.dirty = true
  }
  /**
   * 描く所の大きさ（CSS の画素。resize で覚える）。毎コマの処理で container.clientWidth・clientHeight を読むと、
   * 画面の DOM が変わった直後には、その場でレイアウトを計算し直させてしまう（式の欄を書き換えている間など）
   */
  private viewW = 0
  private viewH = 0
  /**
   * 見えている所の大きさ（CSS の画素。吸引域などの画像の画素の数を決める。文書 4 の B5）。画像は画面の範囲（見えている所）に合わせて
   * 頼むので、スマホでシートの下に隠れた分（bottomInset）は入れない
   */
  viewSize(): [number, number] {
    return [Math.round(this.viewW), Math.round(this.shownH())]
  }

  /**
   * 画面の下側 px 分が、シート・⚙・キーボードで隠れていることを伝える（文書 24 の ML1。スマホの並びだけ。ほかは 0）。
   * キャンバスの大きさは変えず（renderer.setSize を呼ばない。キャンバスを消して作り直さないので、シートのドラッグ中も滑らか）、
   * カメラのずらしで図の中心を見えている所の真ん中に置く。2D の横の表示範囲は保つ（hasResizableSheet。前の「キャンバスを縮める」作りと同じ見え方）
   */
  setBottomInset(px: number) {
    const next = Number.isFinite(px) ? Math.max(0, Math.round(px)) : 0
    if (next === this.bottomInset) return
    // シートを動かしてもカメラの位置は変わらない。続けて動くのは操作中として扱う（前の resize と同じ）
    if (this.flat && this.viewW && this.viewH && this.fractals.size) {
      this.resizePreviewUntil = performance.now() + VIEW_SETTLE_MS
    }
    this.bottomInset = next
    this.dirty = true
    this.labelLayoutWidth = 0 // 端に張り付く数字・札を、見えている所の端に置き直す
    this.layoutPanes()
    this.updateProjection()
  }

  /** 隠れている高さ（キャンバスの高さを超えない。見えている所は少なくとも MIN_SHOWN_PX） */
  private hiddenH(): number {
    if (this.compare) return 0 // 窓は見えている所だけに置く
    return this.viewH > 0 ? Math.min(this.bottomInset, Math.max(0, this.viewH - MIN_SHOWN_PX)) : 0
  }

  /** 見えている所の高さ（CSS の画素。キャンバスの上端から。隠れていなければキャンバスの高さ） */
  private shownH(): number {
    return this.viewH - this.hiddenH()
  }

  /** 見えている所の縦横比（隠れていなければ camera.aspect と同じ） */
  private shownAspect(): number {
    if (this.compare) return this.compare.aspect // 距離は、比べていないときと同じに決める
    const h = this.shownH()
    return h > 0 && this.viewW > 0 ? this.viewW / h : this.camera.aspect
  }

  /** 見えている所の縦の半分の視野の tan（前の作りでの verticalHalfAngleTan。図を画面に収める距離はこれで決める） */
  private shownHalfTan(): number {
    return this.viewH > 0 ? (this.verticalHalfAngleTan() * this.shownH()) / this.viewH : this.verticalHalfAngleTan()
  }
  private stopped = false

  // ---- 描画を軽くするための状態 ----
  /** 描き直しが必要か（何も変わっていなければ描かない） */
  private dirty = true
  /** ふつうのときの画素密度（スマホの高い密度は 2 倍までに抑える） */
  private basePixelRatio = Math.min(window.devicePixelRatio, 2)
  /** 指やマウスでグラフを動かしている最中か */
  private interacting = false
  /** スライダーを動かしている・回転を再生しているなど、グラフが次々に変わっている最中か */
  private busy = false
  /**
   * 動かしている最中の描き方（画素密度・粗い版）。1コマにかかる時間を測って、遅いときだけ段階的に下げ、
   * 余裕があれば戻す（軽いグラフは止まっているときと同じ絵のまま。重いグラフでも、視点はなめらかに動かせる）
   */
  private quality = new MotionQuality()
  /** 図形が増えた・減った・差し替わった（quality に三角形の合計を伝え直す） */
  private sceneChanged = true
  /** 前の回（requestAnimationFrame）の時刻 */
  private lastTickAt = 0
  /** カメラが（ほぼ）止まってから何フレームたったか */
  private stillFrames = 0
  /** 前のフレームのカメラの位置と向き（止まったかどうかの判定に使う） */
  private lastCamPos = new THREE.Vector3()
  private lastCamQuat = new THREE.Quaternion()

  /**
   * 小窓の Viewer か（文書 18 の PP1。パラメータの平面の小窓。2D だけ）。本体の 1 つだけを前提にした所（開発中の window.__viewer・
   * `?framestats` の window の口）に書かず、捨てるときは WebGL の文脈も手放す（dispose）。押した点の札・取っ手・追従・なぞり描きは、
   * App が小窓に渡さないので出ない
   */
  readonly pane: boolean
  /** 2D の縦の軸の名前の上端（画面の上の端から CSS px）。本体は 8、小窓は値の札の下（paramPane.ts の paneNameTop。文書 18 の区切りの決めごと 12） */
  private nameTop: () => number

  constructor(private container: HTMLElement, private hasResizableSheet = () => false, opts: { pane?: boolean; nameTop?: () => number } = {}) {
    this.pane = !!opts.pane
    this.nameTop = opts.nameTop ?? (() => 8)
    // 描画の土台
    // ステンシルバッファは、媒介変数表示の立体の切り口のふたに使う
    this.renderer = new THREE.WebGLRenderer({ antialias: true, stencil: true })
    // 組み立て中のシェーダーのプログラムは、終わってから消す（#277。材質を捨てると three.js がすぐ消し、Chrome が警告を 12 回出す）
    deferLinkingProgramDeletes(this.renderer.getContext())
    this.transparency = new SurfaceTransparency(this.renderer)
    this.renderer.setPixelRatio(this.basePixelRatio)
    this.renderer.localClippingEnabled = true // 表示範囲の外を切り落とすため
    this.gpuInfo = readGpuInfo(this.renderer.getContext())
    container.appendChild(this.renderer.domElement)
    // 別のタブに切り替えた・GPU のメモリが足りなくなった などで、描画の土台（WebGL）が失われることがある。
    // three.js が戻してくれるが、このクラスは変わったときだけ描くので、戻ったら描き直さないと真っ白のまま残る。
    // 光線の描き方などは戻った土台で作り直す必要があるので、画面側に知らせて式を計算し直してもらう
    this.renderer.domElement.addEventListener('webglcontextlost', () => {
      // 捨てた後（小窓を消すときに自分で手放した文脈。dispose）は知らせない
      if (this.stopped) return
      console.warn('描画の土台（WebGL）が失われました')
      // 点の群（文書 3 の F5）: 点の数が多すぎて GPU が止まったかもしれないので、画面に知らせる（前の数に戻す）
      for (const id of this.iterates.keys()) this.onIterateFail?.(id, 'WebGL の文脈が失われました', true)
      // 深い拡大の GPU（文書 3 の K3）: 1 コマの回数の上限を半分にして、戻ったら描き直す
      for (const f of this.fractals.values()) f.deep?.lost()
      // IFS の点の数（文書 3 の I1。上限なし）など、画面の側で戻すもの
      this.onContextLost?.()
    })
    this.renderer.domElement.addEventListener('webglcontextrestored', () => {
      if (this.stopped) return
      this.dirty = true
      this.onContextRestored?.()
    })
    // タブに戻ったときも描き直す（隠れている間は描いていない）
    document.addEventListener('visibilitychange', this.onVisible)

    // 文字（目盛りの数字）用の重ね合わせ

    this.theme = LIGHT
    this.scene.background = new THREE.Color(this.theme.background)

    // カメラとマウス操作。操作モード（setControlMode）で切り替える
    // A: 左ドラッグ: 回転 / 右ドラッグ・Shift + 左ドラッグ: 移動 / ホイール・中ドラッグ: 拡大縮小
    // B: setupMouse を参照（Google Earth に近い操作）
    this.camera.up.set(0, 0, 1)
    this.controls = new OrbitControls(this.camera, this.renderer.domElement)
    this.setupFreehand() // なぞって描く状態は、ほかの操作より先に受け取る（文書 4 の E2）
    this.setupHandleDrag() // 点の取っ手のドラッグ（文書 6 の N4）も、視点の操作より先に受け取る
    this.setupMouse()
    this.setupWheel()
    this.setupPick()
    this.setupHover()
    this.setupJuliaHover()
    this.setupFlatHover()
    this.applyButtons()
    this.controls.enableDamping = true
    this.controls.dampingFactor = 0.1 // 指を離した後の慣性の回転を、少し早めに止める
    // 画素密度・粗い版は、動かし始めても すぐには下げない（1コマが遅いときだけ、loop の中で段階的に下げる）
    this.controls.addEventListener('start', () => {
      this.interacting = true
    })
    this.controls.addEventListener('end', () => (this.interacting = false))

    // 照明: 空と地面からの柔らかい光 + カメラと一緒に動く光（どの向きから見ても明るい）
    this.scene.add(new THREE.HemisphereLight(0xffffff, 0x8888aa, 1.4))
    const head = new THREE.DirectionalLight(0xffffff, 2.2)
    head.position.set(3, 4, 0)
    head.target.position.set(0, 0, -10)
    this.camera.add(head, head.target)
    // 図形は root の下に置く（2D の「長さで開く」（文書 10 の SL13）で、図形だけを横・奥に伸ばす。ほかのときは倍率 1）
    this.scene.add(this.camera, this.frame, this.root, this.marks)
    // 確かめる用の window の口は本体だけ（小窓が本体の口を上書きしない。文書 18 の PP0 の一覧）
    if (!this.pane && typeof location !== 'undefined' && new URLSearchParams(location.search).has('framestats')) {
      ;(window as unknown as { __flatFrame: () => unknown }).__flatFrame = () => this.flatFrameStats()
      ;(window as unknown as { __flatDots: () => unknown }).__flatDots = () => this.flatDotsStats()
      ;(window as unknown as { __inset: () => unknown }).__inset = () => this.insetStats()
      ;(window as unknown as { __surfaceMarks: () => unknown }).__surfaceMarks = () => this.surfaceMarkStats()
      ;(window as unknown as { __plotLabels: () => unknown }).__plotLabels = () => this.plotLabelStats()
    }

    // WebGL のコンテキストが失われて戻ったとき（スマホでアプリを切り替えて戻った、GPU がリセットされたなど）は、
    // three.js が GPU のデータを作り直すので、描き直す（何も変わっていないときは描かないので、そのままだと真っ白になる）
    this.renderer.domElement.addEventListener('webglcontextrestored', () => {
      this.dirty = true
    })

    this.resizeObserver = new ResizeObserver(() => { this.resizePending = true })
    this.resizeObserver.observe(container)
    this.resize()
    this.loop()
    // 開発中だけ: 操作のテスト（Playwright）からカメラの状態を読めるようにする（本番のビルドには入らない）。
    // 小窓（文書 18）は window.__pane（本体の __viewer を上書きすると、今ある確かめの道具が小窓を見てしまう）
    if (import.meta.env.DEV) {
      if (this.pane) (window as unknown as { __pane: Viewer | null }).__pane = this
      else (window as unknown as { __viewer: Viewer }).__viewer = this
    }
  }

  /** マウスの操作モード（A: 標準 / B: Google Earth に近い操作） */
  private controlMode: 'A' | 'B' = 'B'

  /** マウスの操作モードを変える */
  setControlMode(mode: 'A' | 'B') {
    this.controlMode = mode
    this.applyButtons()
  }

  /** OrbitControls に任せるボタンの割り当て（操作モードと 2D 表示で変わる） */
  private applyButtons() {
    const a = this.controlMode === 'A'
    this.controls.mouseButtons = {
      // B の左ドラッグは、A の Shift + 左ドラッグと同じ平行移動（OrbitControls に任せる）
      LEFT: this.flat || !a ? THREE.MOUSE.PAN : THREE.MOUSE.ROTATE,
      MIDDLE: a ? THREE.MOUSE.DOLLY : THREE.MOUSE.PAN,
      RIGHT: a ? THREE.MOUSE.PAN : THREE.MOUSE.DOLLY, // B の右ドラッグは setupMouse で受け取る
    }
    // B は回転の感度を下げる（1 では敏感すぎて操作しにくい）
    this.controls.rotateSpeed = a ? 1 : 0.5
  }

  /**
   * 操作モード B のマウス（パソコン）用の操作。OrbitControls より先に受け取る（操作 A は OrbitControls そのまま）。
   * - 左ドラッグ: 平行移動（A の Shift + 左ドラッグと同じ。OrbitControls に任せる）
   * - 右ドラッグ: 押した位置を中心に、上下で縮小・拡大、左右で回転
   * - Ctrl（Mac は ⌘）+ 左ドラッグ: カメラの位置を固定して、見る向きだけを変える（首を振る）
   * - 左ボタンを2回押して、2回目を押したままドラッグ・Shift + 左ドラッグ: 押した位置を中心に回転する
   *   （視点を動かして中心を画面の中央に持ってくることはしない。押した点はその場にとどまる）
   */
  private setupMouse() {
    const el = this.renderer.domElement
    type Drag = {
      x: number
      y: number
      id: number
      mode: 'look' | 'right' | 'orbit' | 'zoom'
      pivot: THREE.Vector3
      /** 右ドラッグで拡大縮小するときに進む向き（押したときのカーソルの向き） */
      fwd: THREE.Vector3
    }
    let last: Drag | null = null
    /** 前に左ボタンを押した時刻と位置（2回押しの判定に使う） */
    let prevLeft = { t: -1e9, x: 0, y: 0 }
    el.addEventListener(
      'pointerdown',
      (e) => {
        // スマホ（指）の操作は、パソコン用の調整（注視点の置き直し・慣性の停止・回転の感度）の前の挙動のまま、
        // OrbitControls にそのまま任せる（パソコン用の調整を入れたら、スマホでは操作しにくくなったため）
        if (e.pointerType === 'touch') {
          this.controls.rotateSpeed = 1
          return
        }
        this.applyButtons() // 回転の感度を、マウスの操作モードのものに戻す（指で操作した後かもしれない）
        // 操作 A（標準）の回転・移動は、パソコン用の調整（注視点の置き直し・Ctrl + ドラッグの見回し・慣性の停止）を
        // 入れる前の、OrbitControls そのままの操作にする。拡大縮小（中ドラッグ・ホイール）だけは B と同じ:
        // 押した位置に向かって拡大縮小し、近づききったら図形を通り抜けて進む
        if (this.controlMode === 'A' && e.button !== 1) return
        this.stopInertia() // 指を離した後の慣性の動きが残っていたら止める（新しい操作と混ざらないように）
        const look = e.button === 0 && (e.ctrlKey || e.metaKey) && !this.flat
        // 左ボタンの2回押し（0.35 秒以内・ほぼ同じ位置）
        const double =
          e.button === 0 &&
          e.timeStamp - prevLeft.t < 350 &&
          Math.hypot(e.clientX - prevLeft.x, e.clientY - prevLeft.y) < 8
        if (e.button === 0) prevLeft = double ? { t: -1e9, x: 0, y: 0 } : { t: e.timeStamp, x: e.clientX, y: e.clientY }
        let mode: Drag['mode']
        if (this.controlMode === 'A') mode = 'zoom' // 中ドラッグ
        else if (look) mode = 'look'
        else if (e.button === 2) mode = 'right'
        else if (e.button === 0 && (double || e.shiftKey) && !this.flat) mode = 'orbit'
        // 左ドラッグ・中ドラッグ: 平行移動なので、OrbitControls に任せる。
        // 移動の速さは注視点までの距離で決まるので、カーソルの下の図形の奥行きに注視点を置く（つかんだ点がカーソルについてくる）
        else {
          this.anchorTarget(e.clientX, e.clientY)
          return
        }
        e.stopImmediatePropagation() // OrbitControls には渡さない
        e.preventDefault()
        el.setPointerCapture(e.pointerId)
        const pivot =
          mode === 'look' ? new THREE.Vector3() : (this.pickContent(e.clientX, e.clientY) ?? this.controls.target.clone())
        const fwd = this.rayAt(e.clientX, e.clientY).ray.direction.clone()
        last = { x: e.clientX, y: e.clientY, id: e.pointerId, mode, pivot, fwd }
        this.interacting = true
      },
      { capture: true },
    )
    el.addEventListener('pointermove', (e) => {
      if (!last || e.pointerId !== last.id) return
      const dx = e.clientX - last.x
      const dy = e.clientY - last.y
      last = { ...last, x: e.clientX, y: e.clientY }
      if (last.mode === 'look') {
        this.look(dx, dy)
        return
      }
      if (last.mode === 'orbit') {
        // 左ドラッグの回転と同じ感度（画面の高さ分で半回転）
        const k = Math.PI / (this.container.clientHeight || 1)
        this.rotateAround(last.pivot, -dx * k)
        this.tiltAround(last.pivot, -dy * k)
        return
      }
      // 右ドラッグ: 上下は拡大縮小（100 px で約 1.6 倍）、左右は回転（2D 表示では回さない）。
      // 操作 A の中ドラッグは、上下の拡大縮小だけ
      this.zoomAround(last.pivot, Math.pow(0.995, dy), last.fwd)
      if (last.mode === 'right' && !this.flat) {
        const angle = (-dx * Math.PI) / (this.container.clientWidth || 1)
        this.rotateAround(last.pivot, angle)
        last.fwd.applyAxisAngle(this.camera.up.clone().normalize(), angle) // 進む向きもカメラと一緒に回す
      }
    })
    const end = (e: PointerEvent) => {
      if (!last || e.pointerId !== last.id) return
      // 見回した後は、注視点が何も無い所に向いているかもしれない。画面の中央の図形の奥行きに置き直す
      // （そのままだと、後の回転・拡大縮小が何も無い所を中心にして、感度もおかしくなる）
      if (last.mode === 'look') this.anchorTarget()
      last = null
      this.interacting = false
    }
    el.addEventListener('pointerup', end)
    el.addEventListener('pointercancel', end)
  }

  // ---- なぞって描く（文書 4 の E2）----
  //
  // 2D 表示の上を指（マウス）でなぞると、その点の列を画面側に渡す（画面側が間引いて点のリストの定義の行にする）。
  // 描く状態の間は、パン・拡大・点を押すことは止める。指を離すと描く状態は終わる

  private freehand: {
    done: (pts: [number, number][]) => void
    pts: [number, number][]
    id: number | null
    x: number
    y: number
    line: THREE.Line | null
  } | null = null

  /** なぞって描く状態か */
  get drawing(): boolean {
    return this.freehand !== null
  }

  /** なぞって描く状態にする（2D 表示のときだけ。できなければ false）。描き終えたら `done` に点（数学の座標）を渡す */
  startFreehand(done: (pts: [number, number][]) => void): boolean {
    if (!this.flat) return false
    this.stopFreehand()
    this.freehand = { done, pts: [], id: null, x: 0, y: 0, line: null }
    this.controls.enabled = false
    this.renderer.domElement.style.cursor = 'crosshair'
    return true
  }

  /** なぞって描く状態をやめる（描いた線は捨てる） */
  stopFreehand() {
    const f = this.freehand
    if (!f) return
    if (f.line) {
      this.marks.remove(f.line)
      f.line.geometry.dispose()
      ;(f.line.material as THREE.Material).dispose()
    }
    this.freehand = null
    this.controls.enabled = true
    this.renderer.domElement.style.cursor = ''
    this.dirty = true
  }

  /** 画面の点の、縦 0 の平面の上の座標（対数の軸では本当の値） */
  private flatPoint(clientX: number, clientY: number): [number, number] | null {
    const q = this.rootPoint(clientX, clientY)
    return q && fromLog(q, this.logs)
  }

  /** 画面の点の、縦 0 の平面の上の、図形の座標（対数の軸では log₁₀ の値） */
  private rootPoint(clientX: number, clientY: number): [number, number] | null {
    const w = this.rayAt(clientX, clientY).ray.intersectPlane(new THREE.Plane(new THREE.Vector3(0, 0, 1), 0), new THREE.Vector3())
    const q = w && this.fromWorld(w)
    return q && Number.isFinite(q.x) && Number.isFinite(q.y) ? [q.x, q.y] : null
  }

  private setupFreehand() {
    const el = this.renderer.domElement
    const add = (e: PointerEvent) => {
      const f = this.freehand
      if (!f) return
      const p = this.flatPoint(e.clientX, e.clientY)
      if (!p) return
      f.pts.push(p)
      f.x = e.clientX
      f.y = e.clientY
      // 描いている途中の線（式の色ではなく、文字の色の細い線）
      const pts = f.pts.map((p) => new THREE.Vector3(...toLog(p, this.logs), 0))
      if (!f.line) {
        f.line = new THREE.Line(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: this.theme.text, depthTest: false }))
        f.line.renderOrder = 10
        f.line.frustumCulled = false
        this.marks.add(f.line)
      }
      f.line.geometry.dispose()
      f.line.geometry = new THREE.BufferGeometry().setFromPoints(pts)
      this.dirty = true
    }
    el.addEventListener(
      'pointerdown',
      (e) => {
        const f = this.freehand
        if (!f) return
        e.stopImmediatePropagation() // パン・拡大・点を押すことには渡さない
        e.preventDefault()
        if (f.id !== null || e.button > 0) return
        f.id = e.pointerId
        el.setPointerCapture(e.pointerId)
        add(e)
      },
      { capture: true },
    )
    el.addEventListener(
      'pointermove',
      (e) => {
        const f = this.freehand
        if (!f || f.id !== e.pointerId) return
        e.stopImmediatePropagation()
        // 画面の 4 画素ごとに記録する
        if (Math.hypot(e.clientX - f.x, e.clientY - f.y) >= 4) add(e)
      },
      { capture: true },
    )
    const end = (e: PointerEvent) => {
      const f = this.freehand
      if (!f || f.id !== e.pointerId) return
      e.stopImmediatePropagation()
      add(e)
      const { done, pts } = f
      this.stopFreehand()
      done(pts)
    }
    el.addEventListener('pointerup', end, { capture: true })
    el.addEventListener('pointercancel', end, { capture: true })
  }

  // ---- 点のドラッグ（文書 6 の N4・D6）----
  //
  // 動かせる点（取っ手。dragPoints.ts）を、式の色の丸に白い縁の輪で描く。輪の 12 画素（タッチは 20 画素）以内で押し始めたときだけ、
  // 視点の操作（OrbitControls・setupMouse）に渡さずにドラッグにする。それ以外は今までどおりの視点の操作。
  // 2 本目の指が触れたら、ドラッグをやめる（2 本指の操作は視点の操作。6 章）。動かすたびに onDragHandle で画面側に知らせる

  /** 式ごとの取っ手と、その輪 */
  private handleSets = new Map<number, { list: Handle[]; dots: THREE.Points | null }>()
  /** つかんでいる取っ手（式・番号・指）と、カーソルの下の点を求める面（3D。2D は縦 0 の平面） */
  private handleDrag: { id: number; k: number; pointer: number; plane: THREE.Plane | null; moved: boolean; x: number; y: number; held: Handle } | null = null
  /**
   * 取っ手を動かしたとき（p はカーソルの下の点、pixel は 1 画素の長さ、span は表示範囲の幅。どれも表示中の座標）。held はつかんだときの取っ手、
   * ray は 3D のカーソルの視線（面の上の点を動かすとき。文書 27 の NQ4。2D は null）
   */
  onDragHandle: ((id: number, k: number, p: Vec3, pixel: number, span: number, held: Handle, ray: { from: Vec3; dir: Vec3 } | null) => void) | null = null
  /** 取っ手をつかんだ・離したとき */
  onDragState: ((dragging: boolean) => void) | null = null

  /** 最後に触った取っ手 */
  private handleTouched: { id: number; k: number } | null = null
  /** 複素数の行（complexRow.ts）の図の点を押した。使ったら true（ふつうの「押した点の札」を出さない） */
  onComplexPress: ((r: PickResult | null, clientX: number, clientY: number) => boolean) | null = null
  /** 3D の縦の目盛りの文（複素数の行の高さを圧縮したとき、元の値を書く）。null ならふつうの数 */
  private zTickText: ((v: number) => string) | null = null
  setZTickText(text: ((v: number) => string) | null) {
    if (this.zTickText === text) return
    this.zTickText = text
    if (!this.flat && this.domain) this.buildFrame(this.domain)
    this.dirty = true
  }

  /** 次につかむとき、重なった取っ手の中でこれを先にする（今置いた点） */
  touchHandle(id: number, want: (h: Handle) => boolean) {
    const k = this.handleSets.get(id)?.list.findIndex(want) ?? -1
    if (k >= 0) this.handleTouched = { id, k }
  }

  /** 画面の点の下の、高さ z の水平な面の上の点（2D は平面の点）。無ければ null */
  levelPoint(clientX: number, clientY: number, z: number): Vec3 | null {
    return this.dragPoint(clientX, clientY, this.flat ? null : new THREE.Plane(new THREE.Vector3(0, 0, 1), -z))
  }

  /** 複素数の行の印: ひし形の点と、断面・円の線。点に付いていく SVG を図の上に重ねる（押す操作は通す） */
  private complexSvg: SVGSVGElement | null = null
  private complexMarks: ComplexMarks | null = null
  setComplexMarks(m: ComplexMarks | null) {
    this.complexMarks = m
    if (!m) {
      this.complexSvg?.remove()
      this.complexSvg = null
      return
    }
    if (!this.complexSvg) {
      const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
      svg.setAttribute('class', 'complex-marks')
      svg.setAttribute('aria-hidden', 'true')
      Object.assign(svg.style, { position: 'absolute', left: '0', top: '0', width: '100%', height: '100%', pointerEvents: 'none', zIndex: '1', overflow: 'hidden' })
      this.container.appendChild(svg)
      this.complexSvg = svg
    }
    this.placeComplexMarks()
  }

  private placeComplexMarks() {
    const [m, svg] = [this.complexMarks, this.complexSvg]
    if (!m || !svg) return
    const at = (p: Vec3) => this.toScreen(this.toWorld(new THREE.Vector3(...this.put(p), this.flat ? 0 : p[2])))
    let path = ''
    let pen = 'M'
    for (const p of m.line) {
      const q = at(p)
      if (q) path += `${pen}${q.x.toFixed(1)} ${q.y.toFixed(1)}`
      pen = q ? 'L' : 'M'
    }
    const cross = (m.cross ?? [])
      .map(({ points, color }) => {
        let d = ''
        let next = 'M'
        for (const p of points) {
          const q = at(p)
          if (q) d += `${next}${q.x.toFixed(1)} ${q.y.toFixed(1)}`
          next = q ? 'L' : 'M'
        }
        return d && `<path d="${d}" fill="none" stroke="#fff" stroke-width="4.5" stroke-opacity="0.8"/><path d="${d}" fill="none" stroke="${color}" stroke-width="2.4"/>`
      })
      .join('')
    const diamonds = m.points
      .map(({ at: p, big, round, label, sub }) => {
        const q = at(p)
        if (!q) return ''
        const r = big ? 9 : 7
        const name = label ? `<text x="${q.x + 13}" y="${q.y - 9}" font-family="serif" font-style="italic" font-size="17" font-weight="600" fill="#222" stroke="#fff" stroke-width="4" paint-order="stroke">${label.replace(/[<&]/g, '')}</text>` + (sub ? `<text x="${q.x + (q.x > this.container.clientWidth - 190 ? -13 : 13)}" y="${q.y + 25}" text-anchor="${q.x > this.container.clientWidth - 190 ? 'end' : 'start'}" font-family="system-ui, sans-serif" font-size="12" fill="#222" stroke="#fff" stroke-width="3.5" paint-order="stroke">${sub.replace(/[<&]/g, '')}</text>` : '') : ''
        if (round) return `<circle cx="${q.x}" cy="${q.y}" r="8" fill="#ffd34d" stroke="#222" stroke-width="2.5"/>${name}`
        return name + `<path d="M${q.x} ${q.y - r}L${q.x + r} ${q.y}L${q.x} ${q.y + r}L${q.x - r} ${q.y}Z" fill="${big ? '#fff' : '#222'}" stroke="${big ? '#222' : '#fff'}" stroke-width="2.5"/>`
      })
      .join('')
    const dots = (m.dots ?? [])
      .map(({ at: p, kind, label }) => {
        const q = at(p)
        if (!q) return ''
        const [x, y] = [q.x.toFixed(1), q.y.toFixed(1)]
        const name = label ? `<text x="${q.x + 9}" y="${q.y + 17}" font-family="system-ui, sans-serif" font-size="12" fill="#a3182c" stroke="#fff" stroke-width="3.5" paint-order="stroke">${label.replace(/[<&]/g, '')}</text>` : ''
        if (kind === 'root') return `<circle cx="${x}" cy="${y}" r="6" fill="#d81b3c" stroke="#fff" stroke-width="2"/>${name}`
        if (kind === 'start') return `<circle cx="${x}" cy="${y}" r="4" fill="#fff" stroke="#7b2cbf" stroke-width="2.4"/>`
        const cut = `M${q.x - 5} ${q.y - 5}l10 10M${q.x + 5} ${q.y - 5}l-10 10`
        return `<path d="${cut}" stroke="#fff" stroke-width="5"/><path d="${cut}" stroke="#222" stroke-width="2"/>`
      })
      .join('')
    const html = cross + (path && `<path d="${path}" fill="none" stroke="#fff" stroke-width="5" stroke-opacity="0.8"/><path d="${path}" fill="none" stroke="#222" stroke-width="2"/>`) + dots + diamonds
    if (svg.innerHTML !== html) svg.innerHTML = html
  }

  /** 取っ手を動かしている間か */
  get draggingHandle(): boolean {
    return this.handleDrag !== null
  }

  /** 式の取っ手を置き換える（空なら消す）。動かせない点（fixed）は輪を描かない */
  setHandles(id: number, list: Handle[]) {
    const old = this.handleSets.get(id)
    if (old?.dots) {
      this.marks.remove(old.dots)
      old.dots.geometry.dispose()
      // 材質は次に描いた後で捨てる（retired。結果が届くたびに作り直すので、シェーダーを組み立て直さないように）
      this.retired.push(old.dots.material as THREE.Material)
    }
    if (list.length === 0) {
      this.handleSets.delete(id)
      this.dirty = true
      return
    }
    // 対数の軸に無い点（x = 0 の初期値など。文書 25 の FV23b）は置かない
    const shown = list.filter((h) => draggable(h) && h.kind !== 'probe' && this.put(h.at).every(Number.isFinite))
    let dots: THREE.Points | null = null
    if (shown.length > 0) {
      const color = new THREE.Color(this.styles.get(id)?.color ?? '#2b6cb0').getHex()
      dots = makeFlatDots(
        shown.map((h) => ({ p: [...this.put(h.at), this.flat ? 0 : h.at[2]] as [number, number, number], px: HANDLE_PX, filled: true, color, ring: 0xffffff })),
        this.theme.background,
        1e6 + 1,
      )
      dots.visible = this.styles.get(id)?.visible !== false
      this.marks.add(dots)
    }
    this.handleSets.set(id, { list, dots })
    this.dirty = true
  }

  /** 式の取っ手（無ければ空） */
  handlesOf(id: number): Handle[] {
    return this.handleSets.get(id)?.list ?? []
  }

  /** 取っ手の輪の色・見せるか（式の色・表示が変わったとき） */
  private styleHandles(id: number, style: PlotStyle) {
    const h = this.handleSets.get(id)
    if (!h?.dots) return
    h.dots.visible = style.visible !== false
    setAllDotColors(h.dots, style.color, 0xffffff)
    this.dirty = true
  }

  /** 画面の (clientX, clientY) から px 以内で一番近い、動かせる取っ手（見えている式だけ） */
  handleAt(clientX: number, clientY: number, px: number): { id: number; k: number } | null {
    if (this.onRight(clientX, clientY)) return this.compare!.spec.twins ? null : this.inRight(() => this.handleAt(clientX, clientY, px))
    const { x: sx, y: sy } = this.paneXY(clientX, clientY)
    let best: { id: number; k: number; d: number } | null = null
    /** 後から触った取っ手（複素数の行の点と、スライダーの点が重なったとき、こちらを先につかむ） */
    let last: { id: number; k: number; d: number } | null = null
    let probe = false
    for (const [id, set] of this.handleSets) {
      if (!(set.dots ? set.dots.visible : set.list.some((h) => h.kind === 'probe') && this.styles.get(id)?.visible !== false)) continue
      for (let k = 0; k < set.list.length; k++) {
        const h = set.list[k]
        if (!draggable(h)) continue
        const q = this.toScreen(this.toWorld(new THREE.Vector3(...this.put(h.at), this.flat ? 0 : h.at[2])))
        if (!q) continue
        const d = Math.hypot(q.x - sx, q.y - sy)
        if (d > px) continue
        probe ||= h.kind === 'probe'
        if (this.handleTouched?.id === id && this.handleTouched.k === k) last = { id, k, d }
        if (!best || d < best.d) best = { id, k, d }
      }
    }
    if (probe && last) best = last
    return best && { id: best.id, k: best.k }
  }

  /** 点 p の所の、画面の 1 画素の長さ（表示中の座標で） */
  pixelSizeAt(p: Vec3): number {
    const a = new THREE.Vector3(...(anyLog(this.logs) ? this.put(p.map((v) => Math.max(v, 1e-300))) : [p[0], p[1]] as const), this.flat ? 0 : p[2])
    const right = new THREE.Vector3().setFromMatrixColumn(this.camera.matrixWorld, 0).normalize()
    const qa = this.toScreen(a)
    const qb = this.toScreen(a.clone().add(right))
    const d = qa && qb ? Math.hypot(qb.x - qa.x, qb.y - qa.y) : 0
    return d > 0 ? 1 / d : this.markRadius(1) / Math.max(this.viewW, 1)
  }

  /** 表示範囲の幅（欄に書く刻みの元。2D は今の画面の横の幅） */
  viewSpan(): number {
    const d = this.domain
    if (this.flat) return this.pixelSizeAt([0, 0, 0]) * this.viewW
    return d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin) : 10
  }

  /** カーソルの下の点（2D は縦 0 の平面、3D は取っ手を通るつかむ面） */
  private dragPoint(clientX: number, clientY: number, plane: THREE.Plane | null): Vec3 | null {
    if (this.flat || !plane) {
      const q = this.flatPoint(clientX, clientY)
      return q ? [q[0], q[1], 0] : null
    }
    const q = this.rayAt(clientX, clientY).ray.intersectPlane(plane, new THREE.Vector3())
    return q && [q.x, q.y, q.z].every(Number.isFinite) ? [q.x, q.y, q.z] : null
  }

  private setupHandleDrag() {
    const el = this.renderer.domElement
    let touches = 0
    let queued: { x: number; y: number }[] = []
    const send = () => {
      const list = queued
      queued = []
      for (const at of list) move(at)
    }
    const move = (at: { x: number; y: number }) => {
      const g = this.handleDrag
      if (!g) return
      // 商の類の点は、動かすと写しの数が変わる（つかんだときの取っ手で続ける）
      const own = g.held.kind === 'class'
      const h = own ? g.held : this.handleSets.get(g.id)?.list[g.k]
      const ray = this.flat ? null : this.rayAt(at.x, at.y).ray
      const p = this.dragPoint(at.x, at.y, g.plane) ?? (own && ray ? g.held.at : null)
      if (!h || !p) return
      this.onDragHandle?.(g.id, g.k, p, this.pixelSizeAt(h.at), this.viewSpan(), g.held, ray && { from: ray.origin.toArray(), dir: ray.direction.toArray() })
    }
    const finish = (e: PointerEvent | null) => {
      const g = this.handleDrag
      if (!g) return
      send()
      this.handleDrag = null
      el.style.cursor = ''
      this.onDragState?.(false)
      // 動かさずに離したときは、押したことにする（取っ手の点の値の札。setupPick には pointerdown が届いていないため）
      if (e && !g.moved && e.pointerType !== 'touch' && g.held.kind !== 'probe') {
        const r = this.pickAtScreen(e.clientX, e.clientY)
        this.onPick?.(r && { ...r, screen: [e.clientX, e.clientY] })
      }
    }
    el.addEventListener(
      'pointerdown',
      (e) => {
        if (e.pointerType === 'touch') touches++
        if (this.freehand) return
        // 2 本目の指: ドラッグをやめ、視点の操作にする
        if (this.handleDrag) {
          if (e.pointerType === 'touch') finish(null)
          return
        }
        if (touches > 1 || e.button !== 0 || e.shiftKey || e.ctrlKey || e.metaKey || e.altKey) return
        const hit = this.handleAt(e.clientX, e.clientY, e.pointerType === 'touch' ? HANDLE_HIT_PX.touch : HANDLE_HIT_PX.mouse)
        if (!hit) return
        e.stopImmediatePropagation() // 視点の操作・点を押すことには渡さない
        e.preventDefault()
        el.setPointerCapture(e.pointerId)
        this.stopInertia()
        const h = this.handleSets.get(hit.id)!.list[hit.k]
        this.handleTouched = hit
        const plane = this.flat ? null : h.kind === 'probe' || (h.kind === 'complex' && h.at[2] !== 0) ? new THREE.Plane(new THREE.Vector3(0, 0, 1), -h.at[2]) : ((upright(h) && this.standingPlane(new THREE.Vector3(...h.at))) || this.grabPlane(new THREE.Vector3(...h.at)))
        this.handleDrag = { ...hit, pointer: e.pointerId, plane, moved: false, x: e.clientX, y: e.clientY, held: h }
        el.style.cursor = 'grabbing'
        this.onDragState?.(true)
      },
      { capture: true },
    )
    el.addEventListener(
      'pointermove',
      (e) => {
        const g = this.handleDrag
        if (!g) {
          // マウスで取っ手に乗ったら、つかめる印のカーソル
          if (e.pointerType === 'mouse' && e.buttons === 0 && !this.freehand && this.handleSets.size > 0) {
            const over = this.handleAt(e.clientX, e.clientY, HANDLE_HIT_PX.mouse) !== null
            const want = over ? 'grab' : ''
            if (el.style.cursor !== want && (over || el.style.cursor === 'grab')) el.style.cursor = want
          }
          return
        }
        if (e.pointerId !== g.pointer) return
        e.stopImmediatePropagation()
        if (!g.moved && Math.hypot(e.clientX - g.x, e.clientY - g.y) < 2) return
        g.moved = true
        // 1 コマに 1 回だけ知らせる（最後の位置）。複素数の行の点は、通った道で値が変わるので、途中の位置も全部
        // （1 コマに何回も動いた分・ブラウザがまとめて渡した分。抜けると、速く描いた円が近道になる）
        if (queued.length === 0) requestAnimationFrame(send)
        const every = g.held.kind === 'probe'
        if (!every) queued = []
        const way = every ? (e.getCoalescedEvents?.() ?? []).map((c) => ({ x: c.clientX, y: c.clientY })) : []
        const end = { x: e.clientX, y: e.clientY }
        const last = way[way.length - 1]
        queued.push(...way, ...(last && last.x === end.x && last.y === end.y ? [] : [end]))
      },
      { capture: true },
    )
    const up = (e: PointerEvent) => {
      if (e.pointerType === 'touch') touches = Math.max(0, touches - 1)
      const g = this.handleDrag
      if (!g || e.pointerId !== g.pointer) return
      e.stopImmediatePropagation()
      finish(e.type === 'pointerup' ? e : null)
    }
    el.addEventListener('pointerup', up, { capture: true })
    el.addEventListener('pointercancel', up, { capture: true })
  }

  // ---- 点を押すと値が出る（学習用。計画のおすすめ 1）----
  //
  // グラフをクリック（タップ）すると、押した所に一番近い曲線の点・曲面の点・注目する点（極値・零点など）を探して、
  // onPick で画面側に知らせる。画面側は値を計算して showPick で印と札を出す。ドラッグ（視点の操作）は押したことにしない

  /** 式ごとの、注目する点（[x, y, z, 種類, 塗り, 相手, …]。1 点 POI_STRIDE 個）と、曲線の点の列（途切れる所に NaN） */
  private poiData = new Map<number, Float64Array>()
  private curvePts = new Map<number, Float32Array>()
  /**
   * 式ごとの、頂点を送る基準点（文書 3 の K0。MeshData.origin。0 の行は入れない）。結果の座標の Float32Array は全部この点からの差なので、
   * それから作った物（曲面の group・曲線・添えの線・穴の印など）は position をこの点にする（three.js は位置を f64 で合成する）
   */
  private plotOrigins = new Map<number, Origin>()

  /** 式 id の結果の座標から作った物 obj を、基準点に置く（基準点が 0 の行では何もしない。文書 3 の K0） */
  private atOrigin(id: number, obj: THREE.Object3D) {
    const o = this.plotOrigins.get(id)
    if (!o) return
    obj.position.set(o[0], o[1], o[2])
    obj.userData.origin = o
  }

  /** 分野ごとの見方の絵（文書 25 の Scene。views/sceneLayer.ts） */
  private scenes = new SceneLayers({
    add: (id, obj) => {
      this.atOrigin(id, obj)
      this.root.add(obj)
    },
    remove: (obj) => this.root.remove(obj),
    retire: (m) => this.retired.push(m),
    blend: (m) => this.transparency.register(m),
    changed: () => {
      this.dirty = true
    },
    env: () => ({
      flat: this.flat,
      clip: this.clipPlanes,
      size: [this.viewW, this.viewH],
      background: this.theme.background,
      text: this.theme.text,
      floatLinear: this.renderer.extensions.has('OES_texture_float_linear'),
      floatTarget: this.renderer.extensions.has('EXT_color_buffer_float') || this.renderer.extensions.has('EXT_color_buffer_half_float'),
    }),
  })

  /** 行の図でない絵（写した先の小窓・本体のカーソルの印。文書 25 の FV14b）の見た目。id は行の id と重ならないもの（imagePane.ts） */
  private overlays = new Map<number, SceneStyle>()
  /** 行の図でない絵を置く・替える（null なら消す）。座標は元の座標のまま */
  setOverlay(id: number, scene: SceneData | null, style?: SceneStyle) {
    if (!scene || !style) {
      if (this.overlays.delete(id)) this.scenes.remove(id)
      return
    }
    const own = { color: style.color, lineWidth: style.lineWidth, opacity: style.opacity }
    this.overlays.set(id, own)
    this.scenes.set(id, scene, undefined, own)
  }
  setOverlayStyle(id: number, style: SceneStyle) {
    if (!this.overlays.has(id)) return
    this.overlays.set(id, style)
    this.scenes.style(id, style)
    this.dirty = true
  }

  /** 式の下の ▶ のコマ（null は絵の初めのコマ）。計算エンジンには頼まない（文書 25 の FV0b） */
  setSceneFrame(id: number, k: number | null) {
    this.scenes.frame(id, k)
  }

  /** 時間と周波数の図の上の、音の鳴っている所の縦線（null は消す。文書 30 の DF8） */
  setSceneCursor(id: number, x: number | null) {
    this.scenes.cursor(id, x)
  }

  /**
   * 画面の側で、元の座標（f64）から点・線の Float32Array を作るときの基準点（表示範囲・2D の計算する範囲から、計算エンジンと同じ決まり。
   * ふつうの表示範囲では 0 で、そのときは引かない。文書 3 の K0）
   */
  private viewAnchor(): Origin {
    const r = this.planeRect()
    const d = this.domain
    if (!r || !d) return [0, 0, 0]
    return chooseOrigin({ ...r, zmin: d.zmin, zmax: d.zmax }, this.flat)
  }
  /** 押した点の印（3D は球、2D は平らな円） */
  private pickMarker: THREE.Mesh | THREE.Points | null = null
  /** 押した点の印の色（2D・3D を切り替えたとき作り直すため） */
  private pickColor = '#222222'
  /** 押した注目する点が ○（集合に入らない点。文書 15 の PI5）なら、2D の押した印も ○ にする（● で ○ を隠さない） */
  private pickOpen = false
  /** 印を出している式の注目する点（3D は灰色の球、2D は灰色の平らな円） */
  private poiDots: THREE.InstancedMesh | THREE.Points | null = null
  /** 注目する点の、乗った・押した様子（点の番号 → 様子。2D で大きく描く。PI2 がつなぐ） */
  private poiStates = new Map<number, 'hover' | 'pressed'>()
  private pickLabel: HTMLDivElement | null = null
  private pickAt: THREE.Vector3 | null = null
  /** 印を出している式 */
  private pickFor: number | null = null
  /** 押した所の結果を受け取る（何も無い所なら null） */
  onPick: ((r: PickResult | null) => void) | null = null
  /** 利用者が視点を動かし始めたとき（押したまま 5 px より動かした・2 本指・ホイール）。フラクタルの押した点の札を消すため */
  onUserMove: (() => void) | null = null
  /** 押した点の印を出しているか */
  get pickShown(): boolean {
    return this.pickAt !== null
  }
  /**
   * マウスで注目する点に乗ったとき（文書 15 の D17。2D で、選んだ行の点の 12 px 以内）。札の文を返す（null なら札を出さない）。
   * null の間（設定が切）は乗った様子を出さない
   */
  onPoiHover: ((r: PickResult) => string | null) | null = null
  /** 乗った札（薄い。押すと確定する前の札） */
  private hoverLabel: HTMLDivElement | null = null
  /** 乗っている注目する点の番号と、その点 */
  private hoverIndex: number | null = null
  private hoverAt: THREE.Vector3 | null = null

  /** 押したときに探す、曲線の点の列と注目する点を覚える（applyPlot の後に呼ぶ。applyPlot は種類が変わると removePlot を呼ぶため） */
  private notePickData(id: number, mesh: MeshData) {
    if (mesh.curve && mesh.positions.length > 0) this.curvePts.set(id, mesh.positions)
    else this.curvePts.delete(id)
    // 2D の注目する点は、選んだ行だけを別の頼みで求めて setPoi で渡す（D11）。描き直しの結果では変えない
    if (!this.flat) this.setPoi(id, mesh.poi)
  }

  /**
   * 式の注目する点（[x, y, z, 種類, 塗り, 相手, …]）を置き換える（無ければ消す）。2D では画面側が選んだ行だけを頼んで渡す（文書 15 の PI2）。
   * 印を出している式なら点を置き直し、押した点の様子は同じ場所の点に付け直す（並びが変わることがあるため）
   */
  setPoi(id: number, poi: Float64Array | undefined) {
    if (poi && poi.length >= POI_STRIDE) this.poiData.set(id, poi)
    else this.poiData.delete(id)
    if (this.pickFor !== id) return
    this.poiStates.clear()
    this.clearHover()
    const p = this.pickAt
    if (p && poi) {
      const tol = 1e-7 * (1 + Math.abs(p.x) + Math.abs(p.y))
      const at = (k: number) => this.put([poi[k], poi[k + 1]])
      for (let k = 0; k + POI_STRIDE <= poi.length; k += POI_STRIDE) {
        if (Math.abs(at(k)[0] - p.x) <= tol && Math.abs(at(k)[1] - p.y) <= tol && (this.flat || Math.abs(poi[k + 2] - p.z) <= tol)) {
          this.poiStates.set(k / POI_STRIDE, 'pressed')
          break
        }
      }
    }
    this.placePoiDots()
  }

  /** 全部の式の注目する点を消す（2D・3D を切り替えたとき。求め方が違うため） */
  clearPoi() {
    this.poiData.clear()
    this.poiStates.clear()
    this.clearHover()
    this.placePoiDots()
  }

  /** 印を出している（選んだ）式（無ければ null） */
  get pickedRow(): number | null {
    return this.pickFor
  }

  /**
   * 行を選ぶ（印と札は出さず、注目する点だけ。式の欄に入ったとき。D18）。null で選びを消す。
   * もう選んでいる行なら何もしない（押した印と札はそのまま）
   */
  selectRow(id: number | null) {
    if (id === this.pickFor) return
    if (id === null) return this.showPick(null)
    this.dropPickMarker()
    this.pickAt = null
    this.pickFor = id
    this.poiStates.clear()
    this.clearHover()
    if (this.pickLabel) this.pickLabel.hidden = true
    this.placePoiDots()
  }

  /** 選んだ行の注目する点のうち、画面の (clientX, clientY) から px 以内で一番近い点（無ければ null） */
  poiAt(clientX: number, clientY: number, px: number): PickResult | null {
    const id = this.pickFor
    const poi = id === null ? undefined : this.poiData.get(id)
    if (id === null || !poi || !mainPlotVisible(this.plots.get(id), this.styles.get(id))) return null
    const { x: sx, y: sy } = this.paneXY(clientX, clientY)
    let best: { k: number; d: number } | null = null
    for (let k = 0; k + POI_STRIDE <= poi.length; k += POI_STRIDE) {
      const q = this.toScreen(this.toWorld(new THREE.Vector3(...this.put([poi[k], poi[k + 1]]), this.flat ? 0 : poi[k + 2])))
      if (!q) continue
      const d = Math.hypot(q.x - sx, q.y - sy)
      if (d <= px && (!best || d < best.d)) best = { k, d }
    }
    return best ? this.poiResult(id, poi, best.k) : null
  }

  /** 選んだ行の注目する点の i 点目（並びの番号）の結果（無ければ null。断面の位置を動かした後に札を出し直す。PI6） */
  poiByIndex(i: number): PickResult | null {
    const id = this.pickFor
    const poi = id === null ? undefined : this.poiData.get(id)
    if (id === null || !poi || i < 0 || POI_STRIDE * (i + 1) > poi.length) return null
    return this.poiResult(id, poi, POI_STRIDE * i)
  }

  /** 注目する点の並びの k 番目（1 点 POI_STRIDE 個の先頭の位置）の結果。同じ点にある種類をまとめる（原点が零点でも縦軸との交点でもある、など） */
  private poiResult(id: number, poi: Float64Array, k: number): PickResult {
    const [x, y, z] = [poi[k], poi[k + 1], poi[k + 2]]
    const kinds: number[] = []
    const partners: number[] = []
    for (let j = 0; j + POI_STRIDE <= poi.length; j += POI_STRIDE) {
      const same = Math.abs(poi[j] - x) + Math.abs(poi[j + 1] - y) + Math.abs(poi[j + 2] - z) <= 1e-9 * (1 + Math.abs(x) + Math.abs(y) + Math.abs(z))
      if (same && !kinds.includes(poi[j + 3])) kinds.push(poi[j + 3])
      // 交点（種類 13）は相手ごとに 1 つずつ並ぶ（PI4）
      if (same && poi[j + 3] === 13 && poi[j + 5] >= 0 && !partners.includes(poi[j + 5])) partners.push(poi[j + 5])
    }
    return {
      id,
      point: [x, y, z],
      poi: poi[k + 3],
      kinds: kinds.sort((a, b) => a - b),
      index: k / POI_STRIDE,
      filled: poi[k + 4] !== 0,
      ...(partners.length > 0 ? { partners } : {}),
    }
  }

  /** 乗った様子と薄い札を消す */
  private clearHover() {
    if (this.hoverIndex !== null && this.poiStates.get(this.hoverIndex) === 'hover') {
      this.poiStates.delete(this.hoverIndex)
      if (this.poiDots instanceof THREE.Points) setDotSize(this.poiDots, this.hoverIndex, DOT_PX.poi)
      this.dirty = true
    }
    this.hoverIndex = null
    this.hoverAt = null
    if (this.hoverLabel) this.hoverLabel.hidden = true
  }

  /**
   * マウスで乗ったとき（D17）: 2D で、ボタンを押さずに動かしたマウスが、選んだ行の注目する点の 12 px 以内なら、
   * その点を 12 px にし、薄い札を出す（離れたら消える。押すと確定）。タッチ・ペン・動かしている間は何もしない。1 コマに 1 回まで
   */
  private setupHover() {
    const el = this.renderer.domElement
    let at: { x: number; y: number } | null = null
    let queued = false
    const run = () => {
      queued = false
      const p = at
      const busy = this.interacting || this.wheelPending !== 0 || this.drawing
      const r = p && this.flat && this.onPoiHover && !busy ? this.poiAt(p.x, p.y, 12) : null
      if (!r) {
        this.clearHover()
        // 分野ごとの見方の表のマス（文書 25）: 番号と値の札
        const cell = p && !busy ? this.cellAt(p.x, p.y) : null
        if (cell) this.showHover(cell.id, new THREE.Vector3(cell.point[0], cell.point[1], 0.001), cell.text)
        return
      }
      if (r.index === this.hoverIndex) return
      this.clearHover()
      // 押した点の上では、押した札がもう出ているので、大きさも札も変えない
      if (this.poiStates.get(r.index!) === 'pressed') return
      const text = this.onPoiHover!(r)
      this.hoverIndex = r.index!
      this.poiStates.set(r.index!, 'hover')
      if (this.poiDots instanceof THREE.Points) setDotSize(this.poiDots, r.index!, DOT_PX.active)
      this.dirty = true
      if (text === null) return
      this.showHover(r.id, new THREE.Vector3(...this.put(r.point), this.flat ? 0.001 : r.point[2]), text)
    }
    el.addEventListener('pointermove', (e) => {
      if (e.pointerType !== 'mouse' || e.buttons !== 0) {
        at = null
      } else at = { x: e.clientX, y: e.clientY }
      if (!queued) {
        queued = true
        requestAnimationFrame(run)
      }
    })
    el.addEventListener('pointerleave', () => {
      at = null
      this.clearHover()
    })
    el.addEventListener('pointerdown', () => {
      at = null
      this.clearHover()
    })
  }

  /** マウスで乗ったときの薄い札を、式 id の色の縁で出す */
  private showHover(id: number, at: THREE.Vector3, text: string) {
    this.hoverAt = at
    const l = (this.hoverLabel ??= this.makeLabel(true))
    l.textContent = text
    l.style.borderLeft = `4px solid ${this.pickColorOf(id)}`
    l.hidden = false
    this.placeLabel(l, at)
  }

  /** 式の線の色（札の左の縁。式の styles に無ければ濃い灰色） */
  private pickColorOf(id: number): string {
    return this.styles.get(id)?.color ?? '#222222'
  }

  private setupPick() {
    const el = this.renderer.domElement
    let down: { x: number; y: number; t: number; id: number; n: number } | null = null
    let pointers = 0
    el.addEventListener('pointerdown', (e) => {
      pointers++
      down = e.button === 0 && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey ? { x: e.clientX, y: e.clientY, t: e.timeStamp, id: e.pointerId, n: pointers } : null
    })
    const up = (e: PointerEvent) => {
      pointers = Math.max(0, pointers - 1)
      const d = down
      down = null
      // 動かさずに短く押して離したときだけ（2 本指の操作・ドラッグは除く）
      if (!d || d.id !== e.pointerId || d.n > 1 || e.timeStamp - d.t > 450 || Math.hypot(e.clientX - d.x, e.clientY - d.y) > 5) return
      if (this.flat && this.onZoomPoint) {
        const point = this.flatPoint(e.clientX, e.clientY)
        if (point && this.onZoomPoint(point)) return
      }
      const r = this.pickAtScreen(e.clientX, e.clientY)
      if (this.onComplexPress?.(r, e.clientX, e.clientY)) return
      // 2D で平面を押した（文書 18 の PP2。点の追従 ⇄ 固定）: 何にも当たらなかったときも平面の点を知らせる。押した点の札（onPick）より先
      const q = this.flat && this.onFlatPress ? this.flatPoint(e.clientX, e.clientY) : null
      // 当たったかは曲線・点・注目する点だけ（平面を覆う脱出時間の図・2D の面はどこを押しても当たるので、何も無い所と同じ。#279）
      const area = !!r && r.poi === undefined && this.plots.get(r.id)?.kind === 'surface'
      if (q) this.onFlatPress?.([q[0], q[1], 0], this.pixelSizeAt([q[0], q[1], 0]), this.viewSpan(), e.pointerType === 'touch', pressHit(r, area))
      // 値の図を押した: その視線も知らせる（霧・合計などの図や、殻・粒の間では、視線だけ）
      const sight = r && r.value === undefined ? null : this.sightAt(e.clientX, e.clientY, r?.id)
      const hit: PickResult | null = r ?? (sight && { id: sight.id, point: sight.eye })
      this.onPick?.(hit && { ...hit, screen: [e.clientX, e.clientY], ...(e.pointerType === 'touch' ? { touch: true } : {}), ...(sight ? { sight: { eye: sight.eye, dir: sight.dir } } : {}) })
    }
    el.addEventListener('pointerup', up)
    el.addEventListener('pointercancel', () => {
      pointers = Math.max(0, pointers - 1)
      down = null
    })
    // 視点を動かし始めた（ドラッグ・2 本指）: 1 回の操作で 1 回だけ知らせる（ホイールは setupWheel で知らせる）
    let moving = false
    let start: { x: number; y: number; id: number } | null = null
    el.addEventListener('pointerdown', (e) => {
      moving = false
      if (pointers <= 1) start = { x: e.clientX, y: e.clientY, id: e.pointerId }
    })
    el.addEventListener('pointermove', (e) => {
      if (moving || pointers === 0) return
      if (pointers > 1 || (start && start.id === e.pointerId && Math.hypot(e.clientX - start.x, e.clientY - start.y) > 5)) {
        moving = true
        this.onUserMove?.()
      }
    })
  }

  /** 空間の点の、画面の上の位置（CSS ピクセル。描く所の左上から）。カメラの後ろなら null */
  private toScreen(p: THREE.Vector3): { x: number; y: number } | null {
    const v = p.clone().project(this.camera)
    if (v.z > 1 || v.z < -1) return null
    return { x: ((v.x + 1) / 2) * this.viewW, y: ((1 - v.y) / 2) * this.viewH }
  }

  /** 画面の上の点 (clientX, clientY) にある、式の点（注目する点 → 曲線 → 曲面の順に探す）。点は本当の値（対数の軸でも） */
  pickAtScreen(clientX: number, clientY: number): PickResult | null {
    if (this.onRight(clientX, clientY)) {
      const hit = this.inRight(() => this.pickAtScreen(clientX, clientY))
      return hit && this.compare!.spec.twins ? { ...hit, id: hit.id % CUT_ID, right: true } : hit
    }
    const r = this.pickRoot(clientX, clientY)
    // 注目する点は、はじめから本当の値
    if (!r || r.poi !== undefined || !anyLog(this.logs)) return r
    return { ...r, point: [...fromLog(r.point, this.logs), r.point[2]] }
  }

  /** [`pickAtScreen`] の中身。注目する点のほかは図形の座標 */
  private pickRoot(clientX: number, clientY: number): PickResult | null {
    const { x: sx, y: sy } = this.paneXY(clientX, clientY)
    // 持ち上げている間（λ < 1。IV3）・幕を広げている間（μ > 0。IV5）の行は探さない: 見えている位置と元の高さ・注目する点の位置がずれる
    const shown = (id: number) => mainPlotVisible(this.plots.get(id), this.styles.get(id)) && !this.lifted(id) && !this.unrolled(id) && this.inPane(id)
    const inside = (pt: THREE.Vector3) => this.clipPlanes.every((pl) => pl.distanceToPoint(pt) >= -1e-6)
    // 注目する点（印を出している式の点は灰色の球が見えているので 12 画素以内、ほかの式の点は 6 画素以内）
    let best: { r: PickResult; d: number } | null = null
    for (const [id, poi] of this.poiData) {
      if (!shown(id)) continue
      const near = id === this.pickFor ? 12 : 6
      for (let k = 0; k + POI_STRIDE <= poi.length; k += POI_STRIDE) {
        const q = this.toScreen(this.toWorld(new THREE.Vector3(...this.put([poi[k], poi[k + 1]]), this.flat ? 0 : poi[k + 2])))
        if (!q) continue
        const d = Math.hypot(q.x - sx, q.y - sy)
        if (d <= near && (!best || d < best.d)) best = { r: this.poiResult(id, poi, k), d }
      }
    }
    if (best) return best.r
    // 分野ごとの見方の絵（文書 25）の札: 点・線は曲線の前、塗りは曲線の後、マスは最後
    const inScene = (kinds: ('points' | 'lines' | 'fills')[]): PickResult | null => {
      const h = this.scenes.hit(sx, sy, this.camera, [this.viewW, this.viewH], kinds)
      return h && { id: h.id, point: h.point, scene: { text: h.text, set: h.set } }
    }
    const thin = inScene(['points', 'lines'])
    if (thin) return thin
    // 曲線（10 画素以内の、一番近い線分の上の点）。選んだ行は 2 画素ひいきする（重なった 2 本の線の上で、選んだ行のまま「重なっている」と出す。PI4）
    for (const id of this.curvePts.keys()) {
      if (!shown(id)) continue
      const hit = this.curveHit(id, sx, sy, inside)
      if (!hit || hit.d > 10) continue
      const d = id === this.pickFor ? Math.max(0, hit.d - 2) : hit.d
      if (!best || d < best.d) best = { r: { id, point: hit.point }, d }
    }
    if (best) return best.r
    const fill = inScene(['fills'])
    if (fill) return fill
    // 曲面（視線と三角形の交点のうち、表示範囲の中で一番手前）
    const ray = this.rayAt(clientX, clientY)
    const meshes: THREE.Object3D[] = []
    const owner = new Map<THREE.Object3D, number>()
    for (const [id, p] of this.plots) {
      if (p.kind === 'surface' && shown(id) && p.group.children[0]) {
        meshes.push(p.group.children[0])
        owner.set(p.group.children[0], id >= CUT_ID ? id - CUT_ID : id)
      }
    }
    // 3D のフラクタル（文書 3 の I3）: CPU の光線 1 本。メッシュの曲面より手前なら、そちら
    const de = this.deHit(ray.ray)
    const solid = this.flat ? null : this.volumeHit(ray.ray, shown)
    for (const hit of ray.intersectObjects(meshes, false)) {
      if (!inside(hit.point)) continue
      const id = owner.get(hit.object)
      if (id === undefined || this.des.get(id)?.ready) continue
      if (de && de.t < hit.distance) break
      if (solid && solid.t < hit.distance) break
      // 図形の座標で返す（2D の長さで開く倍率・上下の反転を戻す）
      const q = this.fromWorld(hit.point.clone())
      return { id, point: [q.x, q.y, q.z] }
    }
    if (solid && !(de && de.t < solid.t)) return { id: solid.id, point: solid.point.toArray(), value: solid.value }
    if (de) {
      const o = de.out
      return { id: de.id, point: [o[2], o[3], o[4]], de: { kind: de.info.kind, steps: o[1], n: o[8], max: de.info.b } }
    }
    // 脱出時間の図（文書 3 の F2。平面全体に塗るので、ほかの図形の後）: 押した所の平面の点
    if (this.flat) {
      const p = ray.ray.intersectPlane(new THREE.Plane(new THREE.Vector3(0, 0, 1), 0), new THREE.Vector3())
      if (p) {
        const q = this.fromWorld(p.clone())
        for (const [id, f] of this.fractals) {
          if (!f.ready || !f.mesh.visible) continue
          const [x0, x1, y0, y1] = f.key.split(',').map(Number)
          if (q.x >= x0 && q.x <= x1 && q.y >= y0 && q.y <= y1) return { id, point: [q.x, q.y, 0], fractal: true }
        }
      }
      const cell = this.cellAt(clientX, clientY)
      if (cell) return { id: cell.id, point: cell.point, scene: { text: cell.text, set: cell.set } }
    }
    return null
  }

  /** 値の格子の図（切り欠き・粒）で、視線が初めに当たる所 */
  private volumeHit(ray: THREE.Ray, shown: (id: number) => boolean): { id: number; point: THREE.Vector3; value: number; t: number } | null {
    let best: { id: number; point: THREE.Vector3; value: number; t: number } | null = null
    for (const [id, p] of this.plots) {
      if (p.kind !== 'surface' || !p.volume || p.volume.look === 'fog' || p.volume.look === 'sight' || !shown(id)) continue
      const v = p.volume
      const r = v.u.uRange.value
      const near = v.mesh.place ? gridRay(ray, v.u.uPlace.value, v.u.uRayMin.value, v.u.uRayMax.value) : ray
      const hit = v.look === 'cut' || v.look === 'slices' ? solidHit(near, v.u, v.mesh) : v.look === 'shells' ? levelHit(near, v.u, v.mesh) : v.grains ? grainHit(near, v.grains.userData.grains as Grains, [r.x, r.y]) : null
      if (hit && v.mesh.place) {
        hit.point.applyMatrix4(v.u.uPlace.value)
        hit.t = hit.point.distanceTo(ray.origin)
      }
      if (hit && (!best || hit.t < best.t)) best = { id, ...hit }
    }
    return best
  }

  /** 2D の画面の点にある、分野ごとの見方の表のマス（文書 25） */
  private cellAt(clientX: number, clientY: number): SceneHit | null {
    const q = this.flat ? this.rootPoint(clientX, clientY) : null
    return q && this.scenes.hover(q)
  }

  /** 式 `id` の曲線の、画面の点 (sx, sy)（描く所の左上から）に一番近い線分の上の点と距離（CSS ピクセル）。曲線でなければ null */
  private curveHit(id: number, sx: number, sy: number, inside: (p: THREE.Vector3) => boolean): { d: number; point: [number, number, number] } | null {
    const pts = this.curvePts.get(id)
    const obj = this.plots.get(id)
    if (!pts || !obj || obj.kind !== 'curve') return null
    obj.line.updateMatrixWorld()
    const m = obj.line.matrixWorld
    let best: { d: number; point: [number, number, number] } | null = null
    let prev: { p: THREE.Vector3; q: { x: number; y: number } | null } | null = null
    for (let k = 0; k + 2 < pts.length; k += 3) {
      if (!(Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2]))) {
        prev = null
        continue
      }
      const p = new THREE.Vector3(pts[k], pts[k + 1], pts[k + 2]).applyMatrix4(m)
      const q = this.toScreen(p)
      if (prev && prev.q && q && inside(p)) {
        const [ax, ay, bx, by] = [prev.q.x, prev.q.y, q.x, q.y]
        const L = (bx - ax) ** 2 + (by - ay) ** 2
        const t = L > 0 ? Math.min(1, Math.max(0, ((sx - ax) * (bx - ax) + (sy - ay) * (by - ay)) / L)) : 0
        const d = Math.hypot(ax + t * (bx - ax) - sx, ay + t * (by - ay) - sy)
        if (!best || d < best.d) {
          const w = this.fromWorld(prev.p.clone().lerp(p, t))
          best = { d, point: [w.x, w.y, w.z] }
        }
      }
      prev = { p, q }
    }
    return best
  }

  /**
   * 式 `id` の曲線から、画面の (clientX, clientY) までの距離（CSS ピクセル。見えていない・曲線でなければ Infinity）。
   * 選んだ行の曲線を押したとき、重なっている相手の行の曲線が近いかを見る（文書 15 の PI4・D14）
   */
  curveDistancePx(id: number, clientX: number, clientY: number): number {
    if (!mainPlotVisible(this.plots.get(id), this.styles.get(id))) return Infinity
    const { x, y } = this.paneXY(clientX, clientY)
    const inside = (pt: THREE.Vector3) => this.clipPlanes.every((pl) => pl.distanceToPoint(pt) >= -1e-6)
    return this.curveHit(id, x, y, inside)?.d ?? Infinity
  }

  /** 表示範囲の大きさから決める、印の球の半径 */
  private markRadius(k: number) {
    const d = this.domain
    const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin, this.flat ? 0 : d.zmax - d.zmin) : 10
    return span * k
  }

  /**
   * 押した点の印と札を出す（point が null なら消す）。`id` の式の注目する点も、灰色の小さな球（2D は平らな円）で出す。
   * `poiIndex` は押した注目する点の番号（2D で 12 px にする。PI2）。札の中身は HTML ではなく文字（textContent）で入れる
   */
  showPick(point: [number, number, number] | null, text = '', color = '#222222', id: number | null = null, poiIndex: number | null = null) {
    this.dirty = true
    this.clearHover()
    this.setRightPicks([])
    if (!point) {
      this.dropPickMarker()
      this.pickAt = null
      this.pickFor = null
      this.poiStates.clear()
      this.placePoiDots()
      if (this.pickLabel) this.pickLabel.hidden = true
      return
    }
    const p = new THREE.Vector3(...this.put(point), this.flat ? 0.001 : point[2])
    // 曲面の上の点は、面と同じ色だと見えないので、濃い色にする
    const onSurface = id !== null && this.plots.get(id)?.kind === 'surface'
    this.pickColor = onSurface ? '#1b1b1f' : color
    this.poiStates.clear()
    if (poiIndex !== null) this.poiStates.set(poiIndex, 'pressed')
    const poi = id === null ? undefined : this.poiData.get(id)
    this.pickOpen = poiIndex !== null && !!poi && poi[POI_STRIDE * poiIndex + 4] === 0
    this.pickAt = p
    this.pickFor = id
    this.placePickMarker()
    this.placePoiDots()
    const l = (this.pickLabel ??= this.makeLabel(false))
    l.textContent = text
    if (this.pickExtra) l.append(this.pickExtra)
    l.style.borderLeft = `4px solid ${color}`
    // 文が無ければ印だけ（値は別の札に出ている）
    l.hidden = text === ''
    this.placePickLabel()
  }

  /** 押した点の札の、文の下に入れる物（重なっている元の点。OriginList.svelte）。null なら外す */
  private pickExtra: HTMLElement | null = null
  setPickExtra(el: HTMLElement | null) {
    this.pickExtra = el
    if (el) this.pickLabel?.append(el)
    this.dirty = true
  }

  /** 札の入れ物（faint なら、マウスで乗ったときの薄い札。D17） */
  private makeLabel(faint: boolean): HTMLDivElement {
    const l = document.createElement('div')
    l.className = faint ? 'pick-label pick-label-hover' : 'pick-label'
    Object.assign(l.style, {
      position: 'absolute',
      left: '0',
      top: '0',
      pointerEvents: 'none',
      padding: '4px 9px',
      borderRadius: '6px',
      font: '13px/1.4 var(--mono, monospace)',
      // 改行は残し、図の幅に収まらない長い行だけ折り返す（#272。幅の上限は placeLabel が図の幅に合わせる）
      whiteSpace: 'pre-wrap',
      overflowWrap: 'anywhere',
      background: 'var(--panel, #fff)',
      color: 'var(--text, #222)',
      border: '1px solid var(--border-strong, #ccc)',
      boxShadow: '0 2px 8px rgb(0 0 0 / 0.18)',
      zIndex: faint ? '4' : '5',
      opacity: faint ? '0.72' : '1',
    })
    // 札は container の中の絶対位置。container が位置を持たない（static）ときだけ relative にする。
    // 前は style.position が空なら必ず relative を書いていたので、スマホの並びの `.viewer { position: fixed; inset: … }` が
    // 書いた relative に負けて、container の高さが中身（キャンバスの px の高さ）で決まり、キャンバスと互いに固め合って
    // 大きさが変わらなくなった（文書 24 の ML0。マンデルブロ → 式 → グラフをタップして札が出る → キーボードが閉じても大きさが変わらない）
    if (getComputedStyle(this.container).position === 'static') this.container.style.position = 'relative'
    this.container.appendChild(l)
    return l
  }

  /** 押した点の印を捨てる */
  private dropPickMarker() {
    const m = this.pickMarker
    if (!m) return
    this.root.remove(m)
    if (m instanceof THREE.Points) m.geometry.dispose() // 球の形は共有なので捨てない
    ;(m.material as THREE.Material).dispose()
    this.pickMarker = null
    this.dirty = true
  }

  /** 押した点の印を pickAt に置く（3D は球、2D は行の色の平らな ● 12 px。2D・3D が変わっていたら作り直す） */
  private placePickMarker() {
    const p = this.pickAt
    if (!p) return this.dropPickMarker()
    if (this.pickMarker && (this.pickMarker instanceof THREE.Points) !== this.flat) this.dropPickMarker()
    // ● と ○ が変わったら作り直す（○ の注目する点を押したときは ○ の印。PI5）
    if (this.pickMarker instanceof THREE.Points && this.pickMarker.geometry.getAttribute('aFilled').getX(0) > 0.5 === this.pickOpen) this.dropPickMarker()
    if (this.flat) {
      if (!this.pickMarker) {
        // 注目する点（1e6 − 1）より後に描く
        this.pickMarker = makeFlatDots([{ p: [0, 0, 0], px: DOT_PX.pick, filled: !this.pickOpen, color: 0, ring: 0 }], this.theme.background, 1e6)
        this.root.add(this.pickMarker)
      }
      setAllDotColors(this.pickMarker as THREE.Points, this.pickColor)
    } else {
      if (!this.pickMarker) {
        // 面に半分埋まらないよう、いつも手前に描く
        // （半透明の扱いにして、ほかの全部を描いた後に描く。不透明のままだと、後から描く面に上書きされる）
        this.pickMarker = new THREE.Mesh(dotSphere(), new THREE.MeshStandardMaterial({ roughness: 0.4, metalness: 0.05, depthTest: false, depthWrite: false, transparent: true }))
        this.pickMarker.renderOrder = 1e6
        this.root.add(this.pickMarker)
      }
      ;(this.pickMarker.material as THREE.MeshStandardMaterial).color.set(this.pickColor)
      const r = this.markRadius(0.012)
      this.pickMarker.scale.set(r, r, r)
    }
    this.pickMarker.position.copy(p)
    this.dirty = true
  }

  /**
   * 注目する点の、乗った・押した様子を変える（2D では大きさ 12 px に。null で戻す）。点の番号は注目する点の並び（1 点 4 個）の番号。
   * PI2 が、マウスで乗ったとき・押したときにつなぐ
   */
  setPoiState(index: number, state: 'hover' | 'pressed' | null) {
    if (state) this.poiStates.set(index, state)
    else this.poiStates.delete(index)
    if (this.poiDots instanceof THREE.Points) {
      setDotSize(this.poiDots, index, state ? DOT_PX.active : DOT_PX.poi)
      this.dirty = true
    }
  }

  /** 印を出している式の注目する点を置く（3D は灰色の小さな球、2D は灰色の平らな ● 9 px） */
  private placePoiDots() {
    if (this.poiDots) {
      this.root.remove(this.poiDots)
      if (this.poiDots instanceof THREE.InstancedMesh) this.poiDots.dispose()
      else this.poiDots.geometry.dispose()
      ;(this.poiDots.material as THREE.Material).dispose()
      this.poiDots = null
      this.dirty = true
    }
    const poi = this.pickFor === null ? undefined : this.poiData.get(this.pickFor)
    if (!poi) return
    const S = POI_STRIDE
    const n = Math.floor(poi.length / S)
    // 注目する点は元の座標（f64）。表示範囲の基準点からの差で持つ（文書 3 の K0。ふつうは 0 で、引かない）
    const a = this.viewAnchor()
    const far = !isZeroOrigin(a)
    if (this.flat) {
      const dots = makeFlatDots(
        Array.from({ length: n }, (_, i) => ({
          p: (far ? [poi[S * i] - a[0], poi[S * i + 1] - a[1], 0] : [...this.put([poi[S * i], poi[S * i + 1]]), 0]) as [number, number, number],
          px: this.poiStates.has(i) ? DOT_PX.active : DOT_PX.poi,
          filled: poi[S * i + 4] !== 0,
          color: POI_COLOR,
          ring: POI_COLOR,
        })),
        this.theme.background,
        1e6 - 1,
      )
      if (far) dots.position.set(a[0], a[1], 0)
      this.root.add(dots)
      this.poiDots = dots
      this.dirty = true
      return
    }
    const dots = new THREE.InstancedMesh(dotSphere(), new THREE.MeshStandardMaterial({ color: 0x8a8f98, roughness: 0.5 }), n)
    dots.frustumCulled = false
    dots.raycast = () => {}
    const r = this.markRadius(0.008)
    const m = new THREE.Matrix4()
    for (let i = 0; i < n; i++) {
      if (far) m.makeScale(r, r, r).setPosition(poi[S * i] - a[0], poi[S * i + 1] - a[1], this.flat ? 0.0005 : poi[S * i + 2] - a[2])
      else m.makeScale(r, r, r).setPosition(poi[S * i], poi[S * i + 1], this.flat ? 0.0005 : poi[S * i + 2])
      dots.setMatrixAt(i, m)
    }
    dots.instanceMatrix.needsUpdate = true
    if (far) dots.position.set(a[0], a[1], a[2])
    this.root.add(dots)
    this.poiDots = dots
    this.dirty = true
  }

  /** 札を、押した点の右上に置く（視点が動いたら付いていく）。乗った札も同じ */
  private placePickLabel() {
    this.placeComplexMarks()
    this.placeContourLabels()
    // pickAt・hoverAt は図形の座標（印は root の中）。札は世界の座標で置く
    if (this.pickLabel && this.pickAt) this.placeLabel(this.pickLabel, this.toWorld(this.pickAt.clone()))
    if (this.hoverLabel && this.hoverAt) this.placeLabel(this.hoverLabel, this.toWorld(this.hoverAt.clone()))
  }

  /**
   * 札 l を、点 at の右上に置く（右上に置けなければ左・下にずらす。画面の外なら隠す）。
   * 左右どちらにも収まらない長い札は、図の中に収まるように端に寄せる（点の上か下に置くので点は隠さない）。図より広い行は折り返す（#272）
   */
  private placeLabel(l: HTMLDivElement, at: THREE.Vector3) {
    if (l.hidden) return
    const q = this.toScreen(at)
    // 見えている所の中だけ（スマホでシートの下に隠れた所には出さない。文書 24 の ML1）
    const shown = this.shownH()
    if (!q || q.x < 0 || q.y < 0 || q.x > this.viewW || q.y > shown) {
      l.style.visibility = 'hidden'
      return
    }
    l.style.visibility = 'visible'
    const pad = 4
    const maxW = `${Math.max(120, Math.floor(this.viewW - 2 * pad))}px`
    if (l.style.maxWidth !== maxW) l.style.maxWidth = maxW
    const w = l.offsetWidth
    const h = l.offsetHeight
    let { x, y } = labelSpot(q.x, q.y, w, h, this.viewW, shown, pad)
    // 押すものの入った札は、右上の操作（世界を回す欄まで 140 px）に隠れないように、入るなら点の下に置く
    const top = this.compare?.layout.view[0].y ?? 0 // 比べている間は左（上）の窓だけに出す
    if (this.pickExtra && l === this.pickLabel && y + top < 140 && q.y + 12 + h <= shown - pad) y = q.y + 12
    y += top
    l.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`
  }

  /** 点 pivot を通る、カメラの右向きの軸の周りに、カメラと注視点を angle（ラジアン）回す（見下ろす角度を変える）。
   *  真上・真下を越えないようにする */
  private tiltAround(pivot: THREE.Vector3, angle: number) {
    const up = this.camera.up.clone().normalize()
    const target = this.controls.target
    const dir = target.clone().sub(this.camera.position).normalize()
    const right = new THREE.Vector3().crossVectors(dir, up).normalize()
    const pitch = Math.asin(THREE.MathUtils.clamp(dir.dot(up), -1, 1))
    const limit = THREE.MathUtils.degToRad(88)
    const next = THREE.MathUtils.clamp(pitch + angle, -limit, limit)
    const a = next - pitch
    this.camera.position.sub(pivot).applyAxisAngle(right, a).add(pivot)
    target.sub(pivot).applyAxisAngle(right, a).add(pivot)
    this.camera.lookAt(target)
    this.dirty = true
  }

  /**
   * 画面上の点 (clientX, clientY) にある図形の点。曲面が無ければ xy 平面（z = 0。z の表示範囲が 0 を含まなければ一番下の面）との交点。
   * 交点が無い（上を向いている）か遠すぎる（地平線の近く）なら null。
   * 表示範囲の箱の側面・上面は使わない（押した所によって中心が箱の壁に飛び、操作しにくいため）。
   * 以前の「注視点を通る水平な面」は、Ctrl + ドラッグで見回した後はカメラと同じ高さになり、
   * 交点がカメラのすぐ近くになって、回転が「その場で首を振る」動きになっていた
   */
  private pickContent(clientX: number, clientY: number): THREE.Vector3 | null {
    const ray = this.rayAt(clientX, clientY)
    const meshes: THREE.Object3D[] = []
    for (const [id, p] of this.plots) {
      if (p.kind === 'surface' && p.group.visible && p.group.children[0] && this.inPane(id)) meshes.push(p.group.children[0])
    }
    const inside = (pt: THREE.Vector3) => this.clipPlanes.every((pl) => pl.distanceToPoint(pt) >= -1e-6)
    for (const hit of ray.intersectObjects(meshes, false)) {
      if (inside(hit.point)) return hit.point.clone()
    }
    // z の表示範囲が 0 を含まないなら、表示範囲の一番下の面にする（2D 表示では図形は z = 0 にある）
    const d = this.domain
    const z0 = this.flat || !d || (d.zmin <= 0 && 0 <= d.zmax) ? 0 : d.zmin
    const q = ray.ray.intersectPlane(new THREE.Plane(new THREE.Vector3(0, 0, 1), -z0), new THREE.Vector3())
    if (!q) return null
    // 地平線の近くでは交点がはるか遠くになり、そこを中心に回すと大きく振り回される
    const far = this.camera.position.distanceTo(this.controls.target) + 3 * this.sceneSize()
    return q.distanceTo(this.camera.position) <= far ? q : null
  }

  /**
   * 注視点（回転・拡大縮小の中心、平行移動の速さの基準）を、見ている向きは変えずに、
   * 画面上の点 (clientX, clientY)（省略なら画面の中央）にある図形の奥行きに置き直す。見た目は変わらない。
   * OrbitControls の平行移動は注視点までの距離に比例した速さなので、つかんだ点の奥行きにすると、その点がカーソルについてくる
   * （注視点が図形よりずっと奥や手前にあると、感度が高すぎ・低すぎになる）
   */
  private anchorTarget(clientX?: number, clientY?: number) {
    if (clientX === undefined || clientY === undefined) {
      const r = this.renderer.domElement.getBoundingClientRect()
      const v = this.compare?.layout.view[0]
      clientX = r.left + (v?.x ?? 0) + (v ? v.w : r.width) / 2
      clientY = r.top + (v?.y ?? 0) + (v ? v.h : r.height) / 2
    }
    const p = this.pickContent(clientX, clientY)
    if (!p) return
    const eye = this.camera.position
    const dir = this.controls.target.clone().sub(eye).normalize()
    const depth = p.clone().sub(eye).dot(dir)
    if (!(depth > this.sceneSize() * 1e-3)) return
    this.controls.target.copy(eye).addScaledVector(dir, depth)
    this.controls.update()
  }

  /** OrbitControls の慣性（指を離した後もしばらく回り続ける・動き続ける分）を止める */
  private stopInertia() {
    const c = this.controls as unknown as { _sphericalDelta?: THREE.Spherical; _panOffset?: THREE.Vector3; _scale?: number }
    c._sphericalDelta?.set(0, 0, 0)
    c._panOffset?.set(0, 0, 0)
    if (c._scale !== undefined) c._scale = 1
  }

  /** 縦にだけ動く取っ手の、つかんで動かす面: 点 p を通る、画面を向いた縦の面（真上から見ているときは null） */
  private standingPlane(p: THREE.Vector3): THREE.Plane | null {
    const dir = this.controls.target.clone().sub(this.camera.position).normalize()
    const normal = new THREE.Vector3(dir.x, dir.y, 0)
    return normal.length() < 0.1 ? null : new THREE.Plane().setFromNormalAndCoplanarPoint(normal.normalize(), p)
  }

  /** つかんで動かす面: 上から見下ろしているなら点 p を通る水平な面、横から見ているなら画面に平行な面 */
  private grabPlane(p: THREE.Vector3): THREE.Plane {
    const up = this.camera.up.clone().normalize()
    const dir = this.controls.target.clone().sub(this.camera.position).normalize()
    const normal = Math.abs(dir.dot(up)) > 0.25 ? up : dir
    return new THREE.Plane().setFromNormalAndCoplanarPoint(normal, p)
  }

  /** つかんだ点 p が、カーソルの位置 (clientX, clientY) の下に来るように視点を平行に動かす */
  private grab(p: THREE.Vector3, plane: THREE.Plane, clientX: number, clientY: number) {
    const q = this.rayAt(clientX, clientY).ray.intersectPlane(plane, new THREE.Vector3())
    if (!q) return
    const delta = p.clone().sub(q)
    // 地平線の近くでは、少しのカーソルの動きで遠くまで飛ぶので、1回で動かす量を抑える
    const max = this.camera.position.distanceTo(this.controls.target) * 0.3 // 遠くから見ているときは大きく動けるように
    if (delta.length() > max) delta.setLength(max)
    this.camera.position.add(delta)
    this.controls.target.add(delta)
    this.dirty = true
  }

  /** 画面上の点 (clientX, clientY) を通る視線 */
  private rayAt(clientX: number, clientY: number): THREE.Raycaster {
    if (this.onRight(clientX, clientY)) return this.inRight(() => this.rayAt(clientX, clientY))
    const rect = this.renderer.domElement.getBoundingClientRect()
    const at = this.paneXY(clientX, clientY)
    const v = this.compare?.layout.view[0]
    const ndc = new THREE.Vector2((at.x / (v?.w ?? rect.width)) * 2 - 1, -(at.y / (v?.h ?? rect.height)) * 2 + 1)
    this.camera.updateMatrixWorld()
    const ray = new THREE.Raycaster()
    ray.setFromCamera(ndc, this.camera)
    return ray
  }

  // ---- ホイールの拡大縮小（滑らかに動かす）----
  //
  // OrbitControls はホイールの1目盛りごとに一気に拡大縮小するので、ふつうのマウス（1目盛りが大きい）ではカクカクする。
  // 目盛りの分を「これから動かす量」としてため、毎フレーム少しずつ（指数的に近づけて）動かす

  /** これから動かす拡大縮小の量（距離の対数。正なら遠ざかる） */
  private wheelPending = 0
  private wheelLastTime = 0
  /** ホイールを回している間は、この時刻まで画素密度を下げたままにする
   *  （目盛りの合間に元の密度に戻ると、描き直しが重くなり、くっきり ⇔ ぼやけが切り替わってカクつく） */
  private wheelHoldUntil = 0

  // ?zoomTrace と window.__viewer.zoomLog。通常の描画では計測も GPU の同期もしない。
  readonly zoomLog: object[] | null = import.meta.env.DEV && typeof location !== 'undefined' && new URLSearchParams(location.search).has('zoomTrace') ? [] : null
  private zoomInput: number | null = null

  private recordZoom(begin: number, compose: number, end: number) {
    const canvas = this.renderer.domElement
    const layers = []
    for (const [id, f] of this.fractals) {
      if (f.shown === false) continue
      const info = this.lastFractal.get(id)
      const stats = f.deep?.info()
      layers.push({
        id, method: stats ? (stats.plain ? 'progressive' : 'perturbation') : f.tex ? 'raster' : 'direct',
        maxIter: info?.maxIter, samples: f.mat.uniforms.uSamples?.value, orbitMs: info?.deep?.orbitMs,
        waiting: f.deep?.waitingForGpu, stats,
      })
    }
    const log = this.zoomLog!
    log.push({ begin, inputToSubmitMs: this.zoomInput === null ? null : end - this.zoomInput,
      computeSubmitMs: compose - begin, composeSubmitMs: end - compose,
      width: canvas.width, height: canvas.height, view: this.flatView(), layers })
    if (log.length > 1200) log.shift()
    this.zoomInput = null
  }

  private setupWheel() {
    if (this.zoomLog) {
      const el = this.renderer.domElement
      el.addEventListener('wheel', e => { this.zoomInput = e.timeStamp }, { capture: true, passive: true })
      el.addEventListener('pointermove', e => { if (e.buttons) this.zoomInput = e.timeStamp }, true)
    }
    this.renderer.domElement.addEventListener(
      'wheel',
      (e) => {
        // 操作 A（標準）のホイールも B と同じ（目盛りの分をためて滑らかに動かす。図形を通り抜けて進める）
        e.preventDefault()
        e.stopImmediatePropagation() // OrbitControls には渡さない
        if (this.freehand) return // なぞって描く間は拡大しない（文書 4 の E2）
        this.onUserMove?.()
        // 行・ページ単位のホイールは画素に直す
        const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? this.container.clientHeight || 800 : 1
        let d = e.deltaY * unit
        if (e.ctrlKey) d *= 4 // トラックパッドのピンチ（値が小さい）
        // 1目盛り（約 100 px）で約 1.25 倍。一度に大きく動きすぎないよう、ためる量に上限をつける
        this.wheelPending = THREE.MathUtils.clamp(this.wheelPending + d * WHEEL_PER_PIXEL, -3, 3)
        if (this.wheelLastTime === 0) {
          // 回し始め: 拡大縮小の量は注視点までの距離に比例するので、画面の中央の図形の奥行きに注視点を置く
          // （見回した後などで注視点が何も無い遠くにあると、1目盛りで飛びすぎる）
          this.stopInertia()
          this.anchorTarget()
          this.wheelLastTime = performance.now()
        }
        this.wheelHoldUntil = performance.now() + 350
        this.dirty = true
      },
      { capture: true, passive: false },
    )
  }

  /** 毎フレーム: ためた拡大縮小を少しずつ進める（0.3 秒ほどで大部分を動かす） */
  private stepWheelZoom() {
    if (this.wheelPending === 0) {
      this.wheelLastTime = 0
      return
    }
    const now = performance.now()
    // 描くのが遅いコマでも、時間に見合った量だけ進める（上限が小さいと、重いグラフほど拡大縮小が遅くなる）
    const dt = Math.min(0.25, (now - this.wheelLastTime) / 1000)
    this.wheelLastTime = now
    // ならす時間 0.1 秒。長いと遅れて感じ、短すぎると目盛りごとに「急に動いて止まる」をくり返して波打って見える
    let step = this.wheelPending * (1 - Math.exp(-dt / WHEEL_SMOOTH_S))
    // 残りがごくわずかになったら、最後まで動かして終える（いつまでも微小に動き続けないように）
    if (Math.abs(this.wheelPending) < 2e-3) step = this.wheelPending
    this.wheelPending -= step
    this.zoomAround(this.controls.target.clone(), Math.exp(step))
  }

  /** 点 pivot に向かって、カメラと注視点を factor 倍の距離にする（1 より小さいと近づいて拡大） */
  private zoomAround(pivot: THREE.Vector3, factor: number, forward?: THREE.Vector3) {
    const target = this.controls.target
    const eye = this.camera.position
    const size = this.sceneSize()
    // 進む向き（省略なら中心の点の向き）。右ドラッグでは押したときのカーソルの向きに固定する
    // （中心の点の向きにすると、点を通り過ぎたとたんに向きが反転し、点の周りを行ったり来たりして止まる）
    const fwd = (forward ?? pivot.clone().sub(eye)).clone().normalize()
    if (fwd.lengthSq() === 0) fwd.copy(target).sub(eye).normalize()
    /** 中心の点の、進む向きに沿った奥行き（通り過ぎたら負） */
    const ahead = pivot.clone().sub(eye).dot(fwd)
    const floor = size * NEAR_FRACTION
    // 2D 表示: 平面を通り抜けると何も見えなくなる（カメラが平面の向こうへ出て、描く奥行きの範囲からも外れる）。
    // 通り抜けずに、注視点に向かって倍率どおりに近づく。近づける下限は、32 ビットの浮動小数点数で座標の違いが
    // 見分けられる所まで（画面の範囲で計算し直す 2D（`?view2d=1`）では画面の中の座標の大きさから。それ以外は 1 画素が表示範囲の大きさの FLAT_MIN_PIXEL 倍）
    if (this.flat) {
      let f: number
      if (this.view2dCompute && this.viewW > 0) {
        // 文書 10 の VW2: zoomLimits（原点の近くは深く拡大でき、遠い所では浅い。縮小は画面の幅 1e30 まで）
        // 深い拡大に入れる 2D・深い拡大の間は、限度を f64 の刻みまで広げる（文書 3 の K1）
        const deep = this.deep.capable || this.deep.k !== null
        f = clampZoom(this.flatViewRect(), factor, this.viewW, [pivot.x, pivot.y], deep ? (r, px) => deepZoomLimits(r, px, this.deep.k) : anyLog(this.logs) ? (r, px) => this.logZoomLimits(r, px) : undefined)
        // 深い拡大に入れる 2D の限度は、止まって置き直すまでの一時的なもの（止まれば先へ進める）なので「これ以上は拡大できません」は出さない
        // （深さの上限 10⁻³⁰⁰ の知らせは K4）
        if (factor < 1 && f > factor && !deep) this.showZoomLimit()
      } else {
        const dist = eye.distanceTo(target)
        const minDist = (size * FLAT_MIN_PIXEL) / (this.pixelAt(dist) / dist)
        const next = THREE.MathUtils.clamp(dist * factor, minDist, (size * 200) / this.perspective)
        f = next / dist
      }
      eye.sub(pivot).multiplyScalar(f).add(pivot)
      target.sub(pivot).multiplyScalar(f).add(pivot)
      this.dirty = true
      return
    }
    // 中心の点までの距離を factor 倍にするだけだと、近づくほど1回に進む量が小さくなり、
    // 図形の手前の見えない壁で止まったようになる（通り抜けられない）。
    // 近づききったら（図形の大きさの NEAR_FRACTION まで来たら・通り過ぎたら）、そこからは一定の速さで前後に進む
    if (ahead * factor < floor) {
      const move = -floor * Math.log(factor) // 拡大なら前へ、縮小なら後ろへ
      eye.addScaledVector(fwd, move)
      target.addScaledVector(fwd, move)
      // 注視点（回転の中心）がカメラのすぐ近く・後ろにならないよう、見ている向きの前に離しておく
      const view = target.clone().sub(eye)
      if (view.dot(fwd) < floor) target.copy(eye).addScaledVector(view.lengthSq() > 0 ? view.normalize() : fwd, floor)
      this.dirty = true
      return
    }
    // 遠ざかりすぎないようにする
    const dist = eye.distanceTo(target)
    const next = Math.min(dist * factor, (size * 200) / this.perspective)
    const f = next / dist
    eye.sub(pivot).multiplyScalar(f).add(pivot)
    target.sub(pivot).multiplyScalar(f).add(pivot)
    this.dirty = true
  }

  /** 点 pivot を通る縦の軸の周りに、カメラと注視点を angle（ラジアン）回す */
  private rotateAround(pivot: THREE.Vector3, angle: number) {
    const up = this.camera.up.clone().normalize()
    const target = this.controls.target
    this.camera.position.sub(pivot).applyAxisAngle(up, angle).add(pivot)
    target.sub(pivot).applyAxisAngle(up, angle).add(pivot)
    this.camera.lookAt(target)
    this.dirty = true
  }

  /** 見る向きを、画面上で (dx, dy) px ドラッグした分だけ変える（カメラの位置は動かさない） */
  private look(dx: number, dy: number) {
    const h = this.container.clientHeight || 1
    // 画面の高さ分のドラッグで、視野角と同じくらい向きが変わる
    const k = (THREE.MathUtils.degToRad(this.camera.fov) * 1.0) / h
    const eye = this.camera.position
    const dir = this.controls.target.clone().sub(eye)
    const up = this.camera.up.clone().normalize()
    // 左右: 上向きの軸の周りに回す（マウスを右に動かすと左を向き、左に動かすと右を向く）
    dir.applyAxisAngle(up, dx * k)
    // 上下: カメラの右向きの軸の周りに回す。真上・真下を越えないようにする
    const right = new THREE.Vector3().crossVectors(dir, up).normalize()
    const pitch = Math.asin(THREE.MathUtils.clamp(dir.clone().normalize().dot(up), -1, 1))
    const limit = THREE.MathUtils.degToRad(85)
    // マウスを上に動かすと下を向き、下に動かすと上を向く
    const next = THREE.MathUtils.clamp(pitch + dy * k, -limit, limit)
    dir.applyAxisAngle(right, next - pitch)
    this.controls.target.copy(eye).add(dir)
    this.camera.lookAt(this.controls.target)
    this.dirty = true
  }

  dispose() {
    this.stopped = true
    document.removeEventListener('visibilitychange', this.onVisible)
    this.clearRotationTrails()
    this.resizeObserver.disconnect()
    this.controls.dispose()
    this.transparency.dispose()
    this.inset?.dispose()
    this.juliaWin?.dispose()
    // 小窓（文書 18）は出し入れのたびに作り直すので、GPU のメモリをすぐ返す（three.js の dispose は文脈を手放さない。
    // stopped を先に立てたので、webglcontextlost の受け手は何もしない）
    if (this.pane) this.renderer.forceContextLoss()
    this.renderer.dispose()
    this.container.replaceChildren()
    if (import.meta.env.DEV && this.pane) {
      const w = window as unknown as { __pane: Viewer | null }
      if (w.__pane === this) w.__pane = null
    }
  }

  /** 描いている行の id（確かめる用。文書 18 の PP1: 小窓の行が小窓にだけあるか） */
  plotIds(): number[] {
    const ids = new Set<number>([...this.plots.keys(), ...this.gpu2d.keys(), ...this.rasters.keys(), ...this.fractals.keys(), ...this.iterates.keys()])
    return [...ids].sort((a, b) => a - b)
  }

  /**
   * 本体の GPU の自動の判定（autoDecide）の結果のうち、画素ごとに決まったもの（理由が null）だけを写す（文書 18 の PP1。小窓を作ったとき）。
   * 小窓は画素が少ないので、本体で画素ごとに決まった GLSL は小窓でも画素ごとでよい。メッシュに決まったものは写さない（小窓では画素ごとになりうる）
   */
  adoptGpuAccepted(from: Viewer) {
    for (const [glsl, reason] of from.gpuAccepted) if (reason === null && !this.gpuAccepted.has(glsl)) this.gpuAccepted.set(glsl, null)
  }

  /** 次のフレームで描き直す */
  invalidate() {
    this.dirty = true
  }

  /**
   * スライダーを動かしている間など、グラフが次々に変わる間は true にする。
   * その間は操作の最中とみなす（段階を引き継ぐ）が、視点が止まっていれば元の画素密度・そのままの版で描く
   * （applyQuality を参照。1コマの時間は、カメラが動いているコマだけで数える）
   */
  setBusy(on: boolean) {
    if (this.busy === on) return
    this.busy = on
    this.updateOperation()
    // 大きな式の光線の層は、形が変わっている間だけメッシュの面に替える（止まったら光線に戻す）
    for (const [id, g] of this.gpu3d) {
      const st = this.styles.get(id)
      if (g.heavy && st) this.styleGpu3d(id, st)
    }
  }

  /**
   * 視点（カメラ）が動いているかどうかが変わったとき。動いている間、段階に応じて三角形の多い曲面は粗い版を描く。
   * スライダーや回転の再生でグラフの形が変わっているだけのときは、粗い版にしない
   * （遅いのは計算で、描くのを軽くしても速くならないため）
   */
  private setCamMoving(on: boolean) {
    if (this.camMoving === on) return
    this.camMoving = on
    this.updateOperation()
  }
  private camMoving = false

  /** 操作（視点の移動・スライダー・再生）の始まりと終わりを quality に伝え、描き方を合わせる */
  private updateOperation() {
    if (this.camMoving || this.busy) this.quality.begin()
    else this.quality.end()
    this.applyQuality()
  }

  /**
   * 今の段階の描き方にする。視点が動いていなければ、元の画素密度・そのままの版
   * （止まったら1回描き直す）。
   * スライダー・回転の再生でグラフの形が変わっているだけ（視点は止まっている）ときも、画素密度は下げない。
   * 軸・枠・方眼は動かないのにぼやけて見えるうえ、遅いのは計算なので、描くのを軽くしても速くならない
   * （粗い版にしないのと同じ理由）
   */
  private applyQuality() {
    const ratio = this.camMoving ? this.motionStage().ratio : this.basePixelRatio
    if (this.renderer.getPixelRatio() !== ratio) this.renderer.setPixelRatio(ratio)
    this.applyLineScale(ratio / this.basePixelRatio)
    for (const p of this.plots.values()) this.applyLod(p)
    for (const [id, g] of this.gpu3d) {
      this.applyRayBudget(g.ray)
      const st = this.styles.get(id)
      if (g.ready && st && g.asMesh !== this.showsMesh(id, g)) this.styleGpu3d(id, st)
    }
    for (const g of this.des.values()) this.applyDeBudget(g.u)
    for (const f of this.fractals.values()) (f.mat.uniforms as FractalUniforms).uSamples.value = this.fractalSamples()
    this.dirty = true
  }

  /**
   * 脱出時間の図の、画素の中の点の数: 2 × 2 の 4 点の平均。視点・スライダーを動かしている間に、今の段階が軽くする段階なら中心の 1 点（F2）。
   * 既定（keep）では測ったコマが遅いときだけ軽くする（光線の層と同じ。Q10 の後に利用者が決めた。前は設定に関係なく動かしている間ずっと 1 点）
   */
  private fractalSamples(): number {
    return fractalSampleCount(this.camMoving || this.busy, this.motionStage())
  }

  /**
   * 光線の回数の上限: 視点を動かしている間と、スライダー・再生で形が変わっている間（busy）に、今の段階が光線を軽くする段階なら軽くする
   * （止まったら元に戻して描き直す）。光線で描く曲面は、描くこと自体が式の計算なので、形が変わるだけのときも軽くしないと、
   * 大きな式（コーヒーカップ → トーラス）で 1 コマが重くなり、スライダーが付いてこない（画素密度・粗い版は、軸や枠がぼやけるので busy では下げないまま）。
   * 既定（keep）では、測ったコマが遅いときだけ光線を軽くする段階になる（軽くすると輪郭のなめらかさ（4 本の光線）も止まるので、間に合う間は下げない）
   */
  private applyRayBudget(ray: RaycastUniforms) {
    const b = (this.camMoving || this.busy) && this.motionStage().ray ? RAY_MOVING : RAY_STILL
    ray.uMaxIter.value = b.maxIter
    ray.uWork.value = b.work
  }

  /** 格子線の太さの倍率（全部の曲面の材質で共有する。今の画素密度 ÷ ふつうのときの画素密度） */
  private pixelScale = { value: 1 }
  /** 表示範囲の箱（曲面の材質で共有する。箱の壁の格子線を、面の濃さと一緒に薄くするのに使う。2D では z の壁は無い） */
  private boxUniforms = { lo: { value: new THREE.Vector3(-1e30, -1e30, -1e30) }, hi: { value: new THREE.Vector3(1e30, 1e30, 1e30) } }

  /** 曲面の材質の箱を、今の表示範囲にする */
  private updateBoxUniforms() {
    const d = this.domain
    if (!d) return
    const far = 1e30
    this.boxUniforms.lo.value.set(d.xmin, d.ymin, this.flat ? -far : d.zmin)
    this.boxUniforms.hi.value.set(d.xmax, d.ymax, this.flat ? far : d.zmax)
  }

  /**
   * 画素密度を下げている間も、線が太って見えないようにする。
   * 曲面の格子線はシェーダーで細くする。枠・方眼・軸の線（WebGL の線は 1 画素より細くできない）は、
   * 1 画素のまま半透明にして、画面の上での濃さ（太さ × 濃さ）をそろえる
   * （背景の色に近づけるのでは、曲面の手前にある線が白く太って見える）
   */
  private applyLineScale(scale: number) {
    this.pixelScale.value = scale
    const opacity = Math.min(1, scale)
    this.frame.traverse((o) => {
      if (!(o instanceof THREE.LineSegments)) return
      const m = o.material as THREE.LineBasicMaterial
      const transparent = opacity < 1
      if (m.transparent !== transparent) {
        m.transparent = transparent
        m.needsUpdate = true
      }
      m.opacity = opacity
    })
  }

  /** 場面の三角形の合計と、粗い版があるかを quality に伝え、粗い版の段階で粗くする面を決める（重い面から順に） */
  private updateQualityScene() {
    let triangles = 0
    let hasLod = false
    const shown: Extract<PlotObject, { kind: 'surface' }>[] = []
    for (const p of this.plots.values()) {
      if (p.kind !== 'surface' || !p.group.visible) continue
      shown.push(p)
      triangles += (p.geo.index?.count ?? p.geo.getAttribute('position')?.count ?? 0) / 3
      if (p.geo.userData.lod) hasLod = true
    }
    const size = (p: (typeof shown)[number]) => (p.geo.index?.count ?? p.geo.getAttribute('position')?.count ?? 0) / 3
    const pick = pickLod(shown.map(size), shown.map((p) => !!p.geo.userData.lod))
    this.lodPlots = new Set(shown.filter((_, k) => pick[k]))
    // 光線の層（3D）と脱出時間の図（2D）は、遅いときだけ軽くする段階を持つ（脱出時間の図は画素の中の点 4 → 1。2026-12-11 に利用者が決めた）
    const light = this.flat ? this.fractals.size > 0 : this.gpu3d.size > 0 || this.des.size > 0
    // 自動で光線に決まった面のうち、同じ式のメッシュの面もあるもの（動かしていて遅ければ、その間だけメッシュで見せる）
    const both = !this.flat && [...this.gpu3d].some(([id, g]) => g.ready && !g.forced && !this.meshEmpty(id))
    this.quality.setScene(this.basePixelRatio, triangles, hasLod && this.lodPlots.size > 0, light, both)
    let ms = 0
    if (!this.flat) for (const g of this.gpu3d.values()) if (g.ready && g.mesh.visible) ms += this.gpuFrameMs.get(g.glsl) ?? 0
    this.quality.setRayCost(ms)
  }

  /** 動かしている間の画質の設定（keep・light・full。motionQuality.ts の MotionMode） */
  setMotionMode(mode: MotionMode) {
    this.quality.setMode(mode)
    this.sceneChanged = true
  }

  /** 粗い版の段階で粗い版にする面（重い面だけ。ほかの面は動かしている間もそのままの版） */
  private lodPlots = new Set<PlotObject>()

  /** 曲面の形を、動かしている間は（段階が粗い版で、重い面なら）粗い版、それ以外はそのままの版にする */
  private applyLod(p: PlotObject) {
    if (p.kind !== 'surface') return
    const lod = p.geo.userData.lod as THREE.BufferGeometry | undefined
    // ベンチマークで描き方を決めているときは、粗い版のある面を全部粗くする（三角形と画素のどちらが重いかを見るため）
    const heavy = this.benchStage ? true : this.lodPlots.has(p)
    const geo = this.camMoving && this.motionStage().lod && lod && heavy ? lod : p.geo
    const main = p.group.children[0] as THREE.Mesh
    if (main.geometry !== geo) main.geometry = geo
  }

  private resize() {
    const w = this.container.clientWidth
    const h = this.container.clientHeight
    if (w === this.canvasW && h === this.canvasH) return
    this.canvasW = w
    this.canvasH = h
    // シートを動かしてもカメラの位置は変わらない。連続リサイズも操作中として扱う。
    if (this.flat && this.viewW && this.viewH && this.fractals.size) {
      this.resizePreviewUntil = performance.now() + VIEW_SETTLE_MS
    }
    this.viewW = w
    this.viewH = h
    if (w === 0 || h === 0) return
    this.dirty = true
    this.camera.aspect = w / h
    this.renderer.setSize(w, h)
    for (const p of this.plots.values()) {
      if (p.kind === 'curve') (p.line.material as LineMaterial).resolution.set(w, h)
      else for (const l of p.capEdge ? [...p.outlines, p.capEdge] : p.outlines) (l.material as LineMaterial).resolution.set(w, h)
    }
    if (this.flatShape) (this.flatShape.material as LineMaterial).resolution.set(w, h)
    for (const { line } of this.limitSources.values()) line.material.resolution.set(w, h)
    for (const { line } of this.extras.values()) (line.material as LineMaterial).resolution.set(w, h)
    for (const line of this.multiPaths.values()) (line.material as LineMaterial).resolution.set(w, h)
    for (const line of this.geodesics.values()) (line.material as LineMaterial).resolution.set(w, h)
    for (const m of this.locusMarks.values()) for (const l of [m.lines, m.excluded]) if (l) (l.material as LineMaterial).resolution.set(w, h)
    for (const l of this.lessons.values()) for (const o of [l.curve, l.tangent]) (o.material as LineMaterial).resolution.set(w, h)
    for (const g of this.neighborhoods.values()) for (const o of g.children) if (o instanceof LineSegments2) o.material.resolution.set(w, h)
    for (const layer of this.linearLayers.values()) layer.setResolution(w, h)
    this.scenes.resize(w, h)
    this.layoutPanes()
    this.updateProjection()
  }

  /** キャンバス全体の縦の半分の視野の tan（camera.fov。下が隠れていれば、見えている所の縦が前と同じ見え方になるよう広げる） */
  private verticalHalfAngleTan() {
    // スマホの 2D では式一覧を伸縮しても、横方向の表示範囲を保つ。
    if (this.flat && this.hasResizableSheet()) return this.perspective / this.camera.aspect
    // それ以外は、見えている所の縦に perspective（隠れていなければキャンバスの縦）
    const shown = this.shownH()
    return (shown > 0 ? (this.perspective * this.viewH) / shown : this.perspective) * (this.compare?.layout.widen ?? 1)
  }

  /**
   * 視野角と、下が隠れているときのカメラのずらし（文書 24 の ML1）。ずらしは「同じ大きさの仮の画面を hiddenH / 2 だけ下から見る」形なので、
   * 1 画素の大きさ（fov と viewH から出す所）・NDC と画素の換算（viewW・viewH）・押した点の光線はキャンバス全体のまま正しい。
   * 注視点（controls.target）は見えている所の真ん中に映る
   */
  private updateProjection() {
    this.camera.fov = THREE.MathUtils.radToDeg(2 * Math.atan(this.verticalHalfAngleTan()))
    const hidden = this.hiddenH()
    if (hidden > 0 && this.viewW > 0 && this.viewH > 0) this.camera.setViewOffset(this.viewW, this.viewH, 0, hidden / 2, this.viewW, this.viewH)
    else if (this.camera.view) this.camera.clearViewOffset()
    this.camera.updateProjectionMatrix()
  }

  private loop = () => {
    if (this.stopped) return
    requestAnimationFrame(this.loop)
    // setSize はキャンバスを消去する。観測時には消さず、描画と同じフレームで反映する。
    // 知らせが無くても SIZE_CHECK_FRAMES ごとに測り直す（取りこぼしても、キャンバスが前の大きさのまま残らない）
    if (this.resizePending || --this.sizeCheckIn <= 0) {
      this.resizePending = false
      this.sizeCheckIn = SIZE_CHECK_FRAMES
      this.resize()
    }
    // 前の回に描いたなら、そこから今回までの時間が、その1コマにかかった時間
    // （描くのが遅いと、次の回が呼ばれるのが遅れる。今回は描かないとしても数える）
    const now = performance.now()
    if (this.sceneChanged) {
      this.sceneChanged = false
      this.updateQualityScene()
      this.applyQuality()
    }
    // 視点が動いているコマだけ数える（スライダーだけのときは、計算待ちで描いていないだけのことが多い）。
    // 長すぎる間隔（タブが隠れていた など）は数えない
    const dt = now - this.lastTickAt
    // 形を差し替えたコマ（データの受け渡し・GPU への転送の時間）と、視点が跳んだコマは数えない。
    // 数えると、回転の再生中に視点を動かしたり、2D / 3D を切り替えたりしただけで「描くのが遅い」とみなして
    // 画素密度を一番下まで下げ、その段階を次の操作に持ち越してしまう
    // （差し替えの処理はこの回までの間に、転送はその次に描くコマにかかるので、両方を外す）
    const counted = this.renderedLastTick && !this.notMotionLastTick && !this.notMotion
    // 既定（keep）では、形が変わっている間（busy）のコマも数える（光線の面だけを、遅いときに軽くするため。画素密度は下げないので、
    // 計算待ちで描いていないだけのコマが混じっても害が無い）
    const timed = this.camMoving || (this.busy && this.quality.mode === 'keep')
    if (counted && timed && dt <= 2500 && this.quality.frame(dt)) this.applyQuality()
    this.lastTickAt = now
    this.stepWheelZoom()
    this.stepFades(now)
    // カメラが動いたか（慣性で動き続けている間も true）
    if (this.controls.update()) this.dirty = true
    this.watchView()
    // 目に見えるほど動いたか。慣性の終わりのごくわずかな動きは「止まった」とみなす
    const dist = this.camera.position.distanceTo(this.controls.target)
    // OrbitControls の update() は、動いた距離が決まった値（0.001）を超えたときだけ true を返す。
    // 深く拡大すると 1 画素がそれよりずっと小さく、小さい動きが描かれずにたまって、何画素もまとめて飛んでいた。
    // 1 画素の 1/100 以上動いたら描き直す（遠近感が弱いとカメラはとても遠く、距離に比べた割合では粗すぎる）
    if (this.camera.position.distanceTo(this.lastCamPos) > this.pixelAt(dist) * 0.01 || this.camera.quaternion.angleTo(this.lastCamQuat) > 1e-6) this.dirty = true
    const visible =
      this.camera.position.distanceTo(this.lastCamPos) > dist * 3e-4 ||
      this.camera.quaternion.angleTo(this.lastCamQuat) > 3e-4
    this.lastCamPos.copy(this.camera.position)
    this.lastCamQuat.copy(this.camera.quaternion)
    const idle = !this.interacting && this.wheelPending === 0 && performance.now() > this.wheelHoldUntil
    if (visible || !idle || this.busy) this.lastActiveAt = now
    if (visible) {
      this.stillFrames = 0
      this.setCamMoving(true)
    } else if (++this.stillFrames > 4 && idle) {
      // 視点が止まった（グラフの形は、まだ変わり続けているかもしれない）。
      // 何も動いていなければ、元の画素密度・そのままの版で描き直す
      this.setCamMoving(false)
    }
    // 深い拡大を GPU で描いている間（文書 3 の K3）は、毎コマ少しずつ進める
    if (!this.sheetDragging && this.resizePreviewUntil && now >= this.resizePreviewUntil) {
      this.resizePreviewUntil = 0
      this.dirty = true // 仮画像の計算が済んでいても最後の寸法で描き直す
    }
    if (this.deepBusy()) this.dirty = true
    // 何も変わっていなければ描かない（止まっているときに電池を使わない）
    if (!this.dirty) {
      this.renderedLastTick = false
      return
    }
    this.updateClipRange()
    this.updateLabelSizes()
    this.updateStencilSides()
    // 新しいシェーダーの組み立てを待つ間は描かない（画面には前のコマの絵が残る。dirty はそのまま、次の回にまた確かめる）
    if (this.holdForShaders()) {
      this.renderedLastTick = false
      return
    }
    this.dirty = false
    const renderedBefore = this.renderedLastTick
    this.renderedLastTick = true
    this.notMotionLastTick = this.notMotion
    this.notMotion = false
    const trace = this.zoomLog && this.flat && this.fractals.size
    const begin = trace ? performance.now() : 0
    this.stepDeep()
    const compose = trace ? performance.now() : 0
    if (this.frameLog) this.renderMeasured(renderedBefore ? dt : null)
    else this.renderScene(true)
    if (trace) this.recordZoom(begin, compose, performance.now())
    this.drawDeepRed()
    this.placePickLabel()
  }
  private renderedLastTick = false
  /** 新しいシェーダーを待って前のコマの絵を残し始めた時刻（待っていなければ 0） */
  private shaderHoldSince = 0
  /** 組み立て終わったと確かめた材質（そのときの版・色空間・トーンマッピング） */
  private shadersReady = new WeakMap<THREE.Material, { version: number; space: string; tone: THREE.ToneMapping }>()

  /**
   * 次のコマで、まだ組み立て終わっていないシェーダーを使う物があれば、その組み立てを始めて（待たない）true を返す。
   * 見た目の切り替え（半透明 ⇄ 不透明、途中の画像に描く ⇄ 画面に直接描く）で three.js が新しいシェーダーを要るとき、そのまま描くと
   * 組み立て終わるまで画面のスレッドが止まる（Windows の Chrome で 0.6〜0.9 秒。積分の図を消す・線積分の図を値の色にする）。
   * 待つのは材質が変わった物・描画先が変わったときだけで、ふだんのコマは材質の記録を見るだけ
   */
  private holdForShaders(): boolean {
    const r = this.renderer
    const markers = this.flat ? [] : Array.from(this.holeMarks.values()).filter((points) => points.visible)
    // 光線の層・霧の箱の途中の画像向けは、今までどおり組み立て終わるまで隠す（隠せば待たなくてよい）
    if (!this.flat && this.transparency.usesTargets(this.scene, markers)) this.ensureTargetShaders()
    // 本体を途中の画像に描くか（半透明の面を重ねるとき）。印だけのときは本体は画面へ直接描くので、画面向けのシェーダーで比べる
    const targets = !this.flat && this.transparency.layersInUse(this.scene)
    // 描画先が途中の画像なら、three.js は作業用の色空間・トーンマッピングなしのシェーダーを使う
    const space = targets ? THREE.ColorManagement.workingColorSpace : r.outputColorSpace
    type Props = { currentProgram?: { isReady(): boolean }; __version?: number; outputColorSpace?: string; toneMapping?: THREE.ToneMapping }
    const pending: THREE.Object3D[] = []
    this.scene.traverseVisible((o) => {
      const m = (o as THREE.Mesh).material
      if (!m || Array.isArray(m)) return
      if (!((o as THREE.Mesh).isMesh || (o as THREE.Line).isLine || (o as THREE.Points).isPoints || (o as THREE.Sprite).isSprite)) return
      const tone = !targets && m.toneMapped ? r.toneMapping : THREE.NoToneMapping
      // 組み立て終わったと確かめた材質（同じ版・同じ色空間・トーンマッピング）は見ない。
      // three.js の __version は描いたときにしか変わらないので、描かれない物（視錐台の外の目盛りの数字など）もこちらで覚えて済ませる
      const known = this.shadersReady.get(m)
      if (known && known.version === m.version && known.space === space && known.tone === tone) return
      // 前の回に組み立てを始めた材質は、記録が新しいシェーダーに替わっているので、組み立て終わったか（isReady）も見る
      const p = r.properties.get(m) as Props
      if (p.currentProgram?.isReady() && p.__version === m.version && p.outputColorSpace === space && p.toneMapping === tone) {
        this.shadersReady.set(m, { version: m.version, space, tone })
        return
      }
      pending.push(o)
    })
    if (pending.length === 0 && (!targets || this.transparency.compositeReady(this.compileTarget))) {
      this.shaderHoldSince = 0
      return false
    }
    // 描くときと同じ描画先・同じ描き方（半透明の面は 1 回描き）で選ばせる。組み立て済みなら覚えたシェーダーを選ぶだけ
    const prev = r.getRenderTarget()
    let ready = true
    for (const o of pending) {
      const m = (o as THREE.Mesh).material as THREE.Material
      r.setRenderTarget(targets ? (this.transparency.compileTargetFor(m) ?? this.compileTarget) : null)
      const single = targets && this.transparency.blends(m)
      const keep = m.forceSinglePass
      if (single) m.forceSinglePass = true
      r.compile(o, this.camera, this.scene)
      m.forceSinglePass = keep
      const program = (r.properties.get(m) as Props).currentProgram
      if (program && !program.isReady()) ready = false
      else if (program) this.shadersReady.set(m, { version: m.version, space, tone: !targets && m.toneMapped ? r.toneMapping : THREE.NoToneMapping })
    }
    r.setRenderTarget(prev)
    // 半透明の面を重ねる段の最後のシェーダー（初めて途中の画像に描くとき）
    if (targets && !this.transparency.compositeReady(this.compileTarget)) ready = false
    if (ready) {
      this.shaderHoldSince = 0
      return false
    }
    const now = performance.now()
    if (this.shaderHoldSince === 0) this.shaderHoldSince = now
    return now - this.shaderHoldSince < SHADER_HOLD_MS
  }
  /** 前に描いてから今までに、形の差し替え・視点の跳びがあったか（そのコマの時間は quality に数えない） */
  private notMotion = false
  /** 前の回に描いたコマが、形の差し替え・視点の跳びを含んでいたか */
  private notMotionLastTick = false
  private readonly transparency: SurfaceTransparency

  // ---- どこの断面かの小さな 3D の図と、設定の箱の輪郭（文書 10 の SL7・D7 の b と c）----
  /** 隅の図（初めて出すときに作る） */
  private inset: SliceInset | null = null
  /** 隅の図を出すか（App が決める: 2D で断面を見ている・畳んでいない）と大きさ（CSS px） */
  private insetShown = false
  private insetPx = 160
  /** 隅の図の箱の鍵（変わったときだけ作り直す） */
  private insetBoxKey = ''
  /** 隅の図の 1 コマの描画の時間（ms。直近 120 コマ。確かめる用） */
  private insetTimes: number[] = []
  /** 2D の設定の箱の輪郭（点線）を描くか（App が決める: 切り口・スカラー場のとき）と、その線 */
  private boxOutlineOn = false
  private boxOutline: THREE.LineSegments | null = null

  /**
   * 次に描いた後で捨てる材質。枠の線・目盛りの文字は表示範囲が変わるたびに作り直すが、古い材質をすぐ捨てると three.js がシェーダーも消し、
   * 新しい材質の最初のコマで画面のスレッドを止めて組み立て直す。ふだんは数 ms だが、GPU のプロセスが重いシェーダー（コーヒーカップの光線の
   * 2,977 行は D3D で 18 秒ほど）を裏で組み立てている間は、その後ろで待たされて 12 秒固まった。新しい材質で描いて同じシェーダーを使い回してから捨てる
   */
  private retired: THREE.Material[] = []

  /**
   * 本体を描く。withInset なら続けて隅の小さな図も描く（画面に出すコマだけ。小さな絵・ベンチマークの絵・自動の判定の測りでは描かない。SL7）。
   * 隅の図は本体の描画（3D なら SurfaceTransparency の重ね方）がすべて終わった後に、画面へ直接描く
   */
  private renderScene(withInset = false) {
    if (this.compare) this.renderPanes()
    else this.renderOne(withInset)
  }

  private renderOne(withInset = false) {
    this.scenes.beforeRender()
    if (this.flat) {
      this.updateBoxOutlineDash()
      this.updateSurfaceMarks()
      this.renderer.render(this.scene, this.camera)
    } else {
      this.updateSurfaceMarks()
      const markers = Array.from(this.holeMarks.values()).filter((points) => points.visible)
      this.targetsInUse = this.transparency.usesTargets(this.scene, markers)
      if (this.targetsInUse) this.ensureTargetShaders()
      this.transparency.render(this.scene, this.camera, this.camera.position.distanceTo(this.controls.target), this.sceneSize(), markers)
    }
    if (withInset) this.renderInset()
    if (withInset) this.renderJulia()
    for (const m of this.retired) m.dispose()
    this.retired.length = 0
  }

  // ---- 見方を比べる（窓の分け方。中身は comparePane.ts） ----

  /** キャンバスの大きさ（CSS の画素）。比べている間は、viewW・viewH は窓 1 つの大きさ */
  private canvasW = 0
  private canvasH = 0
  private compare: ComparePane | null = null
  /** 見えている所の高さ（比べている間も、画面の全体） */
  private wholeH(): number {
    return this.canvasH - Math.min(this.bottomInset, Math.max(0, this.canvasH - MIN_SHOWN_PX))
  }

  /** 2 つの窓に分けて描く（null で終わる。カメラの位置は動かさないので、終わると前の絵に戻る） */
  setCompare(spec: CompareSpec | null) {
    let c = this.compare
    if (!spec && !c) return
    this.dirty = true
    const shared = { root: this.root, marks: this.marks }
    if (!spec) {
      this.dropTwins()
      this.setRightPicks([])
      this.inRight(() => this.clearFrame(true))
      this.scene.remove(c!.state.frame, c!.root, c!.marks)
      this.compare = null
      this.viewW = this.canvasW
      this.viewH = this.canvasH
      if (this.viewH > 0) this.camera.aspect = this.viewW / this.viewH
      this.controls.panSpeed = 1
      this.labelLayoutWidth = 0
      for (const l of this.labels) l.placement = c!.labels.get(l) ?? null
    } else if (!c) {
      c = this.compare = new ComparePane(spec, shared, this.labels)
      for (const o of [c.state.frame, c.root, c.marks]) o.visible = false
      this.scene.add(c.state.frame, c.root, c.marks)
      this.holdPanes()
    } else {
      if (!spec.twins) this.dropTwins()
      c.use(spec, shared)
    }
    this.layoutPanes()
    this.updateProjection()
  }

  /** 押し始めた窓を、離すまで覚える（仕切りをまたぐドラッグで、図が跳ばない） */
  private holdPanes() {
    if (this.panesHeld) return
    this.panesHeld = true
    this.renderer.domElement.addEventListener('pointerdown', (e) => {
      if (this.compare) this.compare.held ??= this.paneOf(e.clientX, e.clientY)
    }, true)
    for (const t of ['pointerup', 'pointercancel']) window.addEventListener(t, () => {
      if (this.compare) this.compare.held = null
    })
  }
  private panesHeld = false

  /** 窓の大きさを決め直す */
  private layoutPanes() {
    const c = this.compare
    if (!c || !this.canvasW || !this.canvasH) return
    const H = this.wholeH()
    c.layout = paneLayout(this.canvasW, H, c.spec.wipe, c.spec.at, c.spec.spare)
    c.aspect = this.canvasW / H
    this.viewW = c.layout.view[0].w
    this.viewH = c.layout.view[0].h
    this.camera.aspect = this.viewW / this.viewH
    // 平行移動の速さは画面全体の高さから決まるので、窓の高さに合わせる
    this.controls.panSpeed = this.canvasH / this.viewH
    this.labelLayoutWidth = c.state.labelLayoutWidth = 0
  }

  /** 画面の点のある窓 */
  private paneOf(clientX: number, clientY: number): 0 | 1 {
    const c = this.compare
    if (!c) return 0
    const r = this.renderer.domElement.getBoundingClientRect()
    return c.held ?? paneAt(c.layout, clientX - r.left, clientY - r.top)
  }
  /** 画面の点が右の窓にあり、まだ右の窓の持ち物に入れ替えていないか */
  private onRight(clientX: number, clientY: number): boolean {
    return this.compare?.now === 0 && this.paneOf(clientX, clientY) === 1
  }
  /** 画面の点の、その窓の左上からの位置（比べていなければ、描く所の左上から） */
  private paneXY(clientX: number, clientY: number): { x: number; y: number } {
    const r = this.renderer.domElement.getBoundingClientRect()
    const v = this.compare?.layout.view[this.paneOf(clientX, clientY)]
    return { x: clientX - r.left - (v?.x ?? 0), y: clientY - r.top - (v?.y ?? 0) }
  }
  /** 今の窓に描く図形か */
  private inPane(id: number): boolean {
    return !this.compare?.spec.twins || id >= TWIN === (this.compare.now === 1)
  }

  /** 右の窓の持ち物・カメラに入れ替えて run を行い、元に戻す */
  private inRight<T>(run: () => T): T {
    const c = this.compare
    if (!c || c.now === 1) return run()
    const cam = this.camera
    const [eye, look, near, far, left] = [cam.position.clone(), cam.quaternion.clone(), cam.near, cam.far, this.perspective]
    c.swap(this)
    c.now = 1
    aimRight(cam, this.controls.target, c.spec.from, left, this.perspective)
    this.updateProjection()
    cam.updateMatrixWorld()
    try {
      return run()
    } finally {
      c.swap(this)
      c.now = 0
      cam.position.copy(eye)
      cam.quaternion.copy(look)
      cam.near = near
      cam.far = far
      this.updateProjection()
      cam.updateMatrixWorld()
    }
  }

  /** 行 id の図形の、右の窓での写し（null で消す）。what: 重ねた「今の値の切り口」（cut）・通過範囲の層（shell）の写し */
  setTwin(id: number, mesh: MeshData | null, style?: PlotStyle, what: 'plot' | 'cut' | 'shell' = 'plot') {
    if (!this.compare) return
    this.inRight(() => {
      const at = TWIN + id
      if (what === 'cut') return this.setNowCut(at, mesh, style)
      if (what === 'shell') return this.setRangeShell(at, mesh, style)
      if (mesh && style) {
        // 座標系の移行の途中なら、同じ割合で。光線の描き方は左の窓だけ（写しは届いた面で描く）
        const s = this.morphValues.get(id)
        if (s !== undefined) this.morphValues.set(at, s)
        return this.setPlot(at, { ...mesh, gpu3d: undefined }, style)
      }
      this.setNowCut(at, null)
      if (this.plots.has(at)) this.removePlot(at)
      else this.setRangeShell(at, null)
    })
  }
  private dropTwins() {
    for (const id of new Set([...this.plots.keys(), ...this.shells.keys()].filter((id) => id >= TWIN).map((id) => (id % TWIN) % CUT_ID))) this.setTwin(id, null)
  }
  hasTwin(id: number): boolean {
    return this.plots.has(TWIN + id)
  }

  /** 選んだ点の、右の窓の見方での場所（重なっていた元の点が、分かれて見えることがある） */
  setRightPicks(at: readonly (readonly number[])[]) {
    const g = this.compare?.picks
    if (!g || (at.length === 0 && g.children.length === 0)) return
    this.dirty = true
    for (const o of g.children as THREE.Mesh[]) this.retired.push(o.material as THREE.Material)
    g.clear()
    for (const p of at) {
      const m = new THREE.Mesh(dotSphere(), new THREE.MeshStandardMaterial({ color: this.pickColor, roughness: 0.4, metalness: 0.05, depthTest: false, depthWrite: false, transparent: true }))
      m.renderOrder = 1e6
      m.scale.setScalar(this.markRadius(0.012))
      m.position.set(p[0], p[1], p[2])
      g.add(m)
    }
  }

  /** 2 つの窓を順に描く */
  private renderPanes() {
    const c = this.compare!
    const r = this.renderer
    if (c.stale && this.domain) {
      c.stale = false
      this.inRight(() => this.buildFrame(this.domain!))
    }
    const own = { frame: this.frame, root: this.root, marks: this.marks }
    const other = { frame: c.state.frame, root: c.root, marks: c.marks }
    const show = (k: 0 | 1) => {
      const twins = k === 1 && c.spec.twins
      own.frame.visible = k === 0
      other.frame.visible = k === 1
      own.root.visible = own.marks.visible = !twins
      other.root.visible = other.marks.visible = twins
    }
    // 窓の外（仕切り・シートの下）は背景の色
    const clear = r.getClearColor(new THREE.Color())
    const alpha = r.getClearAlpha()
    r.setClearColor(this.theme.background, 1)
    r.clear()
    r.setClearColor(clear, alpha)
    const ratio = r.getPixelRatio()
    const up = (p: PaneRect): [number, number, number, number] => [p.x, this.canvasH - p.y - p.h, p.w, p.h]
    const pixels = (p: PaneRect) => up(p).map((v) => Math.floor(v * ratio))
    const draw = (k: 0 | 1) => {
      const [view, clip] = [c.layout.view[k], c.layout.clip[k]]
      if (clip.w <= 0 || clip.h <= 0) return
      show(k)
      this.applyLineScale(this.pixelScale.value)
      this.updateClipRange()
      this.updateLabelSizes()
      this.updateStencilSides()
      // 点の印の大きさは、描く前にその窓のカメラで決める（描く途中に決めると、次のコマまで届かない）
      this.scene.traverseVisible((o) => {
        if (o.userData.fits) o.onBeforeRender(r, this.scene, this.camera, null as never, null as never, null as never)
      })
      r.setViewport(...up(view))
      r.setScissor(...up(clip))
      r.setScissorTest(true)
      this.transparency.pane = { view: pixels(view), clip: pixels(clip) }
      this.renderOne()
    }
    try {
      draw(0)
      this.inRight(() => draw(1))
    } finally {
      this.transparency.pane = null
      r.setScissorTest(false)
      r.setViewport(0, 0, this.canvasW, this.canvasH)
      show(0)
      this.dirty = false // 点の印の置き直しは、もう描いてある
    }
  }

  /** 今の画面の絵（PNG。見えている所。比べている間は 2 枚並んだまま） */
  picture(): string {
    this.controls.update()
    this.updateClipRange()
    this.updateLabelSizes()
    this.updateStencilSides()
    this.renderScene()
    const src = this.renderer.domElement
    const out = document.createElement('canvas')
    out.width = src.width
    out.height = Math.round((src.height * this.wholeH()) / Math.max(1, this.canvasH))
    const g = out.getContext('2d')!
    g.drawImage(src, 0, 0)
    // 画面では HTML で重ねている仕切りの線
    if (this.compare) {
      const at = edgeAt(this.compare.layout, this.canvasW, this.wholeH())
      const w = 2 * this.renderer.getPixelRatio()
      g.fillStyle = `#${new THREE.Color(this.theme.box).getHexString()}`
      if (this.compare.layout.stacked) g.fillRect(0, at * out.height - w / 2, out.width, w)
      else g.fillRect(at * out.width - w / 2, 0, w, out.height)
    }
    return out.toDataURL('image/png')
  }

  // ---- ベンチマーク（?bench=1）用。ふつうに開いたときは使わない ----

  /** 動かしている間の描き方（ベンチマークで決めていればそれ、なければ quality が選んだ段階） */
  private motionStage(): Stage {
    return this.benchStage ?? this.quality.stage
  }
  /** ベンチマークで決めた、動かしている間の描き方（null なら quality に任せる） */
  private benchStage: Stage | null = null
  /**
   * 描いたコマごとの時間（frameStats 用）。null なら測らない。
   * level は quality の段階（ベンチマークで描き方を決めていれば -1）、cut はそのコマで下げていた質（motionCuts の印。Q10）
   */
  private frameLog: { interval: number; cpu: number; level: number; cut: number }[] | null = null
  private gpuLog: number[] = []
  private timerExt: { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number } | null = null
  private pendingQueries: WebGLQuery[] = []
  /** ベンチマークで回す前のカメラの位置（見る点からの差） */
  private orbitStart: THREE.Vector3 | null = null

  /** ふつうのときの画素密度 */
  get baseRatio(): number {
    return this.basePixelRatio
  }

  /**
   * コマの時間を測り始める（frameStats で読む）。stage を渡すと、動かしている間の描き方をそれに決める
   * （null なら quality が選ぶ。ふつうの動き）
   */
  benchMeasure(stage: Stage | null) {
    this.benchStage = stage
    this.frameLog = []
    this.gpuLog = []
    if (!this.timerExt) {
      const gl = this.renderer.getContext() as WebGL2RenderingContext
      this.timerExt = gl.getExtension('EXT_disjoint_timer_query_webgl2')
    }
    this.applyQuality()
  }

  /** 測るのをやめ、カメラを回す前の位置に戻す */
  benchEnd() {
    this.benchStage = null
    this.frameLog = null
    if (this.orbitStart) this.camera.position.copy(this.controls.target).add(this.orbitStart)
    this.orbitStart = null
    this.controls.update()
    this.applyQuality()
  }

  /** カメラを、見る点の周りに（縦の軸の周りで）回す。angle は回し始めからの角度 */
  benchOrbitTo(angle: number) {
    const target = this.controls.target
    if (!this.orbitStart) this.orbitStart = this.camera.position.clone().sub(target)
    const up = this.camera.up.clone().normalize()
    this.camera.position.copy(target).add(this.orbitStart.clone().applyAxisAngle(up, angle))
    this.camera.lookAt(target)
    this.dirty = true
  }

  /** 1 コマを描き、画面側の時間（render の呼び出し）と、使えれば GPU の時間を記録する */
  private renderMeasured(interval: number | null) {
    const gl = this.renderer.getContext() as WebGL2RenderingContext
    const ext = this.timerExt
    // 前に頼んだ GPU の時間で、結果が出たものを読む
    while (ext && this.pendingQueries.length > 0) {
      const q = this.pendingQueries[0]
      if (!gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE)) break
      this.pendingQueries.shift()
      if (!gl.getParameter(ext.GPU_DISJOINT_EXT)) this.gpuLog.push(gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6)
      gl.deleteQuery(q)
    }
    const q = ext && this.pendingQueries.length < 8 ? gl.createQuery() : null
    if (q) gl.beginQuery(ext!.TIME_ELAPSED_EXT, q)
    const t0 = performance.now()
    this.renderScene(true)
    const cpu = performance.now() - t0
    if (q) {
      gl.endQuery(ext!.TIME_ELAPSED_EXT)
      this.pendingQueries.push(q)
    }
    // 前の回も描いていたときだけ、間隔を 1 コマの時間として数える
    if (interval !== null) this.frameLog!.push({ interval, cpu, level: this.benchStage ? -1 : this.quality.level, cut: this.motionCuts() })
    if (this.frameLog!.length > 120) this.frameLog!.shift()
    if (this.gpuLog.length > 120) this.gpuLog.shift()
  }

  /** 画面に出ている光線の層（陰関数の光線・3D のフラクタル）と、脱出時間の図の数（Q10。動かしている間に質を下げうる層） */
  private motionLayers(): { rays: number; fractals: number } {
    let rays = 0
    for (const g of this.gpu3d.values()) if (g.ready && g.mesh.visible) rays++
    for (const g of this.des.values()) if (g.ready && g.mesh.visible) rays++
    let fractals = 0
    for (const f of this.fractals.values()) if (f.ready && f.mesh.visible) fractals++
    return { rays, fractals }
  }

  /**
   * 今のコマで、止まっているときより下げている質の印（Q10。docs/plan-performance.md）。
   * 1: 光線の層の光線の回数（RAY_MOVING・DE_MOVING）/ 2: 粗い版 / 4: 画素密度 / 8: 脱出時間の図の画素の中の点（4 → 1）/
   * 16: 光線の層の代わりにメッシュの面（大きな式のスライダー・再生の間と、視点を動かしていて光線を軽くしても遅い間）
   */
  private motionCuts(): number {
    const moving = this.camMoving || this.busy
    if (!moving) return 0
    const { rays, fractals } = this.motionLayers()
    let cut = 0
    if (rays > 0 && this.motionStage().ray) cut |= 1
    for (const p of this.plots.values()) {
      if (p.kind === 'surface' && p.group.children[0] && (p.group.children[0] as THREE.Mesh).geometry !== p.geo) cut |= 2
    }
    if (this.renderer.getPixelRatio() < this.basePixelRatio) cut |= 4
    if (fractals > 0 && this.motionStage().ray) cut |= 8
    for (const g of this.gpu3d.values()) if (g.ready && g.asMesh) cut |= 16
    return cut
  }

  /**
   * まだ出していない GPU の層（光線・2D の画素ごと・3D のフラクタル・脱出時間の図）の数。自動の判定（シェーダーの組み立てと時間の測定）は
   * 計算の返事が揃った後に進むので、掃引（?bench=1&set=samples）はこれが 0 になるのを待ってから回す
   */
  benchGpuPending(): number {
    let n = 0
    for (const m of [this.gpu3d, this.gpu2d, this.des, this.fractals] as Map<number, { ready: boolean }>[]) for (const g of m.values()) if (!g.ready) n++
    return n
  }

  /** 描く所の大きさ（CSS ピクセル。benchCapture に渡す大きさ） */
  benchViewSize(): { w: number; h: number } {
    return { w: this.viewW, h: this.viewH }
  }

  /**
   * 見えている点の印の画面の上の直径（CSS の画素）の最大を、種類ごとに（?bench=1&set=samples の記録。点が大きすぎる例を探す）。
   * flat: 2D の平らな円、points: PointsMaterial の点、sphere: 3D の点の球（遠近で変わるので今の視点での最大）
   */
  benchDotPx(): { flat: number; points: number; sphere: number } {
    const out = { flat: 0, points: 0, sphere: 0 }
    const ratio = this.renderer.getPixelRatio()
    const cam = this.camera
    const perPixel = (2 * Math.tan(THREE.MathUtils.degToRad(cam.fov) / 2)) / Math.max(1, this.viewH)
    const m = new THREE.Matrix4()
    const p = new THREE.Vector3()
    const q = new THREE.Quaternion()
    const s = new THREE.Vector3()
    this.scene.updateMatrixWorld()
    this.scene.traverseVisible((o) => {
      if (o instanceof THREE.Points) {
        if (o.userData.flatDots) {
          const a = o.geometry.getAttribute('aSize') as THREE.BufferAttribute | undefined
          if (a) for (let i = 0; i < a.count; i++) out.flat = Math.max(out.flat, a.getX(i))
        } else if (o.material instanceof THREE.PointsMaterial && !o.material.sizeAttenuation) out.points = Math.max(out.points, o.material.size / ratio)
      } else if (o instanceof THREE.InstancedMesh && (o.geometry === dotSphereGeo || o.geometry === denseDotSphereGeo)) {
        for (let i = 0; i < o.count; i++) {
          o.getMatrixAt(i, m)
          m.premultiply(o.matrixWorld).decompose(p, q, s)
          const dist = cam instanceof THREE.PerspectiveCamera ? p.distanceTo(cam.position) : 1
          if (dist > 0) out.sphere = Math.max(out.sphere, (2 * s.x) / (dist * perPixel))
        }
      }
    })
    return out
  }

  /** 今の場面の、動かしている間の画質の設定・段階の一覧・質を下げうる層の数（?bench=1&set=samples の Q10 の記録） */
  benchMotionScene() {
    return { mode: this.quality.mode, stages: [...this.quality.allStages], flat: this.flat, ...this.motionLayers() }
  }

  /**
   * カーソルの応答の時間（Q4）: 描く所の真ん中で pickAtScreen（押した所の点を探す。曲面は視線と三角形の交差）を n 回呼んだ時間の中央値（ms）と、
   * 何かに当たったか
   */
  benchPickMs(n = 5): { ms: number; hit: boolean } {
    const rect = this.renderer.domElement.getBoundingClientRect()
    const x = rect.left + rect.width / 2
    const y = rect.top + rect.height / 2
    const ts: number[] = []
    let hit = false
    for (let k = 0; k < n; k++) {
      const t0 = performance.now()
      hit = this.pickAtScreen(x, y) !== null
      ts.push(performance.now() - t0)
    }
    ts.sort((a, b) => a - b)
    return { ms: ts[Math.floor(ts.length / 2)], hit }
  }

  /**
   * 直近 120 コマの時間（中央値と 95% 点。ms）、描いた三角形の数、今の画素密度、粗い版を描いているか。
   * interval はコマの間隔（画面の更新間隔で刻まれる）、cpu は render の呼び出しの時間、gpu は GPU の時間（測れなければ null）
   */
  frameStats() {
    const log = this.frameLog ?? []
    const q = (xs: number[], p: number) => {
      if (xs.length === 0) return null
      const s = [...xs].sort((a, b) => a - b)
      return s[Math.min(s.length - 1, Math.floor(p * s.length))]
    }
    const interval = log.map((f) => f.interval)
    const cpu = log.map((f) => f.cpu)
    let lod = false
    for (const p of this.plots.values()) {
      if (p.kind === 'surface' && (p.group.children[0] as THREE.Mesh).geometry !== p.geo) lod = true
    }
    // 動かしている間の質（Q10）: 段階 0 のコマの割合・下げた質ごとのコマの割合・最も下がった段階
    const n = log.length || 1
    const share = (bit: number) => log.filter((f) => (f.cut & bit) !== 0).length / n
    const motion = {
      stage0: log.filter((f) => f.level <= 0).length / n,
      cut: log.filter((f) => f.cut !== 0).length / n,
      ray: share(1),
      lod: share(2),
      ratio: share(4),
      fractal: share(8),
      meshSwap: share(16),
      maxLevel: log.reduce((a, f) => Math.max(a, f.level), 0),
    }
    return {
      frames: log.length,
      motion,
      median: q(interval, 0.5),
      p95: q(interval, 0.95),
      cpuMedian: q(cpu, 0.5),
      cpuP95: q(cpu, 0.95),
      gpuMedian: this.timerExt ? q(this.gpuLog, 0.5) : null,
      gpuP95: this.timerExt ? q(this.gpuLog, 0.95) : null,
      triangles: this.renderer.info.render.triangles,
      pixelRatio: this.renderer.getPixelRatio(),
      lod,
    }
  }

  /**
   * 今の視点で 1 コマをすぐ描き、画面の絵を w × h（CSS ピクセル）に縮めて返す。
   * stage が null なら止まっているときの絵、そうでなければ動かしている間にその描き方で描いた絵
   */
  benchCapture(stage: Stage | null, w: number, h: number): Uint8ClampedArray {
    if (this.flat && (this.insetShown || this.juliaSpec)) this.dirty = true // 隅の図（SL7）・ジュリア集合の小窓（F4）は次のコマで描き直す
    const saved = { stage: this.benchStage, moving: this.camMoving }
    this.benchStage = stage
    this.camMoving = stage !== null
    this.applyQuality()
    this.controls.update()
    this.updateClipRange()
    this.updateLabelSizes()
    this.updateStencilSides()
    this.renderScene()
    // 描いた直後（同じ処理の中）なら、preserveDrawingBuffer なしでも絵を読める
    const c = document.createElement('canvas')
    c.width = w
    c.height = h
    const ctx = c.getContext('2d', { willReadFrequently: true })!
    ctx.drawImage(this.renderer.domElement, 0, 0, w, h)
    const data = ctx.getImageData(0, 0, w, h).data
    this.benchStage = saved.stage
    this.camMoving = saved.moving
    this.applyQuality()
    return data
  }

  /**
   * 不等式の領域の霧の比べ（?bench=1&set=fog・tools/fog-check。docs/plan-performance.md の Q7）。霧の歩幅可変の境目からの残し margin（uAdaptive。0 なら今までの決まった歩幅）と、法線のテクスチャを使うか normals で、
   * 今の視点で止まっているときの 1 コマを描き、画面の大きさ（画素）の絵を返す。霧が無ければ null。
   * what: 'image' はふつうの絵、'none' は霧を隠した絵、'probe' は霧の箱だけを混ぜずに描いた、画素ごとの読みの回数と歩数（uProbe）
   */
  benchFog(what: 'image' | 'none' | 'probe', margin: number, normals: boolean): { w: number; h: number; data: Uint8Array | Uint8ClampedArray } | null {
    const boxes: { box: THREE.Mesh; u: VolumeUniforms; adaptive: number; normals: number }[] = []
    for (const p of this.plots.values()) {
      if (p.kind === 'surface' && p.volume?.u.uRegion.value && p.volume.box.parent) boxes.push({ ...p.volume, adaptive: p.volume.u.uAdaptive.value, normals: p.volume.u.uNormals.value })
    }
    if (!boxes.length) return null
    const canvas = this.renderer.domElement
    const w = canvas.width
    const h = canvas.height
    for (const b of boxes) {
      b.u.uAdaptive.value = margin
      b.u.uNormals.value = normals && b.u.uNrm.value ? 1 : 0
    }
    try {
      if (what !== 'probe') {
        for (const b of boxes) b.box.visible = what === 'image'
        // 縮めずに画面の画素のまま読む
        return { w, h, data: this.benchCapture(null, w, h) }
      }
      // 読みの回数: 霧の箱だけを、混ぜずに（色の値がそのまま残るよう）8 ビットの描画先に描く
      this.benchStage = null
      this.camMoving = false
      this.applyQuality()
      this.controls.update()
      this.updateClipRange()
      const rt = new THREE.WebGLRenderTarget(w, h, { depthBuffer: false })
      const autoClear = this.renderer.autoClear
      const color = this.renderer.getClearColor(new THREE.Color())
      const alpha = this.renderer.getClearAlpha()
      try {
        this.renderer.setRenderTarget(rt)
        this.renderer.setClearColor(0x000000, 0)
        this.renderer.clear()
        this.renderer.autoClear = false
        for (const b of boxes) {
          const mat = b.box.material as THREE.ShaderMaterial
          const blending = mat.blending
          mat.blending = THREE.NoBlending
          b.u.uProbe.value = 1
          this.renderer.render(b.box, this.camera)
          b.u.uProbe.value = 0
          mat.blending = blending
        }
        const data = new Uint8Array(w * h * 4)
        this.renderer.readRenderTargetPixels(rt, 0, 0, w, h, data)
        return { w, h, data }
      } finally {
        this.renderer.setRenderTarget(null)
        this.renderer.autoClear = autoClear
        this.renderer.setClearColor(color, alpha)
        rt.dispose()
        this.dirty = true
      }
    } finally {
      for (const b of boxes) {
        b.u.uAdaptive.value = b.adaptive
        b.u.uNormals.value = b.normals
        b.box.visible = true
      }
    }
  }

  /**
   * グラフの一覧に出す小さな絵（JPEG の data URL）。今の視点で 1 コマをすぐ描いて、横 w の大きさに縮める（縦横比は画面のまま）。
   * 描けなければ null
   */
  thumbnail(w = 192): string | null {
    // 小さな絵には隅の図（SL7）・ジュリア集合の小窓（F4）を入れないので、画面には次のコマで入れて描き直す
    if (this.flat && (this.insetShown || this.juliaSpec)) this.dirty = true
    try {
      this.controls.update()
      this.updateClipRange()
      this.updateLabelSizes()
      this.updateStencilSides()
      this.renderScene()
      const src = this.renderer.domElement
      if (!src.width || !src.height) return null
      // 縦長の画面（スマホ）でも一覧で見やすいよう、横 : 縦 = 4 : 3 に中央を切り抜く。
      // 縦は見えている所（キャンバスの上から。スマホでシートの下に隠れた所は入れない。文書 24 の ML1）
      const srcH = this.canvasH > 0 ? Math.round((src.height * this.wholeH()) / this.canvasH) : src.height
      const h = Math.round((w * 3) / 4)
      const k = Math.min(src.width / w, srcH / h)
      const sw = w * k
      const sh = h * k
      const c = document.createElement('canvas')
      c.width = w
      c.height = h
      const ctx = c.getContext('2d')
      if (!ctx) return null
      ctx.drawImage(src, (src.width - sw) / 2, (srcH - sh) / 2, sw, sh, 0, 0, w, h)
      return c.toDataURL('image/jpeg', 0.7)
    } catch {
      return null
    }
  }

  /**
   * 文字の画面上の大きさを、CSS ピクセルで一定にする。
   * sizeAttenuation: false のスプライトは、大きさ 1 が「画面の高さ × 射影行列の [1][1] / 2」になるので、その逆数をかける
   */
  private updateLabelSizes() {
    const { viewW: width, viewH: height, camera } = this
    if (!width || !height) return
    // 数字・札を置くのは見えている所（キャンバスの上端から shown。スマホでシートの下に隠れた所には置かない。文書 24 の ML1）。
    // NDC と画素の換算はキャンバス全体の height のまま
    const shown = this.shownH()
    const scale = 2 / (height * camera.projectionMatrix.elements[5])
    const p = this.labelProjection
    const placed = this.positionedLabels
    camera.updateMatrixWorld()
    const view = this.labelView.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    if (this.labelLayoutWidth === width && this.labelLayoutHeight === height && this.lastLabelView.equals(view)) return
    this.lastLabelView.copy(view)
    this.labelLayoutWidth = width
    this.labelLayoutHeight = height
    placed.length = 0
    // 2D: 方眼・軸・数字を今の画面に合わせる（目盛りの間隔が変わったか、線を引いた範囲から出たときだけ作り直す）
    if (this.flat && this.view2d) this.updateFlatFrame(width)
    // 図の中の札（文書 13 の FN1）を先に置く（目盛りの数字は札と重なれば隠れる）
    this.placePlotLabels(view, width, height, scale)

    // 端の値を先に置く。狭い画面や斜めから見たときは、重なる途中の数字を間引く。
    for (const label of this.labels) {
      const previous = label.placement
      label.placement = -1
      label.sprite.visible = false
      p.copy(label.anchor).applyMatrix4(view)
      if (!Number.isFinite(p.z) || p.z < -1 || p.z > 1) continue
      const x = (p.x + 1) * width / 2
      const y = (1 - p.y) * height / 2
      const halfW = label.w / 2 + 2
      const halfH = label.h / 2 + 2
      const margin = label.priority ? Math.max(halfW, halfH) : 0
      // 少し動くたびに表示と非表示を繰り返さないよう、画面に戻るときは境界から少し離れてから表示する。
      const inset = previous === -1 ? LABEL_RESTORE_GAP : 0
      const borderX = label.priority ? inset - margin : halfW + inset
      const borderY = label.priority ? inset - margin : halfH + inset
      if (halfW * 2 > width || halfH * 2 > shown || x < borderX || x > width - borderX || y < borderY || y > shown - borderY) continue
      const baseX = Math.min(width - halfW, Math.max(halfW, x))
      const baseY = Math.min(shown - halfH, Math.max(halfH, y))

      const attempts = label.priority ? 5 : 1
      for (let i = 0; i < attempts; i++) {
        let px = baseX
        let py = baseY
        // 角などで端の数値が近いときは、目盛りの方向と直交するほうへ先にずらす。
        if (i > 0) {
          const direction = i % 2 ? 1 : -1
          if ((i <= 2) === (label.nudgeX !== 0)) px += direction * (label.nudgeX || -1) * (label.w + 4)
          else py += direction * (label.h + 4)
        }
        // 前回の位置は重ならない間は使える。再表示や、ずらす前の位置に戻すときには余裕を待つ。
        const gap = previous === -1 || (previous !== null && i < previous) ? LABEL_RESTORE_GAP : 0
        const candidateHalfW = halfW + (px !== baseX ? gap : 0)
        const candidateHalfH = halfH + (py !== baseY ? gap : 0)
        if (px < candidateHalfW || px > width - candidateHalfW || py < candidateHalfH || py > shown - candidateHalfH) continue
        if (placed.some((other) => Math.abs(other.x - px) < (other.w + label.w) / 2 + 4 + gap && Math.abs(other.y - py) < (other.h + label.h) / 2 + 3 + gap)) continue

        label.placement = i
        label.x = px
        label.y = py
        label.sprite.position.copy(px === x && py === y ? label.anchor : p.set(px * 2 / width - 1, 1 - py * 2 / height, p.z).unproject(camera))
        label.sprite.scale.set(label.w * scale, label.h * scale, 1)
        label.sprite.visible = true
        placed.push(label)
        break
      }
    }
  }

  // ---- 図の中の札（文書 13 の FN1）: 有向グラフの要素の名前。2D だけ。文字の大きさは拡大しても同じ ----

  /** 式の id → 札 */
  private plotLabels = new Map<number, PlotLabel[]>()
  /** 札の絵を入れる入れ物（root の倍率・反転を受けない。位置は毎回の配置で決める） */
  private plotLabelGroup = new THREE.Group()

  /** 札を作り直す（MeshData.labels・labelTexts。無ければ消す） */
  private setPlotLabels(id: number, mesh: MeshData) {
    const a = mesh.labels
    const texts = mesh.labelTexts
    const list: { anchor: THREE.Vector3; text: string; dir: [number, number] }[] = []
    if (a && texts && this.flat) {
      for (let i = 0; i < texts.length && 4 * i + 3 < a.length; i++) {
        list.push({ anchor: new THREE.Vector3(a[4 * i], a[4 * i + 1], 0), text: texts[i], dir: [a[4 * i + 2], a[4 * i + 3]] })
      }
    }
    this.makePlotLabels(id, list)
  }

  private makePlotLabels(id: number, list: { anchor: THREE.Vector3; text: string; dir: [number, number] }[]) {
    for (const e of this.plotLabels.get(id) ?? []) {
      this.plotLabelGroup.remove(e.label.sprite)
      this.disposeLabel(e.label)
    }
    this.plotLabels.delete(id)
    // 配置をやり直させる（画面が動いていなくても）
    this.labelLayoutWidth = 0
    this.dirty = true
    if (list.length === 0) return
    if (!this.plotLabelGroup.parent) this.scene.add(this.plotLabelGroup)
    const halo = `#${new THREE.Color(this.theme.background).getHexString()}`
    const out: PlotLabel[] = []
    for (const { anchor, text, dir } of list) {
      const label = makeLabel(text, PLOT_LABEL_FONT, this.theme.text, anchor, halo)
      label.sprite.visible = false
      this.plotLabelGroup.add(label.sprite)
      out.push({ label, text, dir })
    }
    this.plotLabels.set(id, out)
  }

  /**
   * 札を置く: 点（輪の先）の画面の位置から、外向きに札の箱が触れない所まで（4 px の隙間）ずらす。図形の倍率・反転は root の行列で受ける。
   * 置いた札は `positionedLabels` に入れ、後の目盛りの数字がそれを避ける
   */
  private placePlotLabels(view: THREE.Matrix4, width: number, height: number, scale: number) {
    if (this.plotLabels.size === 0) return
    this.root.updateMatrixWorld()
    const m = this.root.matrixWorld
    const p = new THREE.Vector3()
    const q = new THREE.Vector3()
    const r = this.flat ? this.flatViewRect() : null
    // r は見えている所（縦 shownPx 画素）。札もその中に置く（文書 24 の ML1）
    const shownPx = this.shownH()
    const step = r && shownPx > 0 ? (r.y1 - r.y0) / shownPx : 0
    for (const [id, list] of this.plotLabels) {
      const shown = this.flat && step > 0 && this.styles.get(id)?.visible !== false
      for (const { label, dir } of list) {
        label.sprite.visible = false
        label.placement = -1
        if (!shown) continue
        p.copy(label.anchor).applyMatrix4(m).applyMatrix4(view)
        // 外向きの画面の上の向き（10 px 先の点を写して決める。反転した図でも合う）
        q.set(label.anchor.x + dir[0] * 10 * step, label.anchor.y + dir[1] * 10 * step, 0).applyMatrix4(m).applyMatrix4(view)
        if (!Number.isFinite(p.z) || p.z < -1 || p.z > 1) continue
        const x0 = ((p.x + 1) * width) / 2
        const y0 = ((1 - p.y) * height) / 2
        let dx = ((q.x + 1) * width) / 2 - x0
        let dy = ((1 - q.y) * height) / 2 - y0
        const len = Math.hypot(dx, dy)
        if (len > 0) {
          dx /= len
          dy /= len
        }
        const off = 4 + (Math.abs(dx) * label.w) / 2 + (Math.abs(dy) * label.h) / 2
        const x = x0 + dx * off
        const y = y0 + dy * off
        if (x < label.w / 2 || x > width - label.w / 2 || y < label.h / 2 || y > shownPx - label.h / 2) continue
        label.placement = 0
        label.x = x
        label.y = y
        label.sprite.position.copy(p.set((x * 2) / width - 1, 1 - (y * 2) / height, p.z).unproject(this.camera))
        label.sprite.scale.set(label.w * scale, label.h * scale, 1)
        label.sprite.visible = true
        this.positionedLabels.push(label)
      }
    }
  }

  /** 図の中の札の様子（確かめる用。`?framestats` の window.__plotLabels）: 見えている札の文字と画面の上の位置（CSS px） */
  plotLabelStats() {
    const out: { id: number; text: string; x: number; y: number; w: number; h: number }[] = []
    for (const [id, list] of this.plotLabels) {
      for (const { label, text } of list) if (label.sprite.visible) out.push({ id, text, x: label.x, y: label.y, w: label.w, h: label.h })
    }
    return out
  }

  /** カメラから dist 離れた所での、1 画素（CSS の画素）の大きさ */
  private pixelAt(dist: number): number {
    return (2 * dist * Math.tan(THREE.MathUtils.degToRad(this.camera.fov) / 2)) / (this.viewH || 1)
  }

  /** 表示範囲の対角線の長さ */
  private sceneSize(): number {
    const d = this.domain
    return d ? Math.hypot(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin) : 10
  }

  /** カメラが描く奥行きの範囲を、今の距離に合わせる（平行投影に近いとカメラがとても遠くなるため） */
  private updateClipRange() {
    const dist = this.camera.position.distanceTo(this.controls.target)
    // 画面に合わせる 2D（VW2）は表示範囲よりずっと遠くまで縮小できる。奥行きの範囲が距離に比べて狭すぎると、
    // 32 ビットの奥行きの計算で図形が消えるので、画面の高さより狭くしない（ふつうの拡大では表示範囲の大きさのまま）
    const size = this.flat && this.view2dCompute ? Math.max(this.sceneSize(), 2 * dist * Math.tan(THREE.MathUtils.degToRad(this.camera.fov) / 2)) : this.sceneSize()
    const near = Math.max(dist - 2 * size, dist * 1e-3)
    const far = dist + 4 * size
    if (near !== this.camera.near || far !== this.camera.far) {
      this.camera.near = near
      this.camera.far = far
      this.camera.updateProjectionMatrix()
    }
  }

  /**
   * 遠近感の強さを変える（0: 平行投影 〜 1: 視野角 90° の強い透視投影）。
   * 見た目の大きさが変わらないよう、視野角を変えると同時にカメラを前後に動かす。
   */
  setPerspective(strength: number) {
    this.dirty = true
    // ちょうど 0 は計算できないので、箱の手前と奥で辺の長さの違いが 1 画素に満たない（実測 0.3 画素）平行投影で代用。
    // これより小さくすると、カメラが遠くなりすぎて、光線の描き方（raycastMaterial など）の 32 ビットの計算が粗くなる
    const tanNew = Math.max(strength, 0.001)
    const target = this.controls.target
    const offset = this.camera.position.clone().sub(target)
    const halfHeight = offset.length() * this.perspective // 注視点の位置で見えている高さの半分
    offset.setLength(halfHeight / tanNew)
    this.camera.position.copy(target).add(offset)
    this.perspective = tanNew
    this.updateProjection()
  }

  /** 軸の名前を変える */
  setAxisNames(names: string[]) {
    this.dirty = true
    this.axisNames = [...names]
    if (this.domain) this.buildFrame(this.domain)
  }

  /** 背景の明暗を切り替える */
  setDark(dark: boolean) {
    this.dirty = true
    this.theme = dark ? DARK : LIGHT
    ;(this.scene.background as THREE.Color).set(this.theme.background)
    this.clearFrame(true) // 2D の数字は色ごと作り直す
    // 図の中の札（FN1）も色ごと作り直す
    for (const [id, list] of this.plotLabels) this.makePlotLabels(id, list.map((e) => ({ anchor: e.label.anchor, text: e.text, dir: e.dir })))
    for (const h of this.holeMarks.values()) {
      const { uBg, uInk, uColor } = (h.material as THREE.ShaderMaterial).uniforms
      uBg.value.set(this.theme.background)
      uInk.value.set(this.theme.text)
      if (h.userData.limit) uColor.value.set(this.theme.text)
    }
    for (const { line, dots } of this.limitSources.values()) {
      line.material.color.set(this.theme.text)
      this.colorDots(dots, new THREE.Color(this.theme.text))
    }
    // 2D の平らな円の ○ の中（背景の色）
    this.scene.traverse((o) => {
      if (o.userData.flatDots) ((o as THREE.Points).material as THREE.ShaderMaterial).uniforms.uBg.value.set(this.theme.background)
    })
    this.scenes.theme((id) => this.styles.get(id) ?? this.overlays.get(id))
    if (this.domain) this.buildFrame(this.domain)
    for (const g of this.coordGrids.values()) (g.line.material as THREE.LineBasicMaterial).color.set(this.theme.box)
    for (const [id, layer] of this.linearLayers) {
      const st = this.styles.get(id)
      if (st) layer.setStyle(this.linearStyle(st))
    }
    this.inset?.setTheme(this.insetTheme())
    if (this.boxOutline) (this.boxOutline.material as THREE.LineDashedMaterial).color.set(this.theme.box)
  }

  /** 表示範囲を設定し、軸・目盛り・枠を作り直す */
  setDomain(d: Domain, resetCamera = false) {
    this.dirty = true
    const first = this.domain === null
    this.domain = { ...d }

    // 範囲の外を切り落とす6枚の平面。ほんの少し（範囲の 1e-5 倍）外に置く: ちょうど端の高さにある平らな面
    // （階段 z = ⌊x⌋/2 + ⌊y⌋/4 の z = 6 の段など）が、切る面と重なって、残る所と消える所の砂嵐のような模様になるため
    this.boxPlanes = [new THREE.Plane(), new THREE.Plane(), new THREE.Plane(), new THREE.Plane()]
    // 2D 表示では、図形は z = 0 の平面にあるので z の範囲では切らない
    if (!this.flat) this.boxPlanes.push(new THREE.Plane(new THREE.Vector3(0, 0, 1)), new THREE.Plane(new THREE.Vector3(0, 0, -1)))
    this.placeBoxPlanes()
    this.applyClipping()
    this.updateBoxUniforms()
    for (const [id, p] of this.plots) {
      // 2D の塗り分け・高さの色の範囲と色の段は、縦の表示範囲から決め直す（applyHeat）
      if (p.kind === 'surface') this.applyHeat(id)
      else this.placeDots(p.dots)
      this.applyLift(id)
    }
    // 広げた先（横の軸の上。D10）は表示範囲で決まるので、決め直して組み立て直す（IV5）
    for (const [id, k] of this.curtains) {
      k.target = this.unrollTargetOf(k.c, k.inPlane, this.plotOrigins.get(id))
      if (k.mu > 0) this.rebuildCurtain(id, true)
    }
    for (const e of this.extras.values()) this.placeDots(e.dots)
    for (const m of this.locusMarks.values()) for (const d of [m.now, m.named]) if (d) this.placeDots(d)

    this.buildFrame(d)
    this.placeBoxOutline()
    if (first || resetCamera) this.resetCamera()
  }

  /**
   * 2D 表示に切り替える。真上から見て、ドラッグは回転ではなく移動にする。
   * 図形は計算担当が z = 0 の平面に作る（縦の座標を 0 にする）
   */
  setFlat(on: boolean, nextDomain?: Domain) {
    if (this.flat === on) {
      if (nextDomain) this.setDomain(nextDomain, true)
      return
    }
    if (on) this.setCompare(null)
    this.flat = on
    if (on) this.applyFlatScale(false) // 縦の倍率（視点を合わせる前に）
    // 長さで開く倍率は 2D の座標面だけ（App が毎回渡し直す）
    if (!on) {
      this.flatScale = [1, 1]
      this.unrollScale = [1, 1]
      this.flatFlip = false
      this.root.scale.set(1, 1, 1)
      this.marks.scale.set(1, 1, 1)
    }
    // 計算する範囲は 2D に入るたびに画面から決め直す（App が resetCamera の知らせで決める。VW2）
    this.flatCompute = null
    this.viewWatch.reset()
    for (const points of this.holeMarks.values()) {
      points.material.uniforms.uFlat.value = on
      points.material.depthTest = on
    }
    this.updateProjection()
    this.controls.enableRotate = !on
    this.applyButtons()
    this.controls.touches.ONE = on ? THREE.TOUCH.PAN : THREE.TOUCH.ROTATE
    this.camera.up.set(0, on ? 1 : 0, on ? 0 : 1)
    this.stopInertia()
    // OrbitControls は構築時の up を Y 軸に移す回転を保持する。Z 軸のまま
    // 真上に置くと極の回避処理で 2D のカメラまで 10⁻⁶ rad 傾いてしまう。
    const orbit = this.controls as unknown as { _quat?: THREE.Quaternion; _quatInverse?: THREE.Quaternion }
    if (orbit._quat && orbit._quatInverse) {
      orbit._quat.setFromUnitVectors(this.camera.up, new THREE.Vector3(0, 1, 0))
      orbit._quatInverse.copy(orbit._quat).invert()
    }
    for (const p of this.plots.values()) if (p.kind === 'surface') p.grid.uNoBackShade.value = on ? 1 : 0
    // 3D に戻すときは、画素ごとの 2D の平面を捨てて、隠していた線・面を戻す（3D の結果が届くまでの間も見えるように）
    // 2D に切り替えるときは光線の箱を捨てる（2D の結果が届くまで、隠していた面を見せる）
    if (on) {
      for (const id of [...this.gpu3d.keys()]) this.dropPixelLayers(id)
      for (const id of [...this.des.keys()]) this.removeDe(id)
    }
    // 画像の層は 2D 表示だけ（3D に戻すときは捨てる。2D に切り替えたら、届いた結果で作る）
    if (!on) for (const id of [...this.rasters.keys()]) this.removeRaster(id)
    if (!on) for (const id of [...this.fractals.keys()]) this.removeFractal(id)
    if (!on) for (const id of [...this.iterates.keys()]) this.removeIterate(id)
    if (!on) for (const id of [...this.volumes.keys()]) this.removeVolume(id)
    if (!on) for (const id of [...this.flowStacks.keys()]) this.removeFlowStack(id)
    if (!on) {
      for (const id of [...this.gpu2d.keys()]) {
        this.removeGpu2d(id)
        const st = this.styles.get(id)
        if (st) this.styleGpu2d(id, st)
      }
    }
    // 点の印を、2D は平らな円・3D は球に作り直す（届いた結果を待つ間も、今の種類で見えるように。文書 15 の PI1）
    for (const p of this.plots.values()) if (p.kind === 'curve') p.dots = this.remakeDots(p.dots, this.dotMaterial)
    for (const e of this.extras.values()) e.dots = this.remakeDots(e.dots, this.dotMaterial)
    for (const m of this.locusMarks.values()) {
      if (m.now) m.now = this.remakeDots(m.now, this.dotMaterial)
      if (m.named) m.named = this.remakeDots(m.named, this.dotMaterial)
    }
    for (const s of this.limitSources.values()) s.dots = this.remakeDots(s.dots, this.limitDotMaterial)
    this.placePickMarker()
    this.placePoiDots()
    const domain = nextDomain ?? this.domain
    if (domain) this.setDomain(domain, true)
    else this.updateBoxUniforms()
  }

  /** 範囲を直接編集したとき、枠が画面からはみ出す場合だけ画角を合わせる。 */
  fitDomainIfNeeded() {
    const d = this.domain
    if (!d) return
    this.camera.updateMatrixWorld()
    const corner = this.labelProjection
    for (const x of [d.xmin, d.xmax]) {
      for (const y of [d.ymin, d.ymax]) {
        for (const z of this.flat ? [0] : [d.zmin, d.zmax]) {
          this.toWorld(corner.set(x, y, z)).project(this.camera)
          if (Math.abs(corner.x) > 0.9 || Math.abs(corner.y) > 0.9 || Math.abs(corner.z) > 1) {
            this.resetCamera(true)
            return
          }
        }
      }
    }
  }

  /** カメラを斜め上からの見やすい位置に戻す（2D 表示なら真上から） */
  /** 今の視点の、画面の右・上・手前の向き（長さ 1。元の座標で。法線の写す先の小窓を、本体と同じ向きから描く） */
  cameraLook(): { right: number[]; up: number[]; back: number[] } {
    const [x, y, z] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()]
    new THREE.Matrix4().makeRotationFromQuaternion(this.camera.quaternion).extractBasis(x, y, z)
    return { right: x.toArray(), up: y.toArray(), back: z.toArray() }
  }

  resetCamera(keepDirection = false) {
    this.wheelPending = 0
    this.dirty = true
    this.notMotion = true // 視点が跳ぶだけ（2D / 3D の切り替えなど）
    const d = this.domain
    if (!d) return
    if (this.flat) {
      // 表示範囲の長方形が画面に収まる距離（縦長の画面では横幅に合わせる）。長さで開いた図（SL13）は倍率を掛けた長方形
      const [hu, hv] = this.flatScale
      const c = new THREE.Vector3(((d.xmin + d.xmax) / 2) * hu, ((d.ymin + d.ymax) / 2) * this.worldScale()[1], 0)
      // 収めるのは見えている所（スマホでシートの下に隠れた所は入れない。文書 24 の ML1）
      // 縦の倍率を決めた図（文書 25 の FV23a）は、横の範囲だけを収める（縦 ±10 の箱を縦 20 倍のまま収めると、横が 20 倍に広がる）
      const tall = this.tickScale() === 1 ? ((d.ymax - d.ymin) / 2) * hv : 0
      const half = Math.max(tall, ((d.xmax - d.xmin) / 2) * hu / this.shownAspect()) * 1.12
      this.controls.target.copy(c)
      this.camera.position.copy(c).add(new THREE.Vector3(0, 0, half / this.shownHalfTan()))
      this.camera.lookAt(c)
      this.updateClipRange()
      this.viewJump()
      return
    }
    const center = new THREE.Vector3((d.xmin + d.xmax) / 2, (d.ymin + d.ymax) / 2, (d.zmin + d.zmax) / 2)
    const size = this.sceneSize()
    // 縦長の画面（スマホ）では横幅に収まるよう、その分だけ遠くから見る
    this.ndPulled = this.ndFrame ? this.ndSpread(this.ndFrame) : 1
    const dist = ((size * 0.56) / this.perspective / Math.min(1, this.shownAspect())) * this.ndPulled
    const direction = keepDirection ? this.camera.position.clone().sub(this.controls.target) : new THREE.Vector3(...HOME_VIEW_DIRECTION)
    this.controls.target.copy(center)
    this.camera.position.copy(center).add(direction.setLength(dist))
    this.updateClipRange()
  }

  private buildFrame(d: Domain) {
    if (this.flat && this.view2d) {
      // 2D: 枠は画面から作る（次に描く前の updateFlatFrame。画面の大きさ・カメラがまだ決まっていないことがある）
      this.clearFrame(false)
      this.flatFrame = null
    } else {
      // 3D の数字は、同じ文字・同じ色のものを使い回す（世界を回す間は毎コマ作り直すので、画像を描き直すとそれだけで 4 ms ほどかかる）
      if (!this.flat) this.spareLabels = this.takeSpares()
      this.clearFrame(true)
      this.buildFrameLines(d)
      for (const list of this.spareLabels.values()) for (const l of list) this.disposeLabel(l)
      this.spareLabels = new Map()
    }
    this.labels.sort((a, b) => b.priority - a.priority)
    this.labelLayoutWidth = 0
    this.applyLineScale(this.pixelScale.value) // 画素密度を下げている最中に作り直したときも、線の濃さを合わせる
    if (this.compare?.now === 0) this.compare.stale = true
  }

  /** 枠を作り直す間、使い回せる 3D の数字（文字・字体・色ごと） */
  private spareLabels = new Map<string, TextLabel[]>()

  /** 今の 3D の数字を、使い回しに回す（clearFrame が捨てないよう、labels から外す） */
  private takeSpares() {
    const out = new Map<string, TextLabel[]>()
    for (const l of this.labels) {
      if (l.key === undefined) continue
      const list = out.get(l.key)
      if (list) list.push(l)
      else out.set(l.key, [l])
    }
    this.labels = this.labels.filter((l) => l.key === undefined)
    return out
  }

  /** 3D の数字: 使い回せるものがあれば位置だけ変え、無ければ作る */
  private frameLabel(text: string, font: string, color: string, pos: THREE.Vector3): TextLabel {
    const key = `${font}|${color}|${text}`
    const old = this.spareLabels.get(key)?.pop()
    if (!old) return Object.assign(makeLabel(text, font, color, pos), { key })
    old.anchor = pos
    old.sprite.position.copy(pos)
    old.sprite.visible = true
    old.nudgeX = 0
    old.placement = null
    return old
  }

  /** 数字を捨てる（材質は次に描いた後で捨てる。retired） */
  private disposeLabel(l: TextLabel) {
    l.sprite.material.map?.dispose()
    this.retired.push(l.sprite.material)
  }

  /**
   * 枠の線と数字を片付ける。材質は次に描いた後で捨てる（retired。シェーダーを組み立て直さないように）。
   * dropCache が偽なら、2D の数字は捨てずに残す（使い回す）
   */
  private clearFrame(dropCache: boolean) {
    this.frame.traverse((o) => {
      if (o instanceof THREE.LineSegments || o instanceof THREE.Mesh) {
        o.geometry.dispose()
        this.retired.push(o.material as THREE.Material)
      }
    })
    const cached = new Set(Array.from(this.flatLabelCache.values(), (e) => e.label))
    for (const l of this.labels) if (!cached.has(l)) this.disposeLabel(l)
    if (dropCache) {
      for (const l of cached) this.disposeLabel(l)
      this.flatLabelCache.clear()
      this.flatLabels = []
      this.flatFrame = null
    }
    this.labels = []
    this.frame.clear()
  }

  /**
   * 2D で画面に映っている長方形（平面の座標）。注視点・距離・視野角・縦横比から。
   * スマホでシートの下に隠れた所（bottomInset）は入れない（見えている所。注視点はその真ん中に映る。文書 24 の ML1）
   */
  private flatViewRect(): Rect {
    const t = this.controls.target
    const halfH = (flatViewHeight(this.camera.position.distanceTo(t), this.camera.fov) / 2) * (this.viewH > 0 ? this.shownH() / this.viewH : 1)
    return visibleRect(t.x, t.y, halfH, this.shownAspect())
  }

  /** 2D でキャンバス全体に映っている長方形（隠れた所も含む。方眼の線を引く範囲） */
  private flatCanvasRect(): Rect {
    const v = this.flatViewRect()
    const shown = this.shownH()
    if (!(shown > 0) || shown === this.viewH) return v
    return { ...v, y0: v.y1 - ((v.y1 - v.y0) * this.viewH) / shown }
  }

  /**
   * 2D で画面に映っている長方形を、図形の座標（長さで開く倍率で割った座標の値。SL13）で。倍率 1 なら flatViewRect と同じ。
   * App に知らせる画面の範囲（計算する範囲・保存する画面）はこちら
   */
  private coordViewRect(): Rect {
    const v = this.flatViewRect()
    const [su, sv] = this.worldScale()
    if (su === 1 && sv === 1) return v
    // 上下を反転した図（sv < 0）では、画面の下の端が奥の大きいほう
    const a = v.y0 / sv
    const b = v.y1 / sv
    return { x0: v.x0 / su, x1: v.x1 / su, y0: Math.min(a, b), y1: Math.max(a, b) }
  }

  // ---- 長さで開く（文書 10 の SL13・D24）----

  /** 2D の図形の横・奥の倍率（長さで開く。1, 1 なら今までと同じ） */
  private flatScale: [number, number] = [1, 1]
  /** 座標面を長さで開く倍率だけ（1, 1 なら開いていない）。flatScale は、開いていればこれ、いなければ縦の倍率 aspectY */
  private unrollScale: [number, number] = [1, 1]
  /**
   * 利用者が決めた縦の倍率（文書 25 の FV23a。縦の 1 目盛りが横の何倍の長さに映るか）。長さで開いた座標面では使わない
   * （2 つの倍率を掛けない）。3D では使わない（値は持ったまま、2D に戻ると効く）
   */
  private aspectY = 1
  /**
   * 2D の図形の奥（画面の縦）を上下に反転するか（座標面の地図で、奥の座標が上から下へ増える。球座標の θ: 北極 θ = 0 を上に。
   * flatCoord.ts の surfaceFlip）。図形の座標はそのままで、世界の座標の奥が −倍になる。目盛りの数字は反転を戻した値
   */
  private flatFlip = false

  /** 図形の座標（root の中）→ 世界の座標の倍率（横, 奥）。長さで開く倍率と上下の反転。3D・ふつうの 2D では 1, 1 */
  private worldScale(): [number, number] {
    const [hu, hv] = this.flatScale
    return [hu, this.flatFlip ? -hv : hv]
  }

  /** 図形の座標の点 p を、世界の座標にする（p を書き換えて返す。root は倍率だけで、回転・ずらしは無い） */
  private toWorld(p: THREE.Vector3): THREE.Vector3 {
    const [su, sv] = this.worldScale()
    return p.set(p.x * su, p.y * sv, p.z)
  }

  /** 世界の座標の点 p を、図形の座標にする（p を書き換えて返す。押した点・カーソルの下の点を App に渡すとき） */
  private fromWorld(p: THREE.Vector3): THREE.Vector3 {
    const [su, sv] = this.worldScale()
    return p.set(p.x / su, p.y / sv, p.z)
  }

  /**
   * 2D の図形の親（root）を横 hu 倍・奥 hv 倍に表示する（座標面の「長さで開く」。毎コマ呼んでよい）。目盛り・方眼は倍率を掛けた長さになり、
   * 画素 → 座標の 1 次式・計算する範囲・App に知らせる画面の範囲は倍率で割った座標の値のまま。1, 1 で今と同じ。3D では使わない。
   * flip が真なら、奥を上下に反転して表示する（奥の座標が画面の上から下へ増える。目盛りの数字・押した点の座標は反転しない座標の値）
   */
  setFlatScale(hu: number, hv: number, flip = false) {
    const ok = (v: number) => Number.isFinite(v) && v > 0
    this.unrollScale = this.flat && ok(hu) && ok(hv) ? [hu, hv] : [1, 1]
    this.applyFlatScale(this.flat && flip)
  }

  /** 縦の倍率（文書 25 の FV23a）。画面の中心の座標と横の幅は保つ。毎コマ呼んでよい */
  setAspect(a: number) {
    const v = Number.isFinite(a) && a > 0 ? a : 1
    if (v === this.aspectY) return
    this.aspectY = v
    if (!this.flat) return
    const before = this.worldScale()[1]
    this.applyFlatScale(this.flatFlip)
    const k = this.worldScale()[1] / before
    if (k === 1) return
    const t = this.controls.target
    this.camera.position.y += t.y * (k - 1)
    t.y *= k
    this.camera.lookAt(t)
    this.updateClipRange()
    this.viewJump()
  }

  /**
   * 2D の対数の軸（文書 25 の FV23b。横・縦）。図形・方眼・計算する範囲の座標は log₁₀ の値（図形の座標）、
   * App と受け渡す点（押した点・取っ手・注目する点・なぞった点）は本当の値
   */
  private logs: LogAxes = LINEAR
  setLogs(l: LogAxes) {
    const next: LogAxes = this.flat ? [l[0], l[1]] : LINEAR
    if (sameLog(next, this.logs)) return
    this.logs = next
    // 前の軸の数字・印を捨てる
    this.flatFrame = null
    this.showPick(null)
    this.dirty = true
  }

  /** 本当の値の点 → 図形の座標（横・縦） */
  private put(p: readonly number[]): [number, number] {
    return anyLog(this.logs) ? toLog(p, this.logs) : [p[0], p[1]]
  }

  /** 対数の軸の拡大縮小の限度: 縮小は 60 桁まで（その先は、どの数も 64 ビットの端に近い） */
  private logZoomLimits(r: Rect, px: number): { minWidth: number; maxWidth: number } {
    const { minWidth, maxWidth } = zoomLimits(r, px)
    const across = this.logs[0] ? 60 : Infinity
    const up = this.logs[1] ? (60 * this.tickScale() * (r.x1 - r.x0)) / (r.y1 - r.y0) : Infinity
    return { minWidth, maxWidth: Math.min(maxWidth, across, up) }
  }

  /** 縦の目盛りの値 → 世界の座標の倍率（利用者の縦の倍率。長さで開いた図の目盛りは、倍率を掛けた長さなので 1） */
  private tickScale(): number {
    const [hu, hv] = this.unrollScale
    return this.flat && hu === 1 && hv === 1 ? this.aspectY : 1
  }

  /** 開く倍率・縦の倍率・反転を、図形の親に入れる */
  private applyFlatScale(f: boolean) {
    const [uu, uv] = this.unrollScale
    const s: [number, number] = [uu, this.flat && uu === 1 && uv === 1 ? this.aspectY : uv]
    if (s[0] === this.flatScale[0] && s[1] === this.flatScale[1] && f === this.flatFlip) return
    const flipped = f !== this.flatFlip
    this.flatScale = s
    this.flatFlip = f
    this.root.scale.set(s[0], f ? -s[1] : s[1], 1)
    this.marks.scale.copy(this.root.scale)
    if (flipped) {
      // 目盛りの数字（反転した値）を作り直す
      this.flatFrame = null
      // 視点も世界の座標の奥で折り返す: 同じ図形の範囲が画面に映ったままにする（3D から戻ったときなど、反転する前の視点で合わせた後に呼ばれる）
      const t = this.controls.target
      t.y = -t.y
      this.camera.position.y = -this.camera.position.y
      this.camera.lookAt(t)
      this.updateClipRange()
    }
    const d = this.planeRect()
    if (d) this.placeSidePlanes(d)
    this.placeBoxOutline()
    this.dirty = true
  }

  /** 今の長さで開く倍率（縦の倍率は入れない） */
  flatScaleNow(): [number, number] {
    return [...this.unrollScale]
  }

  /** 今の図に効いている縦の倍率（長さで開いた座標面・3D では 1） */
  aspectNow(): number {
    return this.tickScale()
  }

  /**
   * 横の範囲 [x0, x1] に入る図形の縦の範囲（「合わせる」ボタン。文書 25 の FV23a）。見えている行の頂点から。無ければ null。
   * 極のように一部の点だけが遠くへ飛ぶ図形では、端の 2 % を除いた範囲
   */
  heightOfPlots(x0: number, x1: number): [number, number] | null {
    const ys: number[] = []
    const p = new THREE.Vector3()
    this.root.updateMatrixWorld()
    const inv = this.root.matrixWorld.clone().invert()
    for (const [id, plot] of this.plots) {
      if (!mainPlotVisible(plot, this.styles.get(id))) continue
      const top: THREE.Object3D = plot.kind === 'surface' ? plot.group : plot.line
      top.traverse((o) => {
        const geo = (o as THREE.Mesh).geometry as THREE.BufferGeometry | undefined
        if (!geo || !o.visible) return
        // 太い線（LineSegmentsGeometry）は、両端の点が instanceStart・instanceEnd にある
        const at = ['instanceStart', 'instanceEnd'].map((n) => geo.getAttribute(n)).filter(Boolean)
        const attrs = at.length ? at : [geo.getAttribute('position')].filter(Boolean)
        const m = inv.clone().multiply(o.matrixWorld)
        for (const a of attrs) {
          const every = Math.max(1, Math.floor(a.count / 20000))
          for (let k = 0; k < a.count; k += every) {
            p.fromBufferAttribute(a as THREE.BufferAttribute, k).applyMatrix4(m)
            if (p.x >= x0 && p.x <= x1 && Number.isFinite(p.y)) ys.push(p.y)
          }
        }
      })
    }
    // 分野ごとの見方の絵
    this.scenes.eachPoint((x, y) => {
      if (x >= x0 && x <= x1 && Number.isFinite(y)) ys.push(y)
    })
    if (!ys.length) return null
    ys.sort((a, b) => a - b)
    const q = (t: number) => ys[Math.min(ys.length - 1, Math.max(0, Math.round(t * (ys.length - 1))))]
    const [lo, hi] = [ys[0], ys[ys.length - 1]]
    const [a, b] = [q(0.02), q(0.98)]
    return hi - lo > 4 * (b - a) && b > a ? [a, b] : [lo, hi]
  }

  /** 奥を上下に反転して表示しているか（確かめる用） */
  flatFlipNow(): boolean {
    return this.flatFlip
  }

  // ---- 画面の範囲で計算し直す（文書 10 の VW2）----

  /** 画面の範囲を知らせる道が使えるか（2D・`?view2d=1`・描く所の大きさが分かっている） */
  private watchingView(): boolean {
    return this.flat && this.view2dCompute && this.onViewRect !== null && this.viewW > 0 && this.viewH > 0
  }

  /** 毎コマ: 2D の画面の範囲が変わった・止まったら onViewRect を呼ぶ */
  private watchView() {
    if (!this.watchingView()) return
    const held = this.sheetDragging || this.interacting || this.wheelPending !== 0
    const r = this.viewWatch.update(this.coordViewRect(), this.viewW, held, performance.now())
    // 止まった: 慣性の残り（1 コマ 0.01 画素より小さい動きが続く。合わせて 0.1 画素ほど）を止める。
    // 知らせた画面が最後の画面になり、保存した画面（VW4）・計算する範囲がずれない
    if (r && !r.moving) this.stopInertia()
    if (r) this.onViewRect?.(r.view, r.moving, false)
  }

  /** 視点が跳んだ（⟲・2D への切り替え・表示範囲を変えた）: 止まった画面として、その場で知らせる（後から届く依頼に間に合うように） */
  private viewJump() {
    if (!this.watchingView()) return
    const r = this.viewWatch.jump(this.coordViewRect())
    this.onViewRect?.(r.view, r.moving, true)
  }

  /** 計算する範囲を捨てたが視点は動かしていない: 今の画面を、止まった画面としてその場で知らせ直す（動かないと知らせが来ず、設定の箱だけで計算してしまう） */
  tellView() {
    if (!this.watchingView()) return
    const r = this.viewWatch.jump(this.coordViewRect())
    this.onViewRect?.(r.view, r.moving, false)
  }

  /** 表示範囲の外を切る横・奥の平面と、画素ごとに描く四角形を置く長方形（2D で計算する範囲があればそれ、無ければ設定の表示範囲） */
  private planeRect(): { xmin: number; xmax: number; ymin: number; ymax: number } | null {
    const r = this.flat && this.view2dCompute ? this.flatCompute : null
    return r ? { xmin: r.x0, xmax: r.x1, ymin: r.y0, ymax: r.y1 } : this.domain
  }

  /**
   * 切る平面の横・奥の 4 枚を長方形 d に合わせる（平面はそのまま、位置だけを変える。材質の作り直しは要らない）。
   * ほんの少し（範囲の 1e-5 倍）外に置く: ちょうど端の高さにある平らな面が、切る面と重なって砂嵐のような模様になるため
   */
  /** 切る平面の位置。世界と一緒に回る箱（ndFrame）では、図が届く前に切ってあるので、画面の箱では切らない */
  private placeBoxPlanes() {
    const d = this.domain
    if (!d) return
    // 横・奥は、2D で画面に合わせて計算する範囲があれば、その範囲（VW2）
    this.placeSidePlanes(this.planeRect() ?? d)
    const ez = (d.zmax - d.zmin) * 1e-5
    if (this.boxPlanes[4]) this.boxPlanes[4].constant = -d.zmin + ez
    if (this.boxPlanes[5]) this.boxPlanes[5].constant = d.zmax + ez
    if (this.ndFrame && !this.ndFrame.fixed && !this.flat) for (const p of this.boxPlanes) p.constant = 1e9
  }

  private placeSidePlanes(d: { xmin: number; xmax: number; ymin: number; ymax: number }) {
    const ex = (d.xmax - d.xmin) * 1e-5
    const ey = (d.ymax - d.ymin) * 1e-5
    const [a, b, c, e] = this.boxPlanes
    // 切る平面は画面（世界）の座標: 長さで開く倍率を掛ける（SL13。倍率 1 なら今まで）
    const [hu, hv] = this.flatScale
    // 上下を反転した図では、世界の座標の奥の下の端が ymax（倍率が負）
    const sv = this.worldScale()[1]
    const lo = Math.min(d.ymin * sv, d.ymax * sv)
    const hi = Math.max(d.ymin * sv, d.ymax * sv)
    a?.set(new THREE.Vector3(1, 0, 0), (-d.xmin + ex) * hu)
    b?.set(new THREE.Vector3(-1, 0, 0), (d.xmax + ex) * hu)
    c?.set(new THREE.Vector3(0, 1, 0), -lo + ey * hv)
    e?.set(new THREE.Vector3(0, -1, 0), hi + ey * hv)
  }

  /**
   * 2D で計算する範囲 R を設定する（App が画面の範囲から決める。VW2）。切る平面の横・奥の 4 枚と、画素ごとに描く四角形を R に置き直す
   * （画素ごとの式は計算し直さず、自動の判定も測り直さない）。届いた結果が古い R のものでも、そのまま描く（次の結果で置き換わる）。null で設定の表示範囲に戻す
   */
  setFlatCompute(r: Rect | null) {
    this.flatCompute = r ? { ...r } : null
    if (!this.flat || !this.view2dCompute) return
    const d = this.planeRect()
    if (!d) return
    this.placeSidePlanes(d)
    const key = `${d.xmin},${d.xmax},${d.ymin},${d.ymax}`
    for (const g of [...this.gpu2d.values(), ...this.fractals.values()]) {
      if (g.key === key) continue
      setGpu2dRect(g.mesh, d)
      g.key = key
    }
    this.dirty = true
  }

  /** 2D の切り口の平面の位置（文書 10 の SL2。画素ごとの層の uPos。切り口でなければ 0） */
  private flatPos = 0
  /** 値の塗りの断面の位置（SL4。値の塗りは投影でも断面の値なので、切り口でなくても今の位置。2.4） */
  private paintPos = 0

  /** 式ごとの、今の斜めの断面の傾き（文書 10 の SL10。無ければ傾きなし）。画素ごとの層の 1 次式をこれに直す */
  private tiltFrames = new Map<number, TiltFrame>()

  /**
   * 層の 1 次式 uPA・uPb を、届いた 1 次式（base）を今の傾きに直したものにする（表示していない座標の足し分は入れない。
   * 呼んだ後に resetGpuHidden か、足し分を足し直す）
   */
  private applyTiltAffine(id: number, g: Gpu2dLayer) {
    if (g.base.length === 0) return
    const to = this.tiltFrames.get(id) ?? null
    const a = g.frame || to ? retiltAffine(g.base, g.frame, to) : g.base
    const u = g.mat.uniforms as Gpu2dUniforms
    const n = Math.floor(a.length / 4)
    u.uPA.value = Array.from({ length: n }, (_, k) => new THREE.Vector3(a[4 * k], a[4 * k + 1], a[4 * k + 2]))
    u.uPb.value = Array.from({ length: n }, (_, k) => a[4 * k + 3])
  }

  /** 式 id の今の傾き（依頼を作るとき。同じ傾きで作った返事は直さずに使う） */
  setTiltFrame(id: number, frame: TiltFrame | null) {
    if (frame) this.tiltFrames.set(id, frame)
    else this.tiltFrames.delete(id)
  }

  /**
   * 斜めの断面の傾きを変える（文書 10 の SL10 の 4。道 1）: 画素ごとの層の 1 次式を、依頼を待たずに画面で直す（GLSL は作り直さない）。
   * frames は式ごとの今の傾き（null は傾きなし）。戻り値: 今の層だけで新しい傾きの絵を描ける式（1 次式があり、出ている層）
   */
  setFlatTilt(frames: Map<number, TiltFrame | null>): Set<number> {
    for (const [id, f] of frames) this.setTiltFrame(id, f)
    const covered = new Set<number>()
    for (const [id, g] of this.gpu2d) {
      if (g.base.length === 0) continue
      this.applyTiltAffine(id, g)
      const pb = (g.mat.uniforms as Gpu2dUniforms).uPb.value as number[]
      for (let k = 0; k < g.dims && k < pb.length; k++) pb[k] += g.shift[k] ?? 0
      if (this.flat && g.ready && !g.deciding) covered.add(id)
    }
    this.dirty = true
    return covered
  }

  /**
   * 2D の切り口の平面の位置を c にする（SL2 の速い道）。画素ごとに描いている式は、uniform を変えるだけで次のコマから新しい位置の絵になる
   * （GLSL は位置によらない。計算担当に頼まない）。メッシュで描いている式は、App が頼み直す。
   * paint は値の塗りの層の位置（SL4。投影では c は 0 のまま、paint は今の位置。省けば c）
   */
  setFlatPos(c: number, paint = c) {
    const v = Number.isFinite(c) ? c : 0
    const w = Number.isFinite(paint) ? paint : 0
    if (v === this.flatPos && w === this.paintPos) return
    this.flatPos = v
    this.paintPos = w
    for (const g of this.gpu2d.values()) (g.mat.uniforms as Gpu2dUniforms).uPos.value = g.value ? w : v
    for (const l of this.volumes.values()) l.u.uPos.value = w
    for (const l of this.flowStacks.values()) setFlowStackPos(l.mat, v)
    this.dirty = true
  }

  // ---- 流れの絵の断面の積み重ねの層（文書 10 の SL9）----

  /**
   * 式 id の断面の積み重ねを置く・差し替える（null で捨てる）。2D 表示だけ。層は出さないまま置き、出すかは showFlowStack で決める
   * （差し替え（次の段）のときは今の出し方のまま。色の範囲は最初の段のまま）。key は App の鍵（確かめる用）
   */
  setFlowStack(id: number, s: FlowStackData | null, key = '') {
    const old = this.flowStacks.get(id)
    if (!s || !this.flat) {
      if (old) this.removeFlowStack(id)
      return
    }
    const tex = flowStackTexture(s, this.renderer.extensions.has('OES_texture_float_linear'))
    if (old && old.key === key && old.data.kind === s.kind) {
      old.tex.dispose()
      old.tex = tex
      const u = old.mat.uniforms
      u.uStack.value = tex
      u.uSlices.value = s.n
      u.uZ.value.set(s.z0, s.z1)
      if (old.data.rect.some((v, k) => v !== s.rect[k])) {
        old.mesh.geometry.dispose()
        old.mesh.geometry = rasterMesh(old.mat, s.rect).geometry
      }
      old.data = s
      this.dirty = true
      return
    }
    if (old) this.removeFlowStack(id)
    const mat = flowStackMaterial(s, tex, this.flatPos)
    const mesh = rasterMesh(mat, s.rect)
    mesh.visible = false
    const layer = { mesh, mat, tex, data: s, sample: stackSample(s), defaults: new Map<string, RasterOptions>(), key, shown: false, ready: false }
    this.flowStacks.set(id, layer)
    this.root.add(mesh)
    // 色の範囲: 積み重ねと正確な 1 枚の層の両方を、積み重ねの範囲にする
    this.applyRasterOptions(mat, layer.sample, this.styles.get(id))
    const r = this.rasters.get(id)
    if (r) this.applyRasterOptions(r.mat, r.info, this.styles.get(id), id)
    const done = () => {
      if (this.flowStacks.get(id) !== layer) return
      layer.ready = true
      this.styleFlowStack(id)
    }
    // 組み立てる間だけ見えるようにする（three.js は見えない物を組み立てない）
    mesh.visible = true
    this.compileAsync(mesh, false).then(done, done)
    mesh.visible = false
  }

  /** 式 id の積み重ねの層を出す・隠す（出している間は画像の層を隠す） */
  showFlowStack(id: number, on: boolean) {
    const l = this.flowStacks.get(id)
    if (!l || l.shown === on) return
    l.shown = on
    this.styleFlowStack(id)
  }

  /** 積み重ねの層を出しているか（確かめる用にも使う） */
  flowStackShown(id: number): boolean {
    const l = this.flowStacks.get(id)
    return !!l && l.shown && l.ready && l.mesh.visible
  }

  /** 積み重ねの色の範囲を決めた画素（App の色の帯の目盛り。無ければ undefined） */
  flowStackSample(id: number): RasterInfo | undefined {
    return this.flowStacks.get(id)?.sample
  }

  /** 積み重ねの層の、式ごとの [断面の数, 画素, バイト数, 出しているか]（確かめる用。?framestats） */
  flowStackStats(): Record<number, { n: number; w: number; h: number; bytes: number; shown: boolean; key: string }> {
    const out: Record<number, { n: number; w: number; h: number; bytes: number; shown: boolean; key: string }> = {}
    for (const [id, l] of this.flowStacks) out[id] = { n: l.data.n, w: l.data.w, h: l.data.h, bytes: l.data.data.length * 4, shown: this.flowStackShown(id), key: l.key }
    return out
  }

  /** 積み重ねの層と画像の層の出し方（式を隠していれば両方隠す。積み重ねを出す間は画像の層を隠す） */
  private styleFlowStack(id: number) {
    const visible = this.styles.get(id)?.visible !== false
    const l = this.flowStacks.get(id)
    const stack = !!l && l.shown && l.ready
    if (l) l.mesh.visible = stack && visible
    const r = this.rasters.get(id)
    if (r) r.mesh.visible = visible && !stack
    this.dirty = true
  }

  private removeFlowStack(id: number) {
    const l = this.flowStacks.get(id)
    if (!l) return
    this.root.remove(l.mesh)
    l.mesh.geometry.dispose()
    l.mat.dispose()
    l.tex.dispose()
    this.flowStacks.delete(id)
    // 画像の層を出し、色の範囲を自分の画像のものに戻す
    const r = this.rasters.get(id)
    if (r) this.applyRasterOptions(r.mat, r.info, this.styles.get(id), id)
    this.styleFlowStack(id)
  }

  // ---- ためた格子の層（文書 10 の SL5。道 3）----

  /**
   * 式 id のためた格子を置く・差し替える（null で捨てる）。2D 表示だけ。層は出さないまま置き、出すかは showSliceVolume で決める
   * （差し替えのときは今の出し方のまま）。key は App の鍵（確かめる用）
   */
  setSliceVolume(id: number, v: SliceVolumeData | null, key = '') {
    const old = this.volumes.get(id)
    if (!v || !this.flat) {
      if (old) this.removeVolume(id)
      return
    }
    const tex = sliceVolumeTexture(v)
    const rect = volumeRect(v.box, this.volumePlane)
    if (old) {
      old.tex.dispose()
      old.tex = tex
      old.data = v
      old.key = key
      setSliceVolumeUniforms(old.u, v, tex, this.volumePlane)
      old.mesh.geometry.dispose()
      old.mesh.geometry = sliceVolumeQuad(rect)
      this.dirty = true
      return
    }
    const u = sliceVolumeUniforms()
    setSliceVolumeUniforms(u, v, tex, this.volumePlane)
    u.uPos.value = this.paintPos
    const mesh = sliceVolumeMesh(new THREE.MeshStandardMaterial(), u, rect)
    mesh.visible = false
    const layer: SliceVolumeLayer = { mesh, mat: mesh.material as THREE.MeshStandardMaterial, u, tex, grid: null, data: v, key, shown: false, ready: false }
    this.volumes.set(id, layer)
    this.root.add(mesh)
    const st = this.styles.get(id)
    if (st) this.styleVolume(id, st)
  }

  /** 格子の層の材質を、式のメッシュの格子線の uniform で作り直す（初めて・式のメッシュを作り直したとき）。組み立ては裏で行い、終わるまで出さない */
  private rebuildVolumeMaterial(id: number, l: SliceVolumeLayer, grid: GridUniforms) {
    l.mat.dispose()
    l.grid = grid
    l.ready = false
    l.mat = sliceVolumeMaterial(grid, l.u)
    l.mesh.material = l.mat
    // 組み立てる間は、式のメッシュの塗り（古い位置の絵でも）を出しておく
    const st0 = this.styles.get(id)
    if (st0) this.styleGpu2d(id, st0)
    const done = () => {
      if (this.volumes.get(id) !== l || l.grid !== grid) return
      l.ready = true
      const st = this.styles.get(id)
      if (st) {
        this.styleGpu2d(id, st)
        this.styleVolume(id, st)
      }
      this.dirty = true
    }
    // 組み立てる間だけ見えるようにする（three.js は見えない物を組み立てない）。画面には出さない（ready まで styleVolume が隠す）
    const was = l.mesh.visible
    l.mesh.visible = true
    this.compileAsync(l.mesh).then(done, done)
    l.mesh.visible = was
  }

  /** 式 id のためた格子の層を出す・隠す（出している間はメッシュの塗りを隠す） */
  showSliceVolume(id: number, on: boolean) {
    const l = this.volumes.get(id)
    if (!l || l.shown === on) return
    l.shown = on
    const st = this.styles.get(id)
    if (st) {
      this.styleGpu2d(id, st)
      this.styleVolume(id, st)
    }
    this.dirty = true
  }

  /** ためた格子の層を出しているか（確かめる用にも使う） */
  sliceVolumeShown(id: number): boolean {
    const l = this.volumes.get(id)
    return !!l && l.shown && l.ready && l.mesh.visible
  }

  /** ためた格子の層の平面（xy・yz・zx）を変える（テクスチャの軸との対応と、貼る長方形） */
  setSliceVolumePlane(plane: Plane) {
    if (plane === this.volumePlane) return
    this.volumePlane = plane
    for (const l of this.volumes.values()) {
      setSliceVolumePlane(l.u, plane)
      l.mesh.geometry.dispose()
      l.mesh.geometry = sliceVolumeQuad(volumeRect(l.data.box, plane))
    }
    this.dirty = true
  }

  /** ためた格子の層の、式ごとの [1 辺の点の数, チャンネルの数, バイト数, 出しているか]（確かめる用。?framestats） */
  sliceVolumeStats(): Record<number, { n: number; channels: number; bytes: number; shown: boolean; key: string }> {
    const out: Record<number, { n: number; channels: number; bytes: number; shown: boolean; key: string }> = {}
    for (const [id, l] of this.volumes) out[id] = { n: l.data.n, channels: l.data.channels, bytes: volumeBytes(l.data.n, l.data.channels), shown: this.sliceVolumeShown(id), key: l.key }
    return out
  }

  private removeVolume(id: number) {
    const l = this.volumes.get(id)
    if (!l) return
    this.root.remove(l.mesh)
    l.mesh.geometry.dispose()
    l.mat.dispose()
    l.tex.dispose()
    this.volumes.delete(id)
    const st = this.styles.get(id)
    if (st && l.shown) this.styleGpu2d(id, st)
    this.dirty = true
  }

  /**
   * ためた格子の層の見た目: 式のメッシュの塗りと同じ（格子線・色の範囲・色の段の uniform は同じもの。色・不透明かは材質から写す）。
   * 式のメッシュが無い（面でない）間は出さない
   */
  private styleVolume(id: number, style: PlotStyle) {
    const l = this.volumes.get(id)
    if (!l) return
    const p = this.plots.get(id)
    if (!p || p.kind !== 'surface') {
      l.mesh.visible = false
      return
    }
    if (l.grid !== p.grid) this.rebuildVolumeMaterial(id, l, p.grid)
    const src = (p.group.children[0] as THREE.Mesh).material as THREE.MeshStandardMaterial
    l.mat.color.copy(src.color)
    l.mat.emissive.copy(src.emissive)
    l.mat.opacity = src.opacity
    l.mat.depthWrite = src.depthWrite
    if (l.mat.transparent !== src.transparent) {
      l.mat.transparent = src.transparent
      l.mat.needsUpdate = true
    }
    l.mesh.visible = l.shown && l.ready && mainPlotVisible(p, style)
    this.dirty = true
  }

  // ---- どこの断面かの小さな 3D の図（文書 10 の SL7）----

  /** 隅の図の色（明るい・暗い背景） */
  private insetTheme() {
    return { background: this.theme.background, box: this.theme.box, text: this.theme.text }
  }

  private ensureInset(): SliceInset {
    if (!this.inset) {
      this.inset = new SliceInset()
      this.inset.setTheme(this.insetTheme())
    }
    return this.inset
  }

  /** 隅の図を出すか（2D で断面を見ていて、畳んでいないとき）と大きさ（CSS px）。3D 表示では出さない */
  setSliceInset(show: boolean, size: number) {
    if (show === this.insetShown && size === this.insetPx) return
    this.insetShown = show
    this.insetPx = size
    if (show) this.ensureInset()
    this.dirty = true
  }

  /** 隅の図の箱（設定の箱。巡回させない）と座標の名前（横, 奥, 縦）。変わったときだけ作り直す */
  setInsetBox(box: Domain, names: [string, string, string]) {
    const key = JSON.stringify([box, names])
    if (key === this.insetBoxKey) return
    this.insetBoxKey = key
    this.ensureInset().setBox(box, names)
    if (this.insetShown) this.dirty = true
  }

  /** 隅の図の面（設定の座標 plane = pos の平面）。面の行列だけを変える（毎コマ呼んでよい） */
  setInsetPlane(plane: InsetPlane, pos: number, poly: V3[] | null = null) {
    if (this.ensureInset().setPlane(plane, pos, false, poly) && this.insetShown) this.dirty = true
  }

  /** 隅の図の座標面の曲面（文書 10 の SL13・D25。null で平面に戻す）。位置は setInsetPlane の pos */
  setInsetSurface(layers: Float32Array | null, lo: number, hi: number) {
    if (!this.inset && !layers) return
    this.ensureInset().setSurfaceLayers(layers, lo, hi)
    if (this.insetShown) this.dirty = true
  }

  /** 隅の図の、式 id の粗い形（3D の粗いメッシュ。null で消す） */
  setInsetShape(id: number, mesh: MeshData | null, color: string) {
    if (!this.inset && !mesh) return
    this.ensureInset().setShape(id, mesh, color)
    if (this.insetShown) this.dirty = true
  }

  /** 隅の図の粗い形の色だけを変える */
  setInsetShapeColor(id: number, color: string) {
    this.inset?.setShapeColor(id, color)
    if (this.insetShown) this.dirty = true
  }

  /** 隅の図の状態（確かめる用。?framestats の __inset）: 出ているか・面の 4 隅（図の座標）・粗い形のある式・描画の時間 */
  insetStats() {
    const t = [...this.insetTimes].sort((a, b) => a - b)
    const q = (p: number) => (t.length ? t[Math.min(t.length - 1, Math.floor(p * t.length))] : null)
    return {
      shown: this.flat && this.insetShown,
      size: this.insetPx,
      corners: this.inset?.planeWorldCorners() ?? null,
      surface: ((p) => (p ? Array.from(p) : null))(this.inset?.surfacePoints() ?? null),
      shapes: this.inset?.shapeIds() ?? [],
      frames: t.length,
      median: q(0.5),
      p95: q(0.95),
      outline: !!this.boxOutline?.visible,
    }
  }

  // ---- マンデルブロ集合の点 c のジュリア集合の小窓（文書 3 の F4。juliaWindow.ts）----

  /** 小窓（初めて出すときに作る） */
  private juliaWin: JuliaWindow | null = null
  /** App が決めた小窓: 式の番号・固定した c（null ならカーソルに追従）・大きさと右下からの位置（CSS px） */
  private juliaSpec: { id: number; fixed: [number, number] | null; w: number; h: number; right: number; bottom: number } | null = null
  /** カーソルに追従している c（固定していないとき）と、小窓の表示範囲 */
  private juliaHoverC: [number, number] = [...JULIA_START_C]
  private juliaView: JuliaView = { ...JULIA_DEFAULT_VIEW }
  /** 最後のコマで小窓を描いたか・小窓を描いた CPU の時間（ms。直近 120 コマ。確かめる用） */
  private juliaDrawn = false
  private juliaTimes: number[] = []
  /** カーソルに追従して c が変わったとき（App が小窓の上の値を書き直す） */
  onJuliaC: ((c: [number, number]) => void) | null = null

  /** 小窓を出す（null で消す）。3D 表示では描かない。c だけ・位置だけの変更は uniform と描き直しだけ */
  setJuliaWindow(spec: { id: number; fixed: [number, number] | null; w: number; h: number; right: number; bottom: number } | null) {
    const old = this.juliaSpec
    if (JSON.stringify(old) === JSON.stringify(spec)) return
    if (spec && old && old.id !== spec.id) this.juliaView = { ...JULIA_DEFAULT_VIEW }
    this.juliaSpec = spec ? { ...spec, fixed: spec.fixed ? [spec.fixed[0], spec.fixed[1]] : null } : null
    // 固定をやめたら、固定していた点から追従を始める
    if (old?.fixed && spec && !spec.fixed) this.juliaHoverC = [old.fixed[0], old.fixed[1]]
    this.syncJulia()
    this.dirty = true
  }

  /** 小窓の材質を、元の行の図の GLSL に合わせる（GLSL が変わったときだけ作り直す。c・スライダー・N では作り直さない） */
  private syncJulia() {
    const s = this.juliaSpec
    const layer = s ? this.fractals.get(s.id) : undefined
    if (!s || !layer || !layer.glsl || layer.kind) return
    const win = (this.juliaWin ??= new JuliaWindow())
    const info = { glsl: layer.glsl, maxIter: 0, radius: 256, degree: 2, params: [], values: [] }
    const built = win.setSource(info, (obj, camera, scene) => this.renderer.compileAsync(obj, camera, scene).finally(() => (this.dirty = true)), layer.paint ?? false)
    if (built) this.fractalBuilds++
  }

  /** 小窓の中のホイール: factor > 1 で縮小、(fx, fy) はカーソルの位置の小窓の中の割合（左下が (0, 0)） */
  zoomJulia(factor: number, fx: number, fy: number) {
    const s = this.juliaSpec
    if (!s) return
    this.juliaView = zoomJuliaView(this.juliaView, factor, fx, fy, s.w, s.h)
    this.dirty = true
  }

  /** 小窓の表示範囲を既定（[−2, 2] × [−1.5, 1.5]）に戻す */
  resetJuliaView() {
    this.juliaView = { ...JULIA_DEFAULT_VIEW }
    this.dirty = true
  }

  /** 今の小窓の c（固定していればその点） */
  private juliaC(): [number, number] {
    return this.juliaSpec?.fixed ?? this.juliaHoverC
  }

  // ---- パラメータの平面の点の追従（文書 18 の PP2）----
  //
  // 2D で、ボタンを押していないマウスが図の上を動いた所（setupJuliaHover と同じ条件: マウス・ボタンを押していない・2D・なぞり描き中でない。
  // 取っ手をつかんでいる間も知らせない）を onFlatHover で、平面を押した所を onFlatPress で知らせる。App が小窓を出している間だけつなぐ

  /** マウスが平面の上を動いた（p はカーソルの下の点、pixel は 1 画素の長さ、span は表示範囲の幅。1 コマに 1 回、最後の位置） */
  onFlatHover: ((p: Vec3, pixel: number, span: number) => void) | null = null
  onZoomPoint: ((point: [number, number]) => boolean) | null = null
  /** 2D で平面を短く押した（ドラッグ・2 本指は除く）。hit は式の点に当たったか（当たったときは続けて onPick も呼ぶ） */
  onFlatPress: ((p: Vec3, pixel: number, span: number, touch: boolean, hit: boolean) => void) | null = null

  private setupFlatHover() {
    const el = this.renderer.domElement
    let at: { x: number; y: number } | null = null
    const send = () => {
      const q = at
      at = null
      if (!q || !this.onFlatHover || !this.flat || this.freehand || this.handleDrag) return
      const p = this.flatPoint(q.x, q.y)
      if (p) this.onFlatHover([p[0], p[1], 0], this.pixelSizeAt([p[0], p[1], 0]), this.viewSpan())
    }
    el.addEventListener('pointermove', (e) => {
      if (!this.onFlatHover || !this.flat || e.pointerType !== 'mouse' || e.buttons !== 0 || this.freehand || this.handleDrag) return
      if (!at) requestAnimationFrame(send)
      at = { x: e.clientX, y: e.clientY }
    })
  }

  /** マウスをマンデルブロ集合の図の上で動かすと、小窓の c が追従する（ボタンを押していないとき・固定していないとき） */
  private setupJuliaHover() {
    const el = this.renderer.domElement
    el.addEventListener('pointermove', (e) => {
      const s = this.juliaSpec
      if (!s || s.fixed || !this.flat || e.pointerType !== 'mouse' || e.buttons !== 0 || this.freehand) return
      const layer = this.fractals.get(s.id)
      if (!layer?.ready || !layer.mesh.visible) return
      const p = this.flatPoint(e.clientX, e.clientY)
      if (!p) return
      const [x0, x1, y0, y1] = layer.key.split(',').map(Number)
      if (p[0] < x0 || p[0] > x1 || p[1] < y0 || p[1] > y1) return
      this.juliaHoverC = p
      this.dirty = true
      this.onJuliaC?.(p)
    })
  }

  /** 小窓を描く（本体を描いた後。3D 表示・元の行の図が出ていないときは描かない） */
  private renderJulia() {
    this.juliaDrawn = false
    const s = this.juliaSpec
    const win = this.juliaWin
    if (!this.flat || !s || !win?.ready) return
    const layer = this.fractals.get(s.id)
    if (!layer?.ready || !layer.mesh.visible || layer.glsl !== win.glsl || (layer.paint ?? false) !== win.paint) return
    const t0 = performance.now()
    // 枠（App の .julia-window）は見えている所の下端から s.bottom。キャンバスの下端からは隠れた分だけ上（文書 24 の ML1）
    win.render(this.renderer, this.viewW - s.w - s.right, s.bottom + this.hiddenH(), s.w, s.h, this.juliaView, this.juliaC(), layer.mat.uniforms as FractalUniforms, this.fractalSamples(), this.camMoving || this.busy)
    this.juliaDrawn = true
    this.juliaTimes.push(performance.now() - t0)
    if (this.juliaTimes.length > 120) this.juliaTimes.shift()
  }

  /** 小窓の状態（確かめる用。window.__viewer.juliaStats()）: 描いたか・c・固定か・表示範囲・材質を作った回数・描く CPU の時間 */
  juliaStats() {
    const t = [...this.juliaTimes].sort((a, b) => a - b)
    return {
      shown: this.juliaDrawn,
      id: this.juliaSpec?.id ?? null,
      c: this.juliaC(),
      fixed: !!this.juliaSpec?.fixed,
      view: { ...this.juliaView },
      builds: this.fractalBuilds,
      frames: t.length,
      median: t.length ? t[Math.floor(t.length / 2)] : null,
      /** 少しずつ描いているとき（N が多い）の進み具合。今までの描き方なら null */
      deep: this.juliaWin?.deepInfo() ?? null,
    }
  }

  /** 隅の図を描く（本体を描いた後。3D 表示・畳んだときは描かない） */
  private renderInset() {
    if (!this.flat || !this.insetShown || !this.inset) return
    const size = this.insetPx
    const t0 = performance.now()
    // 枠（App の .slice-inset）は見えている所の右下（文書 24 の ML1）
    this.inset.render(this.renderer, this.viewW - size - INSET_MARGIN, INSET_MARGIN + this.hiddenH(), size)
    this.insetTimes.push(performance.now() - t0)
    if (this.insetTimes.length > 120) this.insetTimes.shift()
  }

  /** 2D に設定の箱の輪郭（点線）を描くか（切り口・スカラー場のとき。D7 の c） */
  setBoxOutline(on: boolean) {
    if (on === this.boxOutlineOn) return
    this.boxOutlineOn = on
    this.placeBoxOutline()
    this.dirty = true
  }

  /** 斜めの断面（SL10）で、設定の箱を面で切った多角形（面の上の座標。まわる順）。null なら今までの長方形 */
  private boxOutlinePoly: [number, number][] | null = null
  setBoxOutlinePolygon(poly: [number, number][] | null) {
    const same = poly === this.boxOutlinePoly || (!!poly && !!this.boxOutlinePoly && poly.length === this.boxOutlinePoly.length && poly.every((p, k) => p[0] === this.boxOutlinePoly![k][0] && p[1] === this.boxOutlinePoly![k][1]))
    if (same) return
    this.boxOutlinePoly = poly
    this.placeBoxOutline()
    this.dirty = true
  }

  /**
   * 設定の箱の輪郭を置く（2D の箱 = 平面に合わせて巡回させた設定の箱の、横・奥の長方形）。頂点は長方形の中心からの差で持つ
   * （方眼と同じ。原点から遠い所でも線がずれないように）。方眼・軸の上、図形の下に描き、計算する範囲では切らない
   */
  private placeBoxOutline() {
    const d = this.domain
    // 傾けた面が箱に当たらない（SL10。多角形が空）なら出さない
    const empty = this.boxOutlinePoly !== null && this.boxOutlinePoly.length < 3
    const show = this.flat && this.view2d && this.boxOutlineOn && !empty && !!d && d.xmax > d.xmin && d.ymax > d.ymin
    this.placeSurfaceMarks(show)
    if (!show) {
      if (this.boxOutline) this.boxOutline.visible = false
      return
    }
    if (!this.boxOutline) {
      const geo = new THREE.BufferGeometry()
      geo.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(24), 3))
      const m = new THREE.LineDashedMaterial({ color: this.theme.box, dashSize: 1, gapSize: 1 })
      m.depthTest = false
      m.depthWrite = false
      this.boxOutline = new THREE.LineSegments(geo, m)
      this.boxOutline.renderOrder = -9999
      this.boxOutline.frustumCulled = false
      this.scene.add(this.boxOutline)
    }
    // 長さで開いた図（SL13）は倍率を掛けた長方形（点線の長さを画素でそろえるため、線そのものを画面の座標で持つ）。上下の反転も
    const [hu, hv] = this.worldScale()
    const cx = ((d!.xmin + d!.xmax) / 2) * hu
    const cy = ((d!.ymin + d!.ymax) / 2) * hv
    const x0 = d!.xmin * hu - cx, x1 = d!.xmax * hu - cx, y0 = d!.ymin * hv - cy, y1 = d!.ymax * hv - cy
    let pos = this.boxOutline.geometry.getAttribute('position') as THREE.BufferAttribute
    const poly = this.boxOutlinePoly
    if (poly && poly.length >= 3) {
      // 斜めの断面（SL10）: 箱を面で切った多角形（最大 6 辺）。辺ごとに 2 点
      const a: number[] = []
      poly.forEach((p, k) => {
        const q = poly[(k + 1) % poly.length]
        a.push(p[0] * hu - cx, p[1] * hv - cy, 0, q[0] * hu - cx, q[1] * hv - cy, 0)
      })
      if (pos.count !== a.length / 3) {
        this.boxOutline.geometry.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(a.length), 3))
        pos = this.boxOutline.geometry.getAttribute('position') as THREE.BufferAttribute
      }
      ;(pos.array as Float32Array).set(a)
    } else {
      if (pos.count !== 8) {
        this.boxOutline.geometry.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(24), 3))
        pos = this.boxOutline.geometry.getAttribute('position') as THREE.BufferAttribute
      }
      ;(pos.array as Float32Array).set([x0, y0, 0, x1, y0, 0, x1, y0, 0, x1, y1, 0, x1, y1, 0, x0, y1, 0, x0, y1, 0, x0, y0, 0])
    }
    pos.needsUpdate = true
    this.boxOutline.computeLineDistances()
    this.boxOutline.position.set(cx, cy, 0)
    this.boxOutline.visible = true
  }

  // ---- 座標面の継ぎ目と極の印（文書 10 の SL13・D21）----

  /** 継ぎ目（横・奥の両端がつながる）と極（横の最小・最大・奥の最小・最大の縁が 1 点）。null なら印なし */
  private surfaceMarks: { seam: [boolean, boolean]; pole: [boolean, boolean, boolean, boolean] } | null = null
  /** 継ぎ目の点線（色つき）・極の太い点線（点の列）・印の文字（HTML） */
  private seamLine: THREE.LineSegments | null = null
  private poleDots: THREE.Points | null = null
  private markLabels: HTMLDivElement[] = []
  /** 極の点の列を置いた画面（画素の大きさ・見えている範囲。変わったら置き直す） */
  private poleKey = ''

  /**
   * 2D の範囲の縁の印（D21。設定の箱の輪郭と同じ所）: 継ぎ目は色つきの点線と「↔ つながる」、極は太い点線と「1 点」。null で消す。
   * 縁は 2D の箱（setDomain の横・奥の範囲）の 4 辺
   */
  setSurfaceMarks(m: { seam: [boolean, boolean]; pole: [boolean, boolean, boolean, boolean] } | null) {
    const same = JSON.stringify(m) === JSON.stringify(this.surfaceMarks)
    if (same) return
    this.surfaceMarks = m ? { seam: [...m.seam], pole: [...m.pole] } : null
    this.poleKey = ''
    this.placeBoxOutline()
    this.dirty = true
  }

  /** 印の状態（確かめる用。?framestats の __surfaceMarks）: 印・見えている文字 */
  surfaceMarkStats() {
    return {
      marks: this.surfaceMarks,
      seamShown: !!this.seamLine?.visible,
      poleDots: this.poleDots?.visible ? this.poleDots.geometry.drawRange.count : 0,
      labels: this.markLabels.filter((l) => l.style.display !== 'none').map((l) => l.textContent),
      scale: this.flatScale,
      flip: this.flatFlip,
    }
  }

  /** 箱の 4 辺（画面の座標。長さで開く倍率を掛けたもの）: [横の最小の辺, 横の最大, 奥の最小, 奥の最大]、各辺は [始点, 終点] */
  private markEdges(): [number, number][][] | null {
    const d = this.domain
    if (!d) return null
    const [hu, hv] = this.worldScale()
    const x0 = d.xmin * hu, x1 = d.xmax * hu, y0 = d.ymin * hv, y1 = d.ymax * hv
    return [
      [[x0, y0], [x0, y1]],
      [[x1, y0], [x1, y1]],
      [[x0, y0], [x1, y0]],
      [[x0, y1], [x1, y1]],
    ]
  }

  /** 継ぎ目の線を置く（極の点の列は毎コマ updateSurfaceMarks で） */
  private placeSurfaceMarks(show: boolean) {
    const m = show ? this.surfaceMarks : null
    const edges = m ? this.markEdges() : null
    if (!m || !edges) {
      if (this.seamLine) this.seamLine.visible = false
      if (this.poleDots) this.poleDots.visible = false
      for (const l of this.markLabels) l.style.display = 'none'
      return
    }
    const seg: number[] = []
    for (const k of [0, 1] as const) {
      if (!m.seam[k]) continue
      for (const e of [edges[2 * k], edges[2 * k + 1]]) {
        // 極でもある辺は極の印だけ
        if (m.pole[edges.indexOf(e)]) continue
        seg.push(e[0][0], e[0][1], 0, e[1][0], e[1][1], 0)
      }
    }
    if (!this.seamLine) {
      const mat = new THREE.LineDashedMaterial({ color: 0x2d70b3, dashSize: 1, gapSize: 1 })
      mat.depthTest = false
      mat.depthWrite = false
      this.seamLine = new THREE.LineSegments(new THREE.BufferGeometry(), mat)
      this.seamLine.renderOrder = -9998
      this.seamLine.frustumCulled = false
      this.scene.add(this.seamLine)
    }
    this.seamLine.geometry.dispose()
    this.seamLine.geometry = new THREE.BufferGeometry()
    this.seamLine.geometry.setAttribute('position', new THREE.Float32BufferAttribute(seg, 3))
    this.seamLine.computeLineDistances()
    this.seamLine.visible = seg.length > 0
    this.poleKey = ''
  }

  /** 毎コマ（2D）: 極の太い点線（画面で 9 px おきの点）と、印の文字の位置 */
  private updateSurfaceMarks() {
    const m = this.surfaceMarks
    const on = !!m && this.flat && this.view2d && this.boxOutlineOn && !!this.domain
    if (!on || !this.viewH) {
      if (this.poleDots) this.poleDots.visible = false
      for (const l of this.markLabels) l.style.display = 'none'
      return
    }
    const edges = this.markEdges()!
    const pix = flatViewHeight(this.camera.position.distanceTo(this.controls.target), this.camera.fov) / this.viewH
    const v = this.flatViewRect()
    // 極の点の列: 見えている部分だけ、9 px おき
    const key = JSON.stringify([pix, v, edges, m])
    if (key !== this.poleKey) {
      this.poleKey = key
      const pts: number[] = []
      edges.forEach((e, k) => {
        if (!m!.pole[k]) return
        const [[ax, ay], [bx, by]] = e
        const len = Math.hypot(bx - ax, by - ay)
        if (!(len > 0)) return
        const step = 9 * pix
        // 見えている範囲に切る（縁は軸に平行）
        const horiz = ay === by
        const lo = horiz ? Math.max(Math.min(ax, bx), v.x0) : Math.max(Math.min(ay, by), v.y0)
        const hi = horiz ? Math.min(Math.max(ax, bx), v.x1) : Math.min(Math.max(ay, by), v.y1)
        if (!(hi > lo) || (hi - lo) / step > 4000) return
        const start = Math.ceil(lo / step) * step
        for (let t = start; t <= hi; t += step) pts.push(horiz ? t : ax, horiz ? ay : t, 0)
      })
      if (!this.poleDots) {
        const mat = new THREE.PointsMaterial({ color: 0xc0392b, size: 4.5, sizeAttenuation: false, depthTest: false, depthWrite: false })
        this.poleDots = new THREE.Points(new THREE.BufferGeometry(), mat)
        this.poleDots.renderOrder = -9997
        this.poleDots.frustumCulled = false
        this.scene.add(this.poleDots)
      }
      this.poleDots.geometry.dispose()
      this.poleDots.geometry = new THREE.BufferGeometry()
      this.poleDots.geometry.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3))
      this.poleDots.visible = pts.length > 0
    }
    // 文字: 辺の真ん中（見えている部分の真ん中）の内側に
    const texts: { text: string; x: number; y: number; side: number }[] = []
    edges.forEach((e, k) => {
      const seam = m!.seam[k >> 1] && !m!.pole[k]
      if (!seam && !m!.pole[k]) return
      const [[ax, ay], [bx, by]] = e
      const horiz = ay === by
      const lo = horiz ? Math.max(Math.min(ax, bx), v.x0) : Math.max(Math.min(ay, by), v.y0)
      const hi = horiz ? Math.min(Math.max(ax, bx), v.x1) : Math.min(Math.max(ay, by), v.y1)
      if (!(hi > lo)) return
      const mid = (lo + hi) / 2
      texts.push({ text: m!.pole[k] ? '1 点' : '↔ つながる', x: horiz ? mid : ax, y: horiz ? ay : mid, side: k })
    })
    while (this.markLabels.length < texts.length) {
      const el = document.createElement('div')
      el.className = 'surface-mark'
      Object.assign(el.style, {
        position: 'absolute',
        pointerEvents: 'none',
        font: '11px/1.3 system-ui, sans-serif',
        padding: '0 4px',
        borderRadius: '4px',
        background: 'var(--panel, #fff)',
        whiteSpace: 'nowrap',
        zIndex: '1',
      })
      this.container.appendChild(el)
      this.markLabels.push(el)
    }
    const p = new THREE.Vector3()
    this.markLabels.forEach((el, j) => {
      const t = texts[j]
      if (!t) {
        el.style.display = 'none'
        return
      }
      p.set(t.x, t.y, 0).project(this.camera)
      const sx = ((p.x + 1) / 2) * this.viewW
      const sy = ((1 - p.y) / 2) * this.viewH
      el.textContent = t.text
      el.style.color = t.text === '1 点' ? '#c0392b' : '#2d70b3'
      el.style.display = ''
      // 箱の内側へ寄せる（左の辺なら右へ、下の辺なら上へ）。上下を反転した図では、奥の最小の辺（2）が上
      const tx = t.side === 0 ? '6px' : t.side === 1 ? 'calc(-100% - 6px)' : '-50%'
      const bottom = this.flatFlip ? 3 : 2
      const ty = t.side === bottom ? 'calc(-100% - 4px)' : t.side === 5 - bottom ? '4px' : '-50%'
      el.style.left = `${sx}px`
      el.style.top = `${sy}px`
      el.style.transform = `translate(${tx}, ${ty})`
    })
  }

  /** 点線の長さを画面の画素で一定にする（2D の毎コマ。拡大しても 6 px の線・4 px の間） */
  private updateBoxOutlineDash() {
    const o = this.boxOutline
    if (!o?.visible || !this.viewH) return
    const pix = flatViewHeight(this.camera.position.distanceTo(this.controls.target), this.camera.fov) / this.viewH
    const m = o.material as THREE.LineDashedMaterial
    m.dashSize = 6 * pix
    m.gapSize = 4 * pix
    // 継ぎ目の点線（SL13）も同じ長さ
    if (this.seamLine?.visible) {
      const sm = this.seamLine.material as THREE.LineDashedMaterial
      sm.dashSize = 6 * pix
      sm.gapSize = 4 * pix
    }
  }

  directEscape(id: number): boolean {
    const f = this.fractals.get(id)
    return !!f?.ready && !f.tex && !f.kind
  }

  /** 式 id を、画素ごとの 2D の層で描いているか（出ている。VW2: 画面を動かしている間は計算し直さなくてよい） */
  gpuShown(id: number): boolean {
    const g = this.gpu2d.get(id)
    return this.flat && !!g && g.ready && !g.deciding
  }

  /** 式 id を、光線（3D の画素ごと）で描いているか（出ている。catalog-check の gpu 用。文書 22 の RC0） */
  gpu3dShown(id: number): boolean {
    const g = this.gpu3d.get(id)
    return !this.flat && !!g && g.ready && !g.deciding
  }

  /** 式 id の 2D の画素ごとの層があるか（組み立て中・測っている途中も。ためた格子を頼まない。SL5 の 1） */
  hasGpu2d(id: number): boolean {
    return this.flat && this.gpu2d.has(id)
  }

  /**
   * 2D の画面を、中心 (cx, cy)・画面の縦に height が映る所に動かす（resetCamera の 2D の枝と同じ置き方）。
   * jump が偽なら動きとして知らせる（`set=view2d` の計測）。真なら跳びとして、止まった画面をその場で知らせる（VW4 の開き直し。後から届く依頼に間に合うように）。
   * 遠近感は今のまま（2D ではほぼ平行投影）
   */
  setFlatView(v: { cx: number; cy: number; height: number }, jump = false) {
    if (!this.flat || !(v.height > 0) || !Number.isFinite(v.cx + v.cy + v.height)) return
    // 画面は座標の値で受け取る（長さで開いた図では倍率を掛ける。SL13）
    const [hu, hv] = this.flatScale
    const c = new THREE.Vector3(v.cx * hu, v.cy * this.worldScale()[1], 0)
    this.controls.target.copy(c)
    // height は見えている所の縦（保存した画面。スマホでシートの下に隠れた所は入れない。文書 24 の ML1）
    this.camera.position.copy(c).add(new THREE.Vector3(0, 0, (v.height * hv) / 2 / this.shownHalfTan()))
    this.camera.lookAt(c)
    this.updateClipRange()
    this.dirty = true
    if (jump) {
      this.wheelPending = 0
      this.notMotion = true
      this.viewJump()
    }
  }

  /**
   * 深い拡大の状態（文書 3 の K1）: capable は深い拡大に入れる 2D か、k は深い拡大の座標の単位の指数（深い拡大の間だけ。null ならふつうの座標）。
   * 目盛りの数字・軸の線・拡大の限度が変わる
   */
  setDeep(capable: boolean, k: number | null) {
    if (this.deep.capable === capable && this.deep.k === k) return
    if (this.deep.k !== k) this.flatFrame = null
    this.deep = { capable, k }
    this.dirty = true
  }

  /** 深い拡大の間に描く式（null でふつう）。変えた後で、App が全部の式の setStyle を呼び直す */
  setDeepKeep(ids: Set<number> | null) {
    this.deepKeep = ids ? new Set(ids) : null
  }

  /** 積分の図の「矢印」の非表示で、一緒に消すベクトル場の式。変えた後で、App がその式の setStyle を呼び直す */
  setQuietFields(ids: ReadonlySet<number>) {
    this.quietFields = ids
  }

  /**
   * 2D の画面の座標を置き直す（深い拡大に入る・出る・止まるたび。文書 3 の K1）: 点 p ↦ (p − c)·f + t。
   * カメラ・注視点・見張りの最後の画面・計算する範囲（画素ごとの四角形）・脱出時間の予備の画像の範囲を同じ式で写すので、絵は動かない。
   * ほかの図形は写さない（深い拡大の間は描かない）
   */
  rebaseFlat(rb: Rebase) {
    if (!this.flat) return
    const t = this.controls.target
    const e = this.camera.position
    const tz = t.z
    const map = (v: THREE.Vector3) => {
      const [x, y] = rebasePoint([v.x, v.y], rb)
      v.set(x, y, (v.z - tz) * rb.f + tz)
    }
    map(e)
    map(t)
    this.camera.lookAt(t)
    this.stopInertia()
    this.wheelPending = 0
    this.updateClipRange()
    this.viewWatch.remap((r) => rebaseRect(r, rb))
    for (const f of this.fractals.values()) {
      // 敷き詰め（文書 3 の Y1）は画像を持たない（画素の座標は gpu2dMesh が絶対の座標で入れる）
      if (f.kind === 'tiling') continue
      const u = f.mat.uniforms as FractalUniforms
      u.uQShift.value = rebasePoint(u.uQShift.value, rb)
      u.uTexRect.value.z *= rb.f
      u.uTexRect.value.w *= rb.f
      // 深い拡大の GPU（K3）: 新しい中心の軌道が届くまで、前の軌道の座標に写して描き続ける
      f.deep?.rebase(rb)
    }
    const fc = this.flatCompute
    if (fc) this.setFlatCompute(rebaseRect(fc, rb))
    this.flatFrame = null
    this.dirty = true
  }

  /** 2D の画面の範囲（確かめる用。2D でなければ null） */
  flatView(): Rect | null {
    return this.flat ? this.coordViewRect() : null
  }

  /** 「これ以上は拡大できません」（32 ビットの座標の限度。文書 3 の K0 が入るまで。6 章の 4） */
  private zoomNote: HTMLDivElement | null = null
  private zoomNoteTimer: ReturnType<typeof setTimeout> | undefined
  private showZoomLimit() {
    if (!this.zoomNote) {
      const n = document.createElement('div')
      n.className = 'zoom-limit-note'
      n.textContent = 'これ以上は拡大できません（座標の精度の限度）'
      Object.assign(n.style, {
        position: 'absolute',
        left: '50%',
        bottom: '16px',
        transform: 'translateX(-50%)',
        pointerEvents: 'none',
        padding: '4px 10px',
        borderRadius: '6px',
        font: '13px/1.4 system-ui, sans-serif',
        background: 'var(--panel, #fff)',
        color: 'var(--text, #222)',
        boxShadow: '0 1px 4px rgba(0, 0, 0, 0.25)',
        zIndex: '2',
      })
      this.container.appendChild(n)
      this.zoomNote = n
    }
    // 見えている所の下端から 16 px（スマホでシートの下に隠れない。文書 24 の ML1）
    this.zoomNote.style.bottom = `${16 + this.hiddenH()}px`
    this.zoomNote.hidden = false
    clearTimeout(this.zoomNoteTimer)
    this.zoomNoteTimer = setTimeout(() => {
      if (this.zoomNote) this.zoomNote.hidden = true
    }, 1500)
  }

  /** 2D の枠を今の画面に合わせる。線は目盛りの間隔が変わったか、引いた範囲から画面が出たときだけ作り直し、数字は位置だけ毎回置き直す */
  private updateFlatFrame(width: number) {
    const t0 = performance.now()
    // 線はキャンバス全体（スマホでシートの下に隠れた所も。シートの角の丸みから見える）、数字は見えている所の端に置く（文書 24 の ML1）
    const v = this.flatViewRect()
    const c = this.flatCanvasRect()
    if (v.x1 > v.x0 && v.y1 > v.y0 && Number.isFinite(v.x0 + v.x1 + v.y0 + v.y1 + c.y0)) {
      const ticks = viewTicks(v.x0, v.x1, width)
      // 縦の倍率（文書 25 の FV23a）が 1 でなければ、縦の間隔は縦の値で決める
      const up = this.tickScale()
      const ups = up === 1 ? ticks : viewTicks(v.y0 / up, v.y1 / up, this.shownH())
      const f = this.flatFrame
      const inside = f && c.x0 >= f.drawn.x0 && c.x1 <= f.drawn.x1 && c.y0 >= f.drawn.y0 && c.y1 <= f.drawn.y1
      const logs: [LogTicks | null, LogTicks | null] = [
        this.logs[0] ? logTicks(v.x0, v.x1, width) : null,
        this.logs[1] ? logTicks(v.y0 / up, v.y1 / up, this.shownH()) : null,
      ]
      const log = logs.map((l) => l?.key ?? '').join('|')
      // 対数の軸では、ふつうの間隔が変わっても線は同じ
      const moved = (!logs[0] && ticks.step !== f?.step) || (!logs[1] && ups.step !== f?.stepY)
      if (!f || moved || log !== f.log || up !== f.up || !inside) this.buildFlatFrame(c, ticks, ups, logs)
      this.placeFlatLabels(v, width, this.shownH())
    }
    this.flatStats.ms += performance.now() - t0
    this.flatStats.updates++
  }

  /**
   * 2D の方眼（主線・補助線）・軸・数字を作る（D13）。線は画面の 1.5 倍の範囲に引いておく（少し動かすたびに作り直さない）。
   * 設定の箱の外枠は描かない。横・縦の間隔は同じ（画素は正方形）。縦の倍率（FV23a）があれば、縦は縦の値の間隔 ups
   */
  private buildFlatFrame(v: Rect, ticks: ViewTicks, ups: ViewTicks, logs: [LogTicks | null, LogTicks | null]) {
    this.flatStats.builds++
    this.clearFrame(false)
    const t = this.theme
    const cx = (v.x0 + v.x1) / 2
    const cy = (v.y0 + v.y1) / 2
    const hw = ((v.x1 - v.x0) / 2) * 1.5
    const hh = ((v.y1 - v.y0) / 2) * 1.5
    const drawn: Rect = { x0: cx - hw, x1: cx + hw, y0: cy - hh, y1: cy + hh }
    const step = ticks.step
    const divisions = Math.round(step / ticks.minor)
    // 対数の軸（文書 25 の FV23b）は、桁ごとの線と 2〜9 の細い線。軸の線（0）は無い
    const lx = logs[0] && logLines(drawn.x0, drawn.x1, logs[0])
    const xs = lx ?? tickLines(drawn.x0, drawn.x1, step, divisions)
    // 縦の倍率があるときの線・数字の位置は、縦の値 × 倍率
    const up = this.tickScale()
    const ly = logs[1] && logLines(drawn.y0 / up, drawn.y1 / up, logs[1])
    const ys = ly ?? tickLines(drawn.y0 / up, drawn.y1 / up, ups.step, Math.round(ups.step / ups.minor))
    if (up !== 1) for (const l of [ys.major, ys.minorLines]) l.forEach((y, k) => (l[k] = y * up))

    // 線の頂点は (cx, cy) からの差で持つ（頂点は 32 ビットなので、原点から遠い所を深く拡大しても線がずれないように）
    const lines = (pts: number[], color: number, order: number) => {
      if (!pts.length) return
      const geo = new THREE.BufferGeometry()
      geo.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3))
      const m = new THREE.LineBasicMaterial({ color })
      // 枠・方眼・軸は、z = 0 にある図形の下に描く（同じ高さで重なってちらつかないように）
      m.depthTest = false
      m.depthWrite = false
      const seg = new THREE.LineSegments(geo, m)
      seg.position.set(cx, cy, 0)
      seg.renderOrder = order
      this.frame.add(seg)
    }
    const vertical = (xsAt: number[], skipZero: boolean) => {
      const pts: number[] = []
      for (const x of xsAt) if (!(skipZero && x === 0)) pts.push(x - cx, drawn.y0 - cy, 0, x - cx, drawn.y1 - cy, 0)
      return pts
    }
    const horizontal = (ysAt: number[], skipZero: boolean) => {
      const pts: number[] = []
      for (const y of ysAt) if (!(skipZero && y === 0)) pts.push(drawn.x0 - cx, y - cy, 0, drawn.x1 - cx, y - cy, 0)
      return pts
    }
    lines([...vertical(xs.minorLines, false), ...horizontal(ys.minorLines, false)], t.minor, -10002)
    lines([...vertical(xs.major, !lx), ...horizontal(ys.major, !ly)], t.grid, -10001)
    // 座標軸（x = 0・y = 0 の線。線を引いた範囲の端から端まで）。深い拡大の間（K1）は画面の座標の 0 が中心なので、軸の色の線は引かない
    const deepK = this.deep.k
    if (deepK !== null) {
      lines([...vertical([0], false), ...horizontal([0], false)], t.grid, -10001)
    } else {
      if (!ly && drawn.y0 <= 0 && 0 <= drawn.y1) lines([drawn.x0 - cx, -cy, 0, drawn.x1 - cx, -cy, 0], 0xd9534f, -10000)
      if (!lx && drawn.x0 <= 0 && 0 <= drawn.x1) lines([-cx, drawn.y0 - cy, 0, -cx, drawn.y1 - cy, 0], 0x4caf50, -10000)
    }

    // 数字（主線ごとに 1 つ。0 は 1 つだけ）と軸の名前
    const used: FlatLabel[] = []
    const take = (kind: FlatLabel['kind'], value: number, text: string) => {
      const key = `${kind}:${text}`
      let e = this.flatLabelCache.get(key)
      if (!e) {
        const name = kind === 'xname' || kind === 'yname'
        const halo = `#${new THREE.Color(t.background).getHexString()}`
        const l = makeLabel(text, name ? AXIS_FONT : TICK_FONT, name ? t.text : t.tick, new THREE.Vector3(), halo)
        l.priority = name ? 1 : 0
        e = { label: l, kind, value, text }
        this.flatLabelCache.set(key, e)
        this.flatStats.textures++
      }
      e.value = value
      used.push(e)
    }
    // 深い拡大の間（K1）: 数字は中心からのずれ（+3.2 × 10⁻⁴⁰）、軸の名前は Δx・Δy
    const tickText = (v: number, s = step) => (deepK !== null ? deepTickText(v, s, deepK) : axisTickText(v, s))
    take('xname', 0, deepK !== null ? `Δ${this.axisNames[0]}` : this.axisNames[0])
    take('yname', 0, deepK !== null ? `Δ${this.axisNames[1]}` : this.axisNames[1])
    let zero = false
    if (lx) for (const l of lx.labels) take('x', l.at, l.text)
    else for (const x of xs.major) {
      if (x === 0) zero = true
      else take('x', x, tickText(x))
    }
    // 上下を反転した図（座標面の地図）では、世界の座標の奥 −y が座標の値 y（長さで開いた図は倍率を掛けた長さ）
    const ySign = this.flatFlip ? -1 : 1
    if (ly) for (const l of ly.labels) take('y', l.at * up, l.text)
    else for (const y of ys.major) {
      if (y === 0) zero = true
      else take('y', y, tickText((ySign * y) / up, ups.step))
    }
    if (zero) take('zero', 0, '0')
    this.flatLabels = used
    this.labels = used.map((e) => e.label)
    this.labels.sort((a, b) => b.priority - a.priority)
    for (const l of this.labels) this.frame.add(l.sprite)
    // 使っていない数字が増えすぎたら捨てる
    if (this.flatLabelCache.size > FLAT_LABEL_CACHE) {
      const keep = new Set(used)
      for (const [key, e] of this.flatLabelCache) {
        if (keep.has(e)) continue
        this.disposeLabel(e.label)
        this.flatLabelCache.delete(key)
      }
    }
    this.flatFrame = { step, stepY: ups.step, up, log: logs.map((l) => l?.key ?? '').join('|'), drawn }
    this.applyLineScale(this.pixelScale.value)
  }

  /**
   * 2D の数字の位置を、今の画面に合わせる（D13: 軸の横。軸が画面の外なら、画面の下の端・左の端から 8 px 内側に張り付ける。
   * 軸が上・右の外にあるときも下・左に置く: 上の端は画面の右上のボタンと重なる）
   */
  private placeFlatLabels(v: Rect, width: number, height: number) {
    const pix = (v.y1 - v.y0) / height
    // 対数の軸には 0 の線が無いので、いつも端に
    const xAxis = this.logs[1] || 0 > v.y1 ? -Infinity : 0 // 横の軸（y = 0）の高さ。上の外なら下の端へ
    const yAxis = this.logs[0] || 0 > v.x1 ? -Infinity : 0 // 縦の軸（x = 0）の位置。右の外なら左の端へ
    // 上下を反転した図（座標面の地図。奥の座標 ≥ 0 が軸の下に並ぶ）では、横の数字を軸の上、横の軸の名前を下にする（数字が図の中に重ならないように）
    const tickSide: -1 | 1 = this.flatFlip ? 1 : -1
    for (const { label: l, kind, value } of this.flatLabels) {
      const below = () => besideAxis(xAxis, v.y0, v.y1, height, l.h, tickSide)
      const left = () => besideAxis(yAxis, v.x0, v.x1, width, l.w, -1)
      if (kind === 'x') l.anchor.set(value, below(), 0)
      else if (kind === 'y') l.anchor.set(left(), value, 0)
      else if (kind === 'zero') l.anchor.set(left(), below(), 0)
      else if (kind === 'xname') l.anchor.set(v.x1 - (8 + l.w / 2) * pix, besideAxis(xAxis, v.y0, v.y1, height, l.h, -tickSide as -1 | 1), 0)
      else l.anchor.set(besideAxis(yAxis, v.x0, v.x1, width, l.w, 1, 6), v.y1 - (this.nameTop() + l.h / 2) * pix, 0)
    }
  }

  /** 2D の枠の数（確かめる用）。visible は今見えている数字の文字と画面の上の位置（CSS px） */
  flatFrameStats() {
    return {
      ...this.flatStats,
      step: this.flatFrame?.step ?? null,
      stepY: this.flatFrame?.stepY ?? null,
      aspect: this.tickScale(),
      logs: this.logs,
      view: this.flat ? this.flatViewRect() : null,
      visible: this.flatLabels
        .filter((e) => e.label.sprite.visible)
        .map((e) => ({ kind: e.kind, text: e.text, x: e.label.x, y: e.label.y })),
    }
  }

  /**
   * 点の印の様子（確かめる用。`?framestats` で window.__flatDots。文書 15 の PI1）。
   * 種類ごとの平らな円の数・直径（CSS の画素）・● の数と、白丸・黒丸（11 px）の数、見えている球の数（2D では 0 のはず）
   */
  flatDotsStats() {
    const out: { kind: string; id: number | null; n: number; px: number[]; filled: number; visible: boolean }[] = []
    const add = (kind: string, id: number | null, d: THREE.Object3D | null | undefined) => {
      if (d instanceof THREE.Points && d.userData.flatDots) out.push({ kind, id, ...flatDotsInfo(d), visible: d.visible && (d.parent?.visible ?? true) })
    }
    add('pick', this.pickFor, this.pickMarker)
    add('poi', this.pickFor, this.poiDots)
    for (const [id, p] of this.plots) if (p.kind === 'curve') add('point', id, p.dots)
    for (const [id, e] of this.extras) add('extra', id, e.dots)
    for (const [id, s] of this.limitSources) add('limit', id, s.dots)
    const holes = [...this.holeMarks].map(([id, h]) => {
      const f = h.geometry.getAttribute('aFilled')
      let filled = 0
      for (let i = 0; i < f.count; i++) if (f.getX(i) > 0.5) filled++
      return { id, n: f.count, px: (h.material.uniforms.uSize.value as number) / this.renderer.getPixelRatio(), filled }
    })
    let spheres = 0
    this.scene.traverseVisible((o) => {
      if (o instanceof THREE.InstancedMesh && (o.geometry === dotSphereGeo || o.geometry === denseDotSphereGeo)) spheres += o.count
      else if (o === this.pickMarker && o instanceof THREE.Mesh) spheres++
    })
    return { flat: this.flat, dots: out, holes, spheres }
  }

  /** 4 次元以上の空間の軸・目盛り・格子・外枠（ndFrame.ts）。null なら 3 次元の直方体 */
  private ndFrame: NdFrame | null = null
  setNdFrame(f: NdFrame | null) {
    if (f === this.ndFrame) return
    const entered = !!f !== !!this.ndFrame
    this.ndFrame = f
    this.dirty = true
    this.placeBoxPlanes()
    if (entered && !this.flat) {
      // 外枠の全体が収まる所まで、向きと注視点を変えずに下がる。3 次元に戻るときは、同じ割合だけ近づいて元の所へ
      const k = f ? this.ndSpread(f) : 1 / this.ndPulled
      this.ndPulled = f ? k : 1
      const t = this.controls.target
      this.camera.position.sub(t).multiplyScalar(k).add(t)
      this.updateClipRange()
    } else if (entered) this.ndPulled = 1
    if (this.domain && !this.flat) this.buildFrame(this.domain)
  }

  /** 2D の、形の範囲の輪郭線（線分ごとに切れ目 NaN。null で消す） */
  private flatShape: LineSegments2 | null = null
  setFlatShape(pts: Float32Array | null) {
    if (!pts && !this.flatShape) return
    this.dirty = true
    if (this.flatShape) {
      this.flatShape.geometry.dispose()
      if (!pts) {
        this.retired.push(this.flatShape.material as THREE.Material)
        this.scene.remove(this.flatShape)
        this.flatShape = null
        return
      }
      this.flatShape.geometry = this.curveGeometry(pts)
    } else if (pts) {
      const line = new LineSegments2(this.curveGeometry(pts), lineMaterial({ linewidth: 1.5, transparent: true, opacity: 0.8, depthTest: false }))
      line.frustumCulled = false
      line.raycast = () => {}
      line.renderOrder = -4
      this.flatShape = line
      this.scene.add(line)
    }
    const m = this.flatShape!.material as LineMaterial
    m.color.set(this.theme.box)
    m.resolution.set(this.viewW, this.viewH)
  }

  /** 形の範囲（球・トーラスなど）の外枠。中の格子・軸は frame（3 次元のときだけ。4 次元以上は setNdFrame）、shell は範囲を包む面 */
  private shape: { frame: NdFrame | null; shell: ShapeShell | null } | null = null
  setShape(shape: { frame: NdFrame | null; shell: ShapeShell | null } | null) {
    if (!shape && !this.shape) return
    this.shape = shape
    this.dirty = true
    if (this.domain && !this.flat) this.buildFrame(this.domain)
  }

  /** 透けた入れ物の面: 正面は薄く、縁ほど濃い（中の図形を隠さずに、枠の形が分かる）。奥の面を先に描く */
  private buildShell(s: ShapeShell) {
    const g = new THREE.BufferGeometry()
    g.setAttribute('position', new THREE.BufferAttribute(s.positions, 3))
    g.setIndex(new THREE.BufferAttribute(s.indices, 1))
    g.computeVertexNormals()
    for (const [k, side] of [THREE.BackSide, THREE.FrontSide].entries()) {
      const m = new THREE.ShaderMaterial({
        uniforms: { tint: { value: new THREE.Color(this.theme.box) } },
        vertexShader: 'varying vec3 vN; varying vec3 vP; void main() { vec4 p = modelViewMatrix * vec4(position, 1.0); vN = normalMatrix * normal; vP = p.xyz; gl_Position = projectionMatrix * p; }',
        fragmentShader: `uniform vec3 tint; varying vec3 vN; varying vec3 vP; void main() { float f = 1.0 - abs(dot(normalize(vN), normalize(vP))); gl_FragColor = vec4(tint, ${k === 0 ? '0.05 + 0.18' : '0.04 + 0.42'} * f * f * f); #include <colorspace_fragment>\n }`.replace('; #include', ';\n#include'),
        transparent: true,
        depthWrite: false,
        side,
      })
      const mesh = new THREE.Mesh(g, m)
      mesh.raycast = () => {}
      mesh.renderOrder = k === 0 ? -9999 : 5
      this.frame.add(mesh)
    }
  }

  /** 4 次元以上で見始めたときに、下がった割合 */
  private ndPulled = 1
  /** n 次元の外枠の広がりが、3 次元の直方体の何倍か（1 以上） */
  private ndSpread(f: NdFrame): number {
    const d = this.domain
    if (!d) return 1
    const c = [(d.xmin + d.xmax) / 2, (d.ymin + d.ymax) / 2, (d.zmin + d.zmax) / 2]
    let far = 0
    for (let k = 0; k + 2 < f.box.length; k += 3) far = Math.max(far, Math.hypot(f.box[k] - c[0], f.box[k + 1] - c[1], f.box[k + 2] - c[2]))
    return Math.max(1, far / (Math.hypot(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin) / 2))
  }

  /** n 次元の枠。線も数字も、グラフの点と同じ変換で写したもの */
  private buildNdLines(f: NdFrame) {
    const t = this.theme
    const lines = (pts: number[], color: THREE.ColorRepresentation, back = false) => {
      if (pts.length === 0) return
      const g = new THREE.BufferGeometry()
      g.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3))
      const s = new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color }))
      if (back) {
        s.material.depthWrite = false
        s.renderOrder = -10000
      }
      this.frame.add(s)
    }
    const label = (text: string, font: string, color: string, at: readonly number[], priority: number) => {
      const l = this.frameLabel(text, font, color, new THREE.Vector3(at[0], at[1], at[2]))
      l.priority = priority
      this.labels.push(l)
      this.frame.add(l.sprite)
    }
    lines(f.box, t.box)
    for (const g of f.grids) lines(g.lines, t.grid, true)
    for (const a of f.axes) {
      if (a.line && !a.collapsed) lines(a.line, ndAxisColor(a.k))
      // 奥行きの向きに重なった軸は線にならない。名前だけを原点に出す（架空の線は描かない）。落ちている軸の名前は、右上の割合の欄だけ
      if (a.end && (!a.collapsed || a.depth)) label(a.collapsed ? `${a.name}（奥行き）` : a.name, a.collapsed ? TICK_FONT : AXIS_FONT, t.text, a.end, a.collapsed ? 1 : 3)
      for (const k of a.ticks) label(k.text, k.edge ? EDGE_FONT : TICK_FONT, k.edge ? t.text : t.tick, k.at, k.edge ? 2 : 0)
    }
  }

  private buildFrameLines(d: Domain) {
    if (!this.flat && this.shape?.shell) this.buildShell(this.shape.shell)
    const drawn = this.flat ? null : (this.ndFrame ?? this.shape?.frame)
    if (drawn) return this.buildNdLines(drawn)
    const label = (text: string, kind: 'tick' | 'edge' | 'axis-name', pos: THREE.Vector3, nudgeX = 0) => {
      const font = kind === 'tick' ? TICK_FONT : kind === 'edge' ? EDGE_FONT : AXIS_FONT
      const l = this.frameLabel(text, font, kind === 'tick' ? this.theme.tick : this.theme.text, pos)
      l.priority = kind === 'tick' ? 0 : kind === 'axis-name' ? 1 : 2
      l.nudgeX = nudgeX
      this.labels.push(l)
      return l.sprite
    }

    const t = this.theme
    const lo = new THREE.Vector3(d.xmin, d.ymin, d.zmin)
    const hi = new THREE.Vector3(d.xmax, d.ymax, d.zmax)

    // 外枠（2D 表示では z = 0 の長方形）
    if (this.flat) {
      lo.z = hi.z = 0
    }
    this.frame.add(new THREE.Box3Helper(new THREE.Box3(lo, hi), t.box))

    // 床（z = 0、範囲外なら一番下）の方眼
    const zFloor = this.flat ? 0 : d.zmin <= 0 && 0 <= d.zmax ? 0 : d.zmin
    const xTicks = axisTicks(d.xmin, d.xmax)
    const yTicks = axisTicks(d.ymin, d.ymax)
    const zTicks = axisTicks(d.zmin, d.zmax)
    const steps = [xTicks.step, yTicks.step, zTicks.step]
    // 線の頂点は表示範囲の基準点からの差で持つ（文書 3 の K0。32 ビットの頂点で、中心が大きく幅が小さい範囲でも線がずれない。ふつうは 0）
    const [ax, ay, az] = chooseOrigin(d, this.flat)
    const anchored = ax !== 0 || ay !== 0 || az !== 0
    const pts: number[] = []
    for (const x of xTicks.grid) {
      if (anchored) pts.push(x - ax, d.ymin - ay, zFloor - az, x - ax, d.ymax - ay, zFloor - az)
      else pts.push(x, d.ymin, zFloor, x, d.ymax, zFloor)
    }
    for (const y of yTicks.grid) {
      if (anchored) pts.push(d.xmin - ax, y - ay, zFloor - az, d.xmax - ax, y - ay, zFloor - az)
      else pts.push(d.xmin, y, zFloor, d.xmax, y, zFloor)
    }
    const gridGeo = new THREE.BufferGeometry()
    gridGeo.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3))
    const floorGrid = new THREE.LineSegments(gridGeo, new THREE.LineBasicMaterial({ color: t.grid }))
    if (anchored) floorGrid.position.set(ax, ay, az)
    if (!this.flat) {
      // 3D: 床の方眼は、図形よりいつも奥に見せる（最初に描き、深さを書かない）。下から見上げると、床（z = 0）は上の図形より手前にあるので、
      // 深さのとおりに描くと方眼が図形の上に重なって、図形にひびが入ったように見えた（floor(x) + floor(y) + floor(z) = 0 の立方体）。
      // 軸・枠は深さのとおりに描く（面を貫く軸の見え方を残す）
      floorGrid.material.depthWrite = false
      floorGrid.renderOrder = -10000
    }
    this.frame.add(floorGrid)

    // 座標軸（原点を通る。原点が範囲外なら範囲の端に寄せる）
    const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v))
    const o = new THREE.Vector3(
      clamp(0, d.xmin, d.xmax),
      clamp(0, d.ymin, d.ymax),
      this.flat ? 0 : clamp(0, d.zmin, d.zmax),
    )
    const axes: [THREE.Vector3, THREE.Vector3, number, string][] = [
      [new THREE.Vector3(d.xmin, o.y, o.z), new THREE.Vector3(d.xmax, o.y, o.z), 0xd9534f, this.axisNames[0]],
      [new THREE.Vector3(o.x, d.ymin, o.z), new THREE.Vector3(o.x, d.ymax, o.z), 0x4caf50, this.axisNames[1]],
      [new THREE.Vector3(o.x, o.y, d.zmin), new THREE.Vector3(o.x, o.y, d.zmax), 0x3f7fd9, this.axisNames[2]],
    ]
    if (this.flat) axes.pop() // 2D 表示では縦の軸は無い
    for (const [i, [a, b, color, name]] of axes.entries()) {
      const anchor = new THREE.Vector3(ax, ay, az)
      const g = new THREE.BufferGeometry().setFromPoints(anchored ? [a.clone().sub(anchor), b.clone().sub(anchor)] : [a, b])
      const axis = new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color }))
      if (anchored) axis.position.copy(anchor)
      this.frame.add(axis)
      const end = b.clone().add(b.clone().sub(a).normalize().multiplyScalar(steps[i] * 0.4))
      this.frame.add(label(name, 'axis-name', end))
    }

    // 目盛りの数字（x, y は床の手前の辺、z は左奥の縦の辺）
    const padX = xTicks.step * 0.35
    const padY = yTicks.step * 0.35
    for (const { value, edge } of xTicks.labels) {
      this.frame.add(label(axisTickText(value, xTicks.step), edge ? 'edge' : 'tick', new THREE.Vector3(value, d.ymin - padY, zFloor)))
    }
    for (const { value, edge } of yTicks.labels) {
      // 2D 表示では左の辺に並べる
      const x = this.flat ? d.xmin - padX * 1.3 : d.xmax + padX
      this.frame.add(label(axisTickText(value, yTicks.step), edge ? 'edge' : 'tick', new THREE.Vector3(x, value, zFloor), this.flat ? -1 : 1))
    }
    if (!this.flat) {
      // 3D: 床の方眼・軸・枠の線を、深さだけ少し奥へずらす。面とちょうど同じ所にある線（floor(x) + floor(y) + floor(z) = 0 の
      // z = 0 の上面・平面 z = 0）は、深さが同じになって、線がぶつぶつに見える（ちらつく）。面の上に描く境目の線・≠ の点線は
      // ずらさないので、面の上にそのまま見える
      this.frame.traverse((o) => {
        if (o instanceof THREE.LineSegments) {
          const m = o.material as THREE.Material
          m.onBeforeCompile = (shader) => {
            shader.vertexShader = shader.vertexShader.replace(
              '#include <project_vertex>',
              '#include <project_vertex>\n  gl_Position.z += 3e-4 * gl_Position.w;',
            )
          }
          m.customProgramCacheKey = () => 'frame-behind'
        }
      })
    }
    if (this.flat) {
      // 枠・方眼・軸は、z = 0 にある図形の下に描く（同じ高さで重なってちらつかないように）
      this.frame.traverse((o) => {
        if (o instanceof THREE.LineSegments) {
          const m = o.material as THREE.Material
          m.depthTest = false
          m.depthWrite = false
          o.renderOrder = -10000
        }
      })
      return
    }
    for (const { value, edge } of zTicks.labels) {
      this.frame.add(label(this.zTickText?.(value) ?? axisTickText(value, zTicks.step), edge ? 'edge' : 'tick', new THREE.Vector3(d.xmin - padX, d.ymin - padY, value), -1))
    }
  }

  /** 式 id の曲面・曲線を設定（作り直し） */
  /**
   * 式の形を描く。座標系を使う式（mesh.target がある）は、計算エンジンが返した形を覚えておき、
   * 移行のスライダーの値（[`setMorph`]）で位置を混ぜた形を描く
   */
  // ---- 数値解から厳密解への切り替え（文書 8 の OD2・D8）----

  /** 切り替えの途中の曲線: 式の id → 古い曲線の幽霊（薄くしながら消す）・始めた時刻・長さ・始まったか（材質を組み立て終えたか） */
  private fades = new Map<number, { ghost: LineSegments2; start: number; ms: number; ready: boolean }>()

  /**
   * 次の setPlot の前に呼ぶ: 今の曲線（数値解）を ms ミリ秒で薄くしながら消し、新しい曲線（厳密解）を濃くする（文書 8 の D8）。
   * 曲線でない・見えていないなら何もしない（すぐ切り替わる）。古い線の形は幽霊の線に渡し、曲線には空の形を入れる
   * （setPlot が形を捨てて作り直すので）。半透明の線のシェーダーを裏で組み立ててから始める（画面を止めない）
   */
  crossfade(id: number, ms = 300) {
    this.endFade(id)
    const p = this.plots.get(id)
    if (p?.kind !== 'curve' || !p.line.visible) return
    const mat = (p.line.material as LineMaterial).clone()
    mat.transparent = true
    mat.depthWrite = false
    mat.opacity = 1
    const ghost = new LineSegments2(p.line.geometry as LineSegmentsGeometry, mat)
    p.line.geometry = new LineSegmentsGeometry()
    ghost.frustumCulled = false
    ghost.raycast = () => {}
    ghost.position.copy(p.line.position)
    ghost.quaternion.copy(p.line.quaternion)
    ghost.scale.copy(p.line.scale)
    ghost.renderOrder = p.line.renderOrder + 1
    const fade = { ghost, start: 0, ms, ready: false }
    this.fades.set(id, fade)
    void this.compileAsync(ghost).then(() => {
      if (this.fades.get(id) !== fade) return
      const now = this.plots.get(id)
      if (now?.kind !== 'curve') return this.endFade(id)
      this.marks.add(ghost)
      const m = now.line.material as LineMaterial
      m.transparent = true
      m.opacity = 0
      m.needsUpdate = true
      fade.start = performance.now()
      fade.ready = true
      this.dirty = true
    })
  }

  /** 切り替えの途中か（テスト・ベンチ用） */
  fading(id: number): boolean {
    return this.fades.has(id)
  }

  /** 切り替えを進める（毎コマ）。新しい曲線は前半で濃くなり、古い曲線は全体で薄くなる（途中で線が薄く見えないように） */
  private stepFades(now: number) {
    for (const [id, f] of this.fades) {
      if (!f.ready) continue
      const t = Math.min(1, Math.max(0, (now - f.start) / f.ms))
      ;(f.ghost.material as LineMaterial).opacity = 1 - t
      const p = this.plots.get(id)
      if (p?.kind === 'curve') (p.line.material as LineMaterial).opacity = Math.min(1, 2 * t)
      this.dirty = true
      if (t >= 1) this.endFade(id)
    }
  }

  /** 切り替えを終える（幽霊を捨て、新しい曲線を不透明に戻す） */
  private endFade(id: number) {
    const f = this.fades.get(id)
    if (!f) return
    this.fades.delete(id)
    this.marks.remove(f.ghost)
    f.ghost.geometry.dispose()
    this.retired.push(f.ghost.material as THREE.Material)
    const p = this.plots.get(id)
    if (p?.kind === 'curve') {
      const m = p.line.material as LineMaterial
      m.opacity = 1
      if (m.transparent) {
        m.transparent = false
        m.needsUpdate = true
      }
    }
    this.dirty = true
  }

  hasPlot(id: number): boolean {
    return this.plots.has(id)
  }

  setPlot(id: number, mesh: MeshData, style: PlotStyle) {
    // 線積分の幕（文書 12 の IV4）: 値の色の曲線の節の列（位置と節ごとの値）から、帯の形の幕を組み立てて曲面として描く。
    // 広げている（IV5）なら、覚えている μ・upTo で組み立てる（進み具合などで作り直しても、広げたまま）
    const curtain =
      style.curtain && mesh.curve && mesh.complexValues.length === mesh.positions.length ? buildCurtain(mesh.positions, mesh.complexValues, style.curtain.e, 3) : null
    const state = curtain ? this.curtainState(id, curtain, style.curtain!.inPlane === true, isZeroOrigin(mesh.origin) ? undefined : mesh.origin) : null
    const edge = state ? this.curtainData(mesh, state) : null
    if (edge) mesh = edge.mesh
    // 線形写像の行を選んだ式（文書 14 の LX5）は行き先が無く、鍵の行列で動かす（setLinearKeys）
    const source = (mesh.target?.length === mesh.positions.length || mesh.limitSourceTarget || this.linearKeys.has(id))
      ? { mesh, weld: null }
      : null
    if (source) mesh = this.morphed(id, source)
    this.applyPlot(id, mesh, style)
    // 節（幕）は id ごとに覚える（applyPlot が種類の変わった図形を消すときに忘れるので、その後で）。IV5 の広げるで組み立て直す
    if (state) this.curtains.set(id, state)
    else this.curtains.delete(id)
    if (state && edge) {
      const p = this.plots.get(id)
      const line = p?.kind === 'surface' ? p.outlines.find((l) => !l.userData.dashed) : undefined
      if (line) line.userData.curtain = edge.outline
      this.curtainLineColors(id)
      this.applyCurtainClip(id)
    }
    if (source) this.morphSources.set(id, source)
    else this.morphSources.delete(id)
    this.notePickData(id, mesh)
    // 2 次形式の行（文書 14 の LX10）の主軸も同じ層で描く（単位行列の鍵。⚙「主軸」は同じ出さない役のビット）
    this.setLinear(id, mesh.linear ?? (mesh.quadraticAxes ? quadraticLayerData(mesh.quadraticAxes) : undefined), style)
  }

  // ---- 線形写像の行（文書 14 の LX1）: 部品の層。移行 s で鍵 K(s) を掛け直すだけ（計算エンジンに頼まない） ----

  /** 線形写像の行の層（式の id → 層） */
  private linearLayers = new Map<number, LinearLayer>()
  /** 線形写像の行の移行 s（式の id → 0〜段の数。無ければ段の数 = 最後まで写した絵） */
  private linearMorphs = new Map<number, number>()

  /** 線形写像の行の層を作り直す（無ければ消す）。移行と出さない部品は覚えている値で */
  private setLinear(id: number, data: MeshData['linear'], style?: PlotStyle) {
    const old = this.linearLayers.get(id)
    if (old) {
      this.root.remove(old.group)
      old.dispose()
      this.linearLayers.delete(id)
      this.dirty = true
    }
    if (!data || !style) return
    const layer = new LinearLayer(data, this.linearStyle(style), this.clipPlanes, [this.viewW, this.viewH])
    layer.setHidden(linearHiddenBits(style.linear))
    layer.setPath(style.linear?.path)
    layer.update(this.linearMorphs.get(id) ?? data.keys.k)
    keepRowOrder(layer.group, id)
    this.root.add(layer.group)
    this.linearLayers.set(id, layer)
    this.dirty = true
  }

  private linearStyle(style: PlotStyle): LinearStyle {
    return { color: style.color, lineWidth: style.lineWidth, background: this.theme.background, visible: style.visible !== false }
  }

  /** 線形写像の行の移行 s を変える（層の頂点を K(s) で作り直すだけ。層がまだ無ければ覚えるだけ） */
  setLinearMorph(id: number, s: number) {
    this.linearMorphs.set(id, s)
    const layer = this.linearLayers.get(id)
    if (layer && layer.morph !== s) {
      layer.update(s)
      this.dirty = true
    }
  }

  /**
   * 線形写像の行の鍵だけを替える（文書 18 の PP8。小窓の点を動かしている間。部品は前の返事のまま、層の頂点を新しい鍵で作り直す）。
   * 層が無ければ false（呼んだ側が計算を頼む）
   */
  moveLinearKeys(id: number, keys: Keys): boolean {
    const layer = this.linearLayers.get(id)
    if (!layer) return false
    layer.setKeys(keys)
    this.dirty = true
    return true
  }

  /** 線形写像の行の動かし方（LX9。自動・まっすぐ・回転として）を変える（層の頂点を作り直すだけ。計算し直さない） */
  setLinearPath(id: number, path: 'auto' | 'straight' | 'turn' | undefined) {
    const layer = this.linearLayers.get(id)
    if (!layer) return
    layer.setPath(path)
    this.dirty = true
  }

  /** 線形写像の行の出さない部品（役のビット）を変える（計算し直さない） */
  setLinearHidden(id: number, bits: number) {
    const layer = this.linearLayers.get(id)
    if (!layer) return
    layer.setHidden(bits)
    this.dirty = true
  }

  /** 線形写像の行の格子の間隔: 2D は今の方眼の目盛りの間隔、3D・まだ方眼を作っていなければ 1（D6） */
  linearGridStep(): number {
    return this.flat ? (this.flatFrame?.step ?? 1) : 1
  }

  /** 線積分の幕の節と、今の組み立て方（行の id → 節の列から作った幕・広げた先・今の μ と upTo。IV4・IV5） */
  private curtains = new Map<number, CurtainState>()
  /** 幕を広げる割合 μ と、弧長の割合 upTo（行の id → 値。μ = 0・upTo = 1 の行は入れない。作り直した図形にも入れ直す。IV5） */
  private unrolls = new Map<number, { mu: number; upTo: number }>()

  /** 節の列から作った幕の、今の組み立て方（2D 表示で平らか・広げた先・μ・upTo） */
  private curtainState(id: number, c: Curtain, inPlane: boolean, origin?: Origin): CurtainState {
    const u = this.unrolls.get(id)
    return { c, inPlane, flat: this.flat && Math.abs(c.e[2]) > 1 - 1e-9, target: this.unrollTargetOf(c, inPlane, origin), mu: u?.mu ?? 0, upTo: u?.upTo ?? 1 }
  }

  /** 広げた先（D10）: 表示範囲から決める。節は基準点 o からの差なので、表示範囲も o を引いて（文書 3 の K0） */
  private unrollTargetOf(c: Curtain, inPlane: boolean, o?: Origin): UnrollTarget | null {
    const d = this.domain
    if (!d) return null
    if (o) return unrollTarget(c, inPlane, [d.xmin - o[0], d.ymin - o[1], d.zmin - o[2]], [d.xmax - o[0], d.ymax - o[1], d.zmax - o[2]])
    return unrollTarget(c, inPlane, [d.xmin, d.ymin, d.zmin], [d.xmax, d.ymax, d.zmax])
  }

  /** 行 id の幕の面積（符号付き。節の間を直線でつないだ台形の和）。幕でなければ undefined（IV4。積分の値と比べる） */
  curtainArea(id: number): number | undefined {
    return this.curtains.get(id)?.c.area
  }

  /** 行 id の高さの色の範囲 ±q の q（高さの色を使っていなければ undefined）。式の下の色の帯の目盛りにする（IV4 の幕） */
  heightScale(id: number): number | undefined {
    const p = this.plots.get(id)
    if (p?.kind !== 'surface' || !this.styles.get(id)?.heightColor) return undefined
    const r = p.grid.uHeatRange.value
    const s = this.heatShift.get(id) ?? 0
    return Math.max(Math.abs(r.x + s), Math.abs(r.y + s))
  }

  /**
   * 幕を広げる（文書 12 の IV5）: 行 id の幕を、覚えてある節から割合 mu（0〜1。無ければ 0）・弧長の割合 upTo で組み立て直し、
   * 形だけを差し替える（計算し直さない。節 2,000 個で 0.2 ms ほど）。値は覚えておき、作り直した図形にも入れる。
   * 広げている間（μ > 0）は、その図だけ表示範囲の箱で切らない（D11。切り口の面では切る）
   */
  setCurtain(id: number, mu: number | undefined, upTo = 1) {
    const m = Math.min(1, Math.max(0, mu !== undefined && Number.isFinite(mu) ? mu : 0))
    const t = Math.min(1, Math.max(0, Number.isFinite(upTo) ? upTo : 1))
    if (m === 0 && t >= 1) this.unrolls.delete(id)
    else this.unrolls.set(id, { mu: m, upTo: t })
    this.rebuildCurtain(id)
  }

  /** 広げている（μ > 0 の）幕の行か。押して値を見るときは探さない（見えている位置と元の位置がずれる） */
  private unrolled(id: number): boolean {
    return this.curtains.has(id) && (this.unrolls.get(id)?.mu ?? 0) > 0
  }

  /** 覚えている μ・upTo・広げた先が、今の幕の形と違えば組み立て直す（形と縁の線だけを差し替える） */
  private rebuildCurtain(id: number, force = false) {
    const k = this.curtains.get(id)
    const p = this.plots.get(id)
    if (!k || p?.kind !== 'surface') return
    const u = this.unrolls.get(id) ?? { mu: 0, upTo: 1 }
    if (!force && k.mu === u.mu && k.upTo === u.upTo) return
    k.mu = u.mu
    k.upTo = u.upTo
    const m = curtainMesh(k.c, k.mu, k.target, k.flat, k.upTo)
    const geo = p.geo
    const pos = geo.getAttribute('position') as THREE.BufferAttribute
    const nrm = geo.getAttribute('normal') as THREE.BufferAttribute
    if (pos.array.length === m.positions.length && geo.index?.array === m.indices && nrm !== pos) {
      // 節の数が同じ（切らない幕）: 頂点の位置と法線だけを書き換える（三角形・格子用の座標は同じ配列）
      ;(pos.array as Float32Array).set(m.positions)
      ;(nrm.array as Float32Array).set(m.normals)
      pos.needsUpdate = true
      nrm.needsUpdate = true
      geo.boundingSphere = null
      geo.boundingBox = null
    } else {
      disposeGeometry(p.geo)
      p.geo = this.surfaceGeometry({ positions: m.positions, normals: m.normals, indices: m.indices, gridCoords: m.gridCoords, complexValues: new Float32Array(0), lod: null, lodIndices: new Uint32Array(0) } as unknown as MeshData)
      this.applyLod(p)
      if (p.stencil) p.stencil.inc.geometry = p.stencil.dec.geometry = p.geo
      this.applyHeat(id)
    }
    const line = p.outlines.find((l) => !l.userData.dashed)
    if (line) {
      const o = this.curtainOutline(m, k.flat, k.mu)
      line.geometry.dispose()
      line.geometry = this.curveGeometry(o.pts)
      line.userData.curtain = o
    }
    this.curtainLineColors(id)
    this.applyCurtainClip(id)
    this.sceneChanged = true
    this.dirty = true
  }

  /**
   * 幕の縁の線: 底の縁・上の縁と、走りの両端の縦の辺（今までの像集合の幕の縁と同じ）。2D 表示で平ら（flat）なら、μ = 0 では底だけ
   * （上の縁と縦の辺は底に重なる）。values は点ごとの高さ（2D 表示では、縁の線を値の色で塗る。IV5 の 6）
   */
  private curtainOutline(m: CurtainMesh, flat: boolean, mu: number): { pts: Float32Array; values: Float32Array } {
    const pts: number[] = []
    const vals: number[] = []
    const hs = m.gridCoords
    // 縁の線の点 k の高さ: 縁の線は節ごとの点（走りの間は NaN）なので、NaN を数えずに節の番号を進める
    const heights = (line: Float32Array) => {
      const out: number[] = []
      let node = 0
      for (let k = 0; k < line.length; k += 3) {
        if (!Number.isFinite(line[k])) out.push(NaN)
        else out.push(hs[6 * node++ + 5])
      }
      return out
    }
    const hb = heights(m.bottom)
    const push = (a: Float32Array, h: number[]) => {
      if (pts.length > 0) {
        pts.push(NaN, NaN, NaN)
        vals.push(NaN)
      }
      for (let i = 0; i < a.length; i++) pts.push(a[i])
      vals.push(...h)
    }
    push(m.bottom, hb)
    if (!flat || mu > 0) {
      push(m.top, hb)
      // 走りの両端の縦の辺（縁の線の NaN の区切りから走りの端を探す）
      const ok = (k: number) => Number.isFinite(m.bottom[k])
      for (let k = 0; k < m.bottom.length; k += 3) {
        if (!ok(k) || (k > 0 && ok(k - 3) && k + 3 < m.bottom.length && ok(k + 3))) continue
        pts.push(NaN, NaN, NaN, m.bottom[k], m.bottom[k + 1], m.bottom[k + 2], m.top[k], m.top[k + 1], m.top[k + 2])
        vals.push(NaN, hb[k / 3], hb[k / 3])
      }
    }
    return { pts: new Float32Array(pts), values: new Float32Array(vals) }
  }

  /**
   * 幕の縁の線の色: 2D 表示で平らな幕は、縁の線を高さの値の色（発散型。面と同じ範囲・段）で塗る。μ = 0 では幕が線に重なるので、
   * 値の色で塗った曲線に見える（IV5 の 6）。3D 表示は式の色のまま
   */
  private curtainLineColors(id: number) {
    const k = this.curtains.get(id)
    const p = this.plots.get(id)
    const style = this.styles.get(id)
    if (!k || p?.kind !== 'surface' || !style) return
    const line = p.outlines.find((l) => !l.userData.dashed)
    if (!line) return
    const o = line.userData.curtain as { pts: Float32Array; values: Float32Array } | undefined
    // 被積分関数の曲面から色の範囲を借りている（曲面を同じ色で塗って出している。IV6）間は、縁の線を同じ色で塗っても見えないので式の色
    if (k.flat && o && style.heightRangeOf === undefined) {
      // colorCurve は点ごとに 3 つの並びの 1 つ目を読む
      const v3 = new Float32Array(3 * o.values.length)
      for (let i = 0; i < o.values.length; i++) v3[3 * i] = o.values[i]
      line.userData.values = { pts: o.pts, v: v3, range: this.heightRangeOf(id, true) ?? [-1, 1], diverging: true }
    } else line.userData.values = null
    const material = line.material as LineMaterial
    material.color.copy(this.colorCurve(line, style) ? new THREE.Color(1, 1, 1) : new THREE.Color(style.color))
    this.dirty = true
  }

  /** 広げている幕（μ > 0）は表示範囲の箱で切らない（D11）。切り取り面の数は変えず、箱の面だけを遠くの面に置き換える（シェーダーを作り直さない） */
  private applyCurtainClip(id: number) {
    const p = this.plots.get(id)
    if (p?.kind !== 'surface' || !this.curtains.has(id)) return
    const planes = this.unrolled(id) ? this.openPlanes : this.clipPlanes
    ;((p.group.children[0] as THREE.Mesh).material as THREE.Material).clippingPlanes = planes
    for (const l of p.outlines) (l.material as THREE.Material).clippingPlanes = planes
    this.dirty = true
  }

  /**
   * 幕（IV4）の曲面のメッシュ（覚えている μ・upTo で組み立てる。IV5）。2D 表示で幕が縦の向きなら、平面の中に作る（真上から見ると線）。
   * 境目の線は curtainOutline
   */
  private curtainData(src: MeshData, k: CurtainState): { mesh: MeshData; outline: { pts: Float32Array; values: Float32Array } } {
    const m = curtainMesh(k.c, k.mu, k.target, k.flat, k.upTo)
    const o = this.curtainOutline(m, k.flat, k.mu)
    const mesh: MeshData = {
      ...src,
      positions: m.positions,
      normals: m.normals,
      indices: m.indices,
      lodIndices: new Uint32Array(0),
      lod: null,
      gridCoords: m.gridCoords,
      complexValues: new Float32Array(0),
      curve: false,
      solid: false,
      heat: false,
      params: [],
      transform: null,
      transformOnly: false,
      valueRange: null,
      diverging: false,
      volume: undefined,
      gpu2d: undefined,
      gpu3d: undefined,
      raster: undefined,
      // 縁の線が空（通して再生の ② の始め。upTo = 0）でも線の物を作っておく（後で rebuildCurtain が形だけ差し替える。IV6）
      outline: o.pts.length > 0 ? o.pts : new Float32Array([NaN, NaN, NaN]),
      outlineValues: undefined,
      outlineDashed: undefined,
      vectorArrows: false,
      target: undefined,
      outlineTarget: undefined,
      outlineDashedTarget: undefined,
    }
    return { mesh, outline: o }
  }

  /** 回転中の形を、表示座標で記録する。 */
  recordRotationTrail(id: number, angles: number[], center: number[]) {
    const plot = this.plots.get(id)
    const style = this.styles.get(id)
    if (!plot || !style || !mainPlotVisible(plot, style)) return
    const now = performance.now()
    let trail = this.rotationTrails.get(id)
    if (trail) {
      const previousAngles = trail.angles
      const delta = Math.max(0, ...angles.map((a, i) => {
        const d = Math.abs((a - (previousAngles[i] ?? 0)) % 360)
        return Math.min(d, 360 - d)
      }))
      const previousCenter = trail.center
      const centerMoved = center.length !== previousCenter.length || center.some((v, i) => v !== previousCenter[i])
      if ((delta < 0.01 && !centerMoved) || (now - trail.at < (plot.kind === 'surface' ? 240 : 160) && delta < 8)) return
    }
    if (plot.kind === 'surface') {
      const surface = trail?.kind === 'surface' ? trail.surface : new RotationSurfaceTrail()
      const mesh = plot.group.children[0] as THREE.Mesh
      const geo = (plot.geo.userData.lod as THREE.BufferGeometry | undefined) ?? plot.geo
      const volume = plot.volume?.u
      const region = !geo.index?.count && volume?.uRegion.value
        ? regionTrailTriangles(volume)
        : undefined
      if (!surface.record(mesh, geo, plot.cap, region, style.color, this.clipPlanes, this.transparency)) return
      if (!surface.group.parent) this.root.add(surface.group)
      this.rotationTrails.set(id, { kind: 'surface', surface, angles: [...angles], center: [...center], at: now })
      this.dirty = true
      return
    }

    const lines: number[] = []
    let dots: number[] = []
    const pts = this.curvePts.get(id)
    if (!pts) return
    const step = Math.max(1, Math.ceil(pts.length / (3 * 256)))
    let previous = -1
    for (let i = 0; i < pts.length; i += 3) {
      if (!Number.isFinite(pts[i]) || !Number.isFinite(pts[i + 1]) || !Number.isFinite(pts[i + 2])) {
        previous = -1
      } else if (previous < 0 || i - previous >= 3 * step || !Number.isFinite(pts[i + 3])) {
        if (previous >= 0 && lines.length < 6 * 384 &&
            (pts[previous] !== pts[i] || pts[previous + 1] !== pts[i + 1] || pts[previous + 2] !== pts[i + 2])) {
          lines.push(pts[previous], pts[previous + 1], pts[previous + 2], pts[i], pts[i + 1], pts[i + 2])
        }
        previous = i
      }
    }
    const points = plot.dots.userData.pos as number[]
    const stride = Math.max(1, Math.ceil(points.length / (3 * 128))) * 3
    for (let i = 0; i < points.length; i += stride) dots.push(points[i], points[i + 1], points[i + 2])
    const lonePoint = lines.length === 0 && dots.length === 3 ? dots : undefined
    if (lonePoint && trail?.kind === 'curve' && trail.lastPoint) {
      lines.push(...trail.lastPoint, ...lonePoint)
      dots = []
    }
    if (!lines.length && !dots.length) return
    if (trail?.kind !== 'curve') {
      const appearance = { color: style.color, transparent: true, opacity: 0.26, depthWrite: false, clippingPlanes: this.clipPlanes }
      const strokes = new THREE.LineSegments(new THREE.BufferGeometry(), new THREE.LineBasicMaterial(appearance))
      const points = new THREE.Points(new THREE.BufferGeometry(), new THREE.PointsMaterial({ ...appearance, size: 3, sizeAttenuation: false }))
      strokes.raycast = points.raycast = () => {}
      this.atOrigin(id, strokes)
      this.atOrigin(id, points)
      this.root.add(strokes, points)
      trail = { kind: 'curve', lines: strokes, dots: points, frames: [], angles, center, at: now }
      this.rotationTrails.set(id, trail)
    }
    trail.angles = [...angles]
    trail.center = [...center]
    trail.at = now
    trail.lastPoint = lonePoint
    trail.frames.push({ lines: new Float32Array(lines), dots: new Float32Array(dots) })
    if (trail.frames.length > TRAIL_FRAMES) trail.frames.shift()
    for (const kind of ['lines', 'dots'] as const) {
      const positions = new Float32Array(trail.frames.reduce((n, frame) => n + frame[kind].length, 0))
      let offset = 0
      for (const frame of trail.frames) {
        positions.set(frame[kind], offset)
        offset += frame[kind].length
      }
      const geometry = new THREE.BufferGeometry()
      geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
      trail[kind].geometry.dispose()
      trail[kind].geometry = geometry
    }
    this.dirty = true
  }

  clearRotationTrail(id: number) {
    const trail = this.rotationTrails.get(id)
    if (!trail) return
    if (trail.kind === 'surface') {
      this.root.remove(trail.surface.group)
      trail.surface.dispose()
    } else {
      for (const object of [trail.lines, trail.dots]) {
        this.root.remove(object)
        object.geometry.dispose()
        object.material.dispose()
      }
    }
    this.rotationTrails.delete(id)
    this.dirty = true
  }

  clearRotationTrails() {
    for (const id of this.rotationTrails.keys()) this.clearRotationTrail(id)
  }

  /**
   * 座標系を使う式の、移行のスライダーの値 s（0〜1）を変える。位置を (1 − s) q + s T(q) に書き換えて、形だけを差し替える
   * （式は計算し直さない）。座標系を使わない式では、値を覚えるだけ
   */
  setMorph(id: number, s: number) {
    // 線形写像の行を選んだ式（文書 14 の LX5）は 0〜段の数
    const v = Math.min(this.linearKeys.get(id)?.k ?? 1, Math.max(0, s))
    if (this.morphValues.get(id) === v) return
    this.morphValues.set(id, v)
    const m = this.morphSources.get(id)
    const style = this.styles.get(id)
    if (m && style) {
      const mm = this.morphed(id, m)
      this.applyPlot(id, mm, style)
      this.notePickData(id, mm)
    }
  }

  // ---- 線形写像の行を選んだ式（文書 14 の LX5）: 頂点に鍵の行列 K(s) を掛けて動かす（式は計算し直さない） ----

  /** 線形写像の行を座標系に選んだ式の鍵（式の id → 鍵。写される式の id で覚える） */
  private linearKeys = new Map<number, Keys>()

  /**
   * 線形写像の行を座標系に選んだ式の鍵を覚える（null なら忘れる）。行の行列が変わったら、形を作り直さずに鍵を掛け直す。
   * 画面側は、写される式の結果を置く前（setPlot の前）と、線形写像の行の結果が来たときに呼ぶ
   */
  setLinearKeys(id: number, keys: Keys | null) {
    if ((this.linearKeys.get(id) ?? null) === keys) return
    if (keys) this.linearKeys.set(id, keys)
    else this.linearKeys.delete(id)
    const m = this.morphSources.get(id)
    const style = this.styles.get(id)
    if (!keys || !m || !style) return
    // 段の数が減ったら、移行の値を丸め直す
    const s = this.morphValues.get(id)
    if (s !== undefined && s > keys.k) this.morphValues.set(id, keys.k)
    const mm = this.morphed(id, m)
    this.applyPlot(id, mm, style)
    this.notePickData(id, mm)
  }

  /**
   * 鍵 K(s) で動かした形（位置・粗い版・縁の線・破線・添えの線・穴・印・極限の印）。面の法線は余因子行列で移し、
   * 潰れて 0 になった法線があれば三角形から作り直す（2.2）。s = 0 は計算エンジンの形のまま
   */
  private keyed(mesh: MeshData, keys: Keys, s: number): MeshData {
    const K = keyAt(keys, s)
    if (isIdentityKey(K)) return mesh
    const o = mesh.origin
    const move = (q?: Float32Array) => (q ? applyKeyFrom(q, K, o) : q)
    const positions = applyKeyFrom(mesh.positions, K, o)
    const surface = !mesh.curve && mesh.indices.length > 0
    const normals = surface ? (moveNormals(mesh.normals, K) ?? vertexNormals(positions, mesh.indices)) : mesh.normals
    // 粗い版は「軽さ優先」（とベンチマーク）でしか描かないので、ほかの設定では動かさずに捨てる（morphed と同じ）
    const lodUsed = this.quality.mode === 'light' || this.benchStage !== null
    const lod = mesh.lod
      ? lodUsed
        ? (() => {
            const lp = applyKeyFrom(mesh.lod.positions, K, mesh.lod.origin ?? o)
            return { ...mesh.lod, positions: lp, normals: moveNormals(mesh.lod.normals, K) ?? vertexNormals(lp, mesh.lod.indices) }
          })()
        : null
      : mesh.lod
    return {
      ...mesh,
      positions,
      normals,
      // 格子線は元の座標の値に沿って引く（写した後の格子に沿った線になる。座標系の道と同じ）
      gridCoords: mesh.gridCoords.length > 0 || !surface ? mesh.gridCoords : mesh.positions,
      lod,
      outline: move(mesh.outline),
      outlineDashed: move(mesh.outlineDashed),
      extra: move(mesh.extra),
      holes: move(mesh.holes),
      limitPoint: move(mesh.limitPoint),
      marks: move(mesh.marks),
      limitSource: move(mesh.limitSource),
    }
  }

  /**
   * 座標系の格子（座標曲線。計画 S39）を描く・消す（`q` が null なら消す）。`q` は元の位置（座標の値）、`target` は移した先
   * （点の列。線の間は NaN）。移行の値 `s` で混ぜて描く。枠・方眼より少し濃い色の細い線で、表示範囲・切り口で切る
   */
  setCoordGrid(cid: number, q: Float32Array | null, target: Float32Array | null, s: number) {
    const old = this.coordGrids.get(cid)
    if (old) {
      old.line.geometry.dispose()
      ;(old.line.material as THREE.Material).dispose()
      this.root.remove(old.line)
      this.coordGrids.delete(cid)
    }
    this.dirty = true
    if (!q || !target || q.length !== target.length) return
    const mat = new THREE.LineBasicMaterial({ color: this.theme.box, transparent: true, opacity: 0.55, clippingPlanes: this.clipPlanes })
    const line = new THREE.LineSegments(new THREE.BufferGeometry(), mat)
    line.raycast = () => {} // 視点の操作の「カーソルの下の図形」には使わない
    line.frustumCulled = false
    this.root.add(line)
    const g = { line, q, target, s: -1 }
    this.coordGrids.set(cid, g)
    this.setCoordGridMorph(cid, s)
  }

  /** 座標系の格子の移行の値を変える（形だけを差し替える） */
  setCoordGridMorph(cid: number, s: number) {
    const g = this.coordGrids.get(cid)
    if (!g || g.s === s) return
    g.s = s
    const pts = mixPositions(g.q, g.target, Math.min(1, Math.max(0, s)))
    // 点の列を、隣り合う 2 点ずつの線分にする（NaN の所は線を切る）
    const ok = (k: number) => Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2])
    const seg: number[] = []
    for (let k = 0; k + 5 < pts.length; k += 3) {
      if (ok(k) && ok(k + 3)) for (let j = 0; j < 6; j++) seg.push(pts[k + j])
    }
    g.line.geometry.dispose()
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.Float32BufferAttribute(seg, 3))
    g.line.geometry = geo
    this.dirty = true
  }

  /** 移行のスライダーの値で位置を混ぜた形。s = 0 なら、計算エンジンが返した位置と法線をそのまま使う */
  private morphed(id: number, m: { mesh: MeshData; weld: Int32Array | null }): MeshData {
    const { mesh } = m
    const s = this.morphValues.get(id) ?? 0
    const keys = this.linearKeys.get(id)
    if (keys) return this.keyed(mesh, keys, s)
    const target = mesh.target?.length === mesh.positions.length ? mesh.target : undefined
    const positions = target ? mixPositions(mesh.positions, target, s) : mesh.positions
    const surface = !mesh.curve && mesh.indices.length > 0
    let normals = mesh.normals
    if (target && surface && s > 0) {
      normals = vertexNormals(positions, mesh.indices)
      // s = 1 では、周期のある座標の継ぎ目（φ = 0 と 2π）で同じ点になる頂点の法線をそろえる
      if (s >= 1) weldNormals(normals, (m.weld ??= weldGroups(target, mesh.indices)))
    }
    // 粗い版は「軽さ優先」（とベンチマーク）でしか描かないので、ほかの設定では混ぜずに捨てる（平らに広げるの ▶ で 1 コマごとに法線まで作っていた）
    const lodUsed = this.quality.mode === 'light' || this.benchStage !== null
    const lod =
      mesh.lod && mesh.lod.target && mesh.lod.target.length === mesh.lod.positions.length && s > 0
        ? lodUsed
          ? (() => {
              const lp = mixPositions(mesh.lod.positions, mesh.lod.target, s)
              return { ...mesh.lod, positions: lp, normals: vertexNormals(lp, mesh.lod.indices) }
            })()
          : null
        : mesh.lod
    const mix = (q?: Float32Array, t?: Float32Array) => (q && t ? mixPositions(q, t, s) : q)
    return {
      ...mesh,
      positions,
      normals,
      // 格子線は座標の値に沿って引く（座標系の格子に沿った線になる）
      gridCoords: mesh.gridCoords.length > 0 || !surface ? mesh.gridCoords : mesh.positions,
      lod,
      outline: mix(mesh.outline, mesh.outlineTarget),
      outlineDashed: mix(mesh.outlineDashed, mesh.outlineDashedTarget),
      extra: mix(mesh.extra, mesh.extraTarget),
      holes: mix(mesh.holes, mesh.holesTarget),
      limitPoint: mix(mesh.limitPoint, mesh.limitPointTarget),
      marks: mix(mesh.marks, mesh.marksTarget),
      limitSource: mix(mesh.limitSource, mesh.limitSourceTarget),
    }
  }

  private applyPlot(id: number, mesh: MeshData, style: PlotStyle) {
    this.sceneChanged = true
    this.notMotion = true
    // 頂点を送る基準点（文書 3 の K0）。下で作る物（添えの線・穴の印など）は、これを見て position を決める
    if (isZeroOrigin(mesh.origin)) this.plotOrigins.delete(id)
    else this.plotOrigins.set(id, mesh.origin!)
    // 2D の塗り分け・高さの色の値（格子用の座標の 3 つ目）は、格子用の座標が無ければ頂点の z（基準点の縦からの差）
    if (!this.flat && mesh.gridCoords.length === 0 && mesh.origin && mesh.origin[2] !== 0) this.heatShift.set(id, mesh.origin[2])
    else this.heatShift.delete(id)
    const old = this.plots.get(id)
    const kind = mesh.curve ? 'curve' : 'surface'
    // 同じ種類なら、材質（シェーダー）はそのまま使い、形のデータだけ差し替える。
    // 回転を再生しているときなど、毎フレーム形が変わるときに軽くなる
    if (old && old.kind === kind) {
      if (old.kind === 'curve') {
        old.line.geometry.dispose()
        old.line.geometry = this.curveGeometry(mesh.positions)
        this.setCurveValues(old.line, mesh)
        // 点の数が変わるので、点の印は作り直す（3D の球の材質はそのまま使う。2D の平らな円は色を引き継ぐ）
        const prev = old.dots
        const scale = prev.userData.scale as number
        const color = prev instanceof THREE.InstancedMesh ? prev.material.color.getHex() : (prev.userData.color as number)
        const keep = !this.flat && prev instanceof THREE.InstancedMesh ? prev.material : null
        old.line.remove(prev)
        if (keep) prev.dispose()
        else this.disposeDots(prev, this.retired) // 材質は次に描いた後で捨てる（retired。▶ でシェーダーを組み立て直さないように）
        old.dots = this.makeDots(mesh.positions, () => keep ?? this.dotMaterial(), scale, color)
        old.line.add(old.dots)
        this.colorIfsDots(old.line, old.dots, this.styles.get(id))
      } else {
        if (!mesh.gridSide || !updateGrid(old.geo, mesh)) {
          disposeGeometry(old.geo)
          old.geo = this.surfaceGeometry(mesh)
        }
        this.applyLod(old)
        old.uvSpan = mesh.params.length >= 2 ? mesh.paramSpan : null
        old.solid = mesh.solid
        old.vivid = mesh.vivid === true
        old.diverging = mesh.diverging === true
        this.applyValueRange(old.grid, mesh)
        old.heat = mesh.heat // 塗り方（uHeat）と色の範囲は setStyle の applyHeat で入れる
        old.paint = paintOf(mesh) // 手で書いた色の範囲は setStyle で入れる
        if (old.stencil) old.stencil.inc.geometry = old.stencil.dec.geometry = old.geo
        this.setOutlines(old, mesh)
        this.setVolume(old, mesh)
      }
    } else {
      // 線形写像の行の移行 s は、画面側が setPlot の前に入れてある（作り直しで消さない）
      const linearMorph = this.linearMorphs.get(id)
      // 通過範囲の層は図の種類（線・面）に関わらず同じなので、作り直しで消さない
      const shell = this.shells.get(id)
      this.shells.delete(id)
      this.removePlot(id, true)
      if (shell) this.shells.set(id, shell)
      if (linearMorph !== undefined) this.linearMorphs.set(id, linearMorph)
      if (mesh.curve) {
        this.setCurve(id, mesh.positions)
        const p = this.plots.get(id)
        if (p?.kind === 'curve') {
          this.setCurveValues(p.line, mesh)
          this.colorIfsDots(p.line, p.dots, this.styles.get(id))
        }
      } else this.setSurface(id, mesh)
    }
    const plot = this.plots.get(id)
    if (plot) {
      plot.isLimit = mesh.isLimit
      plot.faint = mesh.faint
      // 基準点（文書 3 の K0）。作り直さずに使い回す物は、前の基準点から置き直す。縦は applyLift が持ち上げと一緒に決める
      const obj = plot.kind === 'surface' ? plot.group : plot.line
      const o = this.plotOrigins.get(id)
      if (o || obj.userData.origin) {
        obj.position.x = o?.[0] ?? 0
        obj.position.y = o?.[1] ?? 0
        if (o) obj.userData.origin = o
        else delete obj.userData.origin
      }
    }
    this.updateStencil(id)
    this.setLimitSource(id, mesh.limitSource)
    this.setHoles(id, mesh)
    this.setExtras(id, mesh.extra, mesh.extraLight, mesh.extraInk)
    this.setPlotLabels(id, mesh)
    this.setDiagramNodes(id, mesh.diagramNodes)
    this.setBranches(id, mesh.branchLines, mesh.branchParts)
    this.setLocus(id, mesh.locus, style)
    this.setMultiPaths(id, mesh.multiPaths, mesh.multiPathValues)
    this.setGeodesics(id, mesh.geodesic)
    this.scenes.set(id, mesh.scene, this.plotOrigins.get(id), style)
    this.setNeighborhood(id, mesh)
    // 描画の方法（式の ⚙。自動なら端末で決める）で、GPU の描き方を使うか
    this.syncGpu2d(id, mesh, wantGpu(style.render, '2d'), style.render === 'gpu')
    this.syncFractal(id, mesh)
    this.syncGpu3d(id, mesh, wantGpu(style.render, '3d'), style.render === 'gpu')
    this.syncDe(id, mesh)
    this.syncRaster(id, mesh)
    this.setStyle(id, style)
    this.applyLift(id)
    // 高さの色の範囲をこの行から借りている行（IV3 の heightRangeOf）は、範囲を決め直す
    for (const [other, st] of this.styles) if (other !== id && st.heightRangeOf === id) this.applyHeat(other)
  }

  /** 描画先が途中の画像のときのシェーダーを、裏で組み立てさせるための小さな描画先（中身は使わない） */
  private compileTarget = new THREE.WebGLRenderTarget(1, 1)
  /** 途中の画像向けのシェーダーも組み立て済みの材質（光線の層・霧の箱。材質の作り直し（needsUpdate）のときは消す） */
  private targetReady = new WeakSet<THREE.Material>()
  /** 前に描いたコマで、SurfaceTransparency が途中の画像に描いたか */
  private targetsInUse = false

  /**
   * obj の材質のシェーダーを、画面に出す前に裏で組み立てる（終わったら解決する）。
   * 半透明の面がある・印を面の陰に隠すときは、SurfaceTransparency が途中の画像（render target）に描く。three.js は描画先が画像だと
   * 色空間・トーンマッピングの違う別のシェーダーを使うので、画面向けだけを組み立てると、初めて描くコマで画面のスレッドを止めて組み立てる
   * （光線のシェーダーは Windows の Chrome（D3D）で数秒。サンプル「球 → トーラス」で 4 秒固まった）。
   * そこで、途中の画像に描いている間（targets）は画像向けも同時に組み立て始め、画面向けを待った後、画像向けも待つ。
   * 描いていない間は画面向けだけ（GPU のプロセスはシェーダーを順に組み立てるので、要らない分を組み立てると、後の組み立てが待たされる。
   * コーヒーカップの巨大なシェーダーの画像向けを組み立てると、次のサンプルで 17 秒固まった）。後で使い始めたら ensureTargetShaders で組み立てる
   */
  private compileAsync(obj: THREE.Object3D, targets = !this.flat && this.targetsInUse): Promise<unknown> {
    this.compiling++
    return this.compileAsyncInner(obj, targets).finally(() => this.compiling--)
  }

  /**
   * 裏で組み立てているシェーダーの数（compileAsync を呼んで、まだ終わっていないもの）。一覧の一括の試し（?bench=1&set=catalog）が、
   * 組み立てが終わって霧の箱・光線の層が画面に出るまで待つのに使う（文書 22 の RC9。Windows の Chrome で最初の霧の箱は 1 秒ほど）
   */
  get shadersCompiling(): number {
    return this.compiling
  }
  private compiling = 0

  private compileAsyncInner(obj: THREE.Object3D, targets: boolean): Promise<unknown> {
    const r = this.renderer
    const prev = r.getRenderTarget()
    if (targets) {
      // compile は呼んだ時点の描画先でシェーダーを選び、組み立てを始めるだけ（待たない）。
      // 半透明の面は、重ねる段と同じ出力 2 つの描画先で先に組み立てる（SurfaceTransparency.compileTargetFor）
      obj.traverse((o) => {
        const m = (o as THREE.Mesh).material
        const to = m && !Array.isArray(m) ? this.transparency.compileTargetFor(m) : null
        if (!to) return
        r.setRenderTarget(to)
        r.compile(o, this.camera, this.scene)
      })
      r.setRenderTarget(this.compileTarget)
      r.compile(obj, this.camera, this.scene)
      r.setRenderTarget(prev)
    }
    return r.compileAsync(obj, this.camera, this.scene).then(() => {
      if (!targets) return
      // 画像向けは画面向けと並んで組み立て済みのことが多い（もう一度選んで、終わるのを待つ）
      const keep = r.getRenderTarget()
      r.setRenderTarget(this.compileTarget)
      const wait = r.compileAsync(obj, this.camera, this.scene)
      r.setRenderTarget(keep)
      return wait.then(() => obj.traverse((o) => {
        const m = (o as THREE.Mesh).material
        if (m && !Array.isArray(m)) this.targetReady.add(m)
      }))
    })
  }

  /**
   * 途中の画像に描くコマの前に: 見えている光線の層・霧の箱で、画像向けのシェーダーがまだ無いものは、組み立て終わるまで隠す
   * （光線の層はメッシュの面を見せる）。隠さないと、そのコマで画面のスレッドを止めて組み立てる
   */
  private ensureTargetShaders() {
    for (const [id, layer] of this.gpu3d) {
      if (!layer.ready || !layer.mesh.visible || this.targetReady.has(layer.mat)) continue
      layer.ready = false
      this.root.remove(layer.mesh)
      const st = this.styles.get(id)
      if (st) this.styleGpu3d(id, st)
      const show = () => {
        if (this.gpu3d.get(id) !== layer || layer.ready) return
        layer.ready = true
        this.root.add(layer.mesh)
        const s = this.styles.get(id)
        if (s) this.setStyle(id, s)
        this.dirty = true
      }
      this.compileAsync(layer.mesh, true).then(show, show)
    }
    for (const p of this.plots.values()) {
      if (p.kind !== 'surface' || !p.volume || !p.group.visible) continue
      const box = p.volume.box
      if (box.parent !== p.group || this.targetReady.has(box.material as THREE.Material)) continue
      p.group.remove(box)
      const show = () => {
        if (p.volume?.box !== box || box.parent) return
        p.group.add(box)
        this.dirty = true
      }
      this.compileAsync(box, true).then(show, show)
    }
  }

  /** 画素ごとの 2D の描き方の平面を、届いた結果に合わせて作る・作り直す・捨てる（GLSL が同じなら材質をそのまま使う） */
  private syncGpu2d(id: number, mesh: MeshData, want: boolean, forced: boolean) {
    let info = this.flat && want ? mesh.gpu2d : undefined
    // 自動のときに、メッシュに決まった式（端末で決まった・前に測った同じ GLSL）
    if (info && !forced && this.autoRejected(id, info.glsl, '2d', this.againWith(id, { gpu2d: info }))) info = undefined
    const old = this.gpu2d.get(id)
    // 四角形は表示範囲（2D で画面に合わせるときは計算する範囲。VW2）
    const d = this.planeRect()
    if (!info || !d) {
      if (old) this.removeGpu2d(id)
      return
    }
    const key = `${d.xmin},${d.xmax},${d.ymin},${d.ymax}`
    if (old && old.glsl === info.glsl) {
      if (old.key !== key) {
        setGpu2dRect(old.mesh, d)
        old.key = key
      }
      // 回転・断面・パラメータは uniform（GLSL は同じ）
      setGpu2dUniforms(old.mat.uniforms as Gpu2dUniforms, info, this.freshParams(info))
      old.base = info.affine.slice()
      old.frame = info.frame ?? null
      this.applyTiltAffine(id, old)
      this.resetGpuHidden(id, old, info.hidden, info.affine.length, (old.mat.uniforms as Gpu2dUniforms).uPb)
      old.params = info.params
      old.forced = forced
      this.dirty = true
      if (forced && old.deciding) this.showGpu2d(id, old, false) // 測っている途中で、画素ごと（GPU）を選んだ
      else if (!forced && old.ready && !this.gpuAccepted.has(old.glsl)) {
        // 画素ごと（GPU）から自動に戻した: まだ測っていない GLSL なら、出すのをやめて測る
        old.ready = false
        this.root.remove(old.mesh)
        const st = this.styles.get(id)
        if (st) this.setStyle(id, st)
        this.settleGpu2d(id, old)
      }
      return
    }
    if (old) this.removeGpu2d(id)
    const value = info.fill === 'value'
    const mat = value ? value2dMaterial(info) : gpu2dMaterial(info)
    setGpu2dUniforms(mat.uniforms as Gpu2dUniforms, info, this.freshParams(info))
    ;(mat.uniforms as Gpu2dUniforms).uPos.value = value ? this.paintPos : this.flatPos
    const m = gpu2dMesh(mat, d)
    const layer: Gpu2dLayer = { mesh: m, mat, glsl: info.glsl, key, eq: info.eq, ready: false, params: info.params, forced, deciding: false, value, hidden: [], dims: 0, shift: [], base: info.affine.slice(), frame: info.frame ?? null }
    this.applyTiltAffine(id, layer)
    this.resetGpuHidden(id, layer, info.hidden, info.affine.length, (mat.uniforms as Gpu2dUniforms).uPb)
    this.gpu2d.set(id, layer)
    // GLSL が変わったとき（式を書き換えた・パラメータを畳み込んだ式でスライダーを動かした）は、コンパイルを裏で行い
    // （KHR_parallel_shader_compile。無い環境ではその場で）、終わるまでは今までのメッシュの線・面を見せる
    const show = () => {
      if (this.gpu2d.get(id) !== layer) return // 待っている間に、次の結果が来た・式が消えた
      this.settleGpu2d(id, layer)
    }
    this.compileAsync(m).then(show, show)
  }

  /** 組み立て終えた 2D の平面を出す。自動のときは、画面に出す前に測って決める（メッシュなら出さずに捨てる） */
  private settleGpu2d(id: number, layer: Gpu2dLayer) {
    if (layer.forced) return this.showGpu2d(id, layer, false)
    layer.deciding = true
    // 測り直しを待つ間に表示範囲が変わると平面を作り直すので、測るときの平面を読む
    const t = {
      get mesh() {
        return layer.mesh
      },
    }
    this.autoDecide(id, layer.glsl, t, '2d', () => this.gpu2d.get(id) === layer && layer.deciding, (gpu, probed) => {
      layer.deciding = false
      if (gpu) return this.showGpu2d(id, layer, probed)
      this.removeGpu2d(id)
      const st = this.styles.get(id)
      if (st) this.setStyle(id, st)
      if (probed) this.renderScene()
    })
  }

  private showGpu2d(id: number, layer: Gpu2dLayer, probed: boolean) {
    layer.deciding = false
    layer.ready = true
    this.root.add(layer.mesh)
    const st = this.styles.get(id)
    if (st) this.styleGpu2d(id, st)
    // 測ったときは左下を塗ったので、画面に出る前に、ふつうの絵で描き直す
    if (probed) this.renderScene()
    this.dirty = true
  }

  /**
   * 画素ごとの値の画像の層を、届いた結果に合わせて作り直す・捨てる（文書 4 の B0）。2D 表示だけ。
   * 画像は自分の範囲（rect）に貼るので、表示範囲を動かしても、新しい画像が届くまでは古い画像がその場所に残る
   */
  private syncRaster(id: number, mesh: MeshData) {
    const info = this.flat ? mesh.raster : undefined
    this.removeRaster(id)
    if (!info || info.w <= 0 || info.h <= 0) return
    const tex = rasterTexture(info, this.renderer.extensions.has('OES_texture_float_linear'))
    const mat = rasterMaterial(info, tex)
    this.applyRasterOptions(mat, info, this.styles.get(id), id)
    const m = rasterMesh(mat, info.rect, info.shape)
    m.visible = this.styles.get(id)?.visible !== false
    this.rasters.set(id, { mesh: m, mat, tex, info })
    this.root.add(m)
    this.syncBlobs(id, info)
    // 断面の積み重ねを出している間は隠す（SL9）
    if (this.flowStacks.has(id)) this.styleFlowStack(id)
    this.dirty = true
  }

  /**
   * 点のかたまりの層を、画像と一緒に作り直す（前のコマの位置を続けて見せる）。
   * 点ごとの市松の組（info.blobClass。B9 の「一面に」）があれば、中の点を組ごとに白・橙で塗る（中 3 画素）。無ければかたまり（中 2.5 画素・白）
   */
  private syncBlobs(id: number, info: RasterInfo) {
    const frame = this.blobFrames.get(id) ?? 0
    this.removeBlobs(id)
    const data = info.blobs
    if (!data || data.length === 0 || data.length % (2 * BLOB_FRAMES) !== 0) return
    const n = data.length / (2 * BLOB_FRAMES)
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(new Float32Array(n * 3), 3))
    const cls = info.blobClass && info.blobClass.length === n ? info.blobClass : undefined
    if (cls) {
      // 頂点の色は線形の色空間で読まれるので、sRGB の 2 色を線形に直して入れる
      const pair = [SHEET_WHITE, SHEET_ORANGE].map((c) => new THREE.Color().setRGB(c[0], c[1], c[2], THREE.SRGBColorSpace))
      const col = new Float32Array(n * 3)
      for (let i = 0; i < n; i++) {
        const c = pair[cls[i] === 1 ? 1 : 0]
        col[i * 3] = c.r
        col[i * 3 + 1] = c.g
        col[i * 3 + 2] = c.b
      }
      geo.setAttribute('color', new THREE.BufferAttribute(col, 3))
    }
    const dot = (size: number, color: number, order: number, vertexColors = false) => {
      const p = new THREE.Points(geo, new THREE.PointsMaterial({ size, color, sizeAttenuation: false, depthTest: false, vertexColors }))
      p.renderOrder = order
      p.frustumCulled = false
      return p
    }
    const group = new THREE.Group()
    if (cls) group.add(dot(5 * this.basePixelRatio, 0x111111, 10), dot(3 * this.basePixelRatio, 0xffffff, 11, true))
    else group.add(dot(5 * this.basePixelRatio, 0x111111, 10), dot(2.5 * this.basePixelRatio, 0xffffff, 11))
    group.visible = this.styles.get(id)?.visible !== false
    // かたまりの位置は基準点からの差（文書 3 の K0）
    this.atOrigin(id, group)
    const b = { group, geo, data, n, frame }
    this.blobs.set(id, b)
    this.placeBlobs(b)
    this.root.add(group)
  }

  private placeBlobs(b: { geo: THREE.BufferGeometry; data: Float32Array; n: number; frame: number }) {
    const k = Math.min(BLOB_FRAMES - 1, Math.max(0, Math.round(b.frame * (BLOB_FRAMES - 1))))
    const pos = b.geo.getAttribute('position') as THREE.BufferAttribute
    const arr = pos.array as Float32Array
    for (let i = 0; i < b.n; i++) {
      const x = b.data[(k * b.n + i) * 2]
      const y = b.data[(k * b.n + i) * 2 + 1]
      // 箱を出た点（NaN）は描かない所へ
      const ok = Number.isFinite(x) && Number.isFinite(y)
      arr[i * 3] = ok ? x : 1e30
      arr[i * 3 + 1] = ok ? y : 1e30
      arr[i * 3 + 2] = 0
    }
    pos.needsUpdate = true
    this.dirty = true
  }

  /** 点のかたまりを流した割合 s（0〜1）のコマにする（文書 4 の B4。計算し直さない） */
  setBlobFrame(id: number, s: number) {
    this.blobFrames.set(id, s)
    const b = this.blobs.get(id)
    if (!b) return
    b.frame = s
    this.placeBlobs(b)
  }

  private removeBlobs(id: number) {
    const b = this.blobs.get(id)
    if (!b) return
    this.root.remove(b.group)
    b.geo.dispose()
    for (const c of b.group.children) ((c as THREE.Points).material as THREE.Material).dispose()
    this.blobs.delete(id)
    this.dirty = true
  }

  /**
   * 画像の塗り方: 既定（rasterDefaults）に、式の設定（LIC の白黒だけ）を足す。式 id に同じ種類の断面の積み重ね（SL9）があれば、
   * 範囲は積み重ねの画素で決める（位置を動かす間と止まった後の色を合わせる）
   */
  private applyRasterOptions(mat: THREE.ShaderMaterial, info: RasterInfo, style: PlotStyle | undefined, id?: number) {
    const stack = id !== undefined ? this.flowStacks.get(id) : undefined
    const valueStyle = info.kind === RASTER_VALUE && style?.ftle?.ridge ? 'ridge' : 'smooth'
    let opt: RasterOptions
    if (stack && stack.data.kind === info.kind) {
      // 積み重ねの画素（最大 20 万）の分位点は、積み重ねごとに 1 回だけ求める（動かしている間の粗い返事のたびに並べ替えない）
      const cached = stack.defaults.get(valueStyle) ?? rasterDefaults(stack.sample, valueStyle)
      stack.defaults.set(valueStyle, cached)
      opt = { ...cached }
    } else opt = rasterDefaults(info, valueStyle)
    if (info.kind === RASTER_STREAK && style?.field?.licMono) opt.mono = true
    // 個数（文書 13 の MP0）: 向きを付けるかは ⚙（計算し直さない）
    if (info.kind === RASTER_COUNT) opt.signed = !!style?.multiplicity?.signed
    // 「写像か」の帯（文書 13 の RL8）は帯の色で
    if (info.kind === RASTER_COUNT && info.fibres) opt.fibres = true
    setRasterOptions(mat, opt)
  }

  private removeRaster(id: number) {
    const r = this.rasters.get(id)
    if (!r) return
    this.root.remove(r.mesh)
    r.mesh.geometry.dispose()
    r.mat.dispose()
    r.tex.dispose()
    this.rasters.delete(id)
    this.removeBlobs(id)
    this.dirty = true
  }

  /**
   * 脱出時間の図の平面を、届いた結果に合わせて作る・捨てる（文書 3 の F2。2D 表示だけ。GPU の描き方の判定はしない: 画素ごとにしか描けない）。
   * GLSL が同じなら材質をそのまま使い、回数の上限・脱出半径・スライダーの値（と予備の画像）の uniform だけを変える
   */
  private syncFractal(id: number, mesh: MeshData) {
    const info = this.flat ? mesh.fractal : undefined
    if (info) this.lastFractal.set(id, { ...info, motion: undefined })
    else this.lastFractal.delete(id)
    this.syncFractalInfo(id, info, this.styles.get(id))
  }

  /** 点の群を動かす見せ方か（文書 3 の F5。反復の写像の行はいつも。脱出時間・ニュートン法の行は ⚙ の見せ方） */
  private wantsMotion(info: FractalInfo, style: PlotStyle | undefined): boolean {
    return info.kind === 'iterate' || style?.fractal?.motion === true
  }

  private syncFractalInfo(id: number, info: FractalInfo | undefined, style: PlotStyle | undefined) {
    // 回数 N が多い図は、ふつうの画面でも深い拡大と同じ形で少しずつ描く（1 コマで回し切ると GPU の時間切れ。文書 8 の区切り）
    if (info && wantsProgressive(info, this.deepGpuOk(), PLAIN_PROGRESSIVE_ITER)) info = { ...info, progressive: true }
    if (info && this.wantsMotion(info, style)) {
      this.removeFractal(id)
      this.syncIterate(id, info, style)
      return
    }
    this.removeIterate(id)
    const old = this.fractals.get(id)
    const d = this.planeRect()
    if (!info || !d) {
      if (old) this.removeFractal(id)
      return
    }
    const key = `${d.xmin},${d.xmax},${d.ymin},${d.ymax}`
    // 広げた塗り方（文書 3 の F8。予備の画像を塗る材質では使わない）
    const paint = this.fractalPaint(info, style)
    if (old && !needsNewFractalMaterial(old, info) && (old.paint ?? false) === paint) {
      if (old.key !== key) {
        setGpu2dRect(old.mesh, d)
        old.key = key
      }
      // 敷き詰め（文書 3 の Y1）は p・q・a・模型の uniform だけ
      if (info.kind === 'tiling') setTilingUniforms(old.mat.uniforms as TilingUniforms, info)
      else setFractalUniforms(old.mat.uniforms as FractalUniforms, info)
      this.syncDeep(old, info)
      this.dirty = true
      return
    }
    if (old) this.removeFractal(id)
    // 敷き詰め（文書 3 の Y1）は自分の材質（tilingMaterial.ts）。押した点・表示範囲・画素の中の点の数は同じ層の扱い
    const tiling = info.kind === 'tiling'
    const mat = tiling ? tilingMaterial(info) : fractalMaterial(info, false, paint)
    this.fractalBuilds++
    const u = mat.uniforms as FractalUniforms
    const st = style ?? this.styles.get(id)
    if (tiling) setTilingLook(mat.uniforms as TilingUniforms, st?.fractal, st?.color ?? '')
    else setFractalLook(u, st?.fractal)
    u.uSamples.value = this.fractalSamples()
    const m = gpu2dMesh(mat, d)
    // ほかの図形・軸・方眼の下に敷く（不透明。深さは書かない）
    m.renderOrder = -10
    m.visible = this.styles.get(id)?.visible !== false
    const layer: FractalLayer = { mesh: m, mat, glsl: info.glsl, kind: info.kind, tex: fractalTex(info), paint, key, ready: false, shown: m.visible }
    this.fractals.set(id, layer)
    this.sceneChanged = true
    this.syncDeep(layer, info)
    // 組み立ては裏で（KHR_parallel_shader_compile）。終わったらシーンに入れる
    const show = () => {
      if (this.fractals.get(id) !== layer) return
      layer.ready = true
      this.root.add(m)
      this.dirty = true
    }
    this.compileAsync(m).then(show, show)
    this.syncJulia()
  }

  /** 広げた塗り方の材質にするか（文書 3 の F8。⚙ の塗り方が罠・縞・内側・周期・領域・収束の回数・輪郭のどれか。予備の画像では使わない） */
  private fractalPaint(info: FractalInfo, style: PlotStyle | undefined): boolean {
    return !fractalTex(info) && needsPaint(style?.fractal, info.kind === 'newton' ? 'newton' : 'escape')
  }

  /** 脱出時間の図の見た目（表示/非表示・色の周期・ずれ・内側の色・塗り方・配色。uniform だけ。広げた塗り方の入り切りだけは材質を作り直す） */
  private styleFractal(id: number, style: PlotStyle) {
    // ⚙ の見せ方（固定 ⇄ 動き。文書 3 の F5）を切り替えたら、覚えた図で層を作り直す（GLSL のある図だけ。GLSL に移せない式は App が頼み直す）
    const info = this.lastFractal.get(id)
    if (info && this.flat && info.glsl) {
      const motion = this.wantsMotion(info, style)
      if (motion ? !this.iterates.has(id) : !this.fractals.has(id)) this.syncFractalInfo(id, info, style)
    }
    this.styleIterate(id, style)
    const f = this.fractals.get(id)
    if (!f) return
    if (info && this.flat && (f.paint ?? false) !== this.fractalPaint(info, style)) {
      this.syncFractalInfo(id, info, style)
      return
    }
    f.shown = style.visible !== false
    // 深い拡大の GPU の層（K3）は、まだ絵が無い間は隠す（stepDeep が決める）
    f.mesh.visible = f.shown && (!f.deep || !!f.deep.now())
    if (f.kind === 'tiling') setTilingLook(f.mat.uniforms as TilingUniforms, style.fractal, style.color)
    else setFractalLook(f.mat.uniforms as FractalUniforms, style.fractal)
    this.dirty = true
  }

  private removeFractal(id: number) {
    const f = this.fractals.get(id)
    if (!f) return
    this.dropDeep(f)
    if (f.ready) this.root.remove(f.mesh)
    f.mesh.geometry.dispose()
    ;(f.mat.uniforms as FractalUniforms).uNuTex.value?.dispose()
    ;(f.mat.uniforms as FractalUniforms).uPalTex.value?.dispose()
    f.mat.dispose()
    this.fractals.delete(id)
    this.sceneChanged = true
    this.dirty = true
  }

  // ---- 深い拡大を GPU の摂動法で描く（文書 3 の K3。deepGpu.ts）----

  /** ?debug=1: リベースの回数が 1,000 を超えた画素を赤く塗る（数は deepStats().red） */
  private readonly deepDebug = typeof location !== 'undefined' && new URLSearchParams(location.search).get('debug') === '1'
  /** 進み具合が変わったとき（App の「深い拡大を計算中 37%」）。深い拡大の GPU の層が無ければ null */
  onDeepProgress: ((s: DeepStats | null) => void) | null = null

  /** 深い拡大を GPU で描けるか（WebGL2 で浮動小数点のテクスチャに描ける。?deepcpu なら CPU の予備の画像を確かめる） */
  deepGpuOk(): boolean {
    if (typeof location !== 'undefined' && new URLSearchParams(location.search).has('deepcpu')) return false
    return this.renderer.capabilities.isWebGL2 && this.renderer.extensions.has('EXT_color_buffer_float')
  }

  /** 深い拡大の GPU の様子（確かめる用。window.__viewer.deepStats()。層が無ければ null） */
  deepStats(): DeepStats | null {
    for (const f of this.fractals.values()) if (f.deep) return f.deep.info()
    return null
  }

  /** 届いた図に深い拡大の材料があれば、GPU の層を作る・材料を入れ替える（無ければ捨てる） */
  private syncDeep(layer: FractalLayer, info: FractalInfo) {
    // 深い拡大の材料か、ふつうの画面で少しずつ描く図（計算エンジンの GLSL で z を回す）
    const src = info.deep ?? (info.progressive ? { plain: true as const, glsl: info.glsl, values: info.values } : null)
    if (!src) {
      this.dropDeep(layer)
      return
    }
    if (!layer.deep) {
      const deep = new DeepGpu(this.renderer, (obj, camera, scene) => this.renderer.compileAsync(obj, camera, scene).finally(() => (this.dirty = true)))
      deep.onProgress = () => {
        this.dirty = true
        this.onDeepProgress?.(this.deepStats())
      }
      layer.deep = deep
      layer.mesh.visible = false
    }
    layer.deep.setSource(src, { maxIter: info.maxIter, radius: info.radius, degree: info.degree })
    this.dirty = true
  }

  private dropDeep(layer: FractalLayer) {
    if (!layer.deep) return
    // 状態のテクスチャは DeepGpu のもの（材質の後片付けで捨てない）
    const u = layer.mat.uniforms as FractalUniforms
    u.uNuTex.value = u.uFallback.value = null
    u.uProgressive.value = false
    layer.deep.dispose()
    layer.deep = undefined
    layer.mesh.visible = layer.shown !== false
    this.onDeepProgress?.(this.deepStats())
    this.dirty = true
  }

  /** まだ描いている深い拡大の層（N が多いジュリア集合の小窓も）があるか（あれば次のコマも描く） */
  private deepBusy(): boolean {
    if (!this.flat) return false
    for (const f of this.fractals.values()) if (f.shown !== false && f.deep?.busy()) return true
    return !!(this.juliaDrawn && this.juliaWin?.busy())
  }

  /** 層の四角形の、画素 → 画面の座標（gpu2dMesh が描くときに計算するものを、描く前に同じ式で） */
  private deepPixelMap(f: FractalLayer): PixelMap | null {
    const u = f.mat.uniforms as FractalUniforms
    const keep = u.uQShift.value
    u.uQShift.value = [0, 0]
    this.camera.updateMatrixWorld()
    f.mesh.updateMatrixWorld()
    f.mesh.onBeforeRender(this.renderer, this.scene, this.camera, f.mesh.geometry, f.mat, null as unknown as THREE.Group)
    u.uQShift.value = keep
    const vp = this.renderer.getCurrentViewport(new THREE.Vector4())
    const w = Math.round(vp.z)
    const h = Math.round(vp.w)
    if (w < 1 || h < 1) return null
    return { q0: [u.uQ0.value.x, u.uQ0.value.y], c: [u.uC.value.x - vp.x, u.uC.value.y - vp.y], dx: [u.uDx.value.x, u.uDx.value.y], dy: [u.uDy.value.x, u.uDy.value.y], w, h }
  }

  zoomPlayback = false

  zoomSpeed(): number {
    const view = this.flatView()
    if (!view) return 1
    let speed = 1
    for (const f of this.fractals.values()) {
      if (f.deep && f.shown !== false) speed = Math.min(speed, f.deep.playbackSpeed(view.x1 - view.x0))
    }
    return speed
  }

  private stepDeep() {
    if (!this.flat) return
    for (const f of this.fractals.values()) {
      const deep = f.deep
      if (!deep || f.shown === false) continue
      const map = this.deepPixelMap(f)
      const u = f.mat.uniforms as FractalUniforms
      deep.useInterior = u.uOuter.value < 2 && u.uInner.value === 0
      deep.keepFinal = u.uInner.value === 1 || u.uInner.value === 2
      if (map) deep.step(map, undefined, this.camMoving || this.busy || this.sheetDragging || this.resizePreviewUntil > 0, this.zoomPlayback)
      const now = deep.now()
      f.mesh.visible = !!now
      if (!now) continue
      const r = now.rect
      u.uNuTex.value = now.tex
      u.uTexRect.value.set(0, 0, r.w * r.sx, r.h * r.sy)
      u.uTexSize.value.set(r.w, r.h)
      u.uQShift.value = [r.x0, r.y0]
      u.uProgressive.value = true
      const prev = deep.previous()
      u.uFallback.value = prev?.tex ?? null
      const p = prev?.rect
      // 2 枚とも同じ原点から測る。原点の差は CPU の倍精度で求める。
      if (p) u.uFallbackRect.value.set(p.x0 - r.x0, p.y0 - r.y0, p.w * p.sx, p.h * p.sy)
      else u.uFallbackRect.value.set(0, 0, 0, 0)
    }
  }

  /** ?debug=1: リベースが多すぎる画素を赤く重ねる（画面に描いた後） */
  private drawDeepRed() {
    if (!this.deepDebug || !this.flat) return
    for (const f of this.fractals.values()) if (f.deep && f.shown !== false) f.deep.drawRed()
  }

  /** 脱出時間の図があるか（2D 表示で、シーンに出ているもの。確かめる用・押した点の札） */
  hasFractal(id: number): boolean {
    return this.flat && this.fractals.get(id)?.ready === true
  }

  // ---- 反復の写像で点の群を動かす（文書 3 の F5。iterateMaterial.ts）----

  /**
   * 点の群の層を、届いた図に合わせて作る（2D 表示だけ）。GLSL が同じなら材質をそのまま使い、回数の上限・スライダーの値・根（と前もって計算した軌道のテクスチャ）だけを変える。
   * GLSL に移せない式で軌道がまだ届いていなければ（⚙ で動きに切り替えた直後）、何も描かない（App が頼み直す）
   */
  private syncIterate(id: number, info: FractalInfo, style: PlotStyle | undefined) {
    let layer = this.iterates.get(id)
    if (!info.glsl && !info.motion) {
      if (layer) this.removeIterate(id)
      return
    }
    if (!layer || needsNewIterateMaterial(layer, info)) {
      if (layer) this.removeIterate(id)
      const mat = iterateMaterial(info)
      this.iterateBuilds++
      const points = new THREE.Points(new THREE.BufferGeometry(), mat)
      points.frustumCulled = false
      points.raycast = () => {}
      // 軸・方眼の上に描く（不透明。深さは見ない）
      points.renderOrder = 5
      const l: IterateLayer = { points, mat, glsl: info.glsl, kind: info.kind, fixed: null, ready: false }
      points.onBeforeRender = (renderer, _scene, camera) => this.placeIterate(l, renderer, camera)
      this.iterates.set(id, l)
      layer = l
      const show = () => {
        if (this.iterates.get(id) !== l) return
        l.ready = true
        this.root.add(points)
        this.dirty = true
      }
      this.compileAsync(points).then(show, show)
    }
    const u = layer.mat.uniforms as IterateUniforms
    setIterateInfo(u, info)
    layer.kind = info.kind
    const m = info.motion
    if (m) {
      try {
        const tex = iterateTexture(m, this.renderer.capabilities.maxTextureSize)
        u.uPath.value?.dispose()
        u.uPath.value = tex
        u.uPathW.value = tex.image.width
      } catch (e) {
        this.removeIterate(id)
        this.onIterateFail?.(id, e instanceof Error ? e.message : String(e))
        return
      }
      layer.fixed = { rect: m.rect, nx: m.nx, ny: m.ny }
    } else layer.fixed = null
    this.styleIterate(id, style)
  }

  /** 点の群の見た目（表示/非表示・回数 t・色・始めの点の範囲と数。uniform と描く数だけ） */
  private styleIterate(id: number, style: PlotStyle | undefined) {
    const l = this.iterates.get(id)
    if (!l) return
    l.points.visible = style?.visible !== false
    const u = l.mat.uniforms as IterateUniforms
    setIterateLook(u, style?.fractal, l.kind === 'newton')
    const [nx, ny] = l.fixed ? [l.fixed.nx, l.fixed.ny] : iterateGrid(style?.fractal?.grid)
    l.box = l.fixed ? l.fixed.rect : iterateBox(style?.fractal?.box)
    u.uNx.value = nx
    u.uNy.value = ny
    l.points.geometry.setDrawRange(0, nx * ny)
    this.dirty = true
  }

  /**
   * 描く直前に、画面に見えている範囲（はみ出す点の判定・既定の範囲の正方形）・始めの点の範囲・点の大きさを入れる。
   * 点の大きさは始めの点の間隔の画素（1〜8 画素）: t = 0 では隙間なく並び、正方形の絵になる
   */
  private placeIterate(l: IterateLayer, renderer: THREE.WebGLRenderer, camera: THREE.Camera) {
    const u = l.mat.uniforms as IterateUniforms
    const vp = new THREE.Vector4()
    renderer.getCurrentViewport(vp)
    const e = l.points.matrixWorld.elements
    const a = new THREE.Vector3()
    const b = new THREE.Vector3()
    // 画素 (fx, fy)（左下が原点）を通る光線と平面 z = 0 の交点を、この点の群の座標で（透視・正射影のどちらでも）
    const onPlane = (fx: number, fy: number): [number, number] => {
      const nx = ((fx - vp.x) / vp.z) * 2 - 1
      const ny = ((fy - vp.y) / vp.w) * 2 - 1
      a.set(nx, ny, -1).unproject(camera)
      b.set(nx, ny, 1).unproject(camera)
      const t = Math.abs(b.z - a.z) > 1e-12 ? -a.z / (b.z - a.z) : 0
      return [(a.x + t * (b.x - a.x) - e[12]) / e[0], (a.y + t * (b.y - a.y) - e[13]) / e[5]]
    }
    const p0 = onPlane(vp.x, vp.y)
    const p1 = onPlane(vp.x + vp.z, vp.y + vp.w)
    const view: [number, number, number, number] = [Math.min(p0[0], p1[0]), Math.max(p0[0], p1[0]), Math.min(p0[1], p1[1]), Math.max(p0[1], p1[1])]
    u.uView.value.set(view[0], view[2], view[1], view[3])
    const box = l.box ?? defaultIterateBox(view)
    setIterateGrid(u, box, u.uNx.value, u.uNy.value)
    const perPx = (view[1] - view[0]) / Math.max(1, vp.z)
    const gap = (box[1] - box[0]) / u.uNx.value / perPx
    u.uSize.value = Math.min(8, Math.max(1, Number.isFinite(gap) ? gap : 1))
  }

  private removeIterate(id: number) {
    const l = this.iterates.get(id)
    if (!l) return
    if (l.ready) this.root.remove(l.points)
    l.points.geometry.dispose()
    ;(l.mat.uniforms as IterateUniforms).uPath.value?.dispose()
    ;(l.mat.uniforms as IterateUniforms).uPalTex.value?.dispose()
    l.mat.dispose()
    this.iterates.delete(id)
    this.dirty = true
  }

  /** 点の群の様子（確かめる用。window.__viewer.iterateStats()）: 式ごとの点の数・回数 t・CPU の道か、材質を作った回数 */
  iterateStats() {
    return {
      layers: [...this.iterates].map(([id, l]) => {
        const u = l.mat.uniforms as IterateUniforms
        return { id, ready: l.ready, points: u.uNx.value * u.uNy.value, t: u.uT.value, steps: u.uSteps.value, cpu: !l.glsl, color: u.uColor.value, size: u.uSize.value }
      }),
      builds: this.iterateBuilds,
    }
  }

  private removeGpu2d(id: number) {
    const g = this.gpu2d.get(id)
    if (!g) return
    if (g.ready) this.root.remove(g.mesh)
    g.mesh.geometry.dispose()
    g.mat.dispose()
    this.gpu2d.delete(id)
    this.dirty = true
  }

  /** 光線で描く箱を、届いた結果に合わせて作る・作り直す・捨てる（GLSL が同じなら材質をそのまま使う） */
  private syncGpu3d(id: number, mesh: MeshData, want: boolean, forced: boolean) {
    let info = !this.flat && want ? mesh.gpu3d : undefined
    // 自動のときに、メッシュに決まった式（端末で決まった・前に測った同じ GLSL。画素ごとを選んでいれば、そのまま光線で描く）
    if (info && !forced && this.autoRejected(id, info.glsl, '3d', this.againWith(id, { gpu3d: info }))) info = undefined
    const glsl = info?.glsl
    const old = this.gpu3d.get(id)
    const d = this.domain
    const p = this.plots.get(id)
    if (!info || !glsl || !d || !p || p.kind !== 'surface') {
      if (old) this.removeGpu3d(id)
      return
    }
    // 表示中の座標から式の座標への 1 次式（回転・断面）・パラメータの値（GLSL が同じなら、これだけを変える）
    const setUniforms = (ray: RaycastUniforms) => {
      setRayAffine(ray, info.affine)
      ray.uParam.value = this.freshParams(info)
    }
    const key = rayBoxKey(d)
    if (old && old.glsl === glsl) {
      if (old.key !== key) {
        if (old.ready) this.root.remove(old.mesh)
        old.mesh.geometry.dispose()
        old.mesh = raycastMesh(old.mat, old.ray, d)
        old.key = key
        if (old.ready) this.root.add(old.mesh)
      }
      setUniforms(old.ray)
      this.resetGpuHidden(id, old, info.hidden, info.affine.length, old.ray.uPb)
      old.axes = info.axes
      old.forced = forced
      this.dirty = true
      if (forced && old.deciding) this.showGpu3d(id, old, false) // 測っている途中で、画素ごと（GPU）を選んだ
      else if (!forced && old.ready && !this.gpuAccepted.has(glsl)) {
        // 画素ごと（GPU）から自動に戻した: まだ測っていない GLSL なら、出すのをやめて測る
        old.ready = false
        this.root.remove(old.mesh)
        this.quality.forget()
        const st = this.styles.get(id)
        if (st) this.setStyle(id, st)
        this.settleGpu3d(id, old)
      }
      return
    }
    if (old) this.removeGpu3d(id)
    const ray = createRaycastUniforms()
    setUniforms(ray)
    this.applyRayBudget(ray)
    // 格子線・色付けの値は、その式の曲面と同じもの（式の ⚙ の設定がそのまま効く）
    const mat = createRaycastMaterial(glsl, Math.floor(info.affine.length / 4), p.grid, ray)
    this.transparency.register(mat, true)
    // 不透明・半透明は、コンパイルの前に面の材質に合わせる（three.js は別のシェーダーにするので、後で変えると
    // 画面のスレッドを止めてコンパイルし直す。光線のシェーダーは重く、Windows の Chrome で 2 秒ほど固まった）
    const src = (p.group.children[0] as THREE.Mesh).material as THREE.MeshStandardMaterial
    mat.transparent = src.transparent
    mat.depthWrite = src.depthWrite
    mat.alphaToCoverage = !src.transparent
    const m = raycastMesh(mat, ray, d)
    const layer: Gpu3dLayer = { mesh: m, mat, ray, glsl, key, ready: false, axes: info.axes, params: info.params, heavy: glsl.split('\n').length > RAY_HEAVY_LINES, asMesh: false, forced, deciding: false, hidden: [], dims: 0, shift: [] }
    this.resetGpuHidden(id, layer, info.hidden, info.affine.length, ray.uPb)
    this.gpu3d.set(id, layer)
    this.applyRayCut(layer.ray)
    // コンパイルは裏で行い、終わるまでは今までのメッシュの面を見せる
    const show = () => {
      if (this.gpu3d.get(id) !== layer) return
      this.settleGpu3d(id, layer)
    }
    this.compileAsync(m).then(show, show)
  }

  // ---- 3D のフラクタル（文書 3 の I3。deMaterial.ts）----

  /**
   * 3D のフラクタルの光線の層を、届いた結果に合わせる。種類（メンガー・マンデルバルブ）が同じなら材質はそのまま、深さ・べき・回数は uniform だけ。
   * 組み立ては裏で行い、終わるまではメッシュ（メンガーの浅い深さだけある）を見せる
   */
  private syncDe(id: number, mesh: MeshData) {
    const info = this.flat ? undefined : mesh.de
    const old = this.des.get(id)
    const box = info && this.domain ? deBox(info, this.domain) : null
    if (!info || !box) {
      if (old) this.removeDe(id)
      return
    }
    const key = `${box.lo},${box.hi}`
    if (old && old.info.kind === info.kind) {
      setDeInfo(old.u, info)
      old.info = info
      if (old.key !== key) {
        if (old.ready) this.root.remove(old.mesh)
        old.mesh.geometry.dispose()
        old.mesh = deMesh(old.mat, old.u, box)
        old.key = key
        if (old.ready) this.root.add(old.mesh)
      }
      this.dirty = true
      return
    }
    if (old) this.removeDe(id)
    // 押した点の光線は画面のスレッドの WASM で計算する。読み込みは初めて使うときに始まるので、層を作るときに始めておく（空の光線は計算しない）
    this.deRay?.([], [], [], 0, 0, 0)
    const u = createDeUniforms()
    setDeInfo(u, info)
    this.applyDeBudget(u)
    this.applyDeCut(u)
    const mat = deMaterial(info.kind, u)
    const m = deMesh(mat, u, box)
    const layer: DeLayer = { mesh: m, mat, u, info, key, ready: false }
    this.des.set(id, layer)
    this.sceneChanged = true
    const show = () => {
      if (this.des.get(id) !== layer) return
      layer.ready = true
      this.root.add(layer.mesh)
      const st = this.styles.get(id)
      if (st) this.styleDe(id, st)
      this.dirty = true
    }
    this.compileAsync(m).then(show, show)
  }

  /** 光線の層の見た目: 色は式の色（⚙ の面の塗り方で、歩数・軌道の罠を配色で。文書 3 の I2）。出ている間は、メッシュの面（メンガーの浅い深さ）を隠す */
  private styleDe(id: number, style: PlotStyle) {
    const layer = this.des.get(id)
    if (!layer) return
    const p = this.plots.get(id)
    const main = p?.kind === 'surface' ? (p.group.children[0] as THREE.Mesh | undefined) : undefined
    layer.mat.color.set(style.color)
    setDePaint(layer.u, style.fractal)
    layer.mesh.visible = style.visible !== false
    if (main) main.visible = !layer.ready
    this.dirty = true
  }

  private removeDe(id: number) {
    const g = this.des.get(id)
    if (!g) return
    if (g.ready) this.root.remove(g.mesh)
    g.mesh.geometry.dispose()
    g.mat.dispose()
    g.u.uPalTex.value?.dispose()
    this.des.delete(id)
    this.sceneChanged = true
    const p = this.plots.get(id)
    if (p?.kind === 'surface' && p.group.children[0]) p.group.children[0].visible = true
    this.dirty = true
  }

  /** 光線の歩数の上限: 視点・スライダーを動かしている間は軽く（陰関数の光線の applyRayBudget と同じ条件） */
  private applyDeBudget(u: DeUniforms) {
    const b = (this.camMoving || this.busy) && this.motionStage().ray ? DE_MOVING : DE_STILL
    u.uMaxSteps.value = b.steps
    u.uWork.value = b.work
  }

  private applyDeCut(u: DeUniforms) {
    const c = this.cutPlane
    u.uCutOn.value = c ? 1 : 0
    if (c) u.uCut.value.set(c.normal.x, c.normal.y, c.normal.z, c.constant)
  }

  /** 画面の光線 ray が、出ている 3D のフラクタルに当たる一番手前の所（CPU の光線 1 本。文書 3 の I3） */
  private deHit(ray: THREE.Ray): { id: number; t: number; out: ArrayLike<number>; info: DeInfo } | null {
    if (this.flat || !this.deRay) return null
    let best: { id: number; t: number; out: ArrayLike<number>; info: DeInfo } | null = null
    const pixel = dePixel(this.camera, this.viewH * this.renderer.getPixelRatio())
    for (const [id, g] of this.des) {
      if (!g.ready || !g.mesh.visible) continue
      const r = deRayRange(ray.origin, ray.direction, g.u)
      if (!r) continue
      const out = this.deRay([g.info.kind, g.info.a, g.info.b, g.info.half], ray.origin.toArray(), ray.direction.toArray(), r[0], r[1], pixel)
      if (out && (!best || out[0] < best.t)) best = { id, t: out[0], out, info: g.info }
    }
    return best
  }

  /** 組み立て終えた光線の箱を出す。自動のときは、画面に出す前に測って決める（遅い・打ち切りが多いなら、出さずに捨ててメッシュのまま） */
  private settleGpu3d(id: number, layer: Gpu3dLayer) {
    if (layer.forced) return this.showGpu3d(id, layer, false)
    layer.deciding = true
    const t = {
      get mesh() {
        return layer.mesh
      },
      ray: layer.ray,
      still: RAY_STILL,
    }
    this.autoDecide(id, layer.glsl, t, '3d', () => this.gpu3d.get(id) === layer && layer.deciding, (gpu, probed) => {
      layer.deciding = false
      if (gpu) return this.showGpu3d(id, layer, probed)
      this.removeGpu3d(id)
      const st = this.styles.get(id)
      if (st) this.setStyle(id, st)
      if (probed) this.renderScene()
    })
  }

  private showGpu3d(id: number, layer: Gpu3dLayer, probed: boolean) {
    layer.deciding = false
    // 大きな式でも、測った 1 コマが軽ければ、動かしている間も粗いメッシュに替えない
    if ((this.gpuFrameMs.get(layer.glsl) ?? Infinity) <= FRAME_BUDGET_MS) layer.heavy = false
    layer.ready = true
    this.root.add(layer.mesh)
    this.quality.forget()
    this.sceneChanged = true
    const st = this.styles.get(id)
    if (st) this.setStyle(id, st)
    // 測ったときは左下を塗ったので、画面に出る前に、ふつうの絵で描き直す
    if (probed) this.renderScene()
    this.dirty = true
  }

  /**
   * 自動のときにメッシュに決まった式。式の番号 → その GLSL と理由（⚙ に出す）。
   * 同じ GLSL の結果が届いても、光線の箱・2D の平面を作り直さない（計画 12.6 の危ない所 1 の (c)）
   */
  private gpuRejected = new Map<number, { glsl: string; reason: string }>()
  /**
   * 自動の判定で測り終えた GLSL（D3: 同じ GLSL では測り直さない。画面の回転で画素数が変わっても）。画素ごとなら null、メッシュなら理由。
   * パラメータを畳み込んだ式はスライダーで GLSL が変わるので、多くなったら忘れる
   */
  private gpuAccepted = new Map<string, string | null>()
  /** 描画の土台が WebGL2 か・描画の名前（Viewer を作るときに 1 回だけ読む） */
  private readonly gpuInfo: { webgl2: boolean; renderer: string | null }
  /** URL に ?bench があるときだけ（?bench=0 なら計測は走らせずに記録だけ）: 自動の判定で測った記録と console の [O2]（O2 の確かめ。開発中は window.__viewer.probeLog で読む） */
  readonly probeLog: { kind: '2d' | '3d'; lines: number; ms: number; frameMs: number | null; abortRatio: number | null; gpu: boolean; reason: string }[] | null =
    typeof location !== 'undefined' && new URLSearchParams(location.search).has('bench') ? [] : null
  /** 画素ごとの描き方からメッシュに回したとき（App が式の ⚙ に理由を出す） */
  onGpuFallback: ((id: number, reason: string) => void) | null = null
  /** 描画の土台（WebGL）が失われて、戻ったとき */
  onContextRestored: (() => void) | null = null
  /** WebGL の文脈が失われたとき（画面が、変えたばかりの点の数を前の値に戻す） */
  onContextLost: (() => void) | null = null
  private onVisible = () => {
    if (document.visibilityState === 'visible') this.dirty = true
  }

  /** 画素ごとの描き方からメッシュに回した理由（回していなければ空） */
  gpuFallbackReason(id: number, glsl: string | undefined): string {
    const r = this.gpuRejected.get(id)
    return r && r.glsl === glsl ? r.reason : ''
  }

  /** メッシュに決めて、⚙ に理由を出す */
  private rejectGpu(id: number, glsl: string, reason: string) {
    const prev = this.gpuRejected.get(id)
    this.gpuRejected.set(id, { glsl, reason })
    if (prev?.glsl !== glsl || prev.reason !== reason) this.onGpuFallback?.(id, reason)
  }

  /**
   * 自動のとき、測る前にメッシュに決まるか（WebGL2 が無い・ソフトウェアの描画なら、シェーダーを組み立てずにメッシュ。
   * 前に測ってメッシュに決まった同じ GLSL も、間を置くまでは測り直さない）。決まったら gpuRejected に入れて ⚙ に理由を出す。
   * again は、間を置いてから測り直すときにすること（端末で決まったときは測り直さない）
   */
  private autoRejected(id: number, glsl: string, kind: '2d' | '3d', again: () => void): boolean {
    const dev = deviceAuto(this.gpuInfo.webgl2, this.gpuInfo.renderer, kind)
    this.gpuAgain.delete(id)
    if (!dev) this.gpuAgain.set(id, { glsl, run: again })
    const reason = dev ? dev.reason : this.gpuAccepted.get(glsl)
    if (!reason) return false
    this.rejectGpu(id, glsl, reason)
    if (!dev) this.planRecheck(glsl)
    return true
  }

  /** 画素ごとの層だけを作り直す仕事（届いた結果の点の配列は持たない） */
  private againWith(id: number, m: Pick<MeshData, 'gpu2d' | 'gpu3d'>): () => void {
    return () => (m.gpu3d ? this.syncGpu3d(id, m as MeshData, true, false) : this.syncGpu2d(id, m as MeshData, true, false))
  }

  /** 式の番号 → 今の GLSL と、画素ごとの層を作り直す仕事（メッシュに決まった式を測り直すとき） */
  private gpuAgain = new Map<number, { glsl: string; run: () => void }>()
  /** GLSL → 測り直した回数と、次に測り直すまでのタイマー */
  private gpuRecheck = new Map<string, { count: number; timer: ReturnType<typeof setTimeout> | null }>()
  /** GLSL → 実際に近い 1 コマの時間（ms）。大きな式を、動かしている間メッシュに替えるかに使う */
  private gpuFrameMs = new Map<string, number>()

  /**
   * メッシュに決まった式を、間を置いて測り直す（GPU_RECHECK_MS の回数まで）。開いた直後はほかの式の計算・シェーダーの組み立てと重なるので、
   * そのときの 1 回の測りで、読み直すまでメッシュのままにしない。視点・スライダーを動かしている間は待つ
   */
  private planRecheck(glsl: string) {
    const r = this.gpuRecheck.get(glsl) ?? { count: 0, timer: null }
    this.gpuRecheck.set(glsl, r)
    if (r.timer !== null || r.count >= GPU_RECHECK_MS.length) return
    const wait = (ms: number) => {
      r.timer = setTimeout(() => {
        r.timer = null
        if (this.stopped || typeof this.gpuAccepted.get(glsl) !== 'string') return
        if (this.busy || this.camMoving || document.visibilityState !== 'visible') return wait(1000)
        const rows = [...this.gpuAgain].filter(([id, a]) => a.glsl === glsl && this.gpuRejected.get(id)?.glsl === glsl && (this.styles.get(id)?.render ?? 'auto') === 'auto')
        if (rows.length === 0) return
        r.count++
        this.gpuAccepted.delete(glsl)
        for (const [, a] of rows) a.run()
      }, ms)
    }
    wait(GPU_RECHECK_MS[r.count])
  }

  /** 3D の式のメッシュに面が 1 つも無いか */
  private meshEmpty(id: number): boolean {
    const p = this.plots.get(id)
    const g = p?.kind === 'surface' ? (p.group.children[0] as THREE.Mesh | undefined)?.geometry : undefined
    return !!g && (g.index ? g.index.count : (g.getAttribute('position')?.count ?? 0)) === 0
  }

  /**
   * 自動のとき、組み立て終えた層を画面に出す前に測って決める（O2）。決まったら done(画素ごとか, 今測ったか)。
   * メッシュなら gpuRejected に理由を入れて ⚙ に出す（層を捨てるのは done）。
   * 小さな絵からの見積もりが目安に収まれば、そのまま画素ごと。超えたときは見積もりでは決めず、confirmSpeed で実際の大きさまで描いて確かめる。
   * alive() が偽になったら（次の結果が来た・式が消えた・画素ごとを選んだ）やめる
   */
  private autoDecide(id: number, glsl: string, t: ProbeTarget, kind: '2d' | '3d', alive: () => boolean, done: (gpu: boolean, probed: boolean) => void) {
    const known = this.gpuAccepted.get(glsl)
    if (known === null) return done(true, false)
    if (known !== undefined) {
      this.rejectGpu(id, glsl, known)
      return done(false, false)
    }
    const m: ProbeResult = { small: { px: 1, ms: [] }, large: { px: 1, ms: [] }, abortRatio: null, totalMs: 0 }
    // 1 回描くごとに別のコマにする（続けて 5 回描いて待つと、0.1〜0.4 秒止まる）。小・大・小・大
    const shots = [PROBE_SMALL_W, PROBE_LARGE_W, PROBE_SMALL_W, PROBE_LARGE_W]
    const next = () => {
      const width = shots.shift()
      if (width === undefined) return this.judgeAuto(id, glsl, m, t, kind, alive, done)
      this.whenQuiet(id, alive, () => {
        const s = probeTime(this.renderer, this.scene, this.camera, t, this.probeView(), width)
        const out = width === PROBE_SMALL_W ? m.small : m.large
        out.px = s.px
        out.ms.push(s.ms)
        m.totalMs += s.ms
        this.renderScene(true) // 測りで塗ったので、画面に出る前に、ふつうの絵で描き直す
        next()
      })
    }
    this.whenQuiet(id, alive, () => {
      // 待つ間に、同じ GLSL の別の行で決まった
      if (this.gpuAccepted.has(glsl)) return this.autoDecide(id, glsl, t, kind, alive, done)
      probeAborts(this.renderer, this.scene, this.camera, t, this.probeView(), (ratio) => {
        m.abortRatio = ratio
        next()
      })
      this.renderScene(true)
    })
  }

  /** 視点・スライダーに最後に触った時刻（loop が毎コマ書く） */
  private lastActiveAt = -Infinity

  /**
   * 静かになったら（PROBE_QUIET_MS）run を呼ぶ。いつも次のタスク以降に呼ぶ。alive() が偽になったらやめる。
   * スライダーだけが動いていて、メッシュに面が 1 つも無い式は、待つ間ずっと何も見えないので待たない
   */
  private whenQuiet(id: number, alive: () => boolean, run: () => void) {
    const since = performance.now()
    const check = () => {
      if (this.stopped || !alive()) return
      const now = performance.now()
      const touching = this.interacting || this.wheelPending !== 0
      const unseen = !this.camMoving && this.meshEmpty(id)
      if (document.visibilityState === 'visible' && !touching && (unseen || now - this.lastActiveAt >= PROBE_QUIET_MS || now - since >= PROBE_WAIT_MS)) return run()
      setTimeout(check, PROBE_RETRY_MS)
    }
    setTimeout(check, 0)
  }

  private rayPlan: ReturnType<typeof setTimeout> | null = null
  /** 面が変わらなくなって手が空いたら、カーソルの下の図形を探すための箱を作っておく（拡大の始めのコマを止めない） */
  private planRaycast() {
    if (this.rayPlan !== null) clearTimeout(this.rayPlan)
    this.rayPlan = setTimeout(() => {
      this.rayPlan = null
      if (this.stopped) return
      if (performance.now() - this.lastActiveAt < PROBE_QUIET_MS) return this.planRaycast()
      for (const p of this.plots.values()) if (p.kind === 'surface' && p.group.visible) prepareRaycast(p.geo)
    }, 500)
  }

  /** 測った数から決める（autoDecide の続き） */
  private judgeAuto(id: number, glsl: string, m: ProbeResult, t: ProbeTarget, kind: '2d' | '3d', alive: () => boolean, done: (gpu: boolean, probed: boolean) => void) {
    // 画面の画素数は、止まっているときの画素密度のもの（動かしている間に下げた画素密度ではない）
    const still = this.basePixelRatio
    const pixels = Math.round((this.viewW || 1) * still) * Math.round((this.viewH || 1) * still)
    const choice: AutoChoice = decideAuto(
      { webgl2: this.gpuInfo.webgl2, renderer: this.gpuInfo.renderer, perPixelMs: perPixelCost(m.small, m.large), pixels, abortRatio: m.abortRatio },
      kind,
    )
    const slow = !choice.gpu && choice.frameMs !== null && choice.frameMs > FRAME_BUDGET_MS
    this.logProbe(kind, glsl, m, choice.frameMs, m.abortRatio, choice.gpu, slow ? '（実際の大きさで確かめる）' : choice.reason)
    this.dirty = true
    if (!slow) return this.settleAuto(id, glsl, choice.gpu, choice.reason, choice.frameMs, done)
    // 時間のほかの理由（打ち切り）でもメッシュになるなら、時間を確かめるまでもない
    const other = decideAuto({ webgl2: this.gpuInfo.webgl2, renderer: this.gpuInfo.renderer, perPixelMs: null, pixels, abortRatio: m.abortRatio }, kind)
    if (!other.gpu) return this.settleAuto(id, glsl, false, other.reason, choice.frameMs, done)
    this.confirmSpeed(id, glsl, t, kind, alive, done)
  }

  /** 測るときの画面の大きさ */
  private probeView(): ProbeView {
    const h = this.viewH || 1
    return { cssW: this.viewW || 1, cssH: h, ratio: this.renderer.getPixelRatio(), pixelH: Math.max(1, Math.round(h * this.basePixelRatio)) }
  }

  /**
   * 遅いと見積もった式を、画面の大きさまで 2 倍ずつ大きく描いて、1 コマの時間を実際に測る（nextSize）。1 回ずつ別のタスクにし、待つ間はメッシュのまま。
   * 3D は、止まっているときの 1 コマが目安を超えたら、動かしている間の描き方（光線の回数を減らしたもの）も同じ大きさで測る
   */
  private confirmSpeed(id: number, glsl: string, t: ProbeTarget, kind: '2d' | '3d', alive: () => boolean, done: (gpu: boolean, probed: boolean) => void) {
    const empty = kind === '3d' && this.meshEmpty(id)
    const limit = empty ? EMPTY_MESH_LIMIT_MS : STILL_LIMIT_MS[kind]
    let width = 2 * PROBE_LARGE_W
    let ms: number[] = []
    let moving = false
    let stillMs = 0
    const step = () => {
      const view = this.probeView()
      const full = Math.floor(view.cssW * view.ratio)
      width = Math.min(width, full)
      const one = probeTime(this.renderer, this.scene, this.camera, t, view, width, moving ? RAY_MOVING : undefined)
      const m: ProbeResult = { small: { px: 1, ms: [] }, large: { px: one.px, ms: [one.ms] }, abortRatio: null, totalMs: one.ms }
      ms.push(one.ms)
      const best = Math.min(...ms)
      const next = nextSize(width, full, ms, moving ? MOVING_LIMIT_MS : limit)
      this.dirty = true
      const end = (gpu: boolean) => {
        const reason = gpu ? '' : slowReason(best, moving)
        this.logProbe(kind, glsl, m, best, null, gpu, reason)
        this.settleAuto(id, glsl, gpu, reason, moving ? best : Math.max(stillMs, best), done)
      }
      if (next === 'slow') return end(false)
      if (next === 'fits') {
        if (moving || kind === '2d' || empty || best <= FRAME_BUDGET_MS) return end(true)
        moving = true
        stillMs = best
        ms = []
      } else if (next === 'up') {
        width *= 2
        ms = []
      }
      // 測りで塗ったので、ふつうの絵で描き直してから待つ
      this.renderScene(true)
      setTimeout(() => this.whenQuiet(id, alive, step), PROBE_RETRY_MS)
    }
    setTimeout(() => this.whenQuiet(id, alive, step), PROBE_RETRY_MS)
  }

  /** 自動の判定の結果を覚えて、終わりを知らせる。メッシュなら ⚙ に理由を出し、間を置いて測り直す */
  private settleAuto(id: number, glsl: string, gpu: boolean, reason: string, frameMs: number | null, done: (gpu: boolean, probed: boolean) => void) {
    if (this.gpuAccepted.size >= 256) {
      this.gpuAccepted.clear()
      this.gpuFrameMs.clear()
    }
    this.gpuAccepted.set(glsl, gpu ? null : reason)
    if (frameMs !== null) this.gpuFrameMs.set(glsl, frameMs)
    if (gpu) {
      // 前にメッシュと決めて ⚙ に出した理由を消す
      if (this.gpuRejected.delete(id)) this.onGpuFallback?.(id, '')
    } else {
      this.rejectGpu(id, glsl, reason)
      this.planRecheck(glsl)
    }
    done(gpu, true)
  }

  private logProbe(kind: '2d' | '3d', glsl: string, m: ProbeResult, frameMs: number | null, abortRatio: number | null, gpu: boolean, reason: string) {
    if (!this.probeLog) return
    this.probeLog.push({ kind, lines: glsl.split('\n').length, ms: m.totalMs, frameMs, abortRatio, gpu, reason })
    console.info(
      `[O2] ${kind} 測った ${m.totalMs.toFixed(1)} ms・1 コマ ${frameMs?.toFixed(1)} ms・打ち切り ${abortRatio === null ? '-' : Math.round(abortRatio * 100) + ' %'} → ${gpu ? '画素ごと' : reason}`,
      m.small.ms.map((x) => +x.toFixed(1)),
      m.large.ms.map((x) => +x.toFixed(1)),
    )
  }

  private removeGpu3d(id: number) {
    const g = this.gpu3d.get(id)
    if (!g) return
    this.quality.forget()
    if (g.ready) this.root.remove(g.mesh)
    g.mesh.geometry.dispose()
    g.mat.dispose()
    this.gpu3d.delete(id)
    this.dirty = true
  }

  /**
   * 回転だけが変わった結果（形は同じで、向きだけが届く）を受け取ったとき。光線の式は回転を入れる前の元の座標の式なので、
   * 回転は setPlotTransform で uniform を変えるだけで、捨てなくてよい（計画 G7。前は回した後の式で、ここでメッシュに戻していた）
   */
  dropPixelLayers(_id: number) {}

  /**
   * 届いた 1 次式で uPb を入れ直した後（setGpu2dUniforms・setRayAffine）: 表示していない座標の列を覚え直し、足してある分を 0 にしてから、
   * 今の断面の値（setGpuSlice で受け取った最後の値）に合わせ直す（動かしている間に、前の値で計算した結果が届いても、今の値の絵のまま）
   */
  private resetGpuHidden(id: number, layer: { hidden: number[]; dims: number; shift: number[] }, hidden: number[] | undefined, affineLength: number, pb: { value: number[] }) {
    layer.dims = Math.floor(affineLength / 4)
    layer.hidden = hidden && layer.dims > 0 && hidden.length % (layer.dims + 2) === 0 ? hidden.slice() : []
    layer.shift = new Array(layer.dims).fill(0)
    const slice = this.gpuSlices.get(id)
    if (slice) this.shiftGpuHidden(layer, slice, pb)
  }

  /** 1 次式の定数項 uPb を、断面の値 slice のときの値にする（足してある分との差だけ足す） */
  private shiftGpuHidden(layer: { hidden: number[]; dims: number; shift: number[] }, slice: readonly number[], pb: { value: number[] }) {
    if (layer.hidden.length === 0 || pb.value.length < layer.dims) return
    const next = hiddenOffsets(layer.hidden, slice, layer.dims)
    for (let k = 0; k < layer.dims; k++) pb.value[k] += next[k] - (layer.shift[k] ?? 0)
    layer.shift = next
    this.dirty = true
  }

  /**
   * 表示していない座標の速い道（文書 10 の SL5 の 5・D10）: 式 id の表示していない座標の断面の値（座標の番号ごと）を、画素ごとの層（2D の gpu2d・
   * 値の塗り、3D の光線）の 1 次式の定数項 uPb に入れる（GLSL も 1 次式も頼み直さない）。
   * 戻り値: 座標 k を動かしたとき、計算し直しを待たずに今の層だけで描けるか（出している層が、座標 k の列を持っている）
   */
  setGpuSlice(id: number, slice: readonly number[], k: number): boolean {
    this.gpuSlices.set(id, slice.slice())
    let covered = false
    const g2 = this.gpu2d.get(id)
    if (g2) {
      this.shiftGpuHidden(g2, slice, (g2.mat.uniforms as Gpu2dUniforms).uPb)
      if (this.flat && g2.ready && !g2.deciding && hiddenHas(g2.hidden, k, g2.dims)) covered = true
    }
    const g3 = this.gpu3d.get(id)
    if (g3) {
      this.shiftGpuHidden(g3, slice, g3.ray.uPb)
      // 大きな式（RAY_HEAVY_LINES）は動かしている間はメッシュの面を見せるので、計算し直しを待つ
      if (!this.flat && g3.ready && !g3.deciding && !g3.heavy && hiddenHas(g3.hidden, k, g3.dims)) covered = true
    }
    return covered
  }

  /** 今のスライダーの値（名前 → 値）。画面が入れる。届いた結果は頼んだときの値を持つので、層に入れる前にこれで今の値に直す */
  gpuParamsNow: (() => Record<string, number>) | null = null

  /** 届いた結果のパラメータの値を今の値にしたもの（動かしている間に、前の値の絵へ戻らない）。今の値の無い名前は、届いた値のまま */
  private freshParams(info: { params: string[]; values: number[] }): number[] {
    const now = info.params.length > 0 ? this.gpuParamsNow?.() : undefined
    return now ? info.values.map((v, k) => now[info.params[k]] ?? v) : info.values.slice()
  }

  /**
   * スライダーのパラメータの値（名前 → 値）を、光線で描く式の uniform に入れる。計算し直しの結果を待たずに描き直せる
   * （その式が使っていない名前は無視する）
   */
  setGpuParams(values: Record<string, number>) {
    for (const g of this.gpu3d.values()) {
      if (g.params.length === 0) continue
      g.ray.uParam.value = g.params.map((n, k) => values[n] ?? g.ray.uParam.value[k] ?? 0)
      this.dirty = true
    }
    for (const g of this.gpu2d.values()) {
      if (g.params.length === 0) continue
      const u = g.mat.uniforms as Gpu2dUniforms
      u.uParam.value = g.params.map((n, k) => values[n] ?? u.uParam.value[k] ?? 0)
      this.dirty = true
    }
  }

  /** 光線の箱の切り口（three.js の Plane と同じく、n · p + c ≥ 0 の側を残す） */
  private applyRayCut(ray: RaycastUniforms) {
    const c = this.cutPlane
    ray.uCutOn.value = c ? 1 : 0
    if (c) ray.uCut.value.set(c.normal.x, c.normal.y, c.normal.z, c.constant)
  }

  /** 光線の面の代わりに、今はメッシュの面を見せるか: 大きな式の形が変わっている間と、視点を動かしていて光線を軽くしても遅い間 */
  private showsMesh(id: number, layer: Gpu3dLayer): boolean {
    if (layer.heavy && this.busy) return true
    return this.camMoving && !!this.motionStage().mesh && !layer.forced && !this.meshEmpty(id)
  }

  /** 光線の描き方の見た目: 面の色・不透明度は、隠したメッシュの面の材質と同じにする */
  private styleGpu3d(id: number, style: PlotStyle) {
    const p = this.plots.get(id)
    const layer = this.gpu3d.get(id)
    if (!p || p.kind !== 'surface' || !layer) return
    const main = p.group.children[0] as THREE.Mesh
    if (!layer.ready) {
      main.visible = true
      return
    }
    // 大きな式（RAY_HEAVY_LINES）は、スライダー・再生で形が変わっている間はメッシュの面を見せる
    const meshNow = (layer.asMesh = this.showsMesh(id, layer))
    main.visible = meshNow && mainPlotVisible(p, style)
    layer.mesh.visible = !meshNow && mainPlotVisible(p, style)
    const src = main.material as THREE.MeshStandardMaterial
    const m = layer.mat
    m.color.copy(src.color)
    m.emissive.copy(src.emissive)
    m.depthWrite = src.depthWrite
    if (m.transparent !== src.transparent) {
      // 不透明・半透明が変わると three.js は別のシェーダーにするので、裏でコンパイルし直し、その間はメッシュの面を見せる
      m.transparent = src.transparent
      m.alphaToCoverage = !src.transparent
      m.needsUpdate = true
      this.targetReady.delete(m)
      layer.ready = false
      this.root.remove(layer.mesh)
      main.visible = true
      const show = () => {
        if (this.gpu3d.get(id) !== layer || layer.ready) return
        layer.ready = true
        this.root.add(layer.mesh)
        const st = this.styles.get(id)
        if (st) this.styleGpu3d(id, st)
        this.dirty = true
      }
      this.compileAsync(layer.mesh).then(show, show)
    }
  }

  /** 行のふつうの塗りの代わりに、機能の色の図を出しているか */
  private covered(id: number): boolean {
    return this.flat && this.scenes.covers(id)
  }

  /** 画素ごとの描き方の見た目。メッシュの線・面（と GPU が引く実線の境目）は隠し、ほかの境目の線は残す */
  private styleGpu2d(id: number, style: PlotStyle) {
    const p = this.plots.get(id)
    const layer = this.gpu2d.get(id)
    const g = layer?.ready ? layer : undefined
    if (!p) return
    const visible = mainPlotVisible(p, style) && !(p.kind !== 'curve' && this.covered(id))
    // ためた格子の層（SL5）を出している間は、メッシュの塗り（古い位置の絵）と、その境目の線を隠す
    const vl = this.volumes.get(id)
    const vol = !!vl && vl.shown && vl.ready
    if (p.kind === 'curve') {
      p.line.visible = visible && !g
    } else {
      // 連結成分の色分け（PT2）では、塗りは成分ごとの色の画像に任せる（メッシュの塗りは隠し、画素ごとの描き方は uFill = 0）
      p.group.children[0].visible = !g && !vol && !p.setComponents
      for (const l of p.outlines) l.visible = !vol && (!g || l.userData.gpuDrawn !== true)
      if (p.outside) p.outside.visible = !g && !vol
    }
    if (!layer) return
    layer.mesh.visible = visible
    if (layer.value) {
      // 値の塗り（SL4）: メッシュの塗りと同じ色の範囲・等値線・色の段・格子線
      const look = value2dLook(p.kind === 'surface' && p.paint ? p.paint : [0, 1], style)
      if (p.kind === 'surface' && p.heat && !p.paint) {
        // z = f(x, y) の塗り分け: 色はメッシュの塗り（uHeat）と同じ。範囲は元の座標の値に戻す（画素ごとの式の値は、ずらしていない）
        const s = this.heatShift.get(id) ?? 0
        const r = p.grid.uHeatRange.value
        Object.assign(look, heat2dLook([r.x + s, r.y + s], style))
      }
      setValue2dLook(layer.mat.uniforms as Value2dUniforms, look, style.color)
      return
    }
    const u = layer.mat.uniforms as Gpu2dUniforms
    u.uColor.value.set(style.color)
    // 曲線は式の線の太さ、領域の境目はメッシュの道と同じ 2.5（内部・境界・外部の塗り分けでは 1.5 倍。PT0）
    const paint = p.kind === 'surface' && p.setPaint === true
    u.uWidth.value = layer.eq === 1 ? style.lineWidth : paint ? 2.5 * SET_PAINT_WIDTH : 2.5
    // 外部の灰色の塗り（PT0）。0 なら今までと同じ絵
    // （材質の色は線形の値。シェーダーの最後で sRGB に直る）
    const oc = SET_OUTSIDE_COLOR
    u.uOutside.value.set(oc.r, oc.g, oc.b, paint && layer.eq === 0 ? SET_OUTSIDE_ALPHA : 0)
    // 面の材質は光が当たって明るくなる分、同じ不透明度でも濃く見える。それに近い濃さにする
    const opacity = Math.min(1, Math.max(0, style.opacity))
    u.uFill.value = p.kind === 'surface' && p.setComponents ? 0 : opacity * 0.88
    const gs = style.grid
    const sp = (v: number) => (gs.enabled && Number.isFinite(v) && v > 0 ? v : 0)
    u.uGridSpacing.value.set(sp(gs.x), sp(gs.y))
    u.uGridColor.value.set(style.color).multiplyScalar(0.3 + 0.7 * (1 - opacity))
    u.uGridStrength.value = 0.75 + 0.25 * (1 - opacity)
    u.uGridWidth.value = gs.width
  }

  /**
   * 曲面の 3D オブジェクトに 1 次式 q = M p + t を掛ける（[M の 1 行目, t₀, 2 行目, t₁, 3 行目, t₂] の 12 個。null なら掛けない）。
   * 回す前の形で作った陰関数は、回転だけが変わったら、形を作り直さずにこれだけを変えて描く（GPU で回す）。
   * 格子線は表示中の座標で引く（uGridWorld）。表示範囲・切り口で切り落とす平面は、もともと表示中の座標
   */
  setPlotTransform(id: number, t: ArrayLike<number> | null) {
    // 回す前の式で描いている光線は、同じ 1 次式を uniform に入れる（GLSL は作り直さない）
    const layer = this.gpu3d.get(id)
    if (layer && t && t.length === 12) {
      applyShownRotation(layer.ray, layer.axes, t)
      this.dirty = true
    }
    const p = this.plots.get(id)
    if (!p || p.kind !== 'surface') return
    const main = p.group.children[0] as THREE.Mesh
    if (t && t.length === 12) {
      main.matrixAutoUpdate = false
      main.matrix.set(t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8], t[9], t[10], t[11], 0, 0, 0, 1)
      main.matrixWorldNeedsUpdate = true
      p.grid.uGridWorld.value = 1
    } else if (!main.matrixAutoUpdate) {
      main.matrix.identity()
      main.matrixAutoUpdate = true
      main.matrixWorldNeedsUpdate = true
      p.grid.uGridWorld.value = 0
    }
    this.dirty = true
  }

  // ---- 切り口 ----

  /** 曲面・曲線・ふたの材質に、切り落とす平面を設定し直す */
  private applyClipping() {
    this.clipPlanes = this.cutPlane ? [...this.boxPlanes, this.cutPlane] : this.boxPlanes
    this.openPlanes = this.clipPlanes.map((pl) => (pl === this.cutPlane ? pl : FAR_PLANE))
    for (const g of this.gpu3d.values()) this.applyRayCut(g.ray)
    for (const g of this.des.values()) this.applyDeCut(g.u)
    for (const g of this.geodesics.values()) (g.material as THREE.Material).clippingPlanes = this.clipPlanes
    for (const l of this.lessons.values()) for (const o of [l.plane, l.curve, l.tangent]) (o.material as THREE.Material).clippingPlanes = this.clipPlanes
    for (const line of this.multiPaths.values()) (line.material as THREE.Material).clippingPlanes = this.clipPlanes
    for (const e of this.extras.values()) {
      ;(e.line.material as THREE.Material).clippingPlanes = this.clipPlanes
      ;(e.dots.material as THREE.Material).clippingPlanes = this.clipPlanes
    }
    for (const layer of this.linearLayers.values()) layer.setClipping(this.clipPlanes)
    this.scenes.clip(this.clipPlanes)
    for (const s of this.shells.values()) s.clip(this.clipPlanes)
    for (const m of this.locusMarks.values()) {
      for (const o of [m.now, m.named, m.lines, m.excluded]) if (o) (o.material as THREE.Material).clippingPlanes = this.clipPlanes
    }
    for (const t of this.paramTrails.values()) {
      for (const o of t.group.children) ((o as THREE.Points).material as THREE.Material).clippingPlanes = this.clipPlanes
    }
    for (const p of this.plots.values()) {
      if (p.kind === 'curve') {
        ;(p.line.material as THREE.Material).clippingPlanes = this.clipPlanes
        ;(p.dots.material as THREE.Material).clippingPlanes = this.clipPlanes
        continue
      }
      ;((p.group.children[0] as THREE.Mesh).material as THREE.Material).clippingPlanes = this.clipPlanes
      if (p.outside) (p.outside.material as THREE.Material).clippingPlanes = this.clipPlanes
      // ふたは切り口の平面の上にあるので、切り口の平面では切らない
      if (p.cap) (p.cap.material as THREE.Material).clippingPlanes = this.boxPlanes
      if (p.capEdge) (p.capEdge.material as THREE.Material).clippingPlanes = this.boxPlanes
      for (const l of p.outlines) (l.material as THREE.Material).clippingPlanes = this.clipPlanes
      this.applyVolumeCut(p)
      if (p.stencil) {
        ;(p.stencil.inc.material as THREE.Material).clippingPlanes = this.clipPlanes
        ;(p.stencil.dec.material as THREE.Material).clippingPlanes = this.clipPlanes
        ;(p.stencil.quad.material as THREE.Material).clippingPlanes = this.boxPlanes
      }
    }
    for (const id of this.curtains.keys()) this.applyCurtainClip(id)
    for (const id of this.plots.keys()) this.updateStencil(id)
    for (const g of this.coordGrids.values()) (g.line.material as THREE.Material).clippingPlanes = this.clipPlanes
    for (const { line, dots } of this.limitSources.values()) {
      line.material.clippingPlanes = this.clipPlanes
      dots.material.clippingPlanes = this.clipPlanes
    }
    for (const trail of this.rotationTrails.values()) {
      if (trail.kind === 'surface') trail.surface.setClipping(this.clipPlanes)
      else trail.lines.material.clippingPlanes = trail.dots.material.clippingPlanes = this.clipPlanes
    }
    this.dirty = true
  }

  /**
   * 切り口を設定する（null なら切らない）。画面の軸 axis の座標が pos の平面で切り、
   * keepBelow なら座標が pos 以下の側を残す
   */
  setCut(cut: CutRequest) {
    this.cut = cut && { ...cut }
    if (!cut) {
      this.cutPlane = null
    } else {
      const n = new THREE.Vector3().setComponent(cut.axis, cut.keepBelow ? -1 : 1)
      this.cutPlane = new THREE.Plane(n, cut.keepBelow ? cut.pos : -cut.pos)
    }
    this.stencilSideKept = null
    this.applyClipping()
  }

  /** 陰関数・範囲で重ねた立体の切り口のふたを設定する（null なら消す） */
  setCap(id: number, cap: CapData | null, style: PlotStyle) {
    const p = this.plots.get(id)
    if (!p || p.kind !== 'surface') return
    this.dirty = true
    this.notMotion = true
    this.setCapEdges(id, p, cap)
    if (p.cap) {
      p.cap.geometry.dispose()
      if (!cap || cap.indices.length === 0) {
        ;(p.cap.material as THREE.Material).dispose()
        p.group.remove(p.cap)
        p.cap = null
        return
      }
    }
    if (!cap || cap.indices.length === 0) return
    const geo = new THREE.BufferGeometry()
    const pos = new THREE.BufferAttribute(cap.positions, 3)
    geo.setAttribute('position', pos)
    geo.setAttribute('normal', new THREE.BufferAttribute(cap.normals, 3))
    // 媒介変数の図形の格子の間隔は u・v のものなので、位置（x, y, z）で決まるふたには引かない
    geo.setAttribute('gridCoord', p.uvSpan ? new THREE.BufferAttribute(new Float32Array(cap.positions.length).fill(-1e30), 3) : pos)
    geo.setAttribute('complexValue', pos)
    geo.setIndex(new THREE.BufferAttribute(cap.indices, 1))
    if (p.cap) {
      p.cap.geometry = geo
    } else {
      // 格子線は曲面と同じ設定（x, y, z の間隔）で引く
      p.cap = new THREE.Mesh(geo, createSurfaceMaterial(p.grid, this.boxPlanes, true))
      this.transparency.register(p.cap.material as THREE.MeshStandardMaterial)
      p.cap.frustumCulled = false // 切り口は表示範囲の中（外接球を求めない。下の曲面と同じ）
      p.group.add(p.cap)
      this.setStyle(id, style)
    }
    // ふたは曲面の group の中: ふたを作った結果の基準点と、曲面の基準点の差に置く（文書 3 の K0。ふつうはどちらも 0）
    const po = this.plotOrigins.get(id)
    const co = cap.origin
    if (po || co || p.cap.position.lengthSq() > 0) {
      p.cap.position.set((co?.[0] ?? 0) - (po?.[0] ?? 0), (co?.[1] ?? 0) - (po?.[1] ?? 0), (co?.[2] ?? 0) - (po?.[2] ?? 0))
    }
  }

  /** 表示範囲の形で切ったふたの縁の線（ふたの物の子にして、位置を一緒に動かす。無ければ消す） */
  private setCapEdges(id: number, p: Extract<PlotObject, { kind: 'surface' }>, cap: CapData | null) {
    const pts = cap?.edges?.length ? cap.edges : null
    if (p.capEdge) {
      p.capEdge.geometry.dispose()
      if (pts) p.capEdge.geometry = this.curveGeometry(pts)
      else {
        this.retired.push(p.capEdge.material as THREE.Material)
        p.group.remove(p.capEdge)
        p.capEdge = null
      }
    } else if (pts) {
      const mat = lineMaterial({ linewidth: 2, clippingPlanes: this.boxPlanes })
      mat.resolution.set(this.viewW, this.viewH)
      const line = new LineSegments2(this.curveGeometry(pts), mat)
      line.frustumCulled = false
      line.raycast = () => {}
      p.capEdge = line
      p.group.add(line)
      const style = this.styles.get(id)
      if (style) queueMicrotask(() => this.setStyle(id, style))
    }
    if (p.capEdge && cap) {
      const [po, co] = [this.plotOrigins.get(id), cap.origin]
      p.capEdge.position.set((co?.[0] ?? 0) - (po?.[0] ?? 0), (co?.[1] ?? 0) - (po?.[1] ?? 0), (co?.[2] ?? 0) - (po?.[2] ?? 0))
    }
  }

  /** 媒介変数表示の立体のステンシルのふたを、切っているなら作り、切っていないなら消す */
  private updateStencil(id: number) {
    const p = this.plots.get(id)
    if (!p || p.kind !== 'surface') return
    const want = p.solid && this.cutPlane !== null && this.cut !== null && this.domain !== null
    if (!want) {
      if (p.stencil) {
        for (const m of [p.stencil.inc, p.stencil.dec, p.stencil.quad]) {
          ;(m.material as THREE.Material).dispose()
          p.group.remove(m)
        }
        p.stencil.quad.geometry.dispose()
        p.stencil = null
      }
      return
    }
    const main = p.group.children[0] as THREE.Mesh
    if (!p.stencil) {
      const pass = (op: THREE.StencilOp) =>
        new THREE.MeshBasicMaterial({
          colorWrite: false,
          depthWrite: false,
          depthTest: false,
          stencilWrite: true,
          stencilFunc: THREE.AlwaysStencilFunc,
          stencilFail: op,
          stencilZFail: op,
          stencilZPass: op,
          clippingPlanes: this.clipPlanes,
        })
      const inc = new THREE.Mesh(p.geo, pass(THREE.IncrementWrapStencilOp))
      const dec = new THREE.Mesh(p.geo, pass(THREE.DecrementStencilOp))
      this.transparency.register(inc.material)
      this.transparency.register(dec.material)
      const quadMat = new THREE.MeshStandardMaterial({
        side: THREE.DoubleSide,
        roughness: 0.7,
        metalness: 0.05,
        stencilWrite: true,
        stencilRef: 0,
        stencilFunc: THREE.NotEqualStencilFunc,
        stencilFail: THREE.ReplaceStencilOp,
        stencilZFail: THREE.ReplaceStencilOp,
        stencilZPass: THREE.ReplaceStencilOp,
        clippingPlanes: this.boxPlanes,
      })
      const quad = new THREE.Mesh(new THREE.BufferGeometry(), quadMat)
      this.transparency.register(quadMat)
      // 次の立体のために、ステンシルを 0 に戻しておく（ふたが描かれなかった画素も含めて）
      quad.onAfterRender = (r) => r.clearStencil()
      const base = -3000 + 3 * p.order
      inc.renderOrder = base
      dec.renderOrder = base + 1
      quad.renderOrder = base + 2
      for (const m of [inc, dec, quad]) m.frustumCulled = false
      p.stencil = { inc, dec, quad }
      p.group.add(inc, dec, quad)
      this.stencilSideKept = null // 次の描画で向きを決め直す
      const style = this.styles.get(id)
      if (style) queueMicrotask(() => this.setStyle(id, style)) // 色・不透明度をふたにも反映する
    }
    // 切り口の長方形（表示範囲の断面）。法線は切り落とした側に向ける
    const d = this.domain!
    const cut = this.cut!
    const lo = [d.xmin, d.ymin, d.zmin]
    const hi = [d.xmax, d.ymax, d.zmax]
    const [a, b] = [0, 1, 2].filter((k) => k !== cut.axis)
    // 曲面の group は基準点に置いてある（文書 3 の K0）ので、その差で
    const po = this.plotOrigins.get(id)
    const corner = (u: number, v: number) => {
      const q = [0, 0, 0]
      q[cut.axis] = cut.pos
      q[a] = u ? hi[a] : lo[a]
      q[b] = v ? hi[b] : lo[b]
      if (po) for (let k = 0; k < 3; k++) q[k] -= po[k]
      return q
    }
    const nrm = [0, 0, 0]
    nrm[cut.axis] = cut.keepBelow ? 1 : -1
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.Float32BufferAttribute([...corner(0, 0), ...corner(1, 0), ...corner(1, 1), ...corner(0, 1)], 3))
    geo.setAttribute('normal', new THREE.Float32BufferAttribute([...nrm, ...nrm, ...nrm, ...nrm], 3))
    // 三角形の向き: (a, b, 切る軸) が x→y→z の順の巡回なら、頂点の順のままで +軸 の向き
    const up = (a + 1) % 3 === b
    geo.setIndex(up === cut.keepBelow ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2])
    p.stencil.quad.geometry.dispose()
    p.stencil.quad.geometry = geo
    p.stencil.inc.geometry = p.stencil.dec.geometry = p.geo
  }

  /** ステンシルの inc / dec で使っている面の向きが、カメラが残した側にいるときのものか */
  private stencilSideKept: boolean | null = null

  /** カメラが切り口のどちら側にいるかで、ステンシルで数える面の向きを入れ替える */
  private updateStencilSides() {
    if (!this.cutPlane) return
    const kept = this.cutPlane.distanceToPoint(this.camera.position) >= 0
    if (kept === this.stencilSideKept) return
    this.stencilSideKept = kept
    for (const p of this.plots.values()) {
      if (p.kind !== 'surface' || !p.stencil) continue
      const set = (m: THREE.Mesh, side: THREE.Side) => {
        const mat = m.material as THREE.Material
        if (mat.side !== side) {
          mat.side = side
          mat.needsUpdate = true
        }
      }
      // 「入る」面: カメラが残した側なら表面（カメラから P まで）、切り落とした側なら裏面（P から奥）
      set(p.stencil.inc, kept ? THREE.FrontSide : THREE.BackSide)
      set(p.stencil.dec, kept ? THREE.BackSide : THREE.FrontSide)
    }
  }

  private surfaceGeometry(mesh: MeshData): THREE.BufferGeometry {
    const geo = new THREE.BufferGeometry()
    const pos = new THREE.BufferAttribute(mesh.positions, 3)
    geo.setAttribute('position', pos)
    geo.setAttribute('normal', new THREE.BufferAttribute(mesh.normals, 3))
    geo.setAttribute('gridCoord', mesh.gridCoords.length > 0 ? new THREE.BufferAttribute(mesh.gridCoords, 3) : pos)
    // 複素数の色分けをしないときも、シェーダーが読む属性は用意しておく（使わないので位置で代用）
    geo.setAttribute('complexValue', mesh.complexValues.length > 0 ? new THREE.BufferAttribute(mesh.complexValues, 3) : pos)
    geo.setIndex(new THREE.BufferAttribute(mesh.indices, 1))
    // 粗い版（陰関数）: 自分の頂点を持つ。格子線用の座標は位置で代用する（陰関数はもともとそう）。色分けの値があれば使う
    // （等値面を重ねたもの・複素数の陰関数の色分け。無いと、動かしている間だけ位置で色が付いてしまう）
    if (mesh.lod && mesh.lod.indices.length > 0) {
      const lod = new THREE.BufferGeometry()
      const lp = new THREE.BufferAttribute(mesh.lod.positions, 3)
      lod.setAttribute('position', lp)
      lod.setAttribute('normal', new THREE.BufferAttribute(mesh.lod.normals, 3))
      lod.setAttribute('gridCoord', lp)
      const cv = mesh.lod.complexValues
      lod.setAttribute('complexValue', cv && cv.length === mesh.lod.positions.length ? new THREE.BufferAttribute(cv, 3) : lp)
      lod.setIndex(new THREE.BufferAttribute(mesh.lod.indices, 1))
      geo.userData.lod = lod
    }
    // 粗い版: 頂点のデータは同じものを使い、三角形の頂点番号だけが違う
    else if (mesh.lodIndices.length > 0) {
      const lod = new THREE.BufferGeometry()
      for (const name of Object.keys(geo.attributes)) lod.setAttribute(name, geo.attributes[name])
      lod.setIndex(new THREE.BufferAttribute(mesh.lodIndices, 1))
      geo.userData.lod = lod
    }
    return geo
  }

  private setSurface(id: number, mesh: MeshData) {
    // 表と裏は1つの材質で描く（裏面はシェーダーで暗くする）
    const grid = createGridUniforms(this.pixelScale, this.boxUniforms)
    const group = new THREE.Group()
    const geo = this.surfaceGeometry(mesh)
    const surface = new THREE.Mesh(geo, createSurfaceMaterial(grid, this.clipPlanes))
    this.transparency.register(surface.material)
    // 曲面はいつも表示範囲の箱の中にあるので、視錐台の判定はしない。判定すると、three.js が新しい形ごとに外接球を
    // 点を 1 つずつ読んで求める（再生中は返事のたびに。数十万点の形で数十 ms）。カーソルの下の点を探すときは、
    // three.js が必要になったときに求める
    surface.frustumCulled = false
    surface.raycast = fastRaycast
    this.planRaycast()
    group.add(surface)
    const uvSpan = mesh.params.length >= 2 ? mesh.paramSpan : null
    this.applyValueRange(grid, mesh)
    grid.uHeat.value = mesh.heat ? 1 : 0
    grid.uNoBackShade.value = this.flat ? 1 : 0
    const hs = this.heatShift.get(id) ?? 0
    if (this.domain) grid.uHeatRange.value.set(this.domain.zmin - hs, this.domain.zmax - hs)
    this.plots.set(id, {
      kind: 'surface',
      group,
      geo,
      grid,
      uvSpan,
      solid: mesh.solid,
      cap: null,
      stencil: null,
      order: this.nextOrder++,
      outlines: [],
      vivid: mesh.vivid === true,
      diverging: mesh.diverging === true,
      volume: null,
      heat: mesh.heat,
      paint: paintOf(mesh),
    })
    this.applyLod(this.plots.get(id)!)
    this.setOutlines(this.plots.get(id)!, mesh)
    this.setVolume(this.plots.get(id)!, mesh)
    this.root.add(group)
  }

  /** 頂点の値の色付け: 表示していない座標の値（valueRange があるとき）か、複素数の偏角 */
  private applyValueRange(grid: GridUniforms, mesh: MeshData) {
    const vr = mesh.valueRange
    grid.uValue.value = vr ? 1 : 0
    if (vr) {
      grid.uValueRange.value.set(vr[0], vr[1])
      const lr = logRange(vr, mesh.complexValues)
      grid.uValueLogRange.value.set(lr[0], lr[1])
    }
    grid.uComplex.value = !vr && mesh.complexValues.length > 0 ? 1 : 0
  }

  /**
   * 色の段（文書 12 の IV2）の幅を、色の範囲から決めて uniform に入れる（計算し直さない）。値の色は値の範囲、2D の塗り分けは
   * 縦の表示範囲を、およそ style.bands 段のきりの良い幅で分ける。対数の目盛りでは、0〜1 に直した値を N 等分する（−N を入れる）
   */
  private applyBands(grid: GridUniforms, style: PlotStyle | undefined) {
    const n = style?.bands ?? 0
    let step = 0
    if (n > 0) {
      if (grid.uValue.value > 0.5) {
        const r = grid.uValueRange.value
        step = grid.uValueLog.value > 0.5 ? -n : bandStep(r.x, r.y, n)
      } else if (grid.uHeat.value > 0.5) {
        const r = grid.uHeatRange.value
        step = bandStep(r.x, r.y, n)
      }
    }
    grid.uBandStep.value = step
  }

  /**
   * 2D の塗り分け・高さの色（文書 12 の IV3）の塗り方と色の範囲を入れ、色の段の幅を決め直す（計算し直さない）。
   * 高さの色があれば、範囲は図形の高さのうち縦の表示範囲に入るものの最小〜最大（発散型は ±最大。D7）。
   * heightRangeOf があれば、その行の範囲を借りる。高さの色が無い 2D の塗り分けは、描いた値の範囲（2D では縦の表示範囲が見えないので、
   * それで決めると、値の小さい式が 1 色になる）。値が全部同じなら縦の表示範囲
   */
  private applyHeat(id: number) {
    const p = this.plots.get(id)
    if (p?.kind !== 'surface') return
    const style = this.styles.get(id)
    const hc = style?.heightColor
    const g = p.grid
    g.uHeat.value = p.heat || hc ? 1 : 0
    g.uHeightMap.value = style?.valueColors ? RAMP + 1 : hc ? COLORMAP_INDEX[hc] + 1 : 0
    const d = this.domain
    if (d) {
      const r = hc ? this.heightRangeOf(style?.heightRangeOf ?? id, style?.valueColors ? !!style.valueColors.zero : hc === 'signed') : p.heat && this.flat ? this.fitRangeOf(id) : null
      // 範囲は元の座標の値。シェーダーが比べる値は基準点の縦からの差（文書 3 の K0）
      const s = this.heatShift.get(id) ?? 0
      if (r) g.uHeatRange.value.set(r[0] - s, r[1] - s)
      else g.uHeatRange.value.set(d.zmin - s, d.zmax - s)
    }
    this.applyBands(g, style)
    this.reportScale(id)
    // 画素ごとの塗りも、同じ範囲で
    if (style && this.gpu2d.get(id)?.value) this.styleGpu2d(id, style)
    // 2D の平らな幕の縁の線（値の色）も、面と同じ範囲で塗り直す（範囲を借りる行が変わった・借りている行が作り直された。IV6）
    if (this.curtains.has(id)) this.curtainLineColors(id)
  }

  /** 図が使っている値の色の範囲と色が変わった（無くなったら null）。式の下の色の帯は、これだけから描く */
  onValueScale: ((id: number, s: DrawnScale | null) => void) | null = null
  /** スライダー・再生で形を動かしている間か（App が決める）。その間は、値の色の範囲を縮めない */
  holdRange: (() => boolean) | null = null
  private told = new Map<number, string>()
  private reportScale(id: number) {
    const s = this.drawnScale(id)
    const key = JSON.stringify(s)
    if ((this.told.get(id) ?? 'null') === key) return
    if (s) this.told.set(id, key)
    else this.told.delete(id)
    this.onValueScale?.(id, s)
  }
  /** 今の材質の値から読む（色を決める所はほかに置かない） */
  private drawnScale(id: number): DrawnScale | null {
    const p = this.plots.get(id)
    const style = this.styles.get(id)
    if (p?.kind !== 'surface' || !style) return null
    // 不等式の領域の霧は、奥行きをまとめる見せ方（通る長さ・深さ）のときだけ、色が数を表す
    if (p.volume && p.volume.u.uRegion.value > 0.5) return filmScale(p.volume.u)
    const g = p.grid
    const more = { ...(style.valueColors ? { colors: style.valueColors } : {}), ...(style.bands ? { bands: style.bands } : {}) }
    // 値が複素数の格子: 色は偏角
    if (p.volume && p.volume.u.uRegion.value < 0.5 && p.volume.u.uComplex.value > 0.5 && !this.flat) return { range: [-Math.PI, Math.PI], map: 'arg' }
    if (p.volume && p.volume.u.uRegion.value < 0.5 && p.volume.u.uComplex.value < 0.5 && !(p.paint && this.flat)) {
      const film = filmScale(p.volume.u)
      if (film) return film
      const r = p.volume.u.uRange.value
      return { range: [r.x, r.y], map: p.volume.look === 'fog' ? (style.hidden?.colormap ?? 'viridis') : this.solidMap(style, r), ...(style.valueColors ? { colors: style.valueColors } : {}), ...(p.volume.look !== 'fog' && style.bands ? { bands: style.bands } : {}), ...(p.volume.look === 'shells' && p.volume.shells?.length ? { shells: p.volume.shells, ...(p.volume.u.uUneven.value > 0.5 ? { places: Array.from(p.volume.u.uShellPlaces.value.subarray(0, p.volume.shells.length)) } : {}) } : {}) }
    }
    if (g.uValue.value > 0.5 || p.paint) {
      const [r, l] = [g.uValueRange.value, g.uValueLogRange.value]
      const log = g.uValueLog.value > 0.5 && l.y > l.x
      return { range: log ? [l.x, l.y] : [r.x, r.y], map: p.vivid ? (p.diverging ? 'facing' : 'vivid') : p.diverging ? (style.valueColor ? 'signed' : 'diverge') : (style.hidden?.colormap ?? 'viridis'), ...more, ...(log ? { log } : {}) }
    }
    if (g.uHeat.value > 0.5) {
      const s = this.heatShift.get(id) ?? 0
      const r = g.uHeatRange.value
      return { range: [r.x + s, r.y + s], map: style.heightColor ?? 'heat', ...more }
    }
    return null
  }

  /** 2D の塗り分けの、描いた値の範囲（元の座標の値。図形が同じ間は数え直さない） */
  private fitRangeOf(id: number): [number, number] | null {
    const p = this.plots.get(id)
    if (p?.kind !== 'surface') return null
    const a = p.geo.getAttribute('gridCoord')
    if (!a) return null
    const version = (a as THREE.BufferAttribute).version
    let had = this.fitRanges.get(p.geo)
    if (!had || had.from !== a || had.version !== version) {
      had = { from: a, version, range: fitRange(a.array as ArrayLike<number>, a.itemSize, 2) }
      this.fitRanges.set(p.geo, had)
    }
    const s = this.heatShift.get(id) ?? 0
    return had.range && [had.range[0] + s, had.range[1] + s]
  }
  private fitRanges = new WeakMap<object, { from: object; version: number; range: [number, number] | null }>()

  /** 行 id の図形の高さ（格子用の座標の 3 つ目。2D の塗り分けは値、3D の曲面は z）の、縦の表示範囲に入る範囲（D7） */
  private heightRangeOf(id: number, signed: boolean): [number, number] | null {
    const p = this.plots.get(id)
    const d = this.domain
    if (p?.kind !== 'surface' || !d) return null
    const a = p.geo.getAttribute('gridCoord')
    if (!a) return null
    // 頂点の z が基準点の縦からの差なら、元の座標の値に戻してから（文書 3 の K0）
    const s = this.heatShift.get(id)
    if (s) {
      const arr = a.array as ArrayLike<number>
      const zs = new Float64Array(Math.floor(arr.length / a.itemSize))
      for (let i = 0; i < zs.length; i++) zs[i] = arr[i * a.itemSize + 2] + s
      return heightRange(zs, d.zmin, d.zmax, signed, 1, 0)
    }
    return heightRange(a.array as ArrayLike<number>, d.zmin, d.zmax, signed, a.itemSize, 2)
  }

  /** 持ち上げ λ（行の id → 0〜1。1 の行は入れない。IV3） */
  private lifts = new Map<number, number>()
  /** 高さの値（格子用の座標の 3 つ目）が元の座標の z から引いた分（頂点の z を使う 3D の曲面の、基準点の縦。文書 3 の K0。0 の行は入れない） */
  private heatShift = new Map<number, number>()

  /**
   * 持ち上げ（文書 12 の IV3）: 3D 表示で、行 id の図形を基準の高さ z₀（liftBase。D8）から縦に λ 倍して描く。
   * 3D オブジェクト（曲面は group、曲線は線）の縦の拡大で、頂点は書き換えず、計算し直さない。色と等高線は拡大の前の座標（gridCoord）で
   * 決まるので動かない。λ は覚えておき、作り直した図形・表示範囲の変更・2D ⇔ 3D の切り替えのたびに入れ直す（2D 表示では 1）
   */
  setLift(id: number, lambda: number | undefined) {
    if (lambda === undefined || !(lambda < 1)) this.lifts.delete(id)
    else this.lifts.set(id, lambda)
    this.applyLift(id)
  }

  /** 持ち上げられている（λ < 1 の）行か。押して値を見るときは、元の高さと位置がずれるので探さない */
  private lifted(id: number): boolean {
    return !this.flat && this.lifts.has(id)
  }

  private applyLift(id: number) {
    const p = this.plots.get(id)
    if (!p) return
    const obj = p.kind === 'surface' ? p.group : p.line
    const l = this.flat ? 1 : liftScale(this.lifts.get(id))
    const z0 = this.domain ? liftBase(this.domain.zmin, this.domain.zmax) : 0
    // 頂点は基準点の縦 o_z からの差（文書 3 の K0）: 元の座標の z = o_z + 差 を z₀ から λ 倍する
    const oz = this.plotOrigins.get(id)?.[2] ?? 0
    const lifted = l === 1 ? 0 : (1 - l) * z0
    const pz = oz === 0 ? lifted : lifted + l * oz
    if (obj.scale.z === l && obj.position.z === pz) return
    // 頂点は書き換えない。法線は three.js が逆転置の行列で直す。子（境目の線・切り口のふた・回した陰関数の行列）も一緒に動く
    obj.scale.z = l
    obj.position.z = pz
    this.dirty = true
  }

  /** 伝達関数の箱を作り直す（格子の値が無ければ消す）。箱は計算したときの表示範囲 */
  private setVolume(p: PlotObject, mesh: MeshData) {
    if (p.kind !== 'surface') return
    // 前の箱が見えていたか（見えていたなら、そのシェーダーはもうコンパイルしてある）
    const had = p.volume
    const wasShown = had !== null && had.box.parent === p.group
    // 世界を回している間（同じ格子の置き直し）は、写し方だけを替える。格子を送り直さない
    if (had && mesh.volume && had.mesh.values === mesh.volume.values && had.mesh.edge === mesh.volume.edge && this.domain) {
      const turned = !!had.mesh.place !== !!mesh.volume.place
      had.mesh = mesh.volume
      this.placeVolume(p)
      // 奥行きをまとめる見せ方・3 枚の断面は、写し方の無い図だけ
      const style = turned ? this.styles.get(this.idOf(p)) : undefined
      if (style) this.styleSolid(p, had, style)
      return
    }
    if (had) {
      had.u.uTex.value.dispose()
      had.u.uNrm.value?.dispose()
      had.box.geometry.dispose()
      p.group.remove(had.box)
      p.volume = null
    }
    /** 前の材質を使わないとき */
    const drop = () => {
      if (!had) return
      ;(had.box.material as THREE.Material).dispose()
      this.dropGrains(p, had)
      this.dropSheets(p, had)
      dropFilm(had.u)
    }
    const v = mesh.volume
    const d = this.domain
    if (!v || !d) return drop()
    const edgeUnit = v.edge ? valueUnit(v.edge) : 1
    let u = createVolumeUniforms(volumeTexture(v.values, v.n, v.edge, v.unit, edgeUnit, !!v.unit && this.renderer.extensions.has('OES_texture_float_linear')), !!v.edge)
    if (u.uTex.value.type === THREE.HalfFloatType) {
      u.uUnit.value = v.unit ?? 1
      u.uEdgeUnit.value = edgeUnit
    }
    const vb = v.box ?? [d.xmin, d.xmax, d.ymin, d.ymax, d.zmin, d.zmax]
    u.uBoxMin.value.set(vb[0], vb[2], vb[4])
    u.uBoxMax.value.set(vb[1], vb[3], vb[5])
    if (mesh.valueRange) {
      let [a, b] = mesh.valueRange
      // スライダーを動かしている間は、色の範囲を広げるだけにする（コマごとに縮めると、同じ値の色と殻の値が飛び移ってちらつく）
      if (wasShown && this.holdRange?.() && had.u.uRegion.value < 0.5) [a, b] = [Math.min(a, had.u.uRange.value.x), Math.max(b, had.u.uRange.value.y)]
      u.uRange.value.set(a, b)
    }
    // 動かしている間の粗い格子でも、歩数はふだんと同じ（ぼやけた面の幅が格子によらないので、踏み外さない）
    u.uSteps.value = Math.min(192, Math.max(120, Math.round(1.5 * v.n)))
    u.uN.value = v.n
    u.uComplex.value = v.values.length === 2 * v.n ** 3 ? 1 : 0
    // 値の範囲が無い格子は、不等式の領域の霧。境目の薄い所を踏み外さないよう、歩数を多めにする
    u.uRegion.value = mesh.valueRange ? 0 : 1
    // 霧の歩幅可変（docs/plan-performance.md の Q7）。?fogstep=0 で今までの決まった歩幅（比べる用）
    u.uAdaptive.value = typeof location !== 'undefined' && new URLSearchParams(location.search).get('fogstep') === '0' ? 0 : 1
    u.uRayMin.value.copy(u.uBoxMin.value)
    u.uRayMax.value.copy(u.uBoxMax.value)
    if (!mesh.valueRange && v.values instanceof Float32Array) {
      u.uSteps.value = Math.min(256, Math.max(96, Math.round(2.5 * v.n)))
      // 光線は、領域（境目から 3 マスまで）を囲む箱の中だけ進める（何も無い所を歩くのが、霧の重さのほとんど）
      const b = regionBounds(v.values, v.n, [d.xmin, d.ymin, d.zmin], [d.xmax, d.ymax, d.zmax])
      if (!b) {
        u.uTex.value.dispose()
        return drop()
      }
      u.uRayMin.value.set(...b[0])
      u.uRayMax.value.set(...b[1])
      // 陰影の法線は、点ごとに求めておいた向きを 1 回読む（値を 6 回読んで勾配を求めるのが、霧の読みのほとんど。Q7）
      if (v.normals) {
        u.uNrm.value = regionNormalTexture(v.normals, v.n)
        u.uNormals.value = fogNormalsOn() ? 1 : 0
      }
    }
    // 値のある所が箱の一部だけなら、そこを囲む箱の中だけを進める
    const b = v.edge ? definedBounds(v.edge, v.n, [vb[0], vb[2], vb[4]], [vb[1], vb[3], vb[5]]) : null
    if (b) {
      u.uRayMin.value.set(b[0][0], b[0][1], b[0][2])
      u.uRayMax.value.set(b[1][0], b[1][1], b[1][2])
    }
    const lo = u.uRayMin.value
    const hi = u.uRayMax.value
    const geo = new THREE.BoxGeometry(hi.x - lo.x, hi.y - lo.y, hi.z - lo.z)
    geo.translate((lo.x + hi.x) / 2, (lo.y + hi.y) / 2, (lo.z + hi.z) / 2)
    // 前半は表向き、後半は同じ三角形の裏返し（下の onBeforeRender でどちらかを描く）
    const front = Array.from(geo.index!.array)
    geo.setIndex([...front, ...front.map((_, k) => front[k - (k % 3) + 2 - (k % 3)])])
    geo.clearGroups()
    geo.setDrawRange(0, front.length)
    const now = this.styles.get(this.idOf(p))
    // 見えていた図の続き（スライダー・再生）は、材質をそのまま使って値だけを入れ替える。
    // 作り直すと、使う人のいなくなったシェーダーが捨てられ、次の 1 コマで組み立て直す間（1〜2 秒）画面が固まる。
    // 見せ方が変わったときも、前の材質のまま出しておき、styleSolid が裏で組み立ててから替える
    const keep = wasShown && had.u.uRegion.value === u.uRegion.value
    if (keep) {
      const [to, from] = [had.u, u] as unknown as Record<string, { value: unknown }>[]
      // 切り開く角は、少し視点が動いただけでは替えないので、前のまま
      for (const k of Object.keys(from)) if (k !== 'uOpenAt' && k !== 'uOpenSide') to[k].value = from[k].value
      u = had.u
    } else drop()
    const look = now && this.filmNow(p, u, v, now) ? 'sight' : now && u.uRegion.value < 0.5 ? volumeLookOf(now) : 'fog'
    const box = new THREE.Mesh(geo, keep ? (had.box.material as THREE.ShaderMaterial) : this.lookMaterial(u, now ? look : 'fog', now?.opacity ?? 1))
    if (keep) (box.material as THREE.ShaderMaterial).uniformsNeedUpdate = true
    box.raycast = () => {} // 視点の操作の「カーソルの下の図形」には使わない
    box.renderOrder = (keep ? had.look : look) === 'sight' ? -1 : 1 // 半透明の面より後に重ねる（奥行きをまとめた図は、箱の向こう側の面に写したものなので先に）
    // ふだんは箱の表の面を描く（中の不透明な図形より手前に霧を重ねる）。視点が箱の中（か、表の面が近くの切り捨ての面で
    // 切られるほど近く）に入ると表の面が画面に無くなり、霧が消えるので、そのときは裏の面を描く（光線は視点から進める）。
    // 材質の side を替えると three.js がシェーダーを組み立て直し、中へ寄った瞬間に 1.4 秒止まる。頂点の並びを裏返した三角形で描く
    const eye = new THREE.Vector3()
    box.onBeforeRender = (_r, _s, camera) => {
      eye.setFromMatrixPosition(camera.matrixWorld)
      if (u.uPlaced.value > 0.5) this.eyeInGrid(u, eye, lo, hi, [box, p.volume?.grains])
      else box.worldToLocal(eye)
      const margin = 2 * ((camera as THREE.PerspectiveCamera).near ?? 0)
      const inside = eye.x > lo.x - margin && eye.x < hi.x + margin && eye.y > lo.y - margin && eye.y < hi.y + margin && eye.z > lo.z - margin && eye.z < hi.z + margin
      geo.setDrawRange(inside ? front.length : 0, front.length)
      const mat = box.material as THREE.ShaderMaterial
      if (p.volume?.look === 'cut' && openCorner(u, lo, hi, eye, p.volume.depth)) mat.uniformsNeedUpdate = true
    }
    p.volume = { box, u, look: keep ? had.look : look, depth: now?.cutDepth ?? CUT_DEPTH, mesh: v, grains: null }
    if (keep && had.grains) {
      p.group.remove(had.grains)
      had.grains.geometry.dispose()
      p.volume.grainStuff = had.grains.material as THREE.ShaderMaterial
    } else if (keep) p.volume.grainStuff = had.grainStuff
    if (keep && had.sheets) {
      // 開いている 3 枚の断面も、材質はそのまま
      p.volume.sheets = had.sheets
      had.sheets.geometry = geo
      had.sheets.onBeforeRender = box.onBeforeRender
    }
    this.placeVolume(p)
    this.placeSheetsOf(p, p.volume)
    const style = this.styles.get(this.idOf(p))
    if (style) applyVolumeStyle(u, hiddenOf(style.hidden, style.valueSign), new THREE.Color(style.color), style.opacity, mesh.valuePaint === true)
    // シェーダーのコンパイルは裏で行い（KHR_parallel_shader_compile。無い環境ではその場で）、終わってから箱を見せる。
    // 最初に描くときにコンパイルすると、その間（Windows の Chrome で 1 秒近く）画面が固まる。
    // 前の箱が見えていた（再生中などで、次の結果に差し替える）ときは、すぐに入れ替える。拡張の無い環境（Firefox・Safari）の
    // compileAsync は、コンパイル済みでも 10 ms 待ってから返事をするので、その間の 1 コマ、箱が消えてちらつく
    if (wasShown) {
      p.group.add(box)
      return
    }
    const show = () => {
      if (p.volume?.box !== box) return // 待っている間に、次の結果が来た・式が消えた
      p.group.add(box)
      this.dirty = true
    }
    this.compileAsync(box).then(show, show)
  }

  /** 格子を画面に置く写し方（4 次元以上の見方。無ければそのまま）を入れる */
  private placeVolume(p: PlotObject) {
    if (p.kind !== 'surface' || !p.volume) return
    const { u, mesh, box, grains } = p.volume
    u.uPlaced.value = mesh.place ? 1 : 0
    if (mesh.place) u.uPlace.value.set(...(mesh.place as Parameters<THREE.Matrix4['set']>))
    // 写した先は元の箱の外に出るので、元の箱での「画面の外なら描かない」は使えない
    for (const m of [box, grains]) if (m) m.frustumCulled = !mesh.place && m !== grains
    this.applyVolumeCut(p)
    this.dirty = true
  }
  /** 格子の座標での視点（同次座標）を uniform に入れ、eye をその点に（無限遠の向こうなら、箱から見たその向きの遠い点に）する */
  private eyeInGrid(u: VolumeUniforms, eye: THREE.Vector3, lo: THREE.Vector3, hi: THREE.Vector3, meshes: (THREE.Mesh | null | undefined)[]) {
    const back = u.uPlace.value.clone().invert()
    const e = u.uEye.value.set(eye.x, eye.y, eye.z, 1).applyMatrix4(back)
    u.uBack.value.setFromMatrix4(back)
    if (e.w > 1e-9) eye.set(e.x, e.y, e.z).divideScalar(e.w)
    else {
      const mid = lo.clone().add(hi).multiplyScalar(0.5)
      eye.set(e.x, e.y, e.z).addScaledVector(mid, -e.w).normalize().multiplyScalar(1e4 * lo.distanceTo(hi)).add(mid)
    }
    for (const m of meshes) if (m) (m.material as THREE.ShaderMaterial).uniformsNeedUpdate = true
  }

  /** 値の格子を切り欠きで描くか霧で描くかを替え、等値線・段・切り口の深さを入れる（格子はそのまま。計算し直さない） */
  private styleSolid(p: PlotObject, v: NonNullable<Extract<PlotObject, { kind: 'surface' }>['volume']>, style: PlotStyle) {
    const r = v.u.uRange.value
    // 等式の F の値は、いつも 0（解の所）が真ん中。断面の値によって F が全部正になっても、配色が切り替わらない
    if ((r.x >= 0 || r.y <= 0) && v.u.uRegion.value < 0.5 && v.u.uComplex.value < 0.5 && equationField(style)) {
      const m = Math.max(Math.abs(r.x), Math.abs(r.y))
      r.set(-m, m)
    }
    v.u.uLevel.value = levelStep([r.x, r.y])
    v.u.uBandStep.value = style.bands ? bandStep(r.x, r.y, style.bands) : 0
    this.setShells(p, v, [r.x, r.y])
    v.depth = style.cutDepth ?? CUT_DEPTH
    const want = this.filmNow(p, v.u, v.mesh, style) ? 'sight' : v.u.uRegion.value < 0.5 ? volumeLookOf(style) : 'fog'
    if (want === 'slices') {
      const [a, b] = [v.u.uBoxMin.value, v.u.uBoxMax.value]
      if (placeSheets(v.u, crossOf(style.view, { xmin: a.x, xmax: b.x, ymin: a.y, ymax: b.y, zmin: a.z, zmax: b.z }))) (v.box.material as THREE.ShaderMaterial).uniformsNeedUpdate = true
    } else v.u.uPlanes.value = 0
    // 0 をはさむ F の値・被積分関数は、0 が白の正負の色（配色を選んでいれば、それ）
    if (want !== 'fog' && want !== 'sight' && !style.valueColors) v.u.uColormap.value = COLORMAP_INDEX[this.solidMap(style, r)]
    if (want === 'grains') this.showGrains(p, v, style)
    else if (v.grains) v.grains.visible = false
    v.box.visible = want !== 'grains' || !v.grains
    v.box.renderOrder = want === 'sight' ? -1 : 1
    this.placeSheetsOf(p, v)
    if (v.sheets && want === 'cut') v.box.visible = false
    // 断面の色が、手前の殻・霧と混ざりすぎないように
    if (v.sheets && (want === 'shells' || want === 'fog')) v.u.uOpacity.value *= 0.3
    const old = v.box.material as THREE.ShaderMaterial
    if (want === v.look && (want === 'cut' || want === 'slices')) {
      const clear = style.opacity < 1 || v.u.uEdge.value > 0.5
      if (old.transparent !== clear) {
        old.transparent = clear
        old.needsUpdate = true
      }
    }
    if (want === v.look) return
    v.look = want
    if (want === 'grains') return
    // 組み立てが済むまでは、前の見せ方のまま出しておく
    const next = new THREE.Mesh(v.box.geometry, this.lookMaterial(v.u, want, style.opacity))
    const swap = () => {
      if (p.kind !== 'surface' || p.volume !== v || v.look !== want || v.box.material === next.material) return next.material.dispose()
      ;(v.box.material as THREE.Material).dispose()
      v.box.material = next.material
      this.dirty = true
    }
    this.compileAsync(next).then(swap, swap)
  }

  private warm: THREE.Mesh | null = null
  /**
   * 透かしのシェーダーの組み立て（1〜2 秒）を、使いそうな行（隠れた座標のある行）が出た時に裏で済ませる。
   * 材質を持ち続ける間は、three.js が組み立てたものを使い回す
   */
  warmShells() {
    if (this.warm || this.flat) return
    const u = createVolumeUniforms(volumeTexture(new Float32Array(8), 2), false)
    this.warm = new THREE.Mesh(new THREE.BoxGeometry(), this.lookMaterial(u, 'shells', 1))
    void this.compileAsync(this.warm)
  }
  /** 行の id → 透かしの殻の値と、それを決めた色の範囲・段（同じ間は、足りている限り変えない） */
  private shellsOf = new Map<number, { key: string; levels: number[] }>()
  private setShells(p: PlotObject, v: { u: VolumeUniforms; mesh: NonNullable<MeshData['volume']>; shells?: number[] }, range: [number, number]) {
    const id = this.idOf(p)
    const key = `${range},${v.u.uBandStep.value}`
    const had = this.shellsOf.get(id)
    const levels = shellLevels(sortedValues(v.mesh), range, v.u.uLevel.value, v.u.uBandStep.value, had && (had.key === key || this.holdRange?.()) ? had.levels : undefined)
    // 図を作っている間は、まだ行の番号が無い（すぐ後の applyStyle でもう一度来る）
    if (id >= 0) this.shellsOf.set(id, { key, levels })
    v.shells = levels.slice(0, 16)
    const places = v.u.uBandStep.value > 0 ? null : shellPlaces(v.shells, range)
    const empty = emptyLevel(sortedValues(v.mesh), range)
    v.u.uEmpty.value.set(empty?.base ?? 0, empty?.tol ?? -1)
    v.u.uUneven.value = places ? 1 : 0
    if (places) v.u.uShellPlaces.value.set(places)
    v.u.uShells.value.set(levels.slice(0, 16))
    v.u.uShellCount.value = Math.min(16, levels.length)
  }

  private lookMaterial(u: VolumeUniforms, look: VolumeLook | 'sight', opacity: number) {
    if (look === 'sight') return filmMaterial(u)
    return look === 'cut' || look === 'slices' ? createSolidMaterial(u, opacity) : look === 'shells' ? createShellMaterial(u) : createVolumeMaterial(u)
  }

  /** 透かし・切り欠き・粒の色の対応表（配色を選んでいないとき） */
  private solidMap(style: PlotStyle, r: THREE.Vector2): ValueColormap {
    if (style.hidden?.mode === 'field') return (r.x < 0 && r.y > 0) || equationField(style) ? 'signed' : 'viridis'
    return style.hidden?.colormap ?? 'viridis'
  }

  private dropGrains(p: PlotObject, v: { grains: THREE.Mesh | null; grainStuff?: THREE.ShaderMaterial }) {
    v.grainStuff?.dispose()
    if (!v.grains || p.kind !== 'surface') return
    v.grains.geometry.dispose()
    ;(v.grains.material as THREE.Material).dispose()
    p.group.remove(v.grains)
    v.grains = null
  }

  /** 色の粒（初めて選んだときに、同じ格子の値から作る） */
  private showGrains(p: PlotObject, v: NonNullable<Extract<PlotObject, { kind: 'surface' }>['volume']>, style: PlotStyle) {
    if (p.kind !== 'surface') return
    if (!v.grains) {
      const [a, b] = [v.u.uBoxMin.value, v.u.uBoxMax.value]
      const g = pickGrains(v.mesh.values, v.mesh.n, a.toArray(), b.toArray(), undefined, v.mesh.unit)
      if (!g) return
      v.grains = grainMesh(g, v.u, style.opacity, v.grainStuff)
      v.grainStuff = undefined
      v.grains.userData.grains = g
      const eye = new THREE.Vector3()
      v.grains.onBeforeRender = (_r, _s, camera) => {
        if (v.u.uPlaced.value > 0.5) this.eyeInGrid(v.u, eye.setFromMatrixPosition(camera.matrixWorld), a, b, [v.grains])
      }
      p.group.add(v.grains)
    }
    v.grains.visible = true
  }

  // ---- 奥行きの読み方（sight.ts・sightLayer.ts） ----
  /** 奥行きをまとめる見せ方なら、その材質の値を今の設定にして true */
  private filmNow(p: PlotObject, u: VolumeUniforms, mesh: NonNullable<MeshData['volume']>, style: PlotStyle): boolean {
    const d = this.domain
    return !!d && filmStyle(u, mesh, style, new THREE.Vector3(d.xmin, d.ymin, d.zmin), new THREE.Vector3(d.xmax, d.ymax, d.zmax), this.sightMasks.get(this.idOf(p)) ?? null, this.holdRange?.() ?? false)
  }
  /** 行の id → 表示範囲の形の縁までの距離 */
  private sightMasks = new Map<number, Mask>()
  setSightMask(id: number, mask: Mask | null) {
    if (mask) this.sightMasks.set(id, mask)
    else if (!this.sightMasks.delete(id)) return
    const style = this.styles.get(id)
    if (style) this.setStyle(id, style)
  }
  /** 押した視線の途中の点を通る 3 枚の断面（行の id → 点） */
  private sheetsAt = new Map<number, [number, number, number]>()
  setSheets(id: number, at: [number, number, number] | null) {
    const had = this.sheetsAt.has(id)
    if (at) this.sheetsAt.set(id, at)
    else if (!this.sheetsAt.delete(id)) return
    const [p, style] = [this.plots.get(id), this.styles.get(id)]
    if (p?.kind !== 'surface' || !p.volume) return
    if (had === !!at) this.placeSheetsOf(p, p.volume)
    else if (style) this.setStyle(id, style)
    this.dirty = true
  }
  private placeSheetsOf(p: PlotObject, v: NonNullable<Extract<PlotObject, { kind: 'surface' }>['volume']>) {
    if (p.kind !== 'surface') return
    const at = v.u.uRegion.value < 0.5 && !v.mesh.place ? this.sheetsAt.get(this.idOf(p)) : undefined
    if (!at) return this.dropSheets(p, v)
    if (v.sheets && !sheetFits(v.sheets, v.u)) this.dropSheets(p, v)
    if (v.sheets) return moveSheets(v.sheets, at)
    v.sheets = sheetMesh(v.u, v.box, at)
    p.group.add(v.sheets)
  }
  private dropSheets(p: PlotObject, v: { sheets?: THREE.Mesh }) {
    if (!v.sheets || p.kind !== 'surface') return
    ;(v.sheets.material as THREE.Material).dispose()
    p.group.remove(v.sheets)
    v.sheets = undefined
  }
  /** 画面の点の視線が通る値の図と、視点・向き。id があればその行、無ければ（霧・奥行きをまとめた図や、殻・粒の間を押したとき）、箱を通る一番手前の図。値が複素数の図は除く */
  private sightAt(clientX: number, clientY: number, id?: number): { id: number; eye: [number, number, number]; dir: [number, number, number] } | null {
    if (this.flat) return null
    const { ray } = this.rayAt(clientX, clientY)
    let best: { id: number; t: number } | null = null
    for (const [k, p] of this.plots) {
      if (p.kind !== 'surface' || !p.volume || p.volume.mesh.place || p.volume.u.uComplex.value > 0.5 || !mainPlotVisible(p, this.styles.get(k)) || this.lifted(k)) continue
      if (id !== undefined && k !== id) continue
      const { u } = p.volume
      const at = ray.intersectBox(new THREE.Box3(u.uRayMin.value, u.uRayMax.value), new THREE.Vector3())
      const t = at ? at.distanceTo(ray.origin) : Infinity
      if (t < (best?.t ?? Infinity)) best = { id: k, t }
    }
    return best && { id: best.id, eye: ray.origin.toArray(), dir: ray.direction.toArray() }
  }
  /** 今の切り口で残した側（n·p + c ≥ 0）。切っていなければ null */
  keptHalf(): [number, number, number, number] | null {
    const c = this.cutPlane
    return c && [c.normal.x, c.normal.y, c.normal.z, c.constant]
  }

  /** 伝達関数の箱に、切り口の平面を渡す */
  private applyVolumeCut(p: PlotObject) {
    if (p.kind !== 'surface' || !p.volume) return
    const c = this.cutPlane
    const { u, mesh } = p.volume
    // 4 次元以上の見方では、格子の座標での平面に直す（視点の手前を通るときは、切り口が無くてもそこで切る）
    const near = !c && mesh.place && mesh.near ? this.behindEye(u, mesh.near) : null
    u.uCutOn.value = c || near ? 1 : 0
    if (c) u.uCut.value.set(c.normal.x, c.normal.y, c.normal.z, c.constant)
    if (c && mesh.place) u.uCut.value.applyMatrix4(u.uPlace.value.clone().transpose())
    if (near) u.uCut.value.fromArray(near)
  }
  /** 視点の手前の平面（4 個ずつ）のうち、箱の角が一番大きく越えるもの。どれも越えなければ null（切る平面は 1 つしか渡せない） */
  private behindEye(u: VolumeUniforms, near: readonly number[]): readonly number[] | null {
    const [lo, hi] = [u.uRayMin.value.toArray(), u.uRayMax.value.toArray()]
    let worst = 0
    let out: readonly number[] | null = null
    for (let i = 0; i + 3 < near.length; i += 4) {
      const p = near.slice(i, i + 4)
      const low = p[3] + [0, 1, 2].reduce((s, k) => s + Math.min(p[k] * lo[k], p[k] * hi[k]), 0)
      if (low < worst) {
        worst = low
        out = p
      }
    }
    return out
  }

  /** 描画物の式の番号 */
  private idOf(p: PlotObject): number {
    for (const [id, q] of this.plots) if (q === p) return id
    return -1
  }

  /** 面の式の境目の線（2D 表示の不等式の領域）を作り直す。`<`・`>` の分は点線 */
  private setOutlines(p: PlotObject, mesh: MeshData) {
    if (p.kind !== 'surface') return
    for (const l of p.outlines) {
      l.geometry.dispose()
      // 材質は次に描いた後で捨てる（retired）。すぐ捨てると、同じシェーダーを使う材質が 1 つも無くなって three.js がプログラムを消し、
      // 新しい線の材質の最初のコマで組み立て直す（▶ で曲面を作り直すたびに LineMaterial を 2 つ。4 秒で 225 回）
      this.retired.push(l.material as THREE.Material)
      p.group.remove(l)
    }
    p.outlines = []
    this.setOutside(p, mesh)
    if (p.kind === 'surface') p.setComponents = !!mesh.setComponents && mesh.raster !== undefined
    const d = this.domain
    // 点線の長さは表示範囲の大きさに合わせる（LineMaterial の点線は空間の長さで決まる）
    const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin) : 20
    for (const [pts, dashed] of [
      [mesh.outline, false],
      [mesh.outlineDashed, true],
    ] as const) {
      if (!pts || pts.length === 0) continue
      const mat = lineMaterial({
        // 内部・境界・外部の塗り分け（PT0）では、境界の線を 1.5 倍の太さにする
        linewidth: mesh.vectorArrows ? 1.75 : mesh.setPaint ? 2.5 * SET_PAINT_WIDTH : 2.5,
        clippingPlanes: this.clipPlanes,
        dashed,
        dashSize: span * 0.02,
        gapSize: span * 0.012,
      })
      if (dashed && !this.flat) {
        // The exact excluded line can sit just below the tessellated surface.
        mat.uniforms.uDashDepthBias = { value: this.sceneSize() * 2e-4 }
        mat.vertexShader = 'uniform float uDashDepthBias;\n' + mat.vertexShader.replace('gl_Position = clip;', `
          gl_Position = clip;
          vec2 biased = clip.zw + projectionMatrix[2].zw * uDashDepthBias;
          if (biased.y > 0.0) gl_Position.z = biased.x * clip.w / biased.y;
        `)
      }
      mat.resolution.set(this.viewW, this.viewH)
      const line = new LineSegments2(this.curveGeometry(pts), mat)
      line.frustumCulled = false // 表示範囲の中の線（視錐台の判定のための外接球を求めない）
      if (dashed) line.computeLineDistances()
      line.userData.dashed = dashed
      // GPU の画素ごとの描き方が同じ線を引くか（文書 11 の BD2: 実線を引く不等式のビットがあるときだけ。無ければメッシュの線を残す）
      line.userData.gpuDrawn = !dashed && (mesh.gpu2d?.lines ?? 0) !== 0
      line.userData.vectorShaft = mesh.vectorArrows === true
      // ベクトル場の流線: 点ごとの大きさで色を付ける（色は setStyle で塗る）
      const vr = mesh.valueRange
      const v = mesh.outlineValues
      // （colorCurve は、曲線の頂点の値と同じく、点ごとに 3 つの並びの 1 つ目を読む）
      let vals: Float32Array | null = null
      if (!dashed && vr && v && v.length * 3 === pts.length) {
        vals = new Float32Array(pts.length)
        for (let i = 0; i < v.length; i++) vals[3 * i] = v[i]
      }
      line.userData.values = vals ? { pts, v: vals, range: vr } : null
      line.raycast = () => {} // 視点の操作の「カーソルの下の図形」には使わない
      p.outlines.push(line)
      p.group.add(line)
    }
  }

  /**
   * 内部・境界・外部の塗り分け（文書 11 の PT0・D11）の外部: 計算エンジンが作った領域の外の三角形を、灰色の薄い塗りにする。
   * 画素ごとの描き方（GPU）のときは、材質の uOutside で塗るので隠す（styleGpu2d）
   */
  private setOutside(p: PlotObject, mesh: MeshData) {
    if (p.kind !== 'surface') return
    if (p.outside) {
      p.outside.geometry.dispose()
      this.retired.push(p.outside.material as THREE.Material) // 次に描いた後で捨てる（setOutlines と同じ）
      p.group.remove(p.outside)
      p.outside = null
    }
    p.setPaint = mesh.setPaint === true
    const tris = mesh.setOutside
    if (!p.setPaint || !tris || tris.length < 9) return
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(tris, 3))
    const mat = new THREE.MeshBasicMaterial({
      color: SET_OUTSIDE_COLOR.clone(),
      transparent: true,
      opacity: SET_OUTSIDE_ALPHA,
      depthWrite: false,
      side: THREE.DoubleSide,
      clippingPlanes: this.clipPlanes,
    })
    const m = new THREE.Mesh(geo, mat)
    m.frustumCulled = false
    m.raycast = () => {} // カーソルの下の図形には使わない（外部は式の図形ではない）
    m.renderOrder = -1 // 式の塗り・線より先（重ならないが、線を上に）
    m.userData.setOutside = true
    p.outside = m
    p.group.add(m)
  }

  /** 曲線の形。点の列を、隣り合う2点ずつの線分にする（NaN の所は線を切る） */
  private curveGeometry(pts: Float32Array): LineSegmentsGeometry {
    // 線分の数を先に数えて、配列を1回で確保する（毎フレーム作り直すときに軽いように）
    const ok = (k: number) => Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2])
    let n = 0
    for (let k = 0; k + 5 < pts.length; k += 3) if (ok(k) && ok(k + 3)) n++
    const seg = new Float32Array(n * 6)
    let o = 0
    for (let k = 0; k + 5 < pts.length; k += 3) {
      if (ok(k) && ok(k + 3)) {
        seg.set(pts.subarray(k, k + 6), o)
        o += 6
      }
    }
    const geo = new LineSegmentsGeometry()
    if (n > 0) geo.setPositions(seg)
    return geo
  }

  /**
   * 点（曲線の中で、1 点に縮んだ所）を、小さな球として置く。球の半径は表示範囲のいちばん長い辺の 0.8%（× 線の太さの倍率）。
   * 表示範囲・太さが変わったら [`placeDots`] で置き直す
   */
  private makeDots(pts: Float32Array, mat: () => THREE.MeshStandardMaterial, scale = 1, color?: THREE.ColorRepresentation): Dots {
    return this.makeDotsAt(dotPositions(pts), mat, scale, color)
  }

  /**
   * 点の位置の並び（[x, y, z] × n）から点の印を作る。2D は平らな円（直径 8 px × 線の太さの倍率。点が 1,000 個以上なら 3.5 px × 倍率。
   * 拡大しても変えない。文書 15 の PI1）、3D は mat の材質の球。color は 2D の円の色（3D は mat の色）
   */
  private makeDotsAt(pos: number[], mat: () => THREE.MeshStandardMaterial, scale = 1, color: THREE.ColorRepresentation = '#2b6cb0'): Dots {
    if (this.flat) {
      const c = new THREE.Color(color).getHex()
      const px = pointDotPx(pos.length / 3, scale)
      const dots = makeFlatDots(
        Array.from({ length: pos.length / 3 }, (_, i) => ({ p: [pos[3 * i], pos[3 * i + 1], pos[3 * i + 2]] as [number, number, number], px, filled: true, color: c, ring: c })),
        this.theme.background,
      )
      dots.material.clippingPlanes = this.clipPlanes
      dots.userData.pos = pos
      dots.userData.scale = scale
      dots.userData.color = c
      return dots
    }
    const count = pos.length / 3
    const dots = new THREE.InstancedMesh(count >= 1000 ? denseDotSphere() : dotSphere(), mat(), count)
    dots.frustumCulled = false
    dots.raycast = () => {} // 視点の操作の「カーソルの下の図形」には使わない
    dots.userData.pos = pos
    dots.userData.scale = scale
    this.placeDots(dots)
    // 視点が動いたら、画面の上の大きさの上限に合わせて置き直す（点が少ないときだけ。多い点の集まりは空間の大きさのまま）
    // 点の無い曲線（分野ごとの見方の絵だけの行も）には要らない: 置き直すと描き直しを頼むので、止まっていても毎コマ描き続けることがある
    if (count > 0 && count <= 4096) {
      dots.onBeforeRender = (_r, _s, camera) => {
        const c = camera as THREE.PerspectiveCamera
        // 基準点（文書 3 の K0）が付いた・変わったときも置き直す（曲線に付ける前に作った点は、付けた後で基準点が分かる）
        const o = (dots.userData.origin ?? dots.parent?.userData.origin) as Origin | undefined
        const key = `${c.fov},${this.viewH}${o ? `,${o[0]},${o[1]},${o[2]}` : ''}`
        // 視点の位置は丸めの大きさでは比べない（回転の操作の部品が毎コマ計算し直し、終わりの桁だけが揺れるので、止まっていても描き直し続けた）
        const at = dots.userData.camAt as THREE.Vector3 | undefined
        if (dots.userData.camKey !== key || !at || at.distanceTo(c.position) > 1e-7 * c.position.length()) {
          dots.userData.camKey = key
          dots.userData.camAt = c.position.clone()
          this.placeDots(dots)
        }
      }
      dots.userData.fits = true
    }
    return dots
  }

  /** 点の印の色を変える（2D の円は中と縁、3D の球は材質） */
  private colorDots(dots: Dots, c: THREE.Color) {
    dots.userData.dotColors = undefined
    if (dots instanceof THREE.InstancedMesh) {
      dots.material.color.copy(c)
      // 点ごとの色（IFS の配色。F8）をやめる
      if (dots.instanceColor) {
        dots.instanceColor = null
        dots.material.needsUpdate = true
      }
    } else {
      dots.userData.color = c.getHex()
      setAllDotColors(dots, c)
    }
    this.dirty = true
  }

  /**
   * IFS の点を配色で塗る（文書 3 の F8。⚙ の「点を配色で塗る」）。塗ったら true。
   * 点の数が色の位置の数と違う（点を間引いた・別の形）なら塗らない（式の色 1 色）
   */
  private colorIfsDots(line: LineSegments2, dots: Dots, style: PlotStyle | undefined): boolean {
    const shade = line.userData.ifsShade as Float32Array | null | undefined
    const n = dots instanceof THREE.InstancedMesh ? dots.count : (dots.userData.pos as number[]).length / 3
    if (!shade || style?.fractal?.ifsPaint !== true || shade.length !== n) return false
    this.applyDotColors(dots, pointColors(shade, style.fractal))
    return true
  }

  /** 点の印を 1 つずつの色にする（sRGB の 0〜1 を 3 つずつ。2D の円は中と縁、3D の球は点ごとの色 × 白の材質） */
  private applyDotColors(dots: Dots, cols: Float32Array) {
    dots.userData.dotColors = cols
    if (dots instanceof THREE.InstancedMesh) {
      dots.material.color.set(0xffffff)
      const had = dots.instanceColor !== null
      const c = new THREE.Color()
      for (let i = 0; i < dots.count; i++) dots.setColorAt(i, c.setRGB(cols[3 * i], cols[3 * i + 1], cols[3 * i + 2], THREE.SRGBColorSpace))
      if (dots.instanceColor) dots.instanceColor.needsUpdate = true
      if (!had) dots.material.needsUpdate = true
    } else {
      for (const name of ['aColor', 'aRing']) {
        const a = dots.geometry.getAttribute(name) as THREE.BufferAttribute
        ;(a.array as Float32Array).set(cols.subarray(0, a.count * 3))
        a.needsUpdate = true
      }
    }
    this.dirty = true
  }

  /** 点の印を捨てる（3D の球の形は共有なので捨てない）。retired に渡すと、材質は次に描いた後で捨てる */
  private disposeDots(dots: Dots, retired?: THREE.Material[]) {
    if (dots instanceof THREE.InstancedMesh) dots.dispose()
    else dots.geometry.dispose()
    if (retired) retired.push(dots.material)
    else dots.material.dispose()
  }

  /** 点の印を、今の 2D・3D に合う種類で作り直す（2D・3D を切り替えたとき。位置・太さの倍率・色はそのまま） */
  private remakeDots(old: Dots, mat: () => THREE.MeshStandardMaterial): Dots {
    const color = old instanceof THREE.InstancedMesh ? old.material.color.clone() : new THREE.Color(old.userData.color as number)
    const dots = this.makeDotsAt(old.userData.pos as number[], () => {
      const m = mat()
      m.color.copy(color)
      return m
    }, old.userData.scale as number, color)
    const parent = old.parent
    if (parent) {
      parent.remove(old)
      parent.add(dots)
    }
    dots.visible = old.visible
    // 点ごとの色（IFS の配色。F8）も引き継ぐ
    const dotColors = old.userData.dotColors as Float32Array | undefined
    if (dotColors) this.applyDotColors(dots, dotColors)
    // 基準点からの差で持つ点（文書 3 の K0）は、同じ所に置く
    if (old.userData.origin) {
      dots.position.copy(old.position)
      dots.userData.origin = old.userData.origin
    }
    this.disposeDots(old)
    return dots
  }

  /** 点の印の位置と大きさを、今の表示範囲と太さに合わせる（2D の円は直径 8 px × 太さの倍率だけ。位置は空間の座標のまま） */
  private placeDots(dots: Dots) {
    if (!(dots instanceof THREE.InstancedMesh)) {
      setAllDotSizes(dots, pointDotPx((dots.userData.pos as number[]).length / 3, dots.userData.scale as number))
      this.dirty = true
      return
    }
    const d = this.domain
    const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin, this.flat ? 0 : d.zmax - d.zmin) : 10
    const r = span * (dots.count >= 1000 ? 0.0025 : 0.006) * dots.userData.scale
    const pos = dots.userData.pos as number[]
    const m = new THREE.Matrix4()
    // 空間の大きさ（表示範囲の 0.6 %）のまま描くが、画面の上で半径 4 画素（太さの倍率をかける）を超えないようにする。
    // 拡大して近づくと、点が画面を覆うほど大きな球になっていた（線積分の「今の点」）
    const cam = this.camera
    const perPixel = (2 * Math.tan(THREE.MathUtils.degToRad(cam.fov) / 2)) / Math.max(1, this.viewH)
    const cap = 4 * dots.userData.scale * perPixel
    // 点の位置は、点の物（か親の曲線）の基準点からの差（文書 3 の K0）。カメラも同じ差にする
    const o = (dots.userData.origin ?? dots.parent?.userData.origin) as Origin | undefined
    const eye = o ? cam.position.clone().sub(new THREE.Vector3(o[0], o[1], o[2])) : cam.position
    for (let i = 0; i < dots.count; i++) {
      const x = pos[3 * i], y = pos[3 * i + 1], z = pos[3 * i + 2]
      const dist = Math.hypot(x - eye.x, y - eye.y, z - eye.z)
      const ri = Math.min(r, cap * dist)
      m.makeScale(ri, ri, ri).setPosition(x, y, z)
      dots.setMatrixAt(i, m)
    }
    dots.instanceMatrix.needsUpdate = true
    this.dirty = true
  }

  private setCurve(id: number, pts: Float32Array) {
    const mat = lineMaterial({ linewidth: 3, clippingPlanes: this.clipPlanes })
    mat.resolution.set(this.viewW, this.viewH)
    const line = new LineSegments2(this.curveGeometry(pts), mat)
    line.frustumCulled = false // 表示範囲の中の線（視錐台の判定のための外接球を求めない）
    // 点は、3D では光の当たった小さな球として空間に置く（画面に貼った円ではなく、遠近で大きさが変わり、面の陰に隠れる）。
    // 2D では画面の上の大きさが一定の平らな円（文書 15 の PI1）
    const dots = this.makeDots(pts, this.dotMaterial)
    line.add(dots)
    this.plots.set(id, { kind: 'curve', line, dots })
    this.root.add(line)
  }

  /**
   * 曲線の値の色付け（表示していない座標の値。等値面を何枚も重ねた曲線）。点ごとの値と範囲を覚えておき、色は [`colorCurve`] で塗る。
   * 値が無ければ、式の色 1 色
   */
  private setCurveValues(line: LineSegments2, mesh: MeshData) {
    // IFS の点ごとの色の位置（文書 3 の F8。⚙ の「点を配色で塗る」で使う）
    line.userData.ifsShade = mesh.ifsShade ?? null
    const vr = mesh.valueRange
    // 0 を中心にした値（積分の図: 曲線の上の被積分関数の値）は、発散型の色の対応表（青 − 〜 白 0 〜 赤 +）で塗る
    line.userData.values =
      vr && mesh.complexValues.length === mesh.positions.length
        ? { pts: mesh.positions, v: mesh.complexValues, range: vr, logRange: logRange(vr, mesh.complexValues), diverging: mesh.diverging === true }
        : null
  }

  /** 値で色を付ける曲線なら、線分の両端の色を塗る（色の対応表・式の色が変わったときも塗り直す） */
  private colorCurve(line: LineSegments2, style: PlotStyle, which: keyof typeof COLORMAP_INDEX = style.hidden?.colormap ?? 'viridis'): boolean {
    const d = line.userData.values as { pts: Float32Array; v: Float32Array; range: [number, number]; logRange?: [number, number]; diverging?: boolean } | null
    const m = line.material as LineMaterial
    if (!d) {
      // 値の色を外した: シェーダーを作り直さないと、無くなった色の属性を読んで黒くなる
      if (m.vertexColors) {
        m.vertexColors = false
        m.needsUpdate = true
      }
      return false
    }
    if (d.diverging) which = style.valueColor ? 'signed' : 'diverge'
    const log = style.hidden?.log === true && d.logRange !== undefined && !d.diverging
    const range = log ? d.logRange! : d.range
    // 色の段（IV2）: シェーダーの gBand と同じく、対応表に入れる前の値を段の真ん中の値にする（対数の目盛りでは t を N 等分）。
    // 頂点の間は色が補間されるので、境は線分 1 本ぶんぼやける（節が細かいので許す）
    const bands = style.bands ?? 0
    const step = bands > 0 && !log ? bandStep(range[0], range[1], bands) : 0
    const colorT = (x: number) => (bands > 0 && log ? bandT(Math.min(1 - 1e-9, Math.max(0, valueT(x, range, log))), bands) : valueT(bandValue(x, step), range, log))
    const { pts, v } = d
    const ok = (k: number) => Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2])
    const base = new THREE.Color(style.color)
    const tmp = new THREE.Color()
    const cols: number[] = []
    // curveGeometry と同じ順に、点 k と k + 1 を結ぶ線分ごとに両端の色を並べる
    for (let k = 0; k + 5 < pts.length; k += 3) {
      if (!(ok(k) && ok(k + 3))) continue
      for (const q of [k, k + 3]) {
        colormapColor(colorT(v[q]), which, base, tmp)
        cols.push(tmp.r, tmp.g, tmp.b)
      }
    }
    ;(line.geometry as LineSegmentsGeometry).setColors(cols)
    m.vertexColors = true
    m.needsUpdate = true
    return true
  }

  /** 式ごとの最後の見た目（後から作ったふたにも同じ色を付けるため） */
  private styles = new Map<number, PlotStyle>()
  private limitSources = new Map<number, {
    line: LineSegments2
    dots: Dots
  }>()

  /** 点の球の材質（曲線・添えの点） */
  private dotMaterial = () => new THREE.MeshStandardMaterial({ roughness: 0.35, metalness: 0.05, clippingPlanes: this.clipPlanes })
  /** 極限の近づく道の点の球の材質（文字の色） */
  private limitDotMaterial = () => new THREE.MeshStandardMaterial({ color: this.theme.text, roughness: 0.35, clippingPlanes: this.clipPlanes })

  private setLimitSource(id: number, positions?: Float32Array) {
    const old = this.limitSources.get(id)
    if (old) {
      this.root.remove(old.line)
      old.line.geometry.dispose()
      old.line.material.dispose()
      this.disposeDots(old.dots)
      this.limitSources.delete(id)
    }
    if (!positions?.length) return
    const d = this.domain
    const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin) : 20
    const mat = lineMaterial({
      color: this.theme.text, linewidth: 2, dashed: true, dashSize: span * 0.011, gapSize: span * 0.008,
      clippingPlanes: this.clipPlanes, transparent: true, depthWrite: false,
      polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1,
    })
    mat.resolution.set(this.viewW, this.viewH)
    const line = new LineSegments2(this.curveGeometry(positions), mat)
    if (line.geometry.getAttribute('instanceStart')) line.computeLineDistances()
    else line.geometry.instanceCount = 0
    line.frustumCulled = false
    line.raycast = () => {}
    line.renderOrder = 5
    const dots = this.makeDots(positions, this.limitDotMaterial, 1, this.theme.text)
    line.add(dots)
    this.atOrigin(id, line)
    this.limitSources.set(id, { line, dots })
    this.root.add(line)
  }

  /** 穴と定義値の丸印（式ごと）。曲線を GPU で描くときも見えるよう、図形とは別に置く */
  private holeMarks = new Map<number, THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>>()
  /** 添えの線・点（[`MeshData.extra`]。線と、長さの無い所の球）。GPU で描く式でも隠さない */
  private extras = new Map<number, { line: LineSegments2; dots: Dots }>()

  /** 添えの線・点を作り直す（無ければ消す） */
  private setExtras(id: number, pts?: Float32Array, light = false, ink = false) {
    const old = this.extras.get(id)
    if (old) {
      this.root.remove(old.line)
      old.line.geometry.dispose()
      ;(old.line.material as THREE.Material).dispose()
      this.disposeDots(old.dots)
      this.extras.delete(id)
    }
    if (!pts || pts.length === 0) return
    const mat = lineMaterial({ linewidth: 3, clippingPlanes: this.clipPlanes })
    mat.resolution.set(this.viewW, this.viewH)
    const line = new LineSegments2(this.curveGeometry(pts), mat)
    line.frustumCulled = false
    line.raycast = () => {}
    line.userData.light = light
    line.userData.ink = ink
    const dots = this.makeDots(pts, this.dotMaterial)
    line.add(dots)
    this.atOrigin(id, line)
    this.extras.set(id, { line, dots })
    this.root.add(line)
    this.dirty = true
  }

  /** 逆関数の枝（文書 13 の MP1）の線: 明暗（式の色・暗い色）× 実線・破線の 4 本まで。式の線の上に重ねる */
  private branchLayers = new Map<number, LineSegments2[]>()

  /** 逆関数の枝の線を作り直す（無ければ消す）。`parts` は線ごとに [最初の点, 点の数, 明暗, 破線か]（[`MeshData.branchParts`]） */
  private setBranches(id: number, pts?: Float32Array, parts?: number[]) {
    for (const l of this.branchLayers.get(id) ?? []) {
      this.root.remove(l)
      l.geometry.dispose()
      ;(l.material as THREE.Material).dispose()
    }
    this.branchLayers.delete(id)
    if (!pts || !parts || parts.length < 4) return
    // 点線の長さは表示範囲の大きさに合わせる（境目の線の点線と同じ）。2D は画面に合わせて計算した範囲（拡大しても点線の目が見えるように。
    // 入れ子の … の周期の枝（文書 19 の EL4）は 0 < x < 0.066 なので、拡大して見る）
    const d = this.planeRect()
    const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin) : 20
    const lines: LineSegments2[] = []
    for (const shade of [0, 1]) {
      for (const dashed of [false, true]) {
        const chunk: number[] = []
        for (let k = 0; k + 3 < parts.length; k += 4) {
          if (parts[k + 2] !== shade || (parts[k + 3] === 1) !== dashed) continue
          if (chunk.length > 0) chunk.push(NaN, NaN, NaN)
          for (let i = 3 * parts[k]; i < 3 * (parts[k] + parts[k + 1]); i++) chunk.push(pts[i])
        }
        if (chunk.length === 0) continue
        const mat = lineMaterial({ linewidth: 3, clippingPlanes: this.clipPlanes, dashed, dashSize: span * 0.02, gapSize: span * 0.012 })
        mat.resolution.set(this.viewW, this.viewH)
        const line = new LineSegments2(this.curveGeometry(new Float32Array(chunk)), mat)
        if (dashed && line.geometry.getAttribute('instanceStart')) line.computeLineDistances()
        line.frustumCulled = false
        line.raycast = () => {}
        line.userData.shade = shade
        // 式の線（メッシュ）と GPU の画素ごとの平面（renderOrder 2）より後に描いて、上に重ねる
        line.renderOrder = 3
        this.atOrigin(id, line)
        this.root.add(line)
        lines.push(line)
      }
    }
    this.branchLayers.set(id, lines)
    this.dirty = true
  }

  // ---- 軌跡の行（文書 6 の L2）: 今の点・作図の点と線・スライダーの残像 ----

  /** 軌跡の行の今の点（式の色の大きい点）・作図の点（灰色の点）と線分（細い灰色の線） */
  private locusMarks = new Map<number, { now?: Dots; named?: Dots; lines?: LineSegments2; excluded?: LineSegments2 }>()
  /** 軌跡の行の、スライダーを動かしたときの今の点の残像（[`recordParamTrail`]） */
  private paramTrails = new Map<number, { data: ParamTrail; group: THREE.Group }>()
  /** 軌跡の行の今の点 [x, y, z, 媒介変数の値]（最後に届いた結果） */
  private locusNow = new Map<number, number[]>()

  /** 軌跡の今の点・作図の点と線を作り直す（無ければ消す） */
  private setLocus(id: number, locus?: LocusData, style?: PlotStyle) {
    const old = this.locusMarks.get(id)
    if (old) {
      // 材質は次に描いた後で捨てる（retired。▶ で結果が届くたびにシェーダーを組み立て直さないように）
      for (const d of [old.now, old.named]) {
        if (!d) continue
        this.marks.remove(d)
        this.disposeDots(d, this.retired)
      }
      for (const l of [old.lines, old.excluded]) {
        if (!l) continue
        this.marks.remove(l)
        l.geometry.dispose()
        this.retired.push(l.material as THREE.Material)
      }
      this.locusMarks.delete(id)
      this.dirty = true
    }
    // 今の値では点が無い（円と直線が離れた）ときは、NaN の点を作らない
    if (locus?.now && !Array.from(locus.now).every(Number.isFinite)) locus = { ...locus, now: undefined }
    if (locus?.now) this.locusNow.set(id, locus.now)
    else this.locusNow.delete(id)
    if (!locus) return
    const marks: { now?: Dots; named?: Dots; lines?: LineSegments2; excluded?: LineSegments2 } = {}
    const color = style?.color ?? '#2b6cb0'
    if (locus.now) {
      // 今の点は元の座標（f64）。表示範囲の基準点からの差で持つ（文書 3 の K0。ふつうは 0）
      const a = this.viewAnchor()
      marks.now = this.makeDotsAt([locus.now[0] - a[0], locus.now[1] - a[1], locus.now[2] - a[2]], () => {
        const m = this.dotMaterial()
        m.color.set(color)
        return m
      }, 1.7, color)
      marks.now.renderOrder = 2
      if (!isZeroOrigin(a)) {
        marks.now.position.set(a[0], a[1], a[2])
        marks.now.userData.origin = a
      }
      this.marks.add(marks.now)
    }
    if (locus.named.length > 0) {
      marks.named = this.makeDotsAt(Array.from(locus.named), () => {
        const m = this.dotMaterial()
        m.color.set(LOCUS_GRAY)
        return m
      }, 1.1, LOCUS_GRAY)
      this.atOrigin(id, marks.named)
      this.marks.add(marks.named)
    }
    if (locus.construction.length > 0) {
      const mat = lineMaterial({ linewidth: 1.5, color: LOCUS_GRAY, clippingPlanes: this.clipPlanes })
      mat.resolution.set(this.viewW, this.viewH)
      const geo = new LineSegmentsGeometry()
      geo.setPositions(locus.construction)
      marks.lines = new LineSegments2(geo, mat)
      marks.lines.frustumCulled = false
      marks.lines.raycast = () => {}
      this.atOrigin(id, marks.lines)
      this.marks.add(marks.lines)
    }
    if (locus.excluded && locus.excluded.length > 0) {
      // 除く所の部分（文書 6 の L5）: 式の色の点線。点線の長さは表示範囲の大きさに合わせる（setOutlines と同じ）
      const d = this.domain
      const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin) : 20
      const mat = lineMaterial({ linewidth: 2.5, color, dashed: true, dashSize: span * 0.02, gapSize: span * 0.012, clippingPlanes: this.clipPlanes })
      mat.resolution.set(this.viewW, this.viewH)
      marks.excluded = new LineSegments2(this.curveGeometry(locus.excluded), mat)
      if (marks.excluded.geometry.getAttribute('instanceStart')) marks.excluded.computeLineDistances()
      else marks.excluded.geometry.instanceCount = 0
      marks.excluded.frustumCulled = false
      marks.excluded.raycast = () => {}
      this.atOrigin(id, marks.excluded)
      this.marks.add(marks.excluded)
    }
    this.locusMarks.set(id, marks)
    if (style) this.styleLocus(id, style)
    this.dirty = true
  }

  /** 軌跡の今の点の色・見せるか（式を隠せば全部、作図の線を消せば作図の点と線を隠す） */
  private styleLocus(id: number, style: PlotStyle) {
    const m = this.locusMarks.get(id)
    const visible = style.visible !== false
    if (m) {
      if (m.now) {
        m.now.visible = visible
        this.colorDots(m.now, new THREE.Color(style.color))
      }
      const construction = visible && style.locusConstruction !== false
      if (m.named) m.named.visible = construction
      if (m.lines) m.lines.visible = construction
      if (m.excluded) {
        m.excluded.visible = visible
        ;(m.excluded.material as LineMaterial).color.set(style.color)
      }
    }
    const trail = this.paramTrails.get(id)
    if (trail) {
      trail.group.visible = visible
      for (const o of trail.group.children) ((o as THREE.Points).material as THREE.PointsMaterial).color.set(style.color)
    }
    this.dirty = true
  }

  /**
   * 軌跡の今の点を残像に足す（スライダーの値が変わった描き直しが届いたとき）。key は表示中の座標を変える設定（回転・表示する軸）で、
   * 変わったら初めから。今の点が無い・媒介変数の値が前と同じなら足さない。足したら true
   */
  recordParamTrail(id: number, key: string): boolean {
    const plot = this.plots.get(id)
    const style = this.styles.get(id)
    const now = this.locusNow.get(id)
    if (!plot || !style || !now) return false
    const old = this.paramTrails.get(id)
    const { trail, added } = addTrailPoint(old?.data, now, key)
    if (!added) return false
    let group = old?.group
    if (!group) {
      group = new THREE.Group()
      this.marks.add(group)
    }
    for (const o of [...group.children]) {
      group.remove(o)
      const p = o as THREE.Points
      p.geometry.dispose()
      // 材質は次に描いた後で捨てる（retired。シェーダーを組み立て直さないように）
      this.retired.push(p.material as THREE.Material)
    }
    for (const band of trailBands(trail)) {
      const geo = new THREE.BufferGeometry()
      geo.setAttribute('position', new THREE.BufferAttribute(band.positions, 3))
      const mat = new THREE.PointsMaterial({ color: style.color, size: 5, sizeAttenuation: false, transparent: true, opacity: band.opacity, depthWrite: false, clippingPlanes: this.clipPlanes })
      const points = new THREE.Points(geo, mat)
      points.frustumCulled = false
      points.raycast = () => {}
      group.add(points)
    }
    group.visible = style.visible !== false
    this.paramTrails.set(id, { data: trail, group })
    this.dirty = true
    return true
  }

  /** 残像の点の数（画面で確かめる用） */
  paramTrailCount(id: number): number {
    return this.paramTrails.get(id)?.data.values.length ?? 0
  }

  clearParamTrail(id: number) {
    const t = this.paramTrails.get(id)
    if (!t) return
    this.marks.remove(t.group)
    for (const o of t.group.children) {
      const p = o as THREE.Points
      p.geometry.dispose()
      ;(p.material as THREE.Material).dispose()
    }
    this.paramTrails.delete(id)
    this.dirty = true
  }

  clearParamTrails() {
    for (const id of [...this.paramTrails.keys()]) this.clearParamTrail(id)
  }

  // ---- 複素積分の図（文書 6 の Z4）: 経路・向きの矢じり・特異点の印と留数・途中までの値の点と軌跡 ----

  /** 複素積分の図の印（積分の図の行ごと）。文字は画面の上の札（HTML）で、点に付いていく（placePickLabel） */
  private contours = new Map<number, { objs: (LineSegments2 | Dots)[]; labels: { el: HTMLDivElement; at: THREE.Vector3 }[] }>()

  /**
   * 複素積分の図を作り直す（無ければ消す）。経路・矢じり・今の経路の点は元の式の色、途中までの値の軌跡と点は紫、特異点の × は文字の色、
   * どの線・点にも背景の色の縁を付けて、下敷きの色から浮かせる。経路は、もう通った所を太く濃く、これから通る所を細く薄く、
   * 着く先 2πiΣRes は灰色の点。2D の座標面の上（root）に置き、図の行の下敷きより手前に描く
   */
  setContour(id: number, d: ContourDrawing | undefined, color: string) {
    const old = this.contours.get(id)
    // 文字の欄は、同じ文が残るなら使い回す（▶ で進み具合を動かすと毎コマ作り直すので、新しい欄が置く前の左上に 1 コマ出て
    // 「Res = …」が点滅していた。スライダーでは描画の前に置かれるので出なかった。2026-12-10）
    const reuse = new Map<string, HTMLDivElement[]>()
    if (old) {
      for (const o of old.objs) {
        this.root.remove(o)
        if (o instanceof LineSegments2) {
          o.geometry.dispose()
          // 材質は次に描いた後で捨てる（▶ で描き直すたびにシェーダーを組み立て直さないように）
          this.retired.push(o.material as THREE.Material)
        } else this.disposeDots(o, this.retired)
      }
      for (const l of old.labels) {
        const list = reuse.get(l.el.textContent ?? '') ?? []
        list.push(l.el)
        reuse.set(l.el.textContent ?? '', list)
      }
      this.contours.delete(id)
      this.dirty = true
    }
    const dropRest = () => {
      for (const list of reuse.values()) for (const el of list) el.remove()
    }
    if (!d) {
      dropRest()
      return
    }
    const objs: (LineSegments2 | Dots)[] = []
    const edge = this.theme.background
    const line = (pts: number[], c: THREE.ColorRepresentation, width: number, opacity = 1) => {
      if (pts.length < 6) return
      const mat = lineMaterial({ linewidth: width, color: c, opacity, clippingPlanes: this.clipPlanes, depthTest: false, transparent: true })
      mat.resolution.set(this.viewW, this.viewH)
      const l = new LineSegments2(this.curveGeometry(new Float32Array(pts)), mat)
      l.frustumCulled = false
      l.raycast = () => {}
      l.renderOrder = 6 + objs.length * 0.01
      objs.push(l)
    }
    const edged = (p: number[], c: THREE.ColorRepresentation, scale: number) => {
      dot(p, edge, scale * 1.4)
      dot(p, c, scale)
    }
    const dot = (p: number[], c: THREE.ColorRepresentation, scale: number) => {
      const m = this.makeDotsAt(p, () => {
        const mm = this.dotMaterial()
        mm.color.set(c)
        return mm
      }, scale, c)
      m.renderOrder = 7 + objs.length * 0.01
      objs.push(m)
    }
    // 縁を全部先に置く（あとの線の縁が、先の線を切らないように）
    line(d.trail, edge, 6, 0.85)
    line(d.path, edge, 9, 0.9)
    line(d.arrows, edge, 9, 0.9)
    line(d.marks, edge, 6, 0.9)
    line(d.path, color, 3, 0.55)
    line(d.done, color, 5)
    line(d.arrows, color, 4.5)
    line(d.marks, this.theme.text, 2.5)
    line(d.trail, CONTOUR_VALUE, 3)
    if (d.target) edged(d.target, CONTOUR_TARGET, 1.3)
    if (d.now) edged(d.now, color, 1.8)
    if (d.value) edged(d.value, CONTOUR_VALUE, 1.6)
    for (const o of objs) this.root.add(o)
    const labels = d.labels.map((l) => {
      const at = new THREE.Vector3(l.at[0], l.at[1], l.at[2])
      const kept = reuse.get(l.text)?.shift()
      if (kept) return { el: kept, at }
      const el = this.makeLabel(true)
      el.className = 'contour-label'
      Object.assign(el.style, { padding: '1px 6px', font: '12px/1.4 var(--mono, monospace)', boxShadow: 'none', opacity: '0.9', zIndex: '3' })
      el.textContent = l.text
      // 次の描画を待たずに置く（置く前の左上に出さない）
      this.placeLabel(el, this.root.localToWorld(at.clone()))
      return { el, at }
    })
    dropRest()
    this.contours.set(id, { objs, labels })
    const style = this.styles.get(id)
    if (style) this.styleContour(id, style)
    this.dirty = true
  }

  /** 複素積分の図の見せる・隠す（図の行を隠せば全部） */
  private styleContour(id: number, style: PlotStyle) {
    const c = this.contours.get(id)
    if (!c) return
    const visible = style.visible !== false
    for (const o of c.objs) o.visible = visible
    for (const l of c.labels) l.el.hidden = !visible
    this.dirty = true
  }

  /** 複素積分の図の文字を、点の右上に置く（毎コマ。視点が動いたら付いていく） */
  private placeContourLabels() {
    for (const c of this.contours.values()) {
      for (const l of c.labels) this.placeLabel(l.el, this.root.localToWorld(l.at.clone()))
    }
  }

  /** 複素積分の図の印の数（画面で確かめる用）: 線・点の数と文字 */
  contourInfo(id: number): { objects: number; labels: string[] } | null {
    const c = this.contours.get(id)
    return c ? { objects: c.objs.length, labels: c.labels.map((l) => l.el.textContent ?? '') } : null
  }

  /** 多変数の極限の経路の線（文書 2 の X0）。式ごと */
  private multiPaths = new Map<number, LineSegments2>()

  /**
   * 多変数の極限の経路の線を作り直す（無ければ消す）。pts は経路ごとに NaN で切った点の列、values は点ごとの経路の値（数でなければ灰色）。
   * 値で色分けする（最小値が紫、大きい値が黄）。曲面の上にちょうど乗るので、面の手前に描く
   */
  private setMultiPaths(id: number, pts?: Float32Array, values?: Float32Array) {
    const old = this.multiPaths.get(id)
    // 同じ式の作り直し（近づく先のスライダーの ▶）では、線の材質をそのまま使う。毎回作り直すと、そのたびにシェーダーを
    // 作り直して（getProgramInfoLog で待つ）、▶ の 1 コマが 36 ms ほどに延びていた
    let mat: LineMaterial | null = null
    if (old) {
      this.marks.remove(old)
      old.geometry.dispose()
      mat = old.material as LineMaterial
      this.multiPaths.delete(id)
    }
    if (!pts || pts.length === 0) {
      mat?.dispose()
      return
    }
    mat ??= lineMaterial({ linewidth: 2.5, clippingPlanes: this.clipPlanes, depthTest: false, transparent: true, vertexColors: true })
    mat.resolution.set(this.viewW, this.viewH)
    const geo = this.curveGeometry(pts)
    let lo = Infinity
    let hi = -Infinity
    for (const v of values ?? []) {
      if (!Number.isFinite(v)) continue
      lo = Math.min(lo, v)
      hi = Math.max(hi, v)
    }
    const gray = new THREE.Color(0x888888)
    const tmp = new THREE.Color()
    const cols: number[] = []
    const ok = (k: number) => Number.isFinite(pts[k]) && Number.isFinite(pts[k + 1]) && Number.isFinite(pts[k + 2])
    // curveGeometry と同じ順に、点 k と k + 1 を結ぶ線分ごとに両端の色を並べる
    for (let k = 0; k + 5 < pts.length; k += 3) {
      if (!(ok(k) && ok(k + 3))) continue
      for (const q of [k, k + 3]) {
        const v = values?.[q / 3] ?? NaN
        const c = Number.isFinite(v) ? colormapColor(hi > lo ? (v - lo) / (hi - lo) : 0.5, 'viridis', gray, tmp) : gray
        cols.push(c.r, c.g, c.b)
      }
    }
    if (cols.length > 0) geo.setColors(cols)
    const line = new LineSegments2(geo, mat)
    line.frustumCulled = false
    line.raycast = () => {}
    line.renderOrder = 1e6 - 4
    this.atOrigin(id, line)
    this.multiPaths.set(id, line)
    this.marks.add(line)
    this.dirty = true
  }

  /** 方向微分の学習表示（文書 2 の W2）: 切り口の縦の平面・切り口の曲線・接線・点 (a, f(a))。式ごと */
  private lessons = new Map<number, { group: THREE.Group; plane: THREE.Mesh; curve: LineSegments2; tangent: LineSegments2; point: THREE.Mesh }>()

  /**
   * 方向微分の学習表示を置く・置き直す（null なら消す。文書 2 の W2）。plane は縦の平面の 4 隅、curve は切り口の曲線の点の列
   * （NaN で切れる）、tangent は接線の線分の両端の列、point は点 (a, f(a))。θ を動かすたびに呼ぶので、物は作り直さず形だけ差し替える
   */
  setDirectionalLesson(id: number, spec: { plane: number[]; curve: number[]; tangent: number[]; point: [number, number, number]; color: string } | null) {
    let l = this.lessons.get(id)
    if (!spec) {
      if (!l) return
      this.marks.remove(l.group)
      for (const o of [l.plane, l.curve, l.tangent]) {
        o.geometry.dispose()
        ;(o.material as THREE.Material).dispose()
      }
      ;(l.point.material as THREE.Material).dispose() // 球の形は共有なので捨てない
      this.lessons.delete(id)
      this.dirty = true
      return
    }
    if (!l) {
      const plane = new THREE.Mesh(
        new THREE.BufferGeometry(),
        new THREE.MeshBasicMaterial({ color: 0x4a78b0, transparent: true, opacity: 0.24, side: THREE.DoubleSide, depthWrite: false, clippingPlanes: this.clipPlanes }),
      )
      plane.renderOrder = 4
      const line = (width: number) => {
        // 切り口の曲線は曲面のちょうど上にあり、奥行きで比べると半分ほど面に隠れる。接線も面を突き抜けるので、どちらも面の手前に描く
        const mat = lineMaterial({ linewidth: width, clippingPlanes: this.clipPlanes, depthTest: false, transparent: true })
        mat.resolution.set(this.viewW, this.viewH)
        const o = new LineSegments2(new LineSegmentsGeometry(), mat)
        o.frustumCulled = false
        o.renderOrder = 1e6 - 3
        return o
      }
      const curve = line(4)
      const tangent = line(3)
      // 点は面に埋まらないよう、いつも手前に描く（押した点の印と同じ）
      const point = new THREE.Mesh(dotSphere(), new THREE.MeshStandardMaterial({ roughness: 0.4, metalness: 0.05, depthTest: false, depthWrite: false, transparent: true }))
      point.renderOrder = 1e6 - 2
      const group = new THREE.Group()
      for (const o of [plane, curve, tangent, point]) o.raycast = () => {}
      group.add(plane, curve, tangent, point)
      this.marks.add(group)
      l = { group, plane, curve, tangent, point }
      this.lessons.set(id, l)
    }
    const c = new THREE.Color(spec.color)
    const hsl = { h: 0, s: 0, l: 0 }
    c.getHSL(hsl, THREE.SRGBColorSpace)
    // 切り口の曲線は式の色を濃くした色（曲面と重なっても見えるように）、接線は文字の色
    ;(l.curve.material as LineMaterial).color.setHSL(hsl.h, Math.max(0.55, hsl.s), Math.min(0.42, hsl.l), THREE.SRGBColorSpace)
    ;(l.tangent.material as LineMaterial).color.set(this.theme.text)
    ;(l.point.material as THREE.MeshStandardMaterial).color.set(this.theme.text)
    l.plane.geometry.dispose()
    const pg = new THREE.BufferGeometry()
    pg.setAttribute('position', new THREE.BufferAttribute(new Float32Array(spec.plane), 3))
    pg.setIndex([0, 1, 2, 0, 2, 3])
    l.plane.geometry = pg
    l.curve.geometry.dispose()
    l.curve.geometry = this.curveGeometry(new Float32Array(spec.curve))
    l.tangent.geometry.dispose()
    const tg = new LineSegmentsGeometry()
    const ok = spec.tangent.length >= 6 && spec.tangent.every(Number.isFinite)
    if (ok) tg.setPositions(new Float32Array(spec.tangent))
    l.tangent.geometry = tg
    l.tangent.visible = ok
    const r = this.markRadius(0.011)
    l.point.scale.set(r, r, r)
    l.point.position.set(...spec.point)
    l.point.visible = spec.point.every(Number.isFinite)
    const style = this.styles.get(id)
    l.group.visible = style ? style.visible : true
    this.dirty = true
  }

  /** 点を調べる（文書 11 の PT1）の点・球・球と集合の重なり（式ごと）。GPU で描く式でも隠さない */
  private neighborhoods = new Map<number, THREE.Group>()
  /** 通過範囲の薄い層（rangeShell.ts。断面の図に重ねる） */
  private shells = new Map<number, RangeShell>()

  hasRangeShell(id: number): boolean {
    return this.shells.has(id)
  }
  /** 範囲で動かしている図に重ねる、今の値の切り口（null なら消す） */
  setNowCut(id: number, mesh: MeshData | null, style?: PlotStyle) {
    const at = CUT_ID + id
    if (!mesh || !style) {
      this.cutWait.delete(id)
      if (this.plots.has(at)) this.removePlot(at)
      return
    }
    // 初めての 1 枚は、面のシェーダーを裏で組み立ててから出す（そのまま描くと、組み立てを待つ 1 秒ほど画面が止まる）
    const first = !this.plots.has(at)
    if (first) this.cutWait.add(id)
    this.setPlot(at, mesh, this.cutLook(id, style))
    const p = this.plots.get(at)
    if (!first || !p) return
    const show = () => {
      const now = this.styles.get(id)
      if (!this.cutWait.delete(id) || !this.plots.has(at)) return
      this.setStyleInner(at, cutStyle(now ?? style))
      this.dirty = true
    }
    this.compileAsync(p.kind === 'surface' ? p.group : p.line).then(show, show)
  }
  /** 切り口の面のシェーダーを組み立てている行（終わるまで隠す） */
  private cutWait = new Set<number>()
  private cutLook(id: number, s: PlotStyle): PlotStyle {
    return this.cutWait.has(id) ? { ...cutStyle(s), visible: false } : cutStyle(s)
  }
  hasNowCut(id: number): boolean {
    return this.plots.has(CUT_ID + id)
  }
  /** 通過範囲の層を置く（null なら消す） */
  setRangeShell(id: number, mesh: MeshData | null, style?: PlotStyle) {
    let s = this.shells.get(id)
    if (!mesh || !style) {
      if (!s) return
      this.root.remove(s.mesh)
      s.dispose()
      this.shells.delete(id)
    } else {
      if (!s) {
        s = new RangeShell(this.clipPlanes)
        this.shells.set(id, s)
        this.root.add(s.mesh)
      }
      s.setData(mesh)
      s.style(style.color, style.visible !== false)
    }
    this.dirty = true
  }

  /**
   * 点を調べる（[`MeshData.setProbe`]。文書 11 の PT1・D12）の図を作り直す（無ければ消す）。点は内点 ●・境界点 ◎・外点 ○（文字の色）。
   * 2D: 球 B(p, ε)（開いた球なので破線。d₂ は円、d₁ はひし形、d∞ は正方形）と、球と集合の重なり（式の色で濃く）。
   * 3D: 半透明の球（d₁ は八面体、d∞ は立方体）
   */
  private setNeighborhood(id: number, mesh?: MeshData) {
    const old = this.neighborhoods.get(id)
    if (old) {
      this.marks.remove(old)
      old.traverse((o) => {
        const m = o as THREE.Mesh
        if (m.geometry) m.geometry.dispose()
        if (m.material) (m.material as THREE.Material).dispose()
      })
      this.neighborhoods.delete(id)
    }
    const pr = mesh?.setProbe
    if (!mesh || !pr || pr.length < 10 || !pr.slice(0, 4).every((v) => Number.isFinite(v))) return
    const [x, y, z, eps, metric, place] = pr
    const style = this.styles.get(id)
    const ink = new THREE.Color(this.theme.text)
    const group = new THREE.Group()
    group.userData.neighborhood = true
    if (this.flat) {
      // 球と集合の重なり: 式の色の薄い塗りを、式の塗りの上に重ねる（濃く見える）
      const fill = mesh.setProbeFill
      if (fill && fill.length >= 9) {
        const geo = new THREE.BufferGeometry()
        geo.setAttribute('position', new THREE.BufferAttribute(fill, 3))
        const mat = new THREE.MeshBasicMaterial({
          color: new THREE.Color(style?.color ?? '#2b6cb0'),
          transparent: true,
          opacity: 0.45,
          depthTest: false,
          depthWrite: false,
          side: THREE.DoubleSide,
        })
        const m = new THREE.Mesh(geo, mat)
        m.frustumCulled = false
        m.raycast = () => {}
        m.renderOrder = 5
        m.userData.probeFill = true
        this.atOrigin(id, m)
        group.add(m)
      }
      // 球の縁（破線）
      const pts: number[] = []
      const corners = metric === 2 ? 128 : 4
      for (let k = 0; k <= corners; k++) {
        const t = (2 * Math.PI * k) / corners + (metric === 0 ? Math.PI / 4 : 0)
        // d∞ の正方形は角 (±ε, ±ε) を通るように、半径 ε√2 の 4 角形
        const r = metric === 0 ? eps * Math.SQRT2 : eps
        pts.push(x + r * Math.cos(t), y + r * Math.sin(t), 0)
      }
      const d = this.domain
      const span = d ? Math.max(d.xmax - d.xmin, d.ymax - d.ymin) : 20
      const mat = lineMaterial({ linewidth: 2, color: ink, dashed: true, dashSize: span * 0.012, gapSize: span * 0.008, depthTest: false })
      mat.resolution.set(this.viewW, this.viewH)
      const line = new LineSegments2(this.curveGeometry(new Float32Array(pts)), mat)
      line.computeLineDistances()
      line.frustumCulled = false
      line.raycast = () => {}
      line.renderOrder = 6
      line.userData.probeBall = true
      group.add(line)
    } else {
      const geo = metric === 1 ? new THREE.OctahedronGeometry(eps) : metric === 0 ? new THREE.BoxGeometry(2 * eps, 2 * eps, 2 * eps) : new THREE.SphereGeometry(eps, 48, 24)
      const mat = new THREE.MeshBasicMaterial({ color: ink, transparent: true, opacity: 0.18, depthWrite: false, side: THREE.DoubleSide })
      const ball = new THREE.Mesh(geo, mat)
      ball.position.set(x, y, z)
      ball.raycast = () => {}
      ball.renderOrder = 6
      ball.userData.probeBall = true
      group.add(ball)
    }
    // 点: 内点 ●、境界点 ◎（白丸の中に小さな ●）、外点 ○
    const bg = this.theme.background
    const inkHex = ink.getHex()
    const p: [number, number, number] = [x, y, this.flat ? 0 : z]
    const dots =
      place === 0
        ? [{ p, px: 12, filled: true, color: inkHex, ring: inkHex }]
        : place === 1
          ? [
              { p, px: 16, filled: false, color: bg, ring: inkHex },
              { p, px: 7, filled: true, color: inkHex, ring: inkHex },
            ]
          : [{ p, px: 12, filled: false, color: bg, ring: inkHex }]
    const marker = makeFlatDots(dots, bg, 1e5 + 1)
    marker.userData.probePoint = place
    group.add(marker)
    group.visible = style?.visible ?? true
    this.neighborhoods.set(id, group)
    this.marks.add(group)
    this.dirty = true
  }

  /** 曲面の上の測地線（[`MeshData.geodesic`]。計画 N3）。式の色を暗くした色の線。GPU で描く式でも隠さない */
  private geodesics = new Map<number, LineSegments2>()

  /** 測地線を作り直す（無ければ消す） */
  private setGeodesics(id: number, pts?: Float32Array) {
    const old = this.geodesics.get(id)
    if (old) {
      this.root.remove(old)
      old.geometry.dispose()
      ;(old.material as THREE.Material).dispose()
      this.geodesics.delete(id)
    }
    if (!pts || pts.length === 0) return
    const mat = lineMaterial({ linewidth: 3, clippingPlanes: this.clipPlanes })
    mat.resolution.set(this.viewW, this.viewH)
    const line = new LineSegments2(this.curveGeometry(pts), mat)
    line.frustumCulled = false
    line.raycast = () => {}
    this.atOrigin(id, line)
    this.geodesics.set(id, line)
    this.root.add(line)
    const style = this.styles.get(id)
    if (style) this.styleGeodesic(id, style)
    this.dirty = true
  }

  /**
   * 測地線の色: 式の色を暗くした色（面と同じ色だと見えない）。もともと暗い色なら明るくする。
   * 曲率で色分けしている面（青・白・赤）の上では、黒に近い灰
   */
  private styleGeodesic(id: number, style: PlotStyle) {
    const line = this.geodesics.get(id)
    if (!line) return
    line.visible = style.visible
    const m = line.material as LineMaterial
    const p = this.plots.get(id)
    const c = new THREE.Color(style.color)
    if (p?.kind === 'surface' && p.diverging) {
      m.color.setRGB(0.04, 0.04, 0.05)
    } else {
      const hsl = { h: 0, s: 0, l: 0 }
      // 明るさは sRGB で見る（three.js の既定の線形の色空間だと、ふつうの色も「暗い」側に入る）
      c.getHSL(hsl, THREE.SRGBColorSpace)
      m.color.setHSL(hsl.h, hsl.s, hsl.l > 0.3 ? hsl.l * 0.4 : Math.min(0.85, hsl.l + 0.45), THREE.SRGBColorSpace)
    }
    m.linewidth = Math.max(2, style.lineWidth)
  }

  /** 矢印図の点の色分け（文書 13 の FN3。式の id → 点の印） */
  private diagramNodeMarks = new Map<number, THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>>()

  /** 矢印図の点の色分けの色（sRGB の 0xRRGGBB）: 1 灰色・2 赤（「写像か」の帯と同じ色）・3 塗った丸（式の色） */
  private diagramToneColor(tone: number, color: THREE.ColorRepresentation): number {
    const hex = (c: [number, number, number]) => (Math.round(c[0] * 255) << 16) | (Math.round(c[1] * 255) << 8) | Math.round(c[2] * 255)
    return tone < 1.5 ? hex(FIBRE_GRAY) : tone < 2.5 ? hex(RIDGE_RED) : new THREE.Color(color).getHex()
  }

  /**
   * 矢印図の点の色分け（MeshData.diagramNodes: [横, 縦, 色分け] × 点の数。2D だけ）: 1 灰色（矢印が出ない・来ない）・2 赤（2 本以上）・
   * 3 塗った丸（像・逆像の部分集合と像。式の色）。2D の平らな円（白丸と同じ 11 px）。無ければ消す
   */
  private setDiagramNodes(id: number, nodes?: number[]) {
    const old = this.diagramNodeMarks.get(id)
    if (old) {
      this.root.remove(old)
      old.geometry.dispose()
      this.retired.push(old.material)
      this.diagramNodeMarks.delete(id)
    }
    if (!nodes || nodes.length < 3 || !this.flat) return
    const color = this.styles.get(id)?.color ?? '#2b6cb0'
    const tones: number[] = []
    const dots: FlatDot[] = []
    for (let i = 0; i + 2 < nodes.length; i += 3) {
      const c = this.diagramToneColor(nodes[i + 2], color)
      tones.push(nodes[i + 2])
      dots.push({ p: [nodes[i], nodes[i + 1], 0], px: DOT_PX.hole, filled: true, color: c, ring: c })
    }
    const pts = makeFlatDots(dots, this.theme.background)
    pts.userData.tones = tones
    pts.visible = this.styles.get(id)?.visible ?? true
    this.diagramNodeMarks.set(id, pts)
    this.root.add(pts)
    this.dirty = true
  }

  /** 矢印図の塗った丸（色分け 3）を式の色にする（式の色が変わったとき） */
  private colorDiagramNodes(pts: THREE.Points, color: THREE.ColorRepresentation) {
    const tones = (pts.userData.tones ?? []) as number[]
    for (const name of ['aColor', 'aRing']) {
      const a = pts.geometry.getAttribute(name) as THREE.BufferAttribute
      tones.forEach((t, i) => {
        // 色は sRGB の 0〜1（flatDots の aColor と同じ）
        const h = this.diagramToneColor(t, color)
        a.setXYZ(i, ((h >> 16) & 255) / 255, ((h >> 8) & 255) / 255, (h & 255) / 255)
      })
      a.needsUpdate = true
    }
  }

  /** 穴には白丸、極限の近づく点での定義値には塗りつぶした丸を置く（画面の上の大きさは一定） */
  private setHoles(id: number, mesh: MeshData) {
    const old = this.holeMarks.get(id)
    if (old) {
      this.root.remove(old)
      old.geometry.dispose()
      // 材質は次に描いた後で捨てる（retired。▶ で結果が届くたびにシェーダーを組み立て直さないように）
      this.retired.push(old.material as THREE.Material)
      this.holeMarks.delete(id)
    }
    // 有限でない点は描かない（写像の行の極は、像が無限遠なので移行 s > 0 では NaN。文書 4 の C1）
    const finite = (p?: Float32Array) => {
      if (!p || p.every((v) => Number.isFinite(v))) return p
      const out: number[] = []
      for (let k = 0; k + 2 < p.length; k += 3) {
        if (Number.isFinite(p[k]) && Number.isFinite(p[k + 1]) && Number.isFinite(p[k + 2])) out.push(p[k], p[k + 1], p[k + 2])
      }
      return new Float32Array(out)
    }
    const holes = finite(mesh.holes)
    // 塗った丸: 極限値の点と、写像の行の等角でない点
    const filledPts = [finite(mesh.limitPoint), finite(mesh.marks)].filter((p): p is Float32Array => !!p && p.length > 0)
    // 二重の丸（◎）: 点の列の集合の行で、集合に入る集積点（文書 11 の PT3。set_accumulation の種類 1。座標は回す前なので 2D だけ。
    // 3D は計算エンジンが塗った丸にする）
    const doubled = this.flat ? accumulationMembers(mesh.setAccumulation, this.plotOrigins.get(id)) : new Float32Array()
    const open = holes?.length ?? 0
    const filled = filledPts.reduce((a, p) => a + p.length, 0)
    if (open + filled + doubled.length === 0) return
    const positions = filled || doubled.length ? new Float32Array(open + filled + doubled.length) : holes!
    const closed = new Float32Array(positions.length / 3)
    if (filled || doubled.length) {
      if (holes) positions.set(holes)
      let at = open
      for (const p of filledPts) {
        positions.set(p, at)
        at += p.length
      }
      closed.fill(1, open / 3, at / 3)
      // 跳びの端の ●（文書 25 の FV20）は、○ と同じ行の色
      const own = (open + (mesh.limitPoint ? filledPts[0].length : 0)) / 3
      if (mesh.jumpMarks) closed.fill(2, own, own + mesh.jumpMarks)
      positions.set(doubled, at)
      closed.fill(0.5, at / 3)
    }
    const geo = new THREE.BufferGeometry()
    geo.setAttribute('position', new THREE.BufferAttribute(positions, 3))
    geo.setAttribute('aFilled', new THREE.BufferAttribute(closed, 1))
    const mat = new THREE.ShaderMaterial({
      uniforms: {
        uColor: { value: new THREE.Color(this.styles.get(id)?.color ?? '#2b6cb0') },
        uBg: { value: new THREE.Color(this.theme.background) },
        uInk: { value: new THREE.Color(this.theme.text) },
        uSize: { value: 11 * this.renderer.getPixelRatio() },
        uFlat: { value: this.flat },
        ...this.transparency.markerDepth,
      },
      vertexShader: `
        uniform float uSize;
        uniform bool uFlat;
        uniform sampler2D uOcclusionDepth;
        uniform float uOcclusionBias;
        attribute float aFilled;
        varying float vFilled;
        void main() {
          vFilled = aFilled;
          vec4 viewPoint = modelViewMatrix * vec4(position, 1.0);
          gl_Position = projectionMatrix * viewPoint;
          gl_PointSize = uSize;
          if (uFlat) {
            // 2D では、同じ平面上の線よりも手前に描く。
            gl_Position.z -= 2e-3 * gl_Position.w;
          } else if (uOcclusionBias > 0.0 && gl_Position.w > 0.0) {
            vec2 uv = gl_Position.xy / gl_Position.w * 0.5 + 0.5;
            ivec2 size = textureSize(uOcclusionDepth, 0);
            ivec2 pixel = ivec2(floor(uv * vec2(size)));
            if (all(greaterThanEqual(pixel, ivec2(0))) && all(lessThan(pixel, size))) {
              float surface = texelFetch(uOcclusionDepth, pixel, 0).r;
              viewPoint.z += uOcclusionBias;
              vec4 biased = projectionMatrix * viewPoint;
              float marker = biased.z / biased.w * 0.5 + 0.5;
              if (biased.w > 0.0 && surface < marker) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
            }
          }
        }`,
      fragmentShader: `
        uniform vec3 uColor;
        uniform vec3 uBg;
        uniform vec3 uInk;
        varying float vFilled;
        void main() {
          float r = length(gl_PointCoord - 0.5) * 2.0;
          if (r > 1.0) discard;
          float ring = smoothstep(0.5, 0.62, r);
          // 0.5 は二重の丸（白丸の中に小さな塗った丸）
          float fill = vFilled > 0.25 && vFilled < 0.75 ? 1.0 - smoothstep(0.3, 0.38, r) : min(vFilled, 1.0);
          // 2 は跳びの端の ●（行の色）
          vec3 color = mix(mix(uBg, uColor, ring), vFilled > 1.5 ? uColor : uInk, fill);
          gl_FragColor = vec4(color, 1.0 - smoothstep(0.88, 1.0, r));
          // 色は線形の値で持っているので、画面の色空間（sRGB）に直す（線・面の材質と同じ色に見えるように）
          #include <colorspace_fragment>
        }`,
      transparent: true,
      depthTest: this.flat,
      depthWrite: false,
    })
    const pts = new THREE.Points(geo, mat)
    pts.frustumCulled = false
    pts.renderOrder = 10
    // 動かしている間に画素の密度を下げても、CSS の画素で 11 px のままにする（2D の点の印と同じ。文書 15 の PI1）
    pts.onBeforeRender = (renderer) => {
      mat.uniforms.uSize.value = DOT_PX.hole * renderer.getPixelRatio()
    }
    pts.userData.limit = mesh.limitSource !== undefined
    pts.raycast = () => {}
    pts.visible = this.styles.get(id)?.visible ?? true
    this.atOrigin(id, pts)
    this.holeMarks.set(id, pts)
    this.root.add(pts)
  }

  /** 色・表示/非表示・格子線などの見た目だけを変える（計算し直さない） */
  setStyle(id: number, style: PlotStyle) {
    // 深い拡大の間は、フラクタルの式（と App が残すと決めた式）だけを描く（文書 3 の K1・D8）
    if (((this.deepKeep && !this.deepKeep.has(id)) || this.quietFields.has(id)) && style.visible !== false) style = { ...style, visible: false }
    this.setStyleInner(id, style)
    if (this.plots.has(CUT_ID + id)) this.setStyleInner(CUT_ID + id, this.cutLook(id, style))
    if (this.compare && this.hasTwin(id)) this.inRight(() => this.setStyle(TWIN + id, style))
    this.scenes.style(id, style)
    // 図の中の札（FN1）は、見せる・隠すで置き直す
    if (this.plotLabels.has(id)) this.labelLayoutWidth = 0
    const layer = this.linearLayers.get(id)
    if (layer) {
      layer.setStyle(this.linearStyle(style))
      layer.setHidden(linearHiddenBits(style.linear))
      layer.setPath(style.linear?.path)
    }
    this.styleContour(id, style)
    // 行の塗りの代わりの色の図（周波数を選んで戻した図など。文書 30 の DF9）があれば、ふつうの塗りを隠す
    const base = this.plots.get(id)
    if (base && base.kind !== 'curve' && this.covered(id)) base.group.visible = false
    this.styleGpu2d(id, style)
    this.styleGpu3d(id, style)
    this.styleDe(id, style)
    this.styleVolume(id, style)
    this.styleFractal(id, style)
    const r = this.rasters.get(id)
    if (r) {
      r.mesh.visible = style.visible !== false
      this.applyRasterOptions(r.mat, r.info, style, id)
      const b = this.blobs.get(id)
      if (b) b.group.visible = style.visible !== false
      this.dirty = true
    }
    const fs = this.flowStacks.get(id)
    if (fs) {
      this.applyRasterOptions(fs.mat, fs.sample, style)
      this.styleFlowStack(id)
    }
  }

  private setStyleInner(id: number, style: PlotStyle) {
    const p = this.plots.get(id)
    if (!p) return
    this.styles.set(id, style)
    this.dirty = true
    const c = new THREE.Color(style.color)
    const visible = mainPlotVisible(p, style)
    const trail = this.rotationTrails.get(id)
    if (trail?.kind === 'surface') trail.surface.setStyle(c, visible)
    else if (trail) {
      trail.lines.visible = trail.dots.visible = visible
      if (!visible) trail.lastPoint = undefined
      trail.lines.material.color.copy(c)
      trail.dots.material.color.copy(c)
    }
    this.styleGeodesic(id, style)
    this.styleLocus(id, style)
    this.styleHandles(id, style)
    const lesson = this.lessons.get(id)
    if (lesson) lesson.group.visible = style.visible
    // 逆関数の枝（MP1）: 式の色と、黒を 40 % 混ぜた暗い色（ExpressionItem.svelte の .info.branches の見本と同じ）
    for (const l of this.branchLayers.get(id) ?? []) {
      l.visible = style.visible
      const m = l.material as LineMaterial
      m.color.copy(c)
      // 画面の色（sRGB）で黒を混ぜる（CSS の color-mix と同じ）
      if (l.userData.shade === 1) m.color.convertLinearToSRGB().multiplyScalar(1 - BRANCH_DARK).convertSRGBToLinear()
      m.linewidth = style.lineWidth
    }
    const extra = this.extras.get(id)
    if (extra) {
      extra.line.visible = style.visible
      const m = extra.line.material as LineMaterial
      m.color.copy(c)
      // 写像の行の 2 つ目の族（u 一定）は、式の色を明るくした色（2 つの族を見分ける）
      if (extra.line.userData.light) m.color.lerp(new THREE.Color(this.theme.background), 0.45)
      // 関係の反例の印の線（文書 13 の D6）は、塗った丸と同じ文字の色（式の色の領域の上でも見える）
      if (extra.line.userData.ink) m.color.set(this.theme.text)
      m.linewidth = style.lineWidth
      this.colorDots(extra.dots, c)
      extra.dots.userData.scale = dotScaleFor(style.lineWidth)
      this.placeDots(extra.dots)
    }
    const nb = this.neighborhoods.get(id)
    if (nb) nb.visible = style.visible
    this.shells.get(id)?.style(style.color, style.visible !== false)
    const paths = this.multiPaths.get(id)
    if (paths) paths.visible = style.visible
    const nodeMarks = this.diagramNodeMarks.get(id)
    if (nodeMarks) {
      nodeMarks.visible = style.visible
      this.colorDiagramNodes(nodeMarks, style.color)
    }
    const holes = this.holeMarks.get(id)
    const showLimitSource = style.visible && !style.limitSourceHidden
    const source = this.limitSources.get(id)
    if (source) source.line.visible = showLimitSource
    if (holes) {
      holes.visible = holes.userData.limit ? showLimitSource : style.visible
      ;(holes.material as THREE.ShaderMaterial).uniforms.uColor.value.set(holes.userData.limit ? this.theme.text : c)
    }

    if (p.kind === 'curve') {
      p.line.visible = visible
      const m = p.line.material as LineMaterial
      // 値で色を付ける曲線は、頂点の色をそのまま出す（材質の色は白にして掛け合わせない）
      m.color.copy(this.colorCurve(p.line, style) ? new THREE.Color(1, 1, 1) : c)
      m.linewidth = style.lineWidth
      if (!this.colorIfsDots(p.line, p.dots, style)) this.colorDots(p.dots, c)
      // 線の太さ 3 で 1 倍。細くしても小さくなりすぎないように
      p.dots.userData.scale = dotScaleFor(style.lineWidth)
      this.placeDots(p.dots)
      return
    }

    if (p.group.visible !== visible) {
      this.sceneChanged = true
      this.quality.forget() // 重い式を隠したら、下げた画質を覚えたままにしない
    }
    p.group.visible = visible
    const [mesh0] = p.group.children as THREE.Mesh[]
    ;(mesh0.material as THREE.MeshStandardMaterial).color.copy(c)
    // ベクトル場の矢印・流線は鮮やかな色（赤〜青）。FTLE を「分かれ目の線」（赤と青の線）で塗っている間だけは、線とまぎれないように viridis にする
    // 2D で面に垂直な成分を色にした矢印（文書 10 の SL8。計算エンジンが diverging を立てる）は、奥の青〜手前の赤
    const fieldMap = p.vivid && p.diverging ? 'facing' : this.rasters.get(id)?.info.kind === RASTER_VALUE && style.ftle?.ridge ? 'viridis' : 'vivid'
    p.grid.uColormap.value = COLORMAP_INDEX[p.vivid ? fieldMap : p.diverging ? (style.valueColor ? 'signed' : 'diverge') : (style.hidden?.colormap ?? 'viridis')]
    p.grid.uRampTex.value = style.valueColors ? rampTexture(style.valueColors) : null
    if (style.valueColors) p.grid.uColormap.value = RAMP
    // 曲率の色は 0 を中心に等間隔（表示していない座標の対数の目盛りは使わない）
    p.grid.uValueLog.value = style.hidden?.log && !p.diverging ? 1 : 0
    // 値の塗りの色の範囲（SL3。2.6）: ⚙ で手で書いた範囲か、計算エンジンが設定の箱の全体で決めた範囲。断面の位置では変わらない
    const paintRange = p.paint ? zeroed(validRange(style.paintRange) ?? validRange(style.paintShared) ?? p.paint, style.valueColors) : null
    if (paintRange) {
      p.grid.uValueRange.value.set(paintRange[0], paintRange[1])
      p.grid.uValueLog.value = 0
    }
    this.applyHeat(id)
    if (p.volume) applyVolumeStyle(p.volume.u, hiddenOf(style.hidden, style.valueSign), c, style.opacity, p.paint !== null, style.valueColors)
    if (p.volume && paintRange) p.volume.u.uRange.value.set(paintRange[0], paintRange[1])
    if (p.volume) this.styleSolid(p, p.volume, style)
    this.reportScale(id)
    // 多変数の極限の曲面（X0）は、経路の線が見えるように薄く描く
    const opacity = Math.min(1, Math.max(0, style.opacity)) * (p.faint ? 0.45 : 1)
    // 3D で、面の濃さ 0・格子線なしの行（値だけを出す行）は、箱で切った縁の枠も出さない
    const bare = !this.flat && style.opacity <= 0 && !style.grid.enabled
    // 境目の線・流線を塗る。列ベクトルと固有ベクトルの軸は矢じりと同じ不透明度にする。
    for (const l of p.outlines) {
      const material = l.material as LineMaterial
      material.color.copy(this.colorCurve(l, style, p.vivid ? fieldMap : undefined) ? new THREE.Color(1, 1, 1) : c)
      // 被積分関数の曲面（IV6。behind）の縁の線も、面と一緒に薄くする（④ で曲面を薄くしたとき、箱で切った縁だけが濃く残らないように）
      if (l.userData.vectorShaft || style.behind || bare || l.userData.bare) {
        l.userData.bare = bare
        material.opacity = opacity
        material.depthWrite = opacity === 1
        if (material.transparent !== (opacity < 1)) {
          material.transparent = opacity < 1
          material.needsUpdate = true
        }
      }
    }
    if (p.capEdge) {
      const m = p.capEdge.material as LineMaterial
      m.color.copy(c)
      m.opacity = opacity > 0 ? Math.max(opacity, 0.85) : 0
      m.transparent = m.opacity < 1
      m.depthWrite = m.opacity === 1
    }
    // 切り口のふたは、少し明るい色で塗る（曲面の裏側と見分けやすいように）
    const capColor = c.clone().lerp(new THREE.Color(0xffffff), 0.3)
    if (p.cap) (p.cap.material as THREE.MeshStandardMaterial).color.copy(capColor)
    if (p.stencil) (p.stencil.quad.material as THREE.MeshStandardMaterial).color.copy(capColor)

    // 面の不透明度。1 未満なら半透明として描き、奥の面や線も透けて見えるようにする
    if (p.stencil) {
      // ふたが半透明なら、ステンシルを数える面も同じ順番（半透明の物の列）で描く
      const transparent = opacity < 1
      for (const m of [p.stencil.inc, p.stencil.dec, p.stencil.quad]) {
        const mat = m.material as THREE.Material
        if (mat.transparent !== transparent) {
          mat.transparent = transparent
          mat.needsUpdate = true
        }
      }
      const q = p.stencil.quad.material as THREE.MeshStandardMaterial
      // 面の濃さ 0 なら、ふたも見えなくする（透明でも描いて、ステンシルは 0 に戻す）
      q.opacity = opacity
      q.depthWrite = !transparent
    }
    // ほぼ同じ所にある線・幕の縁より奥に描く（IV6 の被積分関数の曲面。深さの比べ方だけで、シェーダーは作り直さない）
    // front は逆に手前へ（IV7 の 2 重積分の断面: 立体の x = x₀ の面とちょうど重なるので、断面の色が立体の面に負けないように）
    const m0 = mesh0.material as THREE.MeshStandardMaterial
    const shift = style.behind || style.under ? 1 : style.front ? -1 : 0
    if (m0.polygonOffset !== (shift !== 0) || m0.polygonOffsetFactor !== 4 * shift) {
      m0.polygonOffset = shift !== 0
      m0.polygonOffsetFactor = 4 * shift
      m0.polygonOffsetUnits = 16 * shift
    }
    const sheer = style.hidden?.mode === 'layers' && !this.flat
    for (const mesh of p.cap ? [mesh0, p.cap] : [mesh0]) {
      const m = mesh.material as THREE.MeshStandardMaterial
      const transparent = opacity < 1 || sheer
      if (m.transparent !== transparent) {
        m.transparent = transparent
        m.depthWrite = !transparent
        m.needsUpdate = true // シェーダーの作り直しが必要
      }
      // 面が薄いときは、線が暗く沈まないよう少し自分で光らせる
      m.emissive.copy(c).multiplyScalar(0.45 * (1 - opacity))
    }
    p.grid.uFillOpacity.value = opacity
    p.grid.uSheer.value = sheer ? 1 : 0
    const back = style.backColor ? new THREE.Color(style.backColor) : null
    p.grid.uBackColor.value.set(back?.r ?? 0, back?.g ?? 0, back?.b ?? 0, back ? 1 : 0)

    // 格子線: 面が濃いときは曲面の色を暗くした色、面が薄いときは曲面の色そのもので描く。
    // 間隔が 0 以下・数値でないものは描かない
    const g = style.grid
    // ベクトル場の矢印には引かない（細い矢印の上の筋になって、色が見えにくくなる）
    const arrows = p.vivid || p.outlines.some((line) => line.userData.vectorShaft)
    const sp = (v: number) => (g.enabled && !arrows && Number.isFinite(v) && v > 0 ? v : 0)
    if (p.uvSpan) {
      // 媒介変数表示: u, v の範囲をそれぞれ g.u, g.v 等分する線
      const div = (span: number, n: number) => (n > 0 ? span / n : 0)
      // 立体なら、3つ目の媒介変数の線を z の成分に入れている（等高線の代わり）
      const third = p.uvSpan.w !== undefined ? div(p.uvSpan.w, g.w ?? g.v) : g.z
      p.grid.uGridSpacing.value.set(sp(div(p.uvSpan.u, g.u)), sp(div(p.uvSpan.v, g.v)), sp(third))
    } else {
      // 値の塗りの等値線（D9）: z の間隔が 0（既定）なら、色の範囲をおよそ 10 本に分ける 1・2・5 × 10ⁿ
      const z = paintRange && !(g.z > 0) ? levelStep(paintRange) : g.z
      p.grid.uGridSpacing.value.set(sp(g.x), sp(g.y), sp(z))
    }
    p.grid.uGridColor.value.copy(c).multiplyScalar(0.3 + 0.7 * (1 - opacity))
    p.grid.uGridStrength.value = 0.75 + 0.25 * (1 - opacity)
    p.grid.uGridWidth.value = g.width
    this.reportScale(id)
  }

  removePlot(id: number, keepTwin = false) {
    if (this.compare && id < CUT_ID && !keepTwin) this.setTwin(id, null)
    if (this.told.delete(id)) this.onValueScale?.(id, null)
    this.endFade(id)
    this.setContour(id, undefined, '')
    this.clearRotationTrail(id)
    this.setLocus(id)
    this.setHandles(id, []) // つかんでいる間に消えても、ドラッグは続ける（描き直しの結果が届いたら画面側が置き直す）
    this.clearParamTrail(id)
    this.setLimitSource(id)
    this.setHoles(id, { holes: undefined } as MeshData)
    this.setExtras(id)
    this.makePlotLabels(id, [])
    this.setDiagramNodes(id)
    this.setBranches(id)
    this.setLinear(id, undefined)
    this.linearMorphs.delete(id)
    this.setMultiPaths(id)
    this.setGeodesics(id)
    this.scenes.remove(id)
    this.setDirectionalLesson(id, null)
    this.setNeighborhood(id)
    this.setRangeShell(id, null)
    if (id < CUT_ID) this.setNowCut(id, null)
    this.setPoi(id, undefined)
    this.curvePts.delete(id)
    if (this.pickFor === id) this.showPick(null)
    this.removeGpu2d(id)
    this.removeGpu3d(id)
    this.removeDe(id)
    this.removeVolume(id)
    this.removeFractal(id)
    this.removeIterate(id)
    this.lastFractal.delete(id)
    this.gpuSlices.delete(id)
    this.removeRaster(id)
    this.removeFlowStack(id)
    this.gpuRejected.delete(id)
    this.gpuAgain.delete(id)
    const p = this.plots.get(id)
    if (!p) return
    this.dirty = true
    this.sceneChanged = true
    // 材質は次に描いた後で捨てる（retired。最後の曲面を消して次の式を描くときに、面のシェーダーを組み立て直さないように）
    if (p.kind === 'curve') {
      p.line.geometry.dispose()
      this.retired.push(p.line.material as THREE.Material)
      this.disposeDots(p.dots, this.retired)
      this.root.remove(p.line)
    } else {
      for (const o of p.group.children as THREE.Mesh[]) {
        // ステンシルの inc / dec は曲面と形のデータを共有しているので、材質だけを捨てる
        if (!p.stencil || (o !== p.stencil.inc && o !== p.stencil.dec)) o.geometry.dispose()
        this.retired.push(o.material as THREE.Material)
      }
      if (p.volume) {
        this.dropGrains(p, p.volume)
        this.dropSheets(p, p.volume)
        dropFilm(p.volume.u)
      }
      p.volume?.u.uTex.value.dispose()
      disposeGeometry(p.geo) // 粗い版を描いている最中でも、両方の版を捨てる
      this.root.remove(p.group)
    }
    this.plots.delete(id)
    this.styles.delete(id)
    this.morphSources.delete(id)
    this.curtains.delete(id)
    this.unrolls.delete(id)
  }
}

/** 点を描く球の形（半径 1。1つだけ作って使い回す） */
let dotSphereGeo: THREE.BufferGeometry | null = null
function dotSphere(): THREE.BufferGeometry {
  if (!dotSphereGeo) dotSphereGeo = new THREE.SphereGeometry(1, 24, 16)
  return dotSphereGeo
}

/** 点群でも他の点と同じ材質を使い、球の面数を抑える。 */
let denseDotSphereGeo: THREE.BufferGeometry | null = null
function denseDotSphere(): THREE.BufferGeometry {
  return denseDotSphereGeo ??= new THREE.SphereGeometry(1, 6, 4)
}

/** 点の列の集合の行で、集合に入る集積点の (x, y, z) の並び（MeshData.setAccumulation の種類 1。文書 11 の PT3） */
export function accumulationMembers(info?: number[], origin?: Origin): Float32Array {
  if (!info || info.length < 6 || Math.round(info[0]) !== 1) return new Float32Array()
  const out: number[] = []
  const dims = Math.round(info[4])
  // 穴の印の点は基準点からの差（文書 3 の K0）。集積点は元の座標なので引く
  const [ox, oy, oz] = origin ?? [0, 0, 0]
  for (let i = 0; i < Math.round(info[5]); i++) {
    const at = 6 + 4 * i
    if (info[at + 3] !== 1) continue
    // 数直線（次元 1）は x 軸の上
    out.push(info[at] - ox, (dims >= 2 ? info[at + 1] : 0) - oy, (dims >= 3 ? info[at + 2] : 0) - oz)
  }
  return new Float32Array(out)
}
