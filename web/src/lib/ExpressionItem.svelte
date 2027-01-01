<script lang="ts">
  // 式の一覧の1行
  import { playFromStart, playOnce } from './playWords'
  import { convertLatexToMarkup } from 'mathlive'
  import 'mathlive/static.css'
  import { tick } from 'svelte'
  import { indexToSpacing, spacingOptions, spacingToIndex } from './gridSpacing'
  import { RIEMANN_METHODS, pointComponents, complexZLatex, isBooleanNotation, offersLogic, fenceBareDelimiters, latexToText, hasIntegral, inlineRegions, integralKinds, isRangeless, UNDRAWN_RANGELESS, joinTuple, limitBody, partialLatex, regionFieldEmpty, regionLabel, regionsUsed, splitTuple, withSheetSets, integralTargets, SECTION_COLOR, type RiemannMethod } from './latex'
  import { MAX_MATH_PASTE_LENGTH, normalizeExternalLatex } from './latexPaste'
  import { writtenStates } from './odeSystems'
  import { FIELD_MACROS } from './mathSetup'
  import { matrixDefinition, matrixShape } from './matrixEdit'
  import { complexButtonOffered, complexCoordsOffered, declaredNames, partName } from './complexCoords'
  import { LINEAR_PLANES_GROUP, linearAxesHint, linearGroups, linearHint } from './linearKeys'
  import { linearGroupShown, linearOptional } from './linearKeys'
  import { canStage, stagedOn, stageLabels, stageTicks } from './linearCompose'
  import { canTurn, linearPathReason } from './linearKeys'
  import { collapseMarks, linearCollapseText, linearLine } from './linearText'
  import { LINEAR_RANK_GROUP } from './linearKeys'
  import { isQuadraticForm, QUADRATIC_AXES_GROUP } from './linearKeys'
  import ColorPicker from './ColorPicker.svelte'
  import Scripts from './Scripts.svelte'
  import EditableValue from './EditableValue.svelte'
  import FieldExprLine from './FieldExprLine.svelte'
  import { itemFieldLabel, itemFieldPlace } from './fieldExprs'
  import MiniGraph from './MiniGraph.svelte'
  import MathInput from './MathInput.svelte'
  import LimitLesson from './LimitLesson.svelte'
  import MultiLimitPanel from './MultiLimitPanel.svelte'
  import { holdHeight } from './holdHeight'
  import PathCompare from './views/PathCompare.svelte'
  import { patchView } from './views/settings'
  import { keptLook, provideLooks } from './rowLooks.svelte'
  import { ownPathsDiffer, ownPathsDrawn } from './views/approachPaths'
  import VectorLimitPanel from './VectorLimitPanel.svelte'
  import PreimageLimitPanel from './PreimageLimitPanel.svelte'
  import DirectionalLesson from './DirectionalLesson.svelte'
  import ExactValue from './ExactValue.svelte'
  import ParamControl from './ParamControl.svelte'
  import RotationPanel from './RotationPanel.svelte'
  import type { FieldHost, ItemFieldHost } from './fieldExprs'
  import type { ViewPanelProps } from './views/panels'
  import type { SceneAction } from './views/scene'
  import OpenDefinition from './views/OpenDefinition.svelte'
  import OpenTerms from './views/OpenTerms.svelte'
  import LessonButton from './views/LessonButton.svelte'
  import { lessonOf } from './views/lessonRow'
  import PolynomialButton from './views/PolynomialButton.svelte'
  import { polynomialOf } from './views/polynomialRow'
  import MotionButton from './views/MotionButton.svelte'
  import { motionOf } from './views/motionRow'
  import { isOpenable } from './views/openedRow'
  import ViewNotes from './views/ViewNotes.svelte'
  import { isKernelRow, kernelShown, kernelToggle } from './views/kernelRow'
  import HistoriesToggle from './views/HistoriesToggle.svelte'
  import PairChoice from './views/PairChoice.svelte'
  import { readAsInterval, readsAsPair, rowText, unitDirection, usesDirection } from './views/lineMark'
  import ViewAbove from './views/ViewAbove.svelte'
  import ViewPanel from './views/ViewPanel.svelte'
  import ViewSettings from './views/ViewSettings.svelte'
  import SightSettings from './views/SightSettings.svelte'
  import { hasSight, SIGHTS, sightName, sightOf } from './sight'
  import SurfaceAreaSettings from './views/SurfaceAreaSettings.svelte'
  import SequenceTable from './SequenceTable.svelte'
  import { readAsComplex } from './views/complexSet'
  import { addButtons, coordName, missingParams, neededDims, prettyName, readAsUnused } from './params'
  import { missingOf } from './evalExpr'
  import { rowTrouble } from './rowTrouble'
  import { rangeLabel, splitDefinitions, usesCommonLog, type RangeSlider } from './abbrevRows'
  import { prettyCoordName } from './coords'
  import { hiddenColorOf, hiddenViewText, shownAs } from './hiddenView'
  import { MOST_AXES } from './manyAxes'
  import { blendOf, liftable, CUT_DEPTH, DEFAULT_HIDDEN, GLOBAL_GROUP, volumeLookOf, type VolumeLook, hiddenOf, OWN_GROUP, RIEMANN_SHEETS_DEFAULT, RIEMANN_SHEETS_MAX, type FieldOptions, type FtleOptions, type MultiplicityOptions, type RelationCounts, type ComplexMode, type CoordSystem, type CurvatureMode, type Domain, type DrawMode, type FractalOptions, type HiddenStyle, type Folder, type GridStyle, type HeightColor, type IntegralViewInfo, type LimitBehavior, type OdeBasin, type OdeSection, type PlotItem, type RenderMode, type RotationGroup, type ShownValue, type SliderStyle } from './types'
  import { limitSideShown } from './limitExact'
  import { topologyText } from './topologyText'
  import { fibreText, multiplicityText } from './multiplicityText'
  import { branchText } from './branchText'
  import { convexText, CONVEX_MS } from './relationText'
  import { relationText, GRADE, RELATION_MS, type RelationPart } from './relationText'
  import { classPaintHint, classText, readClassInfo } from './classText'
  import { dimensionText } from './dimensionText'
  import { riemannLines, riemannRows, riemannSummary } from './riemannText'
  import { regionSum } from './views/riemannRows'
  import { accumulationText, isSetRow, setText, PROBE_METRICS } from './setText'
  import { CLASS_COLORS, OTHER_COLOR } from './rasterColor'
  import ZoomTarget from './ZoomTarget.svelte'
  import { FRACTAL_RADIUS_SMOOTH, IFS_WARN_POINTS, ITERATE_WARN_POINTS, defaultIterateBox, fractalLook, fractalRadius, iterateBox, iterateGrid, iterateT } from './fractalStyle'
  import FractalPaint from './FractalPaint.svelte'
  import DePaint from './DePaint.svelte'
  import { isGraphSurface } from './lift'
  import PaletteStrip from './PaletteStrip.svelte'
  import ValueBar from './ValueBar.svelte'
  import ValueColors from './ValueColors.svelte'
  import { tilingLook } from './tilingMaterial'
  import { complexEvalSource, hasNonReal } from './complexEval'
  import ComplexStrip from './ComplexStrip.svelte'
  import ViewStrip from './ViewStrip.svelte'
  import { fieldLook, hiddenChoice, hiddenPatch, paintsValues, solvedFor, viewGroup, type ViewGroup } from './viewChoices'
  import { tubeRow, withZeros, zeroView, zerosOf, zerosPatch } from './views/zerosRow'
  import MultiStrip from './MultiStrip.svelte'
  import { multiSourceOf, type MultiChoice } from './multiRow'
  import { complexSourceOf, viewOf, type ComplexView } from './complexRow'
  import { directionalNotes, formatNumber, valueText } from './valueText'
  import { complexText } from './contourView'
  import { hintLines } from './convergenceText'
  import SliceGraph from './SliceGraph.svelte'
  import type { SliceAreaData } from './sliceArea'
  import type { PaneFieldsView, PanePlaceView } from './paramPane'
  import { BANDS_DEFAULT } from './bands'
  import { STORY_SPEEDS } from './integralStory'
  import { chainGhosts, conditionGhosts, edgeValueGhosts, exteriorGhosts, spaceGhosts, kindGhosts, kindText, groupGhosts, truthGhosts } from './kindReserve'
  import { steadyHeight } from './steadyHeight'
  import { exactGhosts, keepTallest, nextExactReserve, nextValueReserve, type ExactReserve, type ShownText, type ValueReserve } from './exactReserve'
  import { pointKind } from './dotRuns'

  interface Props {
    item: PlotItem
    draft: boolean
    onToggleSequenceTable: () => void
    index: number
    /** 表示範囲（格子線の間隔の選択肢を決めるのに使う） */
    domain: Domain
    /** 画面の横・奥・縦の軸に表示している座標の名前（ふつうは x, y, z） */
    axisNames: string[]
    /** 式（LaTeX）が書き換えられたとき */
    onInput: (latex: string) => void
    /** 名前で書いた積分の範囲（∬_D の D → 範囲の LaTeX）。全部の式で共通 */
    regions: Record<string, string>
    /** シートの行で定義した集合（範囲の名前 → 集合の LaTeX）。欄が空のこの名前は、欄を隠す（AB4） */
    sheetSets?: Record<string, string>
    /** 別の行で C(t) = … と決めた経路の名前（範囲の欄が空なら、欄を出さない） */
    pathNames?: Set<string>
    /** 範囲の欄が書き換えられたとき */
    onRegion: (name: string, latex: string) => void
    /** グラフに描いている範囲 → 色と、描けないときの説明 */
    regionViews: Record<string, { color: string; error?: string }>
    /** 範囲の欄の「表示」ボタン（描く・消すを切り替える） */
    onRegionShow: (name: string) => void
    /** 範囲の欄で「向きを逆にする」を入れた範囲の名前（文書 11 の BD6） */
    reversedRegions?: string[]
    /** 範囲の欄の「逆向き」のチェックが切り替えられたとき */
    onRegionReverse?: (name: string, on: boolean) => void
    /**
     * 定理の相手側（文書 11 の BD7・D9）: 定理の名前・相手側の積分の LaTeX・その値・式の最初の積分の値・誤り。
     * stale はスライダーを動かしている間（薄く出す）
     */
    partner?: { name: string; latex: string; value?: number; own?: number; error?: string; stale: boolean }
    /** 定理の相手側の「行に追加」 */
    onAddPartner?: () => void
    /** 近似の和を、分割・代表点・リーマン和の 3 行にして足す（文書 28） */
    onRiemannRows?: () => void
    /** 領域・曲線・曲面の上の積分を、分割・代表点・和の行にする（文書 28 の RL9） */
    onRegionSum?: () => void
    /** その知らせ（長方形で囲んだ・できない理由。無ければ空） */
    sumNote?: string
    /** 積分の図の、境界・縁の向きの矢印を出す・消す（BD7 の D10） */
    onIntegralArrows?: (on: boolean) => void
    /** この式の積分を描いていれば、その色・説明・誤り（描いていなければ undefined） */
    integralView?: IntegralViewInfo
    /** 「積分を描く」ボタン（描く・消すを切り替える） */
    onIntegralShow: () => void
    /** 積分の図の進み具合（0〜1）を変えた */
    onIntegralProgress: (v: number) => void
    /** 進み具合の再生・停止 */
    onIntegralPlay: () => void
    /** 累積関数の図の x₀ を変えた（#167） */
    onAccumAt?: (v: number) => void
    /** 線積分の図を、図形（幕。false）と値の色で塗った曲線（true）とで切り替える */
    onIntegralColor?: (on: boolean) => void
    /** 値の色で塗った積分の図の色の段（IV2）を変える（およその段の数。無ければなめらか） */
    onIntegralBands?: (n: number | undefined) => void
    /** 行の色の段（IV2。⚙ の「色の段」）を変える（およその段の数。無ければなめらか） */
    onBands?: (n: number | undefined) => void
    /** 値で塗る図の配色（無ければ、はじめの色） */
    onValueColors?: (c: PlotItem['valueColors']) => void
    /** 値の格子の描き方（切り欠き・霧）と、切り口の深さ */
    onVolumeLook?: (look: VolumeLook) => void
    /** 図で押した点の値（色の帯に印を出す） */
    valueAt?: number | null
    onCutDepth?: (v: number) => void
    /** 定積分の近似（リーマン和など）の方法と分割数を変えた（方法が null なら近似を消す） */
    onRiemann?: (method: RiemannMethod | null, n: number) => void
    /** 図・途中の値・近似を当てる積分を選んだ（0 から数えた番号。#198） */
    onIntegralTarget?: (k: number) => void
    /** パラメータの行: 条件の行があるとき、スライダーの範囲の点ごとに、その値にできるか */
    paramAllowed?: boolean[]
    onColor: (color: string) => void
    onGrid: (grid: GridStyle) => void
    onOpacity: (opacity: number) => void
    /** 曲面の裏側の色（undefined で、表の色を暗くした色に戻す） */
    onBackColor?: (color: string | undefined) => void
    /** 値の塗りの色の範囲を手で決める（undefined なら計算エンジンの範囲に戻す。文書 10 の 2.6） */
    onPaintRange?: (range: [number, number] | undefined) => void
    /** 断面の積分のグラフ（文書 10 の SL6）の ⚙ の入・切の今の値（対象の行で、2D 表示のときだけ。それ以外は undefined で欄を出さない） */
    sliceGraphAvailable?: boolean
    onSliceGraph?: (on: boolean) => void
    /** 断面の積分のグラフに出すもの（出さないなら undefined） */
    sliceGraph?: { data: SliceAreaData | null; stage: number; error?: string; range: [number, number]; pos: number; name: string; what: string }
    /** グラフを押した位置へ断面を動かす */
    onSlicePos?: (c: number) => void
    onComplexMode: (mode: ComplexMode) => void
    /** 表示していない座標の見せ方を変えたとき（変えた所だけ） */
    onHidden: (patch: Partial<HiddenStyle>) => void
    /** 座標を複素数にする・やめる */
    onComplexCoords: (on: boolean) => void
    /** 複素数の解の射影（等式の行。lib/complexShadow.ts）を出す・消す */
    onComplexShadow?: (on: boolean) => void
    /** 次元の設定の断面の値（座標の番号順）と、スライダーの範囲 */
    globalSlice: number[]
    /** 次元の設定で「範囲」にしている（範囲で重ねる）座標の番号 */
    rangedCoords: number[]
    sliceMin: number
    sliceMax: number
    /** この式だけの断面の値を決める（null なら全体の値に戻す） */
    onSlice: (name: string, value: number | null) => void
    onWalls: (on: boolean) => void
    /** ブール代数（論理回路の記法）として読むか（文書 9 の BL1） */
    onBoolean?: (on: boolean) => void
    /** ほかの行と 1 つの図に合わせられない理由・合わせる案内（jointRows.ts） */
    jointHint?: string
    jointOffer?: { label: string; joined: boolean }
    onJoint?: () => void
    /** 案内のボタンで読みの変わる行（押しても、下の行・ボタンが動かないように、説明の高さを保つ） */
    jointRow?: boolean
    /** 式の中の実数を複素数として評価するか（#135） */
    onComplexEval?: (on: boolean) => void
    /** z を複素数 x + iy として読むか（文書 6 の Z6） */
    onComplexZ?: (on: boolean) => void
    /** 多変数関数の定義の行の見方（multiRow.ts） */
    multiView?: {
      levels: { c: number; lo: number; hi: number }[]
      range: readonly [number, number]
      /** 表示の次元 */
      dims: number
      onChoose: (choice: MultiChoice | null) => void
      onLevel: (part: number, v: number) => void
      onAt: (k: number, v: number) => void
      open: boolean
      onOpen: () => void
    }
    /** 射影と断面の並べ見（ShadowCard.svelte）が開いているか・開け閉め */
    shadowOpen?: boolean
    onShadow?: () => void
    /** 写像の行の、定義域に描いた線の像の札（lineImage.ts）が開いているか・開け閉め */
    linesOpen?: boolean
    onLines?: () => void
    /** 式の下のスライダーで、隠れた座標の値を変えたとき（座標の番号） */
    onCut?: (k: number, v: number) => void
    /** 隠れた座標を自動で動かす・0 に戻す（式の下の帯） */
    playingCuts?: readonly number[]
    onPlayCut?: (k: number) => void
    onHomeCut?: (k: number) => void
    cutRange?: readonly [number, number]
    /** 式の下の欄で、隠れた座標の動かす範囲を決めたとき（null なら止める） */
    onSpan?: (k: number, span: readonly [number, number] | null) => void
    /** 行の「ℂ」（complexRow.ts） */
    onComplexRow?: (on: boolean) => void
    onComplexView?: (view: ComplexView) => void
    /** 一覧に z ∈ ℂ の行がある */
    complexHint?: boolean
    /** 複素数の行で押した点の値 */
    complexReadout?: string
    /** ベクトル場の矢印の数・長さをそろえるか */
    onField?: (patch: FieldOptions) => void
    /** 常微分方程式の初期値の欄を変えた（成分の番号と LaTeX） */
    /** 初期値・初期時刻の欄に出す値（別の行に書いた条件を重ねたもの。文書 33 の TI7） */
    odeFields?: PlotItem['ode']
    onOdeInit?: (k: number, latex: string) => void
    /** 常微分方程式の初期時刻の欄を変えた（LaTeX。空なら 0。#131） */
    onOdeStart?: (latex: string) => void
    /** 2D 表示か（矢印の数の既定が変わる） */
    flatView?: boolean
    onSetFlat?: (flat: boolean) => void
    /**
     * 点の行の ⚙「この点で小窓を動かす」（文書 18 の PP1。動かせる点の行と、入れている行だけ）。note は下の 1 行（今の様子・作れない理由）。
     * 入れていて動かせる点なら、表示範囲の欄（range。空の所は home を薄く出す）・欄の下の 1 行（rangeNote）・大きさ（size。狭い画面はどれも 160 × 120）も（PP3）
     */
    paneOption?: { on: boolean; note: string } & Partial<PaneFieldsView>
    onPane?: (on: boolean) => void
    /** 小窓の表示範囲の欄（k: 0 横の最小・1 横の最大・2 縦の最小・3 縦の最大）・大きさを変えた（PP3） */
    onPaneRange?: (k: number, text: string) => void
    onPaneSize?: (size: 's' | 'm' | 'l') => void
    /** この行の「出す場所」（選んだもの）と今の場所の理由の 1 行（文書 18 の D2）。点の行が無い小窓では、範囲・大きさの欄も（文書 25 の FV14a） */
    panePlace?: PanePlaceView
    onPlace?: (place: 'pane' | 'main' | undefined) => void
    /** 媒介変数が4つ以上の図形の、面を描く所の分割数を変えたとき */
    onLayers: (layers: number) => void
    /** 媒介変数が3つ以上の図形の描き方（⚙ の「描き方」。標本の面・辺だけ・外側の境界）を変えたとき */
    onDrawMode: (mode: DrawMode) => void
    /** 描画の方法を変えたとき（計画 12 章の G7） */
    onRender: (mode: RenderMode) => void
    /** 曲率の色分けを変えたとき（計画 N2。undefined はしない） */
    onCurvature?: (mode: CurvatureMode | undefined) => void
    /** 測地線の欄を変えたとき（計画 N3。undefined は描かない） */
    onGeodesic?: (g: PlotItem['geodesic']) => void
    /** 位相を調べる・やめるとき（文書 1 の U0） */
    onTopology?: (on: boolean) => void
    /** 次元を測る・やめるとき（文書 3 の I4） */
    onDimension?: (on: boolean) => void
    /** 2D 表示の結び目の図を描く・やめる（文書 1 の U4） */
    onKnotDiagram?: (on: boolean) => void
    /** 複素数の色分けの陽関数を、全部の枝をつなげて描く・やめる（リーマン面。文書 1 の R2） */
    onRiemannSurface?: (on: boolean) => void
    /** リーマン面の打ち切りの枚数（D2。1〜9） */
    onRiemannSheets?: (n: number) => void
    /** 方向微分の学習表示を入れる・やめるとき（文書 2 の W2） */
    onDirectionalLesson?: (on: boolean) => void
    /** 学習表示の向き θ を変えたとき（計算し直さない） */
    onLessonTheta?: (theta: number) => void
    /** 2D の領域の内部・境界・外部を塗り分ける・やめるとき（文書 11 の PT0） */
    onSetPaint?: (on: boolean) => void
    /** 点を調べる・やめる、欄を変えたとき（文書 11 の PT1） */
    onSetProbe?: (p: PlotItem['setProbe']) => void
    /** 連結成分を数える・やめるとき（文書 11 の PT2） */
    onSetComponents?: (on: boolean) => void
    /** 像集合の重なりの回数の色分けを変えたとき（文書 13 の MP0。null は既定 = 自動・向きなし） */
    onMultiplicity?: (patch: MultiplicityOptions | null) => void
    /** 逆関数の枝を入れる・切るとき（文書 13 の MP1） */
    onInverseBranches?: (on: boolean) => void
    /** 凸か調べるを入れる・切るとき（文書 13 の PO1） */
    onConvex?: (on: boolean) => void
    /** 情報の行の「凸でない ✗」を押したとき（反例の弦の印を出す・もう一度押すと消す。文書 13 の PO1） */
    onConvexWitness?: () => void
    /** 関係の判定の ⚙ を変えたとき（文書 13 の RL7。undefined は自動） */
    onRelationJudge?: (judge: 'on' | 'off' | undefined) => void
    /** 情報の行の ✗ の語を押したとき（その性質の反例の印を出す・もう一度押すと消す。文書 13 の D6） */
    onRelationWitness?: (k: number) => void
    /** 有限集合の関係の見せ方を変えたとき（文書 13 の FN1。undefined は格子の点） */
    onRelationView?: (view: 'digraph' | 'closure' | 'hasse' | 'arrows' | undefined) => void
    /** 同値類の行の「類ごとに塗る」を入れる・切るとき（文書 13 の QT0） */
    onClassPaint?: (on: boolean) => void
    /** 「写像か」の ⚙ を変えたとき（文書 13 の RL8。undefined は自動） */
    onRelationCounts?: (counts: RelationCounts | undefined) => void
    /** 点の列の項の数を変えたとき（文書 11 の PT3。無しは既定の 2,000） */
    onSetTerms?: (n: number | undefined) => void
    /** 辺の貼り合わせの行で、標準の形を描くか */
    onSurfaceModel?: (on: boolean) => void
    /** 極小曲面の格子を極にする・長方形に戻すとき（文書 4 の J0） */
    onWeierstrassPolar?: (on: boolean) => void
    onEpicyclesByK?: (on: boolean) => void
    /** 脱出時間の図の設定を変えたとき（文書 3 の F2・D3。脱出半径は計算し直し、色の 3 つは見た目だけ） */
    onFractal?: (patch: FractalOptions) => void
    /** 拡大の再生（文書 3 の K4）を今の画面の中心と幅で作る（スライダー d が無ければ足す） */
    onZoomHere?: (coords?: [string, string]) => void
    onZoomPick?: () => void
    onZoomSettings?: () => void
    /** この行の条件を表示範囲の形にする（条件・陰関数の行だけ） */
    onAsRange?: () => void
    zoomPicking?: boolean
    /** 点の群を動かす見せ方（文書 3 の F5）の回数 t を変えたとき（計算し直さない） */
    onIterateT?: (t: number) => void
    /** 回数 t の再生・停止 */
    onPlayIterate?: () => void
    /** 回数 t を再生中か */
    playingIterate?: boolean
    /** IFS のカオス・ゲームの点の数を変える（文書 3 の I1） */
    onIfsPoints?: (n: number) => void
    /** 双曲平面の模型を変える（文書 3 の Y0・D10。'upper' なら上半平面、undefined なら円板） */
    onHyperbolicModel?: (model: 'upper' | undefined) => void
    /** 軌跡の行（文書 6 の L2）: 残像を残すか・作図の線を描くか・残像を消す */
    onLocusTrail?: (on: boolean) => void
    onLocusConstruction?: (on: boolean) => void
    onClearLocusTrail?: () => void
    /** 軌跡の行（文書 6 の L4）: 方程式を求めるか */
    onLocusEquation?: (on: boolean) => void
    /** 常微分方程式のポアンカレ断面の設定を変えた（文書 4 の B6。null なら断面をやめる） */
    onSection?: (patch: Partial<OdeSection> | null) => void
    /** 常微分方程式の吸引域の設定を変えた（文書 4 の B5。null なら描かない） */
    onBasin?: (patch: Partial<OdeBasin> | null) => void
    /** FTLE の設定を変えた（文書 4 の B4。null なら描かない） */
    onFtle?: (patch: FtleOptions | null) => void
    /** 点のかたまりを流した割合（0〜1）を変えた（計算し直さない） */
    onBlobFrame?: (s: number) => void
    /** 周転円の行の「✎ なぞって描く」（文書 4 の E2）。押すたびに、描く状態を始める・やめる */
    onFreehand?: () => void
    /** なぞって描く状態か */
    drawing?: boolean
    /** 写像の行の格子（極・本数）を変えたとき（文書 4 の C0） */
    onConformalGrid?: (patch: { polar?: boolean; lines?: number }) => void
    /** 写像の行の移行 s を変えたとき（計算し直さない） */
    onConformalMorph?: (s: number) => void
    /** 写像の行の移行の再生・停止 */
    onPlayConformal?: () => void
    /** 写像の行の移行を再生中か */
    playingConformal?: boolean
    /** 座標を使う入れ子の … の段 m を変えたとき（文書 19 の D13。undefined なら極限） */
    onNestStage?: (m: number | undefined) => void
    /** 段 m を 1 つずつ増やす再生・停止 */
    onPlayNestStage?: () => void
    /** 段 m を再生中か */
    playingNestStage?: boolean
    /** 線形写像の行（文書 14 の LX1）の移行 s を変えたとき（計算し直さない） */
    onLinearMorph?: (s: number) => void
    /** 線形写像の行の移行の再生・停止 */
    onPlayLinear?: () => void
    /** 線形写像の行の移行を再生中か */
    playingLinear?: boolean
    /** 線形写像の行の部品のチェック（bits の役を出すか。計算し直さない） */
    onLinearHidden?: (bits: number, shown: boolean) => void
    /** 行列の定義の行（2×2）の「線形写像の図を追加」 */
    onLinearRow?: () => void
    /** 線形写像の行の ⚙「順に写す」（文書 14 の LX7。積・べきの因子ごとに段に分ける。頼み直す） */
    onLinearStaged?: (on: boolean) => void
    /** 線形写像の行の ⚙「動かし方」（文書 14 の LX9。計算し直さない） */
    onLinearPath?: (path: 'auto' | 'straight' | 'turn') => void
    /** 高さの色（文書 12 の IV3。⚙ の「高さの色」）を変える（無ければ今までの塗り方） */
    onHeightColor?: (hc: HeightColor | undefined) => void
    /** z = f の行の持ち上げ λ を変える（IV3。計算し直さない） */
    onLift?: (v: number) => void
    /** 平面へつぶす・元の高さへ戻す */
    onFlipLift?: () => void
    /** 持ち上げの再生・停止（z = f の行） */
    onPlayLift?: () => void
    /** 持ち上げを再生中か（z = f の行） */
    playingLift?: boolean
    /** 積分の図の持ち上げ λ を変える（IV3。計算し直さない） */
    onIntegralLift?: (v: number) => void
    /** 積分の図の持ち上げの再生・停止 */
    onIntegralLiftPlay?: () => void
    /** 線積分の幕を広げる割合 μ を変える（IV5。計算し直さない） */
    onIntegralUnroll?: (v: number) => void
    /** 幕を広げるの再生・停止 */
    onIntegralUnrollPlay?: () => void
    /** 面積分の曲面を (u, v) の長方形へ平らに広げる割合を変える（IV8） */
    onIntegralFlatten?: (v: number) => void
    /** 平らに広げるを 0 → 1 で再生する・止める（IV8） */
    onIntegralFlattenPlay?: () => void
    /** 面積分の曲面の色の種類を変える（f・面積の伸び J・f · J。IV8） */
    onIntegralValueKind?: (k: import('./latex').IntegralValueKind) => void
    /** 被積分関数の曲面の濃さを変える（IV6。計算し直さない） */
    onIntegralSurface?: (v: number) => void
    /** 通して再生の再生・停止（IV6） */
    onIntegralStory?: () => void
    /** 通して再生の速さ（IV6） */
    onIntegralStorySpeed?: (v: number) => void
    /** 次元を n にする（「次元を 5 にする」ボタン・成分を足したとき） */
    onSetDims: (n: number) => void
    /** 決めていない文字を座標にするボタンの字（App の asCoordinates。できなければ null）と、押したとき */
    asAxes?: string | null
    onAsAxes?: () => void
    /** 宣言の行: その宣言を使う等式の行を 1 つの連立にまとめるスイッチ（rowSystem.ts。at ≧ 0 なら、もうまとめた行がある） */
    system?: import('./rowSystem').RowSystem | null
    onSystem?: () => void
    onLineWidth: (width: number) => void
    onRange: (name: string, side: 0 | 1, value: string) => void
    /** 範囲の欄の名前（t・u・v）→ 行に書いた媒介変数の名前（theta・s）。後ろの括弧の範囲 `(s,t,st)\ (0\le s,t\le1)` で付け替えた名前（AB3） */
    rangeLabels?: Record<string, string>
    /** 範囲を別の行に書いた媒介変数（欄は出さず、説明に範囲を書く。lib/spanRows.ts） */
    rangesElsewhere?: string[]
    /** θ・φ を使うので自動で使っている座標系の名前（極座標など。使っていなければ undefined） */
    autoCoordName?: string
    /** 自動の座標系の角度と、その範囲（LaTeX） */
    autoAngles?: { name: string; range: [string, string] }[]
    onAngleRange?: (name: string, side: 0 | 1, value: string) => void
    onToggle: () => void
    onLimitSource: (visible: boolean) => void
    onLimitValue: (visible: boolean) => void
    onToggleSettings: () => void
    onToggleVertical: () => void
    onRemove: () => void
    onRegister: () => void
    /** 式を複製して、すぐ下に置く */
    onDuplicate: () => void
    /** パラメータの値を変えたとき */
    onParam: (re: number, im: number) => void
    onSlider: (slider: SliderStyle) => void
    /** パラメータを再生中か（値を自動で動かしている） */
    paramPlaying: boolean
    onPlayParam: () => void
    /** 「a のスライダーを追加」を押したとき（条件の行の範囲つきなら range。Q2） */
    /** 多変数の極限の行: 傾きのスライダーと、その直線の経路を足す（views/PathCompare.svelte） */
    onSlope: () => void
    /** 下の行の公式の条件に使われている行か（文字の値が無くても、誤りではない） */
    premise?: boolean
    /** 条件の行のうち、単独では「どの値でも」の主張と読まれる行か（a⃗·b⃗=0。views/premiseRows.ts） */
    assumed?: boolean
    onAddSlider: (name: string, range?: RangeSlider, as?: 'slider') => void
    /** 「N 行に分ける」を押したとき（1 行に 2 つ以上の定義。Q1） */
    onSplitRow?: () => void
    /** 「明示の形に書き直す」・読み方の候補を押したとき（LaTeX。複数行は改行で区切る。文書 19 の D7・D6） */
    onRewriteEllipsis?: (latex: string) => void
    /** 臨界点の案内の候補を押したとき（初項の行に入れる。文書 3 の F7 の 3） */
    onCriticalStart?: (latex: string) => void
    /** 厳密値の「行に追加」を押したとき（計画 docs/plan-exact-core.md の D2） */
    onAddRow?: (latex: string, opts?: { boolean?: boolean }) => void
    /** 式の欄でエンターが押されたとき（この下に新しい式を足す） */
    onEnter: () => void
    /** 式の欄に入ったとき（2D でその行を選び、注目する点を出す。文書 15 の D18） */
    onFocusRow?: () => void
    /** 式の欄から出たとき（AB4: 打っている間は止めていた、シートの定義による範囲の欄の出し入れを反映する） */
    onBlurRow?: () => void
    /** 同じ名前の定義が上の行にあるとき、その名前と上の行の番号（0 から。文書 3 の Y3） */
    shadowedDef?: { name: string; row: number }
    /** 決まっていない名前が、誤りのあるほかの行の定義なら、わけの文と、先に決める名前（params.ts の waitsFor） */
    awaited?: { error: string; missing: string[] } | null
    /** 並べ替えのつまみをドラッグしたとき */
    onDrag: (phase: 'start' | 'move' | 'end', e: PointerEvent) => void
    /** 1 つ上・下へ動かす（つまみの Alt+↑↓・▤ の「上へ」「下へ」。#271） */
    onStep?: (dir: -1 | 1) => void
    /** ドラッグして動かしている最中か */
    dragging: boolean
    /** 回転: 次元と表示中の座標 */
    dims: number
    viewAxes: number[]
    /** 4D 以上の空間から見ているときの、その次元 */
    viewDims?: number
    /** 回転のグループの一覧と、この式の回転の番号（負ならこの式だけ、GLOBAL_GROUP なら全体） */
    groups: RotationGroup[]
    groupId: number
    /** グループごとの式の数（選択肢に出す） */
    groupSizes: Record<number, number>
    /** この式を描くときの回転角・中心 */
    rotation: number[]
    center: number[]
    /** この式のグループで再生中の回転 */
    rotPlaying: number[]
    onRotate: (rotation: number[], center: number[]) => void
    onPlayRot: (k: number) => void
    trailEnabled: boolean
    onTrail: (enabled: boolean) => void
    onClearTrail: () => void
    /** 回転の再生を止める（リセットしたとき） */
    onStopRot: (ks: number[]) => void
    /** 回転の角・中心の欄に書いた式（文書 20 の PF1。App がこの式の回転の持ち主の鍵に直す） */
    rotFields?: FieldHost
    /** グループを変える（'new' ならこの式だけの新しいグループ） */
    onGroup: (gid: number | 'new') => void
    /** 座標系の一覧（計画 9 章） */
    coordSystems: CoordSystem[]
    /** この式の座標系を選ぶ（undefined なら直交座標、'new' なら球座標を作って選ぶ） */
    onCoord: (cid: number | 'new' | undefined) => void
    /** 座標系に選べる写像の行 z ↦ f(z)（文書 4 の C2。自分は除く） */
    mapRows?: { id: number; label: string; linear?: boolean }[]
    /** 写像の行を座標系に選んだ */
    onMapCoord?: (id: number) => void
    /** 座標系の設定を開く */
    onOpenCoord: () => void
    /** 設定の「回転」でグループを開く */
    onOpenRotation: () => void
    /** この行（行列の定義）を、座標系 T(q) = A q として使う */
    onMatrixCoord?: () => void
    /** フォルダの一覧と、この式をフォルダに入れる・出す（0 なら外へ、'new' なら新しいフォルダへ） */
    folders: Folder[]
    onFolder: (fid: number | 'new') => void
    /**
     * 数の欄にパラメータの式を書いた（latex）・数に戻した（null）（文書 20 の PF2。鍵は fieldExprs.ts の item の鍵）。
     * 式は App が今のスライダーの値で計算し、今の on… と同じ道で値を入れる（item.fieldExprs・item.fieldState）
     */
    onFieldExpr?: (key: string, latex: string | null) => void
    /** 欄の下の 1 行の「a のスライダーを追加」（inRow: 行の中の欄。行のすぐ上に足す。⚙ の欄は一覧の一番上） */
    onFieldAddSlider?: (name: string, inRow: boolean) => void
    /** 式ごとの欄の鍵を付け替える（配色の止まりを並べ直した・消したとき。前の鍵 → 新しい鍵、null は外す。文書 20 の PF3） */
    onFieldMove?: (moves: Record<string, string | null>) => void
    // ---- 分野ごとの見方（文書 25。views/） ----
    /** ⚙ の値（item.view）を書き換える（undefined は既定に戻す） */
    onView: ViewPanelProps['onView']
    /** 絵でなく数だけを頼む（音の標本など） */
    onAskView: ViewPanelProps['ask']
    /** 式の下の ▶ のコマを選ぶ */
    onViewFrame: (k: number) => void
    /** 音の鳴っている所（横の座標。止まったら null）を、図の上に出す */
    onViewCursor?: (x: number | null) => void
    /** 計算エンジンが付けた、式の下のボタンを押した */
    onSceneAction: (a: SceneAction) => void
    /** 短い名前の命令のある行の「定義を開く」・「元に戻す」（文書 33 の TS7）。命令の無い行では undefined */
    onOpenDefinition?: () => void
    /** 図をたたいて点を足せる表示か・今この行に足している間か・⚙「点を足す」を押した */
    pointsAddable: boolean
    addingPoints: boolean
    onAddPoints: () => void
  }
  let {
    item,
    draft,
    onToggleSequenceTable,
    index,
    domain,
    axisNames,
    onInput,
    regions,
    sheetSets = {},
    pathNames = new Set(),
    onRegion,
    regionViews,
    onRegionShow,
    reversedRegions = [],
    onRegionReverse,
    partner,
    onAddPartner,
    onRiemannRows,
    onRegionSum,
    sumNote = '',
    onIntegralArrows,
    integralView,
    onIntegralShow,
    onIntegralProgress,
    onIntegralPlay,
    onAccumAt,
    onIntegralColor,
    onIntegralBands,
    onBands,
    onValueColors,
    onVolumeLook,
    valueAt = null,
    onCutDepth,
    onRiemann,
    onIntegralTarget,
    paramAllowed,
    onColor,
    onGrid,
    onOpacity,
    onBackColor,
    onPaintRange,
    sliceGraphAvailable,
    onSliceGraph,
    sliceGraph,
    onSlicePos,
    onComplexMode,
    onHidden,
    onComplexCoords,
    onComplexShadow,
    globalSlice,
    rangedCoords,
    sliceMin,
    sliceMax,
    onSlice,
    onWalls,
    onBoolean,
    jointHint,
    jointOffer,
    onJoint,
    jointRow = false,
    onComplexEval,
    onComplexZ,
    multiView,
    shadowOpen = false,
    onShadow,
    linesOpen = false,
    onLines,
    onCut,
    playingCuts,
    onPlayCut,
    onHomeCut,
    cutRange = [-5, 5],
    onSpan,
    onComplexRow,
    onComplexView,
    complexHint = false,
    complexReadout = '',
    onField,
    odeFields,
    onOdeInit,
    onOdeStart,
    flatView = false,
    onSetFlat,
    paneOption,
    onPane,
    onPaneRange,
    onPaneSize,
    panePlace,
    onPlace,
    onLayers,
    onDrawMode,
    onRender,
    onCurvature,
    onGeodesic,
    onTopology,
    onDimension,
    onKnotDiagram,
    onRiemannSurface,
    onRiemannSheets,
    onDirectionalLesson,
    onLessonTheta,
    onSetPaint,
    onSetProbe,
    onSetComponents,
    onMultiplicity,
    onInverseBranches,
    onConvex,
    onConvexWitness,
    onRelationJudge,
    onRelationWitness,
    onRelationView,
    onClassPaint,
    onRelationCounts,
    onSetTerms,
    onSurfaceModel,
    onWeierstrassPolar,
    onEpicyclesByK,
    onFractal,
    onZoomHere,
    onZoomPick,
    onZoomSettings,
    onAsRange,
    zoomPicking = false,
    onIterateT,
    onPlayIterate,
    playingIterate = false,
    onIfsPoints,
    onHyperbolicModel,
    onLocusTrail,
    onLocusConstruction,
    onClearLocusTrail,
    onLocusEquation,
    onSection,
    onBasin,
    onFtle,
    onBlobFrame,
    onFreehand,
    drawing = false,
    onConformalGrid,
    onConformalMorph,
    onPlayConformal,
    playingConformal = false,
    onNestStage,
    onPlayNestStage,
    playingNestStage = false,
    onLinearMorph,
    onPlayLinear,
    playingLinear = false,
    onLinearHidden,
    onLinearRow,
    onLinearStaged,
    onLinearPath,
    onHeightColor,
    onLift,
    onFlipLift,
    onPlayLift,
    playingLift = false,
    onIntegralLift,
    onIntegralLiftPlay,
    onIntegralUnroll,
    onIntegralUnrollPlay,
    onIntegralFlatten,
    onIntegralFlattenPlay,
    onIntegralValueKind,
    onIntegralSurface,
    onIntegralStory,
    onIntegralStorySpeed,
    onSetDims,
    asAxes = null,
    system = null,
    onSystem,
    onAsAxes,
    onLineWidth,
    onRange,
    rangeLabels,
    rangesElsewhere = [],
    autoCoordName,
    autoAngles = [],
    onAngleRange,
    onToggle,
    onLimitSource,
    onLimitValue,
    onToggleSettings,
    onToggleVertical,
    onRemove,
    onRegister,
    onDuplicate,
    onParam,
    onSlider,
    paramPlaying,
    onPlayParam,
    onSlope,
    premise = false,
    assumed = false,
    onAddSlider,
    onSplitRow,
    onRewriteEllipsis,
    onCriticalStart,
    onAddRow,
    onEnter,
    onFocusRow,
    onBlurRow,
    onDrag,
    onStep,
    shadowedDef,
    awaited = null,
    dragging,
    dims,
    viewAxes,
    viewDims,
    groups,
    groupId,
    groupSizes,
    rotation,
    center,
    rotPlaying,
    onRotate,
    onPlayRot,
    trailEnabled,
    onTrail,
    onClearTrail,
    onStopRot,
    rotFields,
    onGroup,
    coordSystems,
    onCoord,
    mapRows = [],
    onMapCoord,
    onOpenCoord,
    onOpenRotation,
    onMatrixCoord,
    folders,
    onFolder,
    onFieldExpr,
    onFieldAddSlider,
    onFieldMove,
    onView,
    onAskView,
    onViewFrame,
    onViewCursor,
    onSceneAction,
    onOpenDefinition,
    pointsAddable,
    addingPoints,
    onAddPoints,
  }: Props = $props()

  // 式の下の欄（学習表示・一覧の開閉・値の桁など）の見た目は、行と一緒に保存する（rowLook.ts）
  provideLooks({ get: () => item.looks, put: (key, v) => (item.looks = patchView(item.looks, { [key]: v })) })

  // ---- 数の欄に書いた式（文書 20 の PF2） ----
  /** 欄 key が式で決めているか（その欄の range・▶ を止める。D4） */
  const bound = (key: string) => item.fieldExprs?.[key] !== undefined
  /** 欄が式の間の range・▶ の説明 */
  const BOUND_TITLE = '欄に式を書いています（欄に数を書くと式が外れます）'
  /** EditableValue に渡す、式の欄の props（決まりの表の鍵・式・式を書いた／外した・App が計算した結果） */
  function fieldProps(key: string) {
    return {
      field: key,
      fieldScope: 'item' as const,
      expr: item.fieldExprs?.[key],
      onExpr: onFieldExpr ? (l: string | null) => onFieldExpr(key, l) : undefined,
      exprState: item.fieldState?.[key],
    }
  }
  /** 式の ⚙ の中の部品（色・面の塗り方・配色の帯）に渡す欄の持ち主（PF3） */
  const itemFields: ItemFieldHost = { props: fieldProps, move: (m) => onFieldMove?.(m) }
  /** 欄の下の 1 行に出す、式で決めている欄（place の所の分） */
  function fieldLines(place: ReturnType<typeof itemFieldPlace>, only?: (key: string) => boolean) {
    return Object.keys(item.fieldExprs ?? {}).filter((k) => itemFieldPlace(k) === place && (!only || only(k)))
  }
  /** 格子線の方向の名前（⚙ の欄と同じ: x・y・z は画面の軸の名前、u・v・w は媒介変数の名前） */
  function gridAxisName(a: string): string {
    const k = ['x', 'y', 'z'].indexOf(a)
    if (k >= 0) return prettyName(axisNames[k])
    const j = ['u', 'v', 'w'].indexOf(a)
    return prettyName(j >= 0 ? (item.params[j] ?? a) : a)
  }

  /** フォルダを選ぶ欄を開いているか */
  let choosingFolder = $state(false)
  /** 値の桁: 0 は 10 桁、1 は 17 桁、2 は 50 桁（値を押すと切り替わる。文書 2 の V1、50 桁は文書 7 の D9。
   *  厳密値が見つからず、元の問題の高い精度の数値があるときだけ 50 桁まで） */
  const valueLook = keptLook('digits', 0)
  const valueLevel = $derived(valueLook.value)
  const valueDigits = $derived(item.exact?.kind === 'notFound' && (!item.value || item.value.shape === 'scalar') ? (item.exact.digits ?? '') : '')
  /** 今の道（f64）の値が無い行（極限の収束を f64 で確かめられないなど）で、元の問題の高い精度の数値があれば、その値を値の行に出す */
  const hiValue = $derived.by((): ShownValue | undefined => {
    const e = item.exact
    if (item.value || e?.kind !== 'notFound' || !e.digits || !e.approx) return undefined
    return { shape: 'scalar', items: [[{ re: e.approx[0], im: e.approx[1] }]], total: 1, numeric: true }
  })
  /** 値を長押し（0.5 秒）するとコピーする。押し終わったときに長押しだったら、桁の切り替えはしない */
  let valueTimer: ReturnType<typeof setTimeout> | undefined
  let valueHeld = false
  let valueCopied = $state(false)

  /** 分類の色（sRGB の 0〜1）を CSS の色に（連結成分の色の見本。PT2） */
  const rgbCss = (c: [number, number, number]) => `rgb(${c.map((v) => Math.round(v * 255)).join(' ')})`
  /** 「内部（成分ごとの色）」の見本: 初めの 3 色を並べる */
  const componentGradient = `linear-gradient(90deg, ${CLASS_COLORS.slice(0, 3).map(rgbCss).join(', ')})`

  function valuePressStart(text: string) {
    valueHeld = false
    clearTimeout(valueTimer)
    valueTimer = setTimeout(() => {
      valueHeld = true
      void navigator.clipboard?.writeText(text).then(
        () => {
          valueCopied = true
          setTimeout(() => (valueCopied = false), 1200)
        },
        () => {},
      )
    }, 500)
  }
  function valuePressEnd() {
    clearTimeout(valueTimer)
  }
  function valueToggle() {
    if (valueHeld) {
      valueHeld = false
      return
    }
    valueLook.value = valueLevel >= (valueDigits ? 2 : 1) ? 0 : valueLevel + 1
  }


  /**
   * 未定義の文字を使っていてエラーになっているなら、その文字の全部（スライダーを追加できる。計算担当が返した一覧は、
   * 誤りの文の最初の名前と合うときだけ使う。BF23）と、その追加のボタン
   * （スライダーの名前はまとめて 1 つ、関数の呼び出しの形 f(…) は「f(x) の定義を追加」）
   */
  const missingAll = $derived(awaited?.missing ?? missingParams(item.error, (first) => (item.missing?.[0] === first ? item.missing : [first])))
  /** 下の行の条件として使われている行の、この行だけでは計算できないという誤りは、誤りにしない（α+β=3・A⊂B・A は閉集合・m\ddot x=-kx・E=\frac12m\dot x^2+…） */
  const waiting = $derived(premise && (missingAll.length > 0 || !!item.error))
  const missingButtons = $derived(addButtons(missingAll, item.latex))
  /** 式の下に出す誤りの文（直し方を添えたもの。もとの文は item.error のまま）。打っている途中の行は quiet で、誤りの色にしない */
  const trouble = $derived(item.error ? rowTrouble(item.error, item.latex, missingAll) : null)
  /** 組の行で使えない座標の名前（x）を、使っていない媒介変数（v）と読み替えるボタン（文書 21 の RD10） */
  const readAs = $derived.by(() => {
    if (!item.error) return null
    try {
      return readAsUnused(item.error, item.latex, rowText(item.latex, item.view))
    } catch {
      return null
    }
  })
  /** 名前が z・w・ζ の集合で ℂ を書いていない行を、複素数の集合に書き換えるボタン（文書 26 の SN19） */
  const asComplex = $derived(item.param || item.boolean ? null : readAsComplex(item.latex))
  /** 名前を全部足す。どれも行のすぐ上に足す（足した行の下に行がずれる）ので、前の名前から足すと、上から書いた順に並ぶ */
  function addAll(names: string[], as?: 'slider') {
    for (const n of names) onAddSlider(n, undefined, as)
  }
  const hasSequenceTable = $derived(item.visible && !item.error && !item.param && !!item.def && /（数列の(?:点|軌道)/.test(item.kind ?? ''))
  /**
   * 積分の範囲の欄・積分の図にだけ出ている、未定義の文字（式そのものは、積分の図を出すと非表示になって計算し直さないことがある）。
   * 式のエラーで出しているときは出さない
   */
  const auxMissing = $derived.by(() => {
    if (missingAll.length) return []
    const errors = [integralView?.error, integralView?.valueError, ...[...regionNames, ...inlineNames].map((n) => regionViews[n]?.error)]
    return [...new Set(errors.flatMap((e) => missingOf(e)))]
  })
  /** 1 行に 2 つ以上の定義を書いて誤りになっているなら、分けた行（「N 行に分ける」のボタンを出す。Q1） */
  const splitLines = $derived(item.error ? (splitDefinitions(item.latex)?.lines ?? null) : null)
  /** 条件の行の、範囲つきで足すスライダー（Q2）と、ボタンに書く範囲 */
  const rangeSliders = $derived(item.error ? (item.rangeSliders ?? null) : null)
  const sliderRangeText = $derived(rangeSliders ? rangeLabel(rangeSliders, rangeSliders.some((s) => s.step === 1)) : '')
  /** 論理式らしい行で、まだブール代数として読んでいない（RD12） */
  const logicHint = $derived(!item.boolean && !item.param && offersLogic(item.latex, item.kind, item.error))
  /** 底を書かない log（底 10）を使っている（説明に底を出す。Q6） */
  const logHint = $derived(!item.error && usesCommonLog(item.latex))
  /** 次元が足りなくてエラーになっているか、説明に次元を上げる案内があるなら（成分 4 つの集合。文書 26 の SN21）、必要な次元（その次元にするボタンを出す） */
  const moreDims = $derived(neededDims(item.error ?? item.info))
  /** 次元の上限（SpacePanel と同じ） */
  const MAX_DIMS = 10
  /** 下の行の条件に使われている行（ω³ = 1 など）の説明と、その代わりに出さない真偽（ほかの条件だけで調べた答え） */
  const PREMISE = '条件の行（下の行が、この条件のもとでの真偽を答えます）'
  const WAITING = /^(?:成り立たない（偽）。反例: [^·]*（条件 [^·]*）|(?:上の|条件の)[^·]*だけからは決まりません（[^·]*）|成り立たない（偽）(?:（上線[^）]*）)?(?= · |$))/
  /** 片側が数だけの条件 $\vec a\cdot\vec b=1$ の、上の行だけを条件にした反例。a·b = 2 の点も入るので、終わりの「 · 32 ms」まで */
  const WAITING_VALUE = /^(?:成り立たない（偽）。上の[^。]*条件にすると、反例があります|いつも成り立つ式ではありません（文字を決める条件の式と読みました）。成り立たない例): .*?(?= · \d+ ms|$)/
  /** a⃗·b⃗=0・AB=BA の行は、いつも成り立つ式ではないのが当たり前なので、反例は添えるだけにする */
  const asPremise = (text: string) => {
    if (!premise) return text
    const waited = (/=\s*-?[\d.]+\s*$/.test(item.latex) ? text.replace(WAITING_VALUE, PREMISE) : text).replace(WAITING, PREMISE)
    if (!assumed || waited !== text) return waited
    return text.replace(/^真か偽か、この方法では決められません/, PREMISE)
      .replace(/^[A-Z]・?[^（]{0,12} が数なら成り立ちますが、行列なら成り立つとは限りません（行列での(反例: [^）]*)）。[^·]*/, `${PREMISE}。いつも成り立つ式ではありません（$1） `)
      .replace(/^成り立たない（偽）。(反例: [^·]*?)(?=\s*(?:·|$))/, `${PREMISE}。いつも成り立つ式ではありません（$1）`)
  }


  // 1行の入力欄を編集している間は、縦の表示に切り替えない（入力中に欄が入れ替わらないように）
  let editingLine = $state(false)
  let expressionInput: MathInput | undefined = $state()
  let componentInputs: (MathInput | undefined)[] = $state([])
  let editingSource = $state(false)
  let sourceInput: HTMLTextAreaElement | undefined = $state()
  // グラフ用に整えた値と元のソースを対応付け、入力した改行や空白を欄に残す。
  let sourceEdit = $state<{ text: string; latex: string }>()
  const source = $derived(sourceEdit?.latex === item.latex ? sourceEdit.text : item.latex)
  const sourcePreview = $derived.by(() => {
    if ((!editingSource && !item.showSettings) || !item.latex.trim()) return ''
    try {
      return convertLatexToMarkup(fenceBareDelimiters(item.latex), { macros: FIELD_MACROS })
    } catch {
      return null
    }
  })

  async function toggleSource() {
    editingSource = !editingSource
    if (!editingSource) return
    editingLine = false
    window.mathVirtualKeyboard.hide()
    await tick()
    sourceInput?.focus()
  }

  // ---- LaTeX ソース欄の変換中（IME）のタップ ----
  // スマホで変換中（未確定の文字に印が付いている間）に別の場所をタップしてカーソルを動かしても、
  // 変換は元の場所で続き、次に打った文字が元の場所に入ってしまう（iOS など）。
  // そこで、変換中に未確定の文字の外をタップしたら、いったん入力欄から外れて変換を確定させ、タップした位置にカーソルを置き直す。
  /** 変換中の未確定の文字の範囲（変換中でなければ null） */
  let composing: { start: number; length: number } | null = null

  function sourceCompositionStart(e: CompositionEvent) {
    const ta = e.currentTarget as HTMLTextAreaElement
    composing = { start: Math.min(ta.selectionStart, ta.selectionEnd), length: e.data?.length ?? 0 }
  }

  function sourceCompositionUpdate(e: CompositionEvent) {
    if (composing) composing.length = e.data?.length ?? 0
  }

  function sourceCompositionEnd() {
    composing = null
  }

  /** タップで動いたカーソルが未確定の文字の外なら、変換を確定させてからそこへカーソルを置く（タップの操作の中で呼ぶ。外で focus するとキーボードが出ない） */
  function sourceTapped(e: MouseEvent) {
    if (!composing) return
    const ta = e.currentTarget as HTMLTextAreaElement
    const { start, length } = composing
    const [from, to] = [ta.selectionStart, ta.selectionEnd]
    if (from >= start && to <= start + length) return // 未確定の文字の中のタップ（変換の操作）
    // 確定すると文字数が変わることがあるので、タップした位置を、未確定の文字の後ろからの距離でも覚えておく
    const fromEnd = ta.value.length - to
    const after = from >= start + length
    composing = null
    ta.blur() // 外れると、未確定の文字はその場所で確定する
    ta.focus({ preventScroll: true })
    const end = after ? Math.max(0, ta.value.length - fromEnd) : to
    const begin = after ? Math.max(0, end - (to - from)) : from
    ta.setSelectionRange(begin, end)
    // 確定した文字を知らせる（compositionend の後の input が来ないブラウザもある）
    editSource(ta.value)
  }

  function editSource(text: string) {
    const latex = normalizeExternalLatex(text, 'plain')
    sourceEdit = { text, latex }
    if (latex !== item.latex) onInput(latex)
  }

  /** 式が組 (a, b, c) なら成分の配列（ブール代数として読む行の組 (S, C) は多出力なので、成分の欄に分けない。文書 9 の BL6。
   *  代数 (ℝ, ⋆)・位相の空間 (X, T) も、座標ではないので分けない） */
  const parts = $derived(item.boolean || isBooleanNotation(item.latex) || item.scene?.feature === 'finite_topology' || item.scene?.feature === 'algebra' ? null : pointComponents(item.latex))
  /** この式で使っている、名前で書いた積分の範囲（∬_D の D） */
  // シートの行で定義した名前（C: x^2+y^2=1）で、欄が空のものは欄を出さない（計算エンジンがシートの定義を引く。2026-12-09 の AB4）。
  // 欄に書いてあれば、欄が優先なので出す。別の行の C(t) = … も同じ（空の欄の雛形 0 ≤ t ≤ 2π は、決めた範囲と食い違って見える）
  const regionNames = $derived(regionsUsed(item.latex).map((r) => r.name).filter((n) => !((n in sheetSets || (pathNames.has(n) && !reversedRegions.includes(n))) && regionFieldEmpty(regions[n]))))
  /** 積分記号の下に直接書いた範囲を描くための名前（App の inlineKey と同じ形） */
  const inlineNames = $derived(inlineRegions(item.latex).map((_, k) => `#${item.id}:${k}`))
  /** 式の中の積分の分類（何の積分か。範囲の書き方・次元と被積分関数の形から決める。範囲の欄が変われば変わる） */
  // 向きを逆にした範囲（reversedRegions）でも説明が変わるので、それも読む（文書 11 の BD6）
  /** 定理の相手側の積分の表示（文書 11 の BD7） */
  const partnerMarkup = $derived(partner ? convertLatexToMarkup(partner.latex, { macros: FIELD_MACROS }) : '')
  /** 面積の図・分類を出す積分の行か（W を決めずに書いた ∫ 2W dW も、計算エンジンが確率積分と読んだら出さない。文書 41 の CG5） */
  const pictured = $derived(hasIntegral(item.latex) && item.scene?.feature !== 'sde')
  const kinds = $derived(pictured && reversedRegions.length >= 0 ? integralKinds(item.latex, withSheetSets(regions, sheetSets), pathNames) : [])
  const integralBandsAvailable = $derived(integralView?.colorScale !== undefined || integralView?.surface !== undefined)
  /** 式の中の積分（2 つ以上なら、図・途中の値・近似を当てる積分を選ぶチップを出す。#198） */
  const targets = $derived(pictured ? integralTargets(item.latex, regions) : [])
  /** 積分がどれも図にできない（4 次元以上の範囲）なら、ボタンの代わりに出す理由 */
  const undrawn = $derived(kinds.length > 0 && kinds.every((k) => k.undrawn) ? kinds[0].undrawn : pictured && isRangeless(item.latex) ? UNDRAWN_RANGELESS : undefined)
  const targetIndex = $derived(Math.min(item.integralTarget ?? 0, Math.max(0, targets.length - 1)))
  /** 積分の番号の名前（0 → ∫₁） */
  const integralName = (k: number) => `∫${[...String(k + 1)].map((d) => '₀₁₂₃₄₅₆₇₈₉'[Number(d)]).join('')}`
  /** 値の行に小さく出す、その積分だけの式 */
  const targetMarkup = (latex: string) => {
    try {
      return convertLatexToMarkup(latex, { macros: FIELD_MACROS })
    } catch {
      return null
    }
  }
  /** 位相空間・位相群・群の行 (X, T)・(G, m)（文書 42 の ST6）。2 つの座標の点ではないので、成分ごとの欄・「点｜区間」を出さない */
  const spaceRow = $derived(item.scene?.feature === 'finite_topology' || item.scene?.feature === 'algebra')
  /** 教材の図のボタン（views/lessonRow.ts） */
  const lesson = $derived(lessonOf(item))
  /** 多項式の項と根のボタン（views/polynomialRow.ts） */
  const polynomial = $derived(lesson ? null : polynomialOf(item))
  /** 複素の時間と経路の図のボタン（views/motionRow.ts） */
  const motion = $derived(motionOf(item))
  const showVertical = $derived(item.vertical && parts !== null && !editingLine && !spaceRow)
  /**
   * 「…」の略記の読み方（文書 19 の D7。計算エンジンの ellipsis_reading）を数式で。無ければ空で、行を作らない。
   * `\quad` の所で区切って並べ、狭いと折り返す（「（2 項ずつまとめた）」が横に隠れて見えなくならないように）
   */
  const readingParts = $derived(
    item.ellipsisReading
      ? item.ellipsisReading
          .split(/\\quad\s*/)
          .filter((t) => t.trim() !== '')
          .map((t) => targetMarkup(t) ?? t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'))
      : [],
  )
  /** 軌跡の方程式（文書 6 の L4）の式を数式で（書けなければ null で、LaTeX の文字のまま出す） */
  const equationMarkup = (latex: string) => {
    try {
      return convertLatexToMarkup(latex, { macros: FIELD_MACROS })
    } catch {
      return null
    }
  }
  /** 除く所の文章（文書 6 の L5。「ただし点 $(-1, 0)$ を除く」）を、地の文と数式（`$…$` の中）に分ける */
  const excludedPieces = (text: string) => text.split('$').map((s, k) => ({ math: k % 2 === 1, s })).filter((p) => p.s !== '')

  function setPart(k: number, value: string) {
    if (!parts) return
    const next = [...parts]
    next[k] = value
    onInput(joinTuple(next))
  }

  /** 成分を1つ足す（次の座標の成分。値は 0）。次元が足りなければ増やす */
  function addPart() {
    if (!parts || parts.length >= MAX_DIMS) return
    if (parts.length + 1 > dims) onSetDims(parts.length + 1)
    onInput(joinTuple([...parts, '0']))
  }

  /** 最後の成分を消す（次元はそのまま） */
  function removePart() {
    if (!parts || parts.length <= 2) return
    onInput(joinTuple(parts.slice(0, -1)))
  }

  /** 媒介変数表示の曲面で選べる分割数（0 は線なし） */
  const DIVISIONS = [0, 1, 2, 3, 4, 6, 8, 10, 12, 16, 20, 24, 30, 36, 48, 60, 72, 96, 120]
  const divIndex = (n: number) =>
    DIVISIONS.reduce((best, d, k) => (Math.abs(d - n) < Math.abs(DIVISIONS[best] - n) ? k : best), 0)

  /** 範囲の入力欄を出す媒介変数（媒介変数表示のときだけ） */
  /** 初期値の欄の見出し: y' → y′(0) =。括弧の中は初期時刻の欄の値（空なら 0。#131） */
  function prettyOde(st: string): string {
    const name = st.replace(/'+$/, '')
    // 数か 1 つの名前（スライダーの文字）ならそのまま、式なら x₀（初期時刻の欄の名前）
    const t0 = (odeFields?.t0 ?? '').trim()
    let at = '0'
    if (t0 !== '') {
      let text = ''
      try {
        text = latexToText(t0).replace(/\s+/g, '')
      } catch {
        text = ''
      }
      at = /^-?\d+(\.\d+)?$/.test(text)
        ? text.replace('-', '−')
        : /^[A-Za-zα-ω]\w*$/.test(text)
          ? prettyName(text)
          : `${prettyName(item.odeVar ?? 't')}₀`
    }
    return `${prettyName(name)}${'′'.repeat(st.length - name.length)}(${at}) =`
  }

  const paramNames = $derived(item.params.filter((n) => n in item.ranges && !rangesElsewhere.includes(n)))
  /** 複素平面の点（1 + 2i、複素数のパラメータ c など）。曲線と同じく線の太さ（点の大きさ）を選べる */
  /** 常微分方程式の解曲線を厳密解で描いたなら、その式（厳密値の道の一覧の LaTeX の列。文書 8 の OD2） */
  const exactDrawn = $derived.by(() => {
    const e = item.exact
    if (!/厳密解で描いています）/.test(item.kind ?? '') || e?.kind !== 'found' || !e.odePlot) return []
    return e.odePlot.split('\n').map((l) => l.split('\t')[5] ?? '').filter((s) => s !== '')
  })
  /**
   * 常微分方程式の行の厳密解の式の高さを先に取る（exactReserve.ts。文書 18 の区切りの組 B の見つけたこと (2)）。スライダーを使う行で一般解が出たら、
   * 式を書き換えるまで、一番高い形の見えない写しを同じ升に重ねる（パラメータを動かしても、厳密値を頼み直している間も、下の行が動かない）
   */
  let exactReserveSeen: ExactReserve | null = null
  const exactReserve = $derived.by(() => {
    exactReserveSeen = nextExactReserve(exactReserveSeen, { latex: item.latex, kind: item.kind, usedParams: item.usedParams, exact: item.exact, drawn: exactDrawn.length > 0 })
    return item.error || item.param ? null : exactReserveSeen
  })
  /** 値の行に出す文（出さないなら null）。点での方向微分で、値が判定できないとき（文書 2 の W1）は「定義されません」を出さず、下の説明だけ */
  const shownValue = $derived.by((): ShownText | null => {
    const v = item.value ?? hiValue
    if (!v || item.error || item.param || item.exact?.kind === 'found' || item.exact?.kind === 'guess' || item.directional?.shown === 'undecided') return null
    return valueLevel === 2 && valueDigits ? { relation: '≈', text: valueDigits.replace('-', '−') } : valueText(v, valueLevel >= 1)
  })
  /**
   * パラメータを使う行の値の行と厳密値の高さを先に取る（exactReserve.ts の nextValueReserve。#281）。止まっている間は厳密値、動かしている間は値の行が出るので、
   * 出ていないほうの見えない写しを同じ升に重ねる（下の行が動かない）。方向微分・留数定理の表がある行は、値の行と厳密値の間に表が入るので使わない
   */
  let valueReserveSeen: ValueReserve | null = null
  const valueReserve = $derived.by(() => {
    const v = item.value ?? hiValue
    valueReserveSeen = nextValueReserve(valueReserveSeen, { latex: item.latex, usedParams: item.usedParams, exact: item.exact, value: v ? valueText(v, valueLevel >= 1) : null, follows: !!item.def && !!item.usedDefs?.length })
    return item.error || item.param || exactReserve || item.directional || item.contour?.rows ? null : valueReserveSeen
  })
  /** 「点｜区間」を選べる行 (0, 1)（文書 26 の D5） */
  const pairRow = $derived(!spaceRow && readsAsPair(item.latex))
  /** 「区間」を選んでいる行: 点の値「= (0, 1)」は見せずに、場所だけ残す（押した前後で下の行が動かない） */
  const asInterval = $derived(pairRow && readAsInterval(item.view))
  /** その行の、最後に出た点の厳密値 */
  let pairExact = $state.raw<{ latex: string; exact: NonNullable<PlotItem['exact']> } | undefined>()
  $effect.pre(() => {
    if (pairRow && item.exact && item.exact.kind !== 'computing') pairExact = { latex: item.latex, exact: item.exact }
  })
  /** 値の行の写し。「区間」の (a, 2a) を開いた直後は点の値の文がまだ無いので、代わりの文で場所を取る（高さは文によらない） */
  const valueGhost = $derived(valueReserve?.value ?? (asInterval ? { relation: '=', text: '(0, 0)' } : null))
  const isComplexPoint = $derived(/^複素平面の点/.test(item.kind ?? ''))
  /**
   * 媒介変数を使わない組 (p, q)・(1, 2) の点の行（文書 18 の区切りの決めごと 10）。計算エンジンは範囲の欄（params）を出さないが、
   * 前と同じく曲線の行として点の大きさを選べ、座標を複素数にする欄は出さない
   */
  const isRealPoint = $derived(pointKind(item.kind))
  /**
   * ⚙「座標を複素数にする」を出すか（lib/complexCoords.ts）。線形写像の行・行列の定義の行には出さない（文書 14 の区切りの直し 組 A。
   * 線形写像の図は x, y, z を表示しているときにしか描けず、入れると部品が全部消えた）。入れたままの行には外せるように出す
   */
  const showComplexCoords = $derived.by(() => {
    let text = ''
    try {
      text = rowText(item.latex, item.view)
    } catch {
      // 読めない式は、行の種類だけで決める
    }
    return complexCoordsOffered({ params: item.params.length, param: !!item.param, realPoint: isRealPoint, text, kind: item.kind, matrix: matrixShape(item.latex) !== null, on: !!item.complexCoords })
  })
  /** ⚙「複素数として評価」（#135）が効く行か: +0i を足せる形（値の式）。定数の式（値が出る行）と、入れたままの行に出す */
  const complexEvalApplies = $derived.by(() => {
    if (item.param) return false
    try {
      return complexEvalSource(rowText(item.latex, item.view)) !== null
    } catch {
      return false
    }
  })
  const showComplexEval = $derived(complexEvalApplies && (!!item.complexEval || (!!item.value && !item.error)))
  /**
   * ⚙「z を複素数として読む」（文書 6 の Z6）が効く行か: `=` の無い、z を使う f(z) の行（座標の x・y・積分・組・写像の行は除く）。
   * 式の欄の文字だけで決める（入れると式の説明が変わるので、計算の結果で決めると押した後にチェックが消える）
   */
  const complexZApplies = $derived(!item.param && !item.boolean && !isBooleanNotation(item.latex) && complexZLatex(item.latex) !== null)
  /** 値が実数でないので描けない定数の式（平面・塗り分けが空になる）: ⚙ を案内する */
  //  ⚙ を開いている間は出さない（項目がそこにある。出し入れで ⚙ の項目の位置が動かないように）
  /** 多変数関数の定義の行（multiRow.ts）の読み方 */
  const multiSource = $derived(draft || item.param || item.boolean ? null : multiSourceOf(item.latex))
  /** 式の下に ℂ を出す行（complexRow.ts）。押したままの行は、f(z) の形でなくなっても戻せるように出しておく */
  const complexStrip = $derived(!draft && !item.param && !item.boolean && (!!item.complexZ || (!isBooleanNotation(item.latex) && complexSourceOf(item.latex) !== null)))
  const complexEvalHint = $derived(showComplexEval && !item.complexEval && !isComplexPoint && hasNonReal(item.value))
  /** 描画の方法の説明: 選んだ方法で描けない理由・自動で選んだもの（計画 12 章の G7） */
  const renderNote = $derived.by(() => {
    const mode = item.render ?? 'auto'
    if (mode === 'mesh') return ''
    if (!item.gpuAvailable) {
      // 自動の判定の理由（端末・速さ）と、計算エンジンが決めた理由（f32 で桁が足りない式など。文書 22 の RC3）は、
      // それだけで 1 つの文（「…ので、メッシュで描いています（…）」「…のでメッシュで描きます」）
      const r = item.gpuReason ?? ''
      if (r.includes('メッシュで描いています') || r.endsWith('メッシュで描きます')) return r
      return `画素ごとの描き方は使えないので、メッシュで描いています（${r || 'この式は対象外です'}）`
    }
    return ''
  })
  /** 媒介変数が3つ以上の図形を、辺だけで描いている（線として描く） */
  const isEdges = $derived(item.params.length >= 3 && (item.edges ?? false))
  /** 写像の行 z ↦ f(z)（文書 4 の C0）。範囲の欄は 2 つあるが、描くのは方眼の線 */
  const isConformal = $derived(/^等角写像/.test(item.kind ?? ''))
  /** 線形写像の行 x ↦ A x（文書 14 の LX1）。図は部品（格子・単位正方形・単位円・基底）の線 */
  const isLinear = $derived(/^線形写像 x ↦/.test(item.kind ?? ''))
  /** 点の群を動かす見せ方か（文書 3 の F5。反復の写像の行はいつも、脱出時間・ニュートン法の行は ⚙ の「見せ方」が動き） */
  /** 添字の数字（z₀。臨界点の案内。文書 3 の F7 の 3） */
  const subscriptDigits = (k: number) => String(k).replace(/[0-9-]/g, (d) => (d === '-' ? '₋' : '₀₁₂₃₄₅₆₇₈₉'[Number(d)]))
  const iterateMotion = $derived(/^反復の写像/.test(item.kind ?? '') || (item.fractal?.motion === true && /^(脱出時間|ニュートン法|収束)/.test(item.kind ?? '')))
  // 軌跡の行（文書 6 の L2）は、範囲を引数で書くと範囲の欄（params）が無いが、曲線
  /** 入れ子の段 m のスライダーの右端（文書 19 の D13。数の欄には上限なし。それより大きい段ではスライダーの右端をその段に） */
  const NEST_STAGE_SLIDER = 20
  const isCurve = $derived(item.params.length === 1 || isComplexPoint || isRealPoint || isEdges || isConformal || isLinear || /^(軌跡|包絡線)/.test(item.kind ?? ''))
  /** 媒介変数表示の曲面・立体（格子線を媒介変数に沿って引く） */
  const isSurface = $derived(item.params.length >= 2 && !isEdges && !isConformal)
  /** 範囲の欄の名前（写像の行の長方形の格子は Re z・Im z） */
  const rangeName = (name: string) => (isConformal && name === 're' ? 'Re z' : isConformal && name === 'im' ? 'Im z' : prettyName(rangeLabels?.[name] ?? name))
  /** 媒介変数が4つ以上の図形（媒介変数を2つずつ動かした面の集まり） */
  const isSheets = $derived(item.params.length >= 4)
  /** 断面（文書 16 の AC4）で切る、隠れた座標の名前（次元 4 で、表示していない 1 つの座標。ほかの次元では null） */
  const sectionCoord = $derived(dims === 4 ? (Array.from({ length: 4 }, (_, k) => k).find((k) => !viewAxes.includes(k)) ?? null) : null)
  const sectionName = $derived(sectionCoord === null ? 'w' : prettyName(coordName(sectionCoord)))
  /**
   * 媒介変数が3つ以上の図形の描き方（文書 16 の D3）。辺だけが勝つ。外側の境界は媒介変数が 3 つ（AC6）か 4 つのとき、断面は
   * 次元 4 のときだけ（式を変えて媒介変数の数が変わったら、選び方は残したまま、5 つ以上なら標本の面で描く。
   * 断面を作れない図形（次元が 4 でない）は、計算エンジンと同じく外側の境界）
   */
  const drawMode = $derived<DrawMode>(
    item.edges
      ? 'edges'
      : (item.params.length !== 3 && item.params.length !== 4) || !item.apparent
        ? 'sheets'
        : item.apparent === 'section' && sectionCoord !== null
          ? 'section'
          : 'outline',
  )
  /** 描き方の説明（選択のすぐ下。どの選び方でも同じ高さの欄に入れて、選択と説明の位置を保つ） */
  const drawHint = $derived(
    drawMode === 'edges'
      ? '媒介変数を1つだけ動かした線（範囲の直方体の辺の像）だけを描きます'
      : drawMode === 'outline' && item.params.length === 3
        ? '範囲の直方体を写した立体の、縁の面だけを描きます（折り返して重なった面は 1 枚にし、折り目の面も描きます）。回している間は角が少し丸くなり、止まると元に戻ります'
        : drawMode === 'outline'
        ? '4 次元の図形を画面の 3 次元へ射影した像の、境界の面だけを描きます（中に写った面は描きません）。回している間は角が少し丸くなり、止まると元に戻ります'
        : drawMode === 'section'
          ? `次元の設定の ${sectionName} のスライダーの値で 4 次元の図形を切った${item.params.length === 3 ? '面' : '立体'}を描きます（遠近法は使いません）。${sectionName} の ▶ で切り口が動きます`
          : isSheets
            ? '媒介変数を2つずつ動かした面を描きます（残りは固定）。像の中に写った面・重なった面も描きます'
            : '媒介変数の範囲の直方体の 6 つの面の像を描きます',
  )
  /** 媒介変数ごとの格子線の分割数の設定の名前（立体なら3つ目は w。面の集まりは、どの面も同じ分割にする） */
  const divAxes = $derived(
    isSheets ? (['u'] as const) : item.params.length === 3 ? (['u', 'v', 'w'] as const) : (['u', 'v'] as const),
  )
  /** 面を描く所の分割数の上限（面は kC2 · (分割 + 1)^(k − 2) 枚。多すぎると計算エンジンが減らす） */
  const MAX_LAYERS = 6

  /** 陽関数（z = f(x, y) など）か。複素数の色分けができる */
  // 回した陽関数（傾いた座標系の陽関数「z = f(x, y)（回したもの）」と、陰関数として計算し直した
  // 「陰関数（z = f(x, y) を回したもの）」）も含む。
  // 色分けをしている間は、計算できなかったときも選べるようにしておく（元に戻せるように）
  /** 複素平面の図形（e^{it} など。横 Re f・奥 Im f）。縦の軸に描くものを選べる */
  const isComplexPlane = $derived(/^複素平面/.test(item.kind ?? ''))
  /** 複素数の陰関数（値が複素数の F = 0）。曲線か、色分けした曲面かを選べる */
  const isComplexImplicit = $derived(/^複素数の陰関数/.test(item.kind ?? ''))
  /** 複素数の陰関数の描き方（色分けの選択肢を、陰関数の意味で読み替える） */
  const IMPLICIT_COMPLEX_MODES: { mode: ComplexMode; label: string }[] = [
    { mode: 'off', label: 'しない（Re F = Im F = 0 の曲線）' },
    { mode: 'abs', label: '|F| = 1 の曲面（色は arg F）' },
    { mode: 're', label: 'Re F = 0 の曲面（色は F）' },
    { mode: 'im', label: 'Im F = 0 の曲面（色は F）' },
  ]
  /** 式が使っている、表示していない座標の名前（w, w2, …）。媒介変数表示には使わない（成分が座標そのもの） */
  const hiddenCoords = $derived(
    item.params.length > 0 || item.param || isRealPoint
      ? []
      : Array.from({ length: dims }, (_, k) => k)
          .filter((k) => !viewAxes.includes(k))
          .map(coordName)
          .filter((n) => item.usedParams.includes(n)),
  )
  /** 式のすぐ下の ℂ（⚙「座標を複素数にする」と同じ） */
  // 多変数関数の定義の行には出さない（見方ごとに種類が変わり、帯が出たり消えたりして下の行が動く。使うときは f(x, y, z) = c と書く）
  const complexButton = $derived(!item.param && (!multiView || !!item.complexCoords) && complexButtonOffered(showComplexCoords, !!item.complexCoords, item.kind, hiddenCoords))
  /** 3 変数の関数 f(x, y, z)（= の無い式。文書 10 の D4）。3D は伝達関数、2D は断面の値の塗り */
  const scalarField = $derived(/^3 変数の関数/.test(item.kind ?? ''))
  /** 見せ方。3 変数の関数は、いつも伝達関数（見せ方を選ぶ欄は出さない） */
  /** 不透明度の既定は、値の符号がどこでも同じなら「|値| が大きいほど濃い」（文書 22 の RC9。`hiddenOf`） */
  const hidden = $derived<HiddenStyle>(scalarField ? { ...hiddenOf(item.hidden, item.valueSign), mode: 'volume' } : hiddenOf(item.hidden, item.valueSign))
  /** 2D で、断面の上の値の塗りを描いている（3 変数の関数・見せ方 2・3・5。枚数・伝達関数の設定は使わない） */
  const painted2d = $derived(flatView && item.valuePaint !== undefined)
  /** 値の塗りの色の範囲（手で書いた範囲か、計算エンジンが設定の箱の全体で決めた範囲） */
  const paintRange = $derived(item.valuePaint ? (item.paintRange ?? item.paintShared ?? item.valuePaint) : undefined)
  /** 宣言 (x, y, z) ∈ ℂ³ を使った行の、座標の呼び名（w → Im y） */
  const givenNames = $derived(declaredNames(item.kind))
  /** 座標の呼び名（座標を複素数にした行では、w → Im x など） */
  const coordText = (n: string) => givenNames?.[n] ?? (item.complexCoords ? partName(n) : prettyName(n))
  /** 影の色に使う、表示していない 1 つ目の座標の名前 */
  const hiddenName = $derived(coordText(hiddenCoords.find((n) => solvedFor(item.latex, [n])) ?? coordName(Array.from({ length: dims }, (_, k) => k).find((k) => !viewAxes.includes(k)) ?? 3)))
  /** 4 次元以上で、今見えている図が断面か影か（式の下に書く。値はスライダーの今の値から） */
  const hiddenView = $derived(
    item.error || item.param || !item.visible
      ? null
      : hiddenViewText({
          dims,
          axes: viewAxes,
          slice: globalSlice.map((v, k) => item.slice?.[coordName(k)] ?? v),
          ranged: rangedCoords,
          kind: item.kind,
          drawnAt: item.kindSlice,
          parameters: item.params.length,
          cut: drawMode === 'section',
          many: hiddenCoords.length > 0 && !['slice', 'field', 'fog'].includes(hidden.mode),
          ...(givenNames ? { names: (k: number) => coordText(coordName(k)) } : {}),
          ...(item.complexCoords ? { names: (k: number) => coordText(coordName(k)), used: Array.from({ length: dims }, (_, k) => k).filter((k) => hiddenCoords.includes(coordName(k))) } : {}),
        }),
  )
  const HIDDEN_MODES: { mode: HiddenStyle['mode']; label: string }[] = [
    { mode: 'slice', label: '断面' },
    { mode: 'layers', label: '重ね描き' },
    { mode: 'planes', label: '塗り分け' },
    { mode: 'volume', label: '透かし・切り欠き・粒・霧' },
    { mode: 'stack', label: '通過範囲' },
  ]
  /** 式のすぐ下の、見せ方の切り替え（viewChoices.ts）。⚙ の同じ設定を変える */
  /** 前に読めたときの帯。選んだ見せ方で計算できなかったときも、同じ式の間は出したままにする（消えると、前の見せ方に戻せない） */
  let keptViews = null as { latex: string; group: ViewGroup; hidden: string[] } | null
  /** 曲率の色を選べた行の式。スライダーの値で面が無くなる間も、曲率のボタンを残す（消えると、帯のほかのボタンが横へ動く） */
  let curvedLatex = ''
  const viewChoices = $derived.by(() => {
    if (item.param || complexStrip || multiView) return null
    if (item.error || !item.kind) return keptViews?.latex === item.latex ? { ...keptViews.group, value: keptViews.hidden.length > 0 && !zeroView(item.view) ? hiddenChoice(hidden, volumeLookOf(item)) : keptViews.group.value } : null
    // 変数を範囲で重ねている間は、面の色などの見せ方は効かない。押せない形で残す（消すと下の行が動く）
    if (/^範囲で重ねた/.test(item.kind) && hiddenCoords.length === 0) return keptViews?.latex === item.latex ? { ...keptViews.group, idle: true } : null
    // 積分の行の図は、下の「図」で選ぶ
    if (integralView && !item.kind?.startsWith('z = ')) return null
    if (item.curvatureAvailable) curvedLatex = item.latex
    const curved = !!item.curvatureAvailable || (curvedLatex === item.latex && item.usedParams.length > 0)
    const made = withZeros(viewGroup({
      flat: flatView,
      hidden: hiddenCoords.map(coordText),
      style: hidden,
      region: isRegion || (hiddenCoords.length > 0 && /\\(le|ge|leq|geq|lt|gt)(?![a-z])|[<>≤≥]/.test(item.latex)),
      // 隠れた座標を使う等式は、見せ方を替えると種類の文が変わるので、式の形で決める（帯のボタンが出たり消えたりしない）
      // 複素数の等式は実の等式 2 つなので、色にする 1 つの F の値が無い
      implicit: hiddenCoords.length > 0 ? /=/.test(item.latex) && item.params.length === 0 && !/実の等式 [2-9] つ/.test(item.kind ?? '') : canField,
      scalar: scalarField,
      look: volumeLookOf(item),
      // 宣言した複素数の文字 w（座標は Re w・Im w）は、値の軸ではない
      solved: solvedFor(item.latex, hiddenCoords) && !Object.values(givenNames ?? {}).some((n) => /^(Re|Im) /.test(n)),
      relation: (shownAs(item.kind, item.params.length) === 'relation' || hidden.mode !== 'slice' || !!item.complexCoords || zerosOf(item) !== null),
      field: isField && onField ? (item.field?.draw ?? 'arrows') : undefined,
      drawMode,
      params: item.params.length,
      section: sectionCoord === null ? undefined : sectionName,
      motion: onFractal && (iterateMotion || item.fractal?.motion !== undefined || /^(脱出時間|ニュートン法|収束)/.test(item.kind)) && !/^反復の写像/.test(item.kind) ? item.fractal?.motion === true : undefined,
      relationView: onRelationView && (item.diagramAvailable || item.diagramArrows || item.relation?.view)
        ? { value: item.relation?.view ?? 'dots', square: !!item.diagramAvailable || (!item.diagramArrows && !!item.relation?.view), arrows: !!item.diagramArrows || item.relation?.view === 'arrows' }
        : undefined,
      complex: isComplexPlane ? 'plane' : isComplexImplicit ? 'implicit' : undefined,
      complexMode: item.complexMode,
      curve: isCurve && !isComplexPoint && !isConformal,
      // F の値を見せている間も、曲率のボタンは出しておく（帯の高さが変わらない）
      surface: heightRow || curved || (item.curvature && !flatView) || (canField && hidden.mode === 'field' && !complexVolume)
        ? { height: !!onHeightColor && !!heightRow, heightOn: !!item.heightColor, curvature: !!onCurvature && (curved || !!item.curvature || (canField && hidden.mode === 'field')), curvatureOn: item.curvature }
        : undefined,
    }), item)
    // 奥行きをまとめる見せ方（⚙）の間は、どのボタンも選ばれていない（押すと、その見せ方に戻る）
    const group = made && ((hasSight(item) && sightOf(item.view)) || (integralView?.field && sightOf(item.view))) ? { ...made, value: '' } : made
    keptViews = group ? { latex: item.latex, group, hidden: hiddenCoords } : null
    return group
  })
  /** 帯のある行の、式が使っている隠れた座標（計算できなかったときは、前に読めたもの） */
  const viewCoords = $derived(viewChoices && (item.error || !item.kind) ? (keptViews?.hidden ?? []) : hiddenCoords)
  const look = $derived(volumeLookOf(item))
  /** 値の格子を 3D で描いている行か */
  const volumeRow = $derived(!flatView && (scalarField || hidden.mode === 'field' || (hidden.mode === 'volume' && hiddenCoords.length > 0)))
  const hiddenColored = $derived(hiddenCoords.length > 0 && !flatView && (hidden.mode === 'layers' || hidden.mode === 'planes' || hidden.mode === 'volume'))
  /** 値の色の帯を出す行か。面の色を選べる行では、単色の間も場所を取っておく（選んだときに下の行が動かない） */
  const scaleHere = $derived(item.visible && !item.error && !item.param && (!!item.shownScale || ['面の色', '等式の見せ方'].includes(viewChoices?.name ?? '')))
  /** 色が表すもの */
  const scaleName = $derived(
    sightName(item) ?? (hiddenColored ? hiddenName
      : /動かした跡の面。色は /.test(item.kind ?? '') ? coordText(hiddenCoords.find((n) => item.ranges[n]) ?? hiddenCoords[0] ?? 'w')
      : !item.shownScale ? undefined
        : item.shownScale.map === 'arg' ? 'arg F' : hidden.mode === 'field' && !flatView ? 'F'
        : item.curvature && !flatView ? (item.curvature === 'mean' ? 'H' : 'K')
          : item.shownScale.map === 'facing' ? '垂直' : item.shownScale.map === 'vivid' ? '大きさ'
          : /^(z|x|y) = f\(|の値で塗り分け/.test(item.kind ?? '') ? 'z' : scalarField ? 'f' : undefined),
  )
  const textNumber = (t: string) => Number(t.replace(/−/g, '-'))
  function pickView(id: string) {
    // 複素数の零点の集合の見せ方（実の断面・影・無限遠など）
    const zeros = zerosPatch(id, item.view, tubeRow(item))
    if (zeros) onView(zeros.patch)
    if (zeros?.own || id === 'plain') return
    if (viewCoords.length > 0) {
      const field = fieldLook(id)
      if (field && !flatView) onVolumeLook?.(field)
      if (id === 'shells' || id === 'cut' || id === 'grains' || id === 'volume') onVolumeLook?.(id === 'volume' ? 'fog' : id)
      return onHidden(hiddenPatch(id))
    }
    if (viewChoices?.name === '値の見せ方') return onVolumeLook?.(id as VolumeLook)
    if (viewChoices?.name === '等式の見せ方') {
      const field = fieldLook(id)
      if (field) onVolumeLook?.(field)
      onCurvature?.(id === 'gauss' || id === 'mean' ? id : undefined)
      return onHidden({ mode: field ? 'field' : 'slice' })
    }
    if (viewChoices?.name === 'ベクトル場の見せ方') return onField?.({ draw: id as 'arrows' | 'lic' | 'both' })
    if (viewChoices?.name === '関係の見せ方') return onRelationView?.(id === 'dots' ? undefined : (id as 'digraph' | 'closure' | 'hasse' | 'arrows'))
    if (viewChoices?.name === '反復の見せ方') return onFractal?.({ motion: id === 'motion' ? true : undefined })
    if (viewChoices?.name === '図形の見せ方') return onDrawMode(id as DrawMode)
    if (isComplexPlane || isComplexImplicit) return onComplexMode(id as ComplexMode)
    if (viewChoices?.name === '面の色') {
      onHeightColor?.(id === 'height' ? (item.heightColor ?? 'viridis') : undefined)
      return onCurvature?.(id === 'gauss' || id === 'mean' ? id : undefined)
    }
    onHidden({ mode: id as HiddenStyle['mode'] })
  }
  /**
   * 隠れた座標の動かす範囲（端は ±∞ でもよい）。1 つ目の座標は、決めていなければ設定の範囲。ほかの座標は、決めたときだけ動かす
   * （両端が同じ範囲は、前の版の「断面の値で止める」）。式で書いた端なら null（下の欄で直す）
   */
  function spanOf(name: string, first: boolean): readonly [number, number] | null | undefined {
    const r = item.ranges[name]
    if (!r) return first ? cutRange : undefined
    const v = r.map((s) => (/^\s*-\s*\\infty\s*$/.test(s) ? -Infinity : /^\s*\+?\s*\\infty\s*$/.test(s) ? Infinity : /^\s*-?[\d.]+(e-?\d+)?\s*$/.test(s) ? Number(s) : NaN))
    if (v.some(Number.isNaN)) return null
    return v[0] < v[1] ? [v[0], v[1]] : first ? cutRange : undefined
  }
  /** 式の下のスライダーで動かす、隠れた座標（全部） */
  const cutCoords = $derived(
    viewChoices && viewCoords.length > 0 && onCut
      ? viewCoords.map((n, i) => {
          const k = Array.from({ length: dims }, (_, j) => j).find((j) => coordName(j) === n) ?? 3
          return { k, name: coordText(n), value: item.slice?.[n] ?? globalSlice[k] ?? 0, ...(paintsValues(hidden.mode) && !item.ranges[n] ? { auto: solvedFor(item.latex, [n]), span: undefined } : { span: spanOf(n, i === 0) }) }
        })
      : [],
  )
  const OPACITY_SHAPES: { shape: HiddenStyle['opacity']; label: string }[] = [
    { shape: 'flat', label: '一様' },
    { shape: 'high', label: '値が大きいほど濃い' },
    { shape: 'low', label: '値が小さいほど濃い' },
    { shape: 'bands', label: '何枚かの値の所だけ濃い（等値面風）' },
    { shape: 'zero', label: '0 の近くだけ濃い（ぼやけた面）' },
    { shape: 'abs', label: '|値| が大きいほど濃い（正も負も）' },
  ]
  const BLENDS: { blend: NonNullable<HiddenStyle['blend']>; label: string }[] = [
    { blend: 'lift', label: '重ね塗り（奥の強い値を隠さない）' },
    { blend: 'over', label: '手前から重ね塗り' },
    { blend: 'max', label: '視線上の最大値' },
    { blend: 'min', label: '視線上の最小値' },
    { blend: 'mean', label: '視線上の平均値' },
  ]
  /** 陰関数 F(x, y, z) = 0（値が複素数のものも含む。不等式で切り取ったものは除く）。F の値を伝達関数で描ける */
  const canField = $derived(/^(複素数の)?陰関数(?!（不等式)/.test(item.kind ?? ''))
  /** 伝達関数で描いている値が複素数（色は偏角。色の対応表は使わない） */
  const complexVolume = $derived(/の伝達関数（.*色は偏角/.test(item.kind ?? ''))
  /** 3D の不等式の領域（標準は境目の面とふた。⚙ で霧に切り替えられる） */
  const isRegion = $derived(/^不等式の領域(?!（2D）)/.test(item.kind ?? '') && !/の投影/.test(item.kind ?? ''))
  /** 不等式の領域を霧で描いている */
  const regionFog = $derived(isRegion && /霧/.test(item.kind ?? ''))
  /** 選べる見せ方。表示していない座標を使わない陰関数は、曲面か F の値の伝達関数か。不等式の領域は、霧か境目の面か */
  const hiddenModes = $derived(
    isRegion || hidden.mode === 'fog'
      ? hiddenCoords.length > 0
        ? [
            { mode: 'slice' as const, label: '断面（境目の面とふた）' },
            { mode: 'fog' as const, label: '断面（霧。重い）' },
            ...HIDDEN_MODES.filter((m) => m.mode !== 'slice'),
          ]
        : [
            { mode: 'slice' as const, label: '境目の面とふた' },
            { mode: 'fog' as const, label: '霧（中身を薄く塗る。回すと重い）' },
          ]
      : hiddenCoords.length > 0
        ? [...HIDDEN_MODES, ...(canField || hidden.mode === 'field' ? [{ mode: 'field' as const, label: 'F の値を色で' }] : [])]
        : [
            { mode: 'slice' as const, label: '曲面（F = 0）' },
            { mode: 'field' as const, label: 'F の値を色で' },
          ],
  )
  /** 伝達関数で描く見せ方か */
  const isVolume = $derived(hidden.mode === 'volume' || hidden.mode === 'field')
  const isExplicit = $derived(
    !isComplexPlane && (/ = f\(|の値で塗り分け/.test(item.kind ?? '') || (item.complexMode ?? 'off') !== 'off'),
  )
  /** 段差の壁を描けるか（陽関数をそのまま描くときだけ） */
  /** ベクトル場の行か（計画 M8） */
  const isField = $derived(/ベクトル場/.test(item.kind ?? ''))

  // ---- 点のかたまりを流した割合（文書 4 の B4。画面だけ、計算し直さない） ----
  let blobS = $state(0)
  /** 点の置き方が「一面に」か（B9。無い・ほかの値は「かたまり 2 つ」） */
  const sheetLayout = $derived(item.ftle?.blobLayout === 'sheet')
  let blobPlaying = $state(false)
  let blobFrame = 0
  /** かたまりを 0 から 1 まで 4 秒で流す（▶）。もう一度押すと止める */
  function playBlobs() {
    if (blobPlaying) {
      blobPlaying = false
      cancelAnimationFrame(blobFrame)
      return
    }
    blobPlaying = true
    let last = performance.now()
    if (blobS >= 1) blobS = 0
    const step = (now: number) => {
      if (!blobPlaying) return
      blobS = Math.min(1, blobS + (now - last) / 4000)
      last = now
      onBlobFrame?.(blobS)
      if (blobS >= 1) blobPlaying = false
      else blobFrame = requestAnimationFrame(step)
    }
    blobFrame = requestAnimationFrame(step)
  }
  /** 色の帯の数（有効数字 3 桁） */
  const ftleNum = (v: number) => (Number.isFinite(v) ? Number(v.toPrecision(3)).toString() : '—')

  // ⚙ を開いている間は、式の下の説明（計算の結果の文・誤り）の高さを縮めない。⚙ の項目を変えると文がすぐ短くなり
  // （FTLE を外すと 3 行）、下の ⚙ の欄が上へずれて、続けて押した指が別の項目に当たった。計算の後で伸びるときも、
  // 前の高さまでは場所が残っているので、ずれない。⚙ を閉じたとき・式を書き換えたときに戻す
  // 「点｜区間」を選べる行・複素数の行（ℂ を出す行）も同じ（式を書き換えるまで縮めない）
  /** 説明の欄の高さを留める鍵（変わったら中身の高さに戻す）: 式・⚙ の開け閉め。スライダーの行は、値が式に入るので名前だけ */
  const steadyKey = $derived(`${item.param ? item.param.name : item.latex}|${!!item.showSettings}`)
  let statusEl = $state<HTMLElement>()
  let statusMin = $state(0)
  const keepsJoint = $derived(jointRow)
  $effect(() => {
    const el = statusEl
    void item.latex
    statusMin = 0
    if (!el || !(item.showSettings || pairRow || complexStrip || multiSource || keepsJoint)) return
    const ro = new ResizeObserver(() => {
      const h = el.getBoundingClientRect().height
      if (h > statusMin) statusMin = h
    })
    ro.observe(el)
    return () => ro.disconnect()
  })
  // 平衡点の種類の文（PP6）を出しうる行は、一番長い種類の文が入る高さを先に取る（文書 18 の区切りの決めごと 2）。
  // スライダーで種類が変わっても説明の行数が変わらず、下の行が動かない。一度出た式は、文が消えても（1 次式でなくなった）高さを保つ。式を書き換えたら忘れる
  let kindSeenLatex = $state<string | undefined>()
  $effect.pre(() => {
    if (kindText(item.info) && kindSeenLatex !== item.latex) kindSeenLatex = item.latex
  })
  // 時間で区切って途中で返した行（「途中の値（k ≤ 3.2×10⁹ まで）」「· 計算中」。docs/plan-bugfix.md の 2.3）は、終わって説明が短くなっても
  // 途中のときの一番長い説明の高さを保つ（説明の行が減って下の行が動かないように）。式を書き換えたら忘れる
  let busyInfo = $state<{ latex: string; info: string } | undefined>()
  $effect.pre(() => {
    const info = item.info
    if (item.unfinished && info && (busyInfo?.latex !== item.latex || busyInfo.info.length < info.length)) busyInfo = { latex: item.latex, info }
  })
  const infoGhosts = $derived(
    kindGhosts(item.info, kindSeenLatex === item.latex) ?? (item.scene?.feature === 'groups' ? groupGhosts(item.info, item.usedParams) : undefined) ?? truthGhosts(item.info, item.usedParams, item.latex) ?? conditionGhosts(item.id, item.info, item.usedParams) ?? spaceGhosts(item.info, item.usedParams) ?? chainGhosts(item.info, item.usedParams) ?? (item.scene?.feature === 'exterior' ? exteriorGhosts(item.info) : undefined) ?? edgeValueGhosts(item.id, item.latex, item.info, item.usedParams) ?? (busyInfo && busyInfo.latex === item.latex && busyInfo.info !== item.info ? [busyInfo.info] : undefined)
    // 「図に合わせて拡大」を押す前の説明の高さを保つ（下のボタンが動かないように）
    ?? (item.zoomed?.note && item.zoomed.info && item.zoomed.info !== item.info ? [item.zoomed.info] : undefined),
  )
  const canWall = $derived(isExplicit && /^[^陰]* = f\(/.test(item.kind ?? '') && !/塗り分け/.test(item.kind ?? ''))
  const COMPLEX_MODES: { mode: ComplexMode; label: string }[] = [
    { mode: 'off', label: 'しない' },
    { mode: 'abs', label: '高さ |f|' },
    { mode: 're', label: '高さ Re f' },
    { mode: 'im', label: '高さ Im f' },
    { mode: 'arg', label: '高さ arg f' },
  ]
  /** 複素平面の図形の縦の軸（媒介変数は曲線のときだけ） */
  const LIFT_MODES = $derived<{ mode: ComplexMode; label: string }[]>([
    { mode: 'off', label: '0（平面の上）' },
    ...(isCurve && !isComplexPoint && !isConformal ? [{ mode: 'param' as const, label: `媒介変数 ${prettyName(item.params[0] ?? 't')}` }] : []),
    { mode: 'abs', label: '|f|' },
    { mode: 'arg', label: 'arg f' },
    { mode: 're', label: 'Re f' },
    { mode: 'im', label: 'Im f' },
  ])

  // 格子線の方向（grid.x, grid.y, grid.z は、画面の横・奥・縦の軸の方向）
  const gridAxes = $derived([
    { axis: 'x', label: `${prettyName(axisNames[0])} 方向` },
    { axis: 'y', label: `${prettyName(axisNames[1])} 方向` },
    { axis: 'z', label: `${prettyName(axisNames[2])}（等高線）` },
  ] as const)

  const ranges = $derived({
    x: domain.xmax - domain.xmin,
    y: domain.ymax - domain.ymin,
    z: domain.zmax - domain.zmin,
  })

  /** この式の座標系（選んでいない・消えていれば undefined） */
  /** 行列の定義の行（2×2・3×3）なら、その名前と大きさ */
  const matrixDef = $derived(matrixDefinition(item.latex))
  /** 行列の定義の行の大きさ（正方でない 3×2・2×3 も。「線形写像の図を追加」。文書 14 の LX6） */
  const matrixDims = $derived(matrixShape(item.latex))
  const coordSys = $derived(item.coordSys === undefined ? undefined : coordSystems.find((c) => c.id === item.coordSys))
  /** 座標系に選んでいる写像の行（文書 4 の C2） */
  const mapRow = $derived(item.mapCoord === undefined ? undefined : mapRows.find((m) => m.id === item.mapCoord))
  /** 設定欄のタブ */
  type Tab = 'look' | 'grid' | 'rotate' | 'coord'
  let tab = $state<Tab>('look')
  let settingsButton = $state<HTMLButtonElement>()
  function focusRowSettings(panel: HTMLElement) {
    panel.focus({ preventScroll: true })
  }
  async function closeRowSettings() {
    onToggleSettings()
    await tick()
    settingsButton?.focus({ preventScroll: true })
  }
  /** 3D のフラクタルの行（文書 3 の I3。menger・mandelbulb）。光線で描く不透明な面なので、格子線・面の濃さは使わない */
  const fractal3d = $derived(/^(メンガーのスポンジ|マンデルバルブ)/.test(item.kind ?? ''))
  /** 分野ごとの見方の絵だけの行（文書 25）: 線の太さと、三角形があれば面の濃さを出す。格子線は無い */
  const sceneOnly = $derived(item.scene?.over === false)
  const tabs = $derived(
    [
      { id: 'look' as const, label: '見た目' },
      // 3D のフラクタル（文書 3 の I3）は光線で描くので、格子線は引かない
      { id: 'grid' as const, label: '格子線', disabled: isCurve || fractal3d || sceneOnly },
      // 回転・座標系も、光線は表示中の x, y, z にそのまま描くので使わない（I3）
      { id: 'rotate' as const, label: groupId > 0 ? '回転 ●' : '回転', disabled: fractal3d },
      ...(item.param ? [] : [{ id: 'coord' as const, label: coordSys || mapRow ? '座標系 ●' : '座標系', disabled: fractal3d }]),
    ],
  )
  // 曲線になって格子線のタブが無くなったら、見た目のタブに戻す
  $effect(() => {
    if (!tabs.some((t) => t.id === tab && !t.disabled)) tab = 'look'
  })
  const groupName = $derived(groups.find((g) => g.id === groupId)?.name)

  /** 媒介変数に沿った格子線の分割数を変える。面の集まり（媒介変数4つ以上）は、面の2方向を同じ分割にする */
  /** 分割数の欄の鍵（面の集まりは u・v を同じ分割にするので 'uv'。App の itemField が同じ道で入れる） */
  const divisionKey = (axis: 'u' | 'v' | 'w') => `grid.division.${isSheets ? 'uv' : axis}`
  function setDivision(axis: 'u' | 'v' | 'w', n: number) {
    onGrid(isSheets ? { ...item.grid, u: n, v: n } : { ...item.grid, [axis]: n })
  }

  /** 進み具合で動かす変数の名前（\\theta などの LaTeX の名前も、θ のように出す） */
  const sweepName = (n: string) => prettyName(n.replace(/^\\(var)?/, ''))

  /** 積分の値を短く出す（有効 6 桁） */
  /** 色の段を付けられる見せ方か（IV2）: 2D の z = f の塗り分け・曲率の色・表示していない座標の値の色（等値面・断面の塗り分け） */
  /**
   * 3D の z = f(x, y) の曲面か。測地線（N3）の知らせ「（測地線が…で止まりました）」が式の説明に付いても同じ
   * （付くと高さの色・持ち上げの欄が消え、⚙ の「曲面の上の測地線を描く」が 89 px 上へ跳んでいた。#265）
   */
  const surfaceKind = $derived(isGraphSurface(item.kind))
  /** 高さの色を選べる行か（IV3）: 2D の z = f の塗り分けと、3D の z = f(x, y) の曲面（複素数の色分けをしていないとき） */
  const heightRow = $derived(
    (item.complexMode ?? 'off') === 'off' && ((flatView && /の値で塗り分け/.test(item.kind ?? '')) || (!flatView && surfaceKind)),
  )
  /** 平面へつぶせる行か（IV3）: 3D 表示の z = f(x, y) の曲面 */
  const liftRow = $derived(!flatView && surfaceKind)
  const bandable = $derived(
    (flatView && /の値で塗り分け/.test(item.kind ?? '') && (item.complexMode ?? 'off') === 'off') ||
      (heightRow && !!item.heightColor) ||
      (!flatView && !!item.curvature && !!item.curvatureAvailable) ||
      (hiddenCoords.length > 0 && (hidden.mode === 'layers' || hidden.mode === 'planes')),
  )
  const formatValue = (v: number) => (Math.abs(v) < 1e-12 ? '0' : Number(v.toPrecision(6)).toString().replace('-', '−'))
  /** 極限のパネルの数（値の表示と同じ書式。V1） */
  const limitNumber = (v: number) => Number.isFinite(v) ? formatNumber(v) : v < 0 ? '−∞' : '+∞'
  /** 極限の行の、lim の後に書いた式（数式の表示。#125）。書けなければ null（aₙ・f(x) と出す） */
  const limitBodyMarkup = $derived.by(() => {
    if (!item.limit && !item.multiLimit && !item.preimageLimit) return null
    const body = limitBody(item.latex)
    if (!body) return null
    try {
      return convertLatexToMarkup(fenceBareDelimiters(body), { macros: FIELD_MACROS })
    } catch {
      return null
    }
  })
  /**
   * 入れ子の …（\sqrt{2+\sqrt{2+\cdots}}）の行（文書 19 の EL3）: 計算エンジンが数列の極限（m 段の打ち切りの値）に書き直すので、
   * パネルの見出しは lim の式でなく書いた式のまま（数式の表示）。ほかの行は null
   */
  const nestMarkup = $derived.by(() => {
    // 級数のパネル（1 + \frac12 + \frac13 + \cdots の部分和 S_n）は書き直した Σ の見出しのまま。
    // 周期の上線の連分数 [1;\overline{2}] は … が無くても同じ（EL6）
    if (!item.limit?.sequence || item.limit.convergence || limitBody(item.latex) !== null || !/\\[lcv]?dots|\\ddots|…|⋯|⋱|\[[^\]]*;/.test(item.latex)) return null
    try {
      return convertLatexToMarkup(fenceBareDelimiters(item.latex), { macros: FIELD_MACROS })
    } catch {
      return null
    }
  })
  /** 振動する数列がくり返す値の文（「周期 2: 0.66266 と 0.13736 を交互に」。文書 19 の EL3） */
  const cycleText = (values: number[]) => {
    const items = values.map((v) => formatNumber(v, 5))
    return items.length === 2 ? `周期 2: ${items[0]} と ${items[1]} を交互に` : `周期 ${items.length}: ${items.join(', ')} をくり返す`
  }
  /** ベクトルの極限の行（文書 2 の X6）の、lim の後に組で書いた成分ごとの式（数式の表示）。組で書いていなければ null */
  const vectorComponentsMarkup = $derived.by(() => {
    if (!item.vectorLimit) return null
    // limitBody は \left ( のように空白を挟むので、組の括弧の形にそろえてから分ける
    const parts = splitTuple((limitBody(item.latex) ?? '').replace(/\\(left|right)\s+(?=[()])/g, '\\$1'))
    if (!parts || parts.length !== item.vectorLimit.parts.length) return null
    try {
      return parts.map((p) => convertLatexToMarkup(fenceBareDelimiters(p), { macros: FIELD_MACROS }))
    } catch {
      return null
    }
  })
  /**
   * 1 行に Σ^∞・広義積分だけを書いて値が出なかった行（文書 2 の X3）の、部分和 S_n・F(R) の式（数式の表示）。
   * 書けなければ null（S_n・F(R) の記号だけ出す）
   */
  const partialMarkup = $derived.by(() => {
    const c = item.limit?.convergence
    if (!c || !item.limit) return null
    const split = c.split === undefined ? undefined : formatNumber(c.split).replace('−', '-')
    const tex = partialLatex(item.latex, c.series, c.moving, split, item.limit.variable)
    if (!tex) return null
    try {
      return convertLatexToMarkup(fenceBareDelimiters(tex), { macros: FIELD_MACROS })
    } catch {
      return null
    }
  })
  /** 部分和の記号 S_n（ε–N の学習表示の式。∞ までの積は部分積 P_n。文書 19 の EL15） */
  const partialSymbol = $derived.by(() => {
    if (!item.limit?.convergence?.series) return null
    try {
      return convertLatexToMarkup(`${item.limit.convergence.product ? 'P' : 'S'}_{${item.limit.variable}}`, { macros: FIELD_MACROS })
    } catch {
      return null
    }
  })
  /** 誤差（小さい数は指数表記） */
  const formatError = (v: number) => {
    const a = Math.abs(v)
    if (a === 0) return '0'
    if (a >= 1e-3 && a < 1e5) return formatValue(v)
    const [m, e] = v.toExponential(2).split('e')
    return `${m.replace('-', '−')} × 10^${Number(e)}`.replace(/\^(-?\d+)/, (_, x) => [...String(x)].map((c) => '⁻⁰¹²³⁴⁵⁶⁷⁸⁹'['-0123456789'.indexOf(c)]).join(''))
  }

  // ---- 定積分の近似: n を 1 から増やしていく再生 ----
  let riemannPlaying = $state(false)
  let riemannTimer: ReturnType<typeof setInterval> | undefined
  function toggleRiemannPlay() {
    const r = integralView?.riemann
    if (!r?.method) return
    if (riemannPlaying) {
      riemannPlaying = false
      clearInterval(riemannTimer)
      return
    }
    riemannPlaying = true
    let n = r.n >= 64 ? 1 : r.n
    onRiemann?.(r.method, n)
    riemannTimer = setInterval(() => {
      const m = integralView?.riemann?.method
      // 増やし方は、小さい n はゆっくり、大きい n は速く（1, 2, 3, …, 10, 12, 14, …）
      n = n < 10 ? n + 1 : n < 32 ? n + 2 : n + 4
      if (!m || n > 64) {
        riemannPlaying = false
        clearInterval(riemannTimer)
        return
      }
      onRiemann?.(m, n)
    }, 450)
  }
  $effect(() => () => clearInterval(riemannTimer))
</script>

<!-- 線の太さ（点は点の大きさ）。線の行と、分野ごとの見方の絵だけの行 -->
{#snippet lineWidthRow()}
  <div class="sliders">
    <span class="label">{isComplexPoint || isRealPoint ? "点の大きさ" : "線の太さ"}</span>
    <input
      type="range"
      min="1"
      max="10"
      step="0.5"
      value={item.lineWidth}
      aria-label="線の太さ"
      disabled={bound('lineWidth')}
      title={bound('lineWidth') ? BOUND_TITLE : undefined}
      oninput={(e) => onLineWidth(e.currentTarget.valueAsNumber)}
    />
    <span class="value">
      <EditableValue
        chars={5} value={item.lineWidth} label="線の太さ" suffix=" px" onChange={onLineWidth} {...fieldProps('lineWidth')} />
    </span>
  </div>
{/snippet}

<!-- 小窓の表示範囲（空なら設定の表示範囲）と大きさ（文書 18 の PP3）: 小窓を出す点の行か、点の行が無い小窓で欄を持つ行（文書 25 の FV14a） -->
{#snippet paneFields(o: PaneFieldsView)}
  {#each o.axes as name, a (a)}
    <div class="param-range">
      <MathInput small value={o.range[2 * a]} placeholder={o.home[2 * a]} label="小窓の {name} の最小" onInput={(v) => onPaneRange?.(2 * a, v)} />
      <span>≤ {name} ≤</span>
      <MathInput small value={o.range[2 * a + 1]} placeholder={o.home[2 * a + 1]} label="小窓の {name} の最大" onInput={(v) => onPaneRange?.(2 * a + 1, v)} />
    </div>
  {/each}
  <!-- 欄の下の 1 行。a などの決めていない名前なら「a のスライダーを追加」（文書 20 の PF1。BF23 と同じボタン。⚙ の欄なので一覧の一番上に足す（D5）。2 行の高さの中に収める） -->
  <p class="hint pane-note two">
    {o.rangeNote}
    {#each addButtons(o.rangeMissing ?? [], o.range.join(' ')) as b (b.label)}
      <button type="button" class="pane-add" onclick={() => [...b.names].reverse().forEach((n) => (onFieldAddSlider ? onFieldAddSlider(n, false) : onAddSlider(n)))}>{b.label}</button>
    {/each}
  </p>
  <div class="sliders">
    <span class="label">小窓の大きさ</span>
    <select
      value={o.size}
      aria-label="小窓の大きさ"
      onchange={(e) => {
        const v = e.currentTarget.value
        onPaneSize?.(v === 'm' || v === 'l' ? v : 's')
      }}
    >
      <option value="s">小（240 × 180）</option>
      <option value="m">中（360 × 270）</option>
      <option value="l">大（480 × 360）</option>
    </select>
  </div>
  <p class="hint pane-note">{o.narrow ? '狭い画面では、どれも 160 × 120 で出します' : ''}</p>
{/snippet}

<!--
  数の欄を式で決めているときの、欄の下の 1 行（文書 20 の PF2。値か、誤りと「a のスライダーを追加」）。
  inRow: 行の中の欄（x₀・n・断面の値。スライダーは行のすぐ上に足す）。⚙ の欄は一番上に足し、「a のスライダーは式の一覧にあります」（D10）
-->
{#snippet fieldLineRows(keys: string[], inRow: boolean)}
  {#if keys.length > 0}
    <!-- 誤り（ボタン付き）の行と値の行で折り返しの数が違っても、一度出た高さは下げない（ボタンを押して行が縮むと、
         下の端まで送った ⚙ の中身が下がる。欄を外したときだけ下げる） -->
    <div class="field-lines" use:keepTallest={keys.join('|')}>
      {#each keys as key (key)}
        <FieldExprLine
          label={itemFieldLabel(key, gridAxisName, prettyName)}
          latex={item.fieldExprs?.[key] ?? ''}
          state={item.fieldState?.[key]}
          onAddSlider={(n) => onFieldAddSlider?.(n, inRow)}
          listNote={!inRow}
        />
      {/each}
    </div>
  {/if}
{/snippet}

<!-- 値の行（押すと桁が変わる・長押しでコピー）。写し（#281）にも使う -->
{#snippet valueRow(shown: ShownText)}
  <p class="shown-row">
    <output class="shown" aria-live="polite">
      {#if shown.relation}<span class="rel">{shown.relation}</span>{/if}
      <button type="button" class="shown-text" title={valueCopied ? 'コピーしました' : `押すと、値の桁を ${valueDigits ? '10 → 17 → 50' : '10 → 17'} 桁の順に切り替えます（整数のような短い値は同じ表示のまま。長押しでコピー）`}
        onpointerdown={() => valuePressStart(shown.text)} onpointerup={valuePressEnd} onpointerleave={valuePressEnd} onpointercancel={valuePressEnd}
        onclick={valueToggle}>{valueCopied ? 'コピーしました' : shown.text}</button>
    </output>
  </p>
{/snippet}

<!-- 点の群を動かす見せ方（文書 3 の F5）の ⚙: 見せ方の選択。選んでも、この項目とすぐ下の色のずれ（両方の見せ方で使う）は動かない -->
{#snippet relationPart(part: RelationPart)}
  <!-- 性質 1 つ（文書 13 の RL7）。✗ の語は押せる（印を出す・消す）。押した状態は色だけで示し、文字と幅は変えない -->
  <span class="part" class:refuted={part.grade === GRADE.refuted} class:proved={part.grade === GRADE.proved}>
    {#if part.grade === GRADE.refuted && flatView && onRelationWitness}
      <button
        type="button"
        class="witness"
        aria-pressed={item.relation?.witness === part.k}
        title="反例の点を図に出す（もう一度押すと消す）"
        onclick={() => onRelationWitness(part.k)}>{part.lead}</button
      >{part.rest}
    {:else}
      {part.lead}{part.rest}
    {/if}
  </span>
{/snippet}

{#snippet motionSwitch(fixedText: string)}
  <div class="complex-mode">
    <span class="label">見せ方</span>
    <select
      value={item.fractal?.motion ? 'motion' : 'fixed'}
      aria-label="見せ方（固定の塗り・点を反復で動かす）"
      onchange={(e) => onFractal?.({ motion: e.currentTarget.value === 'motion' ? true : undefined })}
    >
      <option value="fixed">固定（{fixedText}）</option>
      <option value="motion">動き（点を反復で動かす）</option>
    </select>
  </div>
{/snippet}

<!-- 動きの見せ方の項目: 点の色（ニュートン法の行だけ）・始めの点の範囲・横と縦の数（上限なし。100 万点を超えたら一言。決めたこと 3） -->
{#snippet motionItems(newton: boolean)}
  {@const box = iterateBox(item.fractal?.box)}
  {@const shown = box ?? defaultIterateBox([domain.xmin, domain.xmax, domain.ymin, domain.ymax])}
  {@const grid = iterateGrid(item.fractal?.grid)}
  {#if newton}
    <div class="complex-mode">
      <span class="label">点の色</span>
      <select
        value={item.fractal?.color === 'root' ? 'root' : 'arg'}
        aria-label="点の色"
        onchange={(e) => onFractal?.({ color: e.currentTarget.value === 'root' ? 'root' : undefined })}
      >
        <option value="arg">始めの位置の向き</option>
        <option value="root">収束する根</option>
      </select>
    </div>
  {/if}
  <label class="check">
    <!-- 表示範囲に合わせる（自動）に戻すと、範囲の欄の式も外す（⟲ と同じ。文書 20 の PF3） -->
    <input
      type="checkbox"
      checked={!box}
      onchange={(e) => {
        if (e.currentTarget.checked) for (let k = 0; k < 4; k++) onFieldExpr?.(`fractal.box.${k}`, null)
        onFractal?.({ box: e.currentTarget.checked ? undefined : shown })
      }}
    />
    始めの点の範囲を表示範囲に入る正方形にする
  </label>
  <div class="iterate-box" role="group" aria-label="始めの点の範囲">
    {#each [['x₀', 0], ['x₁', 1], ['y₀', 2], ['y₁', 3]] as [name, k] (k)}
      <label>
        <span>{name}</span>
        <EditableValue
          chars={5}
          value={Number(shown[k as number].toPrecision(6))}
          disabled={!box}
          label="始めの点の範囲の {name}"
          onChange={(v) => {
            const next = [...shown] as [number, number, number, number]
            next[k as number] = v
            if (next[1] > next[0] && next[3] > next[2]) onFractal?.({ box: next })
          }}
          {...fieldProps(`fractal.box.${k}`)}
        />
      </label>
    {/each}
  </div>
  <div class="iterate-box" role="group" aria-label="始めの点の数">
    {#each [['横', 0], ['縦', 1]] as [name, k] (k)}
      <label>
        <span>{name}</span>
        <EditableValue
          chars={5}
          value={grid[k as number]}
          label="始めの点の{name}の数"
          onChange={(v) => {
            const next = [...grid] as [number, number]
            next[k as number] = v
            onFractal?.({ grid: next })
          }}
          {...fieldProps(`fractal.grid.${k}`)}
        />
      </label>
    {/each}
    <span class="iterate-count">{(grid[0] * grid[1]).toLocaleString()} 点</span>
  </div>
  {#if grid[0] * grid[1] > ITERATE_WARN_POINTS}
    <p class="hint">点が 100 万を超えています。重くなることがあります</p>
  {/if}
{/snippet}


<li class="item" class:has-error={!!item.error && !waiting && (!!awaited || !trouble?.quiet)} class:dragging class:in-folder={!!item.folder}
  data-draft={draft ? '' : undefined} data-item-id={draft ? undefined : item.id}>
  <div class="gutter">
    {#if draft}
      <span class="draft-index">{index + 1}</span>
    {:else}
      <!-- 並べ替えのつまみ（上下にドラッグして式の順番を変える。焦点を当てて Alt+↑↓ でも動く。#271） -->
      <span
        class="index"
        role="button"
        tabindex="0"
        aria-label="式 {index + 1} を動かす（上下にドラッグ・Alt+↑↓）"
        title="上下にドラッグして並べ替え（Alt+↑↓ でも動きます）"
        onpointerdown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId)
          onDrag('start', e)
        }}
        onpointermove={(e) => onDrag('move', e)}
        onpointerup={(e) => onDrag('end', e)}
        onpointercancel={(e) => onDrag('end', e)}
        onkeydown={(e) => {
          if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') || !onStep) return
          e.preventDefault()
          onStep(e.key === 'ArrowUp' ? -1 : 1)
        }}
      >
        <span class="grip">⋮⋮</span>
        {index + 1}
      </span>
      {#if !item.param}
        <button
        class="swatch"
        class:off={!item.visible}
        style:--c={item.color}
        title={item.visible ? '非表示にする' : '表示する'}
        aria-label={item.visible ? '非表示にする' : '表示する'}
        onclick={onToggle}
      ></button>
      {/if}
    {/if}
  </div>

  <div class="actions">
    <button type="button" class="icon source-toggle" class:active={editingSource}
      aria-pressed={editingSource} aria-label="LaTeX ソース" title={editingSource ? '数式の欄に戻す' : '式を LaTeX の文で書く'} onclick={toggleSource}>LaTeX<span> ソース</span></button>
    {#if !editingSource}
      <button
        class="icon keyboard-icon"
        title="数式キーボードの開閉"
        aria-label="数式キーボードの開閉"
        onpointerdown={(e) => e.preventDefault()}
        onclick={() => (showVertical && parts ? componentInputs[0] : expressionInput)?.toggleVirtualKeyboard()}
      >
        <svg aria-hidden="true" width="20" height="14" viewBox="0 0 22 16" fill="none" stroke="currentColor" stroke-width="1.4">
          <rect x="1" y="2" width="20" height="12" rx="2" />
          <path d="M4 6h2m2 0h2m2 0h2m2 0h2M4 10h2m2 0h6m2 0h2" />
        </svg>
      </button>
    {/if}
    {#if !draft}
      {#if !item.param}
        <button
        class="icon settings-icon"
        class:active={item.showSettings}
        bind:this={settingsButton}
        title="式の設定（見た目・格子線・回転・座標系）"
        aria-label="式の設定"
        aria-expanded={item.showSettings}
        aria-controls={item.showSettings ? `row-settings-${item.id}` : undefined}
        onclick={onToggleSettings}>⚙</button
      >
      {/if}
      <button
        class="icon folder-icon"
        class:active={choosingFolder}
        title="フォルダに入れる・出す"
        aria-label="フォルダに入れる・出す"
        aria-expanded={choosingFolder}
        onclick={() => (choosingFolder = !choosingFolder)}>▤</button
      >
      <button class="icon" title="複製（すぐ下に同じ式を足す）" aria-label="複製" onclick={onDuplicate}>⧉</button>
      <button class="icon" title="サンプルに入れる" aria-label="サンプルに入れる" onclick={onRegister}>☆</button>
      <button class="icon" title="削除" aria-label="削除" onclick={onRemove}>×</button>
    {/if}
  </div>

  <div class="body">
    {#if editingSource}
      <textarea
        class="latex-source"
        bind:this={sourceInput}
        aria-label={draft ? '新しい式の LaTeX ソース' : `式 ${index + 1} の LaTeX ソース`}
        rows="3"
        maxlength={MAX_MATH_PASTE_LENGTH}
        spellcheck="false"
        autocapitalize="off"
        autocomplete="off"
        value={source}
        oninput={(e) => editSource(e.currentTarget.value)}
        oncompositionstart={sourceCompositionStart}
        oncompositionupdate={sourceCompositionUpdate}
        oncompositionend={sourceCompositionEnd}
        onclick={sourceTapped}
      ></textarea>
      <div class="source-preview">
        <div class="hint">数式プレビュー</div>
        {#if sourcePreview}
          <div class="preview-math" role="math" aria-label={item.latex}>{@html sourcePreview}</div>
        {:else if sourcePreview === null}
          <p class="hint">プレビューを表示できません</p>
        {/if}
      </div>
    {:else if showVertical && parts}
      <!-- 媒介変数表示: 成分ごとに縦に並べる -->
      <div class="components">
        {#each parts as part, k (k)}
          <div class="component">
            <span class="name">{prettyName(coordName(k))} =</span>
            <MathInput
              bind:this={componentInputs[k]}
              value={part}
              label="{prettyName(coordName(k))} 成分"
              keyboardToggle={false}
              autofocus={item.autofocus && k === 0}
              onInput={(v) => setPart(k, v)}
              onFocusChange={(f) => {
                if (f) onFocusRow?.()
                else onBlurRow?.()
              }}
              {onEnter}
            />
          </div>
        {/each}
      </div>
      <div class="part-actions">
        {#if parts.length < MAX_DIMS}
          <button class="link" onclick={addPart} title="次の座標の成分を足す（次元が足りなければ増やす）"
            >＋ {prettyName(coordName(parts.length))} 成分を追加</button>
        {/if}
        {#if parts.length > 2}
          <button class="link" onclick={removePart}>− {prettyName(coordName(parts.length - 1))} 成分を消す</button>
        {/if}
        <button class="link" onclick={onToggleVertical}>1行で編集</button>
      </div>
    {:else}
      <MathInput
        bind:this={expressionInput}
        value={item.latex}
        label={draft ? '新しい式' : `式 ${index + 1}`}
        placeholder={draft ? '' : 'z=\\sin x\\cos y'}
        autofocus={item.autofocus}
        keyboardToggle={false}
        onInput={(v) => onInput(v)}
        onFocusChange={(f) => {
          editingLine = f
          if (f) onFocusRow?.()
          else onBlurRow?.()
        }}
        {onEnter}
      />
      {#if parts && !item.vertical && !spaceRow}
        <button class="link" onclick={onToggleVertical}>縦に並べる</button>
      {/if}
    {/if}
    <!-- 見せ方の帯は、行の種類で出入りする。スライダーで種類が変わっても（平面が直線に落ちるなど）、下の行が動かないように高さを保つ -->
    <div class="outcome" use:steadyHeight={steadyKey}>
    <!-- 複素の時間・経路の図のボタン: 押すと下の欄（初期値・展開の帯・▶）が出入りするので、式のすぐ下に（押した所が動かない） -->
    {#if !draft && motion}<MotionButton {item} {motion} {onView} />{/if}
    {#if !draft}<ViewAbove {item} {onView} ask={onAskView} field={fieldProps} />{/if}
    {#if multiSource && multiView}
      {@const hiddenColor = hiddenColorOf(item.kind)}
      <MultiStrip source={multiSource} row={item.multiRow} levels={multiView.levels} ranged={paramNames.length > 0} range={multiView.range} hidden={multiView.dims > 3 ? hiddenColor?.name : undefined} onChoose={multiView.onChoose} onLevel={multiView.onLevel} onAt={multiView.onAt} open={multiView.open} onOpen={multiView.onOpen}>
        {#if hiddenColor}<ValueBar scale={{ range: [textNumber(hiddenColor.lo), textNumber(hiddenColor.hi)], map: 'viridis', base: item.color }} />{:else if scaleHere}{@render valueColors()}{/if}
      </MultiStrip>
    {/if}
    {#if complexStrip && onComplexRow && onComplexView}
      <ComplexStrip view={viewOf(item)} hint={complexHint} readout={complexReadout} unread={!!item.error?.startsWith('z を含む式は')} onSwitch={onComplexRow} onView={onComplexView} />
    {/if}
    {#if !draft}<HistoriesToggle {item} {onView} />{/if}
    <!-- 多項式の項と根（views/polynomialRow.ts）: 押すと行の種類が変わり、下の見せ方の帯が出入りするので、その上に -->
    {#if polynomial && !draft}<PolynomialButton {item} picture={polynomial} {onView} />{/if}
    <!-- 積分方程式の行は、解の図と核の図で行の種類が変わる。ここが出入りすると、下の「積分核の図」のボタンが動くので出さない（⚙ にはある） -->
    {#if (viewChoices || complexButton) && item.visible && item.scene?.feature !== 'kernel'}
      <ViewStrip group={viewChoices} complex={complexButton ? !!item.complexCoords : undefined} onComplex={onComplexCoords} shadow={complexButton && onComplexShadow ? !!item.complexShadow : undefined} onShadow={onComplexShadow} onPick={pickView} coords={cutCoords} range={cutRange} ranged={hidden.mode === 'slice' ? !!hidden.shell : hidden.mode !== 'field' && hidden.mode !== 'fog'} onSlice={(k, v) => onCut?.(k, v)} playing={playingCuts} onPlay={onPlayCut} onHome={(k) => onHomeCut?.(k)} onSpan={(k, span) => onSpan?.(k, span)} />
    {/if}
    </div>
    <!-- 積分の範囲（∬_D の D）。式には名前だけを書き、範囲はここに書く。同じ名前は、どの式でも同じ範囲 -->
    {#each regionNames as name (name)}
      <div class="region">
        <span class="name">{regionLabel(name)} =</span>
        <MathInput
          small
          keyboardToggle={false}
          value={regions[name] ?? ''}
          label="積分の範囲 {regionLabel(name)}"
          placeholder={'\\left\\{\\left(x,y\\right)\\mid x^2+y^2<1\\right\\}'}
          onInput={(v) => onRegion(name, v)}
        />
        <button
          class="region-show"
          class:on={name in regionViews}
          style:--region-color={regionViews[name]?.color}
          aria-pressed={name in regionViews}
          title={name in regionViews ? 'この範囲をグラフから消す' : 'この範囲をグラフに描く'}
          onclick={() => onRegionShow(name)}>表示</button>
        <label class="region-rev" title="この範囲の向きを逆にする（向きのある積分 ∫_C F · dr・∬_S F · dS・∮_∂S は −1 倍。式に −{regionLabel(name)} と書いても同じ）">
          <input
            type="checkbox"
            checked={reversedRegions.includes(name)}
            aria-label="範囲 {regionLabel(name)} の向きを逆にする"
            onchange={(e) => onRegionReverse?.(name, e.currentTarget.checked)}
          />逆向き
        </label>
      </div>
    {/each}
    <!-- 積分を描く: 被積分関数を、積分する範囲の上に描く（面積・体積が積分の値になる図形）。値によって出入りするので、下の「計算の結果」と同じに高さを留める -->
    <div class="outcome" use:steadyHeight={steadyKey}>
    {#if pictured || integralView}
      <div class="integral">
        {#if undrawn && !integralView}
          <span class="undrawn">{undrawn}</span>
        {:else}
          <button
            class="region-show"
            class:on={!!integralView}
            style:--region-color={integralView?.color}
            aria-pressed={!!integralView}
            title={integralView ? '積分の図を非表示にする' : '被積分関数を、積分する範囲の上に描く（面積・体積が積分の値になる図形）'}
            onclick={onIntegralShow}>∫ 積分を描く</button>
        {/if}
        <!-- 積分方程式の行: 核の図と解の図を切り替える（押しても字と位置は変わらない。細かい項目は ⚙ の KernelSettings） -->
        {#if isKernelRow(item)}
          <button class="region-show" class:on={kernelShown(item)} style:--region-color={item.color} aria-pressed={kernelShown(item)} title={kernelShown(item) ? '解の図に戻す' : '積分核 K(x, y) の図に替える（1 行の面積・展開は ⚙ で選ぶ）'} onclick={() => onView(kernelToggle(item))}>積分核の図</button>
        {/if}
        <!-- 積分が 2 つ以上なら、図・途中の値・近似を当てる積分を選ぶ（1 つだけ。#198） -->
        {#if targets.length > 1 && onIntegralTarget}
          <span class="riemann-methods integral-targets" role="group" aria-label="描く積分">
            {#each targets as t (t.index)}
              <button
                class="riemann-chip"
                class:on={t.index === targetIndex}
                aria-pressed={t.index === targetIndex}
                title="{t.kind ? `${t.kind}: ` : ''}{t.label}"
                onclick={() => onIntegralTarget(t.index)}>{integralName(t.index)}</button
              >
            {/each}
          </span>
        {/if}
        <!-- 積分記号の下に直接書いた範囲も、名前で書いた範囲と同じように描ける -->
        {#each undrawn ? [] : inlineNames as name, k (name)}
          <button
            class="region-show"
            class:on={name in regionViews}
            style:--region-color={regionViews[name]?.color}
            aria-pressed={name in regionViews}
            title={name in regionViews ? '積分の範囲をグラフから消す' : '積分記号の下に書いた範囲をグラフに描く'}
            onclick={() => onRegionShow(name)}
            >範囲を表示{inlineNames.length > 1 ? ` ${k + 1}` : ''}</button
          >
        {/each}
        {#if partner && onAddPartner}
          <button type="button" class="region-show" title="定理の相手側の積分を、この行のすぐ下に足す" onclick={onAddPartner}>相手側を行に追加</button>
        {/if}
        {#if !undrawn && onRegionSum && regionSum(item.latex)}
          <button type="button" class="region-show" title="分割 Δ・代表点 ζ・リーマン和 R の行を、この行の下に足す（柱・短冊・接する小片で足す）" onclick={onRegionSum}>この和を行に追加</button>
        {/if}
      </div>
      {#if integralView && !integralView.error && integralView.valueColor !== undefined && onIntegralColor}
        <!-- 線積分の図: 曲線の上の幕（図形）か、曲線を被積分関数の値の色で塗るか -->
        <div class="riemann-methods" role="group" aria-label="線積分の図の描き方">
          <span class="riemann-title">図</span>
          <button
            class="riemann-chip"
            class:on={!integralView.valueColor}
            aria-pressed={!integralView.valueColor}
            title="曲線の上に、被積分関数の値を高さとする幕を立てる（符号付き面積が積分の値）"
            onclick={() => onIntegralColor(false)}>図形</button
          >
          <button
            class="riemann-chip"
            class:on={integralView.valueColor}
            aria-pressed={integralView.valueColor}
            title="曲線を、被積分関数の値の色で塗る（赤は正・青は負、白は 0）"
            onclick={() => onIntegralColor(true)}>値の色</button
          >
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.arrows !== undefined && onIntegralArrows}
        <!-- ベクトル場・接線・境界の向きなどの矢印（消すと、経路だけがはっきり見える） -->
        <div class="riemann-methods" role="group" aria-label="積分の図の矢印">
          <span class="riemann-title">矢印</span>
          <button class="riemann-chip" class:on={integralView.arrows} aria-pressed={integralView.arrows} title="ベクトル場（この積分が使う場の行も）・接線・法線・回る向きの矢印を出す" onclick={() => onIntegralArrows(true)}>表示</button>
          <button class="riemann-chip" class:on={!integralView.arrows} aria-pressed={!integralView.arrows} title="矢印を全部消す（この積分が使うベクトル場の行の矢印も。経路だけを見る）" onclick={() => onIntegralArrows(false)}>非表示</button>
        </div>
      {/if}
      {#if integralView?.field && !integralView.error}
        <!-- 体積分: 領域の中の値の色。切り欠き（不透明で、色 = 値）か霧か -->
        {@const f = integralView.field}
        {#if !flatView}
          <div class="riemann-methods" role="group" aria-label="体積分の見せ方">
            <span class="riemann-title">図</span>
            <button class="riemann-chip" class:on={f.look === 'shells'} aria-pressed={f.look === 'shells'} title="値の目盛りごとの等値面を半透明で重ね、内部まで表示する（色 = 値）" onclick={() => onVolumeLook?.('shells')}>透かし</button>
            <button class="riemann-chip" class:on={f.look === 'cut'} aria-pressed={f.look === 'cut'} title="領域を値の色で塗り、手前の角を切り開いて中を見せる（色 = 値）" onclick={() => onVolumeLook?.('cut')}>切り欠き</button>
            <button class="riemann-chip" class:on={f.look === 'grains'} aria-pressed={f.look === 'grains'} title="領域を小さな立方体に分け、1 つずつ球で表す。色 = 値、球の体積 ∝ |f| ΔV（足し合わせると積分の値に近づく）" onclick={() => onVolumeLook?.('grains')}>粒</button>
            <button class="riemann-chip" class:on={f.look === 'fog'} aria-pressed={f.look === 'fog'} title="値に色と濃さを付けて重ねる" onclick={() => onVolumeLook?.('fog')}>霧</button>
          </div>
        {/if}
        <ValueColors
          name={sightOf(item.view) && !flatView ? SIGHTS.find((s) => s.id === sightOf(item.view))?.bar : "f"}
          scale={f.scale ?? null}
          at={valueAt}
          base={item.color}
          colors={item.valueColors}
          onColors={(c) => onValueColors?.(c)}
          cut={!flatView && f.look === 'cut' && onCutDepth ? { value: item.cutDepth ?? CUT_DEPTH, home: CUT_DEPTH, set: onCutDepth } : undefined}
        />
      {/if}
      {#if integralView && !integralView.error && (integralBandsAvailable || integralView.flatten || integralView.valueColor !== undefined) && onIntegralBands}
        <!-- 値の色の段（IV2）: なめらかな色か、きりの良い値で区切った段（帯）か。形は作り直さない -->
        <div class="riemann-methods" role="group" aria-label="値の色の段">
          <span class="riemann-title">色</span>
          <button
            class="riemann-chip"
            class:on={!integralView.bands}
            aria-pressed={!integralView.bands}
            disabled={!integralBandsAvailable}
            title="値をなめらかな色で塗る"
            onclick={() => onIntegralBands(undefined)}>なめらか</button
          >
          <button
            class="riemann-chip"
            class:on={!!integralView.bands}
            aria-pressed={!!integralView.bands}
            disabled={!integralBandsAvailable}
            title="色をきりの良い値（1, 2, 2.5, 5 × 10ⁿ の倍数）で区切った段にし、境に細い線を引く（地図の等高線のように「ここから先は 0.5 以上」と読める）"
            onclick={() => onIntegralBands(BANDS_DEFAULT)}>帯</button
          >
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.story && onIntegralStory}
        {@const sto = integralView.story}
        <!-- 通して再生（IV6）: 平面を塗る → 経路を引く → 持ち上げる → 曲面を薄くする → 広げる を 1 つの ▶ で。計算し直さない -->
        <div class="riemann-methods story" role="group" aria-label="通して再生">
          <button
            class="sweep-play"
            class:on={sto.playing}
            onclick={() => onIntegralStory()}
            aria-label={sto.playing ? '止める' : '通して再生する'}
            title={sto.playing
              ? '止める（持ち上げ・広げる・曲面の濃さは止めた所のまま）'
              : '平面を被積分関数の色で塗る → 経路を引く → 値を高さにして持ち上げる → 曲面を薄くして幕だけ残す → 幕をまっすぐに広げる、を順に動かす（広げた図で止まる）'}>{sto.playing ? '❚❚' : '▶'}</button
          >
          <span class="riemann-title">通して再生</span>
          {#each STORY_SPEEDS as v (v)}
            <button
              class="riemann-chip"
              class:on={sto.speed === v}
              aria-pressed={sto.speed === v}
              title="再生の速さ {v === 0.5 ? '½' : v} 倍"
              onclick={() => onIntegralStorySpeed?.(v)}>{v === 0.5 ? '½' : v}×</button
            >
          {/each}
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.surface !== undefined && onIntegralSurface}
        <!-- 被積分関数の曲面（IV6）: 濃さ 0 で出さない（既定）。幕・立体と同じ高さの色・同じ持ち上げ。計算し直さない -->
        <div class="integral-sweep">
          <span class="sweep-name" title="被積分関数 z = f(x, y) の曲面の濃さ（0 で出さない）。幕の上の縁・立体の上の面が、この曲面に乗る">曲面</span>
          <input
            type="range"
            min="0"
            max="1"
            step="0.01"
            value={integralView.surface}
            aria-label="被積分関数の曲面の濃さ（0 で出さない）"
            oninput={(e) => onIntegralSurface(e.currentTarget.valueAsNumber)}
          />
          <span class="sweep-pct">{integralView.surface.toFixed(2)}</span>
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.lift !== undefined && onIntegralLift}
        <!-- 持ち上げ（IV3）: 図（幕・立体）を高さ 0 から縦に λ 倍して描く。計算し直さない -->
        <div class="integral-sweep">
          <span class="sweep-name" title="図の高さを何倍にして描くか（0 で平ら、1 で元の高さ）">持ち上げ</span>
          <input
            type="range"
            min="0"
            max="1"
            step="0.005"
            value={integralView.lift}
            aria-label="積分の図の持ち上げ（0 で平ら、1 で元の高さ）"
            oninput={(e) => onIntegralLift(e.currentTarget.valueAsNumber)}
          />
          <span class="sweep-pct">{integralView.lift.toFixed(2)}</span>
          <button
            class="sweep-play"
            class:on={integralView.liftPlaying}
            onclick={() => onIntegralLiftPlay?.()}
            aria-label={integralView.liftPlaying ? '止める' : '持ち上げを再生する'}
            title={playOnce(!!integralView.liftPlaying, '0（平ら）', '1（元の高さ）', 4)}>{integralView.liftPlaying ? '❚❚' : '▶'}</button
          >
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.flatten && onIntegralFlatten}
        {@const fl = integralView.flatten}
        <!-- 面積分の曲面を (u, v) の長方形へ平らに広げる（IV8）: 頂点の位置を混ぜるだけで、計算し直さない。色は f・J・f · J（D15） -->
        <div class="riemann-methods" role="group" aria-label="面積分の曲面の色の種類">
          <span class="riemann-title">色</span>
          {#each [{ k: 'f', label: 'f', title: '被積分関数 f の値の色（F · dS なら法線の成分 F · n）' }, { k: 'stretch', label: '伸び J', title: '面積の伸び J = |r_u × r_v|: (u, v) の小さな升が、曲面の上で何倍の面積になるか（紫は 0、黄ほど大きい）' }, { k: 'both', label: 'f · J', title: 'f と面積の伸び J の積。(u, v) の長方形の上で du dv について足すと、面積分の値' }] as const as c (c.k)}
            <button class="riemann-chip" class:on={fl.kind === c.k} aria-pressed={fl.kind === c.k} title={c.title} onclick={() => onIntegralValueKind?.(c.k)}>{c.label}</button>
          {/each}
        </div>
        <div class="integral-sweep">
          <span class="sweep-name" title="曲面を、媒介変数 (u, v) の長方形へ平らに戻す（0 で元の曲面、1 で長方形）">平らに広げる</span>
          <input
            type="range"
            min="0"
            max="1"
            step="0.005"
            value={fl.s}
            aria-label="面積分の曲面を (u, v) の長方形へ平らに広げる割合（0 で元の曲面、1 で長方形）"
            oninput={(e) => onIntegralFlatten(e.currentTarget.valueAsNumber)}
          />
          <span class="sweep-pct">{fl.s.toFixed(2)}</span>
          <button
            class="sweep-play"
            class:on={fl.playing}
            onclick={() => onIntegralFlattenPlay?.()}
            aria-label={fl.playing ? '止める' : '平らに広げるのを再生する'}
            title={playOnce(fl.playing, '0（元の曲面）', '1（(u, v) の長方形）', 4)}>{fl.playing ? '❚❚' : '▶'}</button
          >
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.unroll && onIntegralUnroll}
        {@const un = integralView.unroll}
        <!-- 幕を広げる（IV5）: 線分の長さを変えずに曲がりだけを (1 − μ) 倍にして伸ばす（面積 = 積分の値のまま）。計算し直さない -->
        <div class="integral-sweep">
          <span
            class="sweep-name"
            title="幕を、長さを変えずにまっすぐに伸ばす（0 で元の幕、1 で曲線に沿った長さ s を横軸にしたグラフ）">広げる</span
          >
          <input
            type="range"
            min="0"
            max="1"
            step="0.005"
            value={un.mu}
            aria-label="線積分の幕を広げる割合（0 で元の幕、1 でまっすぐ）"
            oninput={(e) => onIntegralUnroll(e.currentTarget.valueAsNumber)}
          />
          <span class="sweep-pct">{un.mu.toFixed(2)}</span>
          <button
            class="sweep-play"
            class:on={un.playing}
            onclick={() => onIntegralUnrollPlay?.()}
            aria-label={un.playing ? '止める' : '幕を広げるのを再生する'}
            title={playOnce(un.playing, '0（元の幕）', '1（まっすぐ）', 4)}>{un.playing ? '❚❚' : '▶'}</button
          >
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.accum && onAccumAt}
        {@const ac = integralView.accum}
        <!-- 累積関数 F(x) = ∫_a^x f(t) dt の図: x₀ を動かすと、面積・点・接線が一緒に動く（#167） -->
        <div class="integral-sweep">
          <span class="sweep-name" title="累積関数 F(x) の x の値（積分の端の x に入れる数）">x₀</span>
          <input
            type="range"
            min={ac.min}
            max={ac.max}
            step={(ac.max - ac.min) / 1000}
            value={ac.at}
            aria-label="累積関数の図の x₀"
            disabled={bound('accumAt')}
            title={bound('accumAt') ? BOUND_TITLE : undefined}
            oninput={(e) => onAccumAt(e.currentTarget.valueAsNumber)}
          />
          <EditableValue chars={6} value={Number(ac.at.toPrecision(4))} label="x₀" onChange={(v) => onAccumAt(v)} {...fieldProps('accumAt')} />
          <button
            class="sweep-play"
            class:on={integralView.playing}
            disabled={bound('accumAt')}
            onclick={onIntegralPlay}
            aria-label={integralView.playing ? '止める' : 'x₀ を動かす'}
            title={playFromStart(integralView.playing, 'x₀ を横の表示範囲の左の端', '右の端', '6 秒')}>{integralView.playing ? '❚❚' : '▶'}</button
          >
        </div>
        {@render fieldLineRows(fieldLines('accum'), true)}
      {/if}
      {#if integralView && !integralView.error && integralView.sweep}
        <!-- 進み具合: 積分の範囲を、下の端から途中までにする（学習用。値は途中までの積分） -->
        <div class="integral-sweep">
          <span class="sweep-name" title="積分の範囲の、この変数を下の端から動かす">{sweepName(integralView.sweep)}</span>
          <input
            type="range"
            min="0"
            max="1"
            step="0.005"
            value={integralView.progress}
            aria-label="積分の図の進み具合（{integralView.sweep} の範囲の何割まで）"
            oninput={(e) => onIntegralProgress(e.currentTarget.valueAsNumber)}
          />
          <span class="sweep-pct">{Math.round(integralView.progress * 100)}%</span>
          <button
            class="sweep-play"
            class:on={integralView.playing}
            onclick={onIntegralPlay}
            aria-label={integralView.playing ? '止める' : '進み具合を再生する'}
            title={playOnce(integralView.playing, '0%', '100%', 6)}>{integralView.playing ? '❚❚' : '▶'}</button
          >
        </div>
      {/if}
      {#if integralView && !integralView.error && integralView.riemann && onRiemann}
        {@const r = integralView.riemann}
        <!-- 定積分の近似（リーマン和・台形則・シンプソン則）: 図と、近似の値・正確な値・誤差 -->
        <div class="riemann">
          <div class="riemann-methods" role="group" aria-label="定積分の近似の方法">
            <span class="riemann-title">{integralView.target && integralView.target.count > 1 ? `${integralName(integralView.target.index)} の近似` : '近似'}</span>
            <button class="riemann-chip" class:on={r.method === null} aria-pressed={r.method === null} onclick={() => onRiemann(null, r.n)}>なし</button>
            {#each RIEMANN_METHODS as m (m.id)}
              <button
                class="riemann-chip"
                class:on={r.method === m.id}
                aria-pressed={r.method === m.id}
                title="{m.label}{m.id === 'trap' || m.id === 'simpson' ? '' : 'のリーマン和'}（誤差は {m.order}）"
                onclick={() => onRiemann(m.id, r.n)}>{m.label}</button
              >
            {/each}
          </div>
          {#if r.method}
            <div class="integral-sweep">
              <span class="sweep-name" title="区間を n 等分する">n</span>
              <input
                type="range"
                min="1"
                max="64"
                step="1"
                value={Math.min(64, r.n)}
                aria-label="分割数 n"
                disabled={bound('riemann.n')}
                title={bound('riemann.n') ? BOUND_TITLE : undefined}
                oninput={(e) => onRiemann(r.method, e.currentTarget.valueAsNumber)}
              />
              <EditableValue
                chars={4}
                value={r.n}
                label="分割数 n"
                onChange={(v) => onRiemann(r.method, v)}
                {...fieldProps('riemann.n')}
                onExpr={onFieldExpr
                  ? (l) => {
                      // ▶ で n を増やしている途中に式を書いたら止める（欄と ▶ が同じ値を取り合わない）
                      if (l !== null && riemannPlaying) toggleRiemannPlay()
                      onFieldExpr('riemann.n', l)
                    }
                  : undefined}
              />
              <button
                class="sweep-play"
                class:on={riemannPlaying}
                disabled={bound('riemann.n')}
                onclick={toggleRiemannPlay}
                aria-label={riemannPlaying ? '止める' : 'n を増やしていく'}
                title={riemannPlaying ? '止める' : '今の n から 64 まで増やして止まる（64 以上のときは 1 から）'}>{riemannPlaying ? '❚❚' : '▶'}</button
              >
            </div>
            {@render fieldLineRows(fieldLines('riemann'), true)}
            {#if onRiemannRows}
              <!-- 和を行にする（文書 28 の 2.5）。代表点の無い方法では薄くするだけ（n のつまみの下の場所は変わらない） -->
              <button
                type="button"
                class="region-show"
                disabled={r.method === 'trap' || r.method === 'simpson'}
                title={r.method === 'trap' || r.method === 'simpson' ? '左端・右端・中点の和だけを行にできます' : '分割 Δ・代表点 ζ・リーマン和 R の 3 行を、この行の下に足す（分割も代表点も動かせる）'}
                onclick={onRiemannRows}>この和を行に追加</button>
            {/if}
          {/if}
        </div>
      {/if}
    {/if}
    {#if integralView || kinds.length || partner || sumNote || [...regionNames, ...inlineNames].some((name) => regionViews[name]?.error)}
      <div class="integral-readout" use:holdHeight={integralView?.accum ? item.latex : ''} role="region" aria-label="積分の結果と説明">
        {#if sumNote}<p class="sum-note" role="status">{sumNote}</p>{/if}
        {#if integralView && !integralView.error && integralView.colorScale !== undefined}
          {@const q = integralView.colorScale}
          <ValueBar scale={{ range: [-q, q], map: 'signed', base: item.color, bands: integralView.bands }} />
        {/if}
        {#if integralView?.flatten && !integralView.error}
          {@const fl = integralView.flatten}
          {#if fl.kind === 'stretch' && fl.stretchMax !== undefined}
            <!-- 面積の伸び J は 0 以上なので、viridis で 0〜最大 -->
            <ValueBar name="J" scale={{ range: [0, fl.stretchMax], map: 'viridis', base: item.color }} />
          {/if}
          {#if fl.s > 0}
            <div class="integral-value unroll-values">
              {#if fl.kind === 'f'}
                <span class="sweep-hint">平らに広げると面積が変わるので、長方形の上の色の合計は積分の値になりません（色を f · J にすると合います）</span>
              {:else if fl.kind === 'both'}
                <span class="sweep-hint">長方形の上で f · J を du dv について足すと、面積分の値（平らに広げると面積が変わる分を、伸び J で戻している）</span>
              {:else}
                <span class="sweep-hint">長方形の上で J を du dv について足すと、曲面の面積（明るい所ほど、曲面の上で大きく伸びていた）</span>
              {/if}
            </div>
          {/if}
        {/if}
        {#if integralView?.story?.playing && !integralView.error}
          {@const sto = integralView.story}
          <div class="story-stage">{sto.waiting ? '図を描いています…' : sto.stage}</div>
        {/if}
        {#if integralView?.unroll && !integralView.error}
          {@const un = integralView.unroll}
          <div class="integral-value unroll-values">
            <span>
              曲線の長さ L
              {#if un.lengthError}
                は計算できません（{un.lengthError}）
              {:else if un.length !== undefined}
                = <b>{formatValue(un.length)}</b>
              {:else}
                を計算中…
              {/if}
            </span>
            {#if un.mu >= 1}
              <span class="sweep-hint">
                広げた図: 横は曲線に沿った長さ s（0〜L{un.inPlane ? '。軸の目盛りがそのまま s' : '。始点の接線の向きに並べた'}）、高さは被積分関数。面積 = 積分の値
              </span>
            {:else if un.mu > 0 && un.flat}
              <span class="sweep-hint">2D 表示では幕を平面の中に開くので、途中の形の面積は積分の値ではありません（広げ終わると面積 = 積分の値）</span>
            {:else if un.mu > 0}
              <span class="sweep-hint">長さを変えずに曲がりだけを縮めるので、途中も幕の面積 = 積分の値。広げている間は表示範囲の箱で切りません</span>
            {/if}
          </div>
        {/if}
        {#if integralView?.accum && !integralView.error}
          {@const ac = integralView.accum}
          {@const fm = targetMarkup(ac.formula)}
          <div class="integral-value accum-values">
            <span>
              {#if fm}<span class="target-label">{@html fm}</span>{:else}F(x₀){/if}
              {#if !ac.defined}
                は定義されません{#if integralView.valueError}（{integralView.valueError}）{/if}
              {:else if integralView.valueError}
                は計算できません（{integralView.valueError}）
              {:else if integralView.value !== undefined}
                = <b>{formatValue(integralView.value)}</b>
              {:else}
                を計算中…
              {/if}
            </span>
            {#if ac.defined && ac.slope !== undefined}
              <span>
                F′(x₀){#if ac.integrandAt !== undefined}&nbsp;= f(x₀){/if} = <b>{formatValue(ac.slope)}</b>
                {#if ac.integrandAt !== undefined}<span class="sweep-hint">（接線の傾き = 曲線の高さ）</span>{/if}
              </span>
            {/if}
            {#if ac.defined}
              <!-- 向きがそろっている間も場所は取っておく（x₀ が下の端をまたいだときに、下の行が動かない） -->
              <span class="sweep-hint" class:unseen={!ac.reversed} aria-hidden={!ac.reversed}>上の端が下の端より左なので、面積の符号が逆（軸より上が負の寄与）</span>
            {/if}
          </div>
        {/if}
        {#if integralView?.contour && !integralView.error}
          {@const ct = integralView.contour}
          <!-- 複素積分（文書 6 の Z4）: 途中までの値（紫の点）と、積分の値・留数定理の和（閉じた経路の終点が着く所） -->
          <div class="integral-value contour-values">
            {#if ct.value === undefined}
              積分の値を計算中…
            {:else if integralView.progress >= 1 || ct.missing}
              <span>積分の値 = <b>{ct.value}</b></span>
              {#if ct.theorem !== undefined}<span>2πi Σ ind·Res = <b>{ct.theorem}</b></span>{/if}
              <span class="sweep-hint">
                {#if ct.missing}
                  （途中までの値の列を出せませんでした）
                {:else}
                  （{sweepName(integralView.sweep ?? 't')} を動かすと、経路の点と途中までの積分の値（紫）が動きます{ct.closed && ct.theorem !== undefined ? '。閉じた経路の終点は 2πi Σ ind·Res（灰色の点）に着きます' : ''}）
                {/if}
              </span>
            {:else}
              <span>経路の {Math.round(integralView.progress * 100)}% までの積分 = <b>{ct.partial ?? '…'}</b></span>
            {/if}
          </div>
        {:else if integralView?.sweep && !integralView.error}
          {@const tg = integralView.target && integralView.target.count > 1 ? integralView.target : undefined}
          <div class="integral-value">
            {#if tg}
              <!-- 積分が 2 つ以上: どの積分の値かを、番号と式で出す（D2。式全体の値は行の値をそのまま） -->
              {@const markup = targetMarkup(tg.label)}
              {#if integralView.progress >= 1}
                {integralName(tg.index)}: {#if markup}<span class="target-label">{@html markup}</span>{:else}{tg.label}{/if}
                {#if integralView.valueError}
                  は計算できません（{integralView.valueError}）
                {:else if integralView.value !== undefined}
                  = <b>{formatValue(integralView.value)}</b>{#if integralView.whole !== undefined}（式全体 = {formatValue(integralView.whole)}）{/if}
                {:else}
                  を計算中…
                {/if}
                <span class="sweep-hint">（{sweepName(integralView.sweep)} を動かすと、途中までの積分の値と図が出ます）</span>
              {:else if integralView.valueError}
                {integralName(tg.index)} の途中までの値: 計算できません（{integralView.valueError}）
              {:else if integralView.value !== undefined}
                {integralName(tg.index)} の途中まで = <b>{formatValue(integralView.value)}</b>
              {:else}
                {integralName(tg.index)} の途中までを計算中…
              {/if}
            {:else if integralView.progress >= 1}
              {#if integralView.valueError}
                積分の値: 計算できません（{integralView.valueError}）
              {:else if integralView.value !== undefined}
                範囲全体の積分 = <b>{formatValue(integralView.value)}</b>
              {:else}
                積分の値を計算中…
              {/if}
              <span class="sweep-hint">（{sweepName(integralView.sweep)} を動かすと、途中までの積分の値と図が出ます）</span>
            {:else if integralView.valueError}
              途中までの値: 計算できません（{integralView.valueError}）
            {:else if integralView.value !== undefined}
              途中までの積分 = <b>{formatValue(integralView.value)}</b>
            {:else}
              途中までの積分を計算中…
            {/if}
          </div>
        {/if}
        {#if integralView?.riemann?.method && !integralView.error && onRiemann}
          {@const r = integralView.riemann}
          <div class="integral-value riemann-values">
            {#if r.error}
              近似の値: 計算できません（{r.error}）
            {:else if r.approx !== undefined && r.exact !== undefined}
              <span>近似 = <b>{formatValue(r.approx)}</b></span>
              <span>正確な値 = <b>{formatValue(r.exact)}</b></span>
              <span>誤差 = <b>{Math.abs(r.approx - r.exact) <= 1e-12 * Math.max(1, Math.abs(r.exact)) ? '0（丸め誤差の範囲）' : formatError(r.approx - r.exact)}</b></span>
              <span class="sweep-hint">
                {RIEMANN_METHODS.find((m) => m.id === r.method)?.label}{r.method === 'trap' || r.method === 'simpson' ? '則' : 'のリーマン和'}の誤差は
                {RIEMANN_METHODS.find((m) => m.id === r.method)?.order}（n を 2 倍にすると、{r.method === 'simpson' ? 'およそ 1/16' : r.method === 'mid' || r.method === 'trap' ? 'およそ 1/4' : 'およそ 1/2'} になる）。{r.method === 'simpson' ? 'n は偶数にそろえる。' : ''}
              </span>
            {:else}
              近似の値を計算中…
            {/if}
          </div>
        {/if}
        {#if integralView && !integralView.error && integralView.section}
          {@const sec = integralView.section}
          <!-- 2 重積分の薄切り（IV7）: 今の x₀ の断面積 A(x₀) と、A(x) の小さなグラフ（塗りは下の端から x₀ まで = 途中までの積分） -->
          {#if sec.error}
            <div class="integral-value section-values"><span class="sweep-hint">{sec.error}</span></div>
          {:else}
            {@const fm = sec.formula ? targetMarkup(sec.formula) : null}
            {@const x0 = `${sweepName(sec.variable)}₀`}
            <div class="integral-value section-values">
              <span>
                断面積 {#if fm}<span class="target-label">{@html fm}</span>{:else}A({x0}){/if}
                {#if sec.valueError}
                  は計算できません（{sec.valueError}）
                {:else if sec.value !== undefined}
                  = <b>{formatValue(sec.value)}</b>
                {:else}
                  を計算中…
                {/if}
                <span class="sweep-hint">（{x0} = {formatValue(sec.at)}。体積 = A を {sweepName(sec.variable)} で積分した値）</span>
              </span>
            </div>
            {#if sec.xs.length > 1}
              <MiniGraph xs={sec.xs} ys={sec.ys} at={sec.at} value={sec.value ?? null} color={SECTION_COLOR} label="断面積 A({sweepName(sec.variable)})。塗りは {x0} までの積分" />
            {/if}
          {/if}
        {/if}
        {#if integralView && !integralView.error && integralView.parts}
          {@const ps = integralView.parts}
          <!-- 1 変数の定積分: 正の寄与と負の寄与を分けた値（D4） -->
          <div class="integral-value signed-parts">
            <span><i class="part-swatch positive"></i>正の部分 = <b>{formatValue(ps.positive)}</b></span>
            <span><i class="part-swatch negative"></i>負の部分 = <b>{formatValue(ps.negative)}</b></span>
            <span>合計 = <b>{formatValue(ps.positive + ps.negative)}</b></span>
          </div>
        {/if}
          {#each inlineNames as name (name)}
            {#if regionViews[name]?.error}
              <span class="region-error">範囲を描けません: {regionViews[name].error}</span>
            {/if}
          {/each}
          {#if integralView?.error}
            <span class="region-error">描けません: {integralView.error}</span>
          {:else if integralView?.note}
            <span class="integral-note">{integralView.note}</span>
          {/if}
        {#if integralView && integralView.legend.length > 0}
          <div class="integral-legend">
            {#each integralView.legend as l (l.label)}
              <span class="legend-item" class:muted={l.off} title={l.off ? `${l.label}（矢印は非表示）` : (l.error ?? l.label)}><i style:background={l.color}></i>{l.label}{l.error ? '（描けません）' : ''}</span>
            {/each}
          </div>
        {/if}
        <!-- 何の積分か（書いた範囲と被積分関数から判定した分類と、媒介変数で書いたときの式） -->
        {#if kinds.length > 0}
          <div class="integral-kinds" aria-label="積分の分類">
            {#each kinds as k, j (j)}
              <div class="integral-kind">
                <span class="kind-name">{k.kind}</span>
                <span class="kind-region">範囲: {k.region}</span>
                <span class="kind-formula">{k.formula}</span>
              </div>
            {/each}
          </div>
        {/if}
        <!-- 定理の相手側（文書 11 の BD7）: 境界の上の積分と中の積分を並べる。値は止まってから計算する（動かしている間は薄く） -->
        {#if partner}
          <div class="partner" class:stale={partner.stale} aria-live="polite" aria-label="{partner.name}の相手側">
            <span class="partner-name">{partner.name}:</span>
            <span class="partner-math" role="math">{@html partnerMarkup}</span>
            {#if partner.value !== undefined}
              <span class="partner-value">= {formatNumber(partner.value, 10)}</span>
              {#if partner.own !== undefined}
                <span class="partner-diff">（差 {formatNumber(Math.abs(partner.own - partner.value), Math.abs(partner.own - partner.value) >= 1e-4 ? 4 : 1)}）</span>
              {/if}
            {:else if partner.error}
              <span class="partner-error">計算できません: {partner.error}</span>
            {:else}
              <span class="partner-diff">計算中…</span>
            {/if}
          </div>
        {/if}
        {#each regionNames as name (name)}
          {#if regionViews[name]?.error}
            <div class="region-error">{regionLabel(name)} を描けません: {regionViews[name].error}</div>
          {/if}
        {/each}
      </div>
    {/if}
    </div>
    <!-- 極限の結果（広義積分では、値によって出入りする。上のボタンが動かないように、積分の図の設定の下に置く） -->
    <div class="outcome" use:steadyHeight={steadyKey}>
    {#if !item.error && item.limit}
      {@const result = item.limit}
      {@const variable = prettyName(result.variable)}
      {@const target = limitNumber(result.target)}
      {@const finite = Number.isFinite(result.target)}
      {@const conv = result.convergence}
      {#snippet limitSide(numeric: LimitBehavior, side: number)}
        {@const shown = conv ? { behavior: numeric, exact: false, clash: false } : limitSideShown(numeric, item.exact)}
        {@const behavior = shown.behavior}
        <dt>
          {conv ? (conv.product ? '無限積' : conv.series ? '級数' : '広義積分') : finite ? (side > 0 ? '右極限' : '左極限') : result.sequence ? '数列の極限' : '極限'}
          {#if nestMarkup}
            <!-- 入れ子の …: 見出しは書いた式のまま（文書 19 の EL3） -->
            <span class="limit-body">{@html nestMarkup}</span>
          {:else}
            <span class="limit-formula">lim<sub>{variable} → {target}{finite ? (side > 0 ? '⁺' : '⁻') : ''}</sub>
              {#if conv}{conv.series ? (conv.product ? 'P' : 'S') : 'F'}{#if conv.series}<sub>{variable}</sub>{:else}({variable}){/if}{:else if limitBodyMarkup}<span class="limit-body">{@html limitBodyMarkup}</span>{:else if result.sequence}a<sub>{variable}</sub>{:else}f({variable}){/if}</span>
          {/if}
        </dt>
        <dd>
          {#if behavior.kind === 'finite' && conv?.product && behavior.value === 0}
            <!-- 積の「収束」は 0 でない値に近づくこと。部分積が 0 に近づくのは「0 に発散」（文書 19 の D21） -->
            0 に発散
            <span class="limit-why">積の収束は 0 でない値に近づくことなので、0 に近づく積は発散と言います</span>
          {:else if behavior.kind === 'finite'}
            <span>≈ {limitNumber(behavior.value)}</span>
            <span class="limit-state">収束</span>
          {:else if behavior.kind === 'infinite'}
            {limitNumber(behavior.value)} に発散
          {:else if behavior.kind === 'oscillating'}
            振動{#if result.cycle}（{cycleText(result.cycle)}）{/if}
          {:else}
            数値では判定できません
          {/if}
          {#if shown.exact}
            <span class="limit-why">式の計算で求めた値です</span>
          {:else if shown.clash}
            <span class="limit-why">数値の計算の答えが、式の計算で求めた値と違います。どちらかが誤っています</span>
          {/if}
        </dd>
      {/snippet}
      <div class="limit-result" aria-label="極限の数値判定" aria-live="polite">
        <dl>
          {#if finite ? result.side >= 0 : result.target > 0}{@render limitSide(result.right, 1)}{/if}
          {#if finite ? result.side <= 0 : result.target < 0}{@render limitSide(result.left, -1)}{/if}
          {#if finite && !conv}
            <dt>f({target})</dt>
            <dd>{result.defined === undefined ? '未定義' : limitNumber(result.defined)}</dd>
          {/if}
        </dl>
        {#if conv}
          <!-- 級数は部分和 S_n、広義積分は F(R) の極限（文書 2 の X3） -->
          <p class="partial">
            <span class="limit-formula">{conv.series ? (conv.product ? 'P' : 'S') : 'F'}{#if conv.series}<sub>{variable}</sub>{:else}({variable}){/if} =</span>
            {#if partialMarkup}<span class="limit-body">{@html partialMarkup}</span>{:else}{conv.series ? (conv.product ? '部分積' : '部分和') : '端を R にした積分'}{/if}
          </p>
          {@const lines = hintLines(conv)}
          {#if lines.length > 0}
            <ul class="convergence-hints" aria-label="判定の理由と目安">
              {#each lines as line, i (i)}
                <li class:certain={line.certain}><span class="hint-kind">{line.certain ? '理由' : '目安'}</span>{line.text}</li>
              {/each}
            </ul>
          {/if}
          {#if lines.some((l) => !l.certain)}
            <p class="hint">目安は証明ではありません（項・中身の大きさの数値の傾向から推定したものです）</p>
          {/if}
        {/if}
        {#if finite && result.side === 0 && result.value === undefined}
          {#if 'value' in result.left && 'value' in result.right}
            <p>極限なし（左右で値が異なります）</p>
          {:else if result.left.kind === 'oscillating' || result.right.kind === 'oscillating'}
            <p>極限なし（振動）</p>
          {/if}
        {/if}
        <p class="hint">数値判定</p>
      </div>
      <div class="limit-legend">
        {#if result.value !== undefined && Number.isFinite(Math.fround(result.value))}
          <label>
            <input type="checkbox" checked={!item.limitValueHidden} onchange={(e) => onLimitValue(e.currentTarget.checked)} />
            <i class="limit-key" style:--key={item.color} aria-hidden="true"></i>
            極限値
          </label>
        {/if}
        <label>
          <input type="checkbox" checked={!item.limitSourceHidden} onchange={(e) => onLimitSource(e.currentTarget.checked)} />
          <i class="limit-key source-key" class:sequence-key={result.sequence} aria-hidden="true"></i>
          {#if conv}
            {conv.series ? (conv.product ? '部分積' : '部分和') : '端を動かした積分'}
            <span class="limit-formula">{conv.series ? (conv.product ? 'P' : 'S') : 'F'}{#if conv.series}<sub>{variable}</sub>{:else}({variable}){/if}</span>
          {:else if nestMarkup}
            <!-- 入れ子の …: m 段で打ち切った値の列（文書 19 の EL3） -->
            {variable} 段で打ち切った値
          {:else}
            {result.sequence ? '元の数列' : '元の関数'}
            {#if limitBodyMarkup}<span class="limit-body">{@html limitBodyMarkup}</span>{/if}
          {/if}
        </label>
      </div>
      {#if result.samples.length > 0}
        <LimitLesson {result} {variable} body={conv ? partialSymbol : limitBodyMarkup} />
      {/if}
    {/if}
    {#if !item.error && item.multiLimit}
      <!-- 多変数の極限（文書 2 の X0）。経路ごとの値の表と、ε と δ の円板のボタンは、式のすぐ下（結果の長さで動かない所） -->
      <PathCompare {item} result={item.multiLimit} {onView} {onSlope} />
      <MultiLimitPanel result={item.multiLimit} body={limitBodyMarkup} exact={item.exact} ownDiffer={ownPathsDiffer(item)} ownPaths={ownPathsDrawn(item)} />
    {/if}
    {#if !item.error && item.vectorLimit}
      <!-- 中身がベクトルの極限（文書 2 の X6） -->
      <VectorLimitPanel result={item.vectorLimit} components={vectorComponentsMarkup} sourceHidden={item.limitSourceHidden} onSource={onLimitSource} />
    {/if}
    {#if !item.error && item.preimageLimit}
      <!-- → の左が式の極限（文書 2 の X5） -->
      <PreimageLimitPanel result={item.preimageLimit} body={limitBodyMarkup} sourceHidden={item.limitSourceHidden} onSource={onLimitSource} />
    {/if}
    </div>
    <!-- 色の帯も、値の色の無い形（平面が直線に落ちるなど）で消えるので、高さを保つ -->
    <div class="outcome" use:steadyHeight={steadyKey}>{#if scaleHere && !multiSource && !hiddenView}{@render valueColors()}{/if}</div>
    {#snippet valueColors()}
      <ValueColors
        name={scaleName}
        scale={item.shownScale ?? null}
        base={item.color}
        at={valueAt}
        colors={item.valueColors}
        onColors={(c) => onValueColors?.(c)}
        onRange={paintRange && onPaintRange ? (r) => {
          // 自動に戻すと、範囲の欄の式も外す（⟲ と同じ。D4）
          if (!r) for (const k of ['paintRange.0', 'paintRange.1']) onFieldExpr?.(k, null)
          onPaintRange(r)
        } : undefined}
        ownRange={!!item.paintRange}
        fieldProps={(side) => fieldProps(`paintRange.${side}`)}
        bands={item.bands}
        onBands={bandable || (volumeRow && look !== 'fog') ? onBands : undefined}
        lift={onLift && liftRow ? { value: item.lift ?? 1, playing: !!playingLift, set: onLift, flip: () => onFlipLift?.(), play: () => onPlayLift?.() } : undefined}
        cut={volumeRow && look === 'cut' && onCutDepth ? { value: item.cutDepth ?? CUT_DEPTH, home: CUT_DEPTH, set: onCutDepth } : undefined}
        log={hidden.log ?? false}
        onLog={!painted2d && (hidden.mode === 'planes' || hidden.mode === 'layers') ? (on) => onHidden({ log: on }) : undefined}
      />
    {/snippet}
    <!-- 断面の積分のグラフ A(c)（文書 10 の SL6）: 横は断面の位置、縦は断面の上の積分。押すとその位置へ断面が動く -->
    {#if sliceGraph && onSlicePos}
      <SliceGraph {...sliceGraph} color={item.color} onPos={onSlicePos} />
    {/if}
    {#if jointOffer && onJoint}
      <!-- 実数の座標を分けて書いた行。押すと t の範囲の欄が出るので、ボタンが動かないように、その上に置く -->
      <button type="button" class="add-slider" aria-pressed={jointOffer.joined} onmousedown={(e) => e.preventDefault()} onclick={() => onJoint()}>{jointOffer.label}</button>
    {/if}
    {#if hidden.mode === 'slice' || hidden.mode === 'field' || hidden.mode === 'fog'}
      <!-- この式だけの断面の値（決めた座標だけ。× で次元の設定の値に戻す） -->
      {#each hiddenCoords.filter((n) => item.slice && n in item.slice) as name (name)}
        <div class="own-slice">
          <span>{prettyName(name)} =</span>
          <input
            type="range"
            min={Math.min(sliceMin, item.slice![name])}
            max={Math.max(sliceMax, item.slice![name])}
            step={(sliceMax - sliceMin) / 200}
            value={item.slice![name]}
            aria-label="この式の {name} の値"
            disabled={bound(`slice.${name}`)}
            title={bound(`slice.${name}`) ? BOUND_TITLE : undefined}
            oninput={(e) => onSlice(name, e.currentTarget.valueAsNumber)}
          />
          <EditableValue chars={6} value={item.slice![name]} label="この式の {name} の値" onChange={(v) => onSlice(name, v)} {...fieldProps(`slice.${name}`)} />
          <!-- × は式も外す（⟲ と同じ。D4） -->
          <button class="link" title="次元の設定の値に戻す" aria-label="{name} を全体の値に戻す" onclick={() => {
            onFieldExpr?.(`slice.${name}`, null)
            onSlice(name, null)
          }}>×</button>
        </div>
        {@render fieldLineRows(fieldLines('slice', (k) => k === `slice.${name}`), true)}
      {/each}
    {:else}
      {#each hiddenCoords.filter((n, i) => n in item.ranges && (cutCoords.length <= i || cutCoords[i].span === null)) as name (name)}
        <div class="param-range">
          <MathInput small value={item.ranges[name][0]} label="{name} の最小値" onInput={(v) => onRange(name, 0, v)} />
          <span>≤ {prettyName(name)} ≤</span>
          <MathInput small value={item.ranges[name][1]} label="{name} の最大値" onInput={(v) => onRange(name, 1, v)} />
        </div>
      {/each}
    {/if}
    {#if autoCoordName}
      <div class="auto-coord">{autoCoordName}で描いています（r は表示範囲に合わせます）</div>
    {/if}
    {#each autoAngles as a (a.name)}
      <!-- θ・φ を使う式は、自動で極座標・円柱座標・球座標で描く。角度の範囲を変えられる（r は表示範囲に合わせる） -->
      <div class="param-range" title="{autoCoordName}で描いています（r は表示範囲に合わせます）">
        <MathInput small value={a.range[0]} label="{prettyCoordName(a.name)} の最小値" onInput={(v) => onAngleRange?.(a.name, 0, v)} />
        <span>≤ {prettyCoordName(a.name)} ≤</span>
        <MathInput small value={a.range[1]} label="{prettyCoordName(a.name)} の最大値" onInput={(v) => onAngleRange?.(a.name, 1, v)} />
      </div>
    {/each}
    {#each paramNames as name (name)}
      <div class="param-range">
        <MathInput
          small
          value={item.ranges[name][0]}
          label="{rangeName(name)} の最小値"
          onInput={(v) => onRange(name, 0, v)}
        />
        <span>≤ {rangeName(name)} ≤</span>
        <MathInput
          small
          value={item.ranges[name][1]}
          label="{rangeName(name)} の最大値"
          onInput={(v) => onRange(name, 1, v)}
        />
      </div>
    {/each}
    {#if isConformal && onConformalMorph}
      <!-- 写像の行の移行 s（文書 4 の C0・D3）: (1 − s) z + s f(z)。動かしても計算し直さない -->
      <div class="integral-sweep">
        <span class="sweep-name" title="0 で元の方眼、1 で写像で移した網">移行 s</span>
        <input
          type="range"
          min="0"
          max="1"
          step="0.005"
          value={item.conformal?.morph ?? 1}
          aria-label="写像の移行 s（0 で元の方眼、1 で移した網）"
          oninput={(e) => onConformalMorph(e.currentTarget.valueAsNumber)}
        />
        <span class="sweep-pct">{(item.conformal?.morph ?? 1).toFixed(2)}</span>
        <button
          class="sweep-play"
          class:on={playingConformal}
          onclick={() => onPlayConformal?.()}
          aria-label={playingConformal ? '止める' : '移行を再生する'}
          title={playOnce(playingConformal, '0', '1', 4)}>{playingConformal ? '❚❚' : '▶'}</button
        >
      </div>
    {/if}
    <!-- 図形の無い結果（3 次元の行列を 2D 表示で。LX6）ではスライダーを出さない（部品の役は図形のある結果にだけ来る） -->
    {#if isLinear && item.linearRoles !== undefined && onLinearMorph}
      <!-- 線形写像の行の移行 s（文書 14 の LX1）: 部品を K(s) = (1 − s) I + s A で動かす。動かしても計算し直さない。
           合成（LX7）は段の数 k まで（AB は 0〜1 で B、1〜2 で A）。段の名前の行は、分けられる式ならいつも出す（「順に写す」で高さが変わらない） -->
      {@const stageK = item.linearStages?.k ?? 1}
      {@const stageNames = item.linearStages?.names ?? []}
      <!-- 行列式（LX2）の鍵（動かし方を入れたもの）と、移行の途中で潰れる s（回転として動かす段の分は除く） -->
      {@const detKeys = item.linearTurn ? { ...item.linearTurn.keys, path: item.linear?.path } : null}
      {@const detMarks = detKeys && item.linearDet ? collapseMarks(detKeys, item.linearDet.collapse) : []}
      <div class="integral-sweep">
        <span class="sweep-name" title={stageK > 1 ? `0 で元の形、1 段ごとに因子を 1 つずつ写し、${stageK} で全部写した形` : '0 で元の方眼・正方形・円、1 で A で写した形'}>移行 s</span>
        <input
          type="range"
          min="0"
          max={stageK}
          step="0.005"
          value={item.linear?.morph ?? stageK}
          aria-label={stageK > 1 ? `線形写像の移行 s（0 で元の形、${stageK} で全部写した形）` : '線形写像の移行 s（0 で元の形、1 で A で写した形）'}
          oninput={(e) => onLinearMorph(e.currentTarget.valueAsNumber)}
        />
        <span class="sweep-pct">{(item.linear?.morph ?? stageK).toFixed(2)}</span>
        <button
          class="sweep-play"
          class:on={playingLinear}
          onclick={() => onPlayLinear?.()}
          aria-label={playingLinear ? '止める' : '移行を再生する'}
          title={playOnce(playingLinear, '0', `${stageK}`)}>{playingLinear ? '❚❚' : '▶'}</button
        >
        {#if detMarks.length > 0}
          <!-- 途中で潰れる所の小さな印（LX2）: スライダーと同じ升に重ね、つまみの中心の位置（両端に、スライダーの外の余白 2px とつまみの半分の幅 8px を空ける）に置く。押せない -->
          <span class="collapse-marks" aria-hidden="true">
            {#each detMarks as c (c)}<span class="collapse-mark" style:left={`calc(10px + (100% - 20px) * ${c / (detKeys?.k ?? 1)})`}></span>{/each}
          </span>
        {/if}
        {#if canStage(stageNames)}
          <div class="stage-names" aria-label="段（写す順）">
            {#each stageTicks(stageK) as at (at)}
              <span class="stage-tick" style:left={`calc(10px + (100% - 20px) * ${at})`}></span>
            {/each}
            {#each stageLabels(stageNames, stageK) as l, j (j)}
              <span class="stage-name" style:left={`calc(10px + (100% - 20px) * ${l.at})`}>{l.name}</span>
            {/each}
          </div>
        {/if}
      </div>
      {#if detKeys && item.linearDet}
        <!-- 行列式（文書 14 の LX2）: 今の s の det K(s)（面積の倍率・裏返し・潰れている）は 1 行に収め、文の長さが変わっても下の行を動かさない。
             途中で潰れる所の文は、行列と動かし方で決まる（s を動かしても出入りしない） -->
        {@const collapseText = linearCollapseText(detKeys, item.linearDet.collapse)}
        {@const nowText = linearLine(detKeys, item.linear?.morph ?? detKeys.k, item.linearDet.collapse, item.linearDet.final)}
        <!-- 正方でない行列（LX6）は途中の行列式を出さない（行列で決まるので、s を動かしても出入りしない） -->
        {#if nowText || collapseText}
          <div class="integral-value linear-det" use:steadyHeight={steadyKey}>
            {#if nowText}<span class="linear-det-now" title={nowText}>{nowText}</span>{/if}
            {#if collapseText}<span class="sweep-hint">{collapseText}</span>{/if}
          </div>
        {/if}
      {/if}
    {/if}
    {#if onIterateT && item.iterateState && iterateMotion}
      <!-- 点の群を動かす見せ方の回数 t（文書 3 の F5）: 0〜N。動かしても計算し直さない（材質の uniform だけ）。知らせは操作の列の下 -->
      {@const st = item.iterateState}
      {@const tv = iterateT(item.fractal, st.max)}
      <div class="integral-sweep">
        <span class="sweep-name" title="反復の回数（小数のときは前後の点の間を直線でつなぐ）">回数 t</span>
        <input
          type="range"
          min="0"
          max={st.max}
          step="0.01"
          value={tv}
          aria-label="反復の回数 t（0 で始めの点、{st.max} で {st.max} 回くり返した点）"
          oninput={(e) => onIterateT(e.currentTarget.valueAsNumber)}
        />
        <span class="sweep-pct">{tv.toFixed(1)}</span>
        <button
          class="sweep-play"
          class:on={playingIterate}
          onclick={() => onPlayIterate?.()}
          aria-label={playingIterate ? '止める' : '回数 t を再生する'}
          title={playingIterate ? '止める' : `今の回数から ${st.max} 回まで動かして止まる（${st.max} 回のときは 0 回から。1 回 0.5 秒）`}>{playingIterate ? '❚❚' : '▶'}</button
        >
      </div>
      {#if st.busy}
        <p class="hint">点の軌道を計算中…（GPU に移せない式は、軌道を前もって計算します）</p>
      {/if}
      {#if st.note}
        <p class="hint">{st.note}</p>
      {/if}
    {/if}
    <!-- 初項のスライダーが臨界点を通るたびに出入りするので、高さを保つ -->
    <div class="outcome" use:steadyHeight={steadyKey}>
    {#if item.criticalHint && onCriticalStart && !item.error && item.visible}
      <!-- 臨界点の案内（文書 3 の F7 の 3）: 計算の結果なので操作の列の下。候補を押すと初項の行に入る -->
      {@const h = item.criticalHint}
      <p class="hint critical-hint">
        初項が臨界点ではありません。マンデルブロ集合の形の地図にするなら
        {#each h.points as c, k (k)}{#if k > 0}・{/if}<button
            class="critical-pick"
            onmousedown={(e) => e.preventDefault()}
            onclick={() => onCriticalStart(c.latex)}
            title="初項の行に入れる">{prettyName(h.name)}{subscriptDigits(h.first)} = {c.text}</button
          >{#if c.mult > 1}（重なり {c.mult}）{/if}{#if c.center}（表示範囲の中心の c での値）{/if}{/each}
        など
      </p>
    {/if}
    </div>
    {#if item.odeStates && onOdeInit}
      <!-- 常微分方程式の初期時刻（#131）。空欄は 0。表示範囲を動かしても変わらない -->
      {#if onOdeStart}
        <div class="param-range">
          <span>初期時刻 {prettyName(item.odeVar ?? 't')}₀ =</span>
          <MathInput
            small
            value={odeFields?.t0 ?? ''}
            placeholder="0"
            label="初期時刻"
            onInput={(v) => onOdeStart(v)}
          />
        </div>
      {/if}
      <!-- 常微分方程式の初期値（計画 M9）。空欄は既定の値（状態は 1、導関数は 0）。リスト [0, 1, 2] なら何本も描く -->
      {#each writtenStates(item.latex, item.odeStates) ?? [] as st, k (st)}
        <div class="param-range">
          <span>{prettyOde(st)}</span>
          <MathInput
            small
            value={odeFields?.init[k] ?? ''}
            placeholder={st.endsWith("'") ? '0' : '1'}
            label="{st} の初期値"
            onInput={(v) => onOdeInit(k, v)}
          />
        </div>
      {/each}
    {/if}
    {#if auxMissing.length}
      <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => addAll(auxMissing)}
        >＋ {auxMissing.map(prettyName).join(', ')} のスライダーを追加</button
      >
    {/if}
    {#if item.param && !item.error}
      <ParamControl
        name={item.param.name}
        value={item.param}
        slider={item.slider}
        error={item.sliderError}
        {onAddSlider}
        onChange={onParam}
        {onSlider}
        playing={paramPlaying}
        onPlay={onPlayParam}
        allowed={paramAllowed}
      />
      {#if onZoomSettings}
        <button class="add-slider" onclick={onZoomSettings}>拡大の中心を設定</button>
      {/if}
    {/if}
    {#if !draft}
      <!-- 「定義を開く」（文書 33 の TS7）: 出るかは式の形だけで決まる。計算の結果で伸び縮みする図・注より上なので、値が変わっても動かない -->
      {#if onOpenDefinition}<OpenDefinition {item} onToggle={onOpenDefinition} />{/if}
      {#if isOpenable(item)}<OpenTerms {item} {onView} />{/if}
      {#if lesson}<LessonButton {item} {lesson} {onView} />{/if}
      <!-- (0, 1) の「点｜区間」（文書 26 の D5）: 式の形で決まるので、選んでも・計算の結果でも出入りしない（群・空間の行 (G, m) には出さない） -->
      {#if !spaceRow}<PairChoice {item} {onView} />{/if}
      <!-- 分野ごとの見方の ▶・小さなグラフ・機能だけの欄（文書 25）: グラフの数は番号のスライダーで変わることがあるので、高さを保つ。出入りする説明の欄より上 -->
      <div class="outcome" use:steadyHeight={steadyKey}><ViewPanel {item} {onView} ask={onAskView} field={fieldProps} onFrame={onViewFrame} onCursor={onViewCursor} /></div>
      {@render fieldLineRows(fieldLines('frames'), true)}
    {/if}
    <!-- 計算の結果で出入りする説明・値・表は、全部この中に置く。スライダーを動かしている間、欄の高さが縮まない（steadyHeight.ts） -->
    <div class="outcome" use:steadyHeight={steadyKey}>
    <div class="outcome" use:steadyHeight={steadyKey}>
    <div class="status" class:two-lines={complexStrip} class:one-line={!!multiSource} bind:this={statusEl} style:min-height={statusMin > 0 ? `${statusMin}px` : null}>
    {#if jointHint}<p class="info joint-hint">{jointHint}</p>{/if}
    {#if item.error}
      {#if waiting}
        <p class="info">{PREMISE}</p>
      {:else}
        {@const text = awaited?.error ?? trouble?.text ?? ''}
        <p class="error" class:writing={!awaited && trouble?.quiet} title={text}>{text}</p>
      {/if}
      {#each missingButtons as b (b.label)}
        <!-- 押した瞬間に入力欄からフォーカスが外れると、縦の表示に切り替わってボタンが動き、押せなくなる。
             フォーカスを動かさないようにする -->
        <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => addAll(b.names, b.as)}>＋ {b.label}</button>
      {/each}
      {#if asAxes && !awaited}
        <!-- u, v を、動かす数でなく空間の座標に: 宣言 (x, y, z, u, v) ∈ ℝ⁵ の行を足して、次元を合わせる（asCoordinates.ts） -->
        <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onAsAxes?.()}>＋ {asAxes}</button>
      {/if}
      {#if rangeSliders}
        <!-- 条件の行（a ∈ [0, 2]・n ∈ ℕ）の名前のスライダーを、条件の範囲で足す（Q2）。ボタンは式の欄より下なので、出ても欄・⚙ は動かない -->
        <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => rangeSliders.forEach((s) => onAddSlider(s.name, s))}
          >＋ {rangeSliders.map((s) => prettyName(s.name)).join(', ')} のスライダーを追加{sliderRangeText ? `（${sliderRangeText}）` : ''}</button>
      {/if}
      {#if readAs}
        <!-- 押すと行の x を v に書き換える（式の欄より下なので、出ても欄・⚙ は動かない） -->
        <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => readAs && onInput(readAs.latex)}>{readAs.label}</button>
      {/if}
      {#if splitLines && onSplitRow}
        <!-- 1 行に 2 つ以上の定義を、1 行に 1 つの行に分ける（Q1）。押すまで式は書き換えない -->
        <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onSplitRow()}>{splitLines.length} 行に分ける</button>
      {/if}
      {#if item.ellipsisCandidates && onRewriteEllipsis}
        <!-- 規則が 1 つに決まらないとき（文書 19 の D6）: 候補を押すと、その読み方の明示の式に行を書き直す -->
        {#each item.ellipsisCandidates as [label, latex] (label)}
          <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onRewriteEllipsis(latex)}>{label}</button>
        {/each}
      {/if}
      {#if moreDims && moreDims <= MOST_AXES}
        <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onSetDims(moreDims)}
          >次元を {moreDims} にする</button>
      {/if}
    {:else if item.info && !item.param}
      <!-- 計算時間（〇〇 ms）は桁数が変わっても幅が変わらないようにする。
           そうしないと、1桁 ⇔ 2桁で改行の位置が変わり、下の行が上下にカクカク動く -->
      {#snippet infoText(text: string)}
        <!-- 「伝達関数」は霧だけの呼び名。同じ格子を透かし・3 断面などでも描くので、値と書く -->
        {@const shown = asPremise(text).replace(/(?:の値)?の伝達関数（/, 'の値（')}
        {@const m = /^(.*?)(\d+) ms(.*)$/s.exec(shown)}
        {#if m}<Scripts text={m[1]} /><span class="ms">{m[2]} ms</span><Scripts text={m[3]} />{:else}<Scripts text={shown} />{/if}
      {/snippet}
      <!-- この文の段の数が変わっても、下の注のボタン（元の点を見る など）が動かないように、ここだけでも高さを保つ -->
      <p class="info" use:steadyHeight={steadyKey} class:kind-reserve={!!infoGhosts} class:two={viewCoords.length > 0} class:loose={!!item.linearLoose}>
        {#if infoGhosts}
          <!-- 種類の文を一番長いものに替えた見えない写しを同じ升に重ね、説明の高さを取る（kindReserve.ts） -->
          {#each infoGhosts as g, k (k)}<span class="kind-ghost" aria-hidden="true">{@render infoText(g)}</span>{/each}
          <span class="kind-real">{@render infoText(item.info)}</span>
        {:else}
          {@render infoText(item.info)}
        {/if}
        {#if hasSequenceTable}
          <button type="button" class="sequence-table-toggle" aria-expanded={!!item.showSequenceTable}
            aria-label={item.showSequenceTable ? '項の表を閉じる' : '項の表を開く'} onclick={onToggleSequenceTable}>項の表</button>
        {/if}
      </p>
      {#if hiddenView}
        <!-- 断面か影か（4 次元以上の表示だけ）。いつも 1 行で、値の桁が変わっても折り返さない（下の行が動かない）。
             色が値を表す見せ方では、同じ高さの場所に値の色の帯を出す -->
        {#if scaleHere && !multiSource}{@render valueColors()}{:else}<p class="info"><span class="hidden-view">{hiddenView}</span></p>{/if}
      {/if}
      {#if readingParts.length > 0}
        <!-- 「…」の略記の読み方（文書 19 の D7）。行の中身で決まり、スイッチで出入りしないので位置はずれない（docs/ui-layout.md）。
             明示の形に書き直すボタンは、式の欄より下のこの欄の中（押しても式の欄・⚙ は動かない） -->
        <p class="info reading" aria-label="読み方">読み方:
          {#each readingParts as part, k (k)}<span class="reading-math" role="math">{@html part}</span>{/each}
          {#if item.ellipsisRewritten && onRewriteEllipsis}
            <button type="button" class="add-slider reading-rewrite" onmousedown={(e) => e.preventDefault()}
              title="この行を、読み取った明示の形（Σ・Π・漸化式）に書き直します。戻すには取り消し（Ctrl+Z）"
              onclick={() => onRewriteEllipsis(item.ellipsisRewritten ?? '')}>明示の形に書き直す</button>
          {/if}
        </p>
      {/if}
    {/if}
    {#if item.param && item.paramNote && !item.error}<p class="info">{item.paramNote}</p>{/if}
    {#if !item.error && moreDims && moreDims <= MOST_AXES}
      <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onSetDims(moreDims)}>次元を {moreDims} にする</button>
    {/if}
    <ViewNotes {item} held={!!valueReserve} onAction={onSceneAction} />
    {#if asAxes && !item.error}
      <!-- 複素数の文字の等式 w² = z を「いつでも成り立つか」と読んだ行: 宣言 (z, w) ∈ ℂ² を足して、図形として見る（asCoordinates.ts） -->
      <button type="button" class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onAsAxes?.()}>＋ {asAxes}</button>
    {/if}
    {#if system && !item.error}
      <!-- 別々の行の等式の共通部分（連立の行を下に足す・消す）。押しても字も高さも変わらないので、この行は動かない -->
      <button type="button" class="add-slider" aria-pressed={system.at >= 0} onmousedown={(e) => e.preventDefault()} onclick={() => onSystem?.()}>{system.label}</button>
    {/if}
    {#if asComplex}
      <!-- \{z\mid z^4=1\} の図は実数の集合のまま。押すと z\in\mathbb{C} を足す（式の欄より下なので、出ても欄・⚙ は動かない） -->
      <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => asComplex && onInput(asComplex.latex)}>{asComplex.label}</button>
    {/if}
    {#if onSetFlat && (item.error ?? item.info)?.includes(flatView ? '3D 表示で描きます' : '2D 表示で描きます')}
      <button class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onSetFlat?.(!flatView)}>
        {flatView ? '3D' : '2D'} 表示に切り替える
      </button>
    {/if}
    {#if complexEvalHint}
      <p class="hint complex-eval-hint">値が実数でないので描けません。⚙ で複素数として評価できます（複素平面の点になります）</p>
    {/if}
    {#if shadowedDef && !item.error && !/^成り立/.test(item.kind ?? '')}
      <!-- 同じ名前の定義が上の行にある（上の行の定義を使う）。この行の定義は使われないか、方程式として読まれている（文書 3 の Y3） -->
      <p class="hint shadowed-def">
        {prettyName(shadowedDef.name)} は式 {shadowedDef.row + 1} ですでに定義されているので、{item.def === shadowedDef.name
          ? 'この行の定義はほかの行で使われません'
          : `この行は ${prettyName(shadowedDef.name)} の定義ではなく方程式として読んでいます`}（名前を変えると別の定義になります）
      </p>
    {/if}
    {#if logicHint}
      <!-- 論理式らしい行（文書 21 の RD12・D12）。自動では読まない（文書 9 の D1）ので、案内とボタン。説明の欄の中なので、押しても式の欄・⚙ は動かない -->
      <p class="hint logic-hint">論理式なら ⚙「ブール代数として読む」
        {#if onBoolean}
          <button type="button" class="add-slider" onmousedown={(e) => e.preventDefault()} onclick={() => onBoolean(true)}>ブール代数として読む</button>
        {/if}
      </p>
    {/if}
    {#if logHint}
      <!-- 底を書かない log は底 10（README の決まり。2026-12-08 の Q6: 変えずに、説明に底を出す） -->
      <p class="hint log-hint">log は底 10（自然対数は ln）</p>
    {/if}
    </div>
    </div>

    {#if ((flatView && item.setInfo) || (item.setProbe && item.setProbeResult)) && !item.error}
      {@const paintOn = flatView && !!item.setPaint}
      {@const comps = flatView && item.setComponents ? item.setComponentsResult : undefined}
      {@const lines = setText(flatView ? item.setInfo : undefined, {
        paint: paintOn,
        isSetRow: isSetRow(item.latex),
        probe: item.setProbe ? item.setProbeResult : undefined,
        components: comps,
      })}
      {#if lines.length > 0}
        <div class="set-text">
          {#if paintOn}
            <!-- 塗り分けの凡例（文書 11 の PT0 の 4）: 内部は式の色（成分を数えるときは成分ごとの色。PT2）、境界は式の色の線、外部は灰色の薄い塗り -->
            <span class="set-legend" aria-label="塗り分けの凡例" style:--c={item.color}>
              <span><i class="swatch inside" class:comps={!!comps} style:--g={comps ? componentGradient : undefined}></i>内部{comps ? '（成分ごとの色）' : ''}</span>
              <span><i class="swatch edge"></i>境界</span>
              <span><i class="swatch outside"></i>外部</span>
            </span>
          {/if}
          {#if comps && comps.length >= 6}
            <!-- 成分ごとの色の見本（PT2。番号は左下から行ごとに見て、最初に出てくる順） -->
            <span class="set-legend" aria-label="連結成分の色">
              {#each CLASS_COLORS.slice(0, Math.min(8, Math.round(comps[0]))) as c, k (k)}
                <span><i class="swatch" style:background={rgbCss(c)}></i>{k + 1}</span>
              {/each}
              {#if comps[0] > 8 || comps[3] > 0}
                <span><i class="swatch" style:background={rgbCss(OTHER_COLOR)}></i>その他</span>
              {/if}
            </span>
          {/if}
          <p class="info set-info" aria-label="開・閉の判定">
            {#each lines as line, k (k)}<span>{line}</span>{/each}
          </p>
        </div>
      {/if}
    {/if}

    {#if item.setAccumulationResult && !item.error}
      <!-- 集積点・孤立点と、曲線の閉包（文書 11 の PT3） -->
      {@const accLines = accumulationText(item.setAccumulationResult)}
      {#if accLines.length > 0}
        <p class="info set-info accumulation" aria-label="集積点と閉包">
          {#each accLines as line, k (k)}<span>{line}</span>{/each}
        </p>
      {/if}
    {/if}

    {#if flatView && item.multiplicityResult && item.multiplicity?.mode !== 'off' && !item.error}
      <!-- 像集合の重なりの回数（文書 13 の MP0）。重なりが無ければ出さない -->
      {@const mt = multiplicityText(item.multiplicityResult, 3, !!item.multiplicity?.signed)}
      {#if mt}
        <p class="info multiplicity" aria-label="重なりの回数">
          <span class="set-legend" aria-label="重なりの色" style:--c={item.color}>
            {#if item.multiplicity?.signed}
              <span><i class="swatch count2"></i>2</span>
              <span><i class="swatch count3"></i>3 以上</span>
              <span><i class="swatch gray-zero"></i>0</span>
              <span><i class="swatch gray-neg"></i>負</span>
            {:else}
              <span><i class="swatch count2"></i>2 重</span>
              <span><i class="swatch count3"></i>3 重以上</span>
            {/if}
          </span>
          <span>{mt}</span>
        </p>
      {/if}
    {/if}

    {#if flatView && item.inverseBranches && item.branchResult && !item.error}
      <!-- 逆関数の枝（文書 13 の MP1）: 単調な区間ごとの色（式の色と暗い色の交互）と増減 -->
      {@const bt = branchText(item.branchResult)}
      {#if bt}
        <p class="info branches" aria-label="逆関数の枝" style:--c={item.color}>
          <span>{bt.head}</span>
          {#each bt.items as it, k (k)}<span class="branch"><i class="swatch" class:dark={it.shade === 1}></i>{it.text}</span>{/each}
          <span>{bt.tail}</span>
        </p>
      {/if}
    {/if}

    {#if flatView && item.convex && item.convexResult && !item.error}
      <!-- 凸性（文書 13 の PO1・D4）。「凸でない ✗」を押すと反例の弦の印（押した状態は色だけで示す）。動かしている間は前の文を薄く出す -->
      {@const cv = convexText(item.convexResult)}
      {#if cv}
        <p class="info convex" class:loose={item.convexStale} aria-label="凸性" data-ms={item.convexResult[CONVEX_MS]}>
          {#if cv.refuted && onConvexWitness}<button
              type="button"
              class="witness"
              aria-pressed={item.convexWitness === true}
              title="反例の弦を図に出す（もう一度押すと消す）"
              onclick={() => onConvexWitness()}>{cv.lead}</button
            >{:else}<span class="lead">{cv.lead}</span>{/if}<span>{cv.rest}</span>
        </p>
      {/if}
    {/if}

    {#if item.classResult && !item.error}
      <!-- 同値類 [a]_R（文書 13 の QT0）: 実数の台の類の点（画面の中の 8 個まで）。平面の類は文を出さない -->
      {@const ct = classText(item.classResult)}
      {#if ct}
        <p class="info classes" aria-label="同値類">{ct}</p>
      {/if}
    {/if}

    {#if item.topology && item.topologyAvailable && item.topologyResult && !item.error}
      <p class="info topology" aria-label="位相">
        {#each topologyText(item.topologyResult) as line, k (k)}<span>{line}</span>{/each}
      </p>
    {/if}

    {#if item.relationResult && !item.error}
      <!-- 関係の判定（文書 13 の RL7・D4）。✗ の語を押すと反例の印（2D 表示だけ。D6）。動かしている間は前の文を薄く出す -->
      {@const rt = relationText(item.relationResult)}
      {#if rt}
        <div class="info relation" class:loose={item.relationStale} aria-label="関係の判定" data-ms={item.relationResult[RELATION_MS]}>
          <p>
            <span class="head">{rt.head}</span>
            {#each rt.map as part (part.k)}{@render relationPart(part)}{/each}
            {#each rt.mapSummary as s (s)}<span class="summary">{s}</span>{/each}
          </p>
          {#if rt.rel}
            <p>
              {#each rt.rel as part (part.k)}{@render relationPart(part)}{/each}
              {#each rt.relSummary as s (s)}<span class="summary">{s}</span>{/each}
            </p>
          {/if}
        </div>
      {/if}
    {/if}

    {#if flatView && item.relationCountsResult && !item.error}
      <!-- 「写像か」の色分け（文書 13 の RL8・D7）。色の見本は出た種類だけ。動かしている間は前の文を薄く出す -->
      {@const ft = fibreText(item.relationCountsResult)}
      {#if ft}
        <p class="info fibres" class:loose={item.relationCountsStale} aria-label="写像の条件">
          <span class="set-legend" aria-label="写像の条件の色">
            {#each ft.kinds as k (k)}<span><i class="swatch fibre{k < 0 ? 'inf' : k}"></i>{k === 0 ? '0 個' : k === -1 ? '無数' : k === 4 ? '4 個以上' : `${k} 個`}</span>{/each}
            {#if ft.unsure}<span><i class="swatch fibre2 unsure"></i>接する点を含む</span>{/if}
          </span>
          <span>{ft.text}</span>
        </p>
      {/if}
    {/if}

    {#if item.dimension && item.dimensionAvailable && item.dimensionResult && !item.error}
      <!-- 次元（文書 3 の I4）。⚙ の「次元を測る」がオンのときだけ -->
      <p class="info dimension" aria-label="次元">
        {#each dimensionText(item.dimensionResult, item.dimensionNote) as line, k (k)}<span>{line}</span>{/each}
      </p>
    {/if}

    {#if item.riemannSurface && item.riemannResult && !item.error}
      <!-- リーマン面の分岐点・分岐指数・種数と、描いた面の位相（文書 1 の R3）。⚙ のリーマン面がオンで描いたときだけ -->
      {@const rs = riemannSummary(item.riemannResult)}
      {#if rs}
        <div class="info riemann" aria-label="分岐点と種数">
          <table>
            <thead><tr><th scope="col">分岐点</th><th scope="col">分岐指数</th></tr></thead>
            <tbody>
              {#each riemannRows(rs) as row, k (k)}<tr><td>{row.point}</td><td>{row.index}</td></tr>{/each}
            </tbody>
          </table>
          {#each riemannLines(rs) as line, k (k)}<span>{line}</span>{/each}
        </div>
      {/if}
    {/if}

    {#if item.locusEquationResult && item.locusEquation !== false && !item.error}
      {@const eq = item.locusEquationResult}
      <!-- 軌跡の方程式（文書 6 の L4）: 媒介変数を消した多項式と、読みやすい形（平方完成・y = …）。動かしている間は前の答えを薄く -->
      {@const what = /^包絡線/.test(item.kind ?? '') ? '包絡線の方程式' : '軌跡の方程式'}
      <div class="locus-equation" class:stale={eq.stale} aria-label={what} aria-live="polite">
        {#if eq.state === 'found'}
          <span class="eq-label">{what}</span>
          <span class="eq-forms">
            {#each eq.latex as l, k (k)}
              {@const m = equationMarkup(l)}
              <span class="eq">{#if k > 0}<span class="eq-iff">⇔</span>{/if}{#if m}{@html m}{:else}{l}{/if}</span>
            {/each}
            <!-- 除く所（文書 6 の L5）: 媒介変数の範囲で届かない所。図では点線・白抜きの丸 -->
            {#if eq.excluded}
              <span class="eq-excluded" class:stale={eq.excludedStale} aria-label="除く所">
                {#each excludedPieces(eq.excluded) as piece, k (k)}
                  {@const m = piece.math ? equationMarkup(piece.s) : null}
                  {#if m}{@html m}{:else}{piece.s}{/if}
                {/each}
              </span>
            {:else if eq.excludedNote}
              <span class="eq-note">{eq.excludedNote}</span>
            {/if}
          </span>
        {:else if eq.state === 'failed'}
          <span class="eq-label">方程式は求められません（図だけ）</span>
          {#if eq.note}<span class="eq-note">{eq.note}</span>{/if}
        {:else}
          <span class="eq-label">方程式は、止まってから求めます</span>
        {/if}
      </div>
    {/if}

    <!-- 値の行。パラメータを使う行（valueReserve）は、下の厳密値と同じ升に出す -->
    {#if shownValue && !valueReserve}
      {@render valueRow(shownValue)}
    {/if}

    {#if item.directional && !item.error && !item.param}
      <!-- 点での方向微分: 記号の値 ∇f·û と定義の極限をくらべた結果（文書 2 の W1。2.3 の言葉） -->
      {@const notes = directionalNotes(item.directional)}
      {#if notes.length > 0}
        <p class="info directional" aria-label="方向微分の確かめ">
          {#each notes as line, k (k)}<span>{line}</span>{/each}
        </p>
      {/if}
      {#if item.directionalLesson && onLessonTheta}
        <!-- 方向微分の学習表示（文書 2 の W2。⚙ で入れる） -->
        <DirectionalLesson report={item.directional} data={item.directionalLessonData} theta={item.directionalLesson.theta} {flatView} onTheta={onLessonTheta} />
      {/if}
    {/if}

    {#if item.contour?.rows && !item.error && !item.param}
      <!-- 留数定理の内訳（文書 6 の Z4）: 閉じた経路の中の特異点ごとの回転数と留数。和が積分の値と合うときだけ（計算エンジンが確かめる） -->
      {@const ct = item.contour}
      <div class="residue-table" aria-label="留数定理の内訳">
        {#if ct.rows && ct.rows.length > 0}
          <table>
            <thead><tr><th>特異点 a<sub>k</sub></th><th>ind<sub>γ</sub>(a<sub>k</sub>)</th><th>Res<sub>z=a<sub>k</sub></sub> f</th></tr></thead>
            <tbody>
              {#each ct.rows as r, k (k)}
                <tr><td>{complexText(r.at)}</td><td>{r.index}</td><td>{complexText(r.residue, 10)}</td></tr>
              {/each}
            </tbody>
          </table>
        {/if}
        {#if ct.theoremLatex}
          {@const m = equationMarkup(ct.theoremLatex)}
          <span class="eq">{#if m}{@html m}{:else}{ct.theoremLatex}{/if}</span>
        {/if}
      </div>
    {/if}

    {#if exactReserve}
      <!-- 一番高い形の写しと本物を同じ升に重ね、高さは高いほう（exactReserve.ts） -->
      <div class="exact-reserve">
        {#each exactGhosts(exactReserve.drawn) as g, k (k)}<div class="exact-ghost" aria-hidden="true" inert><ExactValue exact={g.exact} drawn={g.drawn} /></div>{/each}
        {#if item.exact}<div class="exact-real"><ExactValue exact={item.exact} {onAddRow} drawn={exactDrawn} /></div>{/if}
      </div>
    {:else if valueReserve}
      <!-- パラメータを使う行（#281）: 値の行と最後に出た厳密値の写しを、本物と同じ升に重ね、高さは高いほう（動かしている間と止まった後で下の行が動かない）。一度出た高さは下げない（keepTallest） -->
      <div class="value-reserve" use:keepTallest={item.latex}>
        {#if valueGhost}<div class="value-ghost" aria-hidden="true" inert>{@render valueRow(valueGhost)}</div>{/if}
        {#if valueReserve.exact}<div class="value-ghost" aria-hidden="true" inert><ExactValue exact={valueReserve.exact} {onAddRow} /></div>{/if}
        <div class="value-real">
          {#if shownValue}{@render valueRow(shownValue)}{/if}
          {#if item.exact && !asInterval}<ExactValue exact={item.exact} {onAddRow} drawn={exactDrawn} />{/if}
        </div>
      </div>
    {:else if pairRow && pairExact?.latex === item.latex}
      <!-- 「点｜区間」の行: 点の厳密値の写しを同じ升に重ね、区間のとき・頼み直している間も場所を残す -->
      <div class="value-reserve">
        <div class="value-ghost" aria-hidden="true" inert><ExactValue exact={pairExact.exact} {onAddRow} /></div>
        {#if item.exact && !asInterval && !item.error}<div class="value-real"><ExactValue exact={item.exact} {onAddRow} drawn={exactDrawn} /></div>{/if}
      </div>
    {:else if item.exact && !item.error && !item.param}
      <ExactValue exact={item.exact} {onAddRow} drawn={exactDrawn} />
    {/if}
    </div>

    {#if hasSequenceTable && item.showSequenceTable}
      <SequenceTable values={item.sequenceTable} />
    {/if}

    {#if choosingFolder}
      <div class="folder-row">
        <span class="label">フォルダ</span>
        <select
          value={item.folder ?? 0}
          aria-label="この式を入れるフォルダ"
          onchange={(e) => {
            const v = e.currentTarget.value
            onFolder(v === 'new' ? 'new' : Number(v))
            choosingFolder = false
          }}
        >
          <option value={0}>なし（フォルダの外）</option>
          {#each folders as f (f.id)}
            <option value={f.id}>{f.name}</option>
          {/each}
          <option value="new">＋ 新しいフォルダ</option>
        </select>
        {#if onStep}
          <!-- ドラッグしにくい長い一覧・タッチの代わり（#271）。押した行は画面の同じ高さに残る（一覧をスクロールして合わせる） -->
          <button type="button" class="step" title="1 つ上へ（Alt+↑）" aria-label="式を 1 つ上へ" onclick={() => onStep(-1)}>上へ</button>
          <button type="button" class="step" title="1 つ下へ（Alt+↓）" aria-label="式を 1 つ下へ" onclick={() => onStep(1)}>下へ</button>
        {/if}
      </div>
    {/if}
    {#if item.showSettings && !item.param}
      <div
        class="row-settings"
        role="dialog"
        tabindex="-1"
        use:focusRowSettings
        id="row-settings-{item.id}"
        aria-label="式 {index + 1} の設定"
        onkeydown={(e) => {
          if (e.key !== 'Escape' || e.defaultPrevented) return
          e.stopPropagation()
          if (zoomPicking) onZoomPick?.()
          else closeRowSettings()
        }}
      >
        <header class="settings-heading">
          <button type="button" class="settings-back" onclick={closeRowSettings}>‹ 式一覧</button>
          <div class="settings-formula" role="math" aria-label={item.latex}>
            {#if sourcePreview}{@html sourcePreview}{:else}{item.latex}{/if}
          </div>
          <strong>式 {index + 1} の設定</strong>
        </header>
        <div class="tabs" role="tablist" aria-label="設定の項目">
          {#each tabs as t (t.id)}
            <button role="tab" class="tab" class:selected={tab === t.id} aria-selected={tab === t.id}
              disabled={t.disabled} onclick={() => (tab = t.id)}>{t.label}</button>
          {/each}
        </div>
        {#key tab}
        <div class="settings-content">
        {#if tab === 'look'}
        <div class="row wrap">
          <span class="label">色</span>
          <ColorPicker value={item.color} onChange={onColor} />
        </div>
        {#if onAsRange}
          <button class="add-slider" title="この式の内側を、すべての式の表示範囲にする（設定の「表示範囲」で直方体に戻せます）" onclick={onAsRange}>この中だけを表示</button>
        {/if}
          {#if onLines}
            <button type="button" class="link lines-open" aria-pressed={linesOpen} title="定義域に線を描くと、写した先の線を成分ごとの図に出す" onclick={onLines}>定義域に線を描いて像を見る札を{linesOpen ? '閉じる' : '開く'}</button>
          {/if}
          <!-- 分野ごとの見方のうち、入れると行の種類が変わって下の項目が出入りするもの（べき級数の収束円。文書 33 の TS4） -->
          <ViewSettings {item} {onView} ask={onAskView} field={fieldProps} top />
          <!-- 出す場所（小窓・本体。文書 18 の D2・文書 25 の FV14a）: 本体が 3D 表示だと、選ぶと曲面 ⇄ 2D の曲線で下の項目が入れ替わるので、
               「色」のすぐ下。理由はいつも 1 行の高さ。範囲・大きさの欄は共通の項目の後ろ -->
          {#if panePlace && onPlace && !panePlace.image}
            <div class="sliders">
              <span class="label">表示する場所</span>
              <select
                value={panePlace.choice}
                aria-label="表示する場所（小窓・本体）"
                onchange={(e) => {
                  const v = e.currentTarget.value
                  onPlace(v === 'pane' || v === 'main' ? v : undefined)
                }}
              >
                <option value="auto">{panePlace.point ? '自動（点の文字を使う行は小窓）' : '自動（本体）'}</option>
                <option value="pane">小窓</option>
                <option value="main">本体</option>
              </select>
            </div>
            <p class="hint pane-note">{panePlace.why}</p>
          {/if}
          <!-- z を複素数として読む（文書 6 の Z6）。押すと 3 変数の関数 ⇄ 複素関数の面で下の項目が入れ替わるので、「色」のすぐ下
               （上に出し入れのある項目を置かない。断面の積分のグラフのチェックは 3 変数の関数の 2D だけに出る） -->
          {#if onComplexZ && (complexZApplies || item.complexZ)}
            <label class="check">
              <input type="checkbox" checked={item.complexZ ?? false} onchange={(e) => onComplexZ(e.currentTarget.checked)} />
              z を複素数 x + iy として読む（複素関数 f(z)。z = f(x + iy) と書いたのと同じ）
            </label>
          {/if}
          {#if sliceGraphAvailable !== undefined && onSliceGraph}
            <label class="check">
              <input type="checkbox" checked={sliceGraphAvailable} onchange={(e) => onSliceGraph(e.currentTarget.checked)} />
              断面の積分のグラフ（断面の上の積分 A を、断面の位置のグラフにして式の下に出す。2D で断面を見ているとき）
            </label>
          {/if}
          <!-- 入れ子の … の段 m（文書 19 の D13）: 押しても行は出入りしない（極限のときはスライダーと数の欄を灰色にするだけ。docs/ui-layout.md） -->
          {#if onNestStage && (item.nestStageAvailable || item.nestStage !== undefined)}
            <div class="nest-stage" role="group" aria-label="入れ子の段 m">
              <label class="check">
                <!-- 外す（極限に戻す）と、欄の式も外す（⟲ と同じ。文書 20 の PF3） -->
                <input type="checkbox" checked={item.nestStage !== undefined} onchange={(e) => {
                  if (!e.currentTarget.checked) onFieldExpr?.('nestStage', null)
                  onNestStage(e.currentTarget.checked ? 1 : undefined)
                }} />
                段 m で打ち切る
              </label>
              <span class="nest-stage-row">
                <input
                  type="range"
                  min="0"
                  max={Math.max(NEST_STAGE_SLIDER, item.nestStage ?? 0)}
                  step="1"
                  value={item.nestStage ?? 1}
                  disabled={item.nestStage === undefined || bound('nestStage')}
                  title={bound('nestStage') ? BOUND_TITLE : undefined}
                  aria-label="段 m"
                  oninput={(e) => onNestStage(e.currentTarget.valueAsNumber)}
                />
                <!-- 数の欄（文書 20 の PF3。もとは端末の数字キーボードの欄で、空なら極限だった。極限は左のチェックで選ぶ。極限の間は薄くして押せない） -->
                <EditableValue
                  chars={5}
                  value={item.nestStage ?? 1}
                  label="段 m（0 以上の整数）"
                  disabled={item.nestStage === undefined}
                  onChange={(v) => onNestStage(v)}
                  {...fieldProps('nestStage')}
                />
                <button
                  class="sweep-play"
                  class:on={playingNestStage}
                  disabled={bound('nestStage')}
                  onclick={() => onPlayNestStage?.()}
                  aria-label={playingNestStage ? '止める' : '段を 1 つずつ増やす'}
                  title={bound('nestStage') ? BOUND_TITLE : playingNestStage ? '止める' : '今の段から 20 段まで、0.5 秒に 1 段ずつ増やす（極限・20 段以上のときは 0 段から）'}>{playingNestStage ? '❚❚' : '▶'}</button
                >
              </span>
            </div>
            <!-- 座標を含む ∞ の Σ・Π の行（D28）は部分和・部分積の文（どちらも 1 段落。行の種類は結果で決まり、押しても変わらない） -->
            {#if item.stageSeries}
              <p class="hint">∞ までの Σ・Π の代わりに、初めの m 項の部分和・部分積を描きます（x ∏(1 − x²/(k²π²)) なら m = 1, 2, 3 で零点が ±π, ±2π, ±3π と増える）。▶ で項を 1 つずつ増やし、曲線が極限に近づく様子を見られます</p>
            {:else}
              <p class="hint">極限の代わりに、種から m 段で打ち切った値を描きます（x の塔なら m = 1, 2, 3 で x, x^x, x^(x^x)）。▶ で段を 1 つずつ増やし、曲線が極限に近づく様子を見られます</p>
            {/if}
          {/if}
          <!-- 押しても位置が動かないように、曲線・面で同じ「色」のすぐ下（押すと面 ⇄ 複素平面の点で下の項目が入れ替わる） -->
          {#if onComplexEval && showComplexEval}
            <label class="check">
              <input type="checkbox" checked={item.complexEval ?? false} onchange={(e) => onComplexEval(e.currentTarget.checked)} />
              複素数として評価（式の実数を複素数として計算し、値を複素平面の点に描く。+0i を書いたのと同じ）
            </label>
          {/if}
          <!-- 結び目の図（文書 1 の U4）。押すと管の行は面 ⇄ 芯の線で下の項目が入れ替わるので、曲線・面で同じ「色」のすぐ下に出す。
               説明は共通の項目の後ろ（オン・オフで変わらない） -->
          {#if onKnotDiagram && flatView && (item.knotAvailable || item.knotDiagram)}
            <label class="check">
              <input type="checkbox" checked={item.knotDiagram ?? false} onchange={(e) => onKnotDiagram(e.currentTarget.checked)} />
              結び目の図（真上から見て、交わる所の下を通る線を切って描く。管は芯の線で描く）
            </label>
          {/if}
          <!-- 座標を複素数にする: 入れると 6 次元になり、曲率・高さの色・持ち上げ・測地線の欄が消える。押したチェックが動かないように、
               出し入れのある項目より上に置く（前は下にあり 75 px 上へ跳んでいた。#265）。説明は共通の項目の後ろ。
               式のすぐ下に ℂ がある行（等式）では、同じものなので出さない -->
          {#if showComplexCoords && !complexButton}
            <label class="check">
              <input type="checkbox" checked={item.complexCoords ?? false} onchange={(e) => onComplexCoords(e.currentTarget.checked)} />
              座標を複素数にする（x → x + i w、y → y + i w₂、z → z + i w₃。6 次元で見る）
            </label>
            {#if onComplexShadow && /=/.test(item.latex)}
              <label class="check">
                <input type="checkbox" checked={!!item.complexShadow} onchange={(e) => onComplexShadow(e.currentTarget.checked)} />
                複素数の解の射影（解の実部がとりうる範囲を重ね、選んだ点に対応する虚部をすべて表示する）
              </label>
            {/if}
          {/if}
          <!-- 媒介変数が3つ以上の図形の描き方（文書 16 の D3）。辺だけ（線の太さ）・面（面の濃さ）のどちらでも、1 行目のすぐ下の同じ位置に出す
               （前は辺だけにすると「辺だけ描く」のチェックが面の側にしか無く、消えて戻せなかった） -->
          <!-- 影の色分け（4 次元以上の表示の、点の座標で決まる図形）: 線・面のどちらの側でも同じ位置に出す。押しても出入りする項目は無い -->
          {#snippet hiddenColorRow()}
            {#if dims >= 4 && !flatView && item.params.length > 0}
              <label class="check">
                <input type="checkbox" checked={item.view?.hiddenColor === true} onchange={(e) => onView({ hiddenColor: e.currentTarget.checked || undefined })} />
                隠れた成分の値で色を付ける（射影で見えない {hiddenName} の値を色で表す）
              </label>
            {/if}
          {/snippet}
          {#snippet drawModeRow()}
            {#if item.params.length >= 3}
              <!-- 式の下の帯で選べる行では出さない -->
              {#if viewChoices?.name !== '図形の見せ方'}
                <div class="sliders">
                  <span class="label">描き方</span>
                  <select
                    value={drawMode}
                    aria-label="媒介変数が3つ以上の図形の描き方"
                    onchange={(e) => onDrawMode(e.currentTarget.value as DrawMode)}
                  >
                    <!-- 媒介変数 3 つの立体の既定は、範囲の直方体の 6 つの面の像（文書 16 の AC6） -->
                    <option value="sheets">{item.params.length === 3 ? '直方体の面（範囲の 6 つの面の像）' : '標本の面（媒介変数を2つずつ動かした面）'}</option>
                    <option value="edges">辺だけ</option>
                    {#if item.params.length === 3 || item.params.length === 4}<option value="outline">外側の境界（像の縁だけ）</option>{/if}
                    {#if (item.params.length === 3 || item.params.length === 4) && sectionCoord !== null}<option value="section">断面（{sectionName} の値で切る）</option>{/if}
                  </select>
                </div>
              {/if}
              <p class="hint draw-hint">{drawHint}</p>
            {/if}
          {/snippet}
          {#if onLinearHidden && isQuadraticForm(item.kind)}
            <!-- 2 次形式の行の主軸（文書 14 の LX10）: 曲線（2D）でも面（3D）でも同じ位置。外しても計算し直さない。
                 説明はチェックの後ろの決まった文（押しても出入りしない。docs/ui-layout.md） -->
            <label class="check">
              <input
                type="checkbox"
                checked={((item.linear?.hide ?? 0) & QUADRATIC_AXES_GROUP.bits) === 0}
                onchange={(e) => onLinearHidden(QUADRATIC_AXES_GROUP.bits, e.currentTarget.checked)}
              />
              {QUADRATIC_AXES_GROUP.label}
            </label>
            <p class="hint">
              主軸（紫の直線）は ½(A + Aᵀ) の固有ベクトルの向きで、楕円・双曲線はこの向きにそろいます。点は半軸の端（双曲線は頂点）で、
              固有値 λ の向きの半軸の長さは √(c/λ)（c は右辺）。円・球のように固有値が重なる向きは 1 つに決まらないので描きません（2D 表示の 3×3 の切り口にも描きません）
            </p>
          {/if}
          {#if onClassPaint && flatView && (readClassInfo(item.classResult)?.paint || item.classPaint)}
            <!-- 同値類の塗り分け（文書 13 の QT0・D14）。実数の台の類は曲線の側・平面の類は面の側なので、2 次形式の主軸と同じく曲線・面の分かれ目の前に置く。説明は入れても切っても同じ（押しても下の行が動かない） -->
            <label class="check">
              <input type="checkbox" checked={item.classPaint ?? false} onchange={(e) => onClassPaint(e.currentTarget.checked)} />
              類ごとに塗る
            </label>
            <p class="hint">
              {classPaintHint(readClassInfo(item.classResult)?.paint ?? 0) || '関係が u(x) = u(y)・u(x) − u(y) ∈ ℤ の形のときだけ塗れます'}。実数の台は横軸の下の帯、平面は画面全体を塗ります
            </p>
          {/if}
          {#if isCurve}
          {@render lineWidthRow()}
          {@render hiddenColorRow()}
          {@render drawModeRow()}
          {#if onLocusTrail && /^(軌跡|包絡線)/.test(item.kind ?? '')}
            <label class="check">
              <input type="checkbox" checked={item.locusTrail !== false} onchange={(e) => onLocusTrail(e.currentTarget.checked)} />
              残像（動かす文字と同じ名前のスライダーを ▶ で動かすと、今の点の跡を残す）
            </label>
            {#if onClearLocusTrail}
              <button type="button" class="locus-clear" onclick={() => onClearLocusTrail()}>残像を消す</button>
            {/if}
          {/if}
          {#if onLocusConstruction && /^(軌跡|包絡線)/.test(item.kind ?? '')}
            <label class="check">
              <input type="checkbox" checked={item.locusConstruction !== false} onchange={(e) => onLocusConstruction(e.currentTarget.checked)} />
              作図の線（点の定義に出てくる名前付きの点と、mid(A, P) の AP などの線分）
            </label>
          {/if}
          {#if onLocusEquation && /^(軌跡|包絡線)/.test(item.kind ?? '')}
            <label class="check">
              <input type="checkbox" checked={item.locusEquation !== false} onchange={(e) => onLocusEquation(e.currentTarget.checked)} />
              方程式を求める（媒介変数を消した多項式を式の下に出す。止まっているときだけ計算する）
            </label>
          {/if}
          <!-- 写像の行の格子（文書 4 の C0）。写像の行は線（isCurve）なので、線の設定の側に置く（前は面の側にあって出なかった） -->
          {#if onConformalGrid && isConformal}
            <label class="check">
              <input type="checkbox" checked={item.conformal?.polar ?? false} onchange={(e) => onConformalGrid({ polar: e.currentTarget.checked })} />
              極の格子 z = r·e^(iθ)（円と半直線。log z・z^n のように原点のまわりを見るとき）
            </label>
            <label class="check">
              線の本数
              <EditableValue
                chars={4}
                value={item.conformal?.lines ?? 16}
                label="写像の格子の、範囲を何等分するか"
                onChange={(n) => onConformalGrid({ lines: n })}
                {...fieldProps('conformal.lines')}
              />
              等分（族ごとに 1 本多く引きます）
            </label>
            <p class="hint">
              f が正則なら、方眼の直角は移した後も直角のまま（等角）。f′ = 0 の点と極・枝の切れ目では崩れ、線はそこで切れます。
              2 つの族は、Im z（θ）一定の線を式の色、Re z（r）一定の線を薄い色で描きます
            </p>
          {/if}
          {#if onLinearHidden && isLinear && item.linearRoles !== undefined}
            <!-- 線形写像の行の部品（文書 14 の LX1・D3）: 外しても計算し直さない -->
            <div class="linear-parts" role="group" aria-label="線形写像の図の部品">
              <!-- 部品の組は結果の部品で決まる（3D の行列は床の格子・立方体・球。LX6）。チェックを押しても組は変わらない -->
              {#each linearGroups(item.linearRoles) as g (g.label)}
                <label class="check">
                  <input type="checkbox" checked={((item.linear?.hide ?? 0) & g.bits) === 0} onchange={(e) => onLinearHidden(g.bits, e.currentTarget.checked)} />
                  {g.label}
                </label>
              {/each}
              <!-- 既定で出さない部品（文書 14 の LX3・D3）: 入れると図と式の下の文に足す。計算し直さない -->
              {#each linearOptional(item.linearRoles, item.linearTurn?.keys.size) as g (g.label)}
                <label class="check">
                  <input
                    type="checkbox"
                    checked={linearGroupShown(item.linear, g.bits)}
                    disabled={(item.linearStages?.k ?? 1) > 1}
                    onchange={(e) => onLinearHidden(g.bits, e.currentTarget.checked)}
                  />
                  {g.label}
                </label>
              {/each}
              {#if (item.linearRoles ?? 0) & LINEAR_PLANES_GROUP.bits}
                <!-- 3D の x = 0・y = 0 の平面の格子（LX6・D8）: 既定で出さない -->
                <label class="check">
                  <input type="checkbox" checked={linearGroupShown(item.linear, LINEAR_PLANES_GROUP.bits)} onchange={(e) => onLinearHidden(LINEAR_PLANES_GROUP.bits, e.currentTarget.checked)} />
                  {LINEAR_PLANES_GROUP.label}
                </label>
              {/if}
              {#if (item.linearRoles ?? 0) & LINEAR_RANK_GROUP.bits}
                <!-- 核と像（LX4）: 階数が落ちたときだけ。既定で出す。段に分けている間（LX7）は部品を出さないので押せない
                     （チェックは出したまま。「順に写す」の切り替えで出入りして、隣の位置がずれないように） -->
                <label class="check" title="核（灰色の破線。この向きの線は 1 点に潰れる）と像（太線。潰れた先の直線）">
                  <input
                    type="checkbox"
                    checked={((item.linear?.hide ?? 0) & LINEAR_RANK_GROUP.bits) === 0}
                    disabled={(item.linearStages?.k ?? 1) > 1}
                    onchange={(e) => onLinearHidden(LINEAR_RANK_GROUP.bits, e.currentTarget.checked)}
                  />
                  {LINEAR_RANK_GROUP.label}
                </label>
              {/if}
              <!-- 合成（文書 14 の LX7）: 積・べきの因子ごとに 1 段ずつ写す。因子が 1 つなら出さない -->
              {#if onLinearStaged && canStage(item.linearStages?.names)}
                <label class="check">
                  <input type="checkbox" checked={stagedOn(item.linear)} onchange={(e) => onLinearStaged(e.currentTarget.checked)} />
                  順に写す
                </label>
              {/if}
            </div>
            <p class="hint">{linearHint(item.linearTurn?.keys.size)}</p>
            <p class="hint">{linearAxesHint(item.linearTurn?.keys.size)}</p>
            {#if canStage(item.linearStages?.names)}
              <!-- 合成（LX7）: 「順に写す」の切り替えで出し入れしない（位置がずれないように）。分けられる式ならいつも出す。
                   「動かし方」より上に置く（下に置くと、切り替えで出入りする選べない理由の文の分だけ動く） -->
              <p class="hint">
                順に写す: AB は先に B、次に A で写します（右の因子から 1 段ずつ。A⁻¹A は行って戻る）。
                段に分けている間は、固有ベクトル・特異値の軸・核と像は出しません（全部掛けた行列のもので、途中の段とは合いません）。
                合成を 1 つの行列として調べるには、「順に写す」を外します
              </p>
            {/if}
            {#if onLinearPath}
              <!-- 動かし方（文書 14 の LX9・D2）: 切り替えても計算し直さない。選べない理由は項目の後ろ（det が決めるので、押しても出入りしない） -->
              {@const turnable = item.linearTurn ? canTurn(item.linearTurn.keys) : true}
              <div class="sliders">
                <span class="label">動かし方</span>
                <select
                  value={item.linear?.path ?? 'auto'}
                  aria-label="線形写像の動かし方"
                  onchange={(e) => onLinearPath(e.currentTarget.value as 'auto' | 'straight' | 'turn')}
                >
                  <option value="auto">自動（回転を含めば回転として）</option>
                  <option value="straight">まっすぐ</option>
                  <option value="turn" disabled={!turnable}>回転として</option>
                </select>
              </div>
              <p class="hint">
                回転として: A = QS（回転 Q と伸び縮み S。det A &gt; 0 のときだけ）に分け、Q を角度で回しながら S をまっすぐ進めます。回転は縮まずに回ります。
                まっすぐ: 点が (1 − s) x + s A x とまっすぐ動き、固有ベクトルの直線が動きの間ずっと保たれますが、回転は途中で縮みます（180° は 1 点に潰れる）
              </p>
              {#if item.linearTurn && !turnable}
                <p class="hint">{linearPathReason(item.linearTurn.keys, item.linearTurn.label, item.linearTurn.names)}</p>
              {/if}
            {/if}
          {/if}
          {:else}
          <!-- 脱出時間の図（文書 3 の F2）・ニュートン法の図（F3）・敷き詰め（Y1）は不透明な画素ごとの塗りなので、面の濃さは出さない（下の ⚙ の色の項目で見た目を変える）。
               3D のフラクタル（I3）も不透明な光線の面 -->
          {#if sceneOnly}{@render lineWidthRow()}{/if}
          {#if !/^(脱出時間|ニュートン法|敷き詰め)/.test(item.kind ?? '') && !fractal3d && !(sceneOnly && (item.scene?.fills.length === 0 || item.scene?.feature === 'chain'))}
          <div class="sliders">
            <span class="label">面の濃さ</span>
            <input
              type="range"
              min="0"
              max="1"
              step="0.05"
              value={item.opacity}
              aria-label="面の濃さ"
              disabled={bound('opacity')}
              title={bound('opacity') ? BOUND_TITLE : undefined}
              oninput={(e) => onOpacity(e.currentTarget.valueAsNumber)}
            />
            <span class="value">
              <EditableValue
                chars={5}
                value={item.opacity * 100}
                label="面の濃さ（%）"
                suffix="%"
                format={(v) => String(Math.round(v))}
                onChange={(v) => onOpacity(v / 100)}
                {...fieldProps('opacity')}
              />
            </span>
          </div>
          {/if}
          {#if onBackColor && !flatView && (surfaceKind || isSurface)}
            <!-- 裏の色: 色の見本は同じ行の右に出し、行の高さは先に取っておく（入れても並びが動かない） -->
            <div class="back-color">
              <label class="check" title="曲面の表と裏を別の色で塗ります（裏は、媒介変数の順 u → v で右ねじの向きの反対側。z = f(x, y) では下側）">
                <input
                  type="checkbox"
                  checked={!!item.backColor}
                  onchange={(e) => onBackColor(e.currentTarget.checked ? (parseInt(item.color.slice(1, 3), 16) > parseInt(item.color.slice(5, 7), 16) ? '#2d70b3' : '#fa7e19') : undefined)}
                />
                裏を別の色にする
              </label>
              {#if item.backColor}<ColorPicker value={item.backColor} onChange={(c) => onBackColor(c)} />{/if}
            </div>
          {/if}

          {@render hiddenColorRow()}
          {#if item.params.length === 2 && !flatView}<SurfaceAreaSettings {item} {onView} />{/if}
          {@render drawModeRow()}
          {#if isSheets && drawMode === 'sheets'}
            <div class="sliders">
              <span class="label">中の面</span>
              <input
                type="range"
                min="1"
                max={MAX_LAYERS}
                step="1"
                value={item.layers ?? 1}
                aria-label="中の面（固定する媒介変数の分割数）"
                disabled={bound('layers')}
                title={bound('layers') ? BOUND_TITLE : undefined}
                oninput={(e) => onLayers(e.currentTarget.valueAsNumber)}
              />
              <span class="value">
                <EditableValue
                  chars={5} value={item.layers ?? 1} label="固定する媒介変数の分割数" suffix=" 等分" onChange={onLayers} {...fieldProps('layers')} />
              </span>
            </div>
            <p class="hint">
              1 等分なら、固定する値は範囲の両端だけ。増やすと、範囲の途中の値に固定した面（中を通る面）も描きます。
            </p>
          {/if}
          {#if isField && onField}
            <!-- ベクトル場の描き方（文書 4 の B3・D8）: 矢印・LIC・LIC と矢印。LIC は 2D 表示だけ -->
            <!-- 式の下の帯で選べる行では出さない -->
            {#if viewChoices?.name !== 'ベクトル場の見せ方'}
              <div class="sliders">
                <span class="label">描き方</span>
                <select
                  value={item.field?.draw ?? 'arrows'}
                  aria-label="ベクトル場の描き方"
                  onchange={(e) => onField({ draw: e.currentTarget.value as 'arrows' | 'lic' | 'both' })}
                >
                  <option value="arrows">矢印</option>
                  <option value="lic">LIC（流れの筋）</option>
                  <option value="both">LIC と矢印</option>
                </select>
              </div>
            {/if}
            {#if (item.field?.draw ?? 'arrows') !== 'arrows'}
              <div class="sliders">
                <span class="label">筋の長さ</span>
                <input
                  type="range"
                  min="5"
                  max="60"
                  step="1"
                  value={item.field?.licLength ?? 20}
                  aria-label="LIC の筋の長さ（たどる歩数）"
                  onchange={(e) => onField({ licLength: e.currentTarget.valueAsNumber })}
                />
                <span class="value">{item.field?.licLength ?? 20}</span>
              </div>
              <label class="check">
                <input type="checkbox" checked={item.field?.licMono ?? false} onchange={(e) => onField({ licMono: e.currentTarget.checked })} />
                白黒だけ（大きさの色を重ねない）
              </label>
              <p class="hint">
                LIC は、砂嵐の模様を流れに沿ってなぞって平均した絵で、流れの向きが筋になって見えます（どちら向きかは見えないので、向きは矢印で）。
                色は場の大きさ |F|（矢印と同じ色の対応を淡くしたもの）。2D 表示で、回転していない場だけ描きます
              </p>
            {/if}
            <!-- ベクトル場の矢印（計画 M8）。色は大きさ（色の対応表は「見せ方」と同じ）。LIC だけのときは矢印を描かないので出さない -->
            {#if item.field?.draw !== 'lic'}
            <div class="sliders">
              <span class="label">矢印の数</span>
              <input
                type="range"
                min="4"
                max="24"
                step="1"
                value={item.field?.count ?? (flatView ? 18 : 9)}
                aria-label="各軸の矢印の数"
                onchange={(e) => onField({ count: e.currentTarget.valueAsNumber })}
              />
              <span class="value">{item.field?.count ?? (flatView ? 18 : 9)}</span>
            </div>
            <label class="check">
              <input type="checkbox" checked={item.field?.unit ?? false} onchange={(e) => onField({ unit: e.currentTarget.checked })} />
              矢印の長さをそろえる（向きだけを見る。色は大きさ）
            </label>
            {#if flatView}
              <!-- 面に垂直な成分の色（文書 10 の SL8）。成分が 3 つで、垂直な成分が 0 でない場だけ効く -->
              <label class="check">
                <input type="checkbox" checked={!(item.field?.normalOff ?? false)} onchange={(e) => onField({ normalOff: !e.currentTarget.checked || undefined })} />
                垂直な成分を色で（手前が赤・奥が青）
              </label>
              {#if !(item.field?.normalOff ?? false) && /面に垂直な成分/.test(item.kind ?? '')}
                <p class="hint">
                  矢印は面の中の 2 成分、色は面を突き抜ける成分（赤 = 手前、縦の座標が増える向き・青 = 奥）。色の範囲は設定の箱の全体で決め、断面を動かしても変えません。
                  面の中の成分が 0 の点は、丸で示します
                </p>
              {/if}
            {/if}
            {/if}
            <label class="check">
              <input
                type="checkbox"
                checked={(item.field?.stream ?? 0) > 0}
                onchange={(e) => onField({ stream: e.currentTarget.checked ? 4 : 0 })}
              />
              流線を描く（格子の点から、場に沿って進む曲線）
            </label>
            {#if (item.field?.stream ?? 0) > 0}
              <div class="sliders">
                <span class="label">流線の始点</span>
                <input
                  type="range"
                  min="1"
                  max="8"
                  step="1"
                  value={item.field?.stream ?? 4}
                  aria-label="流線の始点の各軸の数"
                  onchange={(e) => onField({ stream: e.currentTarget.valueAsNumber })}
                />
                <span class="value">{item.field?.stream}</span>
              </div>
            {/if}
          {/if}
          {#if onBoolean}
            <label class="check">
              <input type="checkbox" checked={(item.boolean ?? false) || isBooleanNotation(item.latex)} onchange={(e) => onBoolean(e.currentTarget.checked)} />
              ブール代数として読む（論理回路の記法: + は OR、並べると AND、上線・' は NOT、Σm・ΠM・d）
            </label>
          {/if}
          {#if canWall}
            <label class="check">
              <input type="checkbox" checked={item.walls ?? false} onchange={(e) => onWalls(e.currentTarget.checked)} />
              値が飛ぶ所（floor の段差など）に壁を描く
            </label>
          {/if}
          {#if onCurvature && !flatView && (item.curvatureAvailable || item.curvature)}
            <!-- 式の下の帯で選べる行では出さない -->
            {#if !viewChoices?.choices.some((v) => v.id === 'gauss')}
              <div class="complex-mode">
                <span class="label">曲率で色分け</span>
                <select
                  value={item.curvature ?? 'off'}
                  aria-label="曲率で色分け"
                  onchange={(e) => {
                    const v = e.currentTarget.value
                    onCurvature(v === 'gauss' || v === 'mean' ? v : undefined)
                  }}
                >
                  <option value="off">しない</option>
                  <option value="gauss">ガウス曲率 K</option>
                  <option value="mean">平均曲率 H</option>
                </select>
              </div>
            {/if}
            {#if item.curvature && item.curvatureAvailable}
              <p class="hint">
                {#if item.curvature === 'gauss'}
                  赤は K &gt; 0（球のようにどの向きにも同じ側へ曲がる）、青は K &lt; 0（鞍のように向きで曲がる側が変わる）、白は K = 0（平面・円柱）。
                {:else}
                  赤は H &gt; 0、青は H &lt; 0、白は H = 0（極小曲面）。陰関数は F &lt; 0 の側へ曲がると正、z = f(x, y) は下に凸で正、媒介変数の曲面は法線 r_u × r_v の向きで符号が決まります。
                {/if}
                色の範囲は |値| の 95 % が入る ±q（説明の欄に出ます）。曲率の色分けをしている式はメッシュで描きます
              </p>
            {/if}
          {/if}
          {#if onFreehand && /^周転円/.test(item.kind ?? '')}
            {#if flatView}
              <button type="button" class="freehand" class:on={drawing} onclick={() => onFreehand()}>
                {drawing ? '描くのをやめる' : '✎ なぞって描く'}
              </button>
              <p class="hint">
                {drawing ? 'グラフの上を指（マウス）でなぞってください。離すと、その線が点のリストの行になり、周転円で描き直されます' : '押してからグラフの上をなぞると、その線を周転円で描きます（描く間はパン・拡大が止まります）'}
              </p>
            {:else}
              <p class="hint">✎ なぞって描くのは 2D 表示のときだけです</p>
            {/if}
          {/if}
          {#if onEpicyclesByK && /^周転円/.test(item.kind ?? '')}
            <label class="check">
              <input type="checkbox" checked={item.epicyclesByK ?? false} onchange={(e) => onEpicyclesByK(e.currentTarget.checked)} />
              k = 1, −1, 2, −2, … の順に並べる（オフなら c₀ の後を半径の大きい順。N 個に入る円が変わります）
            </label>
          {/if}
          <!-- 脱出時間の図（文書 3 の F2・D3）: 脱出半径・色の周期・ずれ・内側の色。項目の数は変わらない（押しても下の項目が動かない）。
               長い説明は最後 -->
          {#if onFractal && fractal3d}
            <!-- 3D のフラクタルの面の塗り方（文書 3 の I2。歩数・軌道の罠を F8 の配色で） -->
            <DePaint fractal={item.fractal} {onFractal} fields={itemFields} />
          {/if}
          {#if onFractal && /^脱出時間/.test(item.kind ?? '')}
            {@const look = fractalLook(item.fractal)}
            {@render motionSwitch('飛んでいくまでの回数で塗る')}
            <div class="sliders">
              <span class="label">色のずれ</span>
              <input type="range" min="0" max="1" step="0.01" value={look.shift} aria-label="色のずれ"
                disabled={bound('fractal.shift')} title={bound('fractal.shift') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ shift: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={look.shift} label="色のずれ" onChange={(v) => onFractal({ shift: v })} {...fieldProps('fractal.shift')} />
              </span>
            </div>
            {#if iterateMotion}
              {@render motionItems(false)}
              <FractalPaint kind="escape" fractal={item.fractal} {onFractal} motion fields={itemFields} />
              <p class="hint">
                並べた点 q ごとに、初項から漸化式で z₀, z₁, … と動かします（マンデルブロ集合の形なら z₀ = 0 から、ジュリア集合の形なら q から）。
                色は始めの点の向き（範囲の中心から見た偏角）。飛んでいく点は表示範囲の 4 倍の外で消えます
              </p>
            {:else}
            <div class="sliders">
              <span class="label">脱出半径</span>
              <EditableValue chars={5} value={fractalRadius(item.fractal)} label="脱出半径 R" onChange={(r) => onFractal({ radius: r })} {...fieldProps('fractal.radius')} />
            </div>

            <label class="check">
              <input type="checkbox" checked={item.fractal?.deepIter !== false} onchange={(e) => onFractal({ deepIter: e.currentTarget.checked ? undefined : false })} />
              深い拡大で、回数 N を深さに合わせて増やす
            </label>
            {#if flatView && onZoomHere && onZoomPick}
              <ZoomTarget zoom={item.fractal?.zoom} picking={zoomPicking} pick={onZoomPick}
                apply={onZoomHere} remove={() => onFractal({ zoom: undefined })} />
            {/if}
            <div class="sliders">
              <span class="label">色の周期</span>
              <input type="range" min="2" max="256" step="1" value={look.period} aria-label="色の周期（何回で配色を 1 周するか）"
                disabled={bound('fractal.period')} title={bound('fractal.period') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ period: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={look.period} label="色の周期" suffix=" 回" onChange={(v) => onFractal({ period: v })} {...fieldProps('fractal.period')} />
              </span>
            </div>
            <div class="row wrap">
              <span class="label">内側の色</span>
              <ColorPicker value={look.inside} onChange={(c) => onFractal({ inside: c })} />
            </div>
            <!-- ジュリア集合の小窓（文書 3 の F4）: マンデルブロ集合の形の行だけ（初項が座標を使わず、規則が座標を使う） -->
            {#if item.juliaAvailable}
              <label class="check">
                <input type="checkbox" checked={item.fractal?.julia === true} onchange={(e) => onFractal({ julia: e.currentTarget.checked })} />
                ジュリア集合の小窓（図の上の点 c の J_c を右下に。押すと c を固定）
              </label>
            {/if}
            <!-- 色の付け方（文書 3 の F8）: 塗り方・配色・写し方・内側。塗り方ごとの項目はこの中のいちばん下 -->
            <FractalPaint kind="escape" fractal={item.fractal} {onFractal} cpu={item.iterateState?.cpu === true} deep={item.iterateState?.raster === true} fields={itemFields} />
            <p class="hint">
              色は、飛んでいくまでの回数 ν を周期で割った小数部で配色（既定は紺 → 青 → 白 → 橙の環）を回します（周期 32 なら 32 回で 1 周）。いつまでも飛ばない点は内側の色。
              脱出半径 R を大きくすると色のむらが減ります（回数は R = 2 で数えるより少し多くなります）。点を押すと、その点の回数を出します。
              深い拡大（幅 10⁻¹² より細かい）では、回数を max(N, 64(1 + log₂(3/幅))) まで増やします（幅 10⁻¹⁰⁰ で 21,426 回。切ると N のまま）
            </p>
            {#if fractalRadius(item.fractal) > FRACTAL_RADIUS_SMOOTH}
              <p class="hint">脱出半径が 10⁹ を超えています。GPU の 32 ビットの数では |z|² があふれて、色のなめらかさが一部なくなることがあります</p>
            {/if}

            {/if}
          {/if}
          <!-- ニュートン法の図（文書 3 の F3）: 明るさの減り方・色のずれ・収束しない点の色（どれも計算し直さない）。長い説明は最後。
               収束の図（F6 の 3）も同じ項目（根の代わりに収束先）。2 変数のニュートン法（F6 の 2）は、見せ方で入れ替わる項目より上に曲線の切り替え -->
          {#if onFractal && /^(ニュートン法|収束)/.test(item.kind ?? '')}
            {@const look = fractalLook(item.fractal)}
            {@const conv = /^収束/.test(item.kind ?? '')}
            {@render motionSwitch(conv ? '収束先で塗る' : '収束した根で塗る')}
            <div class="sliders">
              <span class="label">色のずれ</span>
              <input type="range" min="0" max="1" step="0.01" value={look.shift} aria-label="色のずれ"
                disabled={bound('fractal.shift')} title={bound('fractal.shift') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ shift: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={look.shift} label="色のずれ" onChange={(v) => onFractal({ shift: v })} {...fieldProps('fractal.shift')} />
              </span>
            </div>
            <div class="row wrap">
              <span class="label">収束しない点</span>
              <ColorPicker value={look.inside} onChange={(c) => onFractal({ inside: c })} />
            </div>
            {#if /^ニュートン法（.*2 変数/.test(item.kind ?? '')}
              <label class="check">
                <input type="checkbox" checked={item.fractal?.curves !== false} onchange={(e) => onFractal({ curves: e.currentTarget.checked ? undefined : false })} />
                X = 0・Y = 0 の曲線と根（交点）を重ねる
              </label>
            {/if}
            {#if iterateMotion}
              {@render motionItems(true)}
              <FractalPaint kind="newton" {conv} fractal={item.fractal} {onFractal} motion fields={itemFields} />
              {#if conv}
              <p class="hint">
                並べた点を初項の点にして漸化式で z₀, z₁, … と動かします。点は吸引的な不動点・周期軌道へ集まります。表示範囲の 4 倍の外に出た点は描きません
              </p>
              {:else}
              <p class="hint">
                並べた点を始点に z − f(z)/f′(z) をくり返し、点そのものを動かします。点は根へ収束し、境目の近くの点は大きく動きます
                （f′(z) ≈ 0 の近くの点は 1 回で遠くへ飛ぶ）。表示範囲の 4 倍の外に出た点は描きません
              </p>
              {/if}
            {:else}
            <div class="sliders">
              <span class="label">明るさ</span>
              <input type="range" min="1" max="64" step="1" value={look.fade} aria-label="明るさの減り方（何回で明るさが半分になるか）"
                disabled={bound('fractal.fade')} title={bound('fractal.fade') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ fade: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={look.fade} label="明るさが半分になる回数" suffix=" 回" onChange={(v) => onFractal({ fade: v })} {...fieldProps('fractal.fade')} />
              </span>
            </div>
            <!-- 色の付け方（文書 3 の F8）: 塗り方（根ごと・収束の回数だけ）・配色・写し方・領域の種類 -->
            <FractalPaint kind="newton" {conv} fractal={item.fractal} {onFractal} cpu={item.iterateState?.cpu === true} deep={item.iterateState?.raster === true} fields={itemFields} />
            {#if conv}
            <p class="hint">
              画素の点から漸化式をくり返し、収束先（吸引的な不動点・周期軌道）で色相を分けます（同じ軌道の点は同じ色）。収束までの回数が多いほど暗く、
              「明るさ」の回数で半分ほどになります。N 回で収束しない点・発散する点は「収束しない点」の色。収束先には点を描きます。点を押すと、収束先と回数を表示します
            </p>
            {:else}
            <p class="hint">
              画素の点を始点にニュートン法 z − a·f(z)/f′(z) をくり返し、収束した根で色相を分けます（根を偏角の順に並べて等分）。収束までの回数が多いほど暗く、
              「明るさ」の回数で半分ほどになります。N 回で根に収束しない点は「収束しない点」の色。根の位置には点を描きます。点を押すと、収束した根と回数を表示します。
              緩和係数 a（newton(f, 50, a)）は、単根で誤差を 1 回ごとに |1 − a| 倍にします（a = 1 で 2 次の収束、|1 − a| ≥ 1 では根が点を引き付けない）
            </p>
            {/if}
            {/if}
          {/if}
          <!-- 反復の写像の行（文書 3 の F5）: いつも点の群を動かす。色のずれ・範囲・数 -->
          {#if onFractal && /^反復の写像/.test(item.kind ?? '')}
            {@const look = fractalLook(item.fractal)}
            <div class="sliders">
              <span class="label">色のずれ</span>
              <input type="range" min="0" max="1" step="0.01" value={look.shift} aria-label="色のずれ"
                disabled={bound('fractal.shift')} title={bound('fractal.shift') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ shift: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={look.shift} label="色のずれ" onChange={(v) => onFractal({ shift: v })} {...fieldProps('fractal.shift')} />
              </span>
            </div>
            {@render motionItems(false)}
            <FractalPaint kind="escape" fractal={item.fractal} {onFractal} motion fields={itemFields} />
            <p class="hint">
              並べた点 q を始めの点にして、定義した写像 g で q, g(q), g(g(q)), … と動かします（orbit は 1 つの初項の軌道、iterate は範囲いっぱいの初項の群）。
              色は始めの点の向き（範囲の中心から見た偏角）。表示範囲の 4 倍の外に出た点・値が無限大になった点は描きません
            </p>
          {/if}
          <!-- 敷き詰め {p, q}（文書 3 の Y1）: 塗り方・辺の太さ・配色・周期・ずれ・逆。項目は塗り方にかかわらず全部出す
               （切り替えても下の項目が動かない。配色の帯を押すと配色の塗り方になる）。説明は最後 -->
          {#if onFractal && /^敷き詰め/.test(item.kind ?? '')}
            {@const tl = tilingLook(item.fractal, item.color)}
            <div class="complex-mode">
              <span class="label">塗り方</span>
              <select
                value={tl.palette ? 'palette' : 'two'}
                aria-label="敷き詰めの塗り方"
                onchange={(e) => onFractal({ tileFill: e.currentTarget.value === 'palette' ? 'palette' : undefined })}
              >
                <option value="two">三角形の偶奇（式の色の 2 色）</option>
                <option value="palette">配色（原点の多角形からの距離）</option>
              </select>
            </div>
            <div class="sliders">
              <span class="label">辺の太さ</span>
              <input type="range" min="0" max="8" step="0.5" value={Math.min(tl.edge, 8)} aria-label="敷き詰めの辺の太さ（px）"
                disabled={bound('fractal.edge')} title={bound('fractal.edge') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ edge: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={tl.edge} label="敷き詰めの辺の太さ（0 で描かない）" suffix=" px" onChange={(v) => onFractal({ edge: v })} {...fieldProps('fractal.edge')} />
              </span>
            </div>
            <PaletteStrip
              value={item.fractal?.palette ?? 'hue'}
              label="敷き詰めの配色"
              fields={itemFields}
              fieldPrefix="palette"
              onChange={(sp) => onFractal({ palette: sp === 'hue' ? undefined : sp, tileFill: 'palette' })}
            />
            <div class="sliders">
              <span class="label">色の周期</span>
              <input type="range" min="1" max="24" step="1" value={tl.period} aria-label="敷き詰めの色の周期（多角形の何層で配色を 1 周するか）"
                disabled={bound('fractal.tilePeriod')} title={bound('fractal.tilePeriod') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ tilePeriod: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={tl.period} label="敷き詰めの色の周期" suffix=" 層" onChange={(v) => onFractal({ tilePeriod: v })} {...fieldProps('fractal.tilePeriod')} />
              </span>
            </div>
            <div class="sliders">
              <span class="label">色のずれ</span>
              <input type="range" min="0" max="1" step="0.01" value={tl.shift} aria-label="敷き詰めの色のずれ"
                disabled={bound('fractal.shift')} title={bound('fractal.shift') ? BOUND_TITLE : undefined}
                oninput={(e) => onFractal({ shift: e.currentTarget.valueAsNumber })} />
              <span class="value">
                <EditableValue chars={5} value={tl.shift} label="敷き詰めの色のずれ" onChange={(v) => onFractal({ shift: v })} {...fieldProps('fractal.shift')} />
              </span>
            </div>
            <label class="check">
              <input type="checkbox" checked={item.fractal?.reverse === true} onchange={(e) => onFractal({ reverse: e.currentTarget.checked ? true : undefined })} />
              配色の向きを逆に
            </label>
            <p class="hint">
              画素の点を、基本の三角形（多角形の中心・辺の中点・頂点を結ぶ、角 π/p・π/2・π/q の三角形）の 3 本の辺で鏡に映しては戻し、
              映した回数の偶奇で 2 色に塗ります。配色の塗り方は、点を含む多角形の中心が原点の多角形の中心からどれだけ離れているか（内接円の直径を 1 層）で色を決めます。
              辺の太さは画面の px（0 で線を描かない。欄には上限なく入れられます）。上限の回数で戻りきらない点（縁のすぐ近く）は灰色。点を押すと、その多角形の中心までの距離と三角形の偶奇を出します
            </p>
          {/if}
          {#if onIfsPoints && (item.ifsPoints || /^IFS（.*カオス・ゲーム/.test(item.kind ?? ''))}
            <!-- IFS のカオス・ゲームの点の数（文書 3 の I1） -->
            <label class="check">
              点の数
              <EditableValue chars={8} value={item.ifsPoints ?? 100000} label="IFS のカオス・ゲームの点の数" onChange={(n) => onIfsPoints(n)} {...fieldProps('ifsPoints')} />
            </label>
            <p class="hint">
              写像を、ヤコビ行列式の大きさに比例した確率（最小 1%）で選んでは当てた点を何個描くか（既定 100,000。上限はありません）。
              乱数の種は決めてあるので、同じ式なら同じ点になります
            </p>
            {#if onFractal}
              <!-- IFS の点の色（文書 3 の F8）。帯と「向きを逆に」は入り切りにかかわらず出す（押しても位置が動かない） -->
              <label class="check">
                <input
                  type="checkbox"
                  checked={item.fractal?.ifsPaint === true}
                  onchange={(e) => onFractal({ ifsPaint: e.currentTarget.checked ? true : undefined })}
                />
                点を配色で塗る（当てた写像の並びで色を決める）
              </label>
              <PaletteStrip
                value={item.fractal?.palette ?? 'hue'}
                label="IFS の点の配色"
                fields={itemFields}
                fieldPrefix="palette"
                onChange={(sp) => onFractal({ palette: sp === 'hue' ? undefined : sp, ifsPaint: true })}
              />
              <label class="check">
                <input
                  type="checkbox"
                  checked={item.fractal?.reverse === true}
                  onchange={(e) => onFractal({ reverse: e.currentTarget.checked ? true : undefined })}
                />
                配色の向きを逆に
              </label>
              <p class="hint">
                写像 k（m 個の中の 0〜m − 1 番）を当てるたびに、色の位置を s ← (s + k/(m − 1))/2 とします（最後に当てた写像ほど重い）。
                同じ写像の像の部分が近い色になり、その中の小さな像ごとに色が少しずつずれます
              </p>
            {/if}
            <!-- 重い点の数の知らせ・戻したときの理由（止めない。押した欄より下の最後に出すので、欄の位置は動かない） -->
            {#if item.ifsNote}
              <p class="hint">{item.ifsNote}</p>
            {:else if (item.ifsPoints ?? 0) > IFS_WARN_POINTS}
              <p class="hint">点が 100 万を超えています。重くなることがあります</p>
            {/if}
          {/if}
          {#if onDimension && (item.dimensionAvailable || item.dimension)}
            <!-- 次元を測る（文書 3 の I4・D12） -->
            <label class="check">
              <input type="checkbox" checked={item.dimension ?? false} onchange={(e) => onDimension(e.currentTarget.checked)} />
              次元を測る（ボックス計数）
            </label>
            {#if item.dimension}
              <p class="hint">
                図形を一辺 ε の箱で覆うのに要る箱の数 N(ε) が ε^(−D) のように増えるときの D です（線なら箱を半分にすると数が 2 倍で D = 1、面なら 4 倍で D = 2）。
                箱を図形の幅の 1/4 から半分ずつ小さくして数え、log N と log(1/ε) の傾きを求めます（箱の格子を 3 通りずらして平均）。
                数える範囲で値が変わる目安です。点が少ない・深さが浅いと「細かさが足りません」になります。
                脱出時間の図は、表示範囲の画像で脱出する点としない点の境目を数えます（拡大すると値が変わります）。
                写像がすべて相似変換の IFS には、縮小率 r から Σ rᵢ^s = 1 で決まる相似次元 s も出します（写像の像が重ならないときの次元）
              </p>
            {/if}
          {/if}
          {#if onWeierstrassPolar && /^極小曲面/.test(item.kind ?? '')}
            <label class="check">
              <input type="checkbox" checked={item.weierstrassPolar ?? false} onchange={(e) => onWeierstrassPolar(e.currentTarget.checked)} />
              極の格子 z = u·e^(iv)（u は半径・v は角度。カテノイド・ヘリコイドのように原点に極があるとき）
            </label>
          {/if}
          {#if onSurfaceModel && item.latex.includes('\\operatorname{surface}')}
            <label class="check">
              <input type="checkbox" checked={item.surfaceModel !== false} onchange={(e) => onSurfaceModel(e.currentTarget.checked)} />
              標準の形を描く
            </label>
            <p class="hint">
              分類した曲面のおなじみの形: 球、穴 g 個のトーラス（トーラスを横に並べてつなぐ。g ≤ 6）、射影平面はクロスキャップ、
              クラインの壺（この 2 つは 3 次元では自分と交わります）。クロスキャップ 3 個以上は描きません
            </p>
          {/if}
          {#if onSetPaint && flatView && (item.setInfo || item.setPaint)}
            <label class="check">
              <input type="checkbox" checked={item.setPaint ?? false} onchange={(e) => onSetPaint(e.currentTarget.checked)} />
              内部・境界・外部を塗り分ける
            </label>
            {#if item.setPaint}
              <p class="hint">
                内部は式の色、境界は太い線（集合に入る境界は実線、入らない境界は破線）、外部は灰色で塗ります。
                境界がすべて実線なら閉集合、すべて破線なら開集合、混ざっていればどちらでもありません（表示範囲の中で・数値で判定）
              </p>
            {/if}
          {/if}
          {#if onSetTerms && (item.setTerms || (item.setAccumulationResult && [1, 2].includes(item.setAccumulationResult[0])))}
            <!-- 点の列の項の数（文書 11 の PT3） -->
            <label class="check">
              項の数
              <EditableValue chars={7} value={item.setTerms ?? 2000} label="点の列の項の数" onChange={(n) => onSetTerms(n)} {...fieldProps('setTerms')} />
            </label>
            <p class="hint">
              条件に上の端が無い点の列（n ∈ ℕ）を何項まで描くか（10〜100,000。既定 2,000）。集積点は、後ろの半分の項の集まり方と、
              列（と周期 8 までの部分列）の極限から推定します
            </p>
          {/if}
          {#if onSetComponents && flatView && (item.setComponentsAvailable || item.setComponents)}
            <label class="check">
              <input type="checkbox" checked={item.setComponents ?? false} onchange={(e) => onSetComponents(e.currentTarget.checked)} />
              連結成分を数える（成分ごとに色分け）
            </label>
            {#if item.setComponents}
              <p class="hint">
                集合の連結成分の個数と、集合に囲まれた穴の数を数え、成分ごとに色を変えます。
                表示範囲を 512 × 512 の升（動かしている間は 128 × 128）に分けて数える近似なので、升より細い部分やすき間があると、個数を誤ることがあります（線だけの部分・点は数えません）。
                集合から抜いた線（破線で、両側が集合）はつながりを切ります。平面の領域では、成分の数 − 穴の数 がオイラー標数 χ です
              </p>
            {/if}
          {/if}
          {#if onMultiplicity && flatView && (item.multiplicityAvailable || item.multiplicity)}
            <!-- 像集合の重なりの回数（文書 13 の MP0・D9）。説明は選び方で変えない（押しても下の行が動かない） -->
            <div class="complex-mode">
              <span class="label">重なりの色分け</span>
              <select
                value={item.multiplicity?.mode ?? 'auto'}
                aria-label="重なりの色分け"
                onchange={(e) => {
                  const v = e.currentTarget.value
                  onMultiplicity({ mode: v === 'on' || v === 'off' ? v : undefined })
                }}
              >
                <option value="auto">自動</option>
                <option value="on">いつも</option>
                <option value="off">しない</option>
              </select>
            </div>
            <label class="check">
              <input
                type="checkbox"
                checked={item.multiplicity?.signed ?? false}
                disabled={item.multiplicity?.mode === 'off'}
                onchange={(e) => onMultiplicity({ signed: e.currentTarget.checked || undefined })}
              />
              向きを付けて数える（写像度）
            </label>
            <p class="hint">
              平面の各点に、パラメータの何点が移ってくるかを数え、2 重は式の色を少し暗く、3 重以上はもっと暗く塗ります（自動は 2 重以上が見つかったときだけ）。
              向きを付けると、裏返った所を −1 と数え、打ち消して 0 の所は白っぽく、負の所は灰色です。計算する範囲（画面の 1.5 倍）を画素で数える近似です
            </p>
          {/if}
          {#if onInverseBranches && flatView && (item.branchAvailable || item.inverseBranches)}
            <!-- 逆関数の枝（文書 13 の MP1）。説明は入れても切っても同じ（押しても下の行が動かない） -->
            <label class="check">
              <input type="checkbox" checked={item.inverseBranches ?? false} onchange={(e) => onInverseBranches(e.currentTarget.checked)} />
              逆関数の枝（単調な区間ごとに塗り分ける）
            </label>
            <p class="hint">
              f′ の符号が変わる点（と極・値の無い所）で、増えるだけ・減るだけの区間に分け、区間ごとに式の色と暗い色を交互に塗ります。
              区間ごとに逆関数があり、そのグラフ（y = x で折り返した線）を同じ色の破線で描きます（y = f⁻¹(x) の行は、その線を区間ごとの色に）。
              sin x なら [−π/2, π/2] の枝が arcsin x です。区間は画面の中で数え、12 区間まで
            </p>
          {/if}
          {#if onConvex && flatView && (item.convexAvailable || item.convex)}
            <!-- 凸性（文書 13 の PO1・D16）。説明は入れても切っても同じ（押しても下の行が動かない） -->
            <label class="check">
              <input type="checkbox" checked={item.convex ?? false} onchange={(e) => onConvex(e.currentTarget.checked)} />
              凸か調べる（弦の判定）
            </label>
            <p class="hint">
              2 点を結ぶ線分（弦）がはみ出ないかを調べます。関数はエピグラフ（グラフより上の部分）の弦を、画面の横の範囲の約 100 点の組で、
              集合は画面の中の 256 点の組で調べます。はみ出る弦が見つかれば「凸でない ✗」（押すと弦を描く）、見つからなければ「反例なし」（証明ではありません）
            </p>
          {/if}
          {#if onRelationJudge && (item.relationAvailable || item.relation?.judge)}
            <!-- 関係の判定（文書 13 の RL7・D3）。説明は選び方で変えない（押しても下の行が動かない） -->
            <div class="complex-mode">
              <span class="label">関係の判定</span>
              <select
                value={item.relation?.judge ?? 'auto'}
                aria-label="関係の判定"
                onchange={(e) => {
                  const v = e.currentTarget.value
                  onRelationJudge(v === 'on' || v === 'off' ? v : undefined)
                }}
              >
                <option value="auto">自動</option>
                <option value="on">する</option>
                <option value="off">しない</option>
              </select>
            </div>
            <p class="hint">
              関係（2 つ組の集合）として、反射律・対称律・推移律や、写像か（各 x に y が 1 つ）・単射・全射を調べます。自動は ⇔ や矢印で定義した行・台
              (x, y) ∈ A × B を書いた行・ほかの行で x R y として使った名前だけ。✓ は式の形で示せたもの、✗ は確かな反例のあるもの（押すと図に印）、
              「反例なし」は表示範囲の点で調べて反例が無かったもので、証明ではありません
            </p>
          {/if}
          {#if onRelationView && (item.diagramAvailable || item.diagramArrows || item.relation?.view)}
            {@const square = item.diagramAvailable || (!item.diagramArrows && !!item.relation?.view)}
            {@const image = item.diagramArrows === 3}
            <!-- 有限集合の関係の見せ方（文書 13 の FN1〜FN3・D12）。説明は選び方で変えない（押しても下の行が動かない。行の種類だけで決まる） -->
            <div class="complex-mode">
              <span class="label">見せ方</span>
              <select
                value={item.relation?.view ?? 'dots'}
                aria-label="有限集合の関係の見せ方"
                onchange={(e) => {
                  const v = e.currentTarget.value
                  onRelationView(v === 'digraph' || v === 'closure' || v === 'hasse' || v === 'arrows' ? v : undefined)
                }}
              >
                <option value="dots">{image ? '数直線の点' : '格子の点'}</option>
                {#if square || (item.relation?.view && item.relation.view !== 'arrows')}
                  <option value="digraph">有向グラフ</option>
                  <option value="closure">有向グラフ＋推移閉包</option>
                  <option value="hasse">ハッセ図</option>
                {/if}
                {#if item.diagramArrows || item.relation?.view === 'arrows'}
                  <option value="arrows">矢印図</option>
                {/if}
              </select>
            </div>
            <p class="hint">
              {#if image}
                像 f[A₀]・逆像 f⁻¹[B₀] を、数直線の点か、f の矢印図（左の列に A、右の列に B）の上で描きます。矢印図では部分集合と像の点を塗った丸にし、
                それぞれの列の中で続けて並べて角の丸い枠で囲みます。列は選んだときの表示範囲の中央に並べ、拡大しても文字の大きさは同じです
              {:else if square}
                台が有限集合 A × A の関係を、格子の点 (a, b) か、要素を円の上に並べて a R b なら a から b へ矢印を引いた図（自分への矢印は小さな輪）で描きます。
                円は選んだときの表示範囲の中央に並べ、拡大しても文字の大きさは同じです。✗ の語を押すと、反例の組を矢印の上の丸で示します。
                推移閉包は、矢印をたどって行ける組のうち足りない矢印を破線で足します。ハッセ図は半順序（反射・反対称・推移）だけで、a &lt; b の間に入る要素が無い組だけを下から上への線で結び、
                極小元を一番下の段に並べます（要素が多くて時間がかかるときは、途中まで描いてから続けます）。矢印図は A を左の列と右の列に並べ、矢印の出ない・来ない点を灰色、2 本以上の点を赤にします
              {:else}
                台が有限集合 A × B の関係を、格子の点 (a, b) か、A を左の列・B を右の列に並べて a R b なら a から b へ矢印を引いた矢印図で描きます。
                矢印の出ない左の点・来ない右の点を灰色、2 本以上の点を赤にします（写像か・単射・全射の色と同じ意味）。逆関係 R⁻¹ は矢印を右から左へ、
                合成 S ∘ R は 3 列に並べます。列は選んだときの表示範囲の中央に並べ、拡大しても文字の大きさは同じです
              {/if}
            </p>
          {/if}
          {#if onRelationCounts && flatView && (item.relationCountsAvailable || item.relation?.counts)}
            <!-- 「写像か」の色分け（文書 13 の RL8・D7）。説明は選び方で変えない（押しても下の行が動かない） -->
            <div class="complex-mode">
              <span class="label">写像の条件</span>
              <select
                value={item.relation?.counts ?? 'auto'}
                aria-label="写像の条件"
                onchange={(e) => {
                  const v = e.currentTarget.value
                  onRelationCounts(v === 'x' || v === 'y' || v === 'off' ? v : undefined)
                }}
              >
                <option value="auto">自動</option>
                <option value="x">x ごと</option>
                <option value="y">y ごと（単射・全射）</option>
                <option value="off">出さない</option>
              </select>
            </div>
            <p class="hint">
              関係のグラフに縦の線を引き、交わる点の数（x ごとの y の数）で帯を塗ります: 0 個は灰色、1 個は塗らない、2 個以上は赤（多いほど濃く）、
              区間で交わる所は赤の斜線。y ごとにすると横の線で数え、x の数（2 個以上なら単射でない・0 個なら全射でない）が見えます。
              自動は矢印や台 A × B で書いた写像で、0 個か 2 個以上の所があるときだけ。画面の中だけで数え（グラフが画面の外にだけある所は塗らない）、
              接する点しか無い所は薄く塗ります
            </p>
          {/if}
          {#if onSetProbe && (item.setProbeAvailable || item.setProbe)}
            <label class="check">
              <input
                type="checkbox"
                checked={!!item.setProbe}
                onchange={(e) => onSetProbe(e.currentTarget.checked ? { point: '', eps: '', metric: 2 } : undefined)}
              />
              点を調べる（近傍 B(p, ε)）
            </label>
            {#if item.setProbe}
              {@const pr = item.setProbe}
              <div class="param-range">
                <span>点 p =</span>
                <MathInput small value={pr.point} placeholder={flatView ? '(0, 0)' : '(0, 0, 0)'} label="調べる点 p" onInput={(v) => onSetProbe({ ...pr, point: v })} />
              </div>
              <div class="param-range">
                <span>半径 ε =</span>
                <MathInput small value={pr.eps} placeholder="0.5" label="近傍の半径 ε" onInput={(v) => onSetProbe({ ...pr, eps: v })} />
              </div>
              <div class="complex-mode">
                <span class="label">距離</span>
                <select
                  value={String(pr.metric)}
                  aria-label="距離の種類"
                  onchange={(e) => onSetProbe({ ...pr, metric: Number(e.currentTarget.value) as 2 | 1 | 0 })}
                >
                  {#each PROBE_METRICS as m (m.value)}
                    <option value={String(m.value)}>{m.name}（{flatView ? m.shape2 : m.shape3}）</option>
                  {/each}
                </select>
              </div>
              <p class="hint">
                点 p のまわりの半径 ε の{flatView ? '円' : '球'} B(p, ε)（境界を含まないので{flatView ? '破線' : '半透明'}）を描き{flatView ? '、集合 V と重なる所を濃く塗り' : ''}ます。
                ε を小さくしていって、B(p, ε) 全体が V に含まれるなら内点、全体が V の外なら外点、どんなに小さくしても両方にまたがるなら境界点です
                （内点は ●、境界点は ◎、外点は ○）。点の欄には組 {flatView ? '(a, b)' : '(a, b, c)'} か定義した点の名前を書きます。パラメータを使えばスライダーで動かせます。
                距離の種類を替えても、内点・境界点・外点は変わりません（変わるのは距離の数と球の形だけ）{flatView ? '' : '。3D の境界までの距離は、面のメッシュの頂点までの近似'}
              </p>
            {/if}
          {/if}
          {#if onTopology && !flatView && (item.topologyAvailable || item.topology)}
            <label class="check">
              <input type="checkbox" checked={item.topology ?? false} onchange={(e) => onTopology(e.currentTarget.checked)} />
              位相を調べる（χ・穴の数・向き付け・縁）
            </label>
            {#if item.topology}
              <p class="hint">
                χ = 頂点 − 辺 + 面 は、曲面をどう三角形に分けても同じ数（球は 2、ドーナツは 0、穴が g 個なら 2 − 2g）。
                「向き付け可能」は表と裏の区別があること（メビウスの帯・クラインの壺には無い）。「縁」は面の端の輪。
                媒介変数の曲面は 3 次元に入れる前の形で数えるので、自分と交わって見えても数は変わりません
              </p>
            {/if}
          {/if}
          {#if usesDirection(item.latex)}
            <!-- 向きの長さで割るか（文書 41 の D5）。押しても項目は増えない・減らない -->
            <label class="check">
              <input type="checkbox" checked={unitDirection(item.view)} onchange={(e) => onView({ dir: e.currentTarget.checked ? 'unit' : 'raw' })} />
              方向を長さ 1 に直す（切ると、向きの長さで割らない定義のとおりの値）
            </label>
          {/if}
          {#if onDirectionalLesson && (item.directional || item.directionalLesson)}
            <label class="check">
              <input type="checkbox" checked={!!item.directionalLesson} onchange={(e) => onDirectionalLesson(e.currentTarget.checked)} />
              方向微分の学習表示（向きを回して、切り口と接線を見る）
            </label>
          {/if}
          {#if onGeodesic && !flatView && (item.geodesicVars?.length || item.geodesic)}
            <label class="check">
              <input
                type="checkbox"
                checked={!!item.geodesic}
                onchange={(e) => onGeodesic(e.currentTarget.checked ? { start: [], theta: '', length: '' } : undefined)}
              />
              曲面の上の測地線を描く
            </label>
            {#if item.geodesic}
              {@const g = item.geodesic}
              {#each item.geodesicVars ?? [] as name, k (name)}
                <div class="param-range">
                  <span>始点 {prettyName(name)}₀ =</span>
                  <MathInput
                    small
                    value={g.start[k] ?? ''}
                    placeholder="中央"
                    label="測地線の始点の {name}"
                    onInput={(v) => {
                      const start = [...g.start]
                      while (start.length <= k) start.push('')
                      start[k] = v
                      onGeodesic({ ...g, start })
                    }}
                  />
                </div>
              {/each}
              <div class="param-range">
                <span>向き θ =</span>
                <MathInput small value={g.theta} placeholder="0" label="測地線の向き" onInput={(v) => onGeodesic({ ...g, theta: v })} />
              </div>
              <div class="param-range">
                <span>長さ L =</span>
                <MathInput small value={g.length} placeholder="対角線" label="測地線の長さ" onInput={(v) => onGeodesic({ ...g, length: v })} />
              </div>
              <p class="hint">
                始点から、接平面の中の向き θ（{(item.geodesicVars?.length ?? 0) === 3
                  ? 'x 軸を接平面に映した向きから、法線 ∇F のまわりに反時計回り'
                  : `${prettyName(item.geodesicVars?.[0] ?? 'u')} が増える向きから反時計回り`}）へ、曲がらずに進む曲線を、弧長 L まで描きます。
                欄にリスト [0, π/4, π/2] を書くと何本も描けます（64 本まで）。空欄は既定の値（始点は面の中央、θ = 0、L は表示範囲の対角線）。
                媒介変数の範囲の端で止まります（両端で面がつながる向きは、つないで続けます）
              </p>
            {/if}
          {/if}
          {#if item.gpuAvailable || item.gpuReason}
            <div class="complex-mode">
              <span class="label">描画の方法</span>
              <select value={item.render ?? 'auto'} aria-label="描画の方法" onchange={(e) => onRender(e.currentTarget.value as RenderMode)}>
                <option value="auto">自動</option>
                <option value="mesh">メッシュ（三角形）</option>
                <option value="gpu">画素ごと（GPU）</option>
              </select>
            </div>
            {#if renderNote}
              <p class="hint">{renderNote}</p>
            {/if}
          {/if}
          {#if item.complexCoords}
            <p class="hint">
              x, y, z の虚部を Im x, Im y, Im z という座標にしています。表示する座標に実部と虚部を混ぜて選ぶと、
              実数でない所の形が見えます（x, y, z のままなら実数の部分）。式が複素数になる断面は、Re = Im = 0 の線で描きます
            </p>
          {/if}
          {#if hiddenView && onShadow}
            <button type="button" class="link shadow-open" aria-pressed={shadowOpen} onclick={onShadow}>座標の一覧と、射影・断面の小窓を{shadowOpen ? '閉じる' : '開く'}</button>
          {/if}
          {#if hiddenCoords.length > 0 || canField || hidden.mode === 'field' || isRegion || hidden.mode === 'fog' || scalarField}
            <!-- 見せ方は式のすぐ下の帯で選ぶ。帯の出ない行（2D の等式など）にだけ、ここに出す -->
            {#if !viewChoices}
            <div class="complex-mode">
              <span class="label">{hiddenCoords.length > 0 ? `${hiddenCoords.map(prettyName).join('・')} の見せ方` : '描き方'}</span>
              <select value={hidden.mode} onchange={(e) => onHidden({ mode: e.currentTarget.value as HiddenStyle['mode'] })}>
                {#each hiddenModes as { mode, label } (mode)}
                  <option value={mode}>{label}</option>
                {/each}
              </select>
            </div>
            {/if}
            {#if !scalarField && hidden.mode === 'slice' || hidden.mode === 'field' || hidden.mode === 'fog'}
              {#each hiddenCoords.filter((n) => !(item.slice && n in item.slice)) as name (name)}
                <button
                  class="link"
                  onclick={() => onSlice(name, globalSlice[Array.from({ length: dims }, (_, k) => k).find((k) => coordName(k) === name) ?? 0] ?? 0)}
                  >{prettyName(name)} の値をこの式だけで決める</button
                >
              {/each}
            {/if}
            {#if regionFog}
              <label class="check">
                <input type="checkbox" checked={hidden.lit ?? true} onchange={(e) => onHidden({ lit: e.currentTarget.checked })} />
                境目に陰影を付ける
              </label>
              <div class="sliders">
                <span class="label">濃さ</span>
                <input
                  type="range"
                  min="0"
                  max="1"
                  step="0.01"
                  value={hidden.density}
                  aria-label="霧の濃さ"
                  oninput={(e) => onHidden({ density: e.currentTarget.valueAsNumber })}
                />
                <span class="value">{Math.round(hidden.density * 100)}%</span>
              </div>
              <p class="hint">
                領域の中身を式の色の霧で薄く塗り、境目を濃くしています（表示範囲の箱の中を光線で重ね塗り）。
                光線を表示範囲の箱の中で何百歩も進めるので、回している間は境目の面よりかなり重くなります。
              </p>
            {/if}
            {#if hidden.mode !== 'slice' && hidden.mode !== 'fog'}
              {#if !painted2d && (hidden.mode === 'layers' || hidden.mode === 'planes' || (isVolume && look === 'fog' && ((hidden.opacity === 'bands' && !complexVolume) || hidden.opacity === 'zero')))}
                <div class="sliders">
                  <span class="label">{hidden.mode === 'layers' ? '枚数' : hidden.mode === 'planes' ? '各軸の枚数' : hidden.opacity === 'zero' ? '面の幅' : '濃い所の数'}</span>
                  <input
                    type="range"
                    min={hidden.mode === 'layers' ? 2 : 1}
                    max="16"
                    step="1"
                    value={hidden.count}
                    aria-label="枚数"
                    oninput={(e) => onHidden({ count: e.currentTarget.valueAsNumber })}
                  />
                  <span class="value">{hidden.count}</span>
                </div>
              {/if}
              {#if isVolume && !painted2d && look === 'fog'}
                <div class="complex-mode">
                  <span class="label">重ね方</span>
                  <select value={blendOf(hidden, complexVolume)} onchange={(e) => onHidden({ blend: e.currentTarget.value as HiddenStyle['blend'] })}>
                    {#each BLENDS as { blend, label } (blend)}
                      <option value={blend} disabled={blend === 'lift' && !liftable(hidden, complexVolume)}>{label}</option>
                    {/each}
                  </select>
                </div>
                {#if ['over', 'lift'].includes(blendOf(hidden, complexVolume))}
                  <label class="check">
                    <input type="checkbox" checked={hidden.lit ?? true} onchange={(e) => onHidden({ lit: e.currentTarget.checked })} />
                    勾配で陰影を付ける（値の変わる向きを面の向きとみなして光を当てる）
                  </label>
                {/if}
                <div class="complex-mode">
                  <span class="label">不透明度</span>
                  <select value={hidden.opacity} onchange={(e) => onHidden({ opacity: e.currentTarget.value as HiddenStyle['opacity'] })}>
                    {#each OPACITY_SHAPES as { shape, label } (shape)}
                      <option value={shape}>{label}</option>
                    {/each}
                  </select>
                </div>
                <div class="sliders">
                  <span class="label">濃さ</span>
                  <input
                    type="range"
                    min="0"
                    max="1"
                    step="0.01"
                    value={hidden.density}
                    aria-label="伝達関数の濃さ"
                    oninput={(e) => onHidden({ density: e.currentTarget.valueAsNumber })}
                  />
                  <span class="value">{Math.round(hidden.density * 100)}%</span>
                </div>
              {/if}
              <!-- 奥行きをまとめる見せ方の間は、式の下の見せ方の説明を隠す（場所は残す: 下の項目が動かない） -->
              <p class="hint" style:visibility={hasSight(item) && sightOf(item.view) && !flatView ? 'hidden' : undefined}>
                {#if painted2d}
                  {scalarField ? '断面' : `断面（${hiddenCoords.length > 0 ? hiddenCoords.map(prettyName).join('・') + ' の値' : 'F の値'}）`}の上の値で塗っています。断面の位置は{hiddenCoords.length > 0 ? '式の下のスライダー' : '画面の上のスライダー'}で動かせます。
                  色の範囲は、設定の箱の全体（32³ の格子）の値の 1 %〜99 %（狭い所にだけ山がある式は、頂上まで。断面を動かしても変わりません）。細い線は等値線です。
                {:else if volumeRow && look === 'shells'}
                  値の色の帯の目盛りごとの面（等値面）を、半透明で重ねています。面の色が値を表します。
                  枚数は「色の段」で変えられます。
                {:else if volumeRow && look === 'cut'}
                  表示範囲の箱（値のある所が一部だけなら、その形）を値の色で塗り、手前の角を切り開いて中を見せています。視線が初めに当たる所の値だけを塗るので、
                  色がそのまま値です（線は等値線）。切り口の深さは、色の帯の右のスライダー（2 度押しで初めの深さ）。角は、いつも見ている側が開きます。
                {:else if volumeRow && look === 'grains'}
                  表示範囲の箱を小さな立方体に分け、1 つずつ球で表しています。色 = 真ん中の値、球の体積 ∝ |値|（0 の所は点になります）。
                {:else if volumeRow && look === 'slices'}
                  1 点を通る 3 枚の面を値の色で塗っています（線は等値線）。点は、小窓の十字か、「3 つの断面」の欄で動かせます。
                {:else if scalarField && !complexVolume}
                  f(x, y, z) の値に色と不透明度を割り当て、表示範囲の箱の中を光線で重ね塗りしています。
                  色の範囲は、設定の箱の全体（32³ の格子）の値の 1 %〜99 %（狭い所にだけ山がある式は、頂上まで。外の値は端の色）。値の符号がどこでも同じなら、不透明度の既定は「|値| が大きいほど濃い」。2D にすると、断面の上の値で塗ります。
                {:else if hidden.mode === 'layers'}
                  範囲を等分した値ごとの図形を重ね、値で色を付けています（{hiddenCoords.length >= 2 ? '色は 1 つ目の座標の値。' : ''}範囲は式の下の欄）。
                {:else if hidden.mode === 'stack'}
                  範囲で動かしたときに図形が通る領域を、立体で描いています（範囲は式の下の欄。何等分して調べるかは右上の ⚙ の「範囲で重ねる枚数」）。
                {:else if hidden.mode === 'planes'}
                  表示範囲の中の平面（各軸に等間隔）を、{prettyName(hiddenCoords[0])} = f の値で塗っています（{prettyName(hiddenCoords[0])} = f(x, y, z) の形の式だけ）。
                {:else if isVolume && complexVolume}
                  値が複素数なので、色は偏角（赤: 正の実数、水色: 負の実数、黄緑: +i の向き、紫: −i の向き。|f| が 2 倍になるごとに明るさの縞が 1 本）、
                  不透明度の形は |f| で決めます（|f| の範囲は 0 〜 表示範囲の中の |f| の 9 割が入る値。「何枚かの値の所だけ濃い」は |f| = 2ᵏ の所、
                  「0 の近くだけ濃い」は f = 0 の所。3 次元では f = 0 はふつう線なので、線のまわりの管になります）。
                {:else if hidden.mode === 'field'}
                  陰関数 F(x, y, z) = 0 の F（左辺 − 右辺）の値に色と不透明度を割り当て、表示範囲の箱の中を光線で重ね塗りしています。
                  色の範囲は、表示範囲の中の |F| の 9 割が入る値 q での −q 〜 q（外の値は端の色）。「0 の近くだけ濃い」は、F = 0 の面からの距離
                  |F| / |∇F| でぼかすので、式の大きさによらず同じ厚みになります。{hiddenCoords.length > 0 ? '表示していない座標は断面の値です。' : ''}
                {:else}
                  {prettyName(hiddenCoords[0])} の値に色と不透明度を割り当て、表示範囲の箱の中を光線で重ね塗りしています（{prettyName(hiddenCoords[0])} = f(x, y, z) の形の式だけ。範囲の外の値は描きません）。
                {/if}
              </p>
            {/if}
          {/if}
          {#if isComplexImplicit}
            <!-- 3D では、式の下の帯［複素数の等式の見せ方］と同じ選択になるので出さない -->
            {#if !viewChoices}
              <div class="complex-mode">
                <span class="label">複素数の等式の見せ方</span>
                <select value={item.complexMode ?? 'off'} onchange={(e) => onComplexMode(e.currentTarget.value as ComplexMode)}>
                  {#each IMPLICIT_COMPLEX_MODES as { mode, label } (mode)}
                    <option value={mode}>{label}</option>
                  {/each}
                </select>
              </div>
            {/if}
            <p class="hint">
              {#if (item.complexMode ?? 'off') === 'off'}
                値が複素数の F = 0 は、Re F = 0 と Im F = 0 の交わる線になります（複素数の等式 1 本 = 実数の等式 2 本）。
              {:else}
                色は偏角 arg F（赤: 正の実数、水色: 負の実数、黄緑: +i の向き、紫: −i の向き）。|F| が 2 倍になるごとに明るさの縞が1本。
                Re F = Im F = 0 の線は、縞が集まる所に見えます
              {/if}
            </p>
          {:else if isExplicit}
            <div class="complex-mode">
              <span class="label">複素数の色分け</span>
              <select
                value={item.complexMode ?? 'off'}
                onchange={(e) => onComplexMode(e.currentTarget.value as ComplexMode)}
              >
                {#each COMPLEX_MODES as { mode, label } (mode)}
                  <option value={mode}>{label}</option>
                {/each}
              </select>
            </div>
            {#if (item.complexMode ?? 'off') !== 'off'}
              <p class="hint">
                色は偏角 arg f（赤: 正の実数、水色: 負の実数、黄緑: +i の向き、紫: −i の向き）。|f| が 2 倍になるごとに明るさの縞が1本
              </p>
              <!-- リーマン面（文書 1 の R2・D1）。押すと下に枚数の欄と説明が出る（チェックより上は変わらない） -->
              {#if onRiemannSurface && !flatView && item.complexMode !== 'param' && (item.riemannSurfaceAvailable || item.riemannSurface)}
                <label class="check">
                  <input type="checkbox" checked={item.riemannSurface ?? false} onchange={(e) => onRiemannSurface(e.currentTarget.checked)} />
                  すべての枝をつなげて描く（リーマン面）
                </label>
                {#if item.riemannSurface}
                  {#if onRiemannSheets && item.riemannSurfaceTruncated}
                    <label class="check">
                      枚数
                      <EditableValue
                        chars={3}
                        value={item.riemannSheets ?? RIEMANN_SHEETS_DEFAULT}
                        label="リーマン面の枚数"
                        onChange={(n) => onRiemannSheets(n)}
                        {...fieldProps('riemannSheets')}
                      />
                      枚（log のように枚数が無限の関数を、主値から何枚まで描くか。1〜{RIEMANN_SHEETS_MAX}）
                    </label>
                  {/if}
                  <p class="hint">
                    1 つの z に値がいくつもある関数（√z なら ±√z の 2 つ）の、すべての値を面として描きます。√z は原点の周りを 1 周すると、
                    もう 1 枚の面に移ります（面の切れ目はありません）。3 次元では自分と交わって見えますが、4 次元では交わっていません
                    （高さを Re f にして次元を 4 にすると、隠れた座標 w に Im f が入り、z と w の回転で見られます）。
                    式の下の表は、分岐点（1 周すると値が入れ替わる点。図の丸い印）と分岐指数（1 周で順に入れ替わる値の数）、
                    リーマン面を閉じたときの種数（穴の数）です
                  </p>
                {/if}
              {/if}
            {/if}
          {/if}
          <!-- 方程式で書くリーマン面（文書 1 の R4・D5）: {(z, w) | P(z, w) = 0}。押すと下に説明が出る（チェックより上は変わらない） -->
          {#if onRiemannSurface && !flatView && !isExplicit && !isComplexImplicit && (item.riemannSurfaceEquation || item.riemannSurface)}
            <label class="check">
              <input type="checkbox" checked={item.riemannSurface ?? false} onchange={(e) => onRiemannSurface(e.currentTarget.checked)} />
              すべての枝をつなげて描く（リーマン面）
            </label>
            {#if item.riemannSurface}
              <p class="hint">
                z と w を複素数として読み、P(z, w) = 0 を満たすすべての w を（w の次数の数だけ）面として描きます。高さは Re w、色は偏角 arg w。
                w が重なる z（分岐点）の周りを 1 周すると、別の w の面に移ります。主値の式で書けない関係（w³ + w = z など）も描けます
                （次元を 4 にすると、4 つ目の座標に Im w が入り、回転で見られます）
              </p>
            {/if}
          {/if}

          {/if}
          {#if onHyperbolicModel && (item.hyperbolicModel || /\\operatorname\{(?:h(?:line|seg|polygon|circle|dist|angle)|tiling)\}/.test(item.latex))}
            <!-- 双曲平面の模型（文書 3 の Y0・D10）。選んでも項目の数と説明は変わらない（下の項目が動かない） -->
            <div class="complex-mode">
              <span class="label">双曲平面の模型</span>
              <select
                value={item.hyperbolicModel ?? 'disc'}
                aria-label="双曲平面の模型"
                onchange={(e) => onHyperbolicModel(e.currentTarget.value === 'upper' ? 'upper' : undefined)}
              >
                <option value="disc">ポアンカレ円板</option>
                <option value="upper">上半平面</option>
              </select>
            </div>
            <p class="hint">
              円板は |z| &lt; 1 の中、上半平面は Im w &gt; 0 の側が双曲平面です。上半平面では点を上半平面の点として読み、円板で計算してから
              w = i(1 + z)/(1 − z) で写して描きます（測地線は実軸に直角な半円か縦の線）
            </p>
          {/if}
          {#if onSection && item.odeStates && item.odeStates.length > 0}
            <!-- ポアンカレ断面（文書 4 の B6・D7）。平面「座標 = 値」か、周期 T ごと。時間は t の範囲の欄の終わりまで -->
            <label class="check">
              <input type="checkbox" checked={item.section !== undefined} onchange={(e) => onSection(e.currentTarget.checked ? { kind: 'plane' } : null)} />
              ポアンカレ断面（解が平面を横切るたび、または周期 T ごとに印を付けて、印だけを並べる）
            </label>
            {#if item.section}
              {@const states = item.odeStates}
              {@const coord = item.section.coord && states.includes(item.section.coord) ? item.section.coord : states[states.length - 1]}
              <div class="complex-mode">
                <span class="label">断面</span>
                <select
                  value={item.section.kind}
                  aria-label="断面の種類"
                  onchange={(e) => onSection({ kind: e.currentTarget.value === 'period' ? 'period' : 'plane' })}
                >
                  <option value="plane">平面（座標 = 値）</option>
                  <option value="period">周期 T ごと（ストロボ）</option>
                </select>
              </div>
              {#if item.section.kind === 'plane'}
                <div class="param-range">
                  <select value={coord} aria-label="断面の座標" onchange={(e) => onSection({ coord: e.currentTarget.value })}>
                    {#each states as st (st)}
                      <option value={st}>{st}</option>
                    {/each}
                  </select>
                  <span>=</span>
                  <MathInput small value={item.section.value ?? ''} placeholder="0" label="断面の値" onInput={(v) => onSection({ value: v })} />
                </div>
                <label class="check">
                  <input type="checkbox" checked={item.section.both ?? false} onchange={(e) => onSection({ both: e.currentTarget.checked })} />
                  両方の向きに横切った所（オフなら、座標が増える向きだけ）
                </label>
              {:else}
                <div class="param-range">
                  <span>周期 T =</span>
                  <MathInput small value={item.section.period ?? ''} placeholder="2π" label="断面の周期" onInput={(v) => onSection({ period: v })} />
                </div>
              {/if}
              <div class="param-range">
                <span>描かない過渡時間</span>
                <MathInput small value={item.section.skip ?? ''} placeholder="0" label="描かない過渡時間" onInput={(v) => onSection({ skip: v })} />
              </div>
              <label class="check">
                <input type="checkbox" checked={!(item.section.curves ?? false)} onchange={(e) => onSection({ curves: !e.currentTarget.checked })} />
                断面だけ描く（オフなら解曲線も一緒に）
              </label>
              <p class="hint">
                初期時刻から {prettyName(item.odeVar ?? 't')} の範囲の終わりまで解きます。長い時間（たとえば 0〜1000）にすると印が増えます。印は 1 本 2 万個まで
              </p>
            {/if}
          {/if}
          {#if onBasin && item.odeStates && (item.odeStates.length === 2 || item.odeStates.length === 3)}
            <!-- 吸引域（文書 4 の B5・D5）。2D 表示で、平面の点ごとに、そこから動き始めた解が落ち着く先で塗り分ける -->
            <label class="check">
              <input type="checkbox" checked={item.basin !== undefined} onchange={(e) => onBasin(e.currentTarget.checked ? {} : null)} />
              吸引域（2D 表示の背景を、初期値ごとの解の収束先で塗り分ける）
            </label>
            {#if item.basin}
              <label class="check">
                時間 T =
                <!-- 0 以下は前の値のまま（もとの欄と同じ。式のときは App が理由を出す） -->
                <EditableValue chars={6} value={item.basin.time ?? 50} label="吸引域の、解を流す時間" onChange={(t) => t > 0 && onBasin({ time: t })} {...fieldProps('basin.time')} />
              </label>
              <div class="param-range">
                <span>収束先</span>
                <MathInput small value={item.basin.targets ?? ''} placeholder="自動" label="吸引域の収束先の点" onInput={(v) => onBasin({ targets: v })} />
              </div>
              <p class="hint">
                初期時刻から T だけ時間を進め、収束先を決めます。収束先が空欄なら、最後の状態が近いものを 1 つにまとめます（平衡点も、周期的な動きも 1 つ）。(1, 0), (−1, 0) のように点を書けば、その点に近づいた所で止めて番号にします（引き寄せる点を書きます。鞍点を書くと、そばを通っただけの解もその色になります）。
                色は収束先ごと（8 つまで）で、収束までに時間がかかった所ほど暗くなります。黒は無限へ、灰は打ち切り、薄い灰はその他
              </p>
              {#if item.odeStates.length === 3}
                <p class="hint">状態が 3 つの式は、2D 表示の切り口で今の断面を描きます（収束先は (1, 0, 0) のように 3 つの成分で書きます）</p>
              {/if}
            {/if}
          {/if}
          {#if onFtle && (isField || item.odeStates?.length === 2 || item.odeStates?.length === 3)}
            <!-- FTLE（文書 4 の B4・D9・D17）。見方を伝えるため、点のかたまりを置いて流す絵も一緒に（0 章の B2 の (8)） -->
            <label class="check">
              <input type="checkbox" checked={item.ftle !== undefined} onchange={(e) => onFtle(e.currentTarget.checked ? {} : null)} />
              FTLE（2D 表示の背景を、近くの点がどれだけ速く引き離されるかで塗る）
            </label>
            {#if item.ftle}
              <label class="check">
                時間 T =
                <EditableValue chars={6} value={item.ftle.time ?? 10} label="FTLE の、点を流す時間" onChange={(t) => t > 0 && onFtle({ time: t })} {...fieldProps('ftle.time')} />
              </label>
              <div class="sliders">
                <span class="label">向き</span>
                <select value={item.ftle.dir ?? 'forward'} aria-label="FTLE の向き" onchange={(e) => onFtle({ dir: e.currentTarget.value as 'forward' | 'backward' | 'both' })}>
                  <option value="forward">前向き（流れが分かれる所）</option>
                  <option value="backward">後ろ向き（流れが集まる所）</option>
                  <option value="both">両方</option>
                </select>
              </div>
              <div class="sliders">
                <span class="label">塗り方</span>
                <select value={item.ftle.ridge ? 'ridge' : 'smooth'} aria-label="FTLE の塗り方" onchange={(e) => onFtle({ ridge: e.currentTarget.value === 'ridge' })}>
                  <option value="smooth">なめらかな色</option>
                  <option value="ridge">リッジ線（赤と青）</option>
                </select>
              </div>
              {#if item.ftle.ridge}
                <p class="hint">
                  <span class="ftle-swatch" style="background:#d4282f"></span>赤い線: 前向きの FTLE が大きい所（その線の両側の点は、時間がたつと別の方向へ分かれる）。
                  <span class="ftle-swatch" style="background:#2856c9"></span>青い線: 後ろ向きの FTLE が大きい所（まわりの点が、時間がたつとこの線に集まる）。
                  両方を見るには、向きを「両方」に。矢印・流線は、線とまぎれないように紫〜黄（viridis。明るいほど速い）で塗る
                </p>
              {:else if item.ftleRange || flatView}
                <!-- 計算が終わる前（2D 表示）も場所を取っておく（後から帯が出ると下の項目がずれて、押した指が別の項目に当たった） -->
                {@const backward = item.ftleRange ? item.ftleRange.backward : item.ftle.dir === 'backward'}
                <ValueBar scale={item.ftleRange ? { range: [item.ftleRange.lo, item.ftleRange.hi], map: 'viridis', base: item.color } : null} />
                <p class="hint">
                  明るい（黄色い）ほど、そこにいた近くの点どうしが速く引き離されます（{backward ? '後ろ向き: 時間を戻したとき' : '前向き'}。値は 1 時間あたりの指数の率）。
                  明るい線が、流れの分かれ目です
                </p>
              {/if}
              <label class="check">
                <input type="checkbox" checked={item.ftle.blobs !== false} onchange={(e) => onFtle({ blobs: e.currentTarget.checked })} />
                点の集まりを置いて流す（FTLE の見方）
              </label>
              {#if item.ftle.blobs !== false}
                <!-- 点の置き方（B9・D18）。「中心」の行と「色」の行は同じ升に重ねて置き、使わないほうを隠す（高さは 2 つの高いほう）。
                     切り替えても下の ▶ とスライダーが動かず、続けて押した指が別の項目に当たらない -->
                <div class="sliders">
                  <span class="label">置き方</span>
                  <select value={sheetLayout ? 'sheet' : 'blobs'} aria-label="点の置き方" onchange={(e) => onFtle({ blobLayout: e.currentTarget.value === 'sheet' ? 'sheet' : 'blobs' })}>
                    <option value="blobs">2 つの円板</option>
                    <option value="sheet">一面に（市松の 2 色）</option>
                  </select>
                </div>
                <div class="layout-slot">
                  <div class="param-range sheet-key" class:off={!sheetLayout} aria-label="一面の点の 2 色" aria-hidden={!sheetLayout}>
                    <span>色</span>
                    <span class="sheet-colors">
                      <span class="sheet-dot" style="background:#ffffff"></span>白と
                      <span class="sheet-dot" style="background:#e69f00"></span>橙の市松（初めの位置で 8 × 8 点ごと）
                    </span>
                  </div>
                  <div class="param-range" class:off={sheetLayout} aria-hidden={sheetLayout} inert={sheetLayout}>
                    <span>中心</span>
                    <MathInput small value={item.ftle.centers ?? ''} placeholder="自動" label="点を置く円板の中心" onInput={(v) => onFtle({ centers: v })} />
                  </div>
                </div>
                <div class="sliders">
                  <button type="button" class="play" aria-label={blobPlaying ? '点を止める' : '点を流す'} title={playOnce(blobPlaying, '0（始めの位置）', '1（終わりの位置）', 4)} onclick={playBlobs}>{blobPlaying ? '❚❚' : '▶'}</button>
                  <input
                    type="range"
                    min="0"
                    max="1"
                    step="0.005"
                    value={blobS}
                    aria-label="点を流した割合"
                    oninput={(e) => {
                      blobS = e.currentTarget.valueAsNumber
                      onBlobFrame?.(blobS)
                    }}
                  />
                  <span class="value">{Math.round(blobS * 100)} %</span>
                </div>
              {/if}
              {#if item.ftle.blobs !== false && sheetLayout}
                <p class="hint">
                  FTLE は、近くにいた 2 点が時間 T の後に何倍離れたかを、時間あたりの率（ln 倍率 ÷ T）にした数です（格子の幅で差分を取る近似。拡大すると値が変わります）。
                  「一面に」は、表示範囲の全体に点を並べ、初めの位置で 2 色の市松に塗ってから流します。面積を変えない流れでは、点の混み具合は流しても変わらないので、
                  色の模様の変わり方を見ます: 赤い線（前向きのリッジ）をまたぐマスは引き伸ばされ、青い線（後ろ向きのリッジ）に沿って細長くなります。
                  減衰のある流れでは、点が引き寄せる所に集まります。点は表示範囲にだけ置くので、流れ出た後は空きます。
                  長く流すと 2 色が細かく混ざるので、スライダーを途中で止めて見てください。{item.ftle.dir === 'backward' ? '向きが「後ろ向き」なので、点は時間を戻して（過去へ）流します。' : ''}
                </p>
              {:else}
              <p class="hint">
                FTLE は、近くにいた 2 点が時間 T の後に何倍離れたかを、時間あたりの率（ln 倍率 ÷ T）にした数です（格子の幅で差分を取る近似。拡大すると値が変わります）。
                円板状に置いた点を流すと、FTLE の意味が分かります。明るい線（リッジ）の上に置いた円板は引き伸ばされ、暗い所の円板はまとまったまま運ばれます。
                中心が空なら、FTLE が最大の点と最小の点に 1 つずつ置きます。(0.5, 0.3), (1, 0.5) のように書けば、その点に置きます
              </p>
              {/if}
            {/if}
          {/if}
          {#if isComplexPlane}
            <!-- 式の下の帯で選べる行では出さない -->
            {#if viewChoices?.name !== '縦の軸'}
              <div class="complex-mode">
                <span class="label">縦の軸</span>
                <select
                  value={item.complexMode ?? 'off'}
                  onchange={(e) => onComplexMode(e.currentTarget.value as ComplexMode)}
                >
                  {#each LIFT_MODES as { mode, label } (mode)}
                    <option value={mode}>{label}</option>
                  {/each}
                </select>
              </div>
            {/if}
            <p class="hint">
              値 f を複素平面（横 = 実部 Re f、奥 = 虚部 Im f）の点として描いています。縦の軸に媒介変数や |f| を選ぶと、
              平面から持ち上げた形になります（e<sup>it</sup> なら、らせん）
            </p>
          {/if}
          {#if onKnotDiagram && flatView && (item.knotAvailable || item.knotDiagram)}
            <p class="hint">
              結び目の図: 切れ目は線の太さの 5 倍。⚙ の「結び目の図」を付けたほかの行の曲線との交わりも、下を通る側を切ります（隠した行は切りません）
            </p>
          {/if}
          {#if onComplexEval && showComplexEval && item.complexEval}
            <p class="hint">
              √−1 = i・√−4 = 2i・ln(−1) = πi のように、実数では定義されない値も計算します。根と対数は主値
              （偏角 −π &lt; arg ≤ π。ln(−1) = πi、√−1 = i）で、∛−8 も主値の 1 + √3 i になります（切ると実数の根 −2）。
              x などの変数を使う式は、+0i の式と同じく、値が実数でない所は描きません。= のある式・組には効きません
            </p>
          {/if}
          {#if onHeightColor && item.heightColor}
            <p class="hint">色の範囲は、図形の高さのうち縦の表示範囲に入る所の最小〜最大です（発散型は 0 を真ん中に ±最大）</p>
          {/if}
          <!-- パラメータの平面の小窓（文書 18 の PP1）: 共通の項目より後ろ。説明の 1 行は先に高さを取る（入れ切り・場所が変わっても、上の項目は動かない） -->
          {#if paneOption && onPane}
            <label class="check">
              <input type="checkbox" checked={paneOption.on} onchange={(e) => onPane(e.currentTarget.checked)} />
              この点で小窓を動かす（点が使う文字を使う行を、右下の小窓に出す。点のドラッグ・スライダーで小窓の図が変わる）
            </label>
            <p class="hint pane-note">{paneOption.note}</p>
            <!-- 小窓の表示範囲（空なら設定の表示範囲）と大きさ（PP3）: 入れた点の行だけ。チェックより下に出すので、チェックの位置は変わらない -->
            {#if paneOption.range}{@render paneFields(paneOption as PaneFieldsView)}{/if}
          {/if}
          <!-- 点の行が無い小窓の範囲・大きさ（文書 25 の FV14a。「出す場所」は「色」のすぐ下）: 小窓を選んだときだけ出るので、共通の項目の後ろ -->
          {#if panePlace?.fields && !panePlace.image}{@render paneFields(panePlace.fields)}{/if}
          <!-- 分野ごとの見方の項目（文書 25。機能の ⚙・点を足す・式の下の欄のスイッチ）。そのスイッチは押しても動かない下の端 -->
          <!-- 3 重積分の行: 値の図の行は別なので、ここに出す（ほかの行は panels.ts の表から） -->
          {#if integralView?.field}<div class="view-settings"><SightSettings {item} {onView} ask={onAskView} field={fieldProps} /></div>{/if}
          <ViewSettings {item} {onView} ask={onAskView} field={fieldProps} addable={pointsAddable} adding={addingPoints} {onAddPoints} />
          <!-- 写した先の小窓の範囲・大きさ（文書 25 の FV14b）: 入れたときだけ出るので、入れるチェック（上の ViewSettings）の下 -->
          {#if panePlace?.fields && panePlace.image}{@render paneFields(panePlace.fields)}{/if}
          <!-- 式で決めている欄の値・誤り（文書 20 の PF2。タブの下の端: 出入りしても上の項目は動かない） -->
          {@render fieldLineRows(fieldLines('look'), false)}
        {:else if tab === 'grid'}
          <label class="check">
            <input
              type="checkbox"
              checked={item.grid.enabled}
              onchange={(e) => onGrid({ ...item.grid, enabled: e.currentTarget.checked })}
            />
            格子線
          </label>
          <div class="sliders" class:disabled={!item.grid.enabled}>
            {#if isSurface}
              <!-- 媒介変数表示の曲面・立体: 媒介変数（u, v など）の範囲を何等分するか -->
              {#each divAxes as axis, n (axis)}
                {@const k = divIndex(item.grid[axis] ?? item.grid.v)}
                <span class="label">{isSheets ? '面の分割' : `${prettyName(item.params[n])} 方向`}</span>
                <input
                  type="range"
                  min="0"
                  max={DIVISIONS.length - 1}
                  step="1"
                  value={k}
                  disabled={!item.grid.enabled || bound(divisionKey(axis))}
                  title={bound(divisionKey(axis)) ? BOUND_TITLE : undefined}
                  aria-label="{isSheets ? '面' : `${item.params[n]} 方向`}の分割数"
                  oninput={(e) => setDivision(axis, DIVISIONS[e.currentTarget.valueAsNumber])}
                />
                <span class="value">
                  <EditableValue
                chars={5}
                    value={item.grid[axis] ?? item.grid.v}
                    label="{isSheets ? '面' : `${item.params[n]} 方向`}の分割数"
                    suffix=" 等分"
                    onChange={(v) => setDivision(axis, v)}
                    {...fieldProps(divisionKey(axis))}
                  />
                </span>
              {/each}
            {/if}
            {#each item.params.length >= 3 ? [] : isSurface ? gridAxes.slice(2) : gridAxes as { axis, label } (axis)}
              {@const options = spacingOptions(ranges[axis])}
              {@const index = spacingToIndex(item.grid[axis], options)}
              <span class="label">{label}</span>
              <input
                type="range"
                min="0"
                max={options.length}
                step="1"
                value={index}
                disabled={!item.grid.enabled || bound(`grid.spacing.${axis}`)}
                title={bound(`grid.spacing.${axis}`) ? BOUND_TITLE : undefined}
                aria-label="{label}の格子線"
                oninput={(e) =>
                  onGrid({ ...item.grid, [axis]: indexToSpacing(e.currentTarget.valueAsNumber, options) })}
              />
              <span class="value">
                間隔
                <EditableValue
                chars={5}
                  value={item.grid[axis]}
                  label="{label}の格子線の間隔"
                  onChange={(v) =>
                    // 0 以下は線なし。細かすぎると線が多くなりすぎるので、範囲の 1/400 までにする（式の値は App の itemField が同じ決まりで入れる）
                    onGrid({ ...item.grid, [axis]: v <= 0 ? 0 : Math.max(v, ranges[axis] / 400) })}
                  {...fieldProps(`grid.spacing.${axis}`)}
                />
              </span>
            {/each}
            <span class="label">線の太さ</span>
            <input
              type="range"
              min="0.5"
              max="4"
              step="0.25"
              value={item.grid.width}
              disabled={!item.grid.enabled || bound('grid.width')}
              title={bound('grid.width') ? BOUND_TITLE : undefined}
              aria-label="格子線の太さ"
              oninput={(e) => onGrid({ ...item.grid, width: e.currentTarget.valueAsNumber })}
            />
            <span class="value">
              <EditableValue
                chars={5} value={item.grid.width} label="格子線の太さ" suffix=" px"
                onChange={(v) => onGrid({ ...item.grid, width: v })} {...fieldProps('grid.width')} />
            </span>
          </div>
          <p class="hint">スライダーを右にするほど線が細かくなります。左端（間隔・分割数 0）で線なし。面の濃さ 0% で格子線だけになります。</p>
          {@render fieldLineRows(fieldLines('grid'), false)}
        {:else if tab === 'rotate'}
          <div class="group-row">
            <span class="label">回転</span>
            <select
              value={groupId < 0 ? OWN_GROUP : groupId}
              aria-label="この式の回転"
              onchange={(e) => {
                const v = e.currentTarget.value
                onGroup(v === 'new' ? 'new' : Number(v))
              }}
            >
              <option value={OWN_GROUP}>この式だけ</option>
              <option value={GLOBAL_GROUP}>全体と同じ</option>
              {#each groups as g (g.id)}
                <option value={g.id}>{g.name}（{groupSizes[g.id] ?? 0} 個の式）</option>
              {/each}
              <option value="new">＋ 新しいグループを作る</option>
            </select>
          </div>
          <p class="hint">
            {groupId < 0
              ? 'この式だけの回転です。ほかの式と一緒に回したいときは「全体と同じ」かグループを選びます。'
              : groupId === GLOBAL_GROUP
                ? '全体の回転で描いています。ここで角度を変えると、全体と同じ式がまとめて回ります。'
                : `「${groupName}」の回転で描いています。同じグループを選んだ式は一緒に回ります（同期）。`}
            <button class="link" onclick={onOpenRotation}>まとめて設定</button>
          </p>
          <RotationPanel {dims} {viewDims} axes={viewAxes} {rotation} {center} {onRotate} playing={rotPlaying} onPlay={onPlayRot} onStop={onStopRot} {trailEnabled} {onTrail} {onClearTrail} fields={rotFields} />
        {:else if tab === 'coord'}
          <div class="group-row">
            <span class="label">座標系</span>
            <select
              value={mapRow ? `map${mapRow.id}` : coordSys ? String(coordSys.id) : ''}
              aria-label="この式の座標系"
              onchange={(e) => {
                const v = e.currentTarget.value
                if (v.startsWith('map')) onMapCoord?.(Number(v.slice(3)))
                else onCoord(v === '' ? undefined : v === 'new' ? 'new' : Number(v))
              }}
            >
              <option value="">直交座標</option>
              {#each coordSystems as c (c.id)}
                <option value={String(c.id)}>{c.name}</option>
              {/each}
              {#each mapRows as m (m.id)}
                <option value={`map${m.id}`}>{m.label}</option>
              {/each}
              <option value="new">＋ 球座標を作る</option>
            </select>
          </div>
          {#if mapRow?.linear}
            <!-- 線形写像の行（文書 14 の LX5）: 式はそのまま作り、画面が行列を掛ける -->
            <p class="hint">
              式を描き、線形写像の行の行列を掛けて移した形を描きます（{mapRow.label}）。移行のスライダーは線形写像の行のものを一緒に使います。
              行列の成分を変えても、この式は計算し直しません。作る範囲は表示範囲です。
            </p>
          {:else if mapRow}
            <p class="hint">
              式を z = x + iy の平面に描き、写像で移した形を描きます（{mapRow.label}）。移行のスライダーは写像の行のものを一緒に使います。
              作る範囲は写像の行の範囲です。
            </p>
          {:else}
            <p class="hint">
              {coordSys
                ? `式の x, y, z を「${coordSys.name}」の座標の値として読み、移した形を描きます（移行 ${coordSys.morph.toFixed(2)}）。`
                : '式の x, y, z を、そのまま直交座標として描いています。'}
              <button class="link" onclick={onOpenCoord}>座標系の設定・移行のスライダー</button>
            </p>
          {/if}
          {#if matrixDef && onMatrixCoord}
            <!-- 行列の定義の行: 線形変換 T(q) = A q の座標系を作る（計画 M7） -->
            <p class="hint">
              <button class="link" onclick={onMatrixCoord}>この行列を座標系として使う</button>
              （{matrixDef.size}×{matrixDef.size} の行列の線形変換 q ↦ A q。ほかの式の ⚙「座標系」で選ぶと、その式が変換されます。
              移行のスライダー 0 で元の形）
            </p>
          {/if}
          {#if matrixDims && onLinearRow}
            <!-- 線形写像の図の行 x ↦ A x を、この行のすぐ下に足す（文書 14 の LX1・D1。同じ行があればそこへ移る）。3×3・3×2・2×3 も（LX6） -->
            <p class="hint">
              <button class="link" onclick={onLinearRow}>線形写像の図を追加</button>
              （すぐ下に x ↦ {matrixDims.name.replace(/\\vec\{(\w+)\}/, '$1')} x の行を足します。{matrixDims.rows === 2 && matrixDims.cols === 2
                ? '方眼・正方形・円・基底が行列で写る様子'
                : '行列で写る様子（3D 表示で描きます）'}を、移行のスライダーで見られます）
            </p>
          {/if}
        {/if}
        </div>
        {/key}
      </div>
    {/if}
  </div>
</li>

<style>
  /* 線形写像の行の段の名前（文書 14 の LX7）: スライダーの下の段の真ん中に名前、境に目盛り。スライダーの列だけに置く */
  .stage-names {
    grid-column: 2;
    position: relative;
    height: 14px;
    margin-top: -4px;
  }
  .stage-name {
    position: absolute;
    top: 0;
    transform: translateX(-50%);
    font: 11px var(--mono);
    line-height: 14px;
    color: var(--muted);
    white-space: nowrap;
  }
  .stage-tick {
    position: absolute;
    top: 0;
    width: 1px;
    height: 6px;
    /* 線の中心を境の位置に（潰れる所の印 .collapse-mark と同じ物差し） */
    margin-left: -0.5px;
    background: var(--muted);
  }
  /* 線形写像の行の行列式（文書 14 の LX2）: 動く 1 行は折り返さない（長さが変わっても高さを変えない）。潰れる所の印はスライダーの升に重ねる */
  .linear-det {
    display: flex;
    flex-direction: column;
  }
  .linear-det-now {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }
  /* 印は升の外（絶対位置）に置く: 升を取ると、スライダーが次の升へ押し出される。絶対位置でも grid-column・grid-row でスライダーの升に合わせられる */
  .integral-sweep:has(> .collapse-marks) {
    position: relative;
  }
  .collapse-marks {
    position: absolute;
    inset: 0;
    /* 絶対位置の子は、終わりの線を書かないと升の終わりでなく箱の端まで広がる */
    grid-column: 2 / 3;
    grid-row: 1 / 2;
    pointer-events: none;
  }
  .collapse-mark {
    position: absolute;
    bottom: 0;
    width: 2px;
    height: 6px;
    margin-left: -1px;
    border-radius: 1px;
    background: #c74440;
  }
  /* 線形写像の行の部品のチェック（文書 14 の LX1）: 横に並べる */
  .linear-parts {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
  }
  .sequence-table-toggle {
    /* 文の終わりに続けると、数の桁が変わるたびに横へ動くので、自分の段に置く */
    display: block;
    min-height: 28px;
    padding: 2px 6px;
    border: 0;
    border-radius: 6px;
    color: var(--text);
    background: transparent;
    font-size: 12px;
    text-decoration: underline;
    cursor: pointer;
  }
  .sequence-table-toggle:hover { background: var(--hover); }

  .item {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr);
    grid-template-areas: "gutter actions" "gutter body";
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  .gutter {
    grid-area: gutter;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 8px 0;
    background: var(--gutter);
    border-left: 3px solid transparent;
  }
  .has-error .gutter {
    border-left-color: var(--error);
  }
  .index {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 2px 6px;
    font-size: 11px;
    line-height: 1.1;
    color: var(--muted);
    cursor: grab;
    touch-action: none; /* ドラッグ中に画面がスクロールしないように */
    user-select: none;
    border-radius: 4px;
  }
  .index:hover {
    background: var(--hover);
  }
  .index:active {
    cursor: grabbing;
  }
  /* 指: 見た目は小さいまま、当たり判定を 44 × 44 px 以上に広げる（透明な余白。#271）。下の ● の丸にはかぶせない */
  @media (pointer: coarse) {
    .index {
      position: relative;
    }
    .index::before {
      content: '';
      position: absolute;
      top: -8px;
      bottom: -8px;
      left: 50%;
      width: 44px;
      min-height: 44px;
      transform: translateX(-50%);
    }
    /* 広げた当たり判定が下の ● の丸にかかっても、丸を押せるように */
    .swatch {
      position: relative;
      z-index: 1;
    }
  }
  .draft-index {
    font-size: 11px;
    color: var(--muted);
  }
  .grip {
    font-size: 9px;
    letter-spacing: -2px;
    opacity: 0.6;
  }
  .item.dragging {
    position: relative;
    z-index: 2;
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.2);
    opacity: 0.95;
  }
  .swatch {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 2px solid var(--c);
    background: var(--c);
    cursor: pointer;
    padding: 0;
  }
  .swatch.off {
    background: transparent;
  }
  .body {
    grid-area: body;
    padding: 0 8px 10px;
    min-width: 0;
  }
  .latex-source {
    display: block;
    width: 100%;
    min-height: 5em;
    resize: vertical;
    padding: 6px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font: 16px/1.4 var(--mono);
  }
  .source-preview {
    margin-top: 6px;
  }
  .preview-math {
    overflow-x: auto;
    padding: 4px 0;
    font-size: 19px;
  }
  /* ℂ を出す行: 押す前の誤りの文（2 行）と、押した後の説明（1 行）で高さを変えない */
  /* 多変数関数の定義の行: 見方を替えても、計算の途中でも、説明は 1 行 */
  .outcome {
    /* 中の余白も高さに入れる（留めた高さと中身の高さを同じ測り方にする） */
    display: flow-root;
  }
  .status.one-line {
    display: flow-root;
    min-height: 26px;
  }
  .status.one-line .info {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .status.two-lines {
    /* 説明の上の余白 4px も中に入れる（結果が届く前の空の間も、同じ高さ） */
    display: flow-root;
    min-height: 44px;
  }
  .error.writing,
  .hidden-view {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }
  .info {
    margin: 4px 0 0;
    font-size: 12px;
  }
  .error {
    /* 種類の文（.info）と同じ余白。誤りが消えたときに、下の行が動かない */
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--error);
    /* 直し方まで読めるように折り返す（1 行で切ると、後ろの「… の行を足してください」が見えない） */
    overflow-wrap: anywhere;
  }
  /* 打っている途中の行: 誤りの色にせず、いつも 1 行（打つたびに下の行が上下しない） */
  .error.writing {
    color: var(--muted);
  }
  .info {
    color: var(--muted);
    font-variant-numeric: tabular-nums; /* 数字の幅をそろえる（三角形の数が変わっても幅が揺れない） */
  }
  /* 常微分方程式の行の厳密解の式（exactReserve.ts）: 写しと本物を同じ升に重ね、高さは高いほう */
  .exact-reserve {
    display: grid;
  }
  .exact-reserve > .exact-ghost,
  .exact-reserve > .exact-real {
    grid-area: 1 / 1;
    min-width: 0;
  }
  .exact-ghost {
    visibility: hidden;
  }
  /* パラメータを使う行の値の行と厳密値（exactReserve.ts の nextValueReserve。#281）: 写しと本物を同じ升に重ね、高さは高いほう */
  .value-reserve {
    display: grid;
  }
  .value-reserve > .value-ghost,
  .value-reserve > .value-real {
    grid-area: 1 / 1;
    min-width: 0;
  }
  .value-ghost {
    visibility: hidden;
  }
  /* 「…」の略記の読み方の数式（文書 19 の D7）: 説明の文字に合わせて小さく、長ければ横に送る */
  .info.reading {
    overflow-wrap: anywhere;
  }
  .reading-math {
    font-size: 13px;
    display: inline-block;
    margin-right: 0.8em;
    max-width: calc(100% - 0.8em); /* 右の余白の分。足りないと一覧が横に送れる */
    overflow-x: auto;
    vertical-align: middle;
  }
  .reading-rewrite {
    margin: 2px 0;
  }
  /* 小窓の線形写像の行の鍵だけを作り直した間（文書 18 の PP8）: 止まった文は前の行列のままなので薄く */
  .info.loose {
    opacity: 0.55;
  }
  /* 種類の文の行（PP6）: 写しと本物を同じ升に重ね、高さは一番高いもの（kindReserve.ts） */
  /* 見せ方の帯のある行: 見せ方ごとに説明が 1 行か 2 行なので、いつも 2 行分取る（押しても下の行が動かない） */
  .info.two {
    min-height: 2lh;
  }
  .info.kind-reserve {
    display: grid;
  }
  .info.kind-reserve > .kind-ghost,
  .info.kind-reserve > .kind-real {
    grid-area: 1 / 1;
  }
  .kind-ghost {
    visibility: hidden;
  }
  .shown-row {
    margin: 0.1rem 0 0.2rem;
    text-align: right;
  }
  .shown {
    display: inline-flex;
    align-items: baseline;
    justify-content: flex-end;
    max-width: 100%;
    gap: 0.35em;
    font-size: 0.95rem;
    font-variant-numeric: tabular-nums;
  }
  .shown .rel {
    color: var(--muted);
  }
  .shown-text {
    min-width: 0;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
    padding: 0 0.2em;
    overflow-wrap: anywhere;
    text-align: right;
    touch-action: manipulation;
    user-select: none;
  }
  .ftle-swatch {
    display: inline-block;
    width: 14px;
    height: 4px;
    margin-right: 4px;
    vertical-align: middle;
  }
  /* 「一面に」の 2 色の見本（画面の点と同じく暗い縁） */
  .layout-slot {
    display: grid;
  }
  .layout-slot > * {
    grid-area: 1 / 1;
  }
  .layout-slot > .off {
    visibility: hidden;
  }
  .param-range.sheet-key {
    grid-template-columns: auto 1fr;
  }
  .sheet-colors {
    font-size: 12px;
    line-height: 1.2;
  }
  .sheet-dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    border: 2px solid #111111;
    border-radius: 50%;
    margin: 0 3px 0 4px;
    vertical-align: middle;
  }
  .topology span,
  .dimension span,
  .directional span,
  .riemann span {
    display: block;
  }
  .riemann {
    margin: 4px 0 0;
  }
  .riemann table {
    border-collapse: collapse;
  }
  .riemann th,
  .riemann td {
    padding: 0 12px 0 0;
    text-align: left;
    vertical-align: top;
  }
  .riemann th {
    font-weight: normal;
    border-bottom: 1px solid var(--border-strong);
  }
  .set-text {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 2px 10px;
  }
  .set-info span {
    display: block;
  }
  .set-legend {
    display: inline-flex;
    gap: 8px;
    margin-top: 5px;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
  }
  .set-legend .swatch {
    display: inline-block;
    width: 12px;
    height: 10px;
    margin-right: 3px;
    vertical-align: -1px;
    border-radius: 2px;
  }
  .set-legend .inside {
    background: color-mix(in srgb, var(--c) 55%, transparent);
  }
  .set-legend .inside.comps {
    background: var(--g);
  }
  .set-legend .edge {
    height: 0;
    border-top: 3px solid var(--c);
    border-radius: 0;
    vertical-align: 3px;
  }
  .set-legend .outside {
    background: rgba(128, 128, 128, 0.35);
  }
  /* 重なりの回数の段（文書 13 の MP0。rasterColor.ts の countColor: 式の色の上に黒 30 %・50 %、白 55 %、灰色 75 % を重ねた色） */
  .set-legend .count2 {
    background: color-mix(in srgb, var(--c) 70%, black);
  }
  .set-legend .count3 {
    background: color-mix(in srgb, var(--c) 50%, black);
  }
  .set-legend .gray-zero {
    background: color-mix(in srgb, var(--c) 45%, white);
  }
  .set-legend .gray-neg {
    background: color-mix(in srgb, var(--c) 25%, #808080);
  }
  .info.multiplicity {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
  }
  /* 「写像か」の帯（文書 13 の RL8。rasterColor.ts の fibreColor: 式の塗りの上に灰色・赤を半透明で重ねる。見本は白地の上の色） */
  .set-legend .fibre0 {
    background: rgba(128, 128, 128, 0.35);
  }
  .set-legend .fibre2 {
    background: rgba(212, 40, 47, 0.3);
  }
  .set-legend .fibre3 {
    background: rgba(212, 40, 47, 0.45);
  }
  .set-legend .fibre4 {
    background: rgba(212, 40, 47, 0.6);
  }
  .set-legend .fibreinf {
    background: repeating-linear-gradient(-45deg, rgba(212, 40, 47, 0.6) 0 2px, rgba(212, 40, 47, 0.12) 2px 5px);
  }
  .set-legend .fibre2.unsure {
    background: rgba(212, 40, 47, 0.15);
  }
  .info.fibres {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
  }
  .info.fibres .set-legend {
    margin-top: 0;
  }
  .info.multiplicity .set-legend {
    margin-top: 0;
  }
  /* 逆関数の枝（文書 13 の MP1）: 区間の色の見本は Viewer.ts の BRANCH_DARK（式の色に黒を 40 % 混ぜた色）と同じ */
  .info.branches {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
  }
  .info.branches .branch {
    white-space: nowrap;
  }
  .info.branches .swatch {
    display: inline-block;
    width: 12px;
    height: 0;
    margin-right: 3px;
    vertical-align: 3px;
    border-top: 3px solid var(--c);
  }
  .info.branches .swatch.dark {
    border-top-color: color-mix(in srgb, var(--c) 60%, black);
  }
  /* 関係の判定（文書 13 の RL7）: 性質ごとに折り返す。✗ の語は押せるが、押した状態は色だけで示す（幅を変えない） */
  .info.relation p {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
    margin: 0;
  }
  .info.relation .head,
  .info.relation .summary {
    color: var(--text);
  }
  .info.relation .part.proved {
    color: var(--text);
  }
  .info.relation .witness {
    font: inherit;
    padding: 0 3px;
    margin: 0;
    border: 1px solid var(--border);
    border-radius: 3px;
    background: transparent;
    color: var(--error);
    cursor: pointer;
  }
  .info.relation .witness[aria-pressed='true'] {
    background: var(--error);
    border-color: var(--error);
    color: var(--bg);
  }
  /* 凸性（文書 13 の PO1）: 「凸でない ✗」の語は関係の判定（RL7）の ✗ と同じ見た目。押した状態は色だけで示す（幅を変えない） */
  .info.convex .lead {
    color: var(--text);
  }
  .info.convex .witness {
    font: inherit;
    padding: 0 3px;
    margin: 0;
    border: 1px solid var(--border);
    border-radius: 3px;
    background: transparent;
    color: var(--error);
    cursor: pointer;
  }
  .info.convex .witness[aria-pressed='true'] {
    background: var(--error);
    border-color: var(--error);
    color: var(--bg);
  }
  .residue-table {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .residue-table table {
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  .residue-table th,
  .residue-table td {
    padding: 1px 10px 1px 0;
    text-align: left;
    white-space: nowrap;
  }
  .residue-table td {
    color: var(--text);
    font-size: 13px;
  }
  .residue-table th {
    font-weight: normal;
  }
  .residue-table .eq {
    color: var(--text);
    font-size: 14px;
    /* 長い式は横に送る（縦は隠して余白を取る） */
    overflow-x: auto;
    overflow-y: hidden;
    padding: 2px 0;
    white-space: nowrap;
  }
  .locus-equation {
    margin: 4px 0 0;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 10px;
    font-size: 12px;
    color: var(--muted);
  }
  .locus-equation .eq-forms {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .locus-equation .eq {
    color: var(--text);
    font-size: 15px;
    /* 長い式は横に送る（分数の高さで縦の送りが出ないように、縦は隠して余白を取る） */
    overflow-x: auto;
    overflow-y: hidden;
    padding: 2px 0;
    white-space: nowrap;
  }
  .locus-equation .eq-iff {
    color: var(--muted);
    margin-right: 0.4em;
  }
  .locus-equation.stale .eq,
  .locus-equation.stale .eq-excluded,
  .locus-equation .eq-excluded.stale {
    opacity: 0.45;
  }
  .locus-equation .eq-excluded {
    color: var(--text);
    font-size: 13px;
  }
  .ms {
    display: inline-block;
    min-width: 7ch; /* 「9999 ms」まで同じ幅 */
    white-space: nowrap;
  }
  .critical-pick {
    margin: 2px 0;
    padding: 1px 8px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 11px;
    cursor: pointer;
  }
  .add-slider {
    margin-top: 6px;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  .add-slider[aria-pressed='true'] {
    background: color-mix(in srgb, #2d70b3 16%, transparent);
  }
  .row-settings {
    /* 中のスライダーの並べ方を、この枠の幅で決める（下の @container） */
    container-type: inline-size;
    position: absolute;
    inset: 0 0 var(--settings-bottom) 0;
    visibility: visible;
    box-sizing: border-box;
    padding: 10px;
    background: var(--panel);
    font-size: 13px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto auto minmax(0, 1fr);
    gap: 8px;
  }
  .settings-heading {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
  }
  .settings-back {
    min-height: 30px;
    padding: 4px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .settings-formula {
    max-height: 48px;
    overflow: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    white-space: nowrap;
  }
  .settings-content {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    gap: 8px;
    overflow: auto;
    overscroll-behavior: contain;
    scrollbar-gutter: stable;
  }
  .tabs {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 4px;
    border-bottom: 1px solid var(--border);
    margin: -2px 0 2px;
  }
  .tab {
    white-space: nowrap;
    padding: 4px clamp(4px, 2.5cqi, 10px) 6px;
    border: none;
    border-bottom: 2px solid transparent;
    background: none;
    color: var(--muted);
    font-size: 13px;
    cursor: pointer;
  }
  .tab:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .tab.selected {
    color: var(--text);
    border-bottom-color: #2d70b3;
    font-weight: 600;
  }
  .group-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .group-row select {
    flex: 1;
    min-width: 0;
    padding: 3px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-size: 13px;
  }
  .link {
    padding: 0;
    border: none;
    background: none;
    color: #2d70b3;
    font-size: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .row.wrap {
    flex-wrap: wrap;
  }
  .label {
    color: var(--muted);
  }
  .complex-mode {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
  }
  /* 見出しは折り返さない（選択欄の文字が長いと、見出しが 1 文字ずつ縦に並んでいた）。入りきらなければ選択欄が次の行へ */
  .complex-mode .label {
    white-space: nowrap;
  }
  .complex-mode select {
    min-width: 0;
    max-width: 100%;
    font: inherit;
    padding: 2px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text);
    cursor: pointer;
  }
  .back-color {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    min-height: 24px;
  }
  .components {
    display: grid;
    gap: 2px;
  }
  .component {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: baseline;
    gap: 6px;
  }
  .sum-note {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .region-show {
    padding: 3px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    cursor: pointer;
  }
  .region-show.on {
    border-color: var(--region-color);
    background: color-mix(in srgb, var(--region-color) 18%, transparent);
    color: var(--text);
  }
  .partner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
    margin-top: 4px;
    font-size: 12px;
    color: var(--text);
    transition: opacity 0.15s;
  }
  .partner.stale {
    opacity: 0.4;
  }
  .partner-name {
    font-weight: 600;
  }
  .partner-math {
    font-size: 14px;
  }
  .partner-diff {
    color: var(--muted);
  }
  .partner-error {
    color: var(--error, #c0392b);
  }
  .region-rev {
    display: flex;
    align-items: center;
    gap: 2px;
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
    cursor: pointer;
  }
  .region-error {
    margin-top: 2px;
    color: var(--error, #c0392b);
    font-size: 12px;
  }
  .integral {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    margin-top: 4px;
  }
  .undrawn {
    font-size: 12px;
    color: var(--muted);
  }
  .integral-readout {
    margin-top: 6px;
    overflow-anchor: none;
  }
  /* 点の群の始めの点の範囲・数（文書 3 の F5）: 欄の幅は値によらず同じ */
  .iterate-box {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    margin: 4px 0;
  }
  .iterate-box label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .iterate-count {
    font: 12px var(--mono);
    color: var(--muted);
  }
  .integral-sweep {
    display: grid;
    grid-template-columns: auto 1fr 3em auto;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .integral-sweep input {
    width: 100%;
    min-width: 0;
  }
  .sweep-name {
    font: italic 15px 'Times New Roman', serif;
  }
  .sweep-pct {
    font: 12px var(--mono);
    color: var(--muted);
    text-align: right;
  }
  .sweep-play {
    width: 26px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--muted);
    font-size: 10px;
    cursor: pointer;
  }
  .sweep-play.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  /* 入れ子の … の段 m（文書 19 の D13）: チェック・スライダー・数・▶ を 1 行に */
  .nest-stage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }
  .nest-stage-row {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .nest-stage-row input[type='range'] {
    width: 120px;
  }
  .integral-value {
    font-size: 12px;
    color: var(--muted);
  }
  /* 値の行の、選んだ積分の式（行の高さを変えないよう小さく） */
  .target-label {
    display: inline-block;
    font-size: 11px;
    line-height: 1;
    vertical-align: middle;
    color: var(--text);
  }
  .riemann {
    display: grid;
    gap: 4px;
    margin-top: 4px;
  }
  .riemann-methods {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
  }
  .riemann-title {
    font-size: 12px;
    color: var(--muted);
    margin-right: 2px;
  }
  /* 通して再生（IV6）の今の段 */
  .story-stage {
    font-size: 12px;
    color: var(--text);
    margin-left: 4px;
  }
  .riemann-chip {
    font: inherit;
    font-size: 12px;
    padding: 1px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg);
    color: var(--text);
    cursor: pointer;
  }
  .riemann-chip.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .riemann-chip:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .riemann-values {
    display: flex;
    flex-wrap: wrap;
    column-gap: 12px;
  }
  .riemann-values .sweep-hint {
    flex-basis: 100%;
  }
  /* 累積関数の値（F(x₀)・F′(x₀)）と、正の部分・負の部分（#167・D4） */
  .accum-values,
  .unroll-values,
  .signed-parts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: 12px;
  }
  .accum-values .sweep-hint.unseen {
    visibility: hidden;
  }
  .accum-values .sweep-hint,
  .unroll-values .sweep-hint {
    display: inline;
  }
  .part-swatch {
    display: inline-block;
    width: 9px;
    height: 9px;
    margin-right: 4px;
    border-radius: 2px;
    vertical-align: -1px;
  }
  .part-swatch.positive {
    background: #e8703f;
  }
  .part-swatch.negative {
    background: #3f7fcc;
  }
  .integral-value .sweep-hint {
    display: block;
    font-size: 11px;
  }
  .integral-value b {
    color: var(--text);
    font: 13px var(--mono);
  }
  .integral-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 10px;
    font-size: 11px;
    color: var(--muted);
  }
  .legend-item.muted {
    opacity: 0.45;
  }
  .legend-item i {
    display: inline-block;
    width: 10px;
    height: 3px;
    margin-right: 4px;
    vertical-align: middle;
    border-radius: 2px;
  }
  .integral-note {
    color: var(--muted);
    font-size: 12px;
  }
  .integral-kinds {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-top: 4px;
  }
  .integral-kind {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 8px;
    font-size: 12px;
    line-height: 1.5;
  }
  .kind-name {
    font-weight: 600;
  }
  .kind-region {
    color: var(--muted);
  }
  .kind-formula {
    flex-basis: 100%;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .region {
    display: grid;
    grid-template-columns: auto 1fr auto auto;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .name {
    font: italic 15px 'Times New Roman', serif;
    color: var(--muted);
    min-width: 1.6em;
  }
  .link {
    margin-top: 2px;
    padding: 0;
    border: none;
    background: none;
    color: var(--muted);
    font-size: 12px;
    text-decoration: underline;
    cursor: pointer;
  }
  /* フォルダの中の式は、左に帯を付けて少し下げる */
  .item.in-folder {
    margin-left: 10px;
    border-left: 1px solid var(--border);
  }
  .folder-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    font-size: 13px;
    color: var(--muted);
  }
  .folder-row select {
    flex: 1;
    min-width: 0;
  }
  .folder-row .step {
    flex: none;
    padding: 3px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
  }
  .folder-icon {
    font-size: 13px;
  }
  .part-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 14px;
  }
  .own-slice span {
    white-space: nowrap;
  }
  .own-slice {
    display: grid;
    grid-template-columns: auto 1fr auto auto;
    align-items: center;
    gap: 6px;
    margin-top: 6px;
    font: 13px var(--mono);
    color: var(--muted);
  }
  .auto-coord {
    margin-top: 6px;
    font-size: 12px;
    color: var(--muted);
  }
  .param-range {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 6px;
    margin-top: 6px;
    font: 13px var(--mono);
    color: var(--muted);
  }
  .sliders {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 6px 10px;
  }
  .sliders.disabled {
    opacity: 0.5;
  }
  /* 式の欄が狭いとき（スマートフォン・左の欄の幅 380px）: ラベル・スライダー・値を 1 行に並べると、
     ラベル（「z（等高線）」）と値（「間隔 1」）に幅を取られて、スライダーが 30px ほどに潰れていた。
     ラベルを上の行に出し、下の行にスライダーと値を並べる */
  @container (max-width: 300px) {
    .sliders {
      grid-template-columns: minmax(0, 1fr) auto;
      row-gap: 2px;
    }
    .sliders > .label {
      grid-column: 1 / -1;
      margin-top: 4px;
    }
    .sliders > input[type='range'] {
      width: 100%;
      min-width: 0;
    }
  }
  .sliders input {
    width: 100%;
    min-width: 0;
  }
  .value {
    min-width: 5.5em;
    font: 12px var(--mono);
    color: var(--muted);
  }
  .limit-result {
    margin-top: 4px;
    font-size: 12px;
  }
  .limit-legend, .limit-legend label {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .limit-legend {
    flex-wrap: wrap;
    gap: 4px 10px;
    margin-top: 4px;
    font-size: 12px;
  }
  .limit-legend input { margin: 0; }
  .limit-key { width: 16px; border-top: 2px solid var(--key, currentColor); }
  .source-key { border-top-style: dashed; }
  .sequence-key { border-top-style: dotted; }
  .limit-result dl {
    display: grid;
    /* 長い式（等分点の積など）では、左は 6 割までで折り返し、値が右へはみ出さない */
    grid-template-columns: fit-content(60%) minmax(0, 1fr);
    gap: 3px 8px;
    margin: 0;
  }
  .limit-result dd,
  .limit-result p {
    margin: 0;
  }
  .limit-result dd {
    display: flex;
    flex-wrap: wrap;
    column-gap: 6px;
  }
  .limit-state {
    color: var(--muted);
    white-space: nowrap;
  }
  /* 積が 0 に発散する理由の一言（文書 22 の RC1）。この場合だけ出て、次の行に回る */
  .limit-why {
    flex-basis: 100%;
    color: var(--muted);
    font-size: 0.85em;
  }
  .limit-formula {
    font-family: var(--mono);
  }
  /* lim の後に書いた式（#125） */
  .limit-body {
    font-family: initial;
    font-size: 15px;
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  /* 小窓の様子・出す場所の理由（文書 18）: いつも 1 行の高さを取る（空でも・文が変わっても、下の項目が動かない） */
  .pane-note {
    min-height: 1lh;
  }
  /* 小窓の範囲の欄の下（PP3）: 範囲の誤りの説明は 2 行になることがあるので、いつも 2 行の高さを取る（書いている間に下の大きさの欄が動かない） */
  .pane-note.two {
    min-height: 2lh;
  }
  /* 小窓の範囲の行の「a のスライダーを追加」: 行の高さより低くする（押して誤りの文が消えても、2 行の高さのまま下の大きさの欄が動かない） */
  .pane-add {
    margin-left: 6px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg);
    color: var(--text);
    font-size: 11px;
    line-height: 12px;
    cursor: pointer;
  }
  /* 描き方の説明: どの選び方でも 3 行の高さを取る（切り替えても、下の項目が動かない。docs/ui-layout.md） */
  .draw-hint {
    line-height: 1.45;
    min-height: calc(3 * 1.45em);
  }
  /* 級数・広義積分の判定の理由と目安（文書 2 の X3） */
  .limit-result .partial {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    margin-top: 2px;
  }
  .convergence-hints {
    margin: 4px 0 2px;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 2px;
  }
  .convergence-hints li {
    display: flex;
    gap: 6px;
    align-items: baseline;
  }
  .hint-kind {
    flex: none;
    padding: 0 4px;
    border: 1px solid var(--border, #c8ccd2);
    border-radius: 3px;
    font-size: 10px;
    color: var(--muted);
  }
  .convergence-hints li.certain .hint-kind {
    border-color: var(--accent);
    color: var(--accent);
  }
  .freehand {
    align-self: flex-start;
    padding: 4px 10px;
    border: 1px solid var(--accent);
    border-radius: 6px;
    background: transparent;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }
  .freehand.on {
    background: var(--accent);
    color: #fff;
  }
  .locus-clear {
    align-self: flex-start;
    padding: 3px 10px;
    border: 1px solid var(--border, #c8ccd4);
    border-radius: 6px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  .actions {
    grid-area: actions;
    container: actions / inline-size;
    align-items: center;
    /* 下書きの確定・ソース編集・パラメータ化でも各ボタンの列を保つ。 */
    display: grid;
    grid-template-columns: max-content 28px repeat(5, 28px);
    justify-content: end;
    gap: 2px;
    padding: 4px 4px 0;
  }
  .actions .folder-icon { grid-column: 4 }
  .actions .settings-icon { grid-column: 3 }
  @container actions (max-width: 302px) {
    .source-toggle span { display: none }
    .actions .icon.source-toggle { padding-inline: 4px }
  }
  .icon.keyboard-icon {
    color: var(--accent);
  }
  .icon.source-toggle {
    width: auto;
    padding: 0 7px;
    font-size: 12px;
  }
  @media (pointer: coarse) {
    .actions {
      grid-template-columns: max-content 44px repeat(5, minmax(0, 38px));
    }
    .actions .icon {
      width: 100%;
      min-height: 40px;
      touch-action: pan-y;
    }
    .icon.keyboard-icon,
    .icon.source-toggle {
      min-width: 44px;
      min-height: 44px;
      touch-action: pan-y;
    }
  }
  .icon {
    width: 28px;
    height: 28px;
    border: none;
    background: none;
    color: var(--muted);
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    border-radius: 6px;
  }
  /* カーソルを乗せたときの薄い色は、マウスのある端末だけ（スマホでは押した後も残り、開いているように見えるため） */
  @media (hover: hover) {
    .icon:hover {
      background: var(--hover);
      color: var(--text);
    }
  }
  /* 開いているとき: 塗りつぶして、閉じているとき・乗せたときとはっきり見分けられるようにする */
  .icon.active,
  .icon.active:hover {
    background: var(--accent);
    color: var(--on-accent);
    border-radius: 6px;
  }
</style>
