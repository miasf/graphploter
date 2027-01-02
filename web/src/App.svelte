<script lang="ts">
  // アプリの画面全体。左に式の一覧、右に3D表示。
  import { withIntegrandArguments } from './lib/bareIntegrand'
  import { onMount, tick, untrack } from 'svelte'
  import ExpressionItem from './lib/ExpressionItem.svelte'
  import { onlyColorKeys, rasterDefaults, sheetCount, type RasterInfo } from './lib/rasterColor'
  import { FRACTAL_DEFAULTS, ITERATE_SECONDS_PER_STEP, ZOOM_PLAY_PER_SECOND, fractalRadius, iterateBox, iterateGrid, iterateT, savedFractal, zoomWidth } from './lib/fractalStyle'
  import { exactBusy, requestExact } from './lib/exactClient'
  import { CONSTANT_KIND, isValueText, shownKind } from './lib/valueRow'
  import { complexEvalSource } from './lib/complexEval'
  import { barredMeans } from './lib/barredMeans'
  import { namedSubscripts } from './lib/namedSubscripts'
  import { ownCapitals, setOwnCapitals, definesStar, setNamedSubscripts, setStarOperation, conditionHolds, paramConditions, hasIntegral, inlineRegions, integralDisplay, integralTargets, riemannDisplay, POSITIVE_COLOR, NEGATIVE_COLOR, SECTION_COLOR, type ParamCondition, type ParamRangeRow, type RiemannMethod, type NumberEval, type IntegralExtra, latexToText, booleanLatex, isBooleanNotation, offersLogic, complexZLatex, paramRangeRow, withParamRanges, regionDisplayLatex, regionsUsed, setRegions, setReversedRegions, regionFieldEmpty, setPathSets, pathSetDefinition, setSheetSets, sheetSetDefinition, theoremPartner } from './lib/latex'
  import { blankMatrix, linearRowLatex, matrixDefinition, matrixShape, MAX_SIZE as MATRIX_MAX } from './lib/matrixEdit'
  import { LINEAR_ROW, linearHiddenBits, linearInfoTexts, linearLabel, linearPathText, LINEAR_RANK_GROUP, linearRoleBits, linearTexts, linearToggled, swapLinearInfo } from './lib/linearKeys'
  import type { Keys as LinearKeys } from './lib/linearKeys'
  import { stagedOn, stagedRankDrop, stagePlayAt, stagePlayTime } from './lib/linearCompose'
  import { linearDetValue } from './lib/linearText'
  import { formatApprox } from './lib/valueText'
  import { HEAVY_MS, consistentParams, outdated, settle, type Params } from './lib/settleParams'
  import { convergePick, planeValues, complexRowAsk, deRay, dragHandleData, escapePick, evalBounds, evalNumber, evalValue, exprError, lastUsedParams, linearKeysNow, missingOf, newtonPick, pickOnto, quotientMove, tilingPick, type PickView, evalPlane, deepFormat, deepMove, warmWasm, knotCutRows, regionScene, ndFiberValues, ndOrigins } from './lib/evalExpr'
  import { cutAcrossRows, knotKey, type KnotRow } from './lib/knotLinks'
  import { DEEP_HEAVY_DIGITS, deepAbs, deepStep, deepTickText, deepWidthText, rebaseRect, savedDeep, widthParts, type DeepFrame, type DeepSaved } from './lib/deepView'
  import { evalValueOff, valuesBusy } from './lib/valueClient'
  import { complexText, contourDrawing, partialText } from './lib/contourView'
  import { Generations } from './lib/valueQueue'
  import { engineRows, keepsExact, sumRows, type SumRow } from './lib/views/riemannRows'
  import { classHandle, complexValueAt, decodeHandles, fieldText, fixedNote, odeFieldHandle, shareOf, valuesFor, withinRange, type Handle, type Vec3 } from './lib/dragPoints'
  import { boxCenter, composeTilt, givensAngles, isTilted, planeFromCoefficients, planeText as planeTextOf, planeToSpace, slicePolygon, tiltFrameOf, tiltMatrix, tiltOf, tiltRange, wrapDegrees, type TiltFrame, type V3 } from './lib/flatTilt'
  import NumberInput from './lib/NumberInput.svelte'
  import EditableValue from './lib/EditableValue.svelte'
  import FieldExprLine from './lib/FieldExprLine.svelte'
  import { rotKey, affected, applyRule, domainKeyOf, evalField, fieldNumber, flatPosKey, moveKeys, POSITIVE_ONLY, rotOwnerKey, rotPartOf, ruleOf, savedItemFieldExprs, sortStops, staleLayoutKeys, stopKey, validFieldExprs, type Evaluate, type FieldBinding, type FieldExprs, type FieldHost, type FieldState } from './lib/fieldExprs'
  import { PAINT_DEFAULTS, paintLook, specStops } from './lib/fractalColor'
  import { DE_STEPS_PERIOD } from './lib/deMaterial'
  import { frameCount, part, type SceneAction } from './lib/views/scene'
  import { nearestFrame } from './lib/views/graphShapes'
  import { rewriteNumber } from './lib/views/rewrite'
  import { rewriteBasis, rowBasis, rowNumber } from './lib/views/exteriorPictures'
  import { axisOrigin } from './lib/origin'
  import { withPoint } from './lib/pointInput'
  import { canPutItem, cutIndex, dropItem, putItem } from './lib/views/partitionText'
  import { putMember } from './lib/views/putMember'
  import { sequenceRules, termOf } from './lib/sequenceTerms'
  import { primitiveName, primitiveRowsFor, sliderConditions, valueRowsOf } from './lib/views/primitiveRows'
  import { curveRowsFor, equationOfMotion, graphsOfDefinitions, isCurveRow, readsCurve, writtenAsFunction } from './lib/views/curveRows'
  import { formalCondition, formalRowsFor } from './lib/views/formalRows'
  import { isConclusion, isOpenClaim, isPremiseRow, premiseRowsFor } from './lib/views/premiseRows'
  import { laterRelation } from './lib/views/laterRelation'
  import { isSubgroupRow } from './lib/views/givenRows'
  import { statementRowsFor } from './lib/views/statementRows'
  import { groupPremisesFor, groupRowsFor } from './lib/views/groupRows'
  import { complexRowsFor, isComplexRow, mayReach, unitPoints } from './lib/views/complexRows'
  import { braidRowsFor } from './lib/views/braidRows'
  import { motionOf, motionOn, motionSent } from './lib/views/motionRow'
  import { argumentOfRange, definedPaths, isCompanionRow, isRangeRow, pathOfRange, readsCompanions, readsRanges } from './lib/views/quotientRows'
  import { intervalFamilies } from './lib/views/setUse'
  import { pairReadings, readAsInterval, readsAsPair, rowText, wantsPixel, withLineMark, worldPixel } from './lib/views/lineMark'
  import { ZEROS, ZEROS_AXES, axesText, savedAxes, zeroAxes, zeroView, zerosOf } from './lib/views/zerosRow'
  import { keepView, patchView, savedViewSettings, takesFigures, viewRequest, viewValue, type OtherRow, type ViewSettings } from './lib/views/settings'
  import { viewDefinitionName } from './lib/views/viewNames'
  import { tensorHead } from './lib/tensorRows'
  import { isLagInput, lagRows, readsLag } from './lib/views/lagRows'
  import { numberedOdeNames } from './lib/views/numberedOde'
  import { emptyReason, REGION_EMPTY, surfaceSizeText, withoutEmptyNote } from './lib/emptyFigure'
  import { hiddenColorOf, shownAs, withoutSectionNote } from './lib/hiddenView'
  import { relationDefinitionName } from './lib/views/structureKind'
  import { followedViews, joinedFrame, sameQuotient } from './lib/views/quotientFollow'
  import { laneStarts } from './lib/views/spreadLanes'
  import { forgetHeights, holdHeights } from './lib/steadyHeight'
  import { pathsOf, putPaths, slopePath } from './lib/views/approachPaths'
  import { PLAYED_LOOKS, restoredDefinition, restoredLooks, savedDefinition, savedLooks } from './lib/rowLook'
  import { validDomain, DOMAIN_DRAW_MAX, decodeState, drawableDomain, isState, loadInitial, shareUrl, type SavedItem, type SavedState } from './lib/persist'
  import { flatten, History, unflatten, type Flat, type Step } from './lib/history'
  import { stepName, stepText } from './lib/historyText'
  import { inlineKey, restoredInlineIndices, restoredSequenceTable, shownInlineIndices } from './lib/shownViews'
  import {
    UNTITLED, deleteGraph, duplicateGraph, graphRev, isEmptyState, newId, lastGraphId, listGraphs, markNew, renameGraph, saveGraph, setCurrent, setThumb, type GraphMeta,
  } from './lib/library'
  import GraphsDialog from './lib/GraphsDialog.svelte'
  import { firstView, paintsValues, solvedFor } from './lib/viewChoices'
  import { SHADOW_ID_BASE } from './lib/shadowSection'
  import ComplexShadowCard from './lib/ComplexShadowCard.svelte'
  import { drawFigures, shadeStarts, onScreen, readShadow, shadeText, shadeAxes, type ComplexShadow, type Figures, type ShadowSummary } from './lib/complexShadow'
  import { complexCoordsOff, complexCoordsOn, placedNames, dimsFor, mentionsZ, partName, savedComplexFrom, sharedNames, sweptName } from './lib/complexCoords'
  import { resolveSpans, restoredSpanBound, sameSpanBound, savedSpanBound } from './lib/spanRows'
  import { complexNamesIn, declarationKeys, declaredLetters, declaredWith, resolveDeclarations, restoredBound, sameBound, savedBound } from './lib/declarations'
  import { resolveJoints } from './lib/jointRows'
  import { asComplexCoordinates, asCoordinates } from './lib/asCoordinates'
  import { rowSystem } from './lib/rowSystem'
  import { calledAsFunction, complexLatex, coordName, digitDefinitionName, dimsToRaise, fitRotation, functionDefinitionName, latexName, missingParams, pairs, plainNumber, prettyName, resizeRotation, resizeSpace, rotDims, sequenceDefinitionName, systemNames, sequenceInitialLatex, inListOrder, sliderStep, sliderValue, snapToStep, statementName, stopValue, turned, TURN_PER_SECOND, repeatKey, waitsFor } from './lib/params'
  import { rewriteRow } from './lib/ellipsisRewrite'
  import { definedNames } from './lib/manyDefinitions'
  import { conditionRanges, derivativeOfCoordinateMessage, latexNameOf, rangeSlider, splitDefinitions, type RangeSlider } from './lib/abbrevRows'
  import { keepFieldFocus, setKeyboardDims, watchKeyboardOcclusion } from './lib/mathSetup'
  import { noteLayoutShift } from './lib/tapGuard'
  import { mayOpen, openDefinition, type Sheet } from './lib/views/definitionPairs'
  import SampleBrowser from './lib/SampleBrowser.svelte'
  import { SAMPLE_GROUPS, type Sample, type SampleItem, type SampleSlice, type SampleView, type IntegralViewSetting } from './lib/samples'
  import { clashNotice, nameClashes, savePendingSample, sliderKey, takePendingSample, type RowNames } from './lib/sampleClash'
  import RotationPanel from './lib/RotationPanel.svelte'
  import CoordPanel from './lib/CoordPanel.svelte'
  import { AUTO_COORD_NAMES, COORD_PRESETS, GREEK_NAMES, autoCoord, autoRadius, coordConstantName, metricRow, nonCoordUses, defaultAngleRange, effectiveRanges, engineName, linearCoordLabel, linearCoordRequest, mapCoordLabel, prettyCoordName, presetFollow, restoredMapCoord, savedMapRow, type AutoCoord } from './lib/coords'
  import { clipToDomain, coordStateOf, coordStatesOf, startPosition, surfaceDomain, surfaceFlip, surfaceOrder, withCoordState, withoutCoordState, type CoordPlane } from './lib/flatCoord'
  import SpacePanel from './lib/SpacePanel.svelte'
  import { MAX_HOLDS, staleError, writesName } from './lib/staleReply'
  import { SheetCheck } from './lib/sheetCheck'
  import { readersThrough } from './lib/readsThrough'
  import { computedDefinition } from './lib/exactRows'
  import { buildPlotRequest, perspectiveDistance, plotsWaiting, releasePlot, requestCap, requestCoordGrid, requestInsetShape, requestPoiOnly, requestSlicePane, requestSliceArea, restartWorkers, sendPlotRequest, workersBroken, requestSliceVolume, whenIdle, requestFlowStack, requestSurfaceShape, askView } from './lib/plotClient'
  import { distortionText, infoAt, readSurfaceInfo, surfaceMarks, surfaceNodes, surfaceShapeKey, unrollable, unrolledName, unrollScale, type SurfaceShapeData } from './lib/surfaceShape'
  import { tapPatch } from './lib/views/tapFlip'
  import { PICK_KEY_2D, PICK_KEY_3D, POI_CUT_NOTE, flatCoords, loadPickSetting, nearestSameKinds, overlapNote, partnerKind, pickNum, poiLabel, readPoiInfo, samePlane, type PoiPartnerInfo } from './lib/poiText'
  import { lastBreakdown, recordBreakdown } from './lib/timings'
  import { Budget } from './lib/budget'
  import type {
    ComplexMode,
    CoordSystem,
    IntegralViewInfo,
    CoordPreset,
    CutRequest,
    CutStyle,
    Domain,
    Folder,
    GridStyle,
    HeightColor,
    HiddenStyle,
    VolumeLook,
    MeshData,
    OdeBasin,
    OdeSection,
    OdeSectionRequest,
    ParamRanges,
    ParamValue,
    PlotItem,
    PlotRequest,
    PlotResponse,
    PoiPartner,
    RotationGroup,
    SliderStyle,
    Space,
    RenderMode,
    FieldOptions,
  FtleOptions,
    MultiplicityOptions,
    RelationCounts,
    RelationOptions,
    RelationView,
} from './lib/types'
  import { validRange } from './lib/valueColor'
  import { axiomNames, declaredMap, mapRules } from './lib/axiomRows'
  import { operationAxiomNames } from './lib/operationAxioms'
  import { asEquality, headName, isPlainNumberRow, leftName, restatedDefinition } from './lib/repeatedValue'
  import { valueTableRows } from './lib/valueTables'
  import { setTableNames } from './lib/setTables'
  import { cliffordNames, cliffordRules, UNITS_RULE } from './lib/cliffordRows'
  import { productNames, productRules } from './lib/productRows'
  import { DUAL_RULE, dualNames, exteriorContext, exteriorNames, usesDual } from './lib/exteriorRows'
  import { givesMoment, lawNames } from './lib/lawRows'
  import { dependentParamNames, letterValueName, mayDefineName, valueDefinitionNames } from './lib/valueDefs'
  import { savedMultiplicity } from './lib/multiplicityText'
  import { savedRelation, usesAsRelation } from './lib/relationText'
  import { blendOf, DEFAULT_HIDDEN, GLOBAL_GROUP, hiddenOf, volumeLookOf, VOLUME_LOOKS, HIDDEN_MODE_ORDER, OWN_GROUP, curvatureFlag, type CurvatureMode, type DrawMode, type FractalOptions, type FractalZoom, drawModeFlags, PLOT_DIRECTIONAL, PLOT_NO_REFINE, PLOT_POI, PLOT_PREVIEW, PLOT_SEQUENCE_TABLE, PLOT_THOROUGH, PLOT_TOPOLOGY, PLOT_VALUE_COLOR, PLOT_LOCUS_EQUATION, PLOT_RIEMANN, PLOT_DIMENSION, RIEMANN_SHEETS_DEFAULT, RIEMANN_SHEETS_MAX } from './lib/types'
  import { initialTheta, sectionCurve, sectionPlane, tangentSegments, wrapAngle } from './lib/directionalLesson'
  import { Viewer, type ComplexMarks, type PickResult } from './lib/Viewer'
  import { FlatCompute, marginResolution, planeDomain, view2dRecompute, type Rect, type ViewItem } from './lib/flatView'
  import { bounceStep, cycle, cycleDomain, flatRequestSpace, planeOf, planeRange, playStep, positionOf, positionsOf, uncycle, type FlatPlane } from './lib/flatSlice'
  import { anyLog, LINEAR, logDomain, positiveRange, sameLog, savedLog, toLog, type LogAxes } from './lib/logAxes'
  import { domainWithView, fitAspect, niceAspect, sameView2d, savedAspect, savedView2d, screenAxes, view2dOf, viewText, type View2d } from './lib/view2dSave'
  import FlatSliceBar from './lib/FlatSliceBar.svelte'
  import { nextStage, readSliceArea, sliceAreaKey, type SliceAreaData } from './lib/sliceArea'
  import { INSET_MARGIN, INSET_SHAPE_BUDGET_MS, insetKey, insetRequest, insetSize } from './lib/sliceInset'
  import { JULIA_MARGIN, JULIA_START_C, juliaSize } from './lib/juliaWindow'
  import { boundNames, movable, paneArrowCount, paneBox, paneClosed, paneHost, paneKind, paneLabel, paneLabelNames, panePending, panePressAction, paneReady, paneRangeFilled, paneRangeOf, paneResolution, paneSettingsRow, placeOf, placeWhy, planeAxisNames, savedPane, savedPlace, type PaneFieldsView, type PanePlaceView, type PaneRange } from './lib/paramPane'
  import { paneNameTop } from './lib/paramPane'
  import { imageRow, IMAGE_ON } from './lib/imagePane'
  import ImagePaneLayer from './lib/views/ImagePaneLayer.svelte'
  import SpherePane from './lib/views/SpherePane.svelte'
  import { NORMALS, slideValue, sphereBox, sphereRow } from './lib/views/sphere'
  import { STATEMENT_KIND } from './lib/views/evidenceRow'
  import { figurelessKind } from './lib/views/premiseWords'
  import TripleSlices from './lib/views/TripleSlices.svelte'
  import SightCard from './lib/views/SightCard.svelte'
  import SightMasks from './lib/views/SightMasks.svelte'
  import { hasSight, RAY_AT, rayFrom, rayOf, rayPatch, SIGHT, sightOf } from './lib/sight'
  import { crossWrites, slicedRows, TRIPLE_AT, TRIPLE_ON, type P3 } from './lib/tripleSlices'
  import { deFitDomain, HOME_DOMAIN } from './lib/deFit'
  import { nextVolumeStage, volumeBoxOk, volumeBytes, volumeKey, volumeRequest, VOLUME_MIN_MS, type SliceVolumeData } from './lib/sliceVolume'
  import { flowStackKey, flowStackRequest, mergeStack, newSlices, nextFlowStage, stackPositions, type FlowStackData } from './lib/flowStack'
  import { BANDS_MAX, BANDS_MIN } from './lib/bands'
  import { savedColors, type ValueColors } from './lib/valueRamp'
  import { readText, type DrawnScale } from './lib/valueScale'
  import { placeFlat, savedValueKind, stretchMax, valueKindOf } from './lib/flatten'
  import { isGraphSurface, liftBase } from './lib/lift'
  import ComplexCard from './lib/ComplexCard.svelte'
  import ComplexMore from './lib/ComplexMore.svelte'
  import { newMore } from './lib/complexMore'
  import MultiCard from './lib/MultiCard.svelte'
  import LineImageCard from './lib/LineImageCard.svelte'
  import { savedLines, type Point as LinePoint, type Stroke } from './lib/lineImage'
  import { joinValues, lineMapOf, type LineMap } from './lib/lineImageSource'
  import { firstPoint, pointText, valueAsk } from './lib/multiPoint'
  import BranchCard from './lib/BranchCard.svelte'
  import PreimageCard from './lib/PreimageCard.svelte'
  import { apart, branchLines, Follower, moveProbe, preimageText, readoutTail, restartTrail, trailPoints, type Followed, type Preimage } from './lib/complexBranch'
  import ShadowCard from './lib/ShadowCard.svelte'
  import { SHADE, closedShell, nowCutRequest, shellKey, shellRequest, spanRanges, sweptRequest, type Span } from './lib/rangeShell'
  import { complexLetters } from './lib/hiddenSets'
  import { advance, rateKey, savedRates } from './lib/rotationPlay'
  import { conditionsOf, type Condition } from './lib/shadowConditions'
  import { savedShadow, type ShadowState } from './lib/shadowState'
  import { savedSliceRange, SLICE_RANGE, sliceRangeError, type SliceEndsHost } from './lib/sliceRange'
  import {
    chooseView, complexSourceOf, compress, compressedText, declaresComplex, expandedTick, readoutText, restoreMagnitudes, roundTo, savedComplexRow,
    sectionOf, sectionPoint, sizeText, switchComplex, viewOf, type ComplexRow, type Point,
  } from './lib/complexRow'
  import { levelsFrom, multiPlot, multiSourceOf, newMultiRow, paintFrom, paintPoints, samplePoints, savedMultiRow, type MultiChoice, type MultiSource, type MultiView } from './lib/multiRow'
  import type { IntegralSection, IntegralValueKind } from './lib/latex'
  import { sectionXs } from './lib/sectionGraph'
  import { STORY_STAGE_NAMES, storyState, type StoryKind, type StoryState } from './lib/integralStory'
  import { digitsFor, freeListName, pointsToLatex, replaceEpicycleCurve, simplify as simplifyFreehand } from './lib/freehand'
  import { motionModeOf, type MotionMode } from './lib/motionQuality'
  import { exactOdeSource, fieldsFromRow, givenConditions, looseCondition, NEXT_ROW, odeConditions, rowWithInit, rowWithStart, solutionUses, type GivenConditions } from './lib/odeConditions'
  import { baseOf, loneStates, plainStates, odeTakenNames, odeLine, writtenStates } from './lib/odeSystems'
  import { isVectorKind, laterEquations, vectorRowStates, vectorStates, vectorTaken } from './lib/vectorOde'
  import { countedKind, curveSizeText, pointCount, pointKind, setKind } from './lib/dotRuns'
  import { isSetRow } from './lib/setText'
  import NoteItem from './lib/NoteItem.svelte'
  import { fitsNow, sampleBox, type Box, type Screen } from './lib/sampleRange'
  import { sampleNotes } from './lib/samples/notes'
  import { MAX_COMBOS, usedSamples } from './lib/hiddenSets'
  import NdMode from './lib/NdMode.svelte'
  import CompareBar from './lib/CompareBar.svelte'
  import { images, PoseMemory, rightFrom, rightPerspective, rightView, savedCompare, shownWith, swapPair, swapped, type CompareView } from './lib/compareView'
  import NdTour from './lib/NdTour.svelte'
  import { bodyView } from './lib/complexBody'
  import { worldPoints } from './lib/ndSamples'
  import NdSix from './lib/NdSix.svelte'
  import { NARROW_SIX } from './lib/ndSix'
  import { DEPTH_4D, strengthOf, enter, observed, observedAxes, parseView, lensMatrix, type NdView } from './lib/ndView'
  import { activeAxes, axisName, cubeLines, equalTurn, isMany, manySettings, wideAxes, wideLens, wideWorld, type ManyAxes } from './lib/manyAxes'
  import { boxLines, equalAxes, lensDistance, ndFrame, type NdLens } from './lib/ndFrame'
  import { regionBounds, regionLines, screenText } from './lib/regionFrame'
  import RegionPanel from './lib/RegionPanel.svelte'
  import { BOX_REGION, regionEnds, regionRow, regionText, savedRegion, type RegionSpec } from './lib/regionShape'
  import { placeInWorld, placement, type Box3 } from './lib/ndPlace'
  import { placeCap } from './lib/regionCap'
  import type { CapData } from './lib/types'
  import { ownSpace, search as searchOrigins, sectionOf as sectionOfOrigin, tell as tellOrigins, worldOf, type NdOrigins, type Told } from './lib/ndFiber'
  import OriginList from './lib/OriginList.svelte'
  import { secondLens, stageLines, stagesOf } from './lib/ndStages'
  import { isMixed, type DepthMix } from './lib/ndMix'
  import { DRAG_SLOP, dropPosition, folderSpan, orderOf, placeBlock, placeItem, restoreOrder, sameOrder, stepFolder, stepItem, type DropRow, type Order } from './lib/reorder'

  const PALETTE = ['#2d70b3', '#c74440', '#388c46', '#6042a6', '#fa7e19', '#1a9ea0']

  let nextId = 1
  /** 新しい式。latex は数式入力欄の書き方（LaTeX） */
  function newItem(latex: string, options: Partial<PlotItem> = {}): PlotItem {
    const id = nextId++
    return {
      id,
      latex,
      color: PALETTE[(id - 1) % PALETTE.length],
      visible: true,
      opacity: 1,
      grid: { enabled: true, x: 1, y: 1, z: 0, u: 24, v: 24, w: 24, width: 1 },
      lineWidth: 3,
      showSettings: false,
      vertical: true,
      ranges: { t: ['0', '2\\pi'], u: ['0', '2\\pi'], v: ['0', '2\\pi'] },
      params: [],
      paramSpan: { u: 2 * Math.PI, v: 2 * Math.PI },
      slider: { min: -10, max: 10, complex: false, stack: false },
      usedParams: [],
      ...options,
    }
  }

  /** 文章だけの行（メモ）の設定。何も描かないので、表示は切っておく（まとめて表示・計算し直しの相手にならない） */
  const noteRow = (note: string): Partial<PlotItem> => ({ note, latex: '', visible: false })

  /** 操作で足した行（打った行と同じ。数の集合だけの行なら、集合の絵の印を付ける。文書 26 の SN5a） */
  const typedItem = (latex: string, options: Partial<PlotItem> = {}): PlotItem => newItem(latex, { view: withLineMark(undefined, '', latex), ...options })

  // ---- 画面の状態 ----
  let items = $state<PlotItem[]>([])
  // 末尾の入力欄は、入力されるまでは保存・描画する式に含めない。
  let draftItem = $state(newItem(''))
  let domain = $state<Domain>({ xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 })
  let resolution = $state(150)
  let implicitResolution = $state(80)
  /** 陰関数で、格子より小さい図形を念入りに探す（⚙ の設定。遅くなる） */
  let findSmall = $state(false)
  let domainError = $state('')
  /**
   * 数だけの欄に書いた式（文書 20 の PF0。鍵 → LaTeX。'domain.xmin' → '-a' など）。保存する（D6）。
   * 値は今の所（domain など）に入れるので、計算エンジンには今までどおり数を送る（D2）
   */
  let fieldExprs = $state<FieldExprs>({})
  /** 欄の式を計算した結果（値と使った名前・誤り。保存しない） */
  let fieldState = $state<Record<string, FieldState>>({})
  /** 表示範囲を式で決めた組が入れられない理由（最小 ≥ 最大・10³⁸。D5。前の組のまま） */
  let domainExprNote = $state('')
  /** evalFieldKeys の 1 回の [欄の数, 計算の ms, 値を入れるまでの ms]（最後の 200 回。?framestats の __view2d で読む。PF0 の測り） */
  const fieldTimes: [number, number, number][] = []
  /** 遠近感（0: 平行投影 〜 100: 強い透視投影） */
  let perspective = $state(41)
  /** 2D 表示（縦の座標を 0 にして、横・奥の平面に描く） */
  let flat = $state(false)
  /** 4D 以上の空間から見る（lib/ndView.ts）。無ければ今までの 3D。式の空間（space）は書き換えない */
  let ndView = $state<NdView | undefined>()
  /** 計測: 遠近感を全部外して見る（隠れた座標は落とすだけ・画面は平行投影）。元の強さ・見方・式で決めた欄は書き換えない */
  let measuring = $state(false)
  /** ［計測］を押し続けている間だけ、反対の見方を覗く（保存・元に戻すには入れない） */
  let peeking = $state(false)
  const measured = $derived(measuring !== peeking)
  /** 3D → 画面の遠近感（2D と計測では平行投影） */
  const cameraStrength = () => (flat || measured ? 0 : perspective / 100)
  /** 4D 以上の見方。計測の間は、隠れた座標を落とすだけ */
  const seenNd = $derived(measured && ndView ? { ...ndView, look: 'keep' as const } : ndView)
  /** 3D のまま見るときの「4次元の遠近感」 */
  const hiddenDepth = () => (measured ? 0 : space.perspective)
  function setMeasuring(on: boolean, peek = false) {
    const was = measured
    if (peek) peeking = on
    else {
      peeking = false
      measuring = on
    }
    if (measured === was) return
    viewer?.setPerspective(cameraStrength())
    if (flat) return
    if (ndView) redrawWorld()
    else if (space.dims > 3 && space.perspective > 0) replotAll(0)
  }
  /** 2 つの見方を並べて比べる（lib/compareView.ts）。無ければ 1 枚の図 */
  let compare = $state.raw<CompareView | undefined>()
  /** 前に 4D 以上で見ていたときの選び（座標を保つか・透視か） */
  let lastNd: NdView | undefined
  /** 例が決めた見方（now）と、その前の見方。手で変えていなければ、次の例を開くときに前へ戻す */
  let sampleNd: { now: NdView; before: NdView | undefined; last: NdView | undefined } | undefined
  /** 世界の向きを巡る欄（NdTour.svelte）を開いている・動いている */
  let ndTourOpen = $state(false)
  let ndTouring = false
  /** 超立方体を 6 つの向きで比べる札を開いている（保存しない） */
  let ndSix = $state(false)
  /** 2D 表示の描き方: true なら切り口（縦の座標 = 0 の平面との交わりの線）、false なら投影（真上から押しつぶした形） */
  let flatSlice = $state(false)
  /** 立体の切り口 */
  let cut = $state<CutStyle>({ enabled: false, axis: 0, pos: 0, flip: false })
  /** 計算担当・描画に渡す切り口の指定 */
  function cutRequest(): CutRequest {
    return cut.enabled && !flat ? { axis: cut.axis, pos: cut.pos, keepBelow: !cut.flip } : null
  }
  /** マウスの操作モード（A: 標準 / B: Google Earth に近い操作） */
  let controlMode = $state<'A' | 'B'>('A')
  $effect(() => {
    viewer?.setControlMode(controlMode)
  })
  /** 暗い配色にするか（最初は OS の設定に合わせる） */
  let dark = $state(window.matchMedia('(prefers-color-scheme: dark)').matches)

  // 配色を画面全体（CSS）と 3D 表示の両方に反映
  $effect(() => {
    document.documentElement.dataset.theme = dark ? 'dark' : 'light'
    viewer?.setDark(dark)
  })

  /** キャンバスの入れ物（main.viewer の中。スマホでは全画面。文書 24 の ML1） */
  let stageEl: HTMLElement
  let viewer = $state.raw<Viewer | null>(null)
  /** 図の所（main.viewer）の高さ（CSS px。小窓が右下に積めないときは左下に置く。文書 18 の PP1） */
  let viewerH = $state(0)
  let viewerW = $state(0)

  // ---- パラメータの平面の小窓（文書 18 の PP1。lib/paramPane.ts）: 2 つ目の Viewer と、行の振り分け ----
  /** 画面ごとの持ち物。本体の分は今の変数（viewer・flatCompute・viewRect・viewMoving）のままにし、小窓の分だけこの形で持つ */
  type ViewCtx = { viewer: Viewer; compute: FlatCompute; viewRect: Rect | null; moving: boolean; domainKey: string }
  /** 小窓（出ている間だけ） */
  let paneCtx = $state.raw<ViewCtx | null>(null)
  /** 行の出す場所: main は本体、pane は小窓、off は小窓ができるのを待っている行（まだ描かない。3D 表示・点の行が無い小窓） */
  type Place = 'main' | 'pane' | 'off'
  /** 行 id → 最後に頼んだ（描いている）場所。無ければ main */
  const placed = new Map<number, Place>()
  /**
   * 行 id の図を描いている Viewer（小窓の行なら小窓の Viewer。文書 18 の PP1）。行の id で Viewer の描き方を変える所（見た目・消す・形の変え方）は、
   * 本体の viewer を直に呼ばずにこれを通す（直に呼ぶと、小窓の行の絵が古いまま残る）。小窓が無ければ viewer と同じ。
   * 注目する点・取っ手・押した点の札・残像・隅の図は本体だけの機能なので、小窓の行では呼ばない（2.2）
   */
  function viewerFor(id: number): Viewer | null {
    return paneCtx && placed.get(id) === 'pane' ? paneCtx.viewer : viewer
  }

  // 視点を動かしている間の画質。端末（GPU）ごとに向きが違うので、共有リンクには入れず、このブラウザにだけ覚える。
  // 2026-12-08 に既定を「くっきり」（画面の解像度も図形も下げない）に変えたので、前の鍵（graphploter.motionMode。前の既定の「自動」が多い）は読まない
  const MOTION_KEY = 'graphploter.motionMode2'
  const MOTION_MODES: { mode: MotionMode; label: string; note: string }[] = [
    { mode: 'keep', label: 'くっきり', note: '画面の解像度も図形の細かさも下げない。遅いときだけ、光線で描く面の光線を減らす' },
    { mode: 'light', label: '軽さ優先', note: '遅いときは重い図形を粗くし、それでも遅ければ画面の解像度を下げる（下げても速くならなければ戻す）' },
    { mode: 'full', label: '常にそのまま', note: '何も下げない（重い式では動きがカクつく）' },
  ]
  function loadMotionMode(): MotionMode {
    try {
      return motionModeOf(localStorage.getItem(MOTION_KEY))
    } catch {
      // 保存できない環境（プライベートモードなど）では既定
      return 'keep'
    }
  }
  let motionMode = $state<MotionMode>(loadMotionMode())
  function setMotionMode(mode: MotionMode) {
    motionMode = mode
    viewer?.setMotionMode(mode)
    try {
      localStorage.setItem(MOTION_KEY, mode)
    } catch {
      // 覚えられなくても、この画面の間は効く
    }
  }

  /** グラフを描けない理由（WebGL を使えないブラウザ・設定など）。描けるなら空 */
  let viewerError = $state('')

  /**
   * 描画の代わり（何もしない）。WebGL を使えなくても、式の計算・値の表示・保存・共有リンクの読み込みは続ける（#118）。
   * App から呼ぶ Viewer のメソッドは、どれも描くだけか、無くても困らない値（小さな絵・GPU を使わない理由）を返すだけ
   */
  function noDrawViewer(): Viewer {
    const props: Record<PropertyKey, unknown> = {}
    return new Proxy(props, {
      get: (t, k) => (k in t ? t[k] : () => undefined),
      set: (t, k, v) => ((t[k] = v), true),
    }) as unknown as Viewer
  }

  onMount(() => {
    try {
      viewer = new Viewer(stageEl, () => narrow.matches)
    } catch (e) {
      console.error('グラフを描く準備（WebGL）に失敗しました', e)
      viewerError = e instanceof Error ? e.message : String(e)
      // 途中まで作った描画の部品は外す（Svelte の目印のコメントは残す）
      for (const c of [...stageEl.children]) c.remove()
      viewer = noDrawViewer()
    }
    viewer.onPick = handlePick
    viewer.onValueScale = tellScale
    viewer.holdRange = shapeChanging
    viewer.gpuParamsNow = () => gpuParamValues()
    viewer.onComplexPress = pressComplex
    viewer.onZoomPoint = (point) => {
      if (pointAdder) return addPointAt(pointAdder, point)
      const item = zoomPicker
      if (!item) return false
      zoomHere(item, undefined, point)
      return true
    }
    // フラクタルの札は、ずらす・拡大を始めたら消す（曲線の札は点に付いていく）
    viewer.onUserMove = () => {
      if (fractalPickAt) clearPick()
    }
    // 3D のフラクタルの押した点（文書 3 の I3）: 画面のスレッドの WASM で光線 1 本
    viewer.deRay = deRay
    viewer.onPoiHover = hoverLabel
    viewer.onJuliaC = (c) => (juliaHoverC = c)
    // 点の群を描けなかった（文書 3 の F5）: 点の数を前の値に戻して理由を出す
    viewer.onIterateFail = (id, reason, lost) => {
      const it = items.find((x) => x.id === id)
      // 文脈が失われたとき、点の数を変えたばかりの式だけ戻す（変えていない式は知らせだけ）
      if (it && lost && !iteratePrevGrid.has(id)) iterateNote(it, reason)
      else if (it) iterateFailed(it, reason)
    }
    // 点のドラッグ（文書 6 の N4）: 動かしている間は粗く描き、離したら細かく描き直す
    viewer.onDragHandle = dragHandle
    viewer.onDragState = (on) => {
      draggingHandle = on
      classDrag = null
      // 小窓の点の追従中に取っ手をつかんだら、固定にする（文書 18 の PP2。ドラッグで動かした所で止まる）
      if (on && paneFollow) {
        paneFollow = false
        paneStill()
      }
      if (!on) refine()
    }
    // 2D で画面を動かした・止めたとき: 計算する範囲を決め直す（文書 10 の VW2）
    viewer.onViewRect = onViewRect
    // 描画の土台（WebGL）が失われて戻ったとき: 光線の描き方などは作り直しが要るので、全部の式を描き直す
    // WebGL の文脈が失われた: 点の数を変えたばかりの IFS の行は、多すぎたかもしれないので前の数に戻す
    viewer.onContextLost = () => {
      for (const it of items) if (ifsPrevPoints.has(it.id) && (it.ifsPoints ?? 100_000) > (ifsPrevPoints.get(it.id) ?? 100_000)) ifsFailed(it, 'WebGL の文脈が失われました')
    }
    viewer.onContextRestored = () => {
      if (loaded) redrawAll(false)
    }
    // 深い拡大を GPU で描く進み具合（文書 3 の K3）: 画面の左下の枠に「深い拡大を計算中 37%」（1 % 刻みで変わったときだけ）
    viewer.onDeepProgress = (st) => {
      const next = st ? { pct: st.progress === null ? null : Math.floor(st.progress * 100), done: st.done, ms: st.ms, red: st.red, plain: st.plain } : null
      const p = deepProgress
      if (!next || !p || next.pct !== p.pct || next.done !== p.done || next.red !== p.red || next.plain !== p.plain) deepProgress = next
    }
    // 自動の判定で画素ごとの描き方をやめ、メッシュに回したとき（端末・測った速さ・打ち切り）: 式の ⚙ に理由を出す
    viewer.onGpuFallback = gpuFellBack
    viewer.setMotionMode(motionMode)
    if (BENCH) {
      // ベンチマーク: 保存した状態は読まず、自動保存もしない（loaded を false のままにする）
      viewer.setDark(dark)
      viewer.setPerspective(perspective / 100)
      startBench(viewer)
      return () => viewer?.dispose()
    }
    ;(async () => {
      // 共有リンクで開いたならその状態、そうでなければ最後に開いたグラフに戻す（どちらも無ければ新しいグラフ）
      blankState = snapshot()
      const init = await loadInitial()
      graphId = init.id
      knownRev = graphRev(graphId)
      const saved = init.state
      openSaved(saved)
      // 名前がぶつかるので新しいグラフで開いたサンプル（#280）: 読み込み直した後のこのグラフに足して、知らせる
      const pending = takePendingSample(sessionStorage, (label) => SAMPLE_GROUPS.flatMap((g) => g.samples).find((x) => x.label === label))
      if (pending) {
        takeRange()
        await addSample(pending.sample)
        showSampleNotice(clashNotice(pending.names))
      }
      startUndo()
    })()
    return () => {
      closePane()
      viewer?.dispose()
    }
  })

  // ---- 厳密値（計画 docs/plan-exact-core.md の EX5）----

  /** 厳密値を計算するか（標準はオン。端末ごとの好みなので、このブラウザにだけ覚える） */
  const EXACT_KEY = 'graphploter.exactValues'
  let exactValues = $state(
    (() => {
      try {
        return localStorage.getItem(EXACT_KEY) !== '0'
      } catch {
        return true
      }
    })(),
  )
  function setExactValues(on: boolean) {
    exactValues = on
    try {
      localStorage.setItem(EXACT_KEY, on ? '1' : '0')
    } catch {
      // 保存できない環境では、この画面の間だけ
    }
    for (const it of items) {
      it.exactKey = undefined
      if (!on) {
        it.exact = undefined
        // 厳密解で描いていた常微分方程式の行は、数値解に戻す（文書 8 の OD2）
        if (it.odePlot) {
          it.odePlot = undefined
          it.odeFade = false
          if (it.visible && it.latex.trim() !== '') schedule(it, 0)
        }
      }
      else if ((it.visible || valueOnlyRow(it)) && it.latex.trim() !== '') schedule(it, 0)
    }
  }
  const exactTimers = new Map<number, ReturnType<typeof setTimeout>>()
  /** 常微分方程式の解曲線を厳密解で描いた（計算エンジンの説明の言葉。文書 8 の OD2） */
  const EXACT_DRAWN = /厳密解で描いています）/

  /**
   * 行の厳密値を、止まってから 300 ms 後に別の Worker で計算する（スライダーを動かしている間は頼まない。計画の D6）。
   * 結果は item.exact（式の行の右下に出る）。式・定義・スライダーの値が変わらなければ頼み直さない
   */
  function scheduleExact(item: PlotItem, source: string, isDefinition: boolean) {
    clearTimeout(exactTimers.get(item.id))
    exactTimers.delete(item.id)
    // 複素数の図の行（complexRow.ts）は、f(x + iy) の式の形を出さない（値は押した点で出す）
    if (!exactValues || isDefinition || (item.complexZ && item.complexRow) || multiShown(item)) {
      item.exact = undefined
      item.exactKey = undefined
      return
    }
    const params = currentParams()
    const names = Object.keys(params)
    const values = names.flatMap((n) => [params[n].re, params[n].im])
    // 値の定義の行は、自分の定義があって初めて、定義と分かる
    const defs = [currentDefinitions(item), ...(computedDefinition(source) ? [source] : [])].filter(Boolean).join('\n')
    const written = writtenSliders()
    const key = JSON.stringify([source, defs, names, values, written])
    if (item.exactKey === key) return
    // 古い厳密値は、式が変わった時点で消す（違う式の厳密値を見せない）。計算中の前の頼みも、届いたら捨てる（▶ の間に遅れて届くと、前の値が残った）
    item.exact = undefined
    item.exactKey = undefined
    if (pointerOnControl) return
    exactTimers.set(
      item.id,
      setTimeout(async () => {
        exactTimers.delete(item.id)
        item.exactKey = key
        const slow = setTimeout(() => {
          // 座標の関係の図の行（x² + y² + z² = 1 など）は、厳密値が無いことが多い。出してから消すと、下の行が動く
          if (item.exactKey === key && !item.exact && shownAs(item.kind, item.params.length) === null) item.exact = { kind: 'computing' }
        }, 500)
        const state = await requestExact(item.id, { source, defs, names, values, written })
        clearTimeout(slow)
        if (item.exactKey !== key || !items.includes(item)) return
        // 見つからない結果は、元の問題の高い精度の数値（50 桁。文書 7 の D9）があるときだけ持つ（値の行の 3 段目に使う）
        item.exact = state && (state.kind !== 'notFound' || state.digits) ? state : undefined
        // 常微分方程式の特殊解が出たら、厳密解で描き直す（文書 8 の OD2。数値解から 300 ms で重ねて切り替える。D8）
        const odePlot = state?.kind === 'found' ? state.odePlot : undefined
        if ((odePlot ?? '') !== (item.odePlot ?? '')) {
          item.odePlot = odePlot
          item.odeFade = !!odePlot
          schedule(item, 0)
        }
      }, 300),
    )
  }

  // ---- 定理の相手側（文書 11 の BD7・D9）----
  /**
   * 式 id → 定理の相手側の積分（グリーン・ガウス・ストークス）とその値。own は式の最初の積分の値（差を出す）。
   * stale: スライダーを動かしている間・計算し直している間（薄く出す。止まってから計算する）
   */
  let partners = $state<Record<number, { name: string; latex: string; value?: number; own?: number; error?: string; stale: boolean }>>({})
  const partnerJobs = new Map<number, ReturnType<typeof setTimeout>>()

  /** 相手側の値の計算を予定し直す（行の値が出るたび。続けて出る間＝動かしている間は計算しない） */
  function updatePartner(item: PlotItem) {
    clearTimeout(partnerJobs.get(item.id))
    const p = isAux(item) || item.param ? null : theoremPartner(item.latex, regions)
    if (!p) {
      dropPartner(item)
      return
    }
    const old = partners[item.id]
    partners[item.id] = old && old.latex === p.latex ? { ...old, name: p.name, stale: true } : { name: p.name, latex: p.latex, stale: true }
    partnerJobs.set(
      item.id,
      setTimeout(() => {
        partnerJobs.delete(item.id)
        runPartner(item)
      }, 400),
    )
  }

  function dropPartner(item: PlotItem) {
    clearTimeout(partnerJobs.get(item.id))
    partnerJobs.delete(item.id)
    if (item.id in partners) delete partners[item.id]
  }

  /** 相手側の値と、式の最初の積分の値（行が積分だけなら行の値。そうでなければ最初の積分だけを計算する）を、今の値の道（evalValue）で */
  function runPartner(item: PlotItem) {
    const cur = partners[item.id]
    if (!cur || !items.includes(item)) return
    const retry = () => runPartner(item)
    const params = currentParams()
    const defs = currentDefinitions(item)
    // 相手側・最初の積分の値は重い（面積分・3 重積分）ので、値の Worker で（届いたら retry でもう一度呼ばれる）
    const r = evalValueOff(cur.latex, params, retry, defs, `partner:${item.id}`)
    if (r === null) return
    const targets = integralTargets(item.latex, regions)
    const label = targets[0]?.label
    const only = targets.length === 1 && label !== undefined && label.replace(/\s+/g, '') === item.latex.replace(/\s+/g, '')
    const v = item.value
    const rowValue = v && v.shape === 'scalar' && v.items[0]?.[0]?.im === 0 ? v.items[0][0].re : undefined
    let own: number | undefined
    // 隠した行（積分の図を出している間）は計算し直さないので、行の値は古いことがある。そのときは最初の積分を計算する
    if (only && rowValue !== undefined && item.visible && !item.stale) own = rowValue
    else if (label) {
      const o = evalValueOff(label, params, retry, defs, `partner-own:${item.id}`)
      if (o === null) return
      if ('value' in o) own = o.value
    }
    partners[item.id] = { ...cur, stale: false, value: 'value' in r ? r.value : undefined, error: 'error' in r ? r.error : undefined, own }
  }

  /** 定理の相手側の「行に追加」（D9）: 相手側の積分を、その行のすぐ下に足す */
  function addPartnerRow(item: PlotItem) {
    const p = partners[item.id]
    if (p) addExactRow(item, p.latex)
  }

  /** 厳密値の「行に追加」: 答えの式を、その行のすぐ下に新しい行として足す（計画の D2） */
  function addExactRow(item: PlotItem, latex: string, boolean?: boolean) {
    const k = items.indexOf(item) + 1
    // 論理式の形（文書 9 の BL2）は、回路の記法なら ⚙「ブール代数として読む」を入れた行として足す
    items.splice(k, 0, typedItem(latex, { folder: item.folder, boolean: boolean || undefined }))
    schedule(items[k], 0)
  }

  // ---- 点を押すと値が出る（学習用）・注目する点（文書 15）----

  /**
   * グラフを押したら値と注目する点を出すか。2D と 3D で別の設定（文書 15 の D3）: 2D は既定で入（マウスもタッチも。1 本指のドラッグは押したことにしない）、
   * 3D は既定で切（タッチで操作すると印が出て見づらい・全部の行の陽関数の点を描き直しのたびに求める）。
   * 端末ごとの好みなので、共有リンクには入れず、このブラウザにだけ覚える。前の 1 つの設定は、読んだら新しい 2 つのキーに移す（D19。poiText.ts）
   */
  const pickSetting = (() => {
    try {
      return loadPickSetting(localStorage)
    } catch {
      return { pick2d: true, pick3d: false }
    }
  })()
  let pick2d = $state(pickSetting.pick2d)
  let pick3d = $state(pickSetting.pick3d)
  /** 今の表示（2D か 3D か）で、押したら値を出すか */
  const pickOn = () => (flat ? pick2d : pick3d)
  function setPickSetting(dim: '2d' | '3d', on: boolean) {
    if (dim === '2d') pick2d = on
    else pick3d = on
    try {
      localStorage.setItem(dim === '2d' ? PICK_KEY_2D : PICK_KEY_3D, on ? '1' : '0')
    } catch {
      // 保存できない環境では、この画面の間だけ
    }
    if ((dim === '2d') !== flat) return // 今の表示でない方の設定
    if (!on) {
      clearPick()
      viewer?.clearPoi()
    }
    // 3D の注目する点（極値・零点）は、入のときだけ描き直しの頼みで求めるので、入にしたら計算し直す（2D は行を選んだときに頼む）
    else if (!flat) for (const it of items) if (it.visible && it.latex.trim() !== '') schedule(it, 0)
  }

  /** 印を出している（選んだ）式の id（無ければ null） */
  let pickedId: number | null = null
  /** 押した順の番号（古い計算の結果を捨てる） */
  let pickSeq = 0
  /** フラクタルの図（脱出時間・ニュートン法・収束・敷き詰め）を押して札を出した所（画面の座標）。視点を動かしたら・同じ所を押したら札を消す */
  let fractalPickAt: { id: number; x: number; y: number } | null = null
  /**
   * 押した点の札を出した行と、そのときの式・定義・使うパラメータの値の目印（#262）。目印の変わった描き直しが届いたら、
   * フラクタルの図は同じ点で数え直し（redo）、ほかは札を消す（押した注目する点なら、届いた点の同じ種類の一番近い点に出し直す）
   */
  let pickLabelFor: { id: number; key: string; redo?: () => void } | null = null
  /** 札の値が変わりうるものの目印（式・定義・その行が使うパラメータの値・脱出半径・媒介変数の範囲） */
  function pickKey(item: PlotItem, req: PlotRequest | undefined): string {
    if (!req) return ''
    const used: Record<string, ParamValue> = {}
    for (const n of item.usedParams) if (n in req.params) used[n] = req.params[n]
    return JSON.stringify([req.source, req.definitions, used, req.fractal ?? null, req.ranges])
  }
  /** 札を出した行の描き直しが届いた: 目印が変わっていれば数え直すか、札を消す（#262） */
  function pickLabelArrived(item: PlotItem, req: PlotRequest) {
    const p = pickLabelFor
    if (!p || p.id !== item.id || !viewer?.pickShown) return
    const key = pickKey(item, req)
    if (key === p.key) return
    p.key = key
    if (p.redo) return p.redo()
    pickLabelFor = null
    pickSeq++
    snapTo = null
    // 押した注目する点（極値・零点など）は、頼み直した点が届いたら同じ種類の一番近い点に札を出し直す（断面の位置を動かしたときと同じ）
    if (flat && pressedPoi && pressedPoi.id === item.id) poiSliceRepick = pressedPoi
    pressedPoi = null
    dropOrigins()
    viewer.showPick(null)
    if (flat && pickedId === item.id) viewer.selectRow(item.id)
  }
  /** 選んだ行の注目する点を、画面の中で上限（100 個。D13）で切った（札に「多すぎるので途中まで」。相手との交点を切ったときも） */
  let poiCut = false
  /** 選んだ行と相手の行の重なり（最後に届いた注目する点の付けたし。文書 15 の PI4・D14） */
  let poiPartnerInfo: PoiPartnerInfo[] = []

  /** 切り欠き・粒の図で押した点の値（その行の色の帯に印を出す。図を作り直したら消す） */
  let valueAt = $state<{ id: number; plot: number; value: number } | null>(null)
  function clearPick() {
    valueAt = null
    if (flat && pickedId !== null) viewer?.setPoi(pickedId, undefined)
    pickedId = null
    pickSeq++
    poiSeq++
    snapTo = null
    pressedPoi = null
    poiSliceHidden = false
    poiSliceRepick = null
    poiCut = false
    poiPartnerInfo = []
    fractalPickAt = null
    pickLabelFor = null
    dropOrigins()
    viewer?.showPick(null)
  }

  // ---- 2D: 選んだ行だけの注目する点（文書 15 の PI2・D11・2.4）----
  // 2D では描き直しの頼みに PLOT_POI を付けず、選んだ行だけを別の頼み（requestPoiOnly。図形は作らない）で求める。
  // 頼むのは (a) 行を選んだとき（曲線を押す・式の欄に入る）、(b) 画面が止まって計算する範囲 R が変わったとき（その行を描き直さないとき）、
  // (c) 選んだ行の細かい描き直しが届いたとき（式・パラメータ・定義が変わった・R が変わった）。動かしている間は頼まない。
  // 頼みは 1 つずつ。頼んでいる間にまた頼まれたら、届いた後に 1 回だけ頼み直す（古い結果は捨てる）

  /** 式ごとの、最後の描く依頼（注目する点の頼みに、式・パラメータ・定義などをそのまま使う） */
  const poiBase = new Map<number, PlotRequest>()
  /** 注目する点の頼みの番号（選びが変わったら増やして、届いた古い結果を捨てる） */
  let poiSeq = 0
  let poiBusy = false
  /** 動かしている間に頼もうとした（止まったら頼む） */
  let poiWaiting = false
  let poiAgain = false
  /** 注目する点の頼みの数（確かめる用。`?framestats` の window.__view2d）と、そのうち 2D の画面を動かしている間のもの */
  let poiRequestCount = 0
  let poiRequestMoving = 0
  /** 最後の注目する点の頼みに計算担当がかかった時間（ms。確かめる用） */
  let poiLastMs = 0
  /**
   * 選んでいない行の曲線を押したとき: 点が届いたら、押した所の 12 px 以内の注目する点へ札を寄せる（D11）。
   * 近くに点が無ければ、押した曲線の点の札を出し直す（届いた重なりで「式 3 と重なっている」を付ける。PI4）
   */
  let snapTo: { id: number; x: number; y: number; r: PickResult } | null = null
  /** 2D で縦の座標を使う行（札を (x, y, 0) に。D5）・2D で値の色に塗り分けた z = f(x, y) の行（札に z の値。D23） */
  const usesVertical = new Set<number>()
  const heatRows = new Set<number>()

  /**
   * 交点の相手の行（文書 15 の PI4・D12）: 見えている曲線の行のうち、選んだ行と同じ平面（表示中の軸・回転・断面・切り口の位置）のもの。
   * 式・座標系・媒介変数の範囲は、その行の最後の描く依頼のまま
   */
  function poiPartners(item: PlotItem, base: PlotRequest): PoiPartner[] {
    const out: PoiPartner[] = []
    for (const it of items) {
      if (it.id === item.id || !it.visible || it.param || it.error || isAux(it) || heatRows.has(it.id) || !partnerKind(it.info) || (placed.get(it.id) ?? 'main') !== 'main') continue
      const b = poiBase.get(it.id)
      if (!b || !b.flat || !samePlane(b, base)) continue
      out.push({ id: it.id, source: b.source, coord: b.coord, ranges: b.ranges })
    }
    return out
  }
  /** 相手の行の形の目印（式・座標系・範囲。座標系の作る範囲は画面で変わるので入れない）。変わったら頼み直す（PI4 の 6） */
  const partnerKey = (list: PoiPartner[]) => JSON.stringify(list.map((p) => [p.id, p.source, p.coord?.map ?? '', p.coord?.names ?? '', p.ranges]))
  /** 最後に頼んだ相手の行の目印 */
  let poiPartnerKey = ''
  let partnersTimer: ReturnType<typeof setTimeout> | null = null
  /**
   * 相手の行が変わったかもしれない（ほかの行の細かい描き直しが届いた・表示を切り替えた・消した）: 選んだ行の相手が変わっていれば、
   * 少し待って（続けて届く描き直しを 1 回にまとめて）選んだ行の注目する点を頼み直す（PI4 の 6）
   */
  function partnersChanged() {
    if (!flat || pickedId === null || partnersTimer !== null) return
    partnersTimer = setTimeout(() => {
      partnersTimer = null
      const it = items.find((x) => x.id === pickedId)
      const base = it && poiBase.get(it.id)
      if (!it || !base || viewMoving) return
      if (partnerKey(poiPartners(it, base)) !== poiPartnerKey) requestPoi(it)
    }, 40)
  }

  /** 選んだ行の注目する点を頼む（2D・設定が入・動かしていない・描く依頼があるときだけ） */
  function requestPoi(item: PlotItem) {
    if (!flat || !pickOn() || pickedId !== item.id || placed.get(item.id) === 'pane') return
    // 動かしている間は頼まず、止まったときに頼む（動かしている間に選んだとき。止まっても R が変わらなければ、ほかに頼む道が無い）
    if (viewMoving) {
      poiWaiting = true
      return
    }
    poiWaiting = false
    // 断面の位置を動かしている間・▶ の間は頼まない（点と札は隠してある。止まったら resumeSlicePoi が頼む。PI6・D6）
    if (flat && flatSlice && (poiSliceHidden || playingFlat) && isCoarse()) {
      poiSliceHidden = true
      return
    }
    const last = poiBase.get(item.id)
    if (!last || !item.visible || item.param || item.error) return
    // 切り口の位置は今の位置（縦の座標を使わない行は、位置を動かしても描き直さないので、最後の描く依頼の位置が古いことがある。PI6）
    const { flatPos: _oldPos, ...rest } = last
    const pos = flat && flatSlice ? currentFlatPos() : (last.flatPos ?? 0)
    const base: PlotRequest = pos !== 0 ? { ...rest, flatPos: pos } : rest
    if (poiBusy) {
      poiAgain = true
      return
    }
    const seq = ++poiSeq
    poiBusy = true
    poiRequestCount++
    if (viewMoving) poiRequestMoving++
    const v = viewRect
    const box = viewerDomain()
    const view: [number, number, number, number] = v ? [v.x0, v.x1, v.y0, v.y1] : [box.xmin, box.xmax, box.ymin, box.ymax]
    const R = VIEW2D && flatCompute.computed ? planeDomain(flatCompute.computed, domain) : domain
    const partners = poiPartners(item, base)
    poiPartnerKey = partnerKey(partners)
    requestPoiOnly(base, R, view, partners).then((res) => {
      poiBusy = false
      if (res.ok) poiLastMs = res.ms
      const again = poiAgain
      poiAgain = false
      if (!again && res.ok && seq === poiSeq && pickedId === item.id && flat && items.includes(item)) applyPoi(item, res.poi, res.info)
      if (again) {
        const it = items.find((x) => x.id === pickedId)
        if (it) requestPoi(it)
      }
    })
  }

  /** 届いた注目する点を出す。曲線を押して選んだ行なら、押した所の近くの点へ札を寄せる */
  function applyPoi(item: PlotItem, poi: Float64Array, info: Float64Array) {
    if (!viewer) return
    const inf = readPoiInfo(info)
    poiCut = inf.cut
    poiPartnerInfo = inf.partners
    viewer.selectRow(item.id)
    viewer.setPoi(item.id, poi)
    // 断面の位置を動かす前に押していた注目する点: 同じ種類の一番近い点に札を出し直す（PI6）
    poiSliceHidden = false
    const again = poiSliceRepick
    poiSliceRepick = null
    if (again && again.id === item.id) {
      const k = nearestSameKinds(poi, again.kinds, again.x, again.y)
      const r = k === null ? null : viewer.poiByIndex(k)
      if (r) handlePick(r)
    }
    const s = snapTo
    if (s && s.id === item.id) {
      snapTo = null
      const r = viewer.poiAt(s.x, s.y, 12)
      if (r) handlePick(r)
      else if (inf.partners.some((p) => p.overlap > 0)) handlePick(s.r)
    }
  }

  // ---- 2D の断面の注目する点（文書 15 の PI6・D6）----
  // 切り口の位置 c を動かしている間（スライダーのドラッグ・▶）は、選んだ行の注目する点と札を隠し、頼まない。
  // 止まったら 1 回だけ頼む（その行を描き直すなら、細かい描き直しが届いたときの (c) の 1 回。描き直さない行は resumeSlicePoi が直接）。
  // 押していた注目する点は、届いた後に同じ種類の一番近い点に札を出し直す

  /** 2D で押している注目する点（行・種類・平面の座標。押していなければ null） */
  let pressedPoi: { id: number; kinds: number[]; x: number; y: number } | null = null
  /** 断面の位置を動かして、選んだ行の注目する点を隠している（次の点が届くまで） */
  let poiSliceHidden = false
  /** 隠す前に押していた注目する点（届いた後に札を出し直す） */
  let poiSliceRepick: { id: number; kinds: number[]; x: number; y: number } | null = null

  /** 切り口の位置が変わった: 選んだ行の注目する点と札を隠し、頼んでいる途中の結果を捨てる */
  function hideSlicePoi() {
    if (pickedId === null || poiSliceHidden) return
    poiSliceHidden = true
    poiSliceRepick = pressedPoi && pressedPoi.id === pickedId ? pressedPoi : null
    pressedPoi = null
    poiSeq++
    snapTo = null
    poiWaiting = false
    viewer?.setPoi(pickedId, undefined)
    viewer?.showPick(null)
  }

  /**
   * 止まった（スライダーを離した・▶ を止めた・数の欄に書いた）: 隠した点を 1 回頼む。
   * 選んだ行をこれから描き直すなら、細かい描き直しが届いたときに頼む（2.4 の (c)。2 回頼まない）
   */
  function resumeSlicePoi() {
    if (!poiSliceHidden || pickedId === null || isCoarse()) return
    if (pendingPlot.has(pickedId) || running.has(pickedId)) return
    const it = items.find((x) => x.id === pickedId)
    if (it) requestPoi(it)
  }

  /** 行を選ぶ（2D）。選びが変わったら、前の行の点を消して、この行の点を頼む。変わったら true */
  function selectForPoi(item: PlotItem): boolean {
    if (pickedId === item.id) return false
    if (pickedId !== null) viewer?.setPoi(pickedId, undefined)
    pickedId = item.id
    pickSeq++
    poiSeq++
    snapTo = null
    poiCut = false
    poiPartnerInfo = []
    requestPoi(item)
    return true
  }

  /** 式の欄に入ったとき（D18）: 2D なら、その行を選んで注目する点を出す（札は出さない）。3D は今のまま */
  function focusRow(item: PlotItem) {
    // 小窓の行（文書 18 の PP1）は選ばない（注目する点は本体だけ）
    if (!flat || !pickOn() || !viewer || item.param || (placed.get(item.id) ?? 'main') !== 'main') return
    if (selectForPoi(item)) viewer.selectRow(item.id)
  }

  /**
   * 札の文（poiText.ts）。2D の座標の桁の幅は画面 V の幅。縦の座標を使う行は (x, y, 0)（D5）、
   * z = f(x, y) の 2D の塗り分けは、次の行に z の値（D23）
   */
  function pointLabel(item: PlotItem, pt: [number, number, number], kinds: number[] | undefined, zValue?: number, filled = true, partners: number[] = [], extra: string[] = []): string {
    const names = screenNames
    const v = flat ? viewRect : null
    const d = viewerDomain()
    const logs = logNow()
    // 対数の軸では、桁は点の大きさから
    const span = (k: 0 | 1, wide: number) => (logs[k] ? Math.abs(pt[k]) : wide)
    const spans = [span(0, v ? v.x1 - v.x0 : d.xmax - d.xmin), span(1, v ? v.y1 - v.y0 : d.ymax - d.ymin), d.zmax - d.zmin]
    // 2D の切り口（断面。D24・PI6）では、どの行も 3 つの座標: 画面に垂直な座標に切り口の位置 c を入れ、yz・zx 平面では巡回を戻して (x, y, z) の順に。
    // 投影では、縦の座標を使う行だけ 3 つ目に 0（D5）。z = f(x, y) の塗り分けは (x, y) と次の行に z の値（D23）
    const third = flat && !heatRows.has(item.id) && (flatSlice || usesVertical.has(item.id))
    let coords = flat
      ? flatCoords(pt[0], pt[1], third ? flatRequest().pos : null, planeOf(space), [spans[0], spans[1], spans[2]])
      : `(${[0, 1, 2].map((k) => pickNum(pt[k], spans[k])).join(', ')})`
    // 斜めの断面（SL10）: 面の上の点 (u, v) を元の座標に戻して (x, y, z) の順に
    if (flat && tiltActive() && !heatRows.has(item.id)) {
      const [th, ph] = currentTilt()
      const q = planeToSpace(tiltMatrix(th, ph), boxCenter(tiltBox()), pt[0], pt[1], currentFlatPos())
      coords = `(${uncycle(q.map((v, k) => pickNum(v, spans[k])) as [string, string, string], planeOf(space)).join(', ')})`
    }
    if (ndWorld) coords = `画面の ${coords}`
    const notes = zValue !== undefined && Number.isFinite(zValue) ? [`${prettyName(names[2])} = ${pickNum(zValue, spans[2])}`] : []
    // 2D で選んだ行の注目する点を上限で切ったとき（D13）
    notes.push(...extra)
    if (flat && kinds !== undefined && poiCut && pickedId === item.id) notes.push(POI_CUT_NOTE)
    const r = item.autoCoord ? 'r' : undefined
    // 交点の相手は、式の欄の左の番号で（PI4。消えた行は出さない）
    const crossWith = partners.map((id) => items.findIndex((it) => it.id === id) + 1).filter((n) => n > 0)
    return poiLabel(kinds ?? [], filled, coords, notes, { h: prettyName(names[0]), v: prettyName(names[flat ? 1 : 2]), r }, crossWith)
  }

  /** マウスで注目する点に乗ったときの薄い札（D17） */
  function hoverLabel(r: PickResult): string | null {
    const item = items.find((it) => it.id === r.id)
    if (!item || !pickOn()) return null
    return pointLabel(item, r.point, r.kinds ?? (r.poi === undefined ? [] : [r.poi]), flat && heatRows.has(item.id) ? r.point[2] : undefined, r.filled ?? true, r.partners)
  }

  /**
   * グラフを押したとき: 押した所の式の点に印を付け、座標を札に出す。
   * 陽関数の行（y = f(x)・z = f(x, y)）は、押した横・奥の座標で式の値を計算し直して、縦の座標を正確な値にする
   * （画面の線・三角形は折れ線なので、そのままでは少しずれる）。注目する点（極値・零点など）は計算エンジンが求めた正確な点。
   * 2D で選んでいない行を押したら、その行を選んで注目する点を頼み、届いたら押した所の近くの点へ札を寄せる（D11）
   */
  function handlePick(r: PickResult | null) {
    dropOrigins()
    valueAt = null
    if (r?.scene) return pickScene(r)
    if (r?.sight) {
      openSight(r.id, r.sight)
      if (r.value === undefined) return clearPick()
    }
    if (r?.value !== undefined && viewer) {
      const it = items.find((x) => x.id === r.id)
      if (!it) return clearPick()
      if (!pickMulti(r)) viewer.showPick(r.point, `値 ≈ ${readText(r.value)}\n(${r.point.map((v) => readText(Number(v.toPrecision(3)))).join(', ')})`, it.color, it.id, null)
      valueAt = { id: it.integralOf ?? it.id, plot: it.id, value: r.value }
      return
    }
    if (r && pickMulti(r)) return
    if (!pickOn()) {
      // 分野ごとの見方の札（下の pickScene）だけが出ている
      if (viewer?.pickShown) clearPick()
      return
    }
    if (!r) {
      clearPick()
      return
    }
    const item = items.find((it) => it.id === r.id)
    if (!item) {
      clearPick()
      return
    }
    const near = fractalPickAt
    fractalPickAt = null
    // 脱出時間の図（文書 3 の F2）の平面を押した: 座標と、その点の回数（基準の実装を 1 点だけ。画面のスレッドの WASM）
    if (r.fractal) {
      // ジュリア集合の小窓（文書 3 の F4）: マウスは押すたびに固定 ⇄ 追従、指は押した所に固定（ドラッグは固定した点の取っ手で）
      if (juliaItem?.id === item.id && !r.touch && item.fractal?.juliaC) {
        setJuliaC(item, undefined)
        clearPick()
        return
      }
      // 札の出ている所の近く（24 px 以内）をもう一度押したら、札を消す（フラクタルの図は面全体が式なので、ほかに消す所が無い）
      if (near && near.id === item.id && r.screen && viewer?.pickShown && Math.hypot(r.screen[0] - near.x, r.screen[1] - near.y) <= 24) {
        clearPick()
        return
      }
      if (juliaItem?.id === item.id) setJuliaC(item, [r.point[0], r.point[1]])
      let seq = ++pickSeq
      fractalPickAt = r.screen ? { id: item.id, x: r.screen[0], y: r.screen[1] } : null
      const pt: [number, number, number] = [...r.point]
      pressedPoi = null
      const df = deepFrame
      const show = (note: string) => viewer?.showPick(pt, df ? `${deepPointText(df, pt)}\n${note}` : pointLabel(item, pt, undefined, undefined, true, [], [note]), item.color, item.id, null)
      const run = () => {
        if (seq !== pickSeq) return
        const view = pickView(item, run)
        if (view === 'wait') return
        // ニュートン法の図（文書 3 の F3）: 着いた根と回数
        if (view && /^\s*@newton\b/.test(view.source)) {
          const w = newtonPick(view, pt[0], pt[1], run)
          if (w === null) return
          if (w === 'none') return show('収束先を計算できません')
          if (w.k < 0) return show(`${w.max} 回では根に収束しない`)
          const nu = Math.abs(w.nu - w.k) < 1e-9 ? '' : `（ν = ${w.nu.toFixed(2)}）`
          return show(`根 ${formatApprox(w.re, w.im, 6)} に ${w.k} 回で到達${nu}`)
        }
        // 敷き詰め（文書 3 の Y1）: 点を含む多角形の中心が、原点の多角形の中心からどれだけ離れているかと、三角形の偶奇
        if (view && /^\s*@tiling\b/.test(view.source)) {
          const w = tilingPick(view, pt[0], pt[1], item.hyperbolicModel === 'upper' ? 1 : 0, run)
          if (w === null) return
          if (w === 'none') return show('敷き詰めの値を計算できません')
          if (w.outside) return show('双曲平面の外')
          if (!w.done) return show(`${w.steps} 組の折り返しで基本の三角形に入らない（縁の近く。灰色の所）`)
          const what = w.g < 0 ? '双曲的な距離' : w.g > 0 ? '球の上の距離' : '距離'
          const layers = w.inradius > 0 ? `（内接円の直径の ${(w.dist / (2 * w.inradius)).toFixed(2)} 倍）` : ''
          return show(`多角形の中心まで、原点の多角形の中心から${what} ${w.dist.toFixed(4)}${layers}\n基本の三角形の偶奇: ${w.parity ? '奇' : '偶'}`)
        }
        // 収束の図（文書 3 の F6 の 3）: 着いた収束先（点か周期 p の軌道）と回数
        if (view && /^\s*@converge\b/.test(view.source)) {
          const w = convergePick(view, pt[0], pt[1], run)
          if (w === null) return
          if (w === 'none') return show('収束先を計算できません')
          if (w.k < 0) return show(`${w.max} 回では収束しない`)
          const nu = Math.abs(w.nu - w.k) < 1e-9 ? '' : `（ν = ${w.nu.toFixed(2)}）`
          const where = w.p > 1 ? `周期 ${w.p} の軌道（${formatApprox(w.re, w.im, 6)} を通る）` : `点 ${formatApprox(w.re, w.im, 6)}`
          return show(`${where} に ${w.k} 回で到達${nu}`)
        }
        // 深い拡大の間（文書 3 の K1）は、押した点を中心 + ずれの f64 の座標に直して数える（10⁻¹³ ほどより細かいと粗い）
        const ap = deepFrame ? deepAbs(deepFrame, [pt[0], pt[1]]) : [pt[0], pt[1]]
        const v = view ? escapePick(view, ap[0], ap[1], fractalRadius(item.fractal), run) : 'none'
        if (v === null) return
        if (v === 'none') return show('回数を計算できません')
        if (v.n < 0) return show(`脱出しない（${v.max} 回まで）`)
        show(Math.abs(v.nu - v.n) < 1e-9 ? `n = ${v.n}` : `n = ${v.n}（ν = ${v.nu.toFixed(2)}）`)
      }
      run()
      // パラメータ（c のスライダー・行の書き換え）・式が変わった描き直しが届いたら、同じ点で数え直す（#262）
      pickLabelFor = {
        id: item.id,
        key: pickKey(item, poiBase.get(item.id)),
        redo: () => {
          seq = ++pickSeq
          run()
        },
      }
      return
    }
    // 3D のフラクタル（文書 3 の I3）を押した: 当たった点と、光線の歩数（マンデルバルブはその点の脱出までの回数も）
    if (r.de) {
      pickSeq++
      pressedPoi = null
      const pt: [number, number, number] = [...r.point]
      const d = r.de
      const note = d.kind === 1 ? `${d.n} 回で脱出（N = ${d.max}）・光線 ${d.steps} 歩` : `光線 ${d.steps} 歩で当たった`
      viewer?.showPick(pt, pointLabel(item, pt, undefined, undefined, true, [], [note]), item.color, item.id, null)
      pickLabelFor = { id: item.id, key: pickKey(item, poiBase.get(item.id)) }
      return
    }
    // 選んだ行の曲線を押した: 重なっている相手（PI4・D14）の曲線が 2 px 以内なら「式 3 と重なっている」
    let overlapNotes: string[] = []
    if (flat) {
      if (selectForPoi(item)) {
        if (r.poi === undefined && r.screen) snapTo = { id: item.id, x: r.screen[0], y: r.screen[1], r }
      } else if (r.poi === undefined && r.screen && viewer) {
        const [sx, sy] = r.screen
        overlapNotes = poiPartnerInfo
          .filter((p) => p.overlap > 0 && viewer!.curveDistancePx(p.id, sx, sy) <= 2)
          .map((p) => items.findIndex((it) => it.id === p.id) + 1)
          .filter((n) => n > 0)
          .map(overlapNote)
      }
    } else pickedId = item.id
    const seq = ++pickSeq
    const pt: [number, number, number] = [...r.point]
    const heat = flat && heatRows.has(item.id)
    let zValue = heat && r.poi !== undefined ? pt[2] : undefined
    const kinds = r.poi === undefined ? undefined : (r.kinds ?? [r.poi])
    pressedPoi = flat && kinds !== undefined ? { id: item.id, kinds, x: pt[0], y: pt[1] } : null
    const show = () => viewer?.showPick(pt, pointLabel(item, pt, kinds, zValue, r.filled ?? true, r.partners, overlapNotes), item.color, item.id, r.poi === undefined ? null : (r.index ?? null))
    // 動かせない点（パラメータを 2 つ以上使う曲がった式）は、札に理由（文書 6 の D5）
    const fixed = viewer?.handlesOf(item.id).map(fixedNote).find((t) => t !== null)
    if (fixed) overlapNotes = [...overlapNotes, fixed]
    // 右の窓の写しを押したときは、元の点が分かってから左にも置く
    if (!r.right) show()
    pickLabelFor = { id: item.id, key: pickKey(item, poiBase.get(item.id)) }
    if (r.poi !== undefined) return
    // 陰関数・媒介変数の曲線と曲面・軌跡なら、式の上の正確な点に戻す（文書 6 の N4。画面のスレッドの WASM で 1 点だけ）。
    // 寄せた点が押した点から 3 画素より遠い（別の枝へ飛んだ）・戻せない式なら、下の陽関数の道へ
    // 斜めの断面（SL10）では、押した点を式の上へ戻さず、縦の座標も計算し直さない
    if (flat && tiltActive()) return
    if (ndWorld) return pickOrigins(item, seq, pt, show, (note) => (overlapNotes = [...overlapNotes, note]), r.right)
    const base = overlapNotes
    const onto = () => {
      if (seq !== pickSeq || !viewer) return
      const view = pickView(item, onto)
      if (view === 'wait') return
      const got = view && pickOnto(view, [r.point[0], r.point[1], flat ? 0 : r.point[2]], 3 * viewer.pixelSizeAt(r.point), onto)
      if (got === null && view) return
      if (got && got !== 'none') {
        pt[0] = got.point[0]
        pt[1] = got.point[1]
        pt[2] = flat ? r.point[2] : got.point[2]
        overlapNotes = [...base, ...got.vars.map(([n, v]) => `${prettyName(n)} = ${pickNum(v, 1)}`)]
        show()
        return
      }
      explicitPick(item, seq, pt, heat, show, (v) => (zValue = v))
    }
    onto()
  }

  /**
   * 分野ごとの見方の絵の、札の付いたかたまり・マスを押した（文書 25）: 札を出し、番号を書き込む設定があれば入れる。
   * 札は、「押したら値を出す」を切っていても 3D では出す（3D は既定で切。機能がたたける所にだけ付けた文なので）
   */
  function pickScene(r: PickResult) {
    const item = items.find((it) => it.id === r.id)
    clearPick()
    if (!item || !r.scene) return
    if (r.scene.set) setViewByHand(item, tapPatch(r.scene.set, item.view))
    if (!r.scene.text || (flat && !pickOn())) return
    viewer?.showPick([...r.point], r.scene.text, item.color, item.id, null)
    pickLabelFor = { id: item.id, key: pickKey(item, poiBase.get(item.id)) }
  }

  /** 押した点の縦の座標を、陽関数の行なら式から計算し直す（handlePick の後半。2D の z = f(x, y) の塗り分けは、押した所の z の値を札の次の行に） */
  function explicitPick(item: PlotItem, seq: number, pt: [number, number, number], heat: boolean, show: () => void, setZ: (v: number) => void) {
    const names = screenNames
    const m = /^\s*([a-z])\s*=(.*)$/s.exec(item.latex)
    if (!m || item.integralOf !== undefined || item.regionName !== undefined) return
    const lhs = m[1]
    const axis = names.indexOf(lhs)
    const rhs = m[2]
    const uses = (name: string) => new RegExp(`(^|[^a-zA-Z\\\\])${name}(?![a-zA-Z])`).test(rhs)
    if (axis < 0 || (flat && axis === 2 && !heat) || uses(lhs) || /,/.test(rhs.replace(/\\left\(.*?\\right\)/g, ''))) return
    // 2D の縦の座標を使う行（y = x^2 + z）は、縦の座標に切り口の位置を入れる（D5・SL2。投影なら 0）
    const others = flat ? [0, 1, 2].filter((k) => k !== axis && (k < 2 || uses(names[2]))) : [0, 1, 2].filter((k) => k !== axis)
    const at = `\\left.${rhs}\\right|_{${others.map((k) => `${names[k]}=${(flat && k === 2 ? flatRequest().pos : pt[k]).toFixed(12)}`).join(',')}}`
    const box = viewerDomain()
    const span = axis === 2 ? box.zmax - box.zmin : axis === 0 ? box.xmax - box.xmin : box.ymax - box.ymin
    const run = () => {
      if (seq !== pickSeq) return
      const v = evalValue(at, currentParams(), run, currentDefinitions(item))
      if (!v || !('value' in v)) return
      if (flat && axis === 2) setZ(v.value)
      else {
        // 押した点から遠すぎる値（式の読み違い）は使わない
        if (Math.abs(v.value - pt[axis]) > 0.08 * Math.max(span, 1e-9)) return
        pt[axis] = v.value
      }
      show()
    }
    run()
  }

  // ---- 点のドラッグ（文書 6 の N4・D5・D6）----
  // 動かせる点（取っ手）は計算エンジンが行ごとに返す（画面のスレッドの WASM。描き直しの結果が届くたびに求め直す）。
  // 動かすと、点 → スライダーの値（dragPoints.ts）に直して setParam に渡す（式の文字は変えない。2.5）。
  // 常微分方程式の初期値の欄が数だけなら、その欄を書き換える（D5 の (3)）

  /** 押した点・取っ手を計算するときの表示の設定（最後の描く依頼から）。範囲の式の計算が WASM の準備待ちなら 'wait'、使えなければ null */
  function pickView(item: PlotItem, onReady: () => void): PickView | 'wait' | null {
    const req = poiBase.get(item.id)
    if (!req || req.coord || req.complexCoords || item.boolean || isBooleanNotation(item.latex)) return null
    const params = currentParams()
    const defs = currentDefinitions(item)
    const ranges: Record<string, [number, number]> = {}
    for (const [k, r] of Object.entries(rangesOf(item))) {
      const b = evalBounds(r, params, onReady, defs)
      if (b === null) return 'wait'
      if ('min' in b) ranges[k] = [b.min, b.max]
    }
    const d = req.domain
    const sp = req.space
    return {
      source: req.source,
      defs,
      params,
      ranges,
      dims: sp.dims,
      axes: sp.axes,
      slice: sp.slice,
      rotation: sp.rotation,
      center: sp.center,
      perspective: sp.perspective,
      flat: req.flat,
      size: Math.hypot(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin),
    }
  }

  /** 動かせるスライダー（実数のスライダー。範囲で重ねるものは除く） */
  function dragSliders(): { name: string; min: number; max: number }[] {
    return items.filter((it) => it.param && !it.error && !it.slider.complex && (!it.slider.stack || it.slider.stackAt)).map((it) => ({ name: it.param!.name, min: it.slider.min, max: it.slider.max }))
  }

  /** 計算エンジンに取っ手を聞く行か（点の行・点の定義の行・軌跡の行。ほかの行は聞かない。座標の等式 y = f(x) には取っ手が無い: locus.rs の handles_of） */
  const HANDLE_ROW = /^\s*(@locus|@class|\(|(?![xyz]\s*=)[A-Za-z]\w*\s*=)/
  /** 軌跡の行（方程式を頼む行。文書 6 の L4） */
  const LOCUS_ROW = /^\s*@(locus|envelope)\s*\(/

  /** 行の取っ手を求め直して Viewer に置く（描き直しの結果が届いたとき） */
  function refreshHandles(item: PlotItem) {
    if (!viewer) return
    // 小窓の行（文書 18 の PP1）: 小窓の中の取っ手は、スライダーに書き戻す点（スライダー 2 つの平面の今の点）だけ。ほかは出さない（2.2）。本体に残った取っ手も消す
    if ((placed.get(item.id) ?? 'main') !== 'main') {
      viewer.setHandles(item.id, [])
      paneCtx?.viewer.setHandles(item.id, paneSceneHandles(item))
      notePaneHandles(item.id, [])
      return
    }
    const list: Handle[] = []
    const req = poiBase.get(item.id)
    // 商の類の行を貼った形で見ているとき（▶ のコマがある）は、行の座標 (0, b) が図の場所ではないので、取っ手を出さない（文書 27 の NQ3）
    // 類の点に自分の取っ手があるときも（NQ4）
    const glued = item.scene?.feature === 'quotient' && (!!item.scene.frames || item.scene.handles.length > 0)
    if (req && !item.param && !isAux(item) && !glued && HANDLE_ROW.test(req.source)) {
      const sliders = dragSliders()
      // 取っ手は、行の使うスライダーに書き戻す点。スライダーを使わない行（番号の付いた点が並ぶ一覧）では、画面のスレッドの計算エンジンに聞かない
      const view = sliders.some((s) => LOCUS_ROW.test(req.source) || item.usedParams.includes(s.name)) ? pickView(item, () => refreshHandles(item)) : null
      if (view === 'wait') return
      if (view) {
        const data = dragHandleData(view, sliders, () => refreshHandles(item))
        if (data === null) return
        list.push(...decodeHandles(data, sliders.map((s) => s.name)))
      }
    }
    // 常微分方程式の初期値（回していない・表示する軸を入れ替えていない画面だけ。欄の値がそのまま画面の座標）
    const plain = space.rotation.every((a) => a === 0)
    if (item.odeStates && plain) {
      const h = odeFieldHandle(item.odeStates, item.odeVar, odeFields(item)?.init ?? [], odeFields(item)?.t0, lastOdeT0.get(item.id) ?? 0, flat ? screenNames.slice(0, 2) : screenNames, flat)
      if (h) list.push(h)
    }
    // 複素数のスライダーそのものの点（行が `c` だけ）。複素平面の横・奥がそのまま実部・虚部の画面（回していない・軸を入れ替えていない）だけ
    // 分野ごとの見方の点（文書 25）: 行の中の数・⚙ の値・スライダーへ書き戻す。元の座標のままの画面（軸を入れ替えていない・回していない）だけ
    if (item.scene && !item.error && (flat ? pointsAddable && !tiltActive() : plain && space.axes.every((a, k) => a === k))) {
      // 商の類の点（文書 27 の NQ4）。貼る途中の形では、点が動いた先にあるので出さない
      const quotient = item.scene.feature === 'quotient'
      const names = quotient ? new Set(dragSliders().map((s) => s.name)) : null
      const whole = !item.scene.frames || (item.viewFrame ?? item.scene.frames.start) >= frameCount(item.scene) - 1
      for (const h of item.scene.handles) {
        if (names) {
          const c = classHandle(flat ? [h.at[0], h.at[1], 0] : [...h.at], h.write, names)
          if (c && (whole || (c.kind === 'class' && !c.glued))) list.push(c)
          continue
        }
        const write = flat ? [h.write[0], h.write[1], null] : [...h.write]
        if (write.some((w) => w !== null)) list.push({ kind: 'text', at: flat ? [h.at[0], h.at[1], 0] : [...h.at], write, within: h.within })
      }
    }
    const cs = req && !item.param && !isAux(item) ? items.find((it) => it.param && !it.error && it.slider.complex && !it.slider.stack && it.param.name === req.source.trim()) : undefined
    const cAt = complexPointAt.get(item.id)
    if (cs && cAt && space.axes.every((a, k) => a === k) && space.rotation.every((a) => a === 0)) list.push({ kind: 'complex', param: cs.param!.name, at: cAt })
    // ジュリア集合の小窓の固定した点 c（文書 3 の F4。ドラッグで動かす）
    const jc = juliaItem?.id === item.id ? item.fractal?.juliaC : undefined
    if (jc) list.push({ kind: 'julia', at: [jc[0], jc[1], 0] })
    // 複素数の行の、押した点と断面の線の両端（complexRow.ts）
    if (complexPicture?.id === item.id) list.push(...complexPicture.params, ...complexPicture.handles)
    if (shadePicture?.id === item.id && shadePicture.handle) list.push({ kind: 'probe', role: 'shadow', at: shadePicture.handle })
    viewer.setHandles(item.id, list)
    notePaneHandles(item.id, list)
  }

  /** 小窓の行の、つかめる点: 絵の点のうち、値の置き場がスライダーだけのもの（小窓だけの値は持たない。D3）。軸を入れ替えていない・回していない画面だけ */
  function paneSceneHandles(item: PlotItem): Handle[] {
    if (!item.scene || item.error || placed.get(item.id) !== 'pane' || !space.axes.every((a, k) => a === k) || space.rotation.some((a) => a !== 0)) return []
    return item.scene.handles.flatMap((h): Handle[] => {
      const write: typeof h.write = [h.write[0], h.write[1], null]
      return write.some((w) => w !== null) && write.every((w) => w === null || 'param' in w) ? [{ kind: 'text', at: [h.at[0], h.at[1], 0], write, within: h.within }] : []
    })
  }

  /** 常微分方程式を解いた初期時刻（最後の結果。初期時刻の欄が空のときの取っ手の位置） */
  const lastOdeT0 = new Map<number, number>()
  /** 複素平面の点の行の、描いた点の位置（最後の結果。複素数のスライダーの点の取っ手の位置） */
  const complexPointAt = new Map<number, Vec3>()

  /** 取っ手を動かしたとき: 点 → スライダー（欄）の値にして、今の入口から動かす */
  function dragHandle(id: number, k: number, p: Vec3, pixel: number, span: number, held: Handle, ray: { from: Vec3; dir: Vec3 } | null) {
    const item = items.find((it) => it.id === id)
    if (item && held.kind === 'class') return moveClass(item, held, p, ray)
    const h = viewerFor(id)?.handlesOf(id)[k]
    if (!item || !h) return
    if (h.kind === 'probe' && h.role === 'shadow') return dragShade(item, p, span)
    if (h.kind === 'probe') return dragComplex(item, h.role as 'probe' | 'p' | 'q', p, span)
    if (h.kind === 'julia') {
      // 押した点の札は、前に押した点のもの（c とずれるので消す）
      viewer?.showPick(null)
      setJuliaC(item, [p[0], p[1]])
      return
    }
    if (h.kind === 'complex') {
      const slider = items.find((it) => it.param?.name === h.param && !it.error)
      const v = slider && complexValueAt(p, sliderStep(slider.slider))
      if (slider && v && (v[0] !== slider.param!.re || v[1] !== slider.param!.im)) setParam(slider, v[0], v[1])
      return
    }
    moveHandleTo(item, h, p, pixel, span)
  }

  /** 取っ手 h を点 p へ動かす: 点 → スライダー（欄）の値にして、今の入口から動かす（刻み・条件で止める所も同じ）。点のドラッグと、小窓の点の追従（文書 18 の PP2）から */
  function moveHandleTo(item: PlotItem, h: Handle, p: Vec3, pixel: number, span: number) {
    if (h.kind === 'text') return moveSceneHandle(item, h, p, span)
    const now = Object.fromEntries(Object.entries(currentParams()).map(([n, v]) => [n, v.re]))
    const logs = logNow()
    // 対数の軸（文書 25 の FV23b）: 曲線に沿う点は画面で一番近い点を選び、欄の刻みは値の大きさから
    const bent = anyLog(logs) && h.kind === 'along'
    const v = bent ? valuesFor({ ...h, curve: logCurve(h.curve, logs) }, [...toLog(p, logs), 0], now, pixel) : valuesFor(h, p, now, pixel, spansAt(p, span))
    if (!v) return
    if (h.kind === 'field') {
      for (const [f, x] of Object.entries(v)) {
        const text = fieldText(x, spansAt(p, span)[Math.max(0, h.fields.indexOf(f))])
        if (f === 't0') setOdeStart(item, text)
        else setOdeInit(item, Number(f.slice(5)), text)
      }
      return
    }
    for (const [name, x] of Object.entries(v)) {
      const slider = items.find((it) => it.param?.name === name && !it.error)
      // 刻みにそろえて今の値と同じなら動かさない（小窓の点の追従は 1 コマごとに来るので、同じ値で頼み直さない）
      if (slider && Number.isFinite(x) && sliderValue(x, slider.slider) !== slider.param!.re) setParam(slider, x, 0)
    }
  }

  /** 欄に書く刻みの元（座標ごと）。対数の軸では、その点の値の大きさ */
  function spansAt(p: Vec3, span: number): number[] {
    const logs = logNow()
    return p.map((v, k) => (logs[k] && v > 0 ? v : span))
  }
  /** 曲線に沿う取っ手の曲線 [値, x, y, z, …] の点を、対数の軸の画面の座標に（0 以下は切れ目） */
  function logCurve(c: Float64Array, logs: LogAxes): Float64Array {
    const out = Float64Array.from(c)
    for (let i = 0; i + 3 < c.length; i += 4) [out[i + 1], out[i + 2]] = toLog([c[i + 1], c[i + 2]], logs)
    return out
  }

  /** 商の類の点をつまんでいる間の、つまみ始めのスライダーの値と、その点が手前に見えていたか（離すと null） */
  let classDrag: { start: number[]; seen?: number } | null = null
  /** 商の類の点を動かす（文書 27 の NQ4）: 平らな見方は動いた分を足し、貼った形は面の上の位置を元の値に戻す。辺を越えても・1 周しても値は続く */
  function moveClass(item: PlotItem, held: Extract<Handle, { kind: 'class' }>, p: Vec3, ray: { from: Vec3; dir: Vec3 } | null) {
    const view = pickView(item, () => {})
    if (!view || view === 'wait') return
    classDrag ??= { start: held.names.map((n) => (n === null ? 0 : (view.params[n]?.re ?? 0))) }
    const turning = held.glued && ray
    const v = quotientMove(view, held, { p: turning ? ray.from : p, dir: turning ? ray.dir : [0, 0, 0], held: held.at, ...classDrag })
    classDrag.seen = v?.['@seen']
    for (const [name, x] of Object.entries(v ?? {})) {
      const slider = items.find((it) => it.param?.name === name && !it.error)
      if (slider && Number.isFinite(x) && sliderValue(x, slider.slider) !== slider.param!.re) setParam(slider, x, 0)
    }
  }

  /** 欄に書いた式が名前 1 つで、それがスライダーなら、その行 */
  function fieldSlider(item: PlotItem, key: string): PlotItem | undefined {
    const name = item.fieldExprs?.[key]?.trim().replace(/^\\/, '')
    return name ? items.find((it) => it.param?.name === name && !it.error) : undefined
  }

  /** 分野ごとの見方の点を p へ（文書 25）: 座標ごとに、行の中の k 番目の数・⚙ の値・スライダーを書き換える（表示範囲の幅の 10⁻³ の刻みに丸める） */
  function moveSceneHandle(item: PlotItem, h: Extract<Handle, { kind: 'text' }>, p: Vec3, span: number) {
    let latex = item.latex
    const patch: ViewSettings = {}
    /** 書き換えるほかの行と、その新しい式 */
    const owners = new Map<PlotItem, string>()
    h.write.forEach((w, j) => {
      if (!w || !Number.isFinite(p[j])) return
      // 分割の点は隣の点を越えない（文書 28。丸めた後の数で見る）
      const v = withinRange(Number(fieldText(p[j], spansAt(p, span)[j])), h.within)
      if ('number' in w) latex = rewriteNumber(latex, w.number, v) ?? latex
      else if ('setting' in w) patch[w.setting] = v
      else if ('share' in w) {
        const share = { [w.share[0]]: shareOf(v, w.share[1], w.share[2]) }
        // 短冊の上の代表点は、代表点を決める行の割合を変える（文書 28）
        const owner = w.of === undefined ? item : items.find((it) => !it.error && defNameOf(it) === w.of)
        if (owner && owner !== item) setViewByHand(owner, share)
        else if (owner) Object.assign(patch, share)
      }
      // 外積の矢先（文書 40 の EA5）: ベクトルや行列を決めた、ほかの行の中の数に足す
      else if ('slide' in w && rowNumber(w.slide)) {
        const { name, k } = rowNumber(w.slide)!
        const owner = items.find((it) => !it.error && defNameOf(it) === name)
        const to = Number(fieldText(slideValue(w, h.at, p), Math.abs(w.range[1] - w.range[0])))
        const next = owner && rewriteNumber(owners.get(owner) ?? owner.latex, k, to)
        if (owner && next) owners.set(owner, next)
      }
      // 書いていない 1 の係数 u=3e_1+e_2 の e_2 も（文書 40 の EX7）
      else if ('slide' in w && rowBasis(w.slide)) {
        const { name, k } = rowBasis(w.slide)!
        const owner = name === '' ? item : items.find((it) => !it.error && defNameOf(it) === name)
        const to = Number(fieldText(slideValue(w, h.at, p), Math.abs(w.range[1] - w.range[0])))
        if (owner === item) latex = rewriteBasis(latex, k, to) ?? latex
        else if (owner) owners.set(owner, rewriteBasis(owners.get(owner) ?? owner.latex, k, to) ?? owners.get(owner) ?? owner.latex)
      }
      // 文の中の ε・δ がスライダーなら、つまんだ分をそのスライダーへ（文書 33 の TS2）
      else if ('slide' in w && w.slide.startsWith('param:')) {
        const slider = items.find((it) => it.param?.name === w.slide.slice(6) && !it.error)
        const to = slideValue(w, h.at, p)
        if (slider && sliderValue(to, slider.slider) !== slider.param!.re) setParam(slider, to, 0)
      }
      // 形式に入れたベクトルの成分（文書 39 の WF5）: 矢先の動いた分を、行の中の数に足す
      else if ('slide' in w && /^number:\d+$/.test(w.slide)) {
        const to = Number(fieldText(slideValue(w, h.at, p), Math.abs(w.range[1] - w.range[0])))
        latex = rewriteNumber(latex, Number(w.slide.slice(7)), to) ?? latex
      }
      // 定義の行の中の数 `number:F:2`（段の高さ・時間尺度の点。文書 41 の CG7。core/src/views/grips.rs）。名前が空ならこの行
      else if ('slide' in w && w.slide.startsWith('number:')) {
        const [, name, k] = /^number:(.*):(\d+)$/.exec(w.slide) ?? []
        const owner = name === '' ? item : items.find((it) => !it.error && defNameOf(it) === name)
        // 点の動く刻みを、数の刻みに直して丸める
        const step = Math.max(...w.slope.map(Math.abs), 1e-6)
        const next = owner && rewriteNumber(owner === item ? latex : owner.latex, Number(k), Number(fieldText(slideValue(w, h.at, p), spansAt(p, span)[j] * step)))
        if (!owner || !next) return
        if (owner === item) latex = next
        else if (next !== owner.latex) {
          setLatex(owner, next)
          schedule(owner, 0)
        }
      }
      // ⚙ の欄にスライダー 1 つを書いてあれば、そのスライダーを動かす（支える直線の傾き。文書 41 の CG7）
      else if ('slide' in w && fieldSlider(item, `view.${w.slide}`)) {
        const slider = fieldSlider(item, `view.${w.slide}`)!
        const to = slideValue(w, h.at, p)
        if (sliderValue(to, slider.slider) !== slider.param!.re) setParam(slider, to, 0)
      }
      // 曲面の上の点（文書 30 の DF6）: 点の動いた分を、媒介変数の値に直す
      else if ('slide' in w) patch[w.slide] = Number(fieldText(slideValue(w, h.at, p), Math.abs(w.range[1] - w.range[0])))
      else if ('param' in w) {
        const slider = items.find((it) => it.param?.name === w.param && !it.error)
        if (slider && sliderValue(v, slider.slider) !== slider.param!.re) setParam(slider, v, 0)
      }
    })
    if (Object.keys(patch).length > 0) setViewByHand(item, patch)
    for (const [owner, next] of owners) {
      if (next === owner.latex) continue
      setLatex(owner, next)
      schedule(owner, 0)
    }
    if (latex !== item.latex) {
      setLatex(item, latex)
      schedule(item, 0)
    }
  }

  // ---- 分野ごとの見方（文書 25）: ⚙ の値・▶ のコマ・式の下のボタン ----

  /**
   * ⚙ の値（item.view）を書き換える（undefined は既定に戻す）。計算エンジンに送る文が変わったら、この行と、この行を定義として使う行を
   * 計算し直す（画面だけの鍵 `panel.…` は計算し直さない）
   */
  function setView(item: PlotItem, patch: Record<string, number | string | boolean | undefined>) {
    const before = viewRequest(item.view, [])
    item.view = patchView(item.view, patch)
    if (ZEROS in patch) showZeroAxes(item)
    // 合成の表のマスを選んだら、▶ の途中のコマより、そのマス（文書 32 の BA7）
    // 輪をつかんで動かしたら、▶ の途中のコマより、つかんだ所（文書 39 の WF8）
    if (('rcX' in patch || 'extpick' in patch || 'loopx' in patch || 'loopy' in patch || 'loopr' in patch) && item.viewFrame !== undefined) {
      item.viewFrame = undefined
      viewerFor(item.id)?.setSceneFrame(item.id, null)
    }
    if (SIGHT in patch || (item.volumeLook === 'slices' && TRIPLE_AT.some((k) => k in patch))) restyle(item)
    if (viewRequest(item.view, []) === before) return
    schedule(item, 0)
    const name = defNameOf(item)
    if (name) defsChanged([name], item)
  }
  /**
   * 複素数の零点の集合の見せ方（lib/views/zerosRow.ts）を替えたら、要る座標（影なら Re z, Re w か Im z, Im w）を画面の軸に出す。
   * 前の軸は行に覚えておき、今までの見せ方に戻したら、軸も戻す
   */
  function showZeroAxes(item: PlotItem) {
    const kept = savedAxes(item.view?.[ZEROS_AXES], space.dims)
    const [mode, row] = [zeroView(item.view), zerosOf(item)]
    const next = mode && row ? zeroAxes(mode, row.count, kept ?? space.axes, flat) : kept
    item.view = patchView(item.view, { [ZEROS_AXES]: mode ? axesText(kept ?? space.axes) : undefined })
    if (next && next.some((a, k) => a !== space.axes[k])) setLayout({ ...space, axes: next })
  }
  /** 図の上・ボタンから ⚙ の値を書き換えた: 欄に式が書いてあれば外す（式の値ですぐ戻らないように） */
  function setViewByHand(item: PlotItem, patch: Record<string, number | string | boolean | undefined>) {
    for (const key of Object.keys(patch)) bindItemField(item, `view.${key}`, null)
    setView(item, patch)
  }

  /** ▶ のコマを選ぶ（図は、できてある絵の数を差し替えるだけ。計算し直さない） */
  function setViewFrame(item: PlotItem, k: number) {
    holdHeights()
    item.viewFrame = k
    viewerFor(item.id)?.setSceneFrame(item.id, k)
    // 商の行と類の行の貼る動きは一緒に進める（文書 27 の NQ2）
    if (item.scene?.feature !== 'quotient') return
    const same = new Set(sameQuotient(quotientRows(), item.id))
    const own = { ...framesOf(item), k }
    for (const it of items) {
      if (!same.has(it.id) || !it.scene?.frames) continue
      const j = joinedFrame(own, { ...framesOf(it), k: it.viewFrame ?? it.scene.frames.start })
      if (it.viewFrame === j) continue
      it.viewFrame = j
      viewerFor(it.id)?.setSceneFrame(it.id, j)
      if (it.scene.handles.length > 0) refreshHandles(it)
    }
    if (item.scene.handles.length > 0) refreshHandles(item)
  }

  const framesOf = (it: PlotItem) => ({ name: it.scene?.frames?.name ?? '', count: it.scene ? frameCount(it.scene) : 0, lead: it.scene?.lead ?? 0 })
  const quotientRows = () => items.filter((it) => !isAux(it) && !it.param).map((it) => ({ id: it.id, source: engineTextOf(it.latex), view: it.view?.view, visible: it.visible }))
  /** 類の行 [a]_{ℝ/ℤ} → 同じ図の商の行の見方（文書 27 の NQ2）。変わったら、その行を計算し直す */
  const quotientViews = $derived(followedViews(quotientRows()))
  let quotientSeen = new Map<number, string>()
  /** 分布の箱ひげなどを描く段の始まり（文書 30 の DF1。上の行の段の下に並べる）。変わったら、その行を計算し直す */
  const spreadLanes = $derived(laneStarts(items.filter((it) => !isAux(it) && !it.param).map((it) => ({ id: it.id, latex: it.latex, view: it.view }))))
  let lanesSeen = new Map<number, number>()
  $effect(() => {
    const [now, before] = [spreadLanes, lanesSeen]
    lanesSeen = now
    untrack(() => {
      for (const it of items) if (now.has(it.id) && before.has(it.id) && now.get(it.id) !== before.get(it.id)) schedule(it, 0)
    })
  })
  $effect(() => {
    const now = quotientViews
    const before = quotientSeen
    quotientSeen = now
    untrack(() => {
      for (const it of items) if (it.scene?.feature === 'quotient' && now.get(it.id) !== before.get(it.id)) schedule(it, 0)
    })
  })

  /** A = (0, 1) を、ほかの行で集合として使っていれば開区間と読む（文書 33 の TI1）。変わった行と、その名前を使う行を計算し直す */
  const changedPairs = $derived(pairReadings(items.filter((it) => !isAux(it) && !it.param)))
  $effect(() => {
    const changed = changedPairs
    if (changed.size === 0) return
    untrack(() => {
      for (const it of items) if (changed.has(it.id)) setView(it, { read: changed.get(it.id) })
    })
  })

  /** 点とも開区間とも読める族 I_n=(n,n^2) のうち、ほかの行（x∈I_2 など。定義でないので計算エンジンに届かない）が集合として使っているもの。変わったら、使う行を計算し直す */
  const usedFamilies = $derived(intervalFamilies(items.filter((it) => !isAux(it) && !it.param).map((it) => it.latex)).join(' '))
  let familiesSeen = ''
  $effect(() => {
    const [before, now] = [familiesSeen.split(' '), usedFamilies.split(' ')]
    familiesSeen = usedFamilies
    const changed = [...before.filter((f) => !now.includes(f)), ...now.filter((f) => !before.includes(f))].filter(Boolean)
    if (changed.length > 0) untrack(() => defsChanged(changed.map((f) => f[0])))
  })

  /**
   * 方程式の行の未知関数の名前（行の式が同じ間）。境界値問題になると計算エンジンは名前を返さない（初期値の欄を出さない）ので、
   * item.odeStates だけを見ると、別の行の条件が付く ⇄ 外れるを繰り返す
   */
  let odeKnown = $state.raw<Record<number, { latex: string; states: string[]; vector?: boolean }>>({})
  /**
   * 条件だけの行 y(0) = 2 を、常微分方程式の行の初期条件にする（文書 33 の TI7）。方程式の行の id → 条件。
   * 変わったら、方程式の行と条件の行を計算し直す
   */
  const ownStates = (it: PlotItem) => {
    if (odeLater.has(it.id)) return undefined
    const states = odeKnown[it.id]?.latex === it.latex ? odeKnown[it.id].states : (vectorStates(it.latex) ?? writtenStates(it.latex, it.odeStates) ?? plainStates(it.latex, sliderNames) ?? undefined)
    // ほかの行・スライダーが決めた名前は、未知関数ではない
    return states?.some((s) => odeTaken.has(baseOf(s))) && (loneStates(it.latex) ?? vectorStates(it.latex))?.[0] === states[0] ? undefined : states
  }
  /** 条件のあるベクトルの方程式より下の、同じ名前の導関数の行（解についての主張） */
  const odeLater = $derived(laterEquations(items.filter((it) => !isAux(it) && !it.param).map((it) => ({ id: it.id, latex: it.latex }))))
  const odeRows = $derived(items.filter((it) => !isAux(it) && !it.param).map((it) => ({ id: it.id, latex: it.latex, states: ownStates(it), vector: vectorStates(it.latex) !== null || (odeKnown[it.id]?.latex === it.latex && odeKnown[it.id]!.vector === true) })))
  /** ほかの行・スライダーが決めた名前（別々の行の連立の状態には使わない。odeSystems.ts） */
  const odeTaken = $derived(vectorTaken(items.filter((it) => !isAux(it) && !it.param).map((it) => ({ id: it.id, latex: it.latex })), odeTakenNames(items.filter((it) => !isAux(it)).map((it) => it.latex))))
  const odeGiven = $derived(givenConditions(odeRows, odeTaken))
  /** 解の値 y(2) を使う行 → その解を決める方程式の行（条件つき）。変わったら、使う行を計算し直す */
  const odeUses = $derived(solutionUses(odeRows, odeGiven, odeTaken))
  let odeUsesSeen = new Map<number, string>()
  $effect(() => {
    const [now, before] = [odeUses, odeUsesSeen]
    odeUsesSeen = now
    untrack(() => {
      for (const it of items) if (now.get(it.id) !== before.get(it.id)) schedule(it, 0)
    })
  })
  let odeGivenSeen = new Map<number, GivenConditions>()
  /** 初期値・初期時刻の欄に出す値。別の行の条件があれば、その値を重ねる（保存する欄は変えない。条件の行を消せば元の欄に戻る） */
  const odeFields = (item: PlotItem): PlotItem['ode'] => {
    const given = odeGiven.get(item.id)
    if (!given || !item.odeStates) return item.ode
    return fieldsFromRow(`${item.latex},\\ ${given.latex}`, writtenStates(item.latex, item.odeStates)!, item.ode) ?? item.ode
  }
  $effect(() => {
    const [now, before] = [odeGiven, odeGivenSeen]
    odeGivenSeen = now
    untrack(() => {
      const again = new Set<number>()
      for (const id of new Set([...now.keys(), ...before.keys()])) {
        const [a, b] = [now.get(id), before.get(id)]
        if (a?.latex === b?.latex && a?.rows.join() === b?.rows.join()) continue
        for (const k of [id, ...(a?.rows ?? []), ...(b?.rows ?? [])]) again.add(k)
      }
      for (const it of items) if (again.has(it.id)) schedule(it, 0)
    })
  })
  /** 条件だけの行が付いた方程式の行 */
  const odeOwner = (item: PlotItem) => {
    for (const [id, g] of odeGiven) if (g.rows.includes(item.id)) return items.find((it) => it.id === id)
    return undefined
  }

  /** 式の下のボタン（計算エンジンが絵に付けたもの） */
  function runSceneAction(item: PlotItem, a: SceneAction) {
    if ('set' in a) return setViewByHand(item, { [a.set[0]]: viewValue(a.set[1]) })
    if ('zoom' in a) return zoomToFigure(item, a.zoom)
    // 結果は画面の上の札で知らせる（行の中の文・ボタンの幅は変えない）
    if ('copy' in a) return void (navigator.clipboard?.writeText(a.copy) ?? Promise.reject()).then(() => showUndoNote('式をコピーしました'), () => showUndoNote('コピーできませんでした。ブラウザの設定で、このサイトのクリップボードの使用を許可してください'))
    if ('rows' in a) {
      // 性質の行のボタン（文書 35 の DT3）は一覧の終わりに足す: 押した行も、その下の行も動かない
      const k = item.scene?.feature === 'axioms' ? items.length : items.indexOf(item) + 1
      items.splice(k, 0, ...a.rows.map((latex) => typedItem(latex, { folder: item.folder })))
      for (const it of items.slice(k, k + a.rows.length)) schedule(it, 0)
      // 選んだ元の名前をスライダーにした: この行は、その範囲の条件になる（文書 28）
      if (item.scene?.feature === 'choice') schedule(item, 0)
      return
    }
    // 開集合の族の行に、足りない集合を足す（文書 42 の ST6）
    if ('member' in a) {
      const [name, member] = a.member
      const row = name === '' ? item : items.find((it) => it !== item && !isAux(it) && defNameOf(it) === name)
      const next = row && putMember(row.latex, member)
      if (!row || !next) return
      setLatex(row, next)
      schedule(row, 0)
      return
    }
    // 分割の点を足す・消す（文書 28）。行の形が合わなければ何もしない
    const latex = 'put' in a ? putItem(item.latex, ...a.put) : 'drop' in a ? dropItem(item.latex, a.drop) : 'number' in a ? rewriteNumber(item.latex, ...a.number) : 'append' in a ? item.latex + a.append : a.replace
    if (latex === null) return
    setLatex(item, latex)
    schedule(item, 0)
  }

  /** 「定義を開く」（文書 33 の TS7）に渡す、ほかの行の式と、使われている名前 */
  function definitionSheet(item: PlotItem): Sheet {
    const others = items.filter((it) => it !== item && !isAux(it))
    return { rows: others.map((it) => it.latex), taken: new Set(items.flatMap((it) => defNameOf(it) ?? it.param?.name ?? [])) }
  }

  /** 「定義を開く」「元に戻す」のボタンを出す行か（短い名前の命令があるか・今開いているか） */
  function hasDefinition(item: PlotItem): boolean {
    if (item.definition) return true
    if (item.param || item.boolean || !mayOpen(item.latex)) return false
    return openDefinition(item.latex, definitionSheet(item)) !== null
  }

  /** 「定義を開く」: 短い名前の命令を定義の式に書き替え、要る行をすぐ下に足す。もう一度押すと、式を戻し、足した行を消す */
  function toggleDefinition(item: PlotItem) {
    // 式の高さ・行の数が変わって、下の行が動く
    noteLayoutShift()
    const now = item.definition
    if (now && 'before' in now) {
      item.definition = undefined
      // 足した行のうち、書き換えていないものだけを消す
      for (const row of now.rows) {
        const it = items.find((i) => i.id === row.id)
        if (it && it.latex === row.latex) removeItem(it)
      }
      setLatex(item, now.before)
      schedule(item, 0)
      return
    }
    const got = openDefinition(item.latex, definitionSheet(item))
    if (got === null) return
    if ('problem' in got) {
      item.definition = { note: `開けません: ${got.problem}` }
      return
    }
    const before = item.latex
    const added = got.rows.map((latex) => typedItem(latex, { folder: item.folder }))
    items.splice(items.indexOf(item) + 1, 0, ...added)
    setLatex(item, got.latex)
    item.definition = { before, after: got.latex, rows: added.map(({ id, latex }) => ({ id, latex })), note: got.note }
    for (const it of items.filter((i) => added.some((a) => a.id === i.id))) schedule(it, 0)
    schedule(item, 0)
  }

  /** ⚙「∫ 積分を描く」の「この和を行にする」: 分割・代表点・リーマン和の 3 行を、この行の下に足す（文書 28 の 2.5） */
  function addRiemannRows(item: PlotItem) {
    const v = item.riemann && riemannDisplay(item.latex, item.riemann.method, item.riemann.n, item.integralTarget ?? 0, accumAt(item))
    const rows = v && !('error' in v) ? sumRows(v, item.riemann!.method, items.map((it) => defNameOf(it) ?? it.param?.name ?? '')) : null
    if (rows) insertSumRows(item, rows)
  }

  function insertSumRows(item: PlotItem, rows: SumRow[]) {
    const k = items.indexOf(item) + 1
    items.splice(k, 0, ...rows.map((r) => typedItem(r.latex, { folder: item.folder, ...(r.view ? { view: r.view } : {}), ...(r.hide ? { visible: false } : {}) })))
    for (const it of items.slice(k, k + rows.length)) schedule(it, 0)
  }

  /** 積分を和の行にしたときの知らせ（長方形で囲んだ・できない理由）。式を直したら消える */
  let sumNotes = $state<Record<number, { latex: string; text: string }>>({})

  /** ∬_D・∫_C・∬_S の行の「この和を行にする」: 分割・代表点・リーマン和の行を足す（文書 28 の RL9。行は計算エンジンが作る） */
  async function addRegionSum(item: PlotItem) {
    const base = poiBase.get(item.id)
    const latex = item.latex
    const taken = items.map((it) => defNameOf(it) ?? it.param?.name ?? '').filter((n) => n !== '')
    let text: string
    try {
      if (!base) throw new Error('まだ計算していません')
      const { rows, note } = engineRows((await askView(base, 'sumrows', `${item.integralTarget ?? 0};${taken.join(',')}`)).head)
      // 待つ間に式が変わった・行が消えたら、足さない
      if (item.latex !== latex || !items.includes(item)) return
      insertSumRows(item, rows)
      text = note
    } catch (e) {
      text = `行にできません: ${(e as Error).message}`
    }
    sumNotes[item.id] = { latex, text }
  }

  /** 「図に合わせて拡大」: 表示範囲を図の大きさにする。もう一度押すと、押す前の範囲に戻す（文書 27 の NQ3） */
  function zoomToFigure(item: PlotItem, [x, y, z, h]: [number, number, number, number]) {
    const back = item.zoomed?.back
    const kept = { info: item.info, note: item.near?.text ?? item.zoomed?.note }
    item.zoomed = back ? kept : { back: { ...domain }, ...kept }
    domain = back ?? { xmin: x - h, xmax: x + h, ymin: y - h, ymax: y + h, zmin: z - h, zmax: z + h }
    domainError = ''
    dropDomainExprs()
    savedView = undefined
    viewer?.setDomain(viewerDomain(), true)
    updateSpaceRangeErrors()
    replotAll(0)
  }

  // ---- 保存・共有 ----

  /** 保存した状態を読み込み終わったか（それまでは自動保存しない） */
  let loaded = $state(false)

  // ---- グラフの一覧（lib/library.ts。このブラウザに、グラフごとに保存する）----

  /** 開いているグラフの id と名前 */
  let graphId = $state('')
  let graphTitle = $state(UNTITLED)
  /** 何も書いていない最初の状態（「新しいグラフ」「最初の状態に戻す」に使う） */
  let blankState: SavedState | null = null
  /** 一覧の画面を開いているか・一覧の中身 */
  let graphsOpen = $state(false)
  let graphList = $state<GraphMeta[]>([])
  /** 定義の名前がぶつかるサンプルを新しいグラフで開いたときの知らせ（#280。閉じるか時間が経つまで） */
  let sampleNotice = $state('')
  let sampleNoticeTimer: ReturnType<typeof setTimeout> | undefined
  /** 最後の保存に失敗したか（容量がいっぱいなど） */
  let saveFailed = $state(false)
  /** 最後に小さな絵を撮った時刻 */
  let lastThumb = 0
  /** このタブが最後に開いた・保存したときの、グラフの版の番号（まだ一覧に無い新しいグラフなら null） */
  let knownRev: number | null = null
  /**
   * 別のタブでこのグラフが変わった（changed）・消された（deleted）。このタブでは上書きせず、どうするかを利用者が選ぶまで保存を止める（#138）
   */
  let conflict = $state<null | 'changed' | 'deleted'>(null)

  /** 別のタブで変わった・消されたかを調べる（そうなら conflict に入れて true） */
  function checkConflict(): boolean {
    if (conflict) return true
    if (!graphId) return false
    const rev = graphRev(graphId)
    if (rev === knownRev) return false
    conflict = rev === null ? 'deleted' : 'changed'
    return true
  }

  // 別のタブが保存・削除したら、すぐに知らせる（このタブで書き換え始める前に選べるように）
  window.addEventListener('storage', () => {
    if (loaded) checkConflict()
  })

  /** 「このタブの内容を別のグラフとして保存」: 新しい id で保存し直す（別のタブの内容はそのまま） */
  function saveConflictAsNew() {
    graphId = newId()
    graphTitle = `${graphTitle} のコピー`
    knownRev = null
    conflict = null
    unsaved = snapshot()
    flushSave()
  }

  /** 「あちらの内容を読み込む」: このタブの変更は捨てて、保存されている内容で開き直す */
  function loadConflictTheirs() {
    loaded = false
    unsaved = null
    clearTimeout(saveTimer)
    setCurrent(graphId)
    location.reload()
  }

  /** 「このタブの内容で作り直す」: 消されたグラフを、同じ id で保存し直す */
  function recreateDeleted() {
    knownRev = null
    conflict = null
    unsaved = snapshot()
    flushSave()
  }

  /** 「閉じる」: 消されたグラフは作り直さず、次のグラフ（無ければ新しいグラフ）を開く */
  function closeDeleted() {
    loaded = false
    unsaved = null
    clearTimeout(saveTimer)
    const next = lastGraphId()
    if (next) setCurrent(next)
    else markNew()
    location.reload()
  }

  $effect(() => {
    document.title = graphTitle && graphTitle !== UNTITLED ? `${graphTitle} – graphploter` : 'graphploter'
  })

  /** 今のグラフの小さな絵を撮って一覧に付ける */
  function takeThumb() {
    if (!graphId || !viewer) return
    const t = viewer.thumbnail()
    if (t) setThumb(graphId, t)
    lastThumb = Date.now()
  }

  function refreshGraphs() {
    graphList = listGraphs()
  }

  function openGraphs() {
    flushSave()
    takeThumb()
    refreshGraphs()
    graphsOpen = true
  }

  /** 今のグラフが空（式が 1 つも無い）か */
  function currentEmpty() {
    return isEmptyState(snapshot())
  }

  /** 読み込み直して、次のグラフを開く（式・計算・再生の状態を確実に入れ替えるため、ページごと読み込み直す） */
  function reloadInto(prepare: () => void) {
    flushSave()
    takeThumb()
    // 何も書いていない今のグラフは、一覧に残さない（別のタブで変わったものは、あちらの内容なので消さない）
    if (currentEmpty() && !checkConflict()) deleteGraph(graphId)
    loaded = false
    unsaved = null
    clearTimeout(saveTimer)
    prepare()
    location.reload()
  }

  function openGraph(id: string) {
    if (id === graphId) {
      graphsOpen = false
      return
    }
    reloadInto(() => setCurrent(id))
  }

  function newGraph() {
    if (currentEmpty()) {
      graphsOpen = false
      return
    }
    reloadInto(markNew)
  }

  function removeGraph(id: string) {
    const title = graphList.find((m) => m.id === id)?.title ?? UNTITLED
    if (!confirm(`「${title}」を削除します。元に戻せません。よろしいですか？`)) return
    if (id !== graphId) {
      saveFailed = !deleteGraph(id)
      refreshGraphs()
      return
    }
    // 開いているグラフを消したら、次に新しいものを開く（無ければ新しいグラフ）。
    // 一覧から外せなければ（容量がいっぱいなど）消さずに、そのまま開いておく
    if (!deleteGraph(id)) {
      saveFailed = true
      refreshGraphs()
      return
    }
    loaded = false
    unsaved = null
    clearTimeout(saveTimer)
    const next = lastGraphId()
    if (next) setCurrent(next)
    else markNew()
    location.reload()
  }

  function copyGraph(id: string) {
    flushSave()
    const nid = duplicateGraph(id)
    if (nid) reloadInto(() => setCurrent(nid))
  }

  function renameAny(id: string, title: string) {
    if (id === graphId) {
      graphTitle = title.trim() || UNTITLED
      flushSave()
    } else {
      // 保存できなければ、一覧も中身も前の名前のまま（失敗はダイアログに出す）
      saveFailed = !renameGraph(id, title)
    }
    refreshGraphs()
  }

  let sampleBrowser: SampleBrowser
  function registerSample(rows: PlotItem[], name?: string) {
    const selected = rows.filter(it => it.latex.trim() || it.note?.trim())
    const first = selected.find(it => it.latex.trim())
    if (!first) return alert('登録する式がありません。')
    const used = new Set(selected.flatMap(it => regionsUsed(it.latex).map(r => r.name)))
    sampleBrowser.register({
      label: name || Array.from(first.latex).slice(0, 40).join(''),
      dims: space.dims,
      regions: Object.fromEntries(Object.entries(regions).filter(([key]) => used.has(key))),
      items: selected.map(it => ({
        ...savedItem(it),
        visible: it.visible || hiddenForIntegral.has(it.id),
        paramName: it.param?.name,
        mapCoordRow: savedMapRow(selected, it.mapCoord),
      })),
    })
  }

  /** 式 1 つの、保存する分の設定 */
  function savedItem(it: PlotItem) {
    return {
      latex: it.latex,
      note: it.note,
      color: it.color,
      visible: it.visible,
      limitSourceHidden: it.limitSourceHidden || undefined,
      limitValueHidden: it.limitValueHidden || undefined,
      opacity: it.opacity,
      backColor: it.backColor || undefined,
      grid: it.grid,
      lineWidth: it.lineWidth,
      conformalThin: it.conformalThin || undefined,
      surfaceModel: it.surfaceModel === false ? false : undefined,
      complexMode: it.complexMode,
      // 断面のままでも、霧の濃さ・陰影などを変えていれば残す
      // 3 変数の関数で符号がどこでも同じ式の既定は「|値| が大きいほど濃い」なので、⚙ で「一様」を選んだものも残す（RC9）
      hidden: it.hidden && JSON.stringify(it.hidden) !== JSON.stringify(hiddenOf(undefined, it.valueSign)) ? it.hidden : undefined,
      paintRange: validRange(it.paintRange),
      sliceGraph: typeof it.sliceGraph === 'boolean' ? it.sliceGraph : undefined,
      complexCoords: it.complexCoords || undefined,
      complexShadow: it.complexShadow,
      declared: savedBound(it.declared),
      spanned: savedSpanBound(it.spanned),
      joined: it.joined || undefined,
      complexEval: it.complexEval || undefined,
      complexZ: it.complexZ || undefined,
      complexRow: it.complexRow,
      // 自動で決めた等値面の値も書く（表示範囲を変えてから保存しても、同じ面が開く）
      multiRow: it.multiRow && { ...it.multiRow, c: multiLevelCache.get(it.id)?.levels.map((l, k) => it.multiRow!.c[k] ?? l.c) ?? it.multiRow.c },
      shadow: it.shadow,
      lines: it.lines,
      slice: it.slice && Object.keys(it.slice).length > 0 ? it.slice : undefined,
      walls: it.walls,
      boolean: it.boolean || undefined,
      field: it.field && Object.values(it.field).some((v) => v !== undefined && v !== false && v !== 0) ? it.field : undefined,
      ode: it.ode && (it.ode.init.some((s) => s.trim() !== '') || (it.ode.t0 ?? '').trim() !== '') ? it.ode : undefined,
      layers: it.layers,
      edges: it.edges || undefined,
      apparent: it.apparent,
      curvature: it.curvature,
      topology: it.topology || undefined,
      dimension: it.dimension || undefined,
      knotDiagram: it.knotDiagram || undefined,
      riemannSurface: it.riemannSurface || undefined,
      riemannSheets: it.riemannSurface ? savedRiemannSheets(it.riemannSheets) : undefined,
      directionalLesson: it.directionalLesson ? { theta: Number.isFinite(it.directionalLesson.theta) ? it.directionalLesson.theta : undefined } : undefined,
      setPaint: it.setPaint || undefined,
      setProbe: it.setProbe,
      setComponents: it.setComponents || undefined,
      multiplicity: it.multiplicity?.mode || it.multiplicity?.signed ? it.multiplicity : undefined,
      inverseBranches: it.inverseBranches || undefined,
      nestStage: it.nestStage,
      convex: it.convex || undefined,
      // 関係の ⚙（RL7 の判定・RL8 の「写像か」・FN1 の見せ方）。反例の印は保存しない
      relation: it.relation?.judge || it.relation?.counts || it.relation?.view
        ? {
            ...(it.relation.judge ? { judge: it.relation.judge } : {}),
            ...(it.relation.counts ? { counts: it.relation.counts } : {}),
            ...(it.relation.view ? { view: it.relation.view } : {}),
          }
        : undefined,
      classPaint: it.classPaint || undefined,
      setTerms: it.setTerms,
      weierstrassPolar: it.weierstrassPolar || undefined,
      epicyclesByK: it.epicyclesByK || undefined,
      view: savedViewSettings(it.view),
      looks: savedLooks(it),
      definition: savedDefinition(it),
      viewDef: it.scene ? it.def : undefined,
      fractal: savedFractal(it.fractal),
      ifsPoints: it.ifsPoints,
      hyperbolicModel: it.hyperbolicModel === 'upper' ? ('upper' as const) : undefined,
      // 軌跡の行の残像・作図の線（L2）: 既定は出す。消したときだけ残す
      locusTrail: it.locusTrail === false ? false : undefined,
      locusConstruction: it.locusConstruction === false ? false : undefined,
      // 軌跡の方程式（L4）: 既定は求める。消したときだけ残す
      locusEquation: it.locusEquation === false ? false : undefined,
      section: it.section,
      basin: it.basin,
      ftle: it.ftle,
      conformal: it.conformal && Object.values(it.conformal).some((v) => v !== undefined) ? it.conformal : undefined,
      // 線形写像の行（文書 14 の LX1）: 移行 s と出さない部品。既定（s = 最後・全部出す）なら残さない
      linear: it.linear && Object.values(it.linear).some((v) => v !== undefined) ? it.linear : undefined,
      geodesic: it.geodesic,
      render: it.render && it.render !== 'auto' ? it.render : undefined,
      ranges: it.ranges,
      vertical: it.vertical,
      slider: it.slider,
      rotGroup: it.rotGroup,
      rotation: it.rotGroup === undefined ? it.rotation : undefined,
      center: it.rotGroup === undefined ? it.center : undefined,
      rotRates: it.rotGroup === undefined ? it.rotRates : undefined,
      folder: it.folder,
      coordSys: coordOf(it) ? it.coordSys : undefined,
      mapCoordRow: savedMapRow(items, it.mapCoord),
      angleRanges: it.angleRanges && Object.keys(it.angleRanges).length > 0 ? it.angleRanges : undefined,
      // 積分の図の設定（近似・進み具合・図のために隠したか）。進み具合は図を出しているときだけ
      riemann: it.riemann,
      integralProgress: integralItem(it) && (it.integralProgress ?? 1) < 1 ? it.integralProgress : undefined,
      integralAutoHidden: hiddenForIntegral.has(it.id) || undefined,
      integralColor: it.integralColor || undefined,
      // 表示しているもの（#180）: 直書きの範囲の「範囲を表示」（式の中の番号）と、数列の項の表
      inlineRegionsShown: shownInlineIndices(it.id, items.flatMap((x) => (x.regionName ? [x.regionName] : []))),
      showSequenceTable: it.showSequenceTable || undefined,
      integralTarget: it.integralTarget || undefined,
      // 色の段（IV2。D16: 行の設定なので保存する）
      bands: it.bands || undefined,
      integralBands: it.integralBands || undefined,
      integralArrows: it.integralArrows === false ? false : undefined,
      // 面積分の曲面の色の種類（IV8。D16: 行の設定なので保存する。選んだときだけ）
      integralValueKind: it.integralValueKind,
      // 高さの色・z = f の行の持ち上げ（IV3。行の設定なので保存する）
      heightColor: it.heightColor,
      valueColors: it.valueColors,
      volumeLook: it.volumeLook,
      cutDepth: it.cutDepth,
      lift: it.lift,
      // パラメータの平面の小窓（文書 18 の PP3）: 入れたときだけ。範囲は 4 つとも読めるときだけ。追従か固定か・小窓の中で動かした範囲は持たない（D8・D10）
      // 小窓を選んだ行（文書 25 の FV14a）は範囲・大きさだけでも残す。点の ⚙ を切ったことは、選んだ行がある図だけ（無ければ「切 = 無い」のまま）
      pane: savedPane(it.pane, paneRangeReadable, it.place === 'pane' || it.view?.[IMAGE_ON] === true || (it.pane?.on === false && items.some((x) => x.place === 'pane'))),
      place: savedPlace(it.place),
      // この式の数の欄に書いた式（文書 20 の PF2・D6）。数は上の opacity などに今の値で残す（古い版はそれで開く）
      fieldExprs: savedItemFieldExprs(it.fieldExprs),
    }
  }

  /** 今の式と設定（保存する分だけ） */
  function snapshot(): SavedState {
    return $state.snapshot({
      version: 1 as const,
      title: graphTitle,
      items: listed().map(savedItem),
      groups,
      rotRates,
      coordSystems: coordSystems.length > 0 ? coordSystems : undefined,
      folders,
      domain,
      resolution,
      implicitResolution,
      findSmall: findSmall || undefined,
      perspective,
      dark,
      space,
      cut,
      flat,
      ndView,
      measuring: measuring || undefined,
      compare,
      ndKept: !ndView && lastNd?.turns ? lastNd : undefined,
      region: regionSpec.shape === 'box' ? undefined : { ...regionSpec, home: regionHome },
      // 2D で拡大・移動した画面（VW4。設定の箱の長方形のままなら無し）
      view2d: flat && savedView ? savedView : undefined,
      aspect2d: aspect2d === 1 ? undefined : aspect2d,
      log2d: anyLog(log2d) ? [log2d[0], log2d[1]] : undefined,
      // 深い拡大（文書 3 の K1）: 中心の文字列と画面の高さ（view2d はその f64 の近似。古い版はそれで開く）
      deep: flat ? deepSaved() : undefined,
      flatSlice,
      // どこの断面かの小さな図を畳んだか（SL7。開いているなら無し）
      sliceInset: insetOpen ? undefined : false,
      controlMode,
      // 今の式で使っている範囲だけを残す
      regionsShown: (() => {
        // 直書きの範囲（#式の id:番号）は式の id が保存で変わるので、ここではなく式ごとに番号で残す（inlineRegionsShown。#180）
        const shown = items.flatMap((it) => (it.regionName && !it.regionName.startsWith('#') ? [it.regionName] : []))
        return shown.length > 0 ? shown : undefined
      })(),
      integralsShown: (() => {
        const rows = listed()
        // 図に添えた矢印・点の行も同じ式を指す。並びは作った順で変わるので、1 つずつ・上からに
        const drawn = new Set(items.flatMap((it) => it.integralOf ?? []))
        const shown = rows.flatMap((it, k) => (drawn.has(it.id) ? [k] : []))
        return shown.length > 0 ? shown : undefined
      })(),
      regions: (() => {
        const used = new Set(items.flatMap((it) => regionsUsed(it.latex).map((r) => r.name)))
        const kept = Object.entries(regions).filter(([name, v]) => used.has(name) && v.trim() !== '')
        return kept.length > 0 ? Object.fromEntries(kept) : undefined
      })(),
      reversedRegions: (() => {
        const used = new Set(items.flatMap((it) => regionsUsed(it.latex).map((r) => r.name)))
        const kept = reversedRegions.filter((name) => used.has(name))
        return kept.length > 0 ? kept : undefined
      })(),
      rotOwn: true,
      odeT0: true,
      // 数の欄の式（文書 20 の D6）。数は上の domain などに今の値で残す（古い版はそれで開く）
      fieldExprs: Object.keys(fieldExprs).length > 0 ? fieldExprs : undefined,
    })
  }

  function restore(s: SavedState) {
    for (const it of items) releaseItemCaches(it.id)
    // 選びと注目する点は、開くグラフの行のものではない（2D・3D も変わるかもしれない）
    clearPick()
    viewer?.clearPoi()
    nextId = 1
    graphTitle = typeof s.title === 'string' && s.title.trim() ? s.title : UNTITLED
    regions = { ...(s.regions ?? {}) }
    setRegions(regions)
    reversedRegions = [...(s.reversedRegions ?? [])]
    setReversedRegions(reversedRegions)
    // 古い保存データでは、グループに入っていない式は全体の回転で描いていた
    hiddenForIntegral.clear()
    items = s.items.map(({ integralAutoHidden: _hidden, mapCoordRow: _row, inlineRegionsShown: _inline, ...si }) =>
      newItem(si.latex, {
        ...si,
        ...restoredSettings(si),
        rotGroup: si.rotGroup ?? (s.rotOwn ? undefined : GLOBAL_GROUP),
        // 初期時刻の欄が無かった保存データ: 欄が空なら、開いたときの範囲で前の規則の初期時刻を決めて欄に入れる（#131）
        odeLegacy: !s.odeT0 && !(si.ode?.t0 ?? '').trim() ? true : undefined,
      }),
    )
    // 「定義を開く」で足した行を、振り直した id で覚え直す
    s.items.forEach((si, k) => (items[k].definition = restoredDefinition(si.definition, items[k], items)))
    // 写像の行を選んだ式（文書 4 の C2）: 保存した並びの位置を、振り直した id に戻す
    s.items.forEach((si, k) => {
      const m = restoredMapCoord(items, si.mapCoordRow)
      if (m !== undefined && m !== items[k].id) items[k].mapCoord = m
    })
    draftItem = newItem('')
    // 描けない大きさの表示範囲（#268。10³⁸ 以上の端）は、既定の範囲で開いて理由を出す（⚙ の表示範囲の欄の下）
    if (drawableDomain(s.domain)) domain = s.domain
    else domainError = `${domainTooBig()}。既定の範囲で開きました`
    // 数の欄の式（文書 20 の D6）: 開いた後に計算し直す（パラメータの行が計算されると paramsChanged から値になる。
    // それまでは保存した数のまま）。古い保存データには無い
    fieldExprs = validFieldExprs(s.fieldExprs, 'global') ?? {}
    fieldState = {}
    domainExprNote = ''
    // 数でない値（壊れた・別の版の保存データ）は、今の値のままにする
    const num = (v: unknown, now: number) => (typeof v === 'number' && Number.isFinite(v) ? v : now)
    resolution = num(s.resolution, resolution)
    implicitResolution = num(s.implicitResolution, implicitResolution)
    findSmall = s.findSmall ?? false
    perspective = num(s.perspective, perspective)
    dark = typeof s.dark === 'boolean' ? s.dark : dark
    // 古い保存データ・壊れた共有リンクでも動くよう、次元に合わせて配列の長さをそろえる
    const dims = Math.max(3, Math.min(10, Math.round(Number(s.space.dims)) || 3))
    space = {
      ...s.space,
      dims,
      axes: s.space.axes?.length === 3 && s.space.axes.every((a) => a < dims) ? s.space.axes : [0, 1, 2],
      slice: Array.from({ length: dims }, (_, k) => s.space.slice?.[k] ?? 0),
      ranges: Array.from({ length: dims }, (_, k) => s.space.ranges?.[k] ?? null),
      perspective: s.space.perspective ?? 0,
      sliceMin: savedSliceRange(s.space.sliceMin, s.space.sliceMax)[0],
      sliceMax: savedSliceRange(s.space.sliceMin, s.space.sliceMax)[1],
      ...fitRotation(s.space.rotation, s.space.center, dims),
      // 2D の断面の平面と位置（SL2）。古い保存データには無いので xy・0
      flatPlane: planeOf(s.space),
      flatPos: positionsOf(s.space),
      // 斜めの断面（SL10）。古い保存データには無いので傾きなし
      flatTilt: tiltOf(s.space),
      flatPlaneText: typeof s.space.flatPlaneText === 'string' && s.space.flatPlaneText !== '' ? s.space.flatPlaneText : undefined,
      // 座標面で切る（SL12）。古い保存データには無いので平面で切る。座標系の番号は座標系を読んだ後で確かめる（無ければ surfaceSys が平面に戻す）
      flatCoord: typeof s.space.flatCoord === 'number' && Number.isInteger(s.space.flatCoord) ? s.space.flatCoord : undefined,
      flatCoordState: coordStatesOf(s.space.flatCoordState),
      // ⚙「座標を複素数にする」の前の次元と軸（外したら戻す）。壊れていれば無し
      complexFrom: savedComplexFrom(s.space.complexFrom, dims),
    }
    for (const it of items) {
      if (it.rotation) Object.assign(it, fitRotation(it.rotation, it.center, dims))
      if (it.rotRates) it.rotRates = savedRates(it.rotRates)
    }
    if (s.cut) cut = s.cut
    flat = s.flat ?? false
    ndView = parseView(s.ndView)
    measuring = s.measuring === true
    compare = savedCompare(s.compare)
    lastNd = parseView(s.ndKept)
    openRegion(s.region)
    // 2D の画面（VW4）は、Viewer に設定の箱と 2D を渡した後で置く（開くときの処理の最後）。無ければ設定の箱の長方形
    restoredView = flat ? savedView2d(s.view2d) : undefined
    aspect2d = savedAspect(s.aspect2d)
    log2d = savedLog(s.log2d)
    linearRange = [null, null]
    restoredDeep = flat ? savedDeep(s.deep) : undefined
    flatSlice = s.flatSlice ?? false
    insetOpen = s.sliceInset !== false
    groups = (s.groups ?? []).map((g) => ({ ...g, rates: savedRates(g.rates), ...fitRotation(g.rotation, g.center, dims) }))
    rotRates = savedRates(s.rotRates)
    folders = s.folders ?? []
    nextFolderId = Math.max(0, ...folders.map((f) => f.id)) + 1
    normalizeFolders()
    if (s.controlMode) controlMode = s.controlMode
    nextGroupId = Math.max(0, ...groups.map((g) => g.id)) + 1
    coordSystems = (s.coordSystems ?? []).map((c) => ({ ...c, morph: Math.min(1, Math.max(0, Number(c.morph) || 0)) }))
    nextCoordId = Math.max(0, ...coordSystems.map((c) => c.id)) + 1
    playingMorph = []
    const sources = (s.integralsShown ?? []).flatMap((k) => (items[k] ? [items[k]] : []))
    for (const name of s.regionsShown ?? []) showRegion(name)
    // 直書きの範囲は、式の並びと式の中の番号から、振り直した id の名前にする（#180）
    s.items.forEach((si, k) => {
      const it = items[k]
      if (it) for (const j of restoredInlineIndices(si.inlineRegionsShown, inlineRegions(it.latex).length)) showRegion(inlineKey(it.id, j))
    })
    for (const it of sources) showIntegral(it)
    // 図のために隠した式は、図を消したら表示に戻す（保存しないと、開き直した後に図を消しても隠れたまま。#189）
    s.items.forEach((si, k) => {
      const it = items[k]
      if (si.integralAutoHidden === true && it && !it.visible && sources.includes(it)) hiddenForIntegral.add(it.id)
    })
    shadowId = items.find((it) => it.shadow?.open)?.id ?? null
    // 数の欄の式を計算し直す（パラメータの行がまだ計算されていなければ誤りのまま待ち、計算されたら paramsChanged から値になる）
    updateFieldExprs()
  }

  /** 保存した状態（無ければ今の状態）で画面を始める */
  function openSaved(saved: SavedState | null) {
    leftDeep = null
    if (saved) {
      // 読み込めない保存データ（別の版のものなど）で止まると、開き直しても同じ所で止まり続ける。最初の状態に戻して続ける
      const fresh = snapshot()
      try {
        restore(saved)
      } catch (e) {
        console.error('保存した状態を読み込めませんでした', e)
        restore(fresh)
      }
    }
    viewer?.setDark(dark)
    viewer?.setPerspective(cameraStrength())
    viewer?.setAspect(aspect2d)
    viewer?.setFlat(flat, viewerDomain())
    viewer?.setLogs(logNow())
    // 保存した 2D の画面（VW4）: 設定の箱 → 2D → カメラの順に置く（setDomain の視点のリセットの後で、跳びとして。R もここで決まる）
    if (flat && restoredView) viewer?.setFlatView(restoredView, true)
    savedView = flat && VIEW2D ? restoredView : undefined
    restoredView = undefined
    // 深い拡大（文書 3 の K1）: 深い拡大の座標にしてから、中心 0・保存した高さの画面に置く（跳びでも深い拡大をやめない）
    if (flat && VIEW2D && restoredDeep) openDeep(restoredDeep)
    restoredDeep = undefined
    syncViewerFlatPos()
    viewer?.setCut(cutRequest())
    loaded = true
    updateSpaceRangeErrors()
    items.forEach((it) => replot(it))
  }

  /** グラフと自分のサンプルで共通の復元処理。 */
  function restoredSettings(si: SavedItem) {
    return {
      ...(typeof si.note === 'string' ? noteRow(si.note) : { note: undefined }),
      ...savedIntegral(si),
      linear: savedLinear(si.linear),
      directionalLesson: si.directionalLesson && typeof si.directionalLesson === 'object'
        ? { theta: typeof si.directionalLesson.theta === 'number' && Number.isFinite(si.directionalLesson.theta) ? si.directionalLesson.theta : undefined }
        : undefined,
      bands: savedBands(si.bands),
      heightColor: savedHeightColor(si.heightColor),
      valueColors: savedColors(si.valueColors),
      // 切り欠きの無い版で［霧］を選んで保存した行は、霧のまま。［3 断面］は、どの版の行でも 3 枚の面
      volumeLook: si.multiRow?.view === 'slices' ? ('slices' as const) : VOLUME_LOOKS.find((l) => l === si.volumeLook) ?? (si.multiRow?.view === 'fog' ? ('fog' as const) : undefined),
      cutDepth: typeof si.cutDepth === 'number' && si.cutDepth >= 0 && si.cutDepth <= 1 ? si.cutDepth : undefined,
      lift: typeof si.lift === 'number' && Number.isFinite(si.lift) ? Math.min(1, Math.max(0, si.lift)) : undefined,
      // 小窓（文書 18 の PP3）: 共有リンクは外から来るので検査する（開いた直後は固定。D4・D10）
      pane: savedPane(si.pane, undefined, true),
      place: savedPlace(si.place),
      paintRange: validRange(si.paintRange),
      backColor: typeof si.backColor === 'string' && /^#[0-9a-fA-F]{6}$/.test(si.backColor) ? si.backColor : undefined,
      sliceGraph: typeof si.sliceGraph === 'boolean' ? si.sliceGraph : undefined,
      setProbe: savedProbe(si.setProbe),
      setTerms: savedTerms(si.setTerms),
      multiplicity: savedMultiplicity(si.multiplicity),
      inverseBranches: si.inverseBranches === true ? true : undefined,
      nestStage: typeof si.nestStage === 'number' && Number.isInteger(si.nestStage) && si.nestStage >= 0 ? si.nestStage : undefined,
      convex: si.convex === true ? true : undefined,
      relation: savedRelation(si.relation),
      classPaint: si.classPaint === true ? true : undefined,
      fractal: savedFractal(si.fractal),
      riemannSurface: si.riemannSurface === true ? true : undefined,
      complexZ: si.complexZ === true ? true : undefined,
      complexRow: savedComplexRow(si.complexRow),
      complexShadow: readShadow(si.complexShadow),
      multiRow: savedMultiRow(si.multiRow),
      shadow: savedShadow(si.shadow),
      lines: savedLines(si.lines),
      declared: restoredBound(si.declared),
      spanned: restoredSpanBound(si.spanned),
      joined: si.joined === true ? true : undefined,
      riemannSheets: savedRiemannSheets(si.riemannSheets),
      ifsPoints: savedIfsPoints(si.ifsPoints),
      view: savedViewSettings(si.view),
      ...restoredLooks(si.looks),
      definition: undefined,
      def: typeof si.viewDef === 'string' ? si.viewDef : undefined,
      hyperbolicModel: si.hyperbolicModel === 'upper' ? ('upper' as const) : undefined,
      showSequenceTable: restoredSequenceTable(si.showSequenceTable),
      // この式の数の欄の式（文書 20 の PF2）: 鍵の形が合う文字の式だけ。値は開いた後の updateFieldExprs で計算し直す
      fieldExprs: validFieldExprs(si.fieldExprs, 'item'),
      fieldState: undefined,
    }
  }

  /** 線形写像の行の設定（文書 14 の LX1）: 共有リンクは外から来るので、数の形を確かめる */
  function savedLinear(l: SavedItem['linear']): PlotItem['linear'] {
    if (!l || typeof l !== 'object') return undefined
    const morph = typeof l.morph === 'number' && Number.isFinite(l.morph) ? Math.max(0, l.morph) : undefined
    const bits = (v: unknown) => (typeof v === 'number' && Number.isInteger(v) && v > 0 && v < 1 << 16 ? v : undefined)
    const path = l.path === 'straight' || l.path === 'turn' ? l.path : undefined
    const out = { morph, hide: bits(l.hide), show: bits(l.show), path, staged: l.staged === false ? false : undefined }
    return Object.values(out).some((v) => v !== undefined) ? out : undefined
  }

  /** 保存した積分の図の設定のうち、正しいものだけ（壊れた・外から来た共有リンクでも、変な値を入れない） */
  function savedIntegral(si: SavedItem): Partial<PlotItem> {
    const methods: RiemannMethod[] = ['left', 'right', 'mid', 'trap', 'simpson']
    const r = si.riemann
    const n = Number(r?.n)
    const p = si.integralProgress
    const which = si.integralTarget
    return {
      integralTarget: typeof which === 'number' && Number.isInteger(which) && which > 0 && which < 100 ? which : undefined,
      riemann: r && methods.includes(r.method) && Number.isFinite(n) ? { method: r.method, n: Math.max(1, Math.min(400, Math.round(n))) } : undefined,
      integralProgress: typeof p === 'number' && Number.isFinite(p) ? Math.min(1, Math.max(0, p)) : undefined,
      integralColor: si.integralColor === true || undefined,
      integralBands: savedBands(si.integralBands),
      integralArrows: si.integralArrows === false ? false : undefined,
      integralValueKind: savedValueKind(si.integralValueKind),
    }
  }

  /** 保存した高さの色（IV3）。選べる 3 つ（D6）のどれかでなければ無し */
  function savedHeightColor(v: unknown): HeightColor | undefined {
    return v === 'viridis' || v === 'shade' || v === 'signed' ? v : undefined
  }

  /** 保存した色の段の数（IV2）。4〜16 の整数に収める（数でなければ、なめらか） */
  function savedBands(v: unknown): number | undefined {
    return typeof v === 'number' && Number.isFinite(v) && v > 0 ? Math.max(BANDS_MIN, Math.min(BANDS_MAX, Math.round(v))) : undefined
  }

  // 変わったら（0.5 秒ほどまとめてから）ブラウザに保存する。
  // 「変わるたびに待ち直す」形にすると、回転・パラメータの再生中は毎コマ変わるので、いつまでも保存されない
  let saveTimer: ReturnType<typeof setTimeout> | undefined
  /** まだ保存していない最新の状態 */
  let unsaved: SavedState | null = null
  /** 見張りが「変わった」と見つけ、まだ写していない（保存のときに今の状態を写す） */
  let saveDirty = false
  /** 変わったかの見張り（$effect.root の後始末）。変わったら止め、保存した後で見張り直す */
  let stopSaveWatch: (() => void) | null = null
  function flushSave() {
    clearTimeout(saveTimer)
    saveTimer = undefined
    if (saveDirty) {
      saveDirty = false
      if (loaded) unsaved = snapshot()
      undoDirty() // 見張りを止めていた間の変化も数える
    }
    if (unsaved && graphId) {
      // 別のタブで変わった・消された: 上書きしない（どうするかを選ぶまで、変更はこのタブに残す）
      if (checkConflict()) {
        watchSave(true)
        return
      }
      // 開いただけの空のグラフは一覧に入れない（式を書いたら入る）
      if (!isEmptyState(unsaved) || listGraphs().some((m) => m.id === graphId)) {
        saveFailed = !saveGraph(graphId, unsaved)
        if (!saveFailed) knownRev = graphRev(graphId)
        // 小さな絵は、変わってから 10 秒ごとまで（描き直しの手間を減らす）
        if (!saveFailed && Date.now() - lastThumb > 10000) takeThumb()
      }
    }
    unsaved = null
    watchSave(true)
  }
  /**
   * 保存する状態が変わったかを見張る（snapshot で読んだ値が変わると動く）。変わったら見張りを止めて 0.5 秒後に保存し、保存の後で見張り直す。
   * 前は変わるたびに状態を全部写していた（$state.snapshot の深い複製。▶ の間は毎コマ。点 3 つの ▶ でも 4 秒に 180 ms、式が多いほど重い）。
   * skipFirst: 見張り始めの 1 回目（今の状態を読むだけ）は「変わった」としない（保存した直後に見張り直すとき）
   */
  function watchSave(skipFirst: boolean) {
    if (stopSaveWatch) return
    let skip = skipFirst
    stopSaveWatch = $effect.root(() => {
      $effect(() => {
        if (!loaded) return
        snapshot() // ここで読んだ値が変わると、この処理がもう一度動く
        if (skip) {
          skip = false
          return
        }
        saveDirty = true
        undoDirty()
        saveTimer ??= setTimeout(flushSave, 500)
        // 保存するまで見張らない（後始末は、この処理が終わってから）
        const stop = stopSaveWatch
        stopSaveWatch = null
        queueMicrotask(() => stop?.())
      })
    })
  }
  watchSave(false)
  // タブを閉じる・別のアプリに切り替えるときは、待たずに保存する
  window.addEventListener('pagehide', flushSave)
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden') flushSave()
  })

  let shareMessage = $state('')
  async function copyShareLink() {
    const url = await shareUrl(snapshot())
    try {
      await navigator.clipboard.writeText(url)
      shareMessage = 'リンクをコピーしました'
    } catch {
      // コピーできない環境では、アドレス欄に入れて見せる
      history.replaceState(null, '', url)
      shareMessage = 'アドレス欄のリンクを共有してください'
    }
    setTimeout(() => (shareMessage = ''), 3000)
  }

  function resetAll() {
    if (!confirm('このグラフの式と設定をすべて最初の状態に戻します（名前は残します）。よろしいですか？')) return
    // 読み込み直す前（ページを閉じるとき）に今の状態が保存し直されないようにする
    loaded = false
    unsaved = null
    clearTimeout(saveTimer)
    if (blankState) saveGraph(graphId, { ...blankState, title: graphTitle })
    location.reload()
  }

  // ---- 元に戻す・やり直す ----
  //
  // 段の中身は lib/history.ts（保存する状態の、変わった所の前と後）、何を戻したかの文は lib/historyText.ts。ここは、いつ 1 段にするかと、画面に入れる所。
  // 1 段にするのは、操作が終わって少し経ったとき・次の操作を始める直前。押している間・同じ欄に打っている間は待つ。▶ で動いている値は、止めた所で 1 段

  let undoLog: History | null = null
  /** ボタンに出すもの（段の数・名前） */
  let undoInfo = $state.raw({ past: 0, future: 0, name: '元に戻す' })
  let undoNote = $state('')
  let undoNoteTimer: ReturnType<typeof setTimeout> | undefined
  /** 操作が終わってから 1 段にするまで（ms） */
  const UNDO_SETTLE = 350
  let undoTimer: ReturnType<typeof setTimeout> | undefined
  /** 状態が変わって、まだ数えていない */
  let undoPending = false
  /** 前に数えた後で、利用者が何か操作した（していなければ、計算の結果などで後から変わったもの） */
  let undoTouched = false
  let undoTouchedAt = 0
  /** 押している間 */
  let undoHeld = false
  /** 打っている欄（続けて打った分を 1 段にする） */
  let undoField: Element | null = null
  /** ▶ で動いた分を、まだ数えていない・その ▶ はサンプルが始めたもの（サンプルを開いた段に含める） */
  let undoPlayed = false
  let undoAuto = false

  /** 今の状態（行の番号つき）。等値面の値は、自動で決めたものを入れない */
  function flatNow(): Flat {
    const rows = listed()
    const state = snapshot()
    rows.forEach((it, k) => {
      if (it.multiRow) state.items[k].multiRow = $state.snapshot(it.multiRow)
    })
    return flatten({ state, ids: rows.map((it) => it.id) })
  }

  /** グラフを開いたとき: 段を空にして始める。サンプルを新しいグラフで開いた・そこから戻ったのなら、もう片方のグラフへの段を入れる */
  const UNDO_GRAPH = 'graphploter:undoGraph'
  function startUndo() {
    undoLog = new History(flatNow())
    undoAuto = anyPlaying()
    try {
      const v = JSON.parse(sessionStorage.getItem(UNDO_GRAPH) ?? 'null') as { graph: string; sample: string; dir: 'past' | 'future'; text?: string } | null
      sessionStorage.removeItem(UNDO_GRAPH)
      if (v && (v.dir === 'past' || v.dir === 'future') && listGraphs().some((g) => g.id === v.graph)) {
        undoLog[v.dir].push({ patches: [], graph: v.graph, sample: String(v.sample) })
        if (v.text) showUndoNote(v.text)
      }
    } catch { /* 段なしで始める */ }
    showUndo()
  }
  function linkGraph(graph: string, sample: string, dir: 'past' | 'future', text?: string) {
    try {
      sessionStorage.setItem(UNDO_GRAPH, JSON.stringify({ graph, sample, dir, text }))
    } catch { /* 前のグラフは、グラフの一覧から開ける */ }
  }

  function showUndo() {
    const last = undoLog?.past.at(-1)
    undoInfo = { past: undoLog?.past.length ?? 0, future: undoLog?.future.length ?? 0, name: last ? stepName(last) : '元に戻す' }
  }
  function showUndoNote(text: string) {
    clearTimeout(undoNoteTimer)
    undoNote = text
    undoNoteTimer = setTimeout(() => (undoNote = ''), 3500)
  }

  /** 札の中だけで動いている ▶（射影と断面・複素数の行・方向微分）の、止めるボタン */
  const cardStops = () => [...document.querySelectorAll<HTMLButtonElement>('.viewer button.play[aria-label$="止める"], .lesson button.play[aria-label$="止める"], .nd-tour button.play[aria-label$="止める"]')]
  const anyPlaying = () =>
    shadowMoving || anyRotPlaying() || playingFlat || playingTilt || Object.keys(playingStory).length > 0 ||
    [playingParams, playingSlices, playingMorph, playingIntegral, playingLift, playingNestStage, playingConformal, playingLinear, playingIterate].some((p) => p.length > 0) || cardStops().length > 0
  /** ▶ で動いている値の道 */
  function playingPath(): (path: string) => boolean {
    // 札の ▶ と、▶ の値に付いて動く欄（数の欄の式・式で決めた範囲）は、どれが動いたか分けられないので、止まるまで待つ
    if (shadowMoving || Object.keys(playingStory).length > 0 || cardStops().length > 0 || Object.keys(fieldExprs).length > 0 || items.some((it) => it.fieldExprs || it.slider.bounds)) return () => true
    const own = new Set<string>()
    const row = (ids: number[], ...keys: string[]) => ids.forEach((id) => keys.forEach((k) => own.add(`row/${id}/${k}`)))
    row(playingParams, 'latex')
    row(playingIntegral, 'integralProgress', 'looks/upperEnd')
    for (const key of playingLift) {
      const [kind, id] = key.split(':')
      row([Number(id)], kind === 'row' ? 'lift' : `looks/${PLAYED_LOOKS[kind]}`)
    }
    row(playingNestStage, 'nestStage')
    row(playingConformal, 'conformal')
    row(playingLinear, 'linear')
    row(playingIterate, 'fractal')
    for (const [gid, ks] of Object.entries(playing)) {
      if (ks.length === 0) continue
      if (Number(gid) < 0) row([-gid], 'rotation')
      else own.add(Number(gid) === GLOBAL_GROUP ? 'space/rotation' : `groups/${gid}/rotation`)
    }
    if (playingSlices.length > 0) own.add('space/slice')
    for (const id of playingMorph) own.add(`coordSystems/${id}/morph`)
    return (path) => own.has(path)
  }
  function stopAllPlaying() {
    for (const b of cardStops()) b.click()
    for (const id of [...playingParams]) {
      const it = items.find((x) => x.id === id)
      if (it) togglePlayParam(it)
    }
    for (const gid of Object.keys(playing)) playing[Number(gid)] = []
    stopFlatPlay()
    stopTiltPlay()
    for (const it of items) if (playingStory[it.id]) stopStory(it)
    playingLift = []
    playingParams = playingSlices = playingMorph = playingIntegral = playingNestStage = playingConformal = playingLinear = playingIterate = []
    animationChanged()
  }

  /** 保存する状態が変わった（watchSave・flushSave から） */
  function undoDirty() {
    if (!undoLog) return
    undoPending = true
    undoTimer ??= setTimeout(settleUndo, UNDO_SETTLE)
  }
  function settleUndo() {
    undoTimer = undefined
    // 押している・打っている間は、離した・欄を出たときにもう一度来る
    if (!undoPending || undoHeld || (undoField && undoField === document.activeElement)) return
    const wait = undoTouchedAt + UNDO_SETTLE - performance.now()
    if (undoTouched && wait > 0) undoTimer = setTimeout(settleUndo, wait)
    else commitUndo()
  }
  /** 今までの変化を 1 段にする。sample は、開いたサンプルの題 */
  function commitUndo(sample?: string) {
    if (!undoLog || !loaded) return
    const playing = anyPlaying()
    if (playing && sample === undefined) {
      undoPlayed = undoPending = true
      if (undoTouched) undoLog.commit(flatNow(), { user: true, hold: playingPath() })
    } else {
      undoLog.commit(flatNow(), { user: sample !== undefined || undoTouched || (undoPlayed && !undoAuto), sample })
      undoPlayed = undoPending = false
      undoAuto = playing
    }
    undoTouched = false
    showUndo()
  }
  /** 待たずに数える（次の操作を始める直前・欄を出たとき）。見張りが止まっている間（保存待ち）の変化も拾う */
  function flushUndo() {
    if (undoPending || saveTimer !== undefined) commitUndo()
  }

  async function undoStep(dir: 'undo' | 'redo') {
    if (!undoLog || !loaded || reorder) return
    if (anyPlaying()) {
      // 動いている間に押した: 止めて、動いた分を数えてから戻す（サンプルが始めた ▶ は、サンプルを開いた段と一緒に戻る）
      flushUndo()
      const user = !undoAuto
      stopAllPlaying()
      undoLog.commit(flatNow(), { user })
    } else flushUndo()
    undoField = null
    const next = undoLog[dir === 'undo' ? 'past' : 'future'].at(-1)
    if (next?.graph) {
      if (!listGraphs().some((g) => g.id === next.graph)) {
        undoLog[dir === 'undo' ? 'past' : 'future'].pop()
        showUndo()
        return showUndoNote('もう片方のグラフは削除されています')
      }
      linkGraph(graphId, next.sample ?? '', dir === 'undo' ? 'future' : 'past', stepText(next, dir, {}))
      return reloadInto(() => setCurrent(next.graph!))
    }
    const got = undoLog.travel(dir)
    if (!got) return showUndo()
    applyState(got.target, got.step)
    undoLog.settle(flatNow())
    undoTouched = undoPending = undoPlayed = undoAuto = false
    showUndo()
    showUndoNote(stepText(got.step, dir, got.target))
    const back = got.step.patches.find((p) => p.path === 'rows#')
    if (!back) return
    const [from, to] = (dir === 'undo' ? [back.after, back.before] : [back.before, back.after]).map((t) => JSON.parse(t ?? '[]') as number[])
    const added = to.find((id) => !from.includes(id))
    await tick()
    if (added !== undefined) scrollJump(listEl.querySelector<HTMLElement>(`li[data-item-id="${added}"]`), { block: 'nearest' })
  }

  /** 保存した行 → 行（番号 id を保つと、写像・積分で参照していたほかの式も元の行を参照できる） */
  function revivedRow(si: SavedItem, id: number, ids: number[]): PlotItem {
    const { integralAutoHidden: _hidden, mapCoordRow, inlineRegionsShown: _inline, ...settings } = si
    const row = newItem(si.latex, { ...settings, ...restoredSettings(si), id, mapCoord: mapCoordRow === undefined ? undefined : ids[mapCoordRow] })
    if (row.rotation) Object.assign(row, fitRotation(row.rotation, row.center, space.dims))
    return row
  }

  /** ある行を、保存した形 si にする（変わった項目だけ） */
  function putRow(it: PlotItem, si: SavedItem, ids: number[]) {
    const fresh = revivedRow(si, it.id, ids) as unknown as Record<string, unknown>
    const row = it as unknown as Record<string, unknown>
    if (it.latex !== si.latex) {
      playPos.delete(it.id)
      turnPos.delete(it.id)
      setLatex(it, si.latex)
    }
    const now = { ...savedItem(it), multiRow: it.multiRow, mapCoord: it.mapCoord } as Record<string, unknown>
    const want = { ...si, mapCoord: fresh.mapCoord } as Record<string, unknown>
    const changed = [...new Set([...Object.keys(now), ...Object.keys(want)])].filter(
      (k) => !['latex', 'viewDef', 'mapCoordRow', 'integralAutoHidden', 'inlineRegionsShown', 'integralProgress'].includes(k) && JSON.stringify(now[k]) !== JSON.stringify(want[k]),
    )
    for (const k of changed) if (k !== 'looks') row[k] = fresh[k]
    if (changed.includes('looks')) putLooks(it, si)
    if (integralItem(it)) it.integralProgress = si.integralProgress ?? 1
    if (it.note !== undefined) return
    if (changed.includes('ranges')) it.rangeRowSynced = undefined
    if (changed.includes('fieldExprs')) {
      it.fieldState = undefined
      if (it.fieldExprs) evalItemFieldKeys(it, Object.keys(it.fieldExprs))
    }
    viewerFor(it.id)?.setStyle(it.id, it)
    if (changed.includes('visible')) {
      partnersChanged()
      recheckCoordConstants(it)
    }
    if (changed.includes('slider')) {
      updateSliderBounds()
      if (it.param) paramsChanged([it.param.name], it)
    }
    if (changed.includes('rotation') || changed.includes('rotGroup')) viewerFor(it.id)?.clearRotationTrail(it.id)
    // 色・濃さ・太さだけなら、計算し直さない
    const look = ['color', 'backColor', 'opacity', 'lineWidth', 'paintRange', 'valueColors', 'volumeLook', 'cutDepth', 'bands', 'visible', 'folder', 'rotRates', 'shadow', 'lines']
    if (changed.some((k) => !look.includes(k)) || (it.visible && it.stale)) schedule(it, 0)
    if (integralItem(it)) updateIntegral(it, 0)
  }

  /** 式の下のボタン・欄の見た目（rowLook.ts）を入れて、図へ渡す。積分の図は、putRow の終わりの updateIntegral が作り直す */
  function putLooks(it: PlotItem, si: SavedItem) {
    const frame = it.viewFrame
    Object.assign(it, restoredLooks(si.looks))
    if (it.viewFrame !== frame && it.scene?.frames) viewerFor(it.id)?.setSceneFrame(it.id, it.viewFrame ?? null)
    for (const x of items) {
      if (x.integralOf !== it.id) continue
      viewerFor(x.id)?.setLift(x.id, liftOf(x))
      if (x.curtain) viewerFor(x.id)?.setCurtain(x.id, it.integralUnroll ?? 0)
      if (x.auxFlatten) viewerFor(x.id)?.setMorph(x.id, it.integralFlatten ?? 0)
    }
  }

  /** 状態 target を画面に入れる。step はその段（変わった所） */
  function applyState(target: Flat, step: Step) {
    const { state: s, ids } = unflatten(target)
    const hit = (re: RegExp) => step.patches.some((p) => re.test(p.path))
    clearPick()
    // 積分の図・描いた範囲のうち、出していなかったものを消す（消すときの「元の式を表示に戻す」は、行の表示を戻すので要らない）
    const drawn = new Set((s.integralsShown ?? []).map((k) => ids[k]))
    for (const it of listed()) {
      const view = drawn.has(it.id) ? undefined : integralItem(it)
      if (!view) continue
      hiddenForIntegral.delete(it.id)
      removeItem(view)
    }
    if (hit(/^folders/)) folders = s.folders ?? []
    if (hit(/^groups/)) groups = s.groups ?? []
    if (hit(/^g\/rotRates$/)) rotRates = savedRates(s.rotRates)
    if (hit(/^coordSystems/)) coordSystems = s.coordSystems ?? []

    // 次元・表示範囲・切り方・細かさ
    if (hit(/^space\/(dims|axes)$/)) viewer?.clearRotationTrails()
    if (hit(/^space\//)) {
      space = { ...s.space }
      planeError = ''
      slicePos.clear()
    }
    if (hit(/^domain\//)) {
      domain = { ...s.domain }
      domainError = ''
    }
    resolution = s.resolution
    implicitResolution = s.implicitResolution
    findSmall = s.findSmall ?? false
    perspective = s.perspective
    measuring = s.measuring === true
    compare = savedCompare(s.compare)
    dark = s.dark
    if (hit(/^g\/fieldExprs$/)) {
      fieldExprs = { ...(s.fieldExprs ?? {}) }
      fieldState = {}
      domainExprNote = ''
    }

    // 行: 消す・足す・並べる・変わった項目を入れる
    const rows = new Map(listed().map((it) => [it.id, it]))
    if (hit(/^rows#$/)) {
      for (const [id, it] of rows) {
        if (ids.includes(id)) continue
        playingParams = playingParams.filter((x) => x !== id)
        removeItem(it)
      }
      items = [...ids.map((id, k) => rows.get(id) ?? revivedRow(s.items[k], id, ids)), ...items.filter(isAux)]
      noteLayoutShift()
    }
    const touched = new Set(step.patches.flatMap((p) => /^row\/(\d+)\//.exec(p.path)?.[1] ?? []).map(Number))
    for (const it of listed()) {
      const k = ids.indexOf(it.id)
      if (k < 0) continue
      if (rows.has(it.id)) {
        if (touched.has(it.id)) putRow(it, s.items[k], ids)
        continue
      }
      if (it.fieldExprs) evalItemFieldKeys(it, Object.keys(it.fieldExprs))
      const folder = folders.find((f) => f.id === it.folder)
      if (folder) folder.collapsed = false
      if (it.note === undefined) schedule(it, 0)
      for (const x of items) if (x.mapCoord === it.id) schedule(x, 0)
    }

    // 「定義を開く」の「元に戻す」（足した行がそろってから）
    for (const it of listed()) {
      const want = s.items[ids.indexOf(it.id)]?.definition
      if (JSON.stringify(savedDefinition(it)) !== JSON.stringify(want)) it.definition = restoredDefinition(want, it, listed())
    }

    // 積分の範囲・図
    // 書いていなかった範囲は、段の前後どちらかにある名前だけを空に戻す（保存する状態には、使っている範囲だけが入る）
    for (const p of step.patches) {
      if (p.path !== 'g/regions') continue
      const names = [p.before, p.after].flatMap((t) => Object.keys(JSON.parse(t ?? '{}') as Record<string, string>))
      for (const name of new Set(names)) if ((regions[name] ?? '') !== (s.regions?.[name] ?? '')) setRegion(name, s.regions?.[name] ?? '')
    }
    const reversed = s.reversedRegions ?? []
    for (const name of new Set([...reversedRegions, ...reversed])) if (reversedRegions.includes(name) !== reversed.includes(name)) setRegionReversed(name, reversed.includes(name))
    const areas = new Set([
      ...(s.regionsShown ?? []),
      ...s.items.flatMap((si, k) => restoredInlineIndices(si.inlineRegionsShown, inlineRegions(si.latex).length).map((j) => inlineKey(ids[k], j))),
    ])
    for (const it of items.filter((x) => x.regionName !== undefined && !areas.has(x.regionName))) removeItem(it)
    for (const name of areas) showRegion(name)
    s.items.forEach((si, k) => {
      const it = items.find((x) => x.id === ids[k])
      if (!it) return
      if (drawn.has(it.id) && !integralItem(it)) {
        it.integralProgress = si.integralProgress ?? 1
        showIntegral(it)
      }
      if (si.integralAutoHidden) hiddenForIntegral.add(it.id)
      else hiddenForIntegral.delete(it.id)
    })

    // 画面: 範囲・2D と 3D・切る面が変わったら、開くときと同じ順に置き直す
    const camera = hit(/^(domain\/|space\/(dims|axes|flat\w*)$|g\/(flat|ndView\S*|flatSlice|aspect2d|log2d|deep)$)/)
    if (camera) {
      flatSlice = s.flatSlice ?? false
      aspect2d = savedAspect(s.aspect2d)
      log2d = savedLog(s.log2d)
      linearRange = [null, null]
      if (deepFrame) setDeepFrame(null)
      viewer?.clearPoi()
      viewer?.setAspect(aspect2d)
      ndView = parseView(s.ndView)
      lastNd = parseView(s.ndKept) ?? lastNd
      if (flat !== (s.flat ?? false)) setFlat(s.flat ?? false)
      viewer?.setLogs(logNow())
      // 断面の位置・傾きだけなら、画面は動かさない
      const still = (t: string | undefined) => JSON.stringify(Object.entries(JSON.parse(t ?? '{}')).map(([id, st]) => [id, { ...(st as object), pos: 0 }]))
      const turned = step.patches.some((p) => p.path === 'space/flatCoordState' && still(p.before) !== still(p.after))
      const refit = step.sample !== undefined || (flat && (turned || hit(/^(domain\/|space\/(axes|flatPlane|flatCoord)$|g\/(flat|flatSlice|aspect2d|log2d|deep)$)/)))
      // 2D の計算する範囲は、画面が跳んだときに決め直す（跳ばないのに消すと、設定の箱だけで計算してしまう）
      if (refit || !flat) surfaceRearranged(refit)
      else {
        syncViewerFlatPos()
        void refreshSurfaceShape()
      }
      if (!flat) viewer?.fitDomainIfNeeded()
      else if (refit) {
        const view = savedView2d(s.view2d)
        if (view) viewer?.setFlatView(view, true)
        savedView = VIEW2D ? view : undefined
        const deep = savedDeep(s.deep)
        if (VIEW2D && deep) openDeep(deep)
        syncViewerFlatPos()
      }
      tiltChanged()
    }
    viewer?.setPerspective(cameraStrength())
    if (JSON.stringify(cut) !== JSON.stringify(s.cut) && s.cut) void setCut(s.cut)
    if (hit(/^g\/region$/)) openRegion(s.region)
    if (hit(/^(space\/|coordSystems|groups|domain\/|g\/(resolution|implicitResolution|findSmall|ndView|measuring|region$))/)) {
      refreshCoordGrids()
      updateSpaceRangeErrors()
      replotAll(0)
      for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
    }
    if (hit(/^g\/fieldExprs$/)) updateFieldExprs()
    shadowId = items.find((it) => it.shadow?.open)?.id ?? null
    if (shadowId !== null && hit(new RegExp(`^row/${shadowId}/shadow/`))) shadowCard?.load(items.find((it) => it.id === shadowId)?.shadow)
  }

  /** 文字を打つ欄か（スライダー・チェックの input は入れない） */
  const typesText = (el: Element | null): el is HTMLElement =>
    el instanceof HTMLElement && (el.tagName === 'MATH-FIELD' || el.tagName === 'TEXTAREA' || (el instanceof HTMLInputElement && !/^(range|checkbox|radio|color|button)$/.test(el.type)))
  const touchUndo = () => {
    undoTouched = true
    undoTouchedAt = performance.now()
  }
  /** 打ちかけの欄（ブラウザーの「元に戻す」が先。数式の欄は、その欄が覚えている段で見る） */
  let typedField: Element | null = null

  /** Ctrl+Z・Ctrl+Shift+Z・Ctrl+Y（Mac は ⌘）なら戻す・やり直す。入力欄の中の文字は、その欄が先 */
  function undoKey(e: KeyboardEvent): boolean {
    const key = e.key.toLowerCase()
    if (!(e.ctrlKey || e.metaKey) || e.altKey || e.isComposing || (key !== 'z' && !(key === 'y' && !e.shiftKey))) return false
    const dir = key === 'y' || e.shiftKey ? 'redo' : 'undo'
    if (graphsOpen || conflict || !undoLog) return true
    const el = document.activeElement
    if (el?.tagName === 'MATH-FIELD') {
      const field = el as unknown as { canUndo(): boolean; canRedo(): boolean }
      if (dir === 'undo' ? field.canUndo() : field.canRedo()) return true
    } else if (typesText(el) && el === typedField) return true
    e.preventDefault()
    e.stopImmediatePropagation()
    void undoStep(dir)
    return true
  }

  window.addEventListener('pointerdown', (e) => {
    // 数式キーボードのキーは、欄に打っているのと同じ
    const typing = (e.target as Element | null)?.closest?.('.ML__keyboard')
    if (!typing && !undoHeld) {
      undoField = null
      flushUndo()
      undoHeld = true
    }
    touchUndo()
  }, true)
  for (const ev of ['pointerup', 'pointercancel', 'blur'] as const) {
    window.addEventListener(ev, (e) => {
      if (e.type === 'blur' && e.target !== window) return
      undoHeld = false
      if (undoPending) undoTimer ??= setTimeout(settleUndo, UNDO_SETTLE)
    }, true)
  }
  window.addEventListener('keydown', (e) => {
    if (undoKey(e) || ['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return
    const el = document.activeElement
    if (typesText(el)) {
      if (e.key === 'Enter') flushUndo()
      undoField = e.key === 'Enter' ? null : el
    } else if (performance.now() - undoTouchedAt > UNDO_SETTLE) flushUndo() // 前の操作の結果で後から変わった分は、前の段に（続けて押したキーは 1 段）
    touchUndo()
  }, true)
  for (const ev of ['input', 'change', 'click', 'wheel', 'drop', 'paste'] as const) {
    window.addEventListener(ev, (e) => {
      const el = e.target as Element | null
      if (ev === 'input' && typesText(el)) undoField = typedField = el
      if (ev === 'change' && el === typedField) typedField = null
      touchUndo()
    }, { capture: true, passive: true })
  }
  // 欄を出たら、打った分を 1 段に（出るときに値が決まる欄もあるので、その後で）
  window.addEventListener('focusout', (e) => {
    if (e.target === typedField) typedField = null
    if (e.target !== undoField) return
    undoField = null
    setTimeout(flushUndo, 0)
  }, true)

  // ---- スマホ用: 下から引き出すシート ----
  //
  // 幅の狭い画面では、式の一覧をグラフの上に重なるシートにする。
  // 上端のつまみをドラッグすると高さが変わり、指を離すと 3 段階（たたむ / 半分 / 全体）のどれかに収まる。
  // つまみをタップすると「たたむ ⇔ 半分」を切り替える。

  // ---- PC 用: 式の一覧の幅 ----
  // 長い式が欄に収まらないとき、右の端をドラッグして広げられる。幅はこのブラウザに覚える
  const PANEL_WIDTH_KEY = 'graphploter:panelWidth'
  let panelWidth = $state<number | null>(
    (() => {
      try {
        const w = Number(localStorage.getItem(PANEL_WIDTH_KEY))
        return w >= 300 ? w : null
      } catch {
        return null
      }
    })(),
  )
  let widthDrag = $state<{ startX: number; startW: number } | null>(null)

  function setPanelWidth(w: number | null) {
    panelWidth = w === null ? null : Math.round(Math.min(Math.max(w, 300), window.innerWidth * 0.7))
    try {
      if (panelWidth === null) localStorage.removeItem(PANEL_WIDTH_KEY)
      else localStorage.setItem(PANEL_WIDTH_KEY, String(panelWidth))
    } catch {
      // 保存できない環境では、このページを開いている間だけ覚える
    }
  }
  function widthDown(e: PointerEvent) {
    const panel = (e.currentTarget as HTMLElement).parentElement!
    widthDrag = { startX: e.clientX, startW: panel.getBoundingClientRect().width }
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
    e.preventDefault()
  }
  function widthMove(e: PointerEvent) {
    if (widthDrag) setPanelWidth(widthDrag.startW + e.clientX - widthDrag.startX)
  }
  function widthUp() {
    widthDrag = null
  }

  let preferredSheetExtent = $state<number | null>(null)
  let expandedSheetExtent: number | null = null
  let windowHeight = $state(window.innerHeight)
  // シートの上端が動くのは、つまみ（ドラッグ・タップ・矢印キー）とキーボードの開閉（と窓の大きさ）だけ（文書 24 の D2）。
  // キーボードを閉じた時の高さ（preferredSheetExtent。画面の下端から）と、開いた時のシートの高さ（keyboardSheetHeight。
  // キーボードの上端から）を別々に覚え、開閉のたびに同じ所に止める。開いた時の高さは、つまみで動かすまでは初めて開いた時の高さ
  // （閉じた時のシートの上端がキーボードより上なら、そこのまま。低ければ入力欄が見える 176 px）で、初めて閉じた時に覚える
  // （前は閉じるたびに忘れ、閉じた時の高さから決め直していた）
  let keyboardSheetHeight = $state<number | null>(null)
  let keyboardHeight = $state(0)
  // geometrychange だけでは、出したまま向きを変えた後の高さが届かない（watchKeyboardOcclusion の説明）
  onMount(() => watchKeyboardOcclusion((h) => {
    if (!h && keyboardHeight > 0 && keyboardSheetHeight === null && narrow.matches) keyboardSheetHeight = sheetHeight
    keyboardHeight = h
  }))
  /** キーボードを開いた時のシートの高さの初め・設定のカードの低いほうの限り（入力欄と数行が見える） */
  const KEYBOARD_SHEET_MIN = 176
  const defaultSheetExtent = $derived(Math.max(64, Math.round(windowHeight * 0.36)))
  const maxSheetExtent = $derived(Math.max(64, windowHeight - 120))
  // 開いた直後は入力欄を見せ、手動ではつまみの高さまで縮められる。
  const normalExtent = $derived(preferredSheetExtent ?? defaultSheetExtent)
  const sheetExtent = $derived(clampSheetExtent(keyboardHeight > 0
    ? keyboardHeight + (keyboardSheetHeight ?? Math.max(KEYBOARD_SHEET_MIN, normalExtent - keyboardHeight))
    : normalExtent))
  const sheetHeight = $derived(Math.max(0, sheetExtent - keyboardHeight))
  // スマホの設定のカードはシートと同じ所に重ねる（開閉でシート・グラフの下端を動かさない。D2）。
  // シートが低い（つまみだけに縮めた）ときだけ、KEYBOARD_SHEET_MIN までシートより上に出る
  const settingsHeight = $derived(Math.max(0, Math.min(Math.max(sheetHeight, KEYBOARD_SHEET_MIN), maxSheetExtent - keyboardHeight)))

  const narrow = window.matchMedia('(max-width: 560px), (max-width: 720px) and (min-height: 501px)')
  /** 設定を開いているか */
  let settingsOpen = $state(false)
  const graphBottom = $derived(settingsOpen ? Math.max(sheetExtent, settingsHeight + keyboardHeight) : sheetExtent)
  // 画面全体のタップの守り（ML3・lib/tapGuard.ts）に、配置が動いた時刻を知らせる。
  // キーボードの開閉はどの並びでも、シートの上端・グラフの下端はスマホの並びだけ（PC では動かないので知らせない）
  let layoutSeen = ''
  $effect(() => {
    const key = `${keyboardHeight}|${narrow.matches ? `${sheetExtent}|${graphBottom}` : ''}`
    if (layoutSeen && key !== layoutSeen) noteLayoutShift()
    layoutSeen = key
  })

  function clampSheetExtent(extent: number) {
    return Math.min(maxSheetExtent, Math.max(keyboardHeight + 64, extent))
  }

  function resizeSheet(extent: number) {
    const next = clampSheetExtent(extent)
    if (keyboardHeight > 0) keyboardSheetHeight = Math.max(64, next - keyboardHeight)
    else preferredSheetExtent = next
  }

  function toggleSheet() {
    // キーボードを出しているときのタップは、キーボードを閉じるだけ（シートは閉じた時の覚えた高さへ。D2）。
    // 前は閉じると同時に、シートをつまみだけに縮める・広げるもしていた（2 つ動いて、どこに止まるか分かりにくい）
    if (keyboardHeight > 0) {
      window.mathVirtualKeyboard.hide()
      return
    }
    if ((preferredSheetExtent ?? defaultSheetExtent) <= 64) {
      preferredSheetExtent = expandedSheetExtent
    } else {
      expandedSheetExtent = preferredSheetExtent
      preferredSheetExtent = 64
    }
  }

  let drag: { pointerId: number; startY: number; startExtent: number; moved: boolean } | null = null

  function sheetDown(e: PointerEvent) {
    if (!narrow.matches || e.button !== 0 || drag) return
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
    // つまみを触っても編集中の数式からフォーカスを外さず、キーボードを開いたまま動かす。
    e.preventDefault()
    drag = { pointerId: e.pointerId, startY: e.clientY, startExtent: sheetExtent, moved: false }
  }

  function sheetMove(e: PointerEvent) {
    if (drag?.pointerId !== e.pointerId) return
    const dy = e.clientY - drag.startY
    if (Math.abs(dy) > 4) drag.moved = true
    if (!drag.moved) return
    viewer?.setSheetDragging(true)
    resizeSheet(drag.startExtent - dy)
  }

  function sheetUp(e: PointerEvent) {
    if (drag?.pointerId !== e.pointerId) return
    viewer?.setSheetDragging(false)
    if (!drag.moved && e.type === 'pointerup') toggleSheet()
    drag = null
  }

  function sheetKey(e: KeyboardEvent) {
    if (!narrow.matches || e.target !== e.currentTarget) return
    if (e.key === 'Enter' || e.key === ' ') toggleSheet()
    else if (e.key === 'ArrowUp') resizeSheet(sheetExtent + 32)
    else if (e.key === 'ArrowDown') resizeSheet(sheetExtent - 32)
    else return
    e.preventDefault()
  }

  // ---- 設定（ボタンで項目の一覧を出し、選んだ項目だけを表示する）----

  type SettingsCat = 'dims' | 'rotate' | 'coords' | 'range' | 'detail' | 'look' | 'control' | 'cut' | 'save' | 'help'
  const SETTINGS_CATS: { id: SettingsCat; icon: string; label: string; desc: string }[] = [
    { id: 'rotate', icon: '⟳', label: '回転', desc: '全体・グループごとの回転と再生' },
    { id: 'dims', icon: '⧉', label: '次元', desc: '4次元以上、表示する座標と断面' },
    { id: 'coords', icon: '◍', label: '座標系', desc: '極座標・球座標・自作の座標系と、直交座標からの移行' },
    { id: 'range', icon: '⬚', label: '表示範囲', desc: 'x, y, z の最小値・最大値' },
    { id: 'detail', icon: '▦', label: '細かさ', desc: '曲面・陰関数の細かさ、重ねる枚数' },
    { id: 'look', icon: '◎', label: '見え方', desc: '動かしている間の画質、遠近感、視点のリセット、背景' },
    { id: 'control', icon: '✥', label: '操作', desc: 'マウスの操作モード A / B、グラフを押したら値を出す' },
    { id: 'cut', icon: '✂', label: '切り口', desc: '立体を平面で切る' },
    { id: 'save', icon: '⇪', label: '保存・共有', desc: 'グラフの一覧、共有リンク、最初の状態に戻す' },
    { id: 'help', icon: '?', label: '書き方のヒント', desc: '式の書き方と操作' },
  ]
  let settingsCat = $state<SettingsCat | null>(null)
  /** 回転の設定で表示しているグループ */
  let rotTab = $state(GLOBAL_GROUP)

  function closeSettings() {
    settingsOpen = false
    settingsCat = null
  }

  /** 式の ⚙ の［この中だけを表示］: その行の条件を表示範囲の形にする（行の図は隠す）。等号の行は、設定の欄で ≤ か ≥ を選ぶ */
  function regionFromRow(item: PlotItem) {
    setRegionSpec({ ...regionSpec, center: [...regionSpec.center], shape: 'formula', formula: item.latex })
    if (item.visible) toggle(item)
    settingsCat = 'range'
    settingsOpen = true
  }

  /** 式の ⚙ の「回転」から、そのグループの回転の設定を開く（この式だけの回転なら全体のタブ） */
  function openRotation(gid: number) {
    rotTab = gid < 0 ? GLOBAL_GROUP : gid
    settingsCat = 'rotate'
    settingsOpen = true
  }

  // ---- 計算の依頼 ----

  // 式ごとの「最新の依頼番号」。古い依頼の結果が後から届いても無視するため。
  const latest = new Map<number, number>()
  // 入力中に毎回計算しないよう、少し待ってから計算する（デバウンス）
  const timers = new Map<number, ReturnType<typeof setTimeout>>()
  // 計算中の式。計算中にもう一度頼まれたら、終わってから最新の状態でもう1回だけ計算する
  // （スライダーを動かし続けても、依頼が溜まって遅れないように）
  const running = new Set<number>()
  const again = new Set<number>()
  /** 最後に計算を頼んだ・計算が終わった時刻（ベンチマークが、計算が全部終わるのを待つのに使う） */
  let lastPlotActivity = 0
  /** 計算を頼む予定があって、まだ始まっていない式（通して再生（IV6）が、図が描けるのを待つのに使う） */
  const pendingPlot = new Set<number>()
  /** 待ち時間 0 のタイマーが待っている行 */
  const soonTimers = new Set<number>()

  /**
   * keepVolume: 鍵（式・パラメータ・設定の箱など。SL5）を変えない頼み直し（断面の位置・画面の範囲・止まったときの細かい描き直し）。
   * それ以外は、依頼を作るまで、ためた格子の層を出さない（次のコマに古い格子の絵が出ないように）
   */
  /** 行の文が今の形になったのを見た順番と、行を頼んだ順番（どちらも同じ番号の並び。[`defsChanged`] の since） */
  let turn = 0
  const textSeen = new Map<number, { latex: string; at: number }>()
  const askedAt = new Map<number, number>()

  function schedule(item: PlotItem, delay = 200, keepVolume = false) {
    lastPlotActivity = performance.now()
    if (textSeen.get(item.id)?.latex !== item.latex) textSeen.set(item.id, { latex: item.latex, at: ++turn })
    if (!keepVolume && volumes.has(item.id)) {
      volumeSuspect.add(item.id)
      viewerFor(item.id)?.showSliceVolume(item.id, false)
    }
    // 断面の積み重ね（SL9）も同じ: 依頼を作るまで出さない
    if (!keepVolume && flowStacks.has(item.id)) {
      flowSuspect.add(item.id)
      viewerFor(item.id)?.showFlowStack(item.id, false)
    }
    pendingPlot.add(item.id)
    // すぐ（0 ms）の頼みがもう待っているなら付け直さない（計算は始めるときの値を使うので、早い方で足りる）。付け直すと、▶ を 3 つ動かして
    // いる間に誤りの行が何度も頼まれて、いつまでも計算されなかった（s の行を足しても「変数 's' はここでは使えません」が残った）
    if (delay === 0 && soonTimers.has(item.id)) return
    clearTimeout(timers.get(item.id))
    if (delay === 0) soonTimers.add(item.id)
    else soonTimers.delete(item.id)
    timers.set(item.id, setTimeout(() => {
      soonTimers.delete(item.id)
      replot(item)
    }, delay))
  }

  // ---- 操作中は粗く計算する ----
  // スライダーや複素平面を動かしている間・回転を再生している間は、式ごとに測った計算時間から、
  // 1回の計算が持ち時間（12 ms）に収まる細かさで計算する（lib/budget.ts。軽い式は細かいまま）。
  // 指を離したら、粗く計算した式だけを細かく計算し直す。
  let pointerOnControl = false
  /** グラフの上で点（取っ手）を動かしている間（文書 6 の N4。スライダーを動かしているのと同じく粗く描く） */
  let draggingHandle = false
  /** 小窓の点がカーソルに追従して動いている間（最後の動きから 150 ms。文書 18 の PP2。ドラッグと同じく粗く描く） */
  let paneMoving = false
  const coarseItems = new Set<number>()
  /** 式ごとの計算時間の見積もり */
  // 同じ式でも 3D の体積と 2D の断面では格子の次元も点数も違う。
  const flatBudget = new Budget()
  const spaceBudget = new Budget()
  function releaseItemCaches(id: number) {
    clearTimeout(timers.get(id))
    timers.delete(id)
    soonTimers.delete(id)
    paneHandles.delete(id)
    pendingPlot.delete(id)
    probedNames.delete(id)
    sheetCheck.forget(id)
    sentParams.delete(id)
    textSeen.delete(id)
    askedAt.delete(id)
    derivedCost.delete(id)
    latest.delete(id)
    again.delete(id)
    fineNext.delete(id)
    flatBudget.forget(id)
    spaceBudget.forget(id)
    releasePlot(id)
  }
  /** 式ごとの、最後の計算で細かさに掛けた倍率（切り口のふたも同じ倍率にする） */
  const lastScale = new Map<number, number>()
  /** 2段階の表示: 粗い版を出した後、続けて細かく計算する式 */
  const fineNext = new Set<number>()
  /**
   * 前の返事が「点を使い回して射影だけし直した」ものだった式（回転の再生・回転角のドラッグ中の、媒介変数表示・回した陽関数）。
   * こうした式は、点を一度細かく計算すれば、あとは回しても計算し直さない。操作中でも細かさを下げずに計算する
   * （下げると、操作が終わるまで粗い形のまま回すことになる）
   */
  const reusable = new Set<number>()
  /** reusable のために、操作中でも細かく計算し直した式（その返事は使い回しではないが、次からは使い回せる） */
  const upgrading = new Set<number>()
  /**
   * 操作中に細かいまま頼んだのに、使い回しでなく作り直しになった式（1 回目）。2 回続いたら reusable から外す。
   * 3 次元の回転を回すだけで描いている途中に 4 次元の回転（表示していない座標が絡む回転）を始めると、
   * 毎コマ作り直しになるのに、細かさを下げずに頼み続けて激重になっていた
   */
  const upgradeMissed = new Set<number>()
  /**
   * 形が変わり続けている間（スライダー・点のドラッグ・再生）。この間の計算の依頼は粗く（PLOT_NO_REFINE・持ち時間の細かさ）、止まったら細かく頼み直す。
   * 2D の画面を動かしているだけ（viewMoving）は入れない（2026-12-08）: 形は変わらないので、前の形をそのまま動かして見せ、
   * 新しい範囲は細かいまま頼んで、届いたら差し替える（粗い形で置き換えると、動かすたびに形がぼろぼろになっていた）
   */
  const shapeChanging = () => shadowMoving || ndTouring || pointerOnControl || draggingHandle || paneMoving || anyRotPlaying() || playingParams.length > 0 || playingSlices.length > 0 || playingFlat || playingTilt || playingIntegral.length > 0
  const isCoarse = () => shapeChanging() || viewMoving

  function refine() {
    viewer?.setBusy(isCoarse())
    if (isCoarse()) return
    for (const it of items) if (coarseItems.has(it.id) || flatPosStale.has(it.id)) schedule(it, 0, !sliceStale.has(it.id))
    flatPosStale.clear()
    resumeSlicePoi()
    // 表示していない座標の速い道（SL5 の 5）で頼まなかった式（隠したメッシュ・説明・注目する点を今の値で作り直す）
    for (const it of items) if (sliceStale.has(it.id)) schedule(it, 0)
    sliceStale.clear()
  }

  // ---- 2D: 画面の範囲で計算し直す（文書 10 の VW2）----
  // 2D では、計算エンジンに渡す横・奥の範囲を、設定の表示範囲ではなく「画面の範囲 V を 1.5 倍に広げた計算する範囲 R」にする（2.1・2.2）。
  // 少しの移動では頼まない（余白の中）。動かしている間は粗く、止まったら細かく。画素ごとに描けている式は、動かしている間は頼まない。
  // D16: いつも入（VW3 で既定を入にした）。`?view2d=0` のときだけ前の動き（R = 設定の表示範囲。目盛りも前の動き）。
  // 画面で変えてはいけない所（2.3）は VW3 で直した: 常微分方程式・流れの絵の止める箱は設定の箱も合わせた箱（home）、
  // ベクトル場の矢印は平面に固定した格子（arrows.view）、積分の図の矢印の長さ・自動の座標系の半径・座標系の追従は R（shownAxes）

  /** 画面の範囲で計算し直す 2D か（`?view2d=0` でなければ入。目盛り（VW1）と同じ決まり） */
  const VIEW2D = view2dRecompute()
  /** 計算する範囲 R と、画像の層の式の範囲（flatView.ts） */
  const flatCompute = new FlatCompute()
  /** 今の 2D の画面の範囲（VW4 の設定の欄にも出す） */
  let viewRect: Rect | null = null
  /** 止まった・跳んだときの 2D の画面の範囲（設定の「表示範囲」の欄の「今の画面」。毎コマは変えない。VW4） */
  let shownRect = $state.raw<Rect | null>(null)
  /**
   * 保存する 2D の画面（VW4・D11）。利用者が拡大・移動して止めたときに決め、跳んだ（⟲・2D への切り替え・平面の切り替え・表示範囲の欄・サンプル）ら無しに戻す
   * （無しなら設定の箱の長方形で開く）。開き直したときは保存したものをそのまま使い、測り直した最後の桁のずれでは書き換えない
   */
  let savedView = $state.raw<View2d | undefined>(undefined)
  /** 2D の縦の倍率（文書 25 の FV23a）。縦の 1 目盛りが、横の 1 目盛りの何倍の長さに映るか。長さで開いた座標面と 3D では使わない */
  let aspect2d = $state(1)
  /** 「合わせる」が何もできなかった理由 */
  let aspectNote = $state('')

  /** 縦の倍率を変える（画面の中心と横の幅はそのまま） */
  function setAspect2d(a: number) {
    if (!Number.isFinite(a) || a <= 0) {
      aspectNote = '倍率は 0 より大きい数にしてください'
      return
    }
    aspectNote = ''
    if (a === aspect2d) return
    // 動かして保存してある画面は、同じ所・同じ横の幅のまま縦の長さだけが変わる
    const kept = savedView && { ...savedView, height: (savedView.height * aspect2d) / a }
    aspect2d = a
    if (flat && deepFrame) setDeepFrame(null) // 深い拡大は縦横が同じときだけ
    // 縦の範囲だけが変わる。計算する範囲は横の幅で見ているので、必ず作り直す
    flatCompute.reset()
    viewer?.setAspect(a)
    if (kept) savedView = kept
    if (flat) replotAll(0)
  }

  /** 2D の対数の軸（文書 25 の FV23b。横・縦）。範囲の欄・保存する表示範囲は本当の値、画面（savedView も）は log₁₀ の値 */
  let log2d = $state<LogAxes>(LINEAR)
  /** 対数にするときに 0 以下があって置き換えた範囲（[前の範囲, 置き換えた範囲]）。手で変えていなければ、ふつうの軸に戻したときに戻す */
  let linearRange: [[number, number][] | null, [number, number][] | null] = [null, null]

  /** 今の図に効いている対数の軸（2D の xy 平面だけ。3D・ほかの平面・座標面・斜めの断面では、設定を持ったまま使わない） */
  function logNow(on = flat): LogAxes {
    return on && VIEW2D && planeOf(space) === 2 && !surfaceSys() && !tiltActive() ? log2d : LINEAR
  }
  // 平面・切り口・座標面を変えて、効くかどうかが変わったとき（範囲と依頼は、変えた所が置き直す）
  $effect(() => {
    const l = logNow()
    if (loaded) viewer?.setLogs(l)
  })

  /** 横（0）・縦（1）の軸を、対数（on）かふつうにする。0 以下を含む範囲は正の範囲に置き換え、縦横が画面に収まる倍率にする */
  function setLogAxis(k: 0 | 1, on: boolean) {
    if (log2d[k] === on) return
    const next: [boolean, boolean] = [log2d[0], log2d[1]]
    next[k] = on
    const a = k === 0 ? 'x' : 'y'
    const now: [number, number] = [domain[`${a}min`], domain[`${a}max`]]
    const kept = linearRange[k]
    let to = now
    if (on) {
      to = positiveRange(...now)
      linearRange[k] = to[0] === now[0] && to[1] === now[1] ? null : [now, to]
    } else {
      if (kept && kept[1][0] === now[0] && kept[1][1] === now[1]) to = kept[0]
      linearRange[k] = null
    }
    if (deepFrame) setDeepFrame(null)
    if (to !== now) dropDomainExprs()
    log2d = next
    domain[`${a}min`] = to[0]
    domain[`${a}max`] = to[1]
    domainError = ''
    aspectNote = ''
    // 両方が対数なら 1 桁の長さをそろえる（べきの傾きがそのまま見える）。片方だけなら、範囲の箱が画面に入る倍率
    const d = logDomain(domain, next)
    const [w, h] = viewer?.viewSize() ?? [1, 1]
    aspect2d = next[0] === next[1] ? 1 : niceAspect(((d.xmax - d.xmin) * h) / (w * (d.ymax - d.ymin)))
    flatCompute.reset()
    savedView = undefined
    viewer?.setLogs(logNow())
    viewer?.setAspect(aspect2d)
    viewer?.setDomain(viewerDomain(), true)
    if (flat) replotAll(0)
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
  }

  /** 対数の軸の範囲の端が 0 以下か（欄 key の値 v） */
  const outsideLog = (key: string, v: number) => v <= 0 && ((key.startsWith('x') && logNow()[0]) || (key.startsWith('y') && logNow()[1]))
  const LOG_POSITIVE = '対数の軸の範囲は、0 より大きい数にしてください'

  /** 今の横の範囲に映っている図形が縦いっぱいに入るように、縦の倍率と表示範囲を決める */
  function fitAspect2d() {
    const r = viewer?.flatView()
    const ys = r && viewer?.heightOfPlots(r.x0, r.x1)
    const to = ys ? fitAspect(r, viewer!.aspectNow(), ys[0], ys[1]) : null
    if (!to) {
      aspectNote = ys ? '図形に縦の幅がないので、合わせられません' : '今の画面に、合わせる図形がありません'
      return
    }
    setAspect2d(to.aspect)
    dropDomainExprs()
    domain = domainWithView(domain, to.view, planeOf(space), logNow())
    domainError = ''
    viewer?.setDomain(viewerDomain(), true)
    replotAll(0)
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
  }

  /** 開くときに読んだ 2D の画面（restore → 開く処理の最後で Viewer に置く） */
  let restoredView: View2d | undefined

  // ---- 深い拡大（文書 3 の K1・D8。lib/deepView.ts）----
  // 2D 表示で脱出時間の式があり、止まった画面の幅が 10⁻¹² より細かくなったら入り、10⁻¹⁰ より粗くなったら出る。
  // 深い拡大の間、画面の座標は「中心の 10 進の文字列からのずれ ÷ 10^k」。止まるたびに中心を作り直して置き直す（絵は動かない）。
  // フラクタル以外の式は描かず（計算もしない。定義・スライダーの行は計算する）、画面の左下に中心・幅・説明を出す
  /** 深い拡大の座標（深い拡大の間だけ） */
  let deepFrame = $state.raw<DeepFrame | null>(null)
  /** 深い拡大の間の、止まった画面の幅・高さ（深い拡大の座標。隅の表示・保存） */
  let deepSize = $state.raw<{ w: number; h: number } | null>(null)
  /** 返事で分かった脱出時間の行 */
  let escapeIds = $state.raw<Set<number>>(new Set())
  /** 脱出時間の行のうち、規則が多項式でない行（深い拡大の摂動法が使えないので、入らない。文書 3 の K2） */
  let noDeepIds = $state.raw<Set<number>>(new Set())
  /** 開くときに読んだ深い拡大（restore → 開く処理の最後で置く） */
  let restoredDeep: DeepSaved | undefined
  /** 深い拡大の画面を開き直している最中（その跳びでは深い拡大をやめない） */
  let deepJumping = false
  /** 画面のスレッドの WASM が使えるか（中心の桁をそろえて出す。開いた直後はまだ） */
  let deepWasm = $state(false)
  /** 深い拡大を GPU で描く進み具合（文書 3 の K3。Viewer の onDeepProgress。層が無ければ null） */
  let deepProgress = $state.raw<{ pct: number | null; done: boolean; ms: number; red: number; plain: boolean } | null>(null)
  /** ?debug=1: リベースの回数が 1,000 を超えた画素を数えて出す（Viewer が赤く塗る） */
  const deepDebug = typeof location !== 'undefined' && new URLSearchParams(location.search).get('debug') === '1'
  /** 深い拡大の枠の進み具合の行（深い拡大の間はいつも 1 行。行が出たり消えたりして枠の高さが変わらないように） */
  const deepProgressText = $derived.by(() => {
    if (!deepText) return ''
    const p = deepProgress
    const red = deepDebug && p ? `・リベース 1,000 回超え ${p.red.toLocaleString()} 画素` : ''
    if (!p) return viewer?.deepGpuOk() === false ? 'GPU で描けないので、CPU で粗く描きます' : '深い拡大を計算中'
    if (p.done) return `描き終わり（${(p.ms / 1000).toFixed(1)} 秒）${red}`
    return `深い拡大を計算中 ${p.pct ?? 0}%${red}`
  })
  /** 脱出時間の行か（文字で見分ける。返事の前でも。escape は @escape になる）。小窓の行（文書 18 の PP4）は本体の深い拡大に数えない */
  const isEscapeLine = (it: PlotItem) => /\\operatorname\{escape\}/.test(it.latex) && placed.get(it.id) !== 'pane'
  /**
   * 深い拡大に入れる 2D か（2D 表示・画面で計算し直す・xy 平面・座標面でない・見えている脱出時間の行がある）。
   * 行の誤りは見ない（開いた直後、定義の行の計算を待つ間の一瞬の誤りで、深い拡大から出ないように）
   */
  function deepCapable(): boolean {
    return flat && VIEW2D && aspect2d === 1 && !anyLog(logNow()) && planeOf(space) === 2 && !surfaceSys() && items.some((it) => it.visible && (escapeIds.has(it.id) || isEscapeLine(it)) && !noDeepIds.has(it.id))
  }
  /** 深い拡大の間も計算する行（脱出時間の行・スライダーの行・定義の行。描くのは脱出時間の行だけ） */
  function deepComputes(it: PlotItem): boolean {
    if (escapeIds.has(it.id) || isEscapeLine(it) || it.param || looksLikeParam(it.latex)) return true
    try {
      return !!sourceDefinitionName(rowText(it.latex, it.view))
    } catch {
      return false
    }
  }
  /** 依頼・返事の深い拡大の目印（返事が届く前に座標が変わったら、描かずに頼み直す） */
  const deepKey = (d: { re: string; im: string; k: number } | null | undefined) => (d ? `${d.re},${d.im},${d.k}` : '')
  /** 深い拡大の座標を変える（入る・出る・止まるたび）。入る・出るときは、描く式を切り替える */
  function setDeepFrame(frame: DeepFrame | null) {
    const was = deepFrame !== null
    deepFrame = frame
    viewer?.setDeep(deepCapable(), frame ? frame.k : null)
    if (was === (frame !== null)) return
    viewer?.setDeepKeep(frame ? new Set(items.filter((it) => escapeIds.has(it.id) || isEscapeLine(it)).map((it) => it.id)) : null)
    for (const it of items) viewerFor(it.id)?.setStyle(it.id, it)
    clearPick()
    if (!frame) deepSize = null
  }
  /** 深い拡大の中心・高さ（保存・共有リンク） */
  const deepSaved = (): DeepSaved | undefined => (deepFrame && deepSize ? { re: deepFrame.re, im: deepFrame.im, h: deepSize.h, k: deepFrame.k } : undefined)
  /** 深い拡大の座標の長方形 → f64 の絶対の座標（設定の「今の画面」・古い版のための view2d） */
  const deepAbsRect = (f: DeepFrame, r: Rect): Rect => rebaseRect(r, { c: [0, 0], f: 10 ** f.k, t: [Number(f.re), Number(f.im)] })
  /** 押した点の、中心からのずれの文字（深い拡大の間の点の値） */
  function deepPointText(f: DeepFrame, pt: [number, number, number]): string {
    const w = deepSize?.w ?? 1
    const step = 10 ** Math.floor(Math.log10(w / 1000))
    return `Δ = (${deepTickText(Math.round(pt[0] / step) * step, step, f.k)}, ${deepTickText(Math.round(pt[1] / step) * step, step, f.k)})`
  }
  /** 式が消えた・隠れたために出た深い拡大と、出た直後の画面。画面を動かさないうちに式が戻ったら（元に戻す・表示する）、中心の桁ごと戻す */
  let leftDeep: { deep: DeepSaved; at: Rect } | null = null
  const sameRect = (a: Rect, b: Rect) => Math.max(Math.abs(a.x0 - b.x0), Math.abs(a.x1 - b.x1), Math.abs(a.y0 - b.y0), Math.abs(a.y1 - b.y1)) <= 1e-3 * Math.abs(b.y1 - b.y0)
  /** 入れる 2D かどうかが変わった（式の表示・誤り・2D の切り替え・平面）: Viewer の拡大の限度を合わせ、入れなくなったら出る */
  function deepSync() {
    const cap = deepCapable()
    if (cap || deepFrame) warmWasm(() => (deepWasm = true))
    if (deepFrame && !flat) {
      // 3D に切り替えた: カメラは設定の箱に戻るので、置き直さずにやめる
      setDeepFrame(null)
      return
    }
    if (deepFrame && !cap) {
      const left = deepSaved()
      const v = viewer?.flatView()
      const st = v ? deepStep(deepFrame, v, false, deepMove) : null
      if (st?.rebase) {
        viewer?.rebaseFlat(st.rebase)
        flatCompute.reset()
      }
      setDeepFrame(null)
      // ふつうの座標の画面として、計算する範囲を作り直して全部の式を頼み直す
      const nv = viewer?.flatView()
      if (nv) onViewRect(nv, false, false)
      leftDeep = left && nv ? { deep: left, at: nv } : null
      return
    }
    if (cap && !deepFrame && leftDeep) {
      const { deep, at } = leftDeep
      leftDeep = null
      const now = viewer?.flatView()
      if (now && sameRect(now, at)) return openDeep(deep)
    }
    viewer?.setDeep(cap, deepFrame ? deepFrame.k : null)
  }
  $effect(() => {
    void deepCapable()
    untrack(() => deepSync())
  })
  /** 保存した深い拡大を開く（共有リンク・開き直し）: 深い拡大の座標にしてから、中心 0・保存した高さの画面に置く */
  function openDeep(d: DeepSaved) {
    deepJumping = true
    try {
      setDeepFrame({ re: d.re, im: d.im, k: d.k })
      viewer?.setFlatView({ cx: 0, cy: 0, height: d.h }, true)
    } finally {
      deepJumping = false
    }
  }
  /**
   * 左下の深い拡大の表示: 幅・回数と、中心の座標（小数点以下は幅の位 + 3 桁。1 画素ほど）。中心の桁が多いとき（文書 3 の K4）は、
   * 頭と終わりだけを出して桁数を添え（全部は「中心をコピー」で）、重さを知らせる
   */
  const deepText = $derived.by(() => {
    if (!deepFrame || !deepSize) return null
    void deepWasm
    const { mant, exp } = widthParts(deepSize.w, deepFrame.k)
    const re = deepFormat(deepFrame.re, mant, exp, 3)
    const im = deepFormat(deepFrame.im, mant, exp, 3)
    const digits = Math.max(re.replace(/^-/, '').length, im.replace(/^-/, '').length) - 2
    const short = (s: string) => (s.length > DEEP_SHOWN_CHARS ? `${s.slice(0, DEEP_SHOWN_CHARS - 12)}…${s.slice(-8)}` : s)
    const sre = short(re).replace(/^-/, '−')
    const sim = short(im)
    // 回数（深さに合わせて増やした値。返事の回数）
    const row = items.find((it) => it.visible && escapeIds.has(it.id) && !noDeepIds.has(it.id))
    const iter = row?.iterateState?.max
    return {
      width: deepWidthText(deepSize.w, deepFrame.k),
      iter: iter ? `N = ${iter.toLocaleString()}` : '',
      re: sre,
      im: sim.startsWith('-') ? `− ${sim.slice(1)}` : `+ ${sim}`,
      digits,
      long: re.length > DEEP_SHOWN_CHARS || im.length > DEEP_SHOWN_CHARS,
      full: { re, im, width: `${mant.toPrecision(3)}e${exp}` },
    }
  })
  /** 中心の座標を出す文字数（これより長ければ頭と終わりだけ。全部は写す） */
  const DEEP_SHOWN_CHARS = 48
  /** 重さの知らせ（中心の桁が多い: 基準の軌道を何千ビットで計算する。文書 3 の K4。上限は付けない） */
  const deepHeavyText = $derived(deepText && deepText.digits >= DEEP_HEAVY_DIGITS ? `中心の桁が ${deepText.digits.toLocaleString()} 桁あります。描くのに時間がかかります` : '')
  /** 「中心をコピー」の結果（押した直後だけ「コピーしました」） */
  let deepCopied = $state(false)
  let deepCopiedTimer: ReturnType<typeof setTimeout> | undefined
  /** 中心の座標を全部の桁で写す（文書 3 の K4）。形は「re + im i（幅 …）」 */
  async function copyDeepCenter() {
    const t = deepText
    if (!t) return
    const im = t.full.im.startsWith('-') ? `- ${t.full.im.slice(1)}` : `+ ${t.full.im}`
    try {
      await navigator.clipboard.writeText(`${t.full.re} ${im} i\n幅 ${t.full.width}`)
      deepCopied = true
      clearTimeout(deepCopiedTimer)
      deepCopiedTimer = setTimeout(() => (deepCopied = false), 1500)
    } catch {
      deepCopied = false
    }
  }

  // ---- 拡大の再生（文書 3 の K4）----
  // 脱出時間の行の ⚙ で、スライダー d と中心 (re, im) を結び付ける（FractalOptions.zoom）。スライダーを動かす・▶ で再生すると、
  // 画面は中心 (re, im) に幅 10^{−d} まで付いていく。深い拡大に入れる 2D なら、幅によらず深い拡大の座標で描く（中心は目標の文字列そのもの。
  // 摂動法は幅 1 でも描ける）。止まったら、ふつうの深い拡大の判定（入る・出る・中心の作り直し）に戻る

  /** スライダー name に結び付いた拡大の再生（見えている脱出時間の行の fractal.zoom） */
  function zoomOwner(name: string) {
    return items.find(it => it.fractal?.zoom?.param === name && it.visible && (escapeIds.has(it.id) || isEscapeLine(it)))
  }
  function zoomOf(name: string): FractalZoom | undefined {
    return zoomOwner(name)?.fractal?.zoom
  }
  async function openZoomSettings(name: string) {
    const owner = zoomOwner(name)
    if (!owner) return
    pauseZoom(owner)
    for (const row of items) row.showSettings = row.id === owner.id
    await tick()
    const panel = document.getElementById(`row-settings-${owner.id}`)
    panel?.querySelector<HTMLButtonElement>('[role="tab"]')?.click()
    await tick()
    scrollJump(panel?.querySelector<HTMLElement>('[aria-label="拡大の再生"]'), { block: 'start' })
  }
  /** 拡大の再生で画面を動かしている間（最後に動かしてから 0.4 秒）。その間は止まったときの深い拡大の判定を見送る */
  let zoomDriveUntil = 0
  let zoomDriveTimer: ReturnType<typeof setTimeout> | undefined
  const zoomDriving = () => performance.now() < zoomDriveUntil
  function driveZoom() {
    zoomDriveUntil = performance.now() + 400
    clearTimeout(zoomDriveTimer)
    zoomDriveTimer = setTimeout(() => {
      // 動かし終わった: 止まった画面として、深い拡大の判定と計算をやり直す
      const v = viewer?.flatView()
      if (v) onViewRect(v, false, false)
    }, 450)
  }
  /** スライダー name の値が d になった: 結び付いた拡大の再生があれば、画面をその幅へ */
  function zoomFollow(name: string, d: number) {
    const z = zoomOf(name)
    if (z) zoomTo(z, d)
  }
  /** 中心 (re, im)・幅 10^{−d} の画面にする（縦横比は今の画面のまま） */
  function zoomTo(z: FractalZoom, d: number) {
    const v = viewer?.flatView()
    if (!viewer || !flat || !VIEW2D || !v || !Number.isFinite(d)) return
    const aspect = (v.y1 - v.y0) / (v.x1 - v.x0)
    if (!(aspect > 0)) return
    const { mant, exp } = zoomWidth(d)
    if (!deepCapable()) {
      // 深い拡大に入れない（多項式でない規則など）: ふつうの座標で中心へ（f64 の限り）
      viewer.setFlatView({ cx: Number(z.re), cy: Number(z.im), height: mant * 10 ** exp * aspect }, true)
      return
    }
    driveZoom()
    const f = deepFrame
    if (f && f.re === z.re && f.im === z.im) {
      // 単位 10^k は、幅の位から 3 桁ずれたら置き直す（毎コマ置き直すと、基準の軌道を毎コマ頼み直す）
      if (Math.abs(exp - f.k) >= 3) {
        const sc = 10 ** (f.k - exp)
        viewer.rebaseFlat({ c: [0, 0], f: sc, t: [0, 0] })
        flatCompute.reset()
        // 左下の幅も新しい単位に（次の画面の知らせまで 3 桁ずれて見えないように）
        if (deepSize) deepSize = { w: deepSize.w * sc, h: deepSize.h * sc }
        setDeepFrame({ re: z.re, im: z.im, k: exp })
      }
      viewer.setFlatView({ cx: 0, cy: 0, height: mant * 10 ** (exp - deepFrame!.k) * aspect }, false)
    } else {
      flatCompute.reset()
      openDeep({ re: z.re, im: z.im, h: mant * aspect, k: exp })
    }
  }
  let zoomPickId = $state<number | null>(null)
  const zoomPicker = $derived(flat && zoomPickId !== null ? items.find(it => it.id === zoomPickId && it.showSettings) : undefined)
  $effect(() => {
    if (zoomPickId !== null && !zoomPicker) zoomPickId = null
  })

  function pauseZoom(item: PlotItem) {
    const name = item.fractal?.zoom?.param
    const slider = name && items.find(it => it.param?.name === name)
    if (slider && playingParams.includes(slider.id)) togglePlayParam(slider)
  }

  function zoomHere(item: PlotItem, coords?: [string, string], point?: [number, number]) {
    const v = viewer?.flatView()
    if (!v || !flat) return
    const w = v.x1 - v.x0
    const cx = point?.[0] ?? (v.x0 + v.x1) / 2
    const cy = point?.[1] ?? (v.y0 + v.y1) / 2
    let re: string
    let im: string
    let depth: number
    if (deepFrame) {
      const { mant, exp } = widthParts(w, deepFrame.k)
      const s = cx === 0 && cy === 0 ? [deepFrame.re, deepFrame.im] : deepMove(deepFrame.re, deepFrame.im, mant, exp, cx / w, cy / w)
      if (s.length !== 2) return
      ;[re, im] = s
      depth = -(exp + Math.log10(mant))
    } else {
      re = plainNumber(cx)
      im = plainNumber(cy)
      depth = -Math.log10(w)
    }
    if (coords) [re, im] = coords
    zoomPickId = null
    pauseZoom(item)
    const d = Math.round(depth * 10) / 10
    const params = currentParams()
    const old = item.fractal?.zoom?.param
    let name = old && old in params ? old : ''
    if (!name) {
      name = 'd'
      for (let i = 1; name in params || items.some((it) => latexParamName(it.latex) === name); i++) name = `d${i}`
      const k = items.indexOf(item)
      const max = Math.max(1, Math.ceil(d) + 10)
      items.splice(k, 0, newItem(`${latexName(name)}=${plainNumber(d)}`, { folder: item.folder, slider: { min: Math.min(0, Math.floor(d)), max, complex: false, stack: false } }))
      schedule(items[k], 0)
    } else {
      const slider = items.find(it => it.param?.name === name)
      if (slider) {
        if (!slider.slider.bounds) {
          slider.slider.min = Math.min(slider.slider.min, Math.floor(d))
          if (slider.slider.max <= d) slider.slider.max = Math.ceil(d) + 10
        }
        setParam(slider, d, 0, true)
        playPos.delete(slider.id)
      }
    }
    setFractal(item, { zoom: { re, im, param: name } })
    if (point || coords) {
      if (deepFrame) {
        flatCompute.reset()
        openDeep({ re, im, h: v.y1 - v.y0, k: deepFrame.k })
      } else viewer?.setFlatView({ cx: Number(re), cy: Number(im), height: v.y1 - v.y0 }, true)
    }
  }
  /** 最後に作った計算する範囲 R（flatCompute.computed と同じもの。座標系の範囲・格子が R に従って描き直されるよう、$state に写す。VW3） */
  let computedRect = $state.raw<Rect | null>(null)
  /** 2D の画面を動かしている最中か（その間は粗く計算する） */
  let viewMoving = false
  /** 式ごとの計算の依頼の数（確かめる用。`?framestats` で window.__view2d）と、そのうち 2D の画面を動かしている間のもの */
  const plotRequests = new Map<number, number>()
  const plotRequestsMoving = new Map<number, number>()
  /** 小窓（文書 18）に描く依頼の数（確かめる用。本体の依頼の数 plotRequests には数えない） */
  const paneRequests = new Map<number, number>()
  /** 2D の画面を動かしている間の依頼のうち、粗く頼んだものの数（確かめる用。画面を動かしているだけなら 0 のはず） */
  let coarseRequestsMoving = 0

  /** 流れの絵の画像の層を頼む式か（flowFor が null でない式）。画像は止まっているとき余白なしで頼む */
  const isImageItem = (it: PlotItem) => !!(it.ftle || it.basin || (it.field?.draw ?? 'arrows') !== 'arrows')

  /**
   * 依頼に渡す軸・設定の箱・切り口の位置（文書 10 の SL2。巡回させるのはここだけ。6 章の 14）。3D・2D の xy 平面は今のまま。
   * 2D で yz・zx 平面なら、軸と設定の箱を平面に合わせて巡回させる（space.axes・domain は書き換えない）
   */
  const flatRequest = (on = flat) => {
    // 座標面で切る（SL12）: 軸は巡回させない（座標系の写像は設定の軸の座標へ移す）。箱は座標の範囲（横, 奥, 位置の範囲）
    const sys = surfaceSys()
    if (sys) {
      const st = coordStateOf(space)
      return { axes: [space.axes[0], space.axes[1], space.axes[2]] as [number, number, number], domain: surfaceDomain(surfaceRanges(sys), surfaceOrder(st.plane, st.swap[st.plane])), pos: currentFlatPos() }
    }
    const r = flatRequestSpace(space.axes, domain, flatState(), on, flatSlice)
    // 対数の軸（文書 25 の FV23b）: 画面と依頼の箱は log₁₀ の値
    return { ...r, domain: logDomain(r.domain, logNow(on)) }
  }
  /** 画面（Viewer）の箱: 2D なら平面に合わせて巡回させた設定の箱（最初の画面・⟲ の戻り先・色の範囲）、3D なら設定の箱 */
  const viewerDomain = (on = flat): Domain => flatRequest(on).domain
  /**
   * 描く先が 2D か: 本体が 2D 表示か、小窓（ctx。中はいつも 2D。文書 25 の FV14a）。小窓の行の依頼は、本体が 3D 表示でも 2D 表示のときと同じにする
   * （平面・位置は 2D 表示の設定のもの。斜めの断面・座標面は 3D 表示では使わない）
   */
  const flatFor = (ctx: ViewCtx | null): boolean => ctx !== null || flat

  /** 依頼に渡す表示範囲（1 か所。VW2）: 2D で画面に合わせるときは横・奥が計算する範囲、縦は設定の箱。それ以外は設定の表示範囲 */
  function plotDomain(item: PlotItem, coarse: boolean, ctx: ViewCtx | null = null): Domain {
    // 小窓の行（文書 18 の PP3）の箱は、小窓の表示範囲の欄（空なら設定の表示範囲）
    const base = ctx ? paneViewDomain() : viewerDomain()
    if (!flatFor(ctx) || !VIEW2D) return base
    // 小窓の行（文書 18 の PP1）は、小窓の画面から決めた計算する範囲
    const r = ctx ? ctx.compute.rectFor(item.id, isImageItem(item), ctx.viewRect, coarse) : flatCompute.rectFor(item.id, isImageItem(item), viewRect, coarse)
    // 座標面（SL12）: 座標の範囲の外は座標面に入らない（球の θ < 0 は別の点の写し）ので、範囲の箱に収める
    if (r && surfaceSys()) {
      const c = clipToDomain(r, base)
      return c ? planeDomain(c, base) : base
    }
    return r ? planeDomain(r, base) : base
  }

  /** 依頼に添える設定の箱（VW3。2D で計算する範囲が画面に合っているときだけ。止める箱を、この箱と依頼の範囲を合わせた箱から決める） */
  const homeFor = (ctx: ViewCtx | null = null): Domain | null => (flatFor(ctx) && VIEW2D && (ctx ? ctx.compute : flatCompute).computed ? (ctx ? paneViewDomain() : viewerDomain()) : null)

  /**
   * 依頼に渡すベクトル場の矢印の設定。2D の矢印は平面に固定した格子で、間隔は「計算する範囲を作ったときの画面の幅 / 本数」（VW3）。
   * 小窓の行（文書 18 の PP1）は小窓の画面の幅で、⚙ の本数が無ければ、矢印の間隔が本体と同じ画素数になる本数（下限 6）
   */
  function fieldArrows(item: PlotItem, ctx: ViewCtx | null) {
    const width = flatFor(ctx) && VIEW2D ? (ctx ? ctx.compute : flatCompute).viewWidth : null
    const count = ctx ? paneArrowCount(item.field?.count, ctx.viewer.viewSize()[0], viewer?.viewSize()[0] ?? 0) : (item.field?.count ?? 0)
    return { count, unit: item.field?.unit ?? false, stream: item.field?.stream ?? 0, ...(width ? { view: width } : {}), ...(item.field?.normalOff ? { normal: false } : {}) }
  }

  /**
   * 図の大きさを決める範囲（横・奥・縦）。2D で画面に合わせるときは横・奥が R（2.3: 積分の図の矢印の長さ・横の全体を動く点、
   * 自動の座標系の半径、座標系の範囲の追従）。それ以外は設定の表示範囲
   */
  function shownAxes(): [number, number][] {
    const r = flat && VIEW2D ? computedRect : null
    const d = viewerDomain()
    return [
      r ? [r.x0, r.x1] : [d.xmin, d.xmax],
      r ? [r.y0, r.y1] : [d.ymin, d.ymax],
      [d.zmin, d.zmax],
    ]
  }

  /** 2D の画面の範囲が変わった・止まった・跳んだ（Viewer から）。計算する範囲を決め直し、要る式だけ頼み直す */
  function onViewRect(v: Rect, moving: boolean, jumped: boolean) {
    // 深い拡大（文書 3 の K1）: 跳んだ（⟲・表示範囲の欄・平面の切り替え）なら、画面はふつうの座標に戻ったのでやめる。
    // 止まったら、入る・出る・中心を作り直す（画面の座標を置き直し、計算する範囲も作り直す）
    if (jumped && deepFrame && !deepJumping) setDeepFrame(null)
    if (!moving && !jumped && !zoomDriving()) {
      const st = deepStep(deepFrame, v, deepCapable(), deepMove, viewer?.deepGpuOk())
      if (st.rebase) {
        viewer?.rebaseFlat(st.rebase)
        v = rebaseRect(v, st.rebase)
        flatCompute.reset()
        setDeepFrame(st.frame)
      }
    }
    // 拡大の再生（文書 3 の K4）で動かしている間も、左下の幅を付いていかせる
    if ((!moving || zoomDriving()) && deepFrame) deepSize = { w: v.x1 - v.x0, h: v.y1 - v.y0 }
    viewRect = v
    if (!moving) {
      shownRect = deepFrame ? deepAbsRect(deepFrame, v) : v
      if (jumped && !deepJumping) savedView = undefined
      else {
        const nv = view2dOf(deepFrame ? deepAbsRect(deepFrame, v) : v)
        if (!savedView || !sameView2d(savedView, nv)) savedView = nv
      }
    }
    const stopped = viewMoving && !moving
    viewMoving = moving
    // 小窓の行（文書 18 の PP1）は小窓の画面で決める（onPaneViewRect）
    // 拡大の途中で ν だけの CPU 画像を挟むと内側の配色が消える。移動中は
    // 直接描画の四角形を更新し、停止時に高精度の軌道を依頼する。
    const list = (): ViewItem[] => items.filter(it => !it.param && placed.get(it.id) !== 'pane').map(it => ({
      id: it.id,
      gpu: !!viewer?.gpuShown(it.id) || (!deepFrame && !noDeepIds.has(it.id) && !!viewer?.directEscape(it.id)),
      image: isImageItem(it),
    }))
    const { again, ids } = flatCompute.onView(v, moving, list)
    if (again) {
      viewer?.setFlatCompute(surfaceClip(flatCompute.computed))
      computedRect = flatCompute.computed
    }
    // 開いた直後（保存した状態を読み込む途中）は、読み込みの後で全部を頼むので、ここでは範囲だけ決める
    if (!loaded && !BENCH) return
    for (const id of ids) {
      const it = items.find((x) => x.id === id)
      if (!it) continue
      if (it.visible) schedule(it, 0, true)
      else it.stale = true // 表示したときに計算し直す
    }
    // 止まったら、動かしている間に粗く計算した式を細かく（スライダーなどで粗く頼んだものも）
    if (stopped) refine()
    if (!moving) imageLayer?.viewMoved(v, paneCtx?.viewRect ?? null)
    // 止まったら、関係の判定を今の画面の範囲で調べ直す（文書 13 の RL7）
    if (stopped) relationRecheck(v)
    // 凸性（文書 13 の PO1）も同じく
    if (stopped) convexRecheck(v)
    // 止まって計算する範囲 R が変わった: 選んだ行の注目する点を頼み直す（描き直す行なら、描き直しが届いたときに頼む。2.4 の (b)）
    // 動かしている間に選んだ行も、止まったら頼む（粗く描いた行は、すぐ上の refine で描き直すので、届いたときに頼む）
    if ((again || (stopped && poiWaiting)) && !moving && pickedId !== null && !ids.includes(pickedId) && !coarseItems.has(pickedId)) {
      const it = items.find((x) => x.id === pickedId)
      if (it) requestPoi(it)
    }
    // 積分の図の矢印の長さ・横の全体を動く点は R から決めるので、止まって R を作り直したら図を作り直す（VW3。動かしている間は作り直さない）
    if (again && !moving) for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
  }

  if (new URLSearchParams(location.search).has('framestats')) {
    // 式ごとの数の欄の今の値（文書 20 の PF2。check-param-fields.mjs が読む。⚙ の欄と同じ単位: 面の濃さは %）
    ;(window as unknown as { __itemField: (k: number, key: string) => number | undefined }).__itemField = (k, key) =>
      items[k] ? itemField(items[k], key)?.get() : undefined
    ;(window as unknown as { __view2d: () => unknown }).__view2d = () => ({
      requests: Object.fromEntries(plotRequests),
      movingRequests: Object.fromEntries(plotRequestsMoving),
      coarseMoving: coarseRequestsMoving,
      poiRequests: poiRequestCount,
      poiRequestsMoving: poiRequestMoving,
      poiLastMs,
      poiState: { busy: poiBusy, again: poiAgain, waiting: poiWaiting, base: pickedId !== null && poiBase.has(pickedId) },
      infos: items.map((it) => it.info ?? ''),
      picked: pickedId,
      // 選んだ行の交点の相手の付けたし（PI4）と、最後に頼んだ相手の目印
      poiPartners: poiPartnerInfo,
      poiPartnerKey,
      computed: flatCompute.computed,
      lastCoarse: flatCompute.lastCoarse,
      view: viewRect,
      // 深い拡大（文書 3 の K1）の座標と、止まった画面の大きさ
      deep: deepFrame ? { ...deepFrame, size: deepSize } : null,
      // 保存する 2D の画面（VW4）
      saved: savedView,
      moving: viewMoving,
      ids: items.map((it) => ({ id: it.id, latex: it.latex, gpu: !!viewerFor(it.id)?.gpuShown(it.id) })),
      // 数の欄の式（文書 20 の PF0）: 式・計算した結果・表示範囲の組の理由・updateFieldExprs の時間（ms）
      fields: {
        exprs: { ...fieldExprs },
        state: $state.snapshot(fieldState),
        note: domainExprNote,
        ms: fieldTimes.slice(),
        domain: { ...domain },
        // PF1: 全体の設定の欄の今の値・速い道を通った数（断面の値の sliceFastSkips・2D 断面の位置の変わった回数）
        values: $state.snapshot({
          resolution,
          implicitResolution,
          samples: space.samples,
          spacePerspective: space.perspective,
          perspective,
          cutPos: cut.pos,
          cutAxis: cut.axis,
          slice: space.slice,
          rotation: space.rotation,
          center: space.center,
          groups: groups.map((g) => ({ id: g.id, rotation: g.rotation, center: g.center })),
          own: items.filter((it) => it.rotation).map((it) => ({ id: it.id, rotation: it.rotation, center: it.center })),
          morph: coordSystems.map((c) => ({ id: c.id, morph: c.morph })),
          flatPos: currentFlatPos(),
          flatPosAll: positionsOf(space),
          paneRange: paneRangeNow,
          playing: { rot: playing, slices: playingSlices, morph: playingMorph, flat: playingFlat },
        }),
        sliceFastSkips,
        flatPosChanges,
        // 式ごとの欄（PF2）: 行ごとの式・結果（値は window.__itemField(行の番号, 鍵) で読む）
        items: items.map((it) => ({ id: it.id, latex: it.latex, exprs: { ...(it.fieldExprs ?? {}) }, state: $state.snapshot(it.fieldState ?? {}) })),
      },
      // パラメータの平面の小窓（文書 18）: 出す点の行・束ねた文字・行ごとの出す場所・小窓の依頼の数・計算する範囲
      // 小窓の欄の範囲（PP3。null なら設定の表示範囲）と、本体の軸の名前を替えた分
      paneSet: { range: paneRangeNow, axes: paneAxes, size: paneOwner?.pane?.size ?? 's' },
      pane: { open: !!paneCtx, host: paneHostItem?.id ?? null, bound: paneBound, placed: Object.fromEntries(placed), requests: Object.fromEntries(paneRequests), follow: paneFollow, moving: paneMoving, inFlightMax: Object.fromEntries(paneInFlightMax), computed: paneCtx?.compute.computed ?? null, view: paneCtx?.viewRect ?? null, error: paneError },
      // 数値解から厳密解へ重ねて切り替えている途中の行（文書 8 の OD2・D8）
      fading: items.filter((it) => viewerFor(it.id)?.fading(it.id)).map((it) => it.id),
      // 2D の断面（SL2）: 平面・位置・位置を変えた回数・縦の座標を使う式
      flat: { plane: planeOf(space), pos: currentFlatPos(), slice: flatSlice, changes: flatPosChanges, playing: playingFlat, usesVertical: [...usesVertical], tilt: currentTilt(), tiltActive: tiltActive(), tiltChanges: flatTiltChanges, tiltPlaying: playingTilt, range: flatRange(), planeText: planeTextShown(), planeError, tiltRequests: Object.fromEntries(tiltRequests), surface: surfaceSys() ? { coord: space.flatCoord, state: coordStateOf(space), domain: flatRequest().domain } : null },
      // 断面の積分（SL6）: 頼みの数と、式ごとの届いた点の数・合計
      inset: { requests: insetRequests, open: insetOpen, active: insetActive, ms: Object.fromEntries(insetMs), slow: [...insetSlow].map((k) => Number(k.split('\u0000')[0])) },
      surfaceShape: { requests: surfaceShapeRequests, ready: !!surfaceShape, distortion: surfaceDistortion, scale: viewer?.flatScaleNow() ?? null, flip: viewer?.flatFlipNow() ?? false, unrollable: surfaceUnrollable },
      sliceArea: { requests: sliceAreaRequests, rows: Object.fromEntries(Object.entries(sliceAreas).map(([id, s]) => [id, { stage: s.stage, total: s.data?.total, support: s.data?.support, error: s.error, c: s.data?.c, a: s.data?.a }])) },
      // ためた格子（SL5）: 頼みの数（段ごと）・式ごとの段・段ごとの時間・鍵が今のものか・層（大きさ・出しているか）。表示していない座標の速い道で頼まなかった回数
      volume: {
        requests: volumeRequests,
        rows: Object.fromEntries(
          [...volumes].map(([id, s]) => [id, { n: s.n, channels: s.channels, busy: s.busy, ms: s.ms, error: s.error, current: s.key === volumeKeys.get(id), suspect: volumeSuspect.has(id), bytes: s.n > 0 ? volumeBytes(s.n, s.channels) : 0 }]),
        ),
        layers: viewer?.sliceVolumeStats() ?? {},
        sliceFastSkips,
        sliceStale: [...sliceStale],
        hold: [...volumeHold],
        meshPaint: Object.fromEntries([...meshPaint].map(([id, m]) => [id, { pos: m.pos, fine: m.fine, current: m.key === volumes.get(id)?.key }])),
        pos: currentFlatPos(),
      },
      // 流れの絵の断面の積み重ね（SL9）: 頼みの数（段ごと）・式ごとの段・段ごとの時間・鍵が今のものか・層・出している式・画像の層の位置
      flowStack: {
        requests: flowStackRequests,
        rows: Object.fromEntries(
          [...flowStacks].map(([id, s]) => [id, { n: s.n, w: s.w, h: s.h, busy: s.busy, ms: s.ms, error: s.error, current: s.key === flowStackKeys.get(id), suspect: flowSuspect.has(id) }]),
        ),
        layers: viewer?.flowStackStats() ?? {},
        hold: [...flowHold],
        exact: Object.fromEntries([...flowExact].map(([id, e]) => [id, { pos: e.pos, fine: e.fine, current: e.key === flowStacks.get(id)?.key }])),
      },
    })
  }

  window.addEventListener('pointerdown', (e) => {
    const t = e.target as Element | null
    if (t?.closest('input[type=range], svg.pad')) {
      pointerOnControl = true
      viewer?.setBusy(true)
    }
  })
  for (const ev of ['pointerup', 'pointercancel'] as const) {
    window.addEventListener(ev, () => {
      if (!pointerOnControl) return
      pointerOnControl = false
      refine()
    })
  }

  /** 図を描かず値だけを出す行か（非表示でも計算する。積分の図・見方の行は今までどおり、表示したときに計算する） */
  function valueOnlyRow(item: PlotItem): boolean {
    if (isAux(item) || item.view?.view || item.boolean) return false
    const text = engineTextOf(item.latex, item.view)
    return text !== null && isValueText(text, new Set(items.flatMap((it) => (it.param ? [it.param.name] : []))))
  }

  /** 名前を調べるために計算した、隠した行の文と、そのとき渡した定義（番号 → 文。q=2-k が四元数かは、ほかの行で変わる） */
  const probedNames = new Map<number, string>()
  /**
   * 隠した行 `名前 = …`・`X ∼ …` で、文の形だけでは定義か分からないものか。定義かどうかは計算エンジンが知っているので、計算して覚える（渡す定義が同じ間は 1 度だけ）
   * （計算しないと、使う行は名前を「どの数でも」の文字と読み、四元数の αβ = βα を真と答えた）。誤りのあった行は、直ったかもしれないので次の機会にも
   */
  function needsNameProbe(item: PlotItem): boolean {
    if (item.visible || isAux(item) || item.param || item.boolean) return false
    const source = engineTextOf(item.latex, item.view)
    if (source === null || !mayDefineName(source) || sourceDefinitionName(source) || valueDefs.has(item.id)) return false
    return !(item.def && lastDefSource.get(item.id) === source) && probedNames.get(item.id) !== probeKey(item, source)
  }
  const probeKey = (item: PlotItem, source: string) => `${source}\n${currentDefinitions(item)}`

  /**
   * 行ごとに、最後の計算で渡したほかの行の文（lib/sheetCheck.ts）。並べ替え・削除・元に戻すで、渡す行（上の条件だけを読む行・近い方の曲線など）が
   * 変わったのに前の答えが残ることのないように、計算が落ち着くたびに今の並びと比べ、違う行を計算し直す
   */
  const sheetCheck = new SheetCheck()
  /** 行の計算に渡すもののうち、並びで変わるもの: ほかの行の文と、この行か渡す行に出る文字のスライダーの名前（d_1 と d_6。値は見ない） */
  function sheetContext(it: PlotItem): string {
    const rows = currentDefinitions(it)
    const text = `${rows}\n${engineTextOf(it.latex, it.view) ?? ''}`
    const names = Object.keys(currentParams(it)).filter((n) => text.includes(n.replace(/\d+$/, '')))
    return `${rows}\n${names.sort().join()}`
  }
  let sheetTimer: ReturnType<typeof setTimeout> | undefined
  function checkSheet() {
    sheetTimer = undefined
    // 動かしている間・計算の残っている間は待つ（計算が終わるたびに、もう一度来る）
    if (!loaded || pendingPlot.size + running.size + again.size + fineNext.size > 0 || shapeChanging()) return
    const rows = items.filter((it) => !isAux(it) && !it.stale && it.note === undefined)
    const late = new Set(sheetCheck.changed(rows.map((it) => ({ id: it.id, latex: it.latex, context: () => sheetContext(it) }))))
    for (const it of rows) if (late.has(it.id)) schedule(it, 0)
  }
  const checkSheetSoon = () => (sheetTimer ??= setTimeout(checkSheet, 0))
  /** 行の並び。変わったら、公式の条件（上の行だけを読む）も数え直す */
  const rowOrder = $derived(items.flatMap((it) => (isAux(it) ? [] : [it.id])).join())
  $effect(() => {
    void rowOrder
    untrack(() => {
      if (!loaded) return
      notePrimitives()
      checkSheetSoon()
    })
  })

  /** `full` なら、2段階の表示をせずに細かく計算する（2段階の表示の2回目） */
  async function replot(item: PlotItem, full = false) {
    pendingPlot.delete(item.id)
    // 非表示の式は計算しない（表示したときに計算する）。パラメータの行は、ほかの式が使うので計算する
    // （item.param は計算した後に入るので、保存から開いた直後の非表示のスライダーの行は、文字の形で見分ける。
    // 見分けないと、一度も計算されず、そのパラメータを使う式が「変数 'c' はここでは使えません」になる）。
    // 被積分関数の曲面の行（IV6）は、濃さ 0 で隠している間も計算しておく（濃さを上げたときに作り直さない）
    // 値だけの行（定積分・和・極限・数の式）は、描く図が無いか軽く、値は行の右下に出るので、非表示でも計算する（lib/valueRow.ts）
    if (!item.visible && !item.param && pendingParamName(item) === undefined && !item.auxSurfaceRow && !valueOnlyRow(item) && !needsNameProbe(item) && !primitiveClaims.has(item.id)) {
      item.stale = true
      item.sequenceTable = undefined
      const previous = lastDefSource.has(item.id)
      // 計算はしないが、式の書き方の誤りだけは今の式で調べ直す（範囲の欄を直したのに、前の誤りが残って見えないように）。
      // 計算の誤りは分からないので、表示したときに計算し直すまで出さない
      try {
        const source = rowText(item.latex, item.view)
        // 表示していたとき・1 度の計算で分かった名前は、文が同じなら忘れない
        const definition = sourceDefinitionName(source) ?? valueDefs.get(item.id) ?? (lastDefSource.get(item.id) === source ? item.def : null) ?? null
        if (definition || previous) noteDefinition(item, definition, source)
        item.error = undefined
      } catch (e) {
        if (previous) noteDefinition(item, null, '')
        item.error = e instanceof Error ? e.message : String(e)
      }
      return
    }
    // 深い拡大の間（文書 3 の K1）は、フラクタル・スライダー・定義の行だけを計算する（ほかは出るときに計算し直す）。
    // 小窓の行（文書 18 の PP4）は小窓の画面で描くので、本体の深い拡大によらず計算する
    if (deepFrame && !deepComputes(item) && placeNow(item) !== 'pane') {
      item.stale = true
      return
    }
    if (running.has(item.id)) {
      again.add(item.id)
      return
    }
    running.add(item.id)
    lastPlotActivity = performance.now()
    const probing = needsNameProbe(item) ? probeKey(item, engineTextOf(item.latex, item.view) ?? '') : null
    try {
      await replotNow(item, full)
      if (probing !== null && !item.error) probedNames.set(item.id, probing)
    } finally {
      running.delete(item.id)
      lastPlotActivity = performance.now()
      // 粗い版の計算中に新しい依頼が来ていたら、細かい計算はせずに、新しい依頼を（必要なら2段階で）計算する
      if (again.delete(item.id) && items.includes(item)) replot(item)
      else if (fineNext.delete(item.id) && items.includes(item)) replot(item, true)
      checkSheetSoon()
    }
  }

  /**
   * 「再描画」: すべての式を計算し直して描き直す。
   * `restart` なら計算担当（Worker）も作り直す（返事が来ないまま「計算中」で止まった式も、計算し直せるように）
   */
  async function redrawAll(restart = true) {
    if (!viewer) return
    // 計算担当が起動できない（新しい版が公開された後の古いページ）なら、作り直しても直らないので、保存してページを読み込み直す
    if (restart && workersBroken()) {
      flushSave()
      location.reload()
      return
    }
    if (restart) {
      restartWorkers()
      // 中止した依頼の後始末（running から外すなど）が済んでから頼み直す
      await new Promise((r) => setTimeout(r, 0))
    }
    for (const t of timers.values()) clearTimeout(t)
    timers.clear()
    soonTimers.clear()
    running.clear()
    again.clear()
    fineNext.clear()
    reusable.clear()
    upgrading.clear()
    upgradeMissed.clear()
    viewer.invalidate()
    paneCtx?.viewer.invalidate()
    refreshCoordGrids()
    for (const it of items) {
      viewerFor(it.id)?.removePlot(it.id)
      replot(it)
    }
  }

  /**
   * いま定義されているパラメータ（同じ名前が複数あれば上の行を優先）。except の行が決めた値は入れない: 値の行 L₂₁ = 2 の頼みに自分の値を
   * 渡すと、ほかの行（A = LU）が戻って主張に変わるはずの行が、いつまでもスライダーのままになる
   */
  function currentParams(except?: PlotItem): Record<string, ParamValue> {
    const out: Record<string, ParamValue> = {}
    for (const it of items) {
      if (it === except) continue
      // 上の行が決めた名前の 2 行目は、等式として読む行（計算し直す前の値を、上の行の値の代わりに渡さない）
      // 積の行で元と分かった p = a + be（前に数と読んだ値が残っている）も渡さない
      if (it.param && !it.error && !(it.param.name in out) && !repeatedParams.has(it.id) && !productRows.has(it.id)) {
        out[it.param.name] = { re: it.param.re, im: it.param.im, complex: it.slider.complex }
      }
    }
    return out
  }

  /** 式で書いたままのスライダーの行（`a=\frac{\pi}{3}`。動かすと行は小数に書き直される）。厳密値の道は、小数の値でなくこの式を使う（文書 33 の TI6） */
  function writtenSliders(except?: PlotItem): string {
    const out: string[] = []
    for (const it of items) {
      if (it === except || !it.param || it.error || /=\s*-?[\d.]+\s*$/.test(it.latex)) continue
      const text = engineTextOf(it.latex, it.view)
      if (text && !text.includes('\n')) out.push(text)
    }
    return out.join('\n')
  }

  /** 計算エンジン用の式の、集合の定義 `S = {…}`・`S = A ∪ B`・`S = ∂A`・`S = @cl(A)`（右辺に集合の記号がある）。矢印の書き方の写像 `@arrow f = ⦃…⦄`（文書 13 の RL2）も */
  const SET_DEF_HEAD = /^\s*(?:@arrow\s+)?([A-Za-z]\d*|\{\w+\})\s*=.*([⦃∪∩∖△ᶜ∁∂]|@(cl|interior|ext|coprod)\b|[A-Z⦄)]\s*[⊔⨿])/

  /** 数の集合の記号だけの右辺 `A=ℝ`・`A=ℂ`・`A=ℤ×ℤ`（この名前を写した `B=A` も定義と分かるように。文書 34 の NS1） */
  const NUMBER_SET_HEAD = /^\s*([A-Za-z]\d*|\{\w+\})\s*=\s*[ℝℤℕℚℂ][ℝℤℕℚℂ×^()\d\s]*$/

  /** 計算エンジン用の式の、点のリストの定義 `P_1=[(1,1),…]`（周転円の γ に名前で使う。文書 4 の E2）。名前の _ は計算エンジンでは消える（P_1 → P1） */
  const POINT_LIST_HEAD = /^\s*([A-Za-z])_?(\d*)\s*=\s*\[\s*\(/

  /** sourceDefinitionName の覚え。文だけで決まる。スライダーを動かすと、コマごとに 行の数 × 行の数 回呼ばれる */
  const sourceNames = new Map<string, string | null>()
  function sourceDefinitionName(source: string): string | null {
    let name = sourceNames.get(source)
    if (name === undefined) {
      name = readDefinitionName(source)
      // スライダーの行 a=1.23 は値ごとに違う文なので、溜まり続けないように
      if (sourceNames.size >= KEEP_TEXTS) sourceNames.clear()
      sourceNames.set(source, name)
    }
    return name
  }

  function readDefinitionName(source: string): string | null {
    // 1 行に並べた定義 p=0.99, q=0.01 は、初めの名前（全部の名前は systemNames）
    const listed = definedNames(source)
    if (listed.length > 0) return listed[0]
    const list = POINT_LIST_HEAD.exec(source)
    if (list) return list[1] + list[2]
    const statement = statementName(source)
    if (statement) return statement
    const digit = digitDefinitionName(source)
    if (digit) return digit
    const relation = relationDefinitionName(source)
    if (relation) return relation
    return functionDefinitionName(source) ?? (source.match(SET_DEF_HEAD) ?? source.match(NUMBER_SET_HEAD))?.[1] ?? sequenceDefinitionName(source) ?? viewDefinitionName(source)
  }

  /** 式の欄の LaTeX → 計算エンジン用の式（変換できなければ null）の覚え（同じ名前の定義を探すたびに全部の行を変換しないように） */
  const engineText = new Map<string, string | null>()
  /** 覚えておく文の数。一覧の行の数より少ないと、毎回全部の行を変換し直す */
  const KEEP_TEXTS = 20_000
  /** a*b=a-b の行があれば、シートの * はその演算（文書 43） */
  const starOperation = $derived(definesStar(items.filter((it) => !isAux(it) && !it.param).map((it) => it.latex)))
  /** 一覧で決めてある大文字の名前（点の書き方 A(1,2) と、関数の値 A(1,2) を分ける） */
  const capitals = $derived(ownCapitals(items.filter((it) => !isAux(it) && !it.param).map((it) => it.latex)))
  let capitalsRead = ''
  $effect.pre(() => {
    setOwnCapitals(capitals)
    if (capitalsRead === capitals) return
    const changed = [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'].filter((c) => capitals.includes(c) !== capitalsRead.includes(c))
    capitalsRead = capitals
    untrack(() => { for (const it of items) if (changed.some((c) => it.latex.trimStart().startsWith(c)) && !it.latex.includes('=')) schedule(it, 0) })
  })
  let starRead = false
  $effect.pre(() => {
    setStarOperation(starOperation)
    if (starRead === starOperation) return
    starRead = starOperation
    untrack(() => { for (const it of items) if (it.latex.includes('*')) schedule(it, 0) })
  })
  /** 一覧の行で決めた、座標の字の添字つきの名前 \sigma_x・v_x（lib/namedSubscripts.ts）と、標本平均の名前 \bar x（lib/barredMeans.ts）。スライダーの行は、値でなく名前だけを見る */
  const ownSubscripts = $derived.by(() => {
    const rows = items.filter((it) => !isAux(it)).map((it) => it.latex)
    return [...namedSubscripts(rows), ...barredMeans(rows)].join(',')
  })
  let ownSubscriptsRead = ''
  $effect.pre(() => {
    const names = ownSubscripts
    setNamedSubscripts(names ? names.split(',') : [])
    if (ownSubscriptsRead === names) return
    const bases = new Set([...ownSubscriptsRead.split(','), ...names.split(',')].filter(Boolean).map((n) => n.split(' ')[0]))
    ownSubscriptsRead = names
    untrack(() => { for (const it of items) if (([...bases].some((b) => it.latex.includes(b)) && it.latex.includes('_')) || (bases.has('bar') && /\\(?:bar|overline)(?![A-Za-z])/.test(it.latex))) schedule(it, 0) })
  })
  function engineTextOf(latex: string, view?: ViewSettings): string | null {
    setStarOperation(starOperation)
    setOwnCapitals(capitals)
    setNamedSubscripts(ownSubscripts ? ownSubscripts.split(',') : [])
    // 集合の行の印・「区間」の選択で文が変わる（文書 26 の SN5）
    const key = `${ownSubscripts} ${capitals}${starOperation ? '*' : ''}${view?.line === true ? 1 : 0}${view?.read ?? ''} ${latex}`
    let t = engineText.get(key)
    if (t === undefined) {
      try {
        t = rowText(latex, view)
      } catch {
        t = null
      }
      if (engineText.size > KEEP_TEXTS) engineText.clear()
      engineText.set(key, t)
    }
    return t
  }

  /**
   * 引数の無い定義の行（行列 A = (…)・ベクトル・C = AB・h = f ∘ g）: 行の id → 名前（#384）。隠した行は計算しないので、
   * 計算エンジンの答え（it.def）が無くても、式の形だけで定義と分かるようにする（関数・集合・数列の定義の sourceDefinitionName と同じ役目）
   */
  const valueDefs = $derived.by(() => {
    const rows = items.filter((it) => !isAux(it) && !it.param)
    const sources = rows.map((it) => engineTextOf(it.latex, it.view))
    const heads = sources.map((s) => (s === null ? null : sourceDefinitionName(s)))
    const plain = sources.map((s, k) => (heads[k] === null ? s : null))
    const functions = [...heads.flatMap((n) => (n === null ? [] : [n.replace(/^\{|\}$/g, '')])), ...sources.flatMap((s) => (s === null ? [] : definedNames(s)))]
    const sliders = items.flatMap((it) => (it.param ? [it.param.name] : []))
    return new Map(valueDefinitionNames(plain, functions, sliders, cliffordContext === UNITS_RULE).flatMap((n, k): [number, string][] => (n === null ? [] : [[rows[k].id, n]])))
  })

  /**
   * ほかのスライダーから値の決まる、まだ計算していない行 `q = a + 1`: 行の id → 名前。スライダーと同じに扱わないと、
   * 隠した行は一度も計算されず、q を使う式が「変数 'q' はここでは使えません」になる（文書 25 の FV18 で見つけた）
   */
  const dependentParams = $derived.by(() => {
    const rows = items.filter((it) => !isAux(it))
    const known = rows.flatMap((it) => {
      const n = it.param?.name ?? (looksLikeParam(it.latex) ? latexParamName(it.latex) : undefined)
      return n === undefined ? [] : [n]
    })
    const sources = rows.map((it) => {
      if (it.param || valueDefs.has(it.id) || looksLikeParam(it.latex)) return null
      const s = engineTextOf(it.latex, it.view)
      return s === null || sourceDefinitionName(s) ? null : s
    })
    return new Map(dependentParamNames(sources, known).flatMap((n, k): [number, string][] => (n === null ? [] : [[rows[k].id, n]])))
  })

  /**
   * 構造定数で決めた積の行（lib/productRows.ts）: 行の id → 名前。$e^2=s$ の行を足す前に数と読んだ $p=a+be$ は、値のスライダーの行になって
   * いるので、スライダーの行も見る（ただの数の行 $a=2$ の名前は、元の名前にしない）
   */
  const productTexts = $derived(items.filter((it) => !isAux(it)).map((it) => ({ id: it.id, text: engineTextOf(it.latex, it.view), plain: it.param && isPlainNumberRow(it.latex) ? it.param.name : undefined })))
  const productRows = $derived.by(() => {
    const names = productNames(productTexts.map((r) => r.text), new Set(productTexts.flatMap((r) => r.plain ?? [])))
    return new Map(names.flatMap((n, k): [number, string][] => (n === null ? [] : [[productTexts[k].id, n]])))
  })

  /** 性質だけで決めた写像の行（文書 35 の DT3）・外積代数の決まりの行（文書 40）・集合関数の表の行（文書 41 の CG8）: 行の id → 名前。何行も集まって 1 つを決めるので、同じ名前の行が並んでよい */
  const axiomRows = $derived.by(() => {
    const rows = items.filter((it) => !isAux(it) && !it.param)
    const taken = new Set([...items.flatMap((it) => (it.param ? [it.param.name] : [])), ...valueDefs.values()])
    const texts = rows.map((it) => engineTextOf(it.latex, it.view))
    const wedges = exteriorNames(texts, taken, covectors)
    const cliffs = cliffordNames(texts, new Set(items.flatMap((it) => (it.param ? [it.param.name] : []))))
    const tables = setTableNames(texts, taken)
    const operations = operationAxiomNames(texts, taken)
    const laws = lawNames(texts)
    // 番号の付いた連立の微分方程式 \dot x_i = … と、その端・初めの条件の行
    const odes = numberedOdeNames(texts)
    return new Map(axiomNames(texts, taken).flatMap((n, k): [number, string][] => { const name = n ?? productRows.get(rows[k].id) ?? cliffs[k] ?? wedges[k] ?? tables[k] ?? operations[k] ?? laws[k] ?? odes[k]; return name === null ? [] : [[rows[k].id, name]] }).concat([...productRows]))
  })

  /** 宣言した写像 f: X → Y の決まりの行（文書 42 の ST3）。宣言の後に書いた・書き換えた・消したとき、宣言の行と f を使う行を計算し直す */
  const mapText = $derived(JSON.stringify(mapRules(items.filter((it) => !isAux(it) && !it.param).map((it) => engineTextOf(it.latex, it.view)))))
  let hadMaps = '{}'
  $effect(() => {
    const now = mapText
    if (now === hadMaps) return
    const [before, after] = [hadMaps, now].map((t) => JSON.parse(t) as Record<string, string>)
    hadMaps = now
    const names = Object.keys(after).filter((n) => before[n] !== after[n])
    if (names.length === 0) return
    untrack(() => {
      items.filter((it) => !isAux(it) && names.includes(declaredMap(engineTextOf(it.latex, it.view)) ?? '')).forEach((it) => schedule(it, 0))
      defsChanged(names)
    })
  })

  /** 漸化式・一般項の行と、その数列の項のスライダー（a_1 = 1・a_5 = 31）の値。変わったら、項の行の「式で決まる値と合うか」の文を求め直す */
  const termText = $derived.by(() => {
    const rules = sequenceRules(items.map((it) => (isAux(it) || it.param ? null : engineTextOf(it.latex, it.view))))
    const terms = items.flatMap((it) => (it.param && termOf(it.param.name) in rules ? [[it.param.name, it.param.re, it.param.im] as const] : []))
    return JSON.stringify([rules, terms])
  })
  let hadTerms = '[{},[]]'
  $effect(() => {
    const now = termText
    if (now === hadTerms) return
    const names = new Set([hadTerms, now].flatMap((t) => Object.keys((JSON.parse(t) as [Record<string, string>])[0])))
    hadTerms = now
    untrack(() => items.filter((it) => it.param && names.has(termOf(it.param.name))).forEach((it) => schedule(it, 0)))
  })

  /** 双対の基底 e^i を使う一覧の、双対の元の名前（文書 40 の EX7）。値の決まる行 α=2e^1−e^3 も見る（行の順によらない） */
  const covectorText = $derived(JSON.stringify(dualNames(items.filter((it) => !isAux(it)).map((it) => engineTextOf(it.latex, it.view)))))
  const covectors = $derived(JSON.parse(covectorText) as string[] | null)
  let hadCovectors = 'null'
  $effect(() => {
    const now = covectorText
    if (now === hadCovectors) return
    hadCovectors = now
    // e^1 の読みが、自然対数の底と双対の基底の間で変わった: それを書いた行を計算し直す（α のスライダーは消える）
    untrack(() => items.filter((it) => !isAux(it) && /e\s*\}?\s*\^/.test(it.latex)).forEach((it) => schedule(it, 0)))
  })

  /** 外積の行（あれば最初の 1 行）。4 次元以上の空間の名前 V=ℝ^4 を、集合でなく空間として読ませる（文書 40） */
  const wedgeContext = $derived(exteriorContext(items.filter((it) => !isAux(it) && !it.param).map((it) => engineTextOf(it.latex, it.view))))
  let hadWedge = false
  $effect(() => {
    const now = wedgeContext !== null
    if (now === hadWedge) return
    hadWedge = now
    // 外積の行ができた・無くなった: 空間の名前の行と、それを使う行、e_1 で書いたベクトルの行を計算し直す
    untrack(() => {
      items.filter((it) => !isAux(it) && /^[^=]*=[^=]*e\}?_/.test(it.latex)).forEach((it) => schedule(it, 0))
      const spaces = items.filter((it) => !isAux(it) && /^\s*[A-Z]\s*=\s*\\mathbb/.test(it.latex))
      spaces.forEach((it) => schedule(it, 0))
      if (spaces.length > 0) defsChanged(spaces.map((it) => it.latex.trim()[0]))
    })
  })

  /** クリフォード代数の決まりの行（文書 40 の EA6）。変わったら、並べて書いた積 uv の読みが変わるので、行を全部計算し直す */
  const cliffordContext = $derived(cliffordRules(items.filter((it) => !isAux(it) && !it.param).map((it) => engineTextOf(it.latex, it.view)), new Set(items.flatMap((it) => (it.param ? [it.param.name] : [])))))
  /** 構造定数で決めた積の行（lib/productRows.ts）。クリフォードの決まりと同じで、変わったら行を全部計算し直す */
  const productContext = $derived(productRules(productTexts.map((r) => r.text)))
  let hadClifford: string | null = null
  $effect(() => {
    const now = productContext === null ? cliffordContext : `${cliffordContext ?? ''}\n${productContext}`
    if (now === hadClifford) return
    hadClifford = now
    untrack(() => items.filter((it) => !isAux(it)).forEach((it) => schedule(it, 0)))
  })

  /** 変数の属する所の宣言 (z,w)∈ℂ²（lib/declarations.ts）: 行の id → 使う宣言の行（定義の行と一緒に渡す） */
  const declared = $derived(resolveDeclarations(items.map((it) => ({ id: it.id, text: isAux(it) || it.param ? null : engineTextOf(it.latex, it.view), note: it.note, bound: it.declared, spans: declaredSpans(it) }))))
  const declarations = $derived(declared.lines)
  $effect(() => {
    const { bound } = declared
    untrack(() => items.forEach((it) => { if (!sameBound(it.declared, bound.get(it.id))) it.declared = bound.get(it.id) }))
  })
  const declarationText = $derived(JSON.stringify([...declarationKeys(declarations, [...items.flatMap((it) => (it.param ? [it.param.name] : [])), ...valueDefs.values()])].map(([id, key]) => [id, key + (declared.domains.get(id) ?? '')])))
  let hadDeclarations = '[]'
  $effect(() => {
    const now = declarationText
    if (now === hadDeclarations) return
    const [before, after] = [hadDeclarations, now].map((t) => new Map(JSON.parse(t) as [number, string][]))
    hadDeclarations = now
    // 宣言を足した・消した・書きかえた・まとまりを分けた: 使う宣言の変わった行だけを計算し直す（消せば元の読みに戻る）
    untrack(() => items.filter((it) => !isAux(it) && !it.param && before.get(it.id) !== after.get(it.id)).forEach((it) => schedule(it, 0)))
  })

  const sliderNames = $derived(new Set(items.flatMap((it) => (isAux(it) ? [] : [it.param?.name ?? pendingParamName(it) ?? '']))))
  /** 行に分けて書いた媒介変数の組 z = 2e^{it} ; w = z² を、1 つの曲線・曲面に合わせる（lib/jointRows.ts） */
  const jointed = $derived.by(() => {
    const sliders = sliderNames
    const defined = new Set([...valueDefs.values(), ...items.flatMap((it) => it.def ?? [])])
    return resolveJoints(
      items.map((it) => ({ id: it.id, latex: isAux(it) || it.param || it.boolean || it.complexZ ? null : it.latex, note: it.note, joined: it.joined })),
      (name) => sliders.has(name),
      (name) => defined.has(name),
      (id, name) => {
        // 消えた宣言の覚えは使わない
        const uses = Object.values(declared.bound.get(id) ?? {}).filter((b) => typeof b !== 'string' && declared.lines.get(id)?.some((l) => l.endsWith(b.text)))
        for (const b of uses) {
          const found = typeof b === 'string' ? null : declaredWith(b.text, name)
          if (found && typeof b !== 'string') return { row: b.row, ...found }
        }
        return null
      },
    )
  })
  const jointText = $derived(JSON.stringify([...[...jointed.joints].map(([id, j]) => [id, j.source + j.told]), ...jointed.members]))
  let hadJoints = '[]'
  $effect(() => {
    const now = jointText
    if (now === hadJoints) return
    const [before, after] = [hadJoints, now].map((t) => new Map(JSON.parse(t) as [number, string][]))
    hadJoints = now
    // 合わせる行が変わった（足した・消した・書きかえた・ボタンを押した）: 読みの変わった行だけを計算し直す
    untrack(() => items.filter((it) => !isAux(it) && !it.param && before.get(it.id) !== after.get(it.id)).forEach((it) => schedule(it, 0)))
  })

  /** 媒介変数の範囲だけの行 0 ≤ u ≤ 2 を、別の行の曲線・曲面 P(u,v) = … に掛ける（lib/spanRows.ts） */
  const spanned = $derived.by(() => {
    const sliders = sliderNames
    const { joints, members } = jointed
    return resolveSpans(
      items.map((it) => ({ id: it.id, latex: isAux(it) || it.param || it.boolean || shadowedDefs[it.id] || joints.has(it.id) || members.has(it.id) ? null : it.latex, note: it.note, bound: it.spanned, figure: joints.get(it.id)?.figure })),
      (name) => sliders.has(name),
      (id) => declared.spans.has(id) || items.some((it) => it.id === id && (coordOf(it) !== undefined || mapOf(it) !== undefined)),
    )
  })
  $effect(() => {
    const { bound } = spanned
    untrack(() => items.forEach((it) => { if (!sameSpanBound(it.spanned, bound.get(it.id))) it.spanned = bound.get(it.id) }))
  })
  const spanText = $derived(JSON.stringify([...[...spanned.uses].map(([id, u]) => [id, JSON.stringify(u)]), ...[...spanned.rows].map(([id, r]) => [id, JSON.stringify(r)]), ...spanned.lost].sort((a, b) => Number(a[0]) - Number(b[0]))))
  let hadSpans = '[]'
  $effect(() => {
    const now = spanText
    if (now === hadSpans) return
    const [before, after] = [hadSpans, now].map((t) => new Map(JSON.parse(t) as [number, string][]))
    hadSpans = now
    // 範囲の行を足した・消した・書きかえた: 掛ける範囲の変わった図の行と、その範囲の行だけを計算し直す
    untrack(() => items.filter((it) => !isAux(it) && !it.param && before.get(it.id) !== after.get(it.id)).forEach((it) => schedule(it, 0)))
  })
  /** 行の範囲の欄（別の行に書いた範囲があれば、そちら） */
  const rangesOf = (item: PlotItem): Record<string, [string, string]> => ({ ...item.ranges, ...spanned.uses.get(item.id)?.ranges })

  /** まだ計算していない行の、スライダー（値の決まる行も）としての名前。ちがう行は undefined */
  function pendingParamName(it: PlotItem): string | undefined {
    return dependentParams.get(it.id) ?? (looksLikeParam(it.latex) ? latexParamName(it.latex) : undefined)
  }
  /** スライダーの形だが、計算の結果は値でなく主張だった行 λ = 0 → その式。この行を待っても、値は来ない */
  const claimedRows = new Map<number, string>()
  /** まだ計算していなくて、計算すると name の値が決まりそうな行か */
  const awaitsParam = (it: PlotItem, name: string) => !it.param && !it.error && claimedRows.get(it.id) !== it.latex && pendingParamName(it) === name

  /**
   * 値の名前を、上の行がもう決めている行 I = 1/6（上に I = ∫…。文書 42 の ST10）: 2 つ目の定義でなく、等式として判定する。
   * 両方とも数だけの行（a = 3 と a = 4）は、スライダーの書き間違いなので、前と同じ誤りのまま。行の id → 名前
   */
  const repeatedParams = $derived.by(() => {
    const out = new Map<number, string>()
    const seen = new Map<string, boolean>()
    for (const it of items) {
      if (isAux(it)) continue
      // 数だけの式 I = 1/6 は、まだ計算していないとスライダーの行と分からない。上の行が決めた名前なら、左辺の名前で見る
      const name = it.param?.name ?? pendingParamName(it) ?? leftName(engineTextOf(it.latex, it.view), seen)
      if (name === undefined) continue
      const plain = isPlainNumberRow(it.latex)
      const above = seen.get(name)
      if (above === undefined) seen.set(name, plain)
      else if (!(above && plain)) out.set(it.id, name)
    }
    return out
  })
  let hadRepeated = new Map<number, string>()
  $effect(() => {
    const now = repeatedParams
    untrack(() => {
      // 上の行が消えた・名前が変わった: 読み方が変わる行だけを計算し直す
      for (const it of items) if (now.get(it.id) !== hadRepeated.get(it.id)) schedule(it, 0)
      hadRepeated = now
    })
  })

  /** 写像の値を 1 つずつ書いた行 f(a) = 1・f(b) = 2（文書 42 の ST1）: 行の id → 写像の名前 */
  const valueTables = $derived.by(() => {
    const rows = items.filter((it) => !isAux(it))
    const found = valueTableRows(rows.map((it) => ({ source: engineTextOf(it.latex, it.view), param: it.param?.name })))
    return new Map([...found].map(([k, name]) => [rows[k].id, name]))
  })
  let hadTables = new Map<number, string>()
  $effect(() => {
    const now = valueTables
    untrack(() => {
      // 元の集合の行が出入りして、表の行と仮引数の行が入れかわった
      const moved = new Set<string>()
      for (const it of items) if (now.get(it.id) !== hadTables.get(it.id)) [now.get(it.id), hadTables.get(it.id)].forEach((n) => n && moved.add(n))
      hadTables = now
      if (moved.size === 0) return
      const names = [...moved].map((n) => n.replace(/^\{|\}$/g, ''))
      for (const it of items) if (now.has(it.id) || (it.def && names.includes(it.def))) schedule(it, 0)
      defsChanged(names)
    })
  })

  /** w に値を付けた行（w=1+t^5）があるか。あれば、z=3t も図でなく値の名前（lib/valueDefs.ts の letterValueName） */
  const valuedW = $derived(items.some((it) => !isAux(it) && !it.param && letterValueName(engineTextOf(it.latex, it.view) ?? '', space.dims) === 'w'))
  /** 行の id → 最後に決めていた名前（打ち直している途中の行を見分けるだけ。画面の状態ではない） */
  const definedHeads = new Map<number, string>()
  /** 行の id → 計算エンジンが定義と答えた名前と、そのときの式。上の行と同じ名前なら「∅ = A か」に言い直して頼むので、その返事に名前は無い */
  const answeredHeads = new Map<number, { latex: string; name: string }>()
  /**
   * 同じ名前の定義が上の行にある行（文書 3 の Y3 で見つけた）: 行の id → 名前と、上の行の番号（0 から）。
   * 上の行の定義が使われ、下の行は知らせなしに方程式（f(z) = z³ は陰関数）として読まれていたので、下の行に一言出す。
   * 数列の行（a_1 = 1 と a_{n+1} = 2a_n）は同じ名前で何行も書くので入れない。パラメータは別に誤りにしている
   */
  /** 不定積分 F の条件の行 F(a)=b（a はスライダー。F の 2 つ目の定義ではない） */
  const primitiveTexts = $derived(items.map((it) => (isAux(it) || it.param || it.boolean ? null : engineTextOf(it.latex, it.view))))
  const pointConditions = $derived(new Set([...sliderConditions(primitiveTexts, sliderNames), ...unitPoints(primitiveTexts)].map((k) => items[k].id)))
  /** 不定積分 F の値の等式の行（真偽だけの行） */
  const primitiveClaims = $derived(new Set(valueRowsOf(primitiveTexts, sliderNames).map((k) => items[k].id)))
  const shadowedDefs = $derived.by(() => {
    const out: Record<number, { name: string; row: number }> = {}
    const tables = valueTables
    const seen = new Map<string, number>()
    const tensors = new Map<string, number>()
    items.forEach((it, k) => {
      if (isAux(it) || it.param || axiomRows.has(it.id) || pointConditions.has(it.id)) return
      const src = engineTextOf(it.latex, it.view)
      if (src === null || /=\s*$/.test(src)) {
        // 書き直している途中の行も、名前の場所は取っておく（直前まで同じ名前を決めていた行だけ。前から読めない行は数えない）
        const head = headName(it.latex)
        if (head !== null && definedHeads.get(it.id) === head && !seen.has(head)) seen.set(head, k)
        return
      }
      // T=u⊗v⊗w の下の T_{ijk}=u_iv_jw_k は、確かめる等式（lib/tensorRows.ts）
      const tensor = tensorHead(src)
      if (tensor) {
        const above = tensors.get(tensor.name)
        if (above === undefined) tensors.set(tensor.name, k)
        else if (!tensor.ranged) {
          out[it.id] = { name: tensor.name, row: above }
          return
        }
      }
      if (sequenceDefinitionName(src)) return
      const answered = answeredHeads.get(it.id)
      const name = it.def ?? sourceDefinitionName(src) ?? valueDefs.get(it.id) ?? letterValueName(src, space.dims, valuedW) ?? (answered?.latex === it.latex ? answered.name : undefined)
      if (!name) return
      if (it.def) answeredHeads.set(it.id, { latex: it.latex, name: it.def })
      definedHeads.set(it.id, name)
      // f(a) = 1 と f(b) = 2 は 1 つの表の続き（同じ値をもう一度書いた行だけ、上の行に隠れる）
      const key = tables.has(it.id) || givesMoment(src) ? `${name} ${src.replace(/\s/g, '')}` : repeatKey(name, src, seen)
      const first = seen.get(key)
      if (first === undefined) seen.set(key, k)
      else out[it.id] = { name, row: first }
    })
    return out
  })

  let hadShadowed = new Map<number, string>()
  $effect(() => {
    const now = new Map(Object.entries(shadowedDefs).map(([id, d]) => [Number(id), d.name]))
    untrack(() => {
      // 上の行が消えた・行を入れ替えた: 定義と、値についての文が入れかわる行だけを計算し直す
      const moved = items.filter((it) => now.get(it.id) !== hadShadowed.get(it.id))
      hadShadowed = now
      const names = new Set<string>()
      for (const it of moved) {
        schedule(it, 0)
        const name = now.get(it.id) ?? defNameOf(it)
        if (name) names.add(name)
      }
      if (names.size > 0) defsChanged([...names])
    })
  })

  /**
   * 分野ごとの見方の頼みに添える、ほかの定義の行（文書 25）: ⚙ の値のある行と、図形の名前を使う命令なら定義の行の全部（媒介変数の範囲も）
   */
  function viewOthers(item: PlotItem, source: string): OtherRow[] {
    const figures = takesFigures(source)
    return items.flatMap((it) => {
      const name = it !== item && !isAux(it) && (it.view || figures) ? defNameOf(it) : null
      if (!name) return []
      const ranges = figures
        ? Object.entries(rangesOf(it)).map(([v, [a, b]]) => [v, engineTextOf(a), engineTextOf(b)] as const).filter(([, a, b]) => a && b)
        : []
      // 端が別の媒介変数の範囲（三角形）は、長方形の範囲として渡さない（計算エンジンが理由を言う）
      if (figures && spanned.uses.get(it.id)?.bent) ranges.push(['bent', '1', '1'])
      return [{ name, view: it.view, ranges: ranges as OtherRow['ranges'] }]
    })
  }

  /** 行が定義の行か（計算エンジンが定義の行と答えた行と、関数の定義の左辺の形の行）。定義の名前か null */
  function defNameOf(it: PlotItem): string | null {
    if (pointConditions.has(it.id)) return null
    if (it.def) return it.def
    try {
      return axiomRows.get(it.id) ?? valueTables.get(it.id) ?? sourceDefinitionName(rowText(it.latex, it.view)) ?? valueDefs.get(it.id) ?? letterValueName(rowText(it.latex, it.view), space.dims, valuedW)
    } catch {
      return null
    }
  }

  /** 遅れの積の行と、その入力の並び x=[…]（views/lagRows.ts。並びは座標と同じ字なので、定義としては渡らない） */
  const lags = $derived(lagRows(items.map((it) => (isAux(it) || it.param ? null : engineTextOf(it.latex, it.view)))))

  /** ほかの行の定義（関数 f(x) = … など）。計算エンジン用の式を改行でつなぐ（計画 docs/plan-math-notation.md の M1） */
  function currentDefinitions(except: PlotItem, own = true): string {
    // 複素数の図で描く定義の行 f(z) = … は z = f(x + iy) を頼むので、自分の定義も要る
    // 多変数関数の定義の行（multiRow.ts）も、f(x, y, z) = c などを頼むので同じ
    // 端が別の媒介変数の範囲を掛けた定義の行（spanRows.ts）も、P(u, …) を頼むので同じ
    const self = own && ((except.complexZ && complexSourceOf(except.latex)?.name !== undefined) || multiShown(except) !== null || spanned.uses.get(except.id)?.def !== undefined)
    // 漸化式と一般項のように、同じ数列をもう一度書いた行があれば、どちらが先かを伝える
    const sequence = isAux(except) || except.param ? null : sequenceDefinitionName(engineTextOf(except.latex, except.view) ?? '')
    const ranged = readsRanges(except.latex)
    const joints = new Map([...jointed.joints.values()].flatMap((j) => j.rows.map((id) => [id, j.owner] as const)))
    const declares = joints.size > 0 && !isAux(except) && except.latex !== undefined && declaredLetters(engineTextOf(except.latex, except.view)).length > 0
    // 行ごとの文（1 回の呼び出しの中では変わらないので、1 度だけ引く）
    const texts = items.map((it) => (isAux(it) ? null : engineTextOf(it.latex, it.view)))
    const companion = (text: string | null) => isCompanionRow(text) || isLagInput(text, lags) || (ranged && isRangeRow(text))
    const again = sequence !== null && items.some((it, k) => it !== except && !it.param && texts[k] !== null && sequenceDefinitionName(texts[k]) === sequence)
    const out: string[] = wedgeContext !== null && axiomRows.has(except.id) ? [wedgeContext] : []
    // 下の行 a=b が、この行 a²=b² を条件にしているなら、a=b は決める行として渡さない（条件の行が b²=b² になり、いつも真になる）
    const at = items.indexOf(except)
    const plainRows = texts.map((t, k) => (items[k].param || items[k].boolean ? null : t))
    const concluded = (k: number) => at >= 0 && k > at && !isAux(except) && !except.param && isConclusion(plainRows, k, at, sliderNames)
    // 決まりの行を書かずに使った四元数の単位 i, j, k（どの行にも、同じ読みが要る）
    if (cliffordContext === UNITS_RULE && !isAux(except) && !except.param) out.push(UNITS_RULE)
    // 双対の基底の決まりの行（まだ書いていなくても、書き方から分かるとき）
    // 変数の宣言。複素数の図の行（ℂ）は、z = f(x + iy) にして頼むので、宣言の読みと重ねない
    if (!except.complexZ) out.push(...(declarations.get(except.id) ?? []))
    if (covectors !== null && !isAux(except) && usesDual(engineTextOf(except.latex, except.view), covectors)) out.push(DUAL_RULE)
    for (const f of usedFamilies.split(' ')) if (f !== '') out.push(`@interval(${f})`)
    for (const [k, it] of items.entries()) {
      // 性質の行（文書 35 の DT3）は、自分の行も入れる（まとめを出すのは最後の性質の行なので、並びの中の場所が要る）
      // 値の表の行 f(1) = 0（文書 42 の ST1）は、ほかの性質の行と違って自分を入れない（自分と同じ値がもう書いてあるかを見るため）
      if ((it === except && (!axiomRows.has(it.id) || valueTables.has(it.id)) && !self && !again) || (!defNameOf(it) && (isAux(it) || !companion(texts[k]))) || laterRelation(texts, k, at) || concluded(k)) continue
      // 同じ名前の 2 つ目の行（f の定義の下の f(x, y) = 4）は定義でなく方程式。渡すと、上の行がこの行の右辺で描かれてしまう
      if (shadowedDefs[it.id]) continue
      // 1 つの図に合わせた行 ζ = 3e^{it} は、宣言の行 (ζ,η)∈ℂ² の文字を決めた定義ではない
      if (joints.has(it.id) && (joints.get(it.id) === joints.get(except.id) || declares)) continue
      try {
        // ⚙「ブール代数として読む」の定義の行は、描くときと同じ @boolean(…) の形で渡す（文書 9 の BL6）
        const text = it.boolean || isBooleanNotation(it.latex) ? `@boolean(${latexToText(booleanLatex(it.latex))})` : texts[k] ?? rowText(it.latex, it.view)
        // 宣言・決まりの行として、もう入っていれば重ねない（格子の行 Λ=ℤ+iℤ が 2 つあると、どちらか分からない）
        if (!out.includes(text)) out.push(text)
      } catch {
        // 変換できない行は使わない
      }
    }
    // dy/dx・y'(2) の行には、y を決める曲線の行 y=x^3 も（views/curveRows.ts）
    if (!isAux(except) && !except.param && (readsCurve(engineTextOf(except.latex, except.view)) || equationOfMotion(engineTextOf(except.latex, except.view)))) {
      const rows = items.map((it, k) => (it.param || it.boolean || shadowedDefs[it.id] ? null : texts[k]))
      for (const k of curveRowsFor(rows, items.indexOf(except))) {
        if (!out.includes(rows[k]!)) out.push(rows[k]!)
        // y(x)=… と名前を付けて決めた行は、解でないことも言えるように、書いた形も渡す
        const named = writtenAsFunction(items[k].latex, rows[k]!)
        if (named !== null && !out.includes(named)) out.push(named)
      }
    }
    // 使う定義 V=π∫y²dx・a=y(3) の y を決める行も（views/curveRows.ts）
    if (!isAux(except) && !except.param) {
      const rows = items.map((it, k) => (it.param || it.boolean || shadowedDefs[it.id] ? null : texts[k]))
      for (const k of graphsOfDefinitions(rows, out)) if (!out.includes(rows[k]!)) out.push(rows[k]!)
    }
    // 決めていない関数の条件の行 f''(x)=-f(x)（views/formalRows.ts）
    if (!isAux(except) && !except.param) {
      const rows = items.map((it, k) => (it.param || it.boolean ? null : texts[k]))
      for (const k of formalRowsFor(rows, items.indexOf(except))) if (!out.includes(rows[k]!)) out.push(rows[k]!)
    }
    // 公式の行の前提の行 A∩B=∅・X⟂Y・m=(a+b)/2（views/premiseRows.ts）
    if (!isAux(except) && !except.param) {
      // 2 つ目の E=… の行も、自分の条件の行は要る（views/motionRows.ts）
      const rows = items.map((it, k) => (it.param || it.boolean || (shadowedDefs[it.id] && it !== except) ? null : texts[k]))
      for (const k of premiseRowsFor(rows, items.indexOf(except), sliderNames)) if (!out.includes(rows[k]!)) out.push(rows[k]!)
      // 漸化式 T(n)=2T(n/2)+n の下の一般項 T(n)=n log₂n は、同じ名前の 2 つ目の行だが、初めの項 T(1)=0 の行も要る
      if (shadowedDefs[except.id]) {
        const at = items.indexOf(except)
        const all = rows.map((r, k) => (k === at ? texts[k] : r))
        for (const k of statementRowsFor(all, at, sliderNames)) if (all[k] !== null && !out.includes(all[k]!)) out.push(all[k]!)
      }
    }
    // 不定積分 F(x)=∫f dx の定数を決める行 F(0)=1（views/primitiveRows.ts）
    if (!isAux(except) && !except.param) {
      const rows = items.map((it, k) => (it.param || it.boolean ? null : texts[k]))
      for (const k of primitiveRowsFor(rows, items.indexOf(except), sliderNames)) if (!out.includes(rows[k]!)) out.push(rows[k]!)
    }
    // 複素解析の行の読み方を決める行（views/complexRows.ts。展開・正則・文字の範囲）
    if (!isAux(except) && !except.param) {
      // 上の行の T の成分を確かめる行 T_{ijk}=…（shadowedDefs）は、読み方を決める行ではない
      const checked = (it: PlotItem) => shadowedDefs[it.id] && it !== except && tensorHead(engineTextOf(it.latex, it.view) ?? '') !== null
      const rows = items.map((it, k) => (it.param || it.boolean || checked(it) ? null : texts[k]))
      for (const k of complexRowsFor(rows, items.indexOf(except))) if (!out.includes(rows[k]!)) out.push(rows[k]!)
    }
    // 解の値 y(2) の行には、その解を決める方程式の行も
    const equation = odeUses.get(except.id)
    if (equation !== undefined) {
      for (const row of equation.split(NEXT_ROW)) {
        const text = engineTextOf(row, undefined)
        if (text !== null && !out.includes(text)) out.push(text)
      }
    }
    // 一覧の順に並べる（漸化式と初項 a_1=p のように、前の行か後の行かで読みの決まるものがある）
    return [...inListOrder(out, texts), ...(isAux(except) || at < 0 ? [] : groupRowsFor(texts, items.map((it) => it.param !== undefined), at))].join('\n')
  }

  /** 前に計算し直したときに、あった定義・スライダーの名前 */
  let knownDefs = new Set<string>()
  let knownParams = new Set<string>()
  /** names のうち、増えた・消えた名前。値だけ変わった名前（スライダーを動かす間は毎コマ）では、文字を書いているだけの行を計算し直さない */
  const cameOrWent = (names: string[], before: Set<string>, now: Set<string>) => names.filter((n) => !before.has(n) || !now.has(n))

  /**
   * 定義 names が変わった・増えた・消えたとき、それを使う式と、エラーの式（未定義だった関数が定義されたかもしれない）を計算し直す。
   * `since` は、定義の行の文が今の形になった順番（初めての答えで、文だけで定義と分かる行のとき）: それより後に頼んだ行は、もうこの定義を
   * 渡してあるので頼み直さない（一覧を開いたとき、返事が 1 つ届くたびに計算中の全部の行を頼み直していた）
   */
  function defsChanged(names: string[], except?: PlotItem, since = Infinity) {
    // 数の欄の式（文書 20 の PF0）: 使った定義の名前は分からないので全部（定義を書き換えるのは打つときだけ）
    updateFieldExprs()
    // スライダーの範囲・刻み、座標の範囲の式も定義を使える（#191 #208）
    updateSliderBounds()
    updateSpaceRangeErrors()
    const defined = new Set(items.flatMap((it) => it.def ?? []))
    const fresh = cameOrWent(names, knownDefs, defined)
    knownDefs = defined
    for (const it of items) {
      if (it === except || (!it.error && (askedAt.get(it.id) ?? -1) > since)) continue
      // 0=∅ の行が出入りすると、集合の行の数字の読みが変わる（文書 31 の LF7）。x ∈ ℝ^n の行が出入りすると、|x| = 1 の x の読みが変わる（core/src/numbered.rs）。
      // z = 2 + 3i の行ができる前に計算した zw = 1 は、z を座標と読んでいて、使った定義に z が無い（文字で見分ける。lib/staleReply.ts）
      const uses = it.usedDefs?.some((n) => names.includes(n)) || (names.includes('0') && /\d/.test(it.latex)) || fresh.some((n) => writesName(it.latex, n))
      // 複素の時間でたどる図は、新しく書いた経路 C: t = … も描く（式に名前が出ない。views/motionRow.ts）
      const paths = fresh.length > 0 && motionOf(it) === 'time' && motionOn(it)
      if (uses || paths || it.error || running.has(it.id)) schedule(it, 0)
      // 積分の図: 途中までの値・近似の値は画面側で計算しているので、定義が変わったら計算し直す（パラメータと同じ。#190）
      if (uses && !isAux(it) && integralItem(it)) updateIntegral(it, 0)
    }
  }

  /** 脱出時間・ニュートン法・収束・iterate の行（文書 3 の F7 の 2） */
  const FRACTAL_ROW = /\\operatorname\{(?:escape|newton|iterate|converge)\}/
  /** フラクタルの行だけが使う定義の名前（ほかの描く行も使う定義は入れない）。この定義の行は図を描かない（文書 3 の F7 の 2） */
  let fractalOnly = new Set<string>()
  /** 描く行・パラメータの行・フラクタルの行のどれかが使う定義の名前（文書 21 の D13。座標を使う漸化式の行は、使われていなければ脱出時間の図を自分で描く） */
  let defsUsed = new Set<string>()

  /** 行の使った定義が変わったとき、フラクタルの行だけが使う定義を数え直し、入った・外れた定義の行を描き直す */
  function fractalDefsChanged() {
    const fractal = new Set<string>()
    const elsewhere = new Set<string>()
    const named = new Set<string>()
    for (const it of items) {
      // 定義の行どうしの使い方（g(x) = f(x) + 1）は数えない。描く行・パラメータの行が使えば、ほかの行も使う定義
      if (FRACTAL_ROW.test(it.latex)) for (const n of it.usedDefs ?? []) fractal.add(n)
      else if (!it.def) for (const n of it.usedDefs ?? []) elsewhere.add(n)
      // 名前を付けた図 B={(x,a_n)∣…} も、a_n を使う行（a_n の行は、自分の脱出時間の図を描かない）
      else for (const n of it.usedDefs ?? []) if (n !== it.def) named.add(n)
    }
    const next = new Set([...fractal].filter((n) => !elsewhere.has(n)))
    const used = new Set([...fractal, ...elsewhere, ...named])
    const moved = [...next].filter((n) => !fractalOnly.has(n)).concat([...fractalOnly].filter((n) => !next.has(n)))
    const movedUse = [...used].filter((n) => !defsUsed.has(n)).concat([...defsUsed].filter((n) => !used.has(n)))
    fractalOnly = next
    defsUsed = used
    if (moved.length === 0 && movedUse.length === 0) return
    for (const it of items) if (it.def && (moved.includes(it.def) || movedUse.includes(it.def))) schedule(it, 0)
  }

  /**
   * 数列の定義の行 `name` を、ほかの行が使っているか（文書 21 の D13）。計算した行の使った定義と、
   * まだ計算していない脱出時間などの行の文字（`\operatorname{escape}(z_0, N)` の `z_`）を見る（開いた直後に自動の図を一度描いてしまわないように）
   */
  function sequenceUsedElsewhere(name: string, self: PlotItem): boolean {
    if (defsUsed.has(name)) return true
    return items.some((it) => it !== self && FRACTAL_ROW.test(it.latex) && it.latex.includes(`${name}_`))
  }

  /** ほかの行で x R y・R⁻¹・S∘R・[a]_R として使われた関係の名前（文書 13 の D3 の (3)。この名前の定義の行は判定を出す） */
  let relationUsed = new Set<string>()
  /** 行ごとの、関係として使った名前（latex と使った定義が同じなら数え直さない） */
  const relationUsesOf = new Map<number, { latex: string; defs: string; names: string[] }>()

  /** 行の使った定義が変わったとき、関係として使われた名前を数え直し、入った・外れた名前の定義の行を判定し直す（D3 の (3)） */
  function relationUsesChanged() {
    const next = new Set<string>()
    for (const it of items) {
      const defs = (it.usedDefs ?? []).filter((n) => [...n].length === 1 && n !== it.def)
      if (defs.length === 0) continue
      const key = defs.join(',')
      let memo = relationUsesOf.get(it.id)
      if (!memo || memo.latex !== it.latex || memo.defs !== key) {
        let text = ''
        try {
          text = rowText(it.latex, it.view)
        } catch {
          // 変換できない行は数えない
        }
        memo = { latex: it.latex, defs: key, names: defs.filter((n) => usesAsRelation(text, n)) }
        relationUsesOf.set(it.id, memo)
      }
      for (const n of memo.names) next.add(n)
    }
    const moved = [...next].filter((n) => !relationUsed.has(n)).concat([...relationUsed].filter((n) => !next.has(n)))
    relationUsed = next
    if (moved.length === 0) return
    for (const it of items) if (it.def && moved.includes(it.def) && it.relationAvailable) schedule(it, 0)
  }

  /** 2D の画面が止まったとき: 判定を飛ばした行（動かしている間）と、判定した範囲が今の画面と違う行を調べ直す（文書 13 の RL7） */
  function relationRecheck(v: Rect) {
    for (const it of items) {
      // 「写像か」の帯（RL8）を数えた行も（自動で帯を出さなかった行も、動かした後は数え直す）
      if (!(it.relationResult || it.relationCountsResult) || placed.get(it.id) === 'pane') continue
      const w = it.relationView
      const moved = !w || w[0] !== v.x0 || w[1] !== v.x1 || w[2] !== v.y0 || w[3] !== v.y1
      if ((it.relationStale || it.relationCountsStale || moved) && !coarseItems.has(it.id)) schedule(it, 0)
    }
  }

  /** 2D の画面が止まったとき: 凸性を飛ばした行（動かしている間）と、調べた範囲が今の画面と違う行を調べ直す（文書 13 の PO1） */
  function convexRecheck(v: Rect) {
    for (const it of items) {
      if (!it.convex || !it.convexResult || placed.get(it.id) === 'pane') continue
      const w = it.convexView
      const moved = !w || w[0] !== v.x0 || w[1] !== v.x1 || w[2] !== v.y0 || w[3] !== v.y1
      if ((it.convexStale || moved) && !coarseItems.has(it.id)) schedule(it, 0)
    }
  }

  /** 式ごとの、最後に計算した定義の行の式（中身が変わったら、それを使う式を計算し直す） */
  const lastDefSource = new Map<number, string>()

  /** はり合わせ・商の行（views/quotientRows.ts）の、最後に渡した文。変わったら、角括弧・∼ のある行を計算し直す */
  const lastCompanion = new Map<number, string>()
  /** 積分記号の下に経路のある行。書き換わったら、範囲だけの行の文を直す */
  const circleRows = new Set<number>()
  /** 範囲だけの行（0 ≤ t ≤ 1）ごとの、最後に見た経路の名前。経路や積分の行が変わったら、範囲の行の文を直す */
  const rangePaths = new Map<number, string | null>()
  const rangePathOf = (item: PlotItem) => pathOfRange(engineTextOf(item.latex, item.view), items.map((it) => (it === item || isAux(it) ? null : engineTextOf(it.latex, it.view))))
  const rangeOwnerOf = (item: PlotItem) => argumentOfRange(engineTextOf(item.latex, item.view), items.map((it) => (it === item || isAux(it) ? null : engineTextOf(it.latex, it.view))))
  /** 範囲の行 `item` を、係数の動く方程式の根を追う行（views/braidRows.ts）が使っているか */
  const tracesRoots = (item: PlotItem) => braidRowsFor(items.map((it) => (isAux(it) || it.param || it.boolean ? null : engineTextOf(it.latex, it.view))), items.indexOf(item)).length > 0
  /** 文字の範囲だけの行 `item` を、別の行が使っているか */
  function usedAsRange(item: PlotItem): boolean {
    const rows = items.map((it) => (isAux(it) || it.param || it.boolean ? null : engineTextOf(it.latex, it.view)))
    const own = items.indexOf(item)
    return rows.some((r, k) => k !== own && r !== null && complexRowsFor(rows, k).includes(own))
  }
  /** 不定積分・決めていない関数を使う行ごとの、渡している条件の行の文（views/primitiveRows.ts・formalRows.ts・premiseRows.ts）。変わったら計算し直す */
  const lastPrimitive = new Map<number, string>()
  /** 下の行の公式の条件として渡している行（α+β=3 など。値が無くても誤りではない。views/premiseRows.ts） */
  let premiseIds = $state.raw<ReadonlySet<number>>(new Set())
  /** そのうち、単独では「どの値でも」の主張と読まれる行（a⃗·b⃗=0・AB=BA） */
  let assumedIds = $state.raw<ReadonlySet<number>>(new Set())
  function notePrimitives(item?: PlotItem) {
    const rows = items.map((it) => (isAux(it) || it.param || it.boolean ? null : engineTextOf(it.latex, it.view)))
    if (lastPrimitive.size === 0 && !items.some((it) => it.param) && !rows.some((r) => primitiveName(r) !== null || formalCondition(r) || isPremiseRow(r))) {
      if (premiseIds.size > 0) premiseIds = new Set()
      if (assumedIds.size > 0) assumedIds = new Set()
      return
    }
    const premises = new Set<number>()
    const all = items.map((it) => (isAux(it) || it.boolean ? null : engineTextOf(it.latex, it.view)))
    const sliders = items.map((it) => it.param !== undefined)
    items.forEach((it, k) => {
      const given = rows[k] === null ? [] : premiseRowsFor(rows, k, sliderNames)
      given.forEach((j) => premises.add(items[j].id))
      groupPremisesFor(all, sliders, k).forEach((j) => premises.add(items[j].id))
      const now = rows[k] === null ? '' : [...primitiveRowsFor(rows, k, sliderNames), ...formalRowsFor(rows, k), ...given].map((j) => rows[j]).concat(groupRowsFor(all, sliders, k)).join('\n')
      const before = lastPrimitive.get(it.id) ?? ''
      if (now === '') lastPrimitive.delete(it.id)
      else lastPrimitive.set(it.id, now)
      if (now !== before && it !== item) schedule(it, 0)
    })
    if (premises.size !== premiseIds.size || [...premises].some((id) => !premiseIds.has(id))) premiseIds = premises
    const assumed = new Set(items.flatMap((it, k) => (premises.has(it.id) && isOpenClaim(rows, k, sliderNames) ? [it.id] : [])))
    if (assumed.size !== assumedIds.size || [...assumed].some((id) => !assumedIds.has(id))) assumedIds = assumed
  }

  function noteCompanion(item: PlotItem, source: string | null) {
    notePrimitives(item)
    for (const it of items) if (it !== item && rangePaths.has(it.id) && (rangePaths.get(it.id) !== rangePathOf(it) || !!it.error === (rangeOwnerOf(it) !== null))) schedule(it, 0)
    if (source?.includes('@intset(') || circleRows.has(item.id)) {
      if (source?.includes('@intset(')) circleRows.add(item.id)
      else circleRows.delete(item.id)
      for (const it of items) if (it !== item && it.rangeSliders !== undefined && !!it.error === usedAsRange(it)) schedule(it, 0)
    }
    const range = isRangeRow(source)
    const curve = isCurveRow(source) || equationOfMotion(source)
    const complex = isComplexRow(source)
    const now = range || curve || complex || isCompanionRow(source) || isLagInput(source, lags) ? source : null
    const before = lastCompanion.get(item.id) ?? null
    if (now === (lastCompanion.get(item.id) ?? null)) return
    if (now === null) lastCompanion.delete(item.id)
    else lastCompanion.set(item.id, now)
    const curves = curve || isCurveRow(before) || equationOfMotion(before)
    const reads = (it: PlotItem) => (curves && (readsCurve(engineTextOf(it.latex, it.view)) || equationOfMotion(engineTextOf(it.latex, it.view)))) || (range || isRangeRow(before) ? readsRanges(it.latex) : (isCompanionRow(source) || isCompanionRow(before)) && readsCompanions(it.latex))
    const input = isLagInput(source, lags) || isLagInput(before, lags)
    for (const it of items) if (it !== item && !isAux(it) && (reads(it) || (input && readsLag(engineTextOf(it.latex, it.view), lags)))) schedule(it, 0)
    // 複素解析の行を使う行（消えた・替わった行を使っていた行も）
    if (complex || isComplexRow(before)) {
      const rows = items.map((it) => (isAux(it) || it.param || it.boolean ? null : engineTextOf(it.latex, it.view)))
      if (!mayReach(rows, source) && !mayReach(rows, before)) return
      // 消した行は、もう並びに無い: 使っていた行を探すため、前の文を終わりに置く
      const own = items.includes(item) ? items.indexOf(item) : rows.length
      const old = [...rows.slice(0, own), before, ...rows.slice(own + 1)]
      items.forEach((it, k) => {
        if (it !== item && rows[k] !== null && (complexRowsFor(rows, k).includes(own) || complexRowsFor(old, k).includes(own))) schedule(it, 0)
      })
    }
  }

  /** 計算の結果から、この行が定義の行かを覚え、定義が変わったら使う式を計算し直す */
  function noteDefinition(item: PlotItem, name: string | null, source: string) {
    noteCompanion(item, isAux(item) ? null : engineTextOf(item.latex, item.view))
    const prev = item.def ?? null
    const seen = textSeen.get(item.id)
    const told = prev === null && !lastDefSource.has(item.id) && seen?.latex === item.latex && name !== null && sourceDefinitionName(source) === name
    item.def = name ?? undefined
    const changed = prev !== name || (name !== null && lastDefSource.get(item.id) !== source)
    // 1 行に並べた漸化式は、名前がいくつもある
    const more = [lastDefSource.get(item.id) ?? '', source].flatMap(systemNames)
    if (name) lastDefSource.set(item.id, source)
    else lastDefSource.delete(item.id)
    if (changed) defsChanged([...new Set([prev, name, ...more])].filter((n): n is string => n !== null), item, told ? seen.at : Infinity)
  }

  /** 範囲で重ねるパラメータ → [最小, 最大]。at なら、値を動かしていて、通る領域を薄い層で重ねるもの（syncShell） */
  function currentStacks(at = false): Record<string, [number, number]> {
    const out: Record<string, [number, number]> = {}
    for (const it of items) {
      if (it.param && !it.error && it.slider.stack && !!it.slider.stackAt === at && !(it.param.name in out)) {
        out[it.param.name] = [it.slider.min, it.slider.max]
      }
    }
    return out
  }

  /** まだ計算の終わっていないパラメータの行を待っている式（誤りを出さずに待っている。番号） */
  const awaitingParam = new Set<number>()
  /** 古い誤りの返事を、出さずに頼み直した回数（続けて何回か。lib/staleReply.ts。番号 → 回数） */
  const heldErrors = new Map<number, number>()

  function retryAwaiting(id: number) {
    awaitingParam.delete(id)
    const it = items.find((x) => x.id === id)
    if (it) schedule(it, 0)
  }

  /**
   * パラメータ names が変わった・増えた・消えたとき、それを使う式を計算し直す。
   * エラーの式（未定義だった文字が定義されたかもしれない）と、計算中の式（古い値で計算している）も含める
   */
  function paramsChanged(names: string[], except?: PlotItem, skip: PlotItem[] = []) {
    // 説明の行数が変わっても下の行が揺れないように、欄の高さを今の高さで留めてから
    holdHeights()
    // 値の決まる行 b = 2a・c = b − a を、図を頼む前に同じ瞬間の組にそろえる（lib/settleParams.ts）
    names = [...names, ...settleDerived(names, except)]
    // 数の欄の式（文書 20 の PF0）: 行を頼む前に欄の値を入れる（表示範囲の replotAll と a を使う行の schedule は同じ行の頼みにまとまる）
    updateFieldExprs(names)
    updateSliderBounds()
    updateSpaceRangeErrors()
    const given = new Set(Object.keys(currentParams()))
    const fresh = cameOrWent(names, knownParams, given)
    knownParams = given
    if (fresh.length > 0) notePrimitives()
    // 計算エンジンが使った名前に入れない行（A = kI + N の下の A^n・軌道 O((a,b,c))）
    const through = readersThrough(items.filter((it) => !it.param), names)
    for (const it of items) {
      if (it === except || skip.includes(it)) continue
      // はり合わせの行 (0,a) ∼ (1,a) は、a がスライダーかどうかで、宣言か問いかが変わる（宣言と読んだときは、a を使った印が付かない）
      const glued = it.latex.includes('\\sim') && isCompanionRow(engineTextOf(it.latex)) && names.some((n) => new RegExp(`(?<![A-Za-z\\\\])${n}(?![A-Za-z])`).test(engineTextOf(it.latex) ?? ''))
      // 決めていない文字をどの値でもよいと読んだ行には、使った印が付かない（同じ値のスライダーを足したときに、偽のまま残る）
      // 不定積分の行は、渡している条件の行 F(a)=b の文字も見る
      const free = fresh.some((n) => writesName(it.latex, n) || writesName(lastPrimitive.get(it.id) ?? '', n))
      const uses = glued || free || through.has(it.id) || it.usedParams.some((n) => names.includes(n)) || it.params.some((n) => names.includes(n))
      // 定理の相手側（BD7）は、行の値が出直すまで薄くする
      // 積分の図を出して隠した行は計算し直さない（値も出直さない）ので、相手側の計算をここで予定する
      if (uses && partners[it.id]) {
        if (it.visible) partners[it.id].stale = true
        else updatePartner(it)
      }
      const waiting = awaitingParam.delete(it.id)
      if (uses || it.error || waiting || running.has(it.id)) schedule(it, 0)
    }
    // 積分の図: 途中までの積分の値は画面側で計算しているので、スライダーが変わったら計算し直す
    // （矢印・今の点も、範囲の端がスライダーの式なら動く）。待たずに頼む: 値は ▶ の間は毎コマ変わるので、待ってから頼むと、
    // 毎コマ付け直されていつまでも計算されない（計算中に変わった分は、次の 1 回にまとまる）。
    // 変わった値を使う図の行は上の一巡で頼んであるので、ここでは中身の変わった図だけを頼む（関係のないスライダーで ∫₀² t² dt の塗りを計算し直さない）
    for (const it of items) {
      if (it !== except && !isAux(it) && integralItem(it)) updateIntegral(it, 0, true)
    }
  }

  /** 値の決まる行の名前 → その値を出したときの、使った値 */
  const derivedBasis = new Map<string, Params>()
  /** 計算エンジンの返事を待っている、値の決まる行の名前 */
  const derivedLate = new Set<string>()
  /** 値の決まる行の、画面の側での計算の時間（行の id → 式と、続けて重かった回数。2 回続いたら計算エンジンに任せる） */
  const derivedCost = new Map<number, { latex: string; slow: number }>()
  /** 行の id → 直前の依頼に渡した値の組 */
  const sentParams = new Map<number, Params>()
  /** 項や標本の数で重さの変わる書き方。値によって急に重くなるので、画面の側では計算しない */
  const LONG_WORK = /\\(sum|prod|i*int|oint|lim|limsup|liminf|sup|inf|max|min|det|operatorname)\b/
  const pickParams = (from: Params, names: readonly string[]): Params => Object.fromEntries(names.flatMap((n) => (from[n] ? [[n, from[n]]] : [])))

  const lateBasis = (now: Params) => new Map([...derivedLate].flatMap((n): [string, Params][] => (n in now && derivedBasis.has(n) ? [[n, derivedBasis.get(n)!]] : [])))

  /** names から値の決まる行のうち、軽い行をその場で計算し直す。返すのは値の変わった名前（重い行は返事を待つ） */
  function settleDerived(names: string[], except?: PlotItem): string[] {
    const rows = items.flatMap((it) =>
      it !== except && it.param && !it.error && !isAux(it) && it.usedParams.length > 0 && !repeatedParams.has(it.id)
        ? [{ id: it.id, name: it.param.name, uses: it.usedParams.filter((n) => n !== it.param!.name), it }]
        : [],
    )
    if (rows.length === 0) return []
    const { moved, waiting } = settle(rows, names, currentParams(), (row, all) => {
      const it = row.it
      const right = it.latex.split('=')
      const known = derivedCost.get(it.id)
      const usedDefs = it.usedDefs ?? []
      if (right.length !== 2 || it.slider.complex || it.paramNote !== undefined || (known?.latex === it.latex && known.slow > 1)) return null
      if (LONG_WORK.test(right[1]) || items.some((d) => d.def !== undefined && usedDefs.includes(d.def) && LONG_WORK.test(d.latex))) return null
      // 上流に返事待ちの行があれば、その値を出したときの組で計算する（この行も、返事が追いつくまでは待っている扱い）
      const params = consistentParams(all, row.uses, lateBasis(all))
      if (params === null) return null
      const t = performance.now()
      const v = evalValue(right[1], params, () => {}, usedDefs.length > 0 ? currentDefinitions(it) : '')
      const slow = performance.now() - t > HEAVY_MS
      derivedCost.set(it.id, { latex: it.latex, slow: slow ? (known?.latex === it.latex ? known.slow : 0) + 1 : 0 })
      if (v === null || 'error' in v) return null
      derivedBasis.set(row.name, pickParams(params, row.uses))
      if (params === all) derivedLate.delete(row.name)
      else derivedLate.add(row.name)
      return v.value
    })
    for (const { row, value } of moved) {
      row.it.param!.re = value
      row.it.param!.im = 0
    }
    for (const row of waiting) derivedLate.add(row.name)
    return moved.map((m) => m.row.name)
  }

  /** 図の依頼に渡す値の組。返事を待っている行を使う図には、その行の値を出したときの元の値を渡す */
  function requestParams(item: PlotItem): Params {
    const now = currentParams(item)
    // そろう組が無い間（重い行が 2 つ並んで、別々に進んでいる）は、直前のそろった組のまま。両方の返事が追いつけば今の値になる
    const out = consistentParams(now, item.usedParams, lateBasis(now)) ?? sentParams.get(item.id) ?? now
    sentParams.set(item.id, out)
    return out
  }

  /**
   * スライダーの範囲を式（0 ≤ c ≤ b など）で決めている行の、範囲を計算し直す。
   * 範囲で重ねているパラメータの範囲が変わったら、それを使う式も計算し直す
   */
  function updateSliderBounds() {
    const all = currentParams()
    const changed: string[] = []
    for (const it of items) {
      const stepExpr = it.slider.stepExpr?.trim() ?? ''
      // 式で決めた範囲・刻みの無い行（ほとんどの行）では、定義の一覧を作らない（1 つ作るのに行の数だけかかり、スライダーの 1 歩ごとに全部の行で作っていた）
      if (stepExpr === '' && !it.slider.bounds) {
        if (it.slider.step !== undefined) it.slider.step = undefined
        if (it.sliderError !== undefined) it.sliderError = undefined
        continue
      }
      // 自分自身は使えない（c の範囲を c で決めることはできない）
      const params = { ...all }
      if (it.param) delete params[it.param.name]
      // ほかの行の定義（範囲・刻みに f(a) を書ける。#191）。f が自分を使えば、自分は params に無いので誤りになる
      const defs = currentDefinitions(it)
      // 刻み（Step）
      let stepError: string | undefined
      if (stepExpr === '') it.slider.step = undefined
      else {
        const s = evalValue(stepExpr, params, updateSliderBounds, defs)
        if (s && 'error' in s) stepError = `刻み: ${s.error}`
        else if (s && !(s.value > 0)) stepError = '刻み: 0 より大きい値にしてください'
        else if (s) it.slider.step = s.value
      }
      if (!it.slider.bounds) {
        it.sliderError = stepError
        continue
      }
      const r = evalBounds(it.slider.bounds, params, updateSliderBounds, defs)
      if (!r) continue // 計算エンジンの準備待ち
      if ('error' in r) {
        it.sliderError = r.error
        continue
      }
      it.sliderError = stepError
      if (r.min !== it.slider.min || r.max !== it.slider.max) {
        it.slider.min = r.min
        it.slider.max = r.max
        if (it.slider.stack && it.param) changed.push(it.param.name)
      }
    }
    if (changed.length > 0) paramsChanged(changed)
  }

  // ---- 数だけの欄に書いた式（文書 20 の PF0） ----
  // 欄に a・2a+1 のような式を書くと、ここで今のパラメータと定義で値にし、欄の今の set 関数で入れる（2.1）。
  // 欄が画面に無くても（設定を閉じていても）付いていく。PF1〜PF3 は globalField（と式ごとの表）に欄を足す

  /**
   * 全体の欄の鍵 → 今の値と set 関数（欄を手で書き換えたときと同じ関数。速い道もそのまま通る）。表示範囲（domain.*）は
   * 6 つを組で入れる（applyDomainExprs）ので、ここには無い。持ち主（グループ・座標系・座標）が無くなった鍵は null（飛ばす）
   */
  function globalField(key: string): { get: () => number; set: (v: number) => void } | null {
    // A2〜A7: 設定のカード（細かさ・枚数・遠近感は値が変わったときだけ全部の行。D3）
    if (key === 'resolution') return { get: () => resolution, set: (v) => { resolution = v; replotAll(0) } }
    if (key === 'implicitResolution') return { get: () => implicitResolution, set: (v) => { implicitResolution = v; replotAll(0) } }
    if (key === 'space.samples') return { get: () => space.samples, set: (v) => { space.samples = v; replotAll(0) } }
    if (key === 'space.perspective') return { get: depth4, set: (v) => setDepth4(v, false) }
    if (key === 'perspective') return { get: () => perspective, set: (v) => { perspective = v; viewer?.setPerspective(cameraStrength()) } }
    if (key === 'cut.pos') return { get: () => cut.pos, set: (v) => void setCut({ pos: v }) }
    // A8: 表示しない座標の断面の値（setSlice の GPU の速い道を通る）
    const sl = /^slice\.(\d+)$/.exec(key)
    if (sl) {
      const k = Number(sl[1])
      return k < space.dims ? { get: () => space.slice[k], set: (v) => setSlice(k, v) } : null
    }
    // A9・A10: 全体・グループの回転角と中心（式だけの回転は itemField）
    const g = /^group\.(\d+)\./.exec(key)
    const gid = g ? Number(g[1]) : GLOBAL_GROUP
    if (g && !groups.some((x) => x.id === gid)) return null
    if (rotPartOf(key)) return rotationField(gid, key)
    // A11: 座標系の移行 s
    const mo = /^coord\.(\d+)\.morph$/.exec(key)
    if (mo) {
      const c = coordSystems.find((x) => x.id === Number(mo[1]))
      return c ? { get: () => c.morph, set: (v) => setMorph(c.id, v) } : null
    }
    // A12: 2D 断面の位置（今の平面なら setFlatPos の速い道。ほかの平面は位置を覚えるだけ）
    const fp = /^flat\.pos\.([0-2])$/.exec(key)
    if (fp) {
      const p = Number(fp[1]) as FlatPlane
      const now = () => !surfaceSys() && planeOf(space) === p
      return {
        get: () => (now() ? currentFlatPos() : positionsOf(space)[p]),
        set: (v) => {
          if (now()) return setFlatPos(v)
          const pos = positionsOf(space)
          pos[p] = v
          space.flatPos = pos
        },
      }
    }
    const fc = /^flatCoord\.(\d+)\.pos\.([0-2])$/.exec(key)
    if (fc) {
      const cid = Number(fc[1])
      const k = Number(fc[2]) as CoordPlane
      if (!coordSystems.some((c) => c.id === cid)) return null
      const now = () => surfaceSys()?.id === cid && coordStateOf(space).plane === k
      return {
        get: () => (now() ? currentFlatPos() : coordStateOf(space, cid).pos[k]),
        set: (v) => {
          if (now()) return setFlatPos(v)
          const st = coordStateOf(space, cid)
          st.pos[k] = v
          space.flatCoordState = withCoordState(space, cid, st)
        },
      }
    }
    return null
  }

  /** 回転 gid の回転角・中心の欄（key は 'rot.01'・'center.2'。グループの前置きは付いていてもよい）。今の次元に無い座標なら null */
  function rotationField(gid: number, key: string): { get: () => number; set: (v: number) => void } | null {
    const part = rotPartOf(key)
    if (!part) return null
    const n = rotDims(space.dims)
    if ('center' in part) {
      const k = part.center
      if (k >= n) return null
      return {
        get: () => rotationIn(gid).center[k] ?? 0,
        set: (v) => {
          const r = rotationIn(gid)
          const center = [...r.center]
          center[k] = v
          setRotation(gid, r.rotation, center)
        },
      }
    }
    const idx = pairs(n).findIndex(([i, j]) => i === part.pair[0] && j === part.pair[1])
    if (idx < 0) return null
    return {
      get: () => rotationIn(gid).rotation[idx] ?? 0,
      set: (v) => {
        const r = rotationIn(gid)
        const rotation = [...r.rotation]
        rotation[idx] = v
        setRotation(gid, rotation, r.center)
      },
    }
  }

  /** 計算の準備ができたら全部を計算し直す（evalValue の onReady。同じ関数を渡して、待ちを 1 つにまとめる） */
  const refreshFieldExprs = () => updateFieldExprs()

  /**
   * 欄 keys の式を今のパラメータ・定義で計算して入れる。delay は表示範囲を変えたときの描き直しの待ち（a から来たら 0。D3）。
   * 先に全部を計算してから set 関数を呼ぶ（時間の「計算」は式の計算だけ。set 関数の仕事は「値を入れるまで」に入る。PF2 の行の欄と同じ）
   */
  function evalFieldKeys(keys: string[], delay = 0) {
    if (keys.length === 0) return
    const t0 = performance.now()
    const params = currentParams()
    const defs = currentDefinitions({} as PlotItem)
    const evaluate: Evaluate = (latex) => {
      const r = evalValue(latex, params, refreshFieldExprs, defs)
      if (r === null) return null
      return 'error' in r ? { error: r.error, missing: missingOf(r.error) } : { value: r.value, uses: lastUsedParams() }
    }
    const values: [string, number][] = []
    for (const key of keys) {
      const latex = fieldExprs[key]
      if (latex === undefined) continue
      const s = evalField(latex, evaluate)
      if (!s) continue // 計算エンジンの準備待ち（できたら refreshFieldExprs）
      if ('value' in s) {
        const rule = ruleOf(key, 'global')
        if (rule) {
          const r = applyRule(rule, s.value)
          s.value = r.value
          if (r.note) s.note = r.note
        }
        values.push([key, s.value])
      }
      // 同じ結果なら書き換えない（a を動かすたびに欄と 1 行を描き直さない）
      if (JSON.stringify(fieldState[key]) !== JSON.stringify(s)) fieldState[key] = s
    }
    const t1 = performance.now()
    let domainTouched = false
    let endsTouched = false
    for (const [key, v] of values) {
      if (domainKeyOf(key)) domainTouched = true
      else if (SLICE_END.test(key)) endsTouched = true
      else {
        const f = globalField(key)
        if (f && f.get() !== v) f.set(v)
      }
    }
    if (domainTouched) applyDomainExprs(delay)
    if (endsTouched) applySliceRange()
    fieldTimes.push([keys.length, t1 - t0, performance.now() - t0])
    if (fieldTimes.length > 200) fieldTimes.shift()
  }

  /**
   * 数の欄の式を計算し直す。names（変わったパラメータの名前）があれば、それを使う欄と誤りの欄だけ（D3）。無ければ全部
   * （定義が変わった・開いた・計算エンジンの準備ができた）
   */
  function updateFieldExprs(names?: string[]) {
    if (Object.keys(fieldExprs).length > 0) evalFieldKeys(names ? affected(fieldExprs, fieldState, names) : Object.keys(fieldExprs))
    // 式ごとの欄（PF2）: 行ごとに同じく、使った名前が重なる欄と誤りの欄だけ
    for (const it of items) {
      const exprs = it.fieldExprs
      if (exprs && Object.keys(exprs).length > 0) evalItemFieldKeys(it, names ? affected(exprs, it.fieldState ?? {}, names) : Object.keys(exprs))
    }
  }

  /** 欄 key を式 latex で決める（null なら外す）。結んだらすぐ 1 回計算して入れる。item があれば、その式の欄（PF2 の bindItemField） */
  function bindField(key: string, latex: string | null, item?: PlotItem) {
    if (item) return bindItemField(item, key, latex)
    if (latex === null) {
      if (!(key in fieldExprs)) return
      delete fieldExprs[key]
      delete fieldState[key]
      if (domainKeyOf(key)) domainExprNote = ''
      return
    }
    if (fieldExprs[key] === latex) return
    fieldExprs[key] = latex
    delete fieldState[key]
    // 打っている途中も 1 文字ごとに入れる。描き直しは欄に数を打ったとき（setBound）と同じく少し待つ
    evalFieldKeys([key], 300)
  }

  /** 欄の式を外す（持ち主のグループ・座標系・座標が無くなった・回転をリセットした）。item があれば、その式の欄 */
  function dropFieldKeys(item: PlotItem | undefined, drop: (key: string) => boolean) {
    if (item) {
      for (const key of Object.keys(item.fieldExprs ?? {})) if (drop(key)) bindItemField(item, key, null)
      return
    }
    for (const key of Object.keys(fieldExprs)) {
      if (!drop(key)) continue
      delete fieldExprs[key]
      delete fieldState[key]
    }
  }

  /** 全体の欄 key の結び付け（パネルに渡す）。onBind は式を書いた・外したときに先にすること（▶ を止めるなど） */
  function fieldBinding(key: string, onBind?: (latex: string | null) => void, item?: PlotItem): FieldBinding {
    return {
      expr: item ? item.fieldExprs?.[key] : fieldExprs[key],
      state: item ? item.fieldState?.[key] : fieldState[key],
      onExpr: (l) => {
        onBind?.(l)
        bindField(key, l, item)
      },
    }
  }

  /** 回転 gid（全体・グループ・式だけ）の回転のパネルの欄。式を書いたら、その角の ▶ を止める（欄と ▶ が同じ値を取り合わない） */
  function rotationFields(gid: number): FieldHost {
    const item = gid < 0 ? items.find((x) => x.id === -gid) : undefined
    return {
      of: (key) =>
        fieldBinding(
          gid < 0 ? key : rotOwnerKey(gid, key),
          (l) => {
            const part = rotPartOf(key)
            if (l === null || !part || !('pair' in part)) return
            const idx = pairs(rotDims(space.dims)).findIndex(([i, j]) => i === part.pair[0] && j === part.pair[1])
            if ((playing[gid] ?? []).includes(idx)) stopPlay(gid, [idx])
          },
          item,
        ),
      onAddSlider: addSliderTop,
      listNote: gid < 0,
    }
  }

  /** 設定のカードの欄（EditableValue）に渡す式の 3 つ（PF0 の表示範囲と同じ） */
  function settingField(key: string): { expr?: string; onExpr: (latex: string | null) => void; exprState?: FieldState } {
    return { expr: fieldExprs[key], onExpr: (l) => bindField(key, l), exprState: fieldState[key] }
  }
  /** 式で決めている欄のスライダーの title（D4） */
  const BOUND_TITLE = '欄の式で決めています（欄に数を書くと式が外れます）'

  /** 2D 断面の位置の、今の平面（座標面なら固定する座標）の欄の鍵 */
  function flatFieldKey(): string {
    const sys = surfaceSys()
    return sys ? flatPosKey(coordStateOf(space).plane, sys.id) : flatPosKey(planeOf(space))
  }

  // ---- 式ごとの数の欄に書いた式（文書 20 の PF2。式の ⚙ と、行の中の x₀・n・断面の値） ----
  // 式は item.fieldExprs（保存する）、結果は item.fieldState（保存しない）。値は今 ⚙ が呼ぶ set 関数で入れる（⚙ を閉じていても付いていく）

  /**
   * 行の欄の鍵 → 今の値と set 関数（⚙ の on… と同じ道）。set が文を返したら、値を入れなかった・変えた理由（欄の下の 1 行に足す）。
   * 欄が今の行に無い（近似が「なし」・断面の値を全体に戻した・塗りの無い行）なら何もしない。
   * states は計算したばかりの結果（色の範囲の両端を同じ a の組で入れる。無ければ it.fieldState）
   */
  function itemField(it: PlotItem, key: string, states = it.fieldState): { get: () => number | undefined; set: (v: number) => string | void } | null {
    /** 成分ごとの欄（prefix.0, prefix.1, …）の組: 式で決めているほかの成分は計算したばかりの値（a で一緒に動くとき、途中の古い組で入れない。色の範囲と同じ） */
    const combine = (prefix: string, base: readonly number[], k: number, v: number) =>
      base.map((x, i) => {
        if (i === k) return v
        const st = states?.[`${prefix}.${i}`]
        return it.fieldExprs?.[`${prefix}.${i}`] !== undefined && st && 'value' in st ? st.value : x
      })
    const look = () => paintLook(it.fractal)
    switch (key) {
      case 'accumAt':
        return { get: () => it.accumAt, set: (v) => setAccumAt(it, v) }
      case 'viewFrame': {
        // ▶ の欄は目盛り（時刻・段）の値。最も近いコマにする（文書 25）
        const f = it.scene?.frames
        if (!f || f.times[1] === 0) return null
        const times = part(it.scene!, f.times)
        const lead = it.scene!.lead ?? 0
        return { get: () => times[it.viewFrame ?? f.start], set: (v) => setViewFrame(it, lead + nearestFrame(times.subarray(lead), v)) }
      }
      case 'riemann.n':
        return { get: () => it.riemann?.n, set: (v) => void (it.riemann && setRiemann(it, it.riemann.method, v)) }
      case 'lineWidth':
        return { get: () => it.lineWidth, set: (v) => setLineWidth(it, v) }
      case 'opacity':
        // 欄は %（0〜100）
        return { get: () => it.opacity * 100, set: (v) => setOpacity(it, v / 100) }
      case 'layers':
        return { get: () => it.layers ?? 1, set: (v) => setLayers(it, v) }
      case 'fractal.period':
        return { get: () => it.fractal?.period, set: (v) => setFractal(it, { period: v }) }
      case 'fractal.shift':
        return { get: () => it.fractal?.shift, set: (v) => setFractal(it, { shift: v }) }
      case 'fractal.fade':
        return { get: () => it.fractal?.fade, set: (v) => setFractal(it, { fade: v }) }
      case 'fractal.edge':
        return { get: () => it.fractal?.edge, set: (v) => setFractal(it, { edge: v }) }
      case 'fractal.tilePeriod':
        return { get: () => it.fractal?.tilePeriod, set: (v) => setFractal(it, { tilePeriod: v }) }
      case 'grid.width':
        return { get: () => it.grid.width, set: (v) => setGrid(it, { ...it.grid, width: v }) }
      // ---- C の欄（PF3。もと type=number の欄。今の ⚙ の on… と同じ道） ----
      case 'nestStage':
        return { get: () => it.nestStage, set: (v) => setNestStage(it, v) }
      case 'conformal.lines':
        return { get: () => it.conformal?.lines ?? 16, set: (v) => setConformalGrid(it, { lines: v }) }
      case 'fractal.radius':
        return { get: () => fractalRadius(it.fractal), set: (v) => setFractal(it, { radius: v }) }
      case 'ifsPoints':
        return { get: () => it.ifsPoints ?? 100_000, set: (v) => setIfsPoints(it, v) }
      case 'setTerms':
        return { get: () => it.setTerms ?? 2000, set: (v) => setSetTerms(it, v) }
      case 'riemannSheets':
        return { get: () => it.riemannSheets ?? RIEMANN_SHEETS_DEFAULT, set: (v) => setRiemannSheets(it, v) }
      case 'basin.time':
        // 吸引域を外した行は何もしない（式は残す。もう一度入れると付いていく）
        return { get: () => (it.basin ? (it.basin.time ?? 50) : undefined), set: (v) => void (it.basin && setBasin(it, { time: v })) }
      case 'ftle.time':
        return { get: () => (it.ftle ? (it.ftle.time ?? 10) : undefined), set: (v) => void (it.ftle && setFtle(it, { time: v })) }
      case 'de.period':
        return {
          get: () => (typeof it.fractal?.period === 'number' && it.fractal.period > 0 ? it.fractal.period : DE_STEPS_PERIOD),
          set: (v) => setFractal(it, { period: v === DE_STEPS_PERIOD ? undefined : v }),
        }
      case 'paint.period':
        return { get: () => look().period, set: (v) => setFractal(it, { period: v }) }
      case 'de.bands':
      case 'paint.bands':
        return { get: () => look().bands, set: (v) => setFractal(it, { bands: v === PAINT_DEFAULTS.bands ? undefined : v }) }
      case 'de.shift':
        // 0〜1 に回す（DePaint の欄と同じ）。回した値が今と同じなら入れない
        return {
          get: () => look().shift,
          set: (v) => {
            const w = v - Math.floor(v)
            if (w !== look().shift) setFractal(it, { shift: w || undefined })
          },
        }
      case 'de.steps':
      case 'paint.steps':
        return { get: () => look().steps, set: (v) => setFractal(it, { steps: v >= 1 ? v : undefined }) }
      case 'paint.stripe':
        return { get: () => look().stripe, set: (v) => setFractal(it, { stripe: v === PAINT_DEFAULTS.stripe ? undefined : v }) }
      case 'paintRange.0':
      case 'paintRange.1': {
        const side = key === 'paintRange.0' ? 0 : 1
        return {
          get: () => (it.valuePaint ? (it.paintRange ?? it.paintShared ?? it.valuePaint)[side] : undefined),
          set: (v) => {
            const r = it.valuePaint ? (it.paintRange ?? it.paintShared ?? it.valuePaint) : undefined
            if (!r) return
            // 両端を式で決めていれば、もう一方も式の今の値で組にする（a で両端が一緒に動くとき、途中の古い組で逆にしない。表示範囲と同じ）
            const other = states?.[`paintRange.${1 - side}`]
            const o = it.fieldExprs?.[`paintRange.${1 - side}`] !== undefined && other && 'value' in other ? other.value : r[1 - side]
            const next: [number, number] = side === 0 ? [v, o] : [o, v]
            if (!(next[0] < next[1])) return '最小値が最大値以上になるので、前の範囲のままです'
            setPaintRange(it, next)
          },
        }
      }
    }
    // その式だけの回転の角と中心（PF1。鍵は全体と同じ rot.ij・center.k）。グループ・全体の回転で描く式なら無い
    if (rotPartOf(key)) return groupIdOf(it) < 0 ? rotationField(-it.id, key) : null
    // C の成分ごとの欄（PF3）: RGB の周期の倍率・罠の点・始めの点の範囲と数
    let m = /^(paint\.rgb|paint\.trap|fractal\.box|fractal\.grid)\.(\d)$/.exec(key)
    if (m) {
      const prefix = m[1]
      const k = Number(m[2])
      if (prefix === 'paint.rgb')
        return {
          get: () => look().rgb[k],
          set: (v) => {
            const rgb = combine(prefix, look().rgb, k, v) as [number, number, number]
            if (!rgb.every((x) => x > 0)) return '倍率は 0 より大きい値にしてください。前の倍率のままです'
            setFractal(it, { rgb })
          },
        }
      if (prefix === 'paint.trap') return { get: () => look().trapPoint[k], set: (v) => setFractal(it, { trapPoint: combine(prefix, look().trapPoint, k, v) as [number, number] }) }
      if (prefix === 'fractal.grid') return { get: () => iterateGrid(it.fractal?.grid)[k], set: (v) => setFractal(it, { grid: combine(prefix, iterateGrid(it.fractal?.grid), k, v) as [number, number] }) }
      // 始めの点の範囲: 「表示範囲に入る正方形」（自動）の間は何もしない（チェックを外すと付いていく）。x₀ < x₁・y₀ < y₁ でなければ前の範囲のまま
      return {
        get: () => iterateBox(it.fractal?.box)?.[k],
        set: (v) => {
          const box = iterateBox(it.fractal?.box)
          if (!box) return
          const next = combine(prefix, box, k, v) as [number, number, number, number]
          if (!(next[1] > next[0] && next[3] > next[2])) return '範囲の始めが終わり以上になるので、前の範囲のままです'
          setFractal(it, { box: next })
        },
      }
    }
    // 配色の色の止まりの位置（PF3）。並べ直して番号が変わったら、式の鍵も付け替える（式が同じ止まりに付いていく）
    m = /^(palette|insidePalette|divergePalette)\.stop\.(\d+)$/.exec(key)
    if (m) {
      const prefix = m[1] as 'palette' | 'insidePalette' | 'divergePalette'
      const k = Number(m[2])
      return {
        get: () => {
          const sp = it.fractal?.[prefix]
          return sp === undefined ? undefined : specStops(sp)[k]?.[0]
        },
        set: (v) => {
          // 式を書いたとき部品が配色をこの式に書くので、書いていない（既定の）配色は無い。止まりが減っていれば何もしない
          const sp = it.fractal?.[prefix]
          if (sp === undefined) return
          const stops = specStops(sp)
          if (k >= stops.length) return
          const next = stops.map(([p, c], i) => {
            const st = states?.[stopKey(prefix, i)]
            return [i === k ? v : it.fieldExprs?.[stopKey(prefix, i)] !== undefined && st && 'value' in st ? st.value : p, c] as [number, string]
          })
          const { stops: sorted, moves } = sortStops(prefix, next, next.map((_, i) => i), stops.length)
          if (Object.keys(moves).length > 0) moveItemFields(it, moves, states)
          setFractal(it, { [prefix]: typeof sp === 'object' && sp.name ? { name: sp.name, stops: sorted } : { stops: sorted } })
        },
      }
    }
    m = /^slice\.(.+)$/.exec(key)
    if (m) {
      const name = m[1]
      // × で全体の値に戻した座標は、式があっても足し直さない（× は式も外す）
      return { get: () => it.slice?.[name], set: (v) => void (it.slice && name in it.slice && setItemSlice(it, name, v)) }
    }
    // 分野ごとの見方の ⚙ の値（文書 25。鍵は機能が決める）
    m = /^view\.(.+)$/.exec(key)
    if (m) {
      const name = m[1]
      return {
        get: () => {
          const v = it.view?.[name]
          return typeof v === 'number' ? v : undefined
        },
        set: (v) => setView(it, { [name]: v }),
      }
    }
    m = /^grid\.division\.(\w+)$/.exec(key)
    if (m) {
      const axis = m[1]
      // 'uv' は面の集まり（u・v を同じ分割にする。ExpressionItem の setDivision と同じ）
      if (axis === 'uv') return { get: () => it.grid.u, set: (v) => setGrid(it, { ...it.grid, u: v, v }) }
      if (axis !== 'u' && axis !== 'v' && axis !== 'w') return null
      return { get: () => it.grid[axis] ?? it.grid.v, set: (v) => setGrid(it, { ...it.grid, [axis]: v }) }
    }
    m = /^grid\.spacing\.([xyz])$/.exec(key)
    if (m) {
      const axis = m[1] as 'x' | 'y' | 'z'
      return {
        get: () => it.grid[axis],
        set: (v) => {
          // ⚙ の欄と同じ: 0 以下は線なし。細かすぎると線が多くなりすぎるので、範囲の 1/400 までにする
          const least = (domain[`${axis}max`] - domain[`${axis}min`]) / 400
          const w = v <= 0 ? 0 : Math.max(v, least)
          setGrid(it, { ...it.grid, [axis]: w })
          if (w !== v && v > 0) return `表示範囲の 1/400（${fieldNumber(least)}）にそろえました`
        },
      }
    }
    return null
  }

  /** 行 it の欄 keys の式を、今のパラメータ（自分のパラメータは除く）と定義で計算して入れる */
  function evalItemFieldKeys(it: PlotItem, keys: string[]) {
    const exprs = it.fieldExprs
    if (!exprs || keys.length === 0) return
    const t0 = performance.now()
    // 行が自分のパラメータを使う式は誤り（スライダーの範囲と同じく、自分は使えない）
    const params = currentParams()
    if (it.param) delete params[it.param.name]
    const defs = currentDefinitions(it)
    const evaluate: Evaluate = (latex) => {
      const r = evalValue(latex, params, refreshFieldExprs, defs)
      if (r === null) return null
      return 'error' in r ? { error: r.error, missing: missingOf(r.error) } : { value: r.value, uses: lastUsedParams() }
    }
    // 先に全部を計算してから入れる（色の範囲の両端を、同じ a の値の組で入れる）
    const states: Record<string, FieldState> = { ...(it.fieldState ?? {}) }
    const values: string[] = []
    for (const key of keys) {
      const latex = exprs[key]
      if (latex === undefined) continue
      const s = evalField(latex, evaluate)
      if (!s) continue // 計算エンジンの準備待ち（できたら refreshFieldExprs）
      if ('value' in s) {
        const rule = ruleOf(key, 'item')
        if (rule) {
          const r = applyRule(rule, s.value)
          s.value = r.value
          if (r.note) s.note = r.note
        }
        values.push(key)
      }
      states[key] = s
    }
    const t1 = performance.now()
    for (const key of values) {
      const s = states[key]
      if (!s) continue // 配色の止まりの並べ直しで鍵が付け替わった（付け替えた先で入れた）
      if (POSITIVE_ONLY.test(key) && 'value' in s && !(s.value > 0)) {
        // もとの欄と同じく 0 以下は受けない（PF3）
        s.note = s.note ? `${s.note}。0 より大きい値にしてください（前の値のままです）` : '0 より大きい値にしてください（前の値のままです）'
        continue
      }
      const f = itemField(it, key, states)
      if (!f || !('value' in s) || f.get() === s.value) continue
      const why = f.set(s.value)
      if (why) s.note = s.note ? `${s.note}。${why}` : why
    }
    // 同じ結果なら書き換えない（a を動かすたびに欄と 1 行を描き直さない）
    if (JSON.stringify($state.snapshot(it.fieldState)) !== JSON.stringify(states)) it.fieldState = states
    fieldTimes.push([keys.length, t1 - t0, performance.now() - t0])
    if (fieldTimes.length > 200) fieldTimes.shift()
  }

  /** 行 it の欄 key を式 latex で決める（null なら外す）。結んだらすぐ 1 回計算して入れる */
  function bindItemField(it: PlotItem, key: string, latex: string | null) {
    if (latex === null) {
      if (it.fieldExprs?.[key] === undefined) return
      const { [key]: _drop, ...rest } = it.fieldExprs
      it.fieldExprs = Object.keys(rest).length > 0 ? rest : undefined
      if (it.fieldState) {
        const { [key]: _old, ...st } = it.fieldState
        it.fieldState = st
      }
      return
    }
    if (it.fieldExprs?.[key] === latex) return
    it.fieldExprs = { ...(it.fieldExprs ?? {}), [key]: latex }
    if (it.fieldState) {
      const { [key]: _old, ...st } = it.fieldState
      it.fieldState = st
    }
    // x₀・段 m を ▶ で動かしている途中に式を書いたら止める（欄と ▶ が同じ値を取り合わない）
    if (key === 'accumAt') playingIntegral = playingIntegral.filter((x) => x !== it.id)
    if (key === 'nestStage') playingNestStage = playingNestStage.filter((x) => x !== it.id)
    evalItemFieldKeys(it, [key])
  }

  /**
   * 行 it の欄の鍵を付け替える（前の鍵 → 新しい鍵、null は外す。配色の止まりを並べ直した・消した・別の配色を選んだとき。PF3）。
   * states は計算している途中の結果（evalItemFieldKeys の中から呼ぶとき。その場で付け替える）
   */
  function moveItemFields(it: PlotItem, moves: Record<string, string | null>, states?: Record<string, FieldState>) {
    if (!it.fieldExprs || !Object.keys(moves).some((k) => k in it.fieldExprs!)) return
    it.fieldExprs = moveKeys(it.fieldExprs, moves)
    it.fieldState = moveKeys(it.fieldState, moves) ?? {}
    if (states) {
      const moved = moveKeys(states, moves) ?? {}
      for (const k of Object.keys(states)) delete states[k]
      Object.assign(states, moved)
    }
  }

  /**
   * 式ごとの欄の下の 1 行の「a のスライダーを追加」。⚙ の欄は一覧の一番上（D5。⚙ を開いている間、一覧は隠れている）。
   * 行の中の欄（x₀・n・断面の値）は、行のエラーのボタンと同じく行のすぐ上に足し、押した行が画面の同じ高さに残るように一覧を送る（stepRow と同じ）
   */
  async function addFieldSlider(it: PlotItem, name: string, inRow: boolean) {
    if (!inRow) return addSliderTop(name)
    const sel = `li[data-item-id="${it.id}"]`
    const before = listEl?.querySelector<HTMLElement>(sel)?.getBoundingClientRect().top
    addSlider(it, name)
    await tick()
    const after = listEl?.querySelector<HTMLElement>(sel)?.getBoundingClientRect().top
    if (before !== undefined && after !== undefined && after !== before && panelBodyEl) {
      panelBodyEl.scrollTop += after - before
      noteLayoutShift() // 一覧を送った（タップの守り）
    }
  }

  // ---- 断面の値の範囲（スライダーの両端） ----
  const SLICE_END = /^sliceRange\.[01]$/
  /** 範囲にできなかったわけ（欄の間に出す） */
  let sliceRangeNote = $state('')
  /** 両端を組で入れる: 式の欄は計算した値、書いた端は v、ほかは今の値。範囲にできなければ、前のままわけを出す */
  function applySliceRange(side?: 0 | 1, v = 0) {
    const [lo, hi] = [space.sliceMin, space.sliceMax].map((now, k) => {
      if (k === side) return v
      const st = fieldState[`sliceRange.${k}`]
      return fieldExprs[`sliceRange.${k}`] !== undefined && st && 'value' in st ? st.value : now
    })
    sliceRangeNote = sliceRangeError(lo, hi)
    if (sliceRangeNote !== '' || (lo === space.sliceMin && hi === space.sliceMax)) return
    space.sliceMin = lo
    space.sliceMax = hi
  }
  /** 範囲を決めている式を外す（既定に戻す・サンプルが範囲を決めたとき） */
  function dropSliceRangeExprs() {
    dropFieldKeys(undefined, (key) => SLICE_END.test(key))
    sliceRangeNote = ''
  }
  /** 表示範囲の 6 つの式を外す（表示範囲をリセット・今の画面を表示範囲に・サンプルが表示範囲を決めたとき。D4） */
  function dropDomainExprs() {
    for (const key of Object.keys(fieldExprs)) {
      if (!domainKeyOf(key)) continue
      delete fieldExprs[key]
      delete fieldState[key]
    }
    domainExprNote = ''
  }

  /**
   * 表示範囲を式で決めた欄の値を、組で入れる（D5）。式の欄は計算した値、ほかの欄は今の値で組を作り、
   * 端が 10³⁸ 以上・最小 ≥ 最大なら入れずに前の組のまま理由を出す（a が 0 を通る -a・a で範囲が逆にならない）
   */
  function applyDomainExprs(delay: number) {
    const next = { ...domain }
    for (const key of Object.keys(fieldExprs)) {
      const k = domainKeyOf(key)
      const st = fieldState[key]
      if (k && st && 'value' in st) next[k] = st.value
    }
    const ends = [next.xmin, next.xmax, next.ymin, next.ymax, next.zmin, next.zmax]
    if (ends.some((v) => Math.abs(v) >= DOMAIN_DRAW_MAX)) {
      domainExprNote = `${domainTooBig()}。前の範囲のままです`
      return
    }
    if ((['xmin', 'ymin'] as const).some((k) => outsideLog(k, next[k]))) {
      domainExprNote = `${LOG_POSITIVE}。前の範囲のままです`
      return
    }
    if (next.xmin >= next.xmax || next.ymin >= next.ymax || next.zmin >= next.zmax) {
      domainExprNote = '表示範囲: 最小値が最大値以上になるので、前の範囲のままです'
      return
    }
    domainExprNote = ''
    const changed = (Object.keys(next) as (keyof Domain)[]).filter((k) => next[k] !== domain[k])
    if (changed.length === 0) return
    domain = next
    domainError = ''
    // 2D で画面の横・縦の範囲が変わったら画面を合わせる（setBound と同じ D12。a が動くたびに合わせる）
    const fit = flat && changed.some((k) => (screenAxes(planeOf(space)) as string[]).includes(k.slice(0, 1)))
    viewer?.setDomain(viewerDomain(), fit)
    if (!flat) viewer?.fitDomainIfNeeded()
    replotAll(delay)
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, delay)
  }

  /** 座標の「範囲で重ねる」範囲の式の誤り（座標の番号 → 説明）。次元の設定の欄に出す */
  let spaceRangeErrors = $state<Record<number, string>>({})

  function updateSpaceRangeErrors() {
    // 範囲を式で書いた座標が無ければ、定義の一覧を作らない（定義の返事ごとに呼ばれる）
    if (!space.ranges.some((r, k) => r && !space.axes.includes(k))) {
      if (Object.keys(spaceRangeErrors).length > 0) spaceRangeErrors = {}
      return
    }
    const params = currentParams()
    // 断面・範囲で重ねる座標の範囲にも、定義した関数を書ける（#208）
    const defs = currentDefinitions({} as PlotItem)
    const out: Record<number, string> = {}
    space.ranges.forEach((r, k) => {
      if (!r || space.axes.includes(k)) return
      for (const side of r) {
        const e = exprError(side, params, updateSpaceRangeErrors, defs)
        if (e === undefined) return // 計算エンジンの準備待ち
        if (e) {
          out[k] = e
          return
        }
      }
    })
    spaceRangeErrors = out
  }

  /** 「a のスライダーを追加」（次元の設定の欄から）: 一覧の一番上に a = 1 の行を足す */
  function addSliderTop(name: string) {
    items.unshift(newItem(`${latexName(name)}=1`, { slider: { min: -10, max: 10, complex: false, stack: false, added: true } }))
    schedule(items[0], 0)
  }

  /** この行がパラメータでなくなったときの後始末 */
  function dropParam(item: PlotItem) {
    if (!item.param) return
    const name = item.param.name
    item.param = undefined
    derivedLate.delete(name)
    derivedBasis.delete(name)
    paramsChanged([name], item)
  }

  async function replotNow(item: PlotItem, full = false) {
    if (!viewer) return
    if (!isAux(item) && !shapeChanging()) sheetCheck.note(item.id, sheetContext(item))
    // 出す場所（文書 18 の PP1）: 頭で 1 回決め、頼みと結果の両方で同じ Viewer を使う（途中で出す場所が変わったら、返事を元の Viewer に渡さない）
    const where = movePlace(item)
    if (where === 'off') return offPane(item)
    const ctx = where === 'pane' ? paneCtx : null
    const target: Viewer = ctx?.viewer ?? viewer
    // この行を 2D で頼むか。下の flat は本体の表示（外の flat）でなくこの行のもの（小窓の行は、本体が 3D 表示でも 2D。文書 25 の FV14a）
    let flat = flatFor(ctx)
    const budget = flat ? flatBudget : spaceBudget
    // 小窓の、CPU の粗い画像で描く脱出時間の図（GPU に移せない規則。文書 18 の PP4）: スライダー・点を動かしている間は前の絵のままにし、
    // 止まってから描く（refine が coarseItems の行を頼み直す）
    if (ctx && paneHoldsImage(item) && shapeChanging() && ctx.viewer.plotIds().includes(item.id)) {
      coarseItems.add(item.id)
      return
    }
    // 小窓の線形写像の行（文書 18 の PP8）: スライダー・点を動かしている間は計算を頼まず、鍵だけを画面のスレッドで作り直して掛ける。
    // 部品・止まった文は止まってから（refine が coarseItems の行を頼み直す）
    if (ctx && shapeChanging() && moveLinearKeys(item, ctx.viewer)) {
      coarseItems.add(item.id)
      return
    }
    // スライダーの値の条件の行（ab > 1）: 図形は描かず、説明だけ出す
    item.condition = isCondition(item)
    if (item.condition) {
      target.removePlot(item.id)
      dropVolume(item.id)
      item.error = undefined
      item.limit = undefined
      item.multiLimit = undefined
      item.vectorLimit = undefined
      item.preimageLimit = undefined
      item.value = undefined
      item.directional = undefined
      item.contour = undefined
      item.rangeSliders = undefined
      if (item.scene?.feature === 'choice') {
        item.scene = undefined
        item.kind = undefined
        noteDefinition(item, null, '')
      }
      refreshConditions()
      return
    }
    // 別の行の方程式の初期条件（文書 33 の TI7）: 図形は描かず、どの行に使ったかを言う
    const owner = odeOwner(item)
    const loose = owner || odeUses.has(item.id) ? null : looseCondition(item.latex)
    // y(x)=x^2・y=x^2 の行があれば、y(0)=0 はその関数の値の等式
    const graphed = (it: PlotItem) => /^\s*([xyz])\s*(?:\([^()=]*\))?\s*=/.exec(it.latex.replace(/\\(?:left|right|,|;|!)/g, ''))?.[1]
    if (owner || (loose && !items.some((it) => it !== item && (loose.includes(defNameOf(it) ?? '') || loose.includes(graphed(it) ?? ''))))) {
      latest.set(item.id, (latest.get(item.id) ?? 0) + 1) // 前に頼んだ描き直しの返事は捨てる
      target.removePlot(item.id)
      dropVolume(item.id)
      item.error = undefined
      item.limit = undefined
      item.multiLimit = undefined
      item.vectorLimit = undefined
      item.preimageLimit = undefined
      item.value = undefined
      item.directional = undefined
      item.contour = undefined
      item.rangeSliders = undefined
      item.usedParams = []
      scheduleExact(item, '', true)
      // 条件だと分かる前に計算した答えの注を残さない
      if (owner && item.scene) {
        item.scene = undefined
        item.kind = undefined
      }
      item.info = owner
        ? odeLine(item.latex)
          ? '連立の微分方程式の 1 つ（図は、連立のいちばん上の式の行）'
          : '微分方程式の条件（最も近い方程式の行の解に使っています）'
        : `微分方程式の条件（使う方程式の行がありません。${loose!.join(', ')} の方程式で、この条件をまだ書いていない行に付きます）`
      noteDefinition(item, null, '')
      return
    }
    // 別の行の曲線・曲面の、媒介変数の範囲（spanRows.ts）と、ほかの行と 1 つの図に合わせた行（jointRows.ts）: 図形にせず、どの図のことかを言う
    const member = jointed.members.get(item.id)
    // 複素数の媒介変数の範囲 |σ| ≤ 2（declarations.ts）も
    const complexSpan = declared.domains.get(item.id)
    const spanRow = member !== undefined ? { info: member, error: undefined } : complexSpan !== undefined ? { info: complexSpan, error: undefined } : spanned.rows.get(item.id)
    // 経路の範囲の行は、積分が使うことも言う（下の missingRangeSliders の道）
    if (spanRow && (member !== undefined || spanRow.error || rangePathOf(item) === null)) {
      latest.set(item.id, (latest.get(item.id) ?? 0) + 1) // 前に頼んだ描き直しの返事は捨てる
      target.removePlot(item.id)
      dropVolume(item.id)
      item.error = spanRow.error
      item.limit = undefined
      item.multiLimit = undefined
      item.vectorLimit = undefined
      item.preimageLimit = undefined
      item.value = undefined
      item.directional = undefined
      item.contour = undefined
      item.rangeSliders = undefined
      item.usedParams = []
      item.info = spanRow.info
      item.kind = undefined
      item.params = []
      item.autoCoord = undefined
      rangePaths.set(item.id, null)
      scheduleExact(item, '', true)
      noteDefinition(item, null, '')
      return
    }
    // 条件の行（a \in [0, 2]・0 \le a \le 2・n \in \mathbb{N}）の名前のスライダーがまだ無い: 図形にせず、範囲つきの
    // 「スライダーを追加」を出す（2026-12-08 の Q2。足すと条件の行になる）
    const pendingSliders = missingRangeSliders(item)
    if (pendingSliders === 'wait') {
      awaitingParam.add(item.id)
      return
    }
    if (pendingSliders) {
      latest.set(item.id, (latest.get(item.id) ?? 0) + 1) // 前に頼んだ描き直しの返事は捨てる
      target.removePlot(item.id)
      dropVolume(item.id)
      item.limit = undefined
      item.multiLimit = undefined
      item.vectorLimit = undefined
      item.preimageLimit = undefined
      item.value = undefined
      item.directional = undefined
      item.contour = undefined
      item.info = undefined
      const path = rangePathOf(item)
      rangePaths.set(item.id, path)
      const spans = path === null ? declared.spans.get(item.id) : undefined
      if (spans) {
        item.error = undefined
        item.rangeSliders = undefined
        item.usedParams = []
        const names = spans.map((n) => prettyName(n.replace(/[{}]/g, ''))).join(', ')
        item.info = `${names} の範囲（宣言した座標。このまとまりの、${names} を使う式に掛けています）`
        return
      }
      const owner = path ?? rangeOwnerOf(item)
      if (owner !== null) {
        item.error = undefined
        item.rangeSliders = undefined
        item.usedParams = []
        const curve = `${prettyName(owner.replace(/[{}]/g, ''))}(${pendingSliders.map((s) => prettyName(s.name)).join(', ')})`
        item.info = path !== null ? `経路 ${curve} の範囲（この経路の${spanned.rows.has(item.id) ? '図と、' : ''}上の積分が使っています）` : `${curve} の範囲（${curve.split('(')[0]} の上の積分を書くと、この範囲を使います）`
        return
      }
      const names = pendingSliders.map((s) => prettyName(s.name)).join(', ')
      // 半径が文字の円の積分などが使っている範囲（views/complexRows.ts）
      if (usedAsRange(item)) {
        item.error = undefined
        item.rangeSliders = pendingSliders
        item.usedParams = []
        item.info = `${names} の範囲（${tracesRoots(item) ? '方程式の根を追う道に使っています' : `${names} の入った円の上の積分が使っています`}）`
        noteCompanion(item, engineTextOf(item.latex, item.view))
        return
      }
      noteCompanion(item, null)
      item.rangeSliders = pendingSliders
      // t ∈ ℝ だけの行は、種類を言うだけで、値は要らない
      if (/^\s*(?:\\[A-Za-z]+|[A-Za-z])(?:\s*,\s*(?:\\[A-Za-z]+|[A-Za-z]))*\s*\\in\s*\\mathbb\s*(?:R|\{\s*R\s*\})\s*$/.test(item.latex)) {
        item.error = undefined
        item.usedParams = []
        item.info = `${names} は実数（範囲の条件はありません。媒介変数なら、このまま使えます）`
        return
      }
      // f(x,y,z) ≤ a・x²+y² ≤ a: 値を決めると図になる
      item.error = /(?:^|[^A-Za-z\\])[xyz](?![A-Za-z])/.test(item.latex)
        ? `${names} の値がまだありません（${names} を決めると、この不等式の図になります）`
        : `${names} のスライダーがまだありません（この行は、${names} の値の範囲の条件です）`
      return
    }
    item.rangeSliders = undefined
    rangePaths.delete(item.id)
    const token = (latest.get(item.id) ?? 0) + 1
    latest.set(item.id, token)
    item.stale = false
    fineNext.delete(item.id)
    // 細かさに掛ける倍率。再生・ドラッグ中は持ち時間に収まる倍率。止まっているときは 1 だが、
    // 細かい計算が長くかかりそうな式は、先に粗い版（preview）を出してから細かく計算し直す。
    // 2D の画面を動かしているだけのときは、粗くせず、粗い版も挟まない（届くまで前の形を見せる。shapeChanging）
    const coarse = shapeChanging()
    // 2D で画面に合わせるときは、計算する範囲が画面の 1.5 倍なので、細かさも（上限まで）1.5 倍にして画面の上での細かさを保つ（VW2 の 5）。
    // 細かさによらない曲線（陽関数・媒介変数の曲線）は上げない。重くなる分は 2 段階の表示・操作中の倍率に任せる
    const grow = flat && VIEW2D && (ctx ? ctx.compute : flatCompute).computed !== null && budget.costOf(item.id) !== 'curve'
    const sizes0 = grow ? { res: marginResolution(resolution, 300), ires: marginResolution(implicitResolution, 160) } : { res: resolution, ires: implicitResolution }
    // 小窓の行は本体の 1/2 の細かさ（小窓は小さいので、陰関数の細かさ 40 でも 1 マスが 6 画素。文書 18 の 2.6・PP0 の測定）
    const sizes = ctx ? { res: paneResolution(sizes0.res, 20), ires: paneResolution(sizes0.ires, 16) } : sizes0
    // ためた格子の層（SL5）を出している式は、粗い版を挟まずに細かく計算する（格子の絵の方が粗い版より正確。正確な 1 枚が早く届く）
    // 断面の積み重ねの層（SL9）を出している式も同じ
    const preview = !coarse && !full && !(ctx ? ctx.moving : viewMoving) && !volumeHold.has(item.id) && !flowHold.has(item.id) ? budget.previewScale(item.id, sizes) : null
    // 多変数の面は点を再利用できても毎回全頂点を射影して転送する。再利用の成功だけで
    // 静止時の細かさに戻さず、停止時の refine まで同じ格子を使う。内部の等分数は変えない。
    const sheets = !flat && item.params.length >= 4 && budget.costOf(item.id) === 'surface'
    const keepFine = coarse && reusable.has(item.id) && !sheets
    if (keepFine) upgrading.add(item.id)
    const previous = sheets && coarseItems.has(item.id) ? lastScale.get(item.id) : undefined
    const scale = keepFine ? 1 : coarse ? budget.scaleFor(item.id, sizes, previous) : (preview ?? 1)
    // 止まったときに細かく計算し直す式（2段階の表示の粗い版は、続けて細かく計算するので入れない）。
    // 操作中は、形が急に変わる所を細かくしない（PLOT_NO_REFINE）ので、細かさを下げなかった式も計算し直す
    if (coarse) coarseItems.add(item.id)
    else coarseItems.delete(item.id)
    lastScale.set(item.id, scale)
    // 粗くするときも、細かすぎない下限（陽関数など 20、陰関数 16）は保つ
    const scaled = (n: number, min: number) => (scale === 1 ? n : Math.min(n, Math.max(min, Math.round(n * scale))))
    const used = { res: scaled(sizes.res, 20), ires: scaled(sizes.ires, 16) }

    // 数式入力欄の LaTeX を、計算エンジン用の式に変換する
    let source: string
    let ranges: ParamRanges
    let spaceRanges: Space['ranges']
    let coord: ReturnType<typeof coordRequest>
    const inputLatex = item.latex
    // 別の行の条件 y(0) = 2 は、同じ行に並べて書いたのと同じ（文書 33 の TI7）
    const given = odeGiven.get(item.id)
    const wholeLatex = given ? `${inputLatex},\\ ${given.latex}` : inputLatex
    const initialLatex = sequenceInitialLatex(wholeLatex, (name) => items.some((other) => {
      if (other === item) return false
      try {
        return sequenceDefinitionName(latexToText(other.latex)) === name
      } catch {
        return false
      }
    }))
    // 媒介変数の組の後ろの括弧の範囲 (\cos t,\sin t)\ (0\le t\le\pi)（AB3）: 行は書いたまま、本体を普通の媒介変数の曲線・曲面として、
    // 範囲を行の範囲の欄に入れて描く（集合として読んだ像集合の点で描かない）
    const asBoolean = !!item.boolean || isBooleanNotation(initialLatex)
    const rangeRow = asBoolean || item.integralRole !== undefined ? null : paramRangeRow(initialLatex)
    // 複素数の行（行の「ℂ」・⚙「z を複素数として読む」）: f(z) の行を z = f(x + iy) にして渡す（式の欄の文字は変えない。効かない行はそのまま）
    const complexSrc = item.complexZ && !asBoolean && !rangeRow ? complexSourceOf(initialLatex) : null
    // 行に分けて書いた組（jointRows.ts）を描く行
    const joint = jointed.joints.get(item.id)
    const squeezed = !!complexSrc && !flat && squeezedHeight(item)
    // 多変数関数の定義の行の見方（multiRow.ts）: f(x, y, z) = c などの行にして渡す
    const multiSrc = asBoolean || complexSrc ? null : multiShown(item)
    if (rangeRow) syncRangeRow(item, rangeRow)
    // 別の行に書いた範囲（spanRows.ts）。複素数の図・多変数関数の見方の行には掛けない
    const spanUse = asBoolean || rangeRow || complexSrc ? undefined : spanned.uses.get(item.id)
    try {
      // ブール代数として読む行（文書 9 の BL1）: Σm・ΠM・d を命令にしてから変換し、行を @boolean(…) で包む（描く道・厳密値の道の両方）
      const zLatex = complexSrc?.plot ?? null
      source = asBoolean || rangeRow || zLatex ? latexToText(asBoolean ? booleanLatex(initialLatex) : rangeRow ? rangeRow.body : (zLatex ?? '')) : rowText(initialLatex, item.view)
      if (asBoolean && source.trim() !== '') source = `@boolean(${source})`
      // 境界・縁の向きの矢印の行（文書 11 の BD7）: 同じ積分を、計算エンジンが点と向きを集める @orient で送る
      else if (item.integralRole === 'orientation') source = source.replace(/^\s*@intset\(/, '@orient(')
      // ⚙「複素数として評価」（#135）: +0i を足す（足せない形の行はそのまま）
      else if (item.complexEval) source = complexEvalSource(source) ?? source
      if (squeezed) source = compressedText(source)
      if (multiSrc) source = multiPlot(multiSrc, item.multiRow, (k) => multiLevels(item, multiSrc)[k]?.c ?? 1) ?? source
      else if (spanUse?.source !== undefined) source = spanUse.source
      else if (joint) source = joint.source
      // 集合・行列の名前の 2 行目 U = {1, 5}（文書 42 の ST10）は、上の行の U と等しいかを答える
      const shadowed = shadowedDefs[item.id]
      const restated = shadowed && !valueTables.has(item.id) ? restatedDefinition(source, shadowed.name, item.view?.line === true) : null
      if (restated !== null) source = restated
      else if (repeatedParams.has(item.id)) source = asEquality(source)
      // 辺の貼り合わせの行で「標準の形を描く」を切ったら、説明だけの @surfacetext(…) で送る
      if (item.surfaceModel === false) source = source.replace('@surface(', '@surfacetext(')
      ranges = Object.fromEntries(
        Object.entries(rangesOf(item)).map(([k, [a, b]]) => [k, [latexToText(a), latexToText(b)] as [string, string]]),
      )
      // 座標の「範囲で重ねる」範囲（0 〜 a など）も同じように変換する
      spaceRanges = space.ranges.map((r) => (r ? [latexToText(r[0]), latexToText(r[1])] : null))
      coord = coordRequest(item)
    } catch (e) {
      target.removePlot(item.id)
      dropVolume(item.id)
      item.error = e instanceof Error ? e.message : String(e)
      item.info = undefined
      dropParam(item)
      return
    }

    if (source === '') {
      target.removePlot(item.id)
      dropVolume(item.id)
      item.error = undefined
      item.limit = undefined
      item.multiLimit = undefined
      item.vectorLimit = undefined
      item.preimageLimit = undefined
      item.value = undefined
      item.directional = undefined
      item.contour = undefined
      item.info = undefined
      item.usedParams = []
      dropParam(item)
      noteDefinition(item, null, '')
      return
    }

    const rotationGroup = groupIdOf(item)
    const pose = rotationIn(rotationGroup)
    const sequenceTableFlag = item.showSequenceTable ? PLOT_SEQUENCE_TABLE : 0
    if (ctx) paneRequests.set(item.id, (paneRequests.get(item.id) ?? 0) + 1)
    else {
      plotRequests.set(item.id, (plotRequests.get(item.id) ?? 0) + 1)
      if (viewMoving) plotRequestsMoving.set(item.id, (plotRequestsMoving.get(item.id) ?? 0) + 1)
      if (viewMoving && coarse) coarseRequestsMoving++
    }
    askedAt.set(item.id, ++turn)
    const req = buildPlotRequest(
      item.id,
      source,
      plotDomain(item, coarse, ctx),
      used.res,
      used.ires,
      ranges,
      requestParams(item),
      observed({ ...space, perspective: hiddenDepth(), axes: flatRequest(flat).axes, slice: sliceFor(item), ranges: spaceRanges, ...pose }, flat ? undefined : seenNd),
      currentStacks(),
      flat ? null : cutRequest(),
      complexIdle(item) ? (item.complexRow?.plain?.complexMode ?? 'off') : (item.complexMode ?? 'off'),
      flat,
      item.walls ?? false,
      item.layers ?? 1,
      flatSlice,
      (coarse ? PLOT_NO_REFINE : findSmall ? PLOT_THOROUGH : 0) | (preview !== null ? PLOT_PREVIEW : 0) | drawModeFlags(item) | curvatureFlag(item.curvature) | (coarse || flat || !pick3d ? 0 : PLOT_POI) | sequenceTableFlag | (item.valueColor ? PLOT_VALUE_COLOR : 0) | (item.topology ? PLOT_TOPOLOGY : 0) | (item.dimension ? PLOT_DIMENSION : 0) | (riemannOn(item, flat) ? PLOT_RIEMANN : 0) | (item.directionalLesson ? PLOT_DIRECTIONAL : 0) | (item.locusEquation !== false && LOCUS_ROW.test(source) ? PLOT_LOCUS_EQUATION : 0),
      hiddenRequest(item),
      item.complexCoords ?? false,
      coord,
      currentDefinitions(item),
      fieldArrows(item, ctx),
      odeInitFor(item),
      { src: (item.ode?.t0 ?? '').trim() === '' ? '' : latexToText(item.ode?.t0 ?? ''), legacy: item.odeLegacy ?? false },
      geodesicFor(item),
      item.weierstrassPolar ?? false,
      item.conformal ? { polar: item.conformal.polar ?? false, lines: item.conformal.lines ?? 16 } : null,
      item.epicyclesByK ?? false,
      sectionFor(item),
      flowFor(item, scale, target),
      homeFor(ctx),
      tallFor(item, flat),
    )
    if (ndWorld && !ctx) req.space = { ...req.space, perspective: 0, nd: ndWorld }
    // 通過範囲だけを描く行: 4 次元以上の見方では、その向き・遠近での影（結果は画面の座標のまま置く）
    const shade = !ctx && !flat && ndWorld && req.hidden?.mode === HIDDEN_MODE_ORDER.indexOf('stack') ? shadeSpans(item) : []
    if (shade.length > 0) {
      req.hidden = { mode: SHADE, count: 5 }
      req.ranges = spanRanges(req.ranges, shade)
    }
    if (region && !ctx) req.region = regionFixed && ndLens && !flat ? screenText(region, ndLens) : region
    // 式で書いたスライダー（文書 33 の TI6）: 文の真偽・所属は、小数の値でなく式から決める
    const written = writtenSliders(item)
    if (written) req.written = written
    // 縦の倍率（文書 25 の FV23a）: 矢じり・画像の画素の形だけに効く
    const up = flat && !ctx ? (viewer?.aspectNow() ?? 1) : 1
    if (up !== 1) req.aspect = up
    // 対数の軸（文書 25 の FV23b）: 範囲は log₁₀ の値で、計算エンジンが本当の値に直す
    const logs = ctx ? LINEAR : logNow()
    if (anyLog(logs)) req.log = [logs[0], logs[1]]
    // 設定だけ後で変えた場合も、差分のない格子では従来どおり描画時に勾配を計算できる。
    const fog = item.hidden
    if (fog && (!['over', 'lift'].includes(blendOf(fog)) || (fog.lit === false && fog.opacity !== 'zero'))) req.skipVolumeGradient = true
    // 2D の切り口の位置（SL2。0 なら付けない: 今までと同じ依頼）。3 変数の関数の値の塗りは投影でも断面の値なので（SL3。2.4）、
    // 2D ではいつも今の位置を送る（計算エンジンは、投影では値の塗りだけがこの位置を読む）
    // 座標系の座標面で切る（SL12）: 写像・名前・並びを添える。同じ座標系を選んだ式は、座標系の式を送らずに名前だけ（代入しない）。
    // 色の範囲・止める箱は直交座標の設定の箱（6 章 22）
    const sys = surfaceSys()
    if (sys) {
      try {
        const st = coordStateOf(space)
        const same = coordOf(item)?.id === sys.id && mapOf(item) === undefined
        req.surface = { map: surfaceMapText(sys), names: coordNames(sys), order: surfaceOrder(st.plane, st.swap[st.plane]), ...(same ? { same: true } : {}) }
        if (same) req.coord = null
        req.home = { ...domain }
      } catch (e) {
        target.removePlot(item.id)
        item.error = e instanceof Error ? e.message : String(e)
        item.info = undefined
        return
      }
    }
    const flatPos = flat ? currentFlatPos() : 0
    if (flatPos !== 0) req.flatPos = flatPos
    // 結び目の図（文書 1 の U4）: 切れ目の長さは線の太さの 3 倍の画素（表示の座標に直し、頼みが増えないよう 2 桁に丸める）
    if (flat && item.knotDiagram) req.knotGap = knotGapFor(item)
    // リーマン面（文書 1 の R2）の打ち切りの枚数（D2。既定の 3 枚なら付けない）
    if (riemannOn(item, flat) && item.riemannSheets) req.riemannSheets = item.riemannSheets
    // IFS のカオス・ゲームの点の数（文書 3 の I1。既定の 10 万なら付けない）
    if (item.ifsPoints) req.ifsPoints = item.ifsPoints
    // 分野ごとの見方の ⚙ の値（文書 25。ほかの定義の行の種などは「@名前 鍵=値」）
    const view = viewRequest(motionSent(item), viewOthers(item, source))
    if (view) req.view = view
    const follow = quotientViews.get(item.id)
    if (follow) req.view = `${view ? `${view}\n` : ''}follow=${follow}`
    const lane = spreadLanes.get(item.id)
    if (lane) req.view = `${view ? `${view}\n` : ''}lane=${lane}`
    // 数の集合だけの行（文書 26 の SN5a）: 点の間隔が画素より詰まるかを決める、1 画素の幅
    const shownWidth = flat && VIEW2D ? (ctx ? ctx.compute : flatCompute).viewWidth : null
    const many = flat || ctx ? [] : manySettings(ndView, ndHalf)
    if (many.length > 0) req.view = [...(req.view ? [req.view] : []), ...many].join('\n')
    if (shownWidth && target && (wantsPixel(source) || worldPixel(source, item.view, items) || item.view?.line === true || item.view?.fibre === true)) req.view = `${req.view ? `${req.view}\n` : ''}px=${shownWidth / Math.max(1, target.viewSize()[0])}`
    // 双曲平面の模型（文書 3 の Y0。既定の円板なら付けない）
    if (item.hyperbolicModel === 'upper') req.hyperbolicModel = 1
    // 内部・境界・外部の塗り分け（文書 11 の PT0。2D の領域の行だけ。計算エンジンが外部の三角形も作る）
    // 点を調べる（文書 11 の PT1。2D・3D の領域の行。計算エンジンが判定・距離・球と集合の重なりを返す）
    const probe = probeFor(item)
    // 連結成分を数える（文書 11 の PT2。2D の領域の行。計算エンジンが成分ごとの色の画像を返す）
    const components = flat && !!item.setComponents
    // 点の列の項の数（文書 11 の PT3。像集合 ⦃a_n∣n∈ℕ⦄ の行。無ければ既定の 2,000）
    const terms = item.setTerms
    if ((flat && item.setPaint) || probe || components || terms)
      req.boundary = {
        paint: flat && !!item.setPaint,
        ...(probe ? { probe } : {}),
        ...(components ? { components } : {}),
        ...(terms ? { terms } : {}),
      }
    // 像集合の重なりの回数（文書 13 の MP0・D9）: 2D 表示の像集合の行だけ（計算エンジンは入力 2 つ・出力 2 つのときだけ数える）。
    // 画素の数は画面の大きさで決まる（流れの絵と同じ。操作中は細かさの倍率を掛ける）。「しない」でも、⚙ を出すために数えられる行かは返す
    if (flat && /⦃/.test(source)) {
      const [w, h] = target ? target.viewSize() : [800, 600]
      const px: [number, number] = scale === 1 ? [w, h] : [Math.max(64, Math.round(w * scale)), Math.max(64, Math.round(h * scale))]
      const mode = item.multiplicity?.mode === 'off' ? 0 : item.multiplicity?.mode === 'on' ? 2 : 1
      req.multiplicity = { mode, px }
    }
    // 逆関数の枝（文書 13 の MP1）: ⚙ を入れた行だけ頼む（使える行か（⚙ を出すか）は、頼まなくても計算エンジンが返す）
    // 区間は画面 V の中で数える（キャッシュの鍵に入るので、画面が変わって計算し直すときに数え直す）
    if (flat && item.inverseBranches) {
      const v = ctx ? ctx.viewRect : viewRect
      req.branches = { view: v ? [v.x0, v.x1, v.y0, v.y1] : [] }
    }
    // 凸性（文書 13 の PO1・D16）: ⚙ を入れた行だけ頼む（調べられる行か（⚙ を出すか）は、頼まなくても計算エンジンが返す）。
    // 調べる範囲は画面 V。動かしている間（スライダー・再生・画面の移動・2 段階の粗い版）は調べず、前の文を薄く出す
    let convexSkip = false
    if (flat && item.convex) {
      const v = ctx ? ctx.viewRect : viewRect
      convexSkip = coarse || (ctx ? ctx.moving : viewMoving) || preview !== null
      req.convex = { on: !convexSkip, witness: !!item.convexWitness, view: v ? [v.x0, v.x1, v.y0, v.y1] : [] }
    }
    // 関係の判定（文書 13 の RL7・D3）: 集合・⇔ の行だけ付ける（ほかの行は今までと同じ依頼）。調べる範囲は 2D なら画面 V、3D なら表示範囲。
    // 動かしている間（スライダー・再生・画面の移動・2 段階の粗い版）は判定を飛ばし（関係の行かだけ返す）、前の文を薄く出す。止まったら調べ直す
    let relationSkip = false
    // 逆関係・合成・像・逆像の行（文書 13 の FN3）は、矢印図にできると分かった後（前の結果の diagramArrows）か見せ方を選んだときだけ
    if (/⦃|⇔/.test(source) || item.diagramArrows || item.relation?.view) {
      const v = flat ? (ctx ? ctx.viewRect : viewRect) : null
      const d = req.domain
      const view = v ? [v.x0, v.x1, v.y0, v.y1] : [d.xmin, d.xmax, d.ymin, d.ymax]
      const mode = item.relation?.judge === 'off' ? 0 : item.relation?.judge === 'on' || (item.def !== undefined && relationUsed.has(item.def)) ? 2 : 1
      relationSkip = mode > 0 && (coarse || (ctx ? ctx.moving : viewMoving) || preview !== null)
      req.relation = { judge: relationSkip ? 0 : mode, witness: flat ? (item.relation?.witness ?? -1) : -1, view }
      // 有限集合の見せ方（文書 13 の FN1）: 有向グラフの円は、選んだときの表示範囲に並べる（拡大・移動で並べ直さない）。
      // 矢印図（FN3）の枠が札を囲む寸法のため、そのときの画面の画素の大きさも覚える
      if (item.relation?.view) {
        item.relationFrame ??= [...view, ...(flat && target ? target.viewSize() : [800, 600])]
        // 1 有向グラフ・2 ハッセ図・3 有向グラフに推移閉包を足す（FN2）・4 矢印図（FN3）
        req.relation.shape = { digraph: 1, hasse: 2, closure: 3, arrows: 4 }[item.relation.view]
        // item は状態の代理なので、Worker に送れる素の配列に写す
        req.relation.frame = [...item.relationFrame]
      }
      // 「写像か」の色分け（文書 13 の RL8・D7）: 2D 表示だけ。列の数は画面の大きさで決まる。動かしている間は数えない（数えられる行かだけ）
      if (flat) {
        const [w, h] = target ? target.viewSize() : [800, 600]
        const px: [number, number] = scale === 1 ? [w, h] : [Math.max(64, Math.round(w * scale)), Math.max(64, Math.round(h * scale))]
        const c = item.relation?.counts
        req.relationCounts = { mode: relationSkip || c === 'off' ? 0 : c === 'x' ? 2 : c === 'y' ? 3 : 1, px }
      }
    }
    // 同値類の行 [a]_R（文書 13 の QT0）: 情報の行の類の点は画面 V の中で数える。⚙「類ごとに塗る」は 2D 表示だけ（画素の数は画面の大きさ）
    if (/@class\(/.test(source)) {
      const v = ctx ? ctx.viewRect : viewRect
      const [w, h] = target ? target.viewSize() : [800, 600]
      const px: [number, number] = scale === 1 ? [w, h] : [Math.max(64, Math.round(w * scale)), Math.max(64, Math.round(h * scale))]
      req.classes = { paint: flat && !!item.classPaint, view: v ? [v.x0, v.x1, v.y0, v.y1] : [], px }
    }
    // 4 成分以上の曲線の定義の行（multiRow.ts）: 3 次元の表示のままでも、この行だけ 4 次元の影として頼む。隠れた成分の色も付ける
    if (multiSrc?.args.length === 1) {
      if (req.space.dims < 4) req.space = resizeSpace(req.space as Space, 4)
      if (item.multiRow?.view === 'path') req.view = `${req.view ? `${req.view}\n` : ''}hiddenColor=true`
    }
    // 行に分けて書いた組は、3 次元の表示のままでも、この行だけ要る次元の影として頼む
    const lifted = joint !== undefined && req.space.dims < joint.dims
    if (lifted) req.space = { ...resizeSpace(req.space as Space, joint.dims), perspective: 0 }
    // 残りの引数を動かしても、色の基準は同じ
    item.paintShared = multiSrc ? multiPaint(item, multiSrc) : undefined
    // 斜めの断面（SL10）: 依頼の回転に傾きを掛ける（計算エンジンから見るとただの回転）。傾いていなければ今と同じ依頼
    untiltedSpace.set(item.id, req.space)
    const tiltFrame = applyTilt(req)
    target.setTiltFrame(item.id, tiltFrame)
    // 常微分方程式の厳密解の一覧（文書 8 の OD2。計算エンジンが初期値で突き合わせ、数値解と合う解曲線だけを厳密解で描く）
    if (item.odePlot) req.odeExact = item.odePlot
    // 脱出時間の図の脱出半径（文書 3 の F2。既定の 256 なら付けない: 今までと同じ依頼）
    const escapeRadius = fractalRadius(item.fractal)
    if (escapeRadius !== FRACTAL_DEFAULTS.radius) req.fractal = { radius: escapeRadius }
    // 深い拡大（文書 3 の K1）: 表示範囲は深い拡大の座標。計算エンジンは中心 + ずれの f64 で予備の画像を作る
    if (flat && deepFrame && !ctx) req.deep = { re: deepFrame.re, im: deepFrame.im, k: deepFrame.k }
    // 深い拡大を GPU の摂動法で描く（文書 3 の K3）。浮動小数点のテクスチャに描けなければ、K2 の CPU の予備の画像
    if (flat && deepFrame && !ctx) req.deepGpu = viewer?.deepGpuOk() ?? false
    // 深い拡大で回数を深さに合わせて増やす（文書 3 の K4・D9。⚙ で切ったときだけ付ける）
    if (flat && deepFrame && !ctx && item.fractal?.deepIter === false) req.deepIter = false
    // 点の群を動かす見せ方（文書 3 の F5）: 始めの点の範囲（無ければ表示範囲の正方形）と数。計算エンジンは GLSL に移せない式だけ軌道を計算する
    if (flat && (item.fractal?.motion || /^反復の写像/.test(item.kind ?? '') || /^\s*@iterate\b/.test(source))) {
      const [nx, ny] = iterateGrid(item.fractal?.grid)
      req.iterate = { rect: iterateBox(item.fractal?.box) ?? [], nx, ny }
      if (item.iterateState?.cpu) item.iterateState = { ...item.iterateState, busy: true }
    }
    // 2 変数のニュートン法の X = 0・Y = 0 の曲線と根を重ねない（文書 3 の F6 の 2。⚙。重ねる既定なら付けない: 今までと同じ依頼）
    if (item.fractal?.curves === false) req.newtonCurves = false
    // フラクタルの行だけが使う定義の行は、曲線・面を描かない（文書 3 の F7 の 2。使わない行には付けない: 今までと同じ依頼）
    const defName = item.def ?? sourceDefinitionName(source)
    if (defName && fractalOnly.has(defName)) req.fractalDefs = defName
    // 座標を使う漸化式の行は、ほかの行が使っていなければ脱出時間の図を自分で描く（文書 21 の D13）。使っていれば `~名前` で知らせる。
    // 数列の行（`z_(n+1) = …`）だけに付ける（関数の定義の行は今までと同じ依頼）
    else if (defName && source.includes('_(') && sequenceUsedElsewhere(defName, item)) req.fractalDefs = `~${defName}`
    // 線形写像の行（文書 14 の LX1）: 格子の間隔は 2D の方眼の間隔（3D は 1）。線形写像の行でなければ付けない: 今までと同じ依頼
    if (LINEAR_ROW.test(source)) req.linear = { step: target.linearGridStep(), staged: stagedOn(item.linear) }
    // 座標を使う入れ子の … の段 m（文書 19 の D13。⚙ で数を選んだ行だけ。極限なら付けない: 今までと同じ依頼）
    if (item.nestStage !== undefined) req.nestStage = item.nestStage
    // 2D の注目する点は、この依頼を元に別に頼む（PI2）
    poiBase.set(item.id, req)
    if (item.id === shadowId) shadowRev++
    if (item.view?.[TRIPLE_ON] === true || hasSight(item)) sliceRev++
    // ためた格子の鍵（SL5 の 2）: 依頼を作ったので鍵が決まった。前の格子の鍵と違えば、すぐ捨てる
    const vKey = flat ? volumeKeyOf(req) : ''
    noteVolumeKey(item, vKey)
    // 断面の積み重ねの鍵（SL9）: 前の積み重ねの鍵と違えば、すぐ捨てる
    const fKey = flat ? flowStackKey(req) : ''
    noteFlowKey(item, fKey)
    // 表示していない座標の速い道（SL5 の 5）: 画面の層が合わせる断面の値を、この依頼の値にする（前の値で作った返事が後から届いても、今の値に直して描く）
    target.setGpuSlice(item.id, req.space.slice, -1)
    // 小窓の行の細かい絵が 2 秒を超えたら、式の下に「小窓の計算に N 秒かかっています」（文書 18 の PP2。届いたら結果の説明に戻る）
    const paneDone = ctx ? paneWatch(item, token, !coarse) : slowWatch(item, token)
    const res = await sendPlotRequest(req).finally(() => paneDone?.())
    flat = flatFor(ctx)
    // 計算担当が返事を送ってから受け取るまで（受け渡し）
    const transfer = res.ok ? performance.timeOrigin + performance.now() - res.timing.sentAt : 0
    if (latest.get(item.id) !== token || !items.includes(item)) return // もっと新しい依頼がある / 削除済み
    // 出す場所が頼んだときと違う（小窓の入り切り・出す場所の ⚙・束ねた文字が変わった。文書 18 の PP1）: 描かずに今の場所で頼み直す
    if (placeNow(item) !== where) return replotElsewhere(item)
    // 深い拡大の座標が変わった後に届いた返事（前の座標の範囲で作った）は描かずに頼み直す（文書 3 の K1）
    if (!ctx && flat && deepKey(req.deep) !== deepKey(deepFrame)) {
      schedule(item, 0)
      return
    }

    if (res.ok) heldErrors.delete(item.id)
    else {
      // まだ計算の終わっていないパラメータの行（サンプルを足した直後・開き直した直後）の名前が使えないだけなら、誤りを出さずに待つ
      // （その行の計算が終わると paramsChanged で計算し直す。待たないと、一瞬だけ「変数 'c' はここでは使えません」が赤く出る）
      const missing = /変数 '(\w+)' はここでは使えません/.exec(res.error)?.[1]
      if (missing && items.some((it) => it !== item && awaitsParam(it, missing))) {
        awaitingParam.add(item.id)
        return
      }
      // 頼んだ後にスライダー・定義ができた: 古い誤りなので出さずに、今のもので頼み直す（続けて 3 回まで）
      const held = heldErrors.get(item.id) ?? 0
      if (held < MAX_HOLDS && staleError(res.error, req, { params: currentParams(), definitions: currentDefinitions(item) })) {
        heldErrors.set(item.id, held + 1)
        schedule(item, 0)
        return
      }
      heldErrors.delete(item.id)
      target.removePlot(item.id)
      dropVolume(item.id)
      // 使う定義を消した行 A^k の、前の厳密値を残さない
      scheduleExact(item, '', true)
      item.sequenceTable = undefined
      item.limit = undefined
      item.multiLimit = undefined
      item.vectorLimit = undefined
      item.preimageLimit = undefined
      item.value = undefined
      item.directional = undefined
      item.contour = undefined
      item.valuePaint = undefined
      item.valueSign = undefined
      // 点の群の軌道を入れる場所が取れない（文書 3 の F5 の決めたこと 3）: 点の数を前の値に戻して、理由を出して頼み直す
      if (/点の(軌道|行き着く根)を入れる場所が取れません/.test(res.error) && iterateFailed(item, res.error.replace(/。点の数を減らしてください$/, ''))) return
      // IFS の点を入れる場所が取れない（上限は置かない）: 点の数を前の値に戻して、理由を出して頼み直す
      if (res.error.startsWith('IFS の点を入れる場所が取れません') && ifsFailed(item, res.error)) return
      // 「（8文字目）」のような位置は、変換後の式での位置なので入力欄とは合わない。表示しない
      item.error = res.error.replace(/（\d+文字目）/g, '')
      if (!ctx) raiseFor(item)
      // 3D 表示の図の小窓の行で、2D 表示では描けない式（文書 25 の FV14a）: 小窓に出せない種類と同じく、本体で頼み直す
      if (ctx && res.error.startsWith('2D 表示では')) item.kind2d = { latex: inputLatex, kind: '' }
      // 「規則が 1 つに決まりません」の読み方の候補（ボタンの文, 明示の書き方）の組（文書 19 の D6）
      item.ellipsisCandidates = res.candidates?.flatMap((_, k, a) => (k % 2 === 0 ? [[a[k], a[k + 1]] as [string, string]] : []))
      // 誤りの行が前に使っていた定義は、数えない（開き直した時と同じ）。定義が変われば、誤りの行はいつも計算し直す
      if (item.usedDefs !== undefined) {
        item.usedDefs = undefined
        fractalDefsChanged()
        relationUsesChanged()
      }
      // 決めていない名前の全部（BF23）。行は、誤りの文の最初の名前と合うときだけ使う（古い一覧を出さない）
      item.missing = res.missing
      item.scene = undefined
      item.near = undefined
      item.ellipsisRewritten = undefined
      // 1 行に 2 つ以上の定義（a, b = 1・f(x) = …, g(x) = …）は、分けた行を出す文にする（「N 行に分ける」のボタン。Q1）。
      // y を x の関数とみなす dy/dx は、f'(x) の書き方を出す（Q8）
      // 1 つずつの定義と読めた行（p = 0.99, q = 0.01）の誤りは、中身の誤り
      item.error = (definedNames(source).length > 0 ? null : splitDefinitions(item.latex)?.message) ?? derivativeOfCoordinateMessage(item.latex, item.error) ?? item.error
      item.info = undefined
      dropParam(item)
      // パラメータの行が誤りになったら、それを待っていた式を計算し直す（今度は誤りを出す）
      if (pendingParamName(item) !== undefined) for (const id of awaitingParam) retryAwaiting(id)
      // 誤りのある定義の行も定義の行のまま（左辺の形で決める）。定義が消えた・変わったら、使う式を計算し直す
      if (complexSrc?.name) noteDefinition(item, complexSrc.name, complexSrc.map)
      else if (multiSrc) noteDefinition(item, multiSrc.name, multiSrc.def)
      else if (spanUse?.def) noteDefinition(item, spanUse.def.name, spanUse.def.text)
      else noteDefinition(item, functionDefinitionName(source) ?? sequenceDefinitionName(source) ?? viewDefinitionName(source), source)
      dropPartner(item)
      return
    }

    item.error = undefined
    // 値の決まらないまま止めた頼み（漸化式の遠い項・多い点の入れ子の和）: 前の図と値を残したまま、続きを頼む
    if (res.paused) {
      item.unfinished = res.unfinished
      item.info = res.kind
      fineNext.add(item.id)
      return
    }
    item.limit = item.latex === inputLatex ? res.limit : undefined
    item.multiLimit = item.latex === inputLatex ? res.multiLimit : undefined
    item.vectorLimit = item.latex === inputLatex ? res.vectorLimit : undefined
    item.preimageLimit = item.latex === inputLatex ? res.preimageLimit : undefined
    item.value = item.latex === inputLatex ? res.value : undefined
    item.directional = item.latex === inputLatex ? res.directional : undefined
    // 複素積分の図と留数定理の表（文書 6 の Z4）。積分の図を出していれば、経路と途中までの値を描き直す（計算し直さない）
    item.contour = item.latex === inputLatex ? res.contour : undefined
    drawContour(item)
    item.directionalLessonData = item.latex === inputLatex && item.directionalLesson ? res.directionalLesson : undefined
    if (!res.defName || !/（数列の(?:点|軌道)/.test(res.kind)) item.showSequenceTable = false
    if (item.showSequenceTable && item.latex === inputLatex) item.sequenceTable = res.sequenceTable
    item.usedParams = res.usedParams
    if (res.usedParams.some((n) => /^w(_?\d+)?$/.test(n))) viewer?.warmShells()
    // 4 次元以上の見方では、「次元」を増やしていなくても w₂ などが使えて図も出る。式の次元もそろえないと、行に断面のスライダーが出ない
    if (ndView && item.latex === inputLatex) {
      const need = 1 + Array.from({ length: 10 }, (_, k) => k).findLastIndex((k) => k >= 3 && res.usedParams.includes(coordName(k)))
      if (need > space.dims && need <= ndView.n) setTimeout(() => need > space.dims && setLayout(resizeSpace(space, need)))
    }
    item.usedDefs = res.usedDefs
    // 押した点の札の値が古くなった（パラメータ・式が変わった）: 数え直すか消す（#262）
    if (!res.mesh.transformOnly) pickLabelArrived(item, req)
    fractalDefsChanged()
    relationUsesChanged()
    // 定理の相手側の値（文書 11 の BD7）: 行の値が出るたびに予定し直す（動かしている間は薄く、止まってから計算する）
    if (item.latex === inputLatex) updatePartner(item)
    // 数列の定義の行（漸化式）は、厳密値の道が一般項を出す（文書 8 の DM2）。ほかの定義の行は値を出さない
    // ⚙「ブール代数として読む」の定義の行（F(A,B) = …）も、最小の形を出す（文書 9 の BL6）
    const recurrenceRow = !!res.defName && sequenceDefinitionName(source) !== null
    // 常微分方程式の行は、初期値の欄も行の条件として送る（厳密値の道が特殊解を出す。文書 8 の OD0・OD1。2 階以上・連立は全部の成分を同じ点で）
    const exactSource = exactOdeSource(source, wholeLatex, writtenStates(inputLatex, res.odeStates), item.ode)
    // 分野ごとの見方の行は値を出さないが、量が近づく極限の行（文書 28 の RL3）だけは極限の厳密値を出す
    // 「区間」を選んだ (0, 1) も、点の値を求めて場所だけ取る（「点｜区間」を押した前後で下の行が動かない。文書 26 の D5）
    // もう決めた行列の名前が左の等式 A = LU（文書 37 の LN9）は真偽だけ。右辺の値を答えのように出さない
    if (readAsInterval(item.view) && !res.defName && readsAsPair(inputLatex)) scheduleExact(item, latexToText(inputLatex), false)
    else scheduleExact(item, exactSource, (!!res.defName && !recurrenceRow && !computedDefinition(exactSource) && !item.boolean && !isBooleanNotation(item.latex)) || !!res.param || (!res.defName && item.view?.line === true && shadowedDefs[item.id] !== undefined) || (!!res.mesh.scene && !keepsExact(res.mesh.scene, exactSource)))
    item.odeStates = res.odeStates && res.odeStates.length > 0 ? res.odeStates : undefined
    item.odeVar = res.odeVar
    // 分野ごとの見方が描く 1 本の式（w'(t) = … など）は、名前を返さないので、行の文から
    const known = vectorRowStates(inputLatex, res.kind) ?? writtenStates(inputLatex, item.odeStates) ?? (res.kind.startsWith('微分方程式の系') ? loneStates(inputLatex) : null)
    if (known && item.latex === inputLatex && (odeKnown[item.id]?.latex !== inputLatex || odeKnown[item.id].states.join() !== known.join())) {
      odeKnown = { ...odeKnown, [item.id]: { latex: inputLatex, states: known, vector: isVectorKind(res.kind) } }
    }
    // 行の条件 y(0) = 0.5 を、初期値・初期時刻の欄に写す（#168。計算エンジンは行の条件を欄より優先して解いている）
    if (item.odeStates && item.latex === inputLatex) {
      const synced = fieldsFromRow(item.latex, writtenStates(item.latex, item.odeStates)!, item.ode)
      if (synced) item.ode = synced
    }
    // 前の保存データの常微分方程式: 前の規則で解いた初期時刻を欄に入れる（0 なら空欄のまま）。それからは表示範囲によらない（#131）
    if (item.odeLegacy && res.odeVar) {
      item.odeLegacy = undefined
      if (res.odeT0 !== undefined && Number.isFinite(res.odeT0) && res.odeT0 !== 0) {
        item.ode = { init: [...(item.ode?.init ?? [])], t0: String(res.odeT0) }
      }
    }
    // 定義の行 f(z) = … を複素数の図で描いても、ほかの行から見れば f の定義のまま
    if (complexSrc?.name) noteDefinition(item, complexSrc.name, complexSrc.map)
    else if (multiSrc) noteDefinition(item, multiSrc.name, multiSrc.def)
    else if (spanUse?.def) noteDefinition(item, spanUse.def.name, spanUse.def.text)
    else noteDefinition(item, res.defName, source)
    if (squeezed) {
      restoreMagnitudes(res.mesh.complexValues)
      if (res.mesh.lod?.complexValues) restoreMagnitudes(res.mesh.lod.complexValues)
    }
    budget.record(item.id, res.ms, used, res.cost, res.reprojected)
    if (res.reprojected) {
      reusable.add(item.id)
      upgradeMissed.delete(item.id)
    } else if (!upgrading.has(item.id) || upgradeMissed.has(item.id)) {
      reusable.delete(item.id)
      upgradeMissed.delete(item.id)
    } else upgradeMissed.add(item.id)
    upgrading.delete(item.id)

    claimedRows.delete(item.id)
    if (res.param) {
      // パラメータの定義（a = 1 など）: グラフは描かず、値を覚えてスライダーを出す
      target.removePlot(item.id)
      dropVolume(item.id)
      // 同じ名前を上の行ですでに定義していたら、この行はエラーにする（使われない値のスライダーを出さない）
      const name = res.param.name
      const k = items.indexOf(item)
      if (items.slice(0, k).some((it) => it.param?.name === name && !it.error)) {
        // 数列の項 a_10=99 で、ほかの行の式から値が決まるなら、2 行目は確かめる主張（値は上の行のまま）
        const claim = /（(式で決まる .*)）$/s.exec(res.kind ?? '')?.[1]?.replace(/。この一覧では .*$/s, '')
        item.error = claim === undefined ? `${prettyName(name)} は上の行ですでに定義されています` : undefined
        item.info = claim
        dropParam(item)
        for (const id of awaitingParam) retryAwaiting(id)
        return
      }
      // 下の行に同じ名前の定義があれば、そちらをエラーにするため計算し直す（先に計算が終わっていたかもしれない）
      for (const it of items.slice(k + 1)) if (it.param?.name === name) schedule(it, 0)
      const prev = item.param
      // 頼んだ後に元の値が動いた: もうそろえてある行は、古い値に戻さない（新しい値の返事が後から来る）
      const behind = outdated(req.params, currentParams(item), res.usedParams)
      const late = derivedLate.has(name)
      if (prev?.name === name && behind && !late && derivedBasis.has(name)) {
        res.param.re = prev.re
        res.param.im = prev.im
      } else derivedBasis.set(name, pickParams(req.params, res.usedParams))
      if (!behind) derivedLate.delete(name)
      item.param = res.param
      // 主張だった行 L₂₁ = 2 が値になったとき、前の真偽を残さない
      item.kind = undefined
      // 数列の項の行 a_5 = 31 が、ほかの行の式で決まる値と合うか（計算エンジンの注）
      item.paramNote = /（((?:式で決まる|上の行の) .*)）$/s.exec(res.kind ?? '')?.[1] ?? /（(上の行の.*)）$/s.exec(res.kind ?? '')?.[1]
      if (!given && initialLatex !== inputLatex && item.latex === inputLatex) item.latex = initialLatex
      if (res.param.im !== 0) item.slider.complex = true
      // 値がスライダーの範囲の外なら、範囲を広げる（範囲の中なら、そのまま）
      const { re, im } = res.param
      const outside = (v: number) => v < item.slider.min || v > item.slider.max
      // 範囲を式で決めているときは広げない
      if (!item.slider.bounds && (outside(re) || (im !== 0 && outside(im)))) {
        const r = Math.max(1, 2 ** Math.ceil(Math.log2(Math.max(Math.abs(re), Math.abs(im)))))
        item.slider.min = Math.min(item.slider.min, -r)
        item.slider.max = Math.max(item.slider.max, r)
      }
      // 返事を待っていた行は、値が同じでも、使った元の値が進んだので知らせる
      if (!prev || late || prev.name !== res.param.name || prev.re !== res.param.re || prev.im !== res.param.im) {
        paramsChanged(prev && prev.name !== res.param.name ? [prev.name, res.param.name] : [res.param.name], item)
      }
      // スライダーが増えた・名前が変わった: ほかの行の取っ手（文書 6 の N4）を求め直す（その行の描き直しが先に届いていることがある）
      if (!prev || prev.name !== res.param.name) for (const it of items) if (it !== item && !it.param) refreshHandles(it)
      // 値が時間で区切った途中のもの（a = 項の多い Σ。docs/plan-bugfix.md の 2.3）: 終わるまで同じ頼みを続ける
      if (res.unfinished) fineNext.add(item.id)
      return
    }

    dropParam(item)
    // 値になると思って待っていた行に、もう待たないことを知らせる
    if (pendingParamName(item) !== undefined) {
      claimedRows.set(item.id, item.latex)
      for (const id of [...awaitingParam]) retryAwaiting(id)
    }
    // 範囲で重ねた立体は、内側の境界面（穴など）が外から見えないので、最初は半透明にする
    // 媒介変数が4つ以上の図形も、面が何枚も重なるので同じようにする
    // 不等式の領域の霧は、中身を薄く塗るので不透明のまま
    if (/^(範囲で重ねた立体|媒介変数表示の多変数|不等式の領域)/.test(res.kind) && !/霧/.test(res.kind) && !item.solidSeen) {
      item.solidSeen = true
      if (item.opacity === 1) item.opacity = 0.45
    }
    item.params = res.mesh.params
    // 初めて使う媒介変数（t₁ など）の範囲の入力欄を用意する（計算エンジン側も 0〜2π を使っている）
    // 範囲で重ねるパラメータは、スライダーの範囲を使うので入力欄を作らない
    const stacked = currentStacks()
    // 写像の行（文書 4 の C0）の範囲の既定は、計算エンジンと同じ Re z・Im z ∈ [−2, 2]、r ∈ [0, 2]・θ ∈ [−π, π]
    const isConformal = res.kind.startsWith('等角写像')
    for (const n of item.params) {
      if (!(n in item.ranges) && !(n in stacked)) item.ranges[n] = isConformal && n in CONFORMAL_RANGE ? [...CONFORMAL_RANGE[n]] : ['0', '2\\pi']
    }
    item.paramSpan = res.mesh.paramSpan
    item.kind = res.kind
    if (!res.mesh.transformOnly) item.figureless = res.mesh.indices.length === 0 && res.mesh.positions.length === 0 && figurelessKind(res.kind)
    item.kindSlice = [...req.space.slice]
    // 2D としての種類（本体が 3D 表示のとき、小窓に出せるかを決める。文書 25 の FV14a）
    if (req.flat && (item.kind2d?.kind !== res.kind || item.kind2d.latex !== inputLatex)) item.kind2d = { latex: inputLatex, kind: res.kind }
    // 分野ごとの見方の絵（文書 25）。計算エンジンが覚えさせたい値は、⚙ にまだ無い鍵だけに入れる
    // ▶ のコマは、コマの数が同じ間は残す（スライダーで計算し直しても進み具合が戻らない）。欄の式で決めていれば、その値に近いコマ
    const next = res.mesh.scene
    const frames = next ? frameCount(next) : 0
    // 開いた直後（まだ絵が無い）は、保存した番号のコマから
    if (!item.scene && item.viewFrame !== undefined && item.viewFrame < frames) {
      // そのまま
    } else if (next?.feature !== item.scene?.feature || frames !== (item.scene ? frameCount(item.scene) : 0)) item.viewFrame = undefined
    const bound = item.fieldExprs?.viewFrame !== undefined ? item.fieldState?.viewFrame : undefined
    if (next?.frames && bound && 'value' in bound) item.viewFrame = (next.lead ?? 0) + nearestFrame(part(next, next.frames.times).subarray(next.lead ?? 0), bound.value)
    item.scene = next
    if (!res.reprojected && !res.mesh.transformOnly) item.near = res.near
    if (frames > 0) target.setSceneFrame(item.id, item.viewFrame ?? null)
    if (next) item.view = keepView(item.view, next.keep)
    if (item.scene?.problem) item.error = item.scene.problem
    // 積分だけの行の図を出して始める（文書 21 の D11）
    if (integralAutoPending.has(item.id)) integralAutoShow(item)
    // この結果で種類・使う文字が分かって、出す場所が変わった（最初の結果・式を書き換えた。文書 18 の PP1）: 描かずに新しい場所で頼み直す
    if (placeNow(item) !== where) return replotElsewhere(item)
    // 点の群を動かす見せ方の様子（文書 3 の F5）: 回数 t の上限 N と、GLSL に移せない式か（軌道を Worker で計算する）
    if (res.mesh.fractal) {
      item.iterateState = {
        max: res.mesh.fractal.maxIter,
        cpu: !res.mesh.fractal.glsl,
        // GLSL はあるが CPU の画像で塗る（深い拡大など。文書 3 の F8: ⚙ に「回数の塗り方で描きます」）
        ...(res.mesh.fractal.glsl && res.mesh.fractal.raster ? { raster: true } : {}),
        ...(item.iterateState?.note ? { note: item.iterateState.note } : {}),
      }
      if (item.fractal?.t !== undefined && item.fractal.t > res.mesh.fractal.maxIter) item.fractal = savedFractal({ ...item.fractal, t: res.mesh.fractal.maxIter })
    } else if (!flat || !/^(脱出時間|ニュートン法|反復の写像|収束)/.test(res.kind)) item.iterateState = undefined
    // ジュリア集合の小窓に使える行か（文書 3 の F4。2D の結果だけが知っている。3D の結果では前の値を残す）。
    // F4 の小窓は本体の図の層から描くので、パラメータの平面の小窓の行（文書 18 の PP4）では使わない
    if (res.mesh.fractal) item.juliaAvailable = !!res.mesh.fractal.julia && !ctx
    else if (!/^脱出時間/.test(res.kind)) item.juliaAvailable = false
    // 脱出時間の行（深い拡大に入れるか。文書 3 の K1）。小窓の行（文書 18 の PP4）は本体の深い拡大・拡大の再生に数えない
    const escapeNow = !!res.mesh.fractal && !res.mesh.fractal.kind && !ctx
    if (escapeNow !== escapeIds.has(item.id)) {
      const next = new Set(escapeIds)
      if (escapeNow) next.add(item.id)
      else next.delete(item.id)
      escapeIds = next
    }
    // 規則が多項式でない脱出時間の行（深い拡大に入らない。文書 3 の K2）
    const noDeepNow = !!res.mesh.noDeep
    if (noDeepNow !== noDeepIds.has(item.id)) {
      const next = new Set(noDeepIds)
      if (noDeepNow) next.add(item.id)
      else next.delete(item.id)
      noDeepIds = next
    }
    // 臨界点の案内（文書 3 の F7 の 3。2D の結果だけが知っている。3D の結果では前の値を残す）
    if (res.mesh.fractal) item.criticalHint = res.mesh.fractal.critical
    else if (!/^脱出時間/.test(res.kind)) item.criticalHint = undefined
    if (!res.mesh.transformOnly) {
      item.gpuAvailable = !!(res.mesh.gpu3d || res.mesh.gpu2d)
      item.curvatureAvailable = res.mesh.curvatureAvailable ?? false
      item.topologyAvailable = res.mesh.topologyAvailable ?? false
      item.knotAvailable = res.mesh.knotAvailable ?? false
      item.riemannSurfaceAvailable = res.mesh.riemannSurfaceAvailable ?? false
      item.riemannSurfaceTruncated = res.mesh.riemannSurfaceTruncated ?? false
      item.riemannSurfaceEquation = res.mesh.riemannSurfaceEquation ?? false
      item.riemannResult = res.mesh.riemannSurface
      item.topologyResult = res.mesh.topology
      item.dimensionAvailable = res.mesh.dimensionAvailable ?? false
      item.dimensionResult = res.mesh.dimension
      item.dimensionNote = res.mesh.dimensionNote
      item.ellipsisReading = res.mesh.reading
      item.ellipsisRewritten = res.mesh.rewritten
      item.ellipsisCandidates = undefined
      item.nestStageAvailable = res.mesh.nestStageAvailable ?? false
      item.stageSeries = res.mesh.stageSeries ?? false
      item.setInfo = res.mesh.setInfo
      item.setProbeResult = res.mesh.setProbe
      item.setProbeAvailable = res.mesh.setProbeAvailable ?? false
      item.setComponentsResult = res.mesh.setComponents
      item.setComponentsAvailable = res.mesh.setComponentsAvailable ?? false
      item.multiplicityResult = res.mesh.multiplicity
      item.multiplicityAvailable = res.mesh.multiplicityAvailable ?? false
      item.branchResult = res.mesh.inverseBranches
      item.classResult = res.mesh.classInfo
      item.branchAvailable = res.mesh.branchesAvailable ?? false
      // 凸性（文書 13 の PO1）: 飛ばした返事（動かしている間）では前の文を残して薄くする
      item.convexAvailable = res.mesh.convexAvailable ?? false
      if (res.mesh.convex) {
        item.convexResult = res.mesh.convex
        item.convexView = req.convex?.view
        item.convexStale = false
      } else if (convexSkip && item.convexResult) item.convexStale = true
      else {
        item.convexResult = undefined
        item.convexStale = false
      }
      // 関係の判定（文書 13 の RL7）: 飛ばした返事（動かしている間）では前の文を残して薄くする
      item.relationAvailable = res.mesh.relationAvailable ?? false
      item.diagramAvailable = res.mesh.diagramAvailable ?? false
      item.diagramArrows = res.mesh.diagramArrows ?? 0
      if (res.mesh.relation) {
        item.relationResult = res.mesh.relation
        item.relationView = req.relation?.view
        item.relationStale = false
      } else if (relationSkip && item.relationAvailable && item.relationResult) item.relationStale = true
      else {
        item.relationResult = undefined
        item.relationStale = false
      }
      // 「写像か」の色分け（文書 13 の RL8）: 飛ばした返事（動かしている間）では前の文を残して薄くする（帯の画像は消える）
      item.relationCountsAvailable = res.mesh.relationCountsAvailable ?? false
      if (res.mesh.relationCounts) {
        item.relationCountsResult = res.mesh.relationCounts
        item.relationView = req.relation?.view
        item.relationCountsStale = false
      } else if (relationSkip && item.relationCountsAvailable && item.relationCountsResult) item.relationCountsStale = true
      else {
        item.relationCountsResult = undefined
        item.relationCountsStale = false
      }
      item.setAccumulationResult = res.mesh.setAccumulation
      item.geodesicVars = res.mesh.geodesicVars
      item.gpuReason = res.mesh.gpuReason ?? ''
      // 自動のときにメッシュに回した式（Viewer が端末・測った速さ・打ち切りで決めた）
      const fb = target.gpuFallbackReason(item.id, res.mesh.gpu3d?.glsl) || target.gpuFallbackReason(item.id, res.mesh.gpu2d?.glsl)
      if (fb && item.render !== 'gpu') {
        item.gpuAvailable = false
        item.gpuReason = fb
      }
    }
    // 見せ方が断面でない式で、新しく表示していない座標を使うようになったら、範囲を用意して計算し直す
    if (item.hidden && usesHiddenRanges(item.hidden.mode) && ensureHiddenRanges(item)) schedule(item, 0)
    if (valueAt?.plot === item.id) clearPick()
    const s0 = performance.now()
    // 回す前の形で作った陰関数で、回転だけが変わった: 形はそのままで、3D オブジェクトの向きだけを変える
    const mapRow = mapOf(item)
    // 等角写像の格子は線が多いので、太さが既定（3）のままなら少し細く（2）する（初めて等角写像と分かったときだけ。後で 3 に戻せる）
    if (isConformal && !item.conformalThin) {
      item.conformalThin = true
      if (item.lineWidth === 3) item.lineWidth = 2
    }
    // 線形写像の行を選んだ式（文書 14 の LX5）: 鍵を先に渡す（setMorph が 0〜段の数に丸め、setPlot が鍵で動かす）。ほかの式では忘れる
    if (!res.mesh.transformOnly) target.setLinearKeys(item.id, req.coord?.linear && mapRow?.linearLabel ? mappedLinearKeys(mapRow) : null)
    target.setMorph(item.id, coordOf(item)?.morph ?? (mapRow ? (mapRow.linearLabel ? linearMorph(mapRow) : conformalMorph(mapRow)) : item.autoCoord ? 1 : isConformal ? conformalMorph(item) : flattenOf(item) ?? 0))
    // 線形写像の行（文書 14 の LX1）の移行 s（層を作る前に入れておく）
    if (res.mesh.linear) target.setLinearMorph(item.id, linearMorph(item, res.mesh.linear.keys.k))
    // 線形写像の行（LX4）: 部品にある役（⚙ の「核と像」のチェックを、階数が落ちたときだけ出す）
    if (!res.mesh.transformOnly) {
      // 段に分けた式（LX7）は核と像の部品を出さないが、階数が落ちていればチェックは出したまま（押せなくする。「順に写す」で出入りしないように）
      const roles = res.mesh.linear ? linearRoleBits(res.mesh.linear.parts) | (stagedRankDrop(res.mesh.linear.keys) ? LINEAR_RANK_GROUP.bits : 0) : undefined
      if (item.linearRoles !== roles) item.linearRoles = roles
    }
    // 線形写像の行（LX5）: 座標系の一覧の名前と鍵を覚え、この行を選んだ式に鍵を渡す（写される式は計算し直さない）
    if (!res.mesh.transformOnly) noteLinearRow(item, source, res.mesh.linear)
    // 鍵だけを作り直せる元（文書 18 の PP8。同じ式・定義・「順に写す」のときだけ moveLinearKeys が使う）
    if (!res.mesh.transformOnly) {
      if (res.mesh.linear) linearBase.set(item.id, linearSig(source, req.definitions ?? '', req.linear?.staged ?? false))
      else linearBase.delete(item.id)
      if (item.linearLoose) item.linearLoose = undefined
    }
    // 動かし方（LX9）の選べるか・理由・文のために、鍵と行列の名前を覚える
    // 段のある式（LX7）は因子の名前も（文と理由を段の名前で書く）
    if (res.mesh.linear) item.linearTurn = { keys: res.mesh.linear.keys, label: linearLabel(res.mesh.linear.texts), names: res.mesh.linear.stages }
    // 行列式の動く 1 行と潰れる所（LX2）のために、潰れる s と止まった文の行列式の値を覚える
    if (res.mesh.linear) item.linearDet = { collapse: res.mesh.linear.collapse, final: linearDetValue(res.mesh.linear.texts) }
    // 積分の図の値の色: 色の範囲を、式の下の色の帯の目盛りにする
    // FTLE（文書 4 の B4）: ⚙ の色の帯の両端（Viewer と同じ rasterDefaults の決め方）
    if (!res.mesh.transformOnly) {
      const r = res.mesh.raster
      if (item.ftle && r && r.kind === 1) {
        // 断面の積み重ね（SL9）がある間は、積み重ねの範囲（Viewer が両方の層をこの範囲で塗る）
        const d = rasterDefaults(target.flowStackSample(item.id) ?? r, 'smooth')
        const range = d.channel === 1 ? d.range2 : d.range
        item.ftleRange = { lo: range[0], hi: range[1], backward: d.channel === 1 }
      } else item.ftleRange = undefined
    }
    // 値の塗り（文書 10 の SL3）: 計算エンジンが設定の箱の全体で決めた色の範囲（式の下の色の帯と ⚙ の欄）
    if (!res.mesh.transformOnly) {
      const vr = res.mesh.valuePaint ? res.mesh.valueRange : undefined
      const next: [number, number] | undefined = vr ? [vr[0], vr[1]] : undefined
      if (next?.[0] !== item.valuePaint?.[0] || next?.[1] !== item.valuePaint?.[1]) item.valuePaint = next
      // 3 変数の関数の伝達関数の値の符号（文書 22 の RC9。不透明度の形の既定）
      const sign = res.mesh.valuePaint && res.mesh.volume ? res.mesh.valueSign : undefined
      if (sign !== item.valueSign) item.valueSign = sign
    }
    if (item.valueColor && !res.mesh.transformOnly) item.auxColorScale = res.mesh.valueRange ? Math.max(Math.abs(res.mesh.valueRange[0]), Math.abs(res.mesh.valueRange[1])) : undefined
    // 持ち上げ（IV3）: z = f の行と、持ち上げられる積分の図の行（届いた図形の種類で決める。2D 表示では Viewer が 1 にする）
    target.setLift(item.id, liftOf(item, res.kind))
    // 幕を広げる（IV5）: 今の μ で組み立てる（進み具合・表示範囲で作り直しても、広げたまま）。
    // 通して再生（IV6）の途中なら、今の経路の割合 upTo でも
    if (item.curtain) target.setCurtain(item.id, unrollOf(item), storyUpTo(item))
    // 画素ごとの層の 1 次式を作った傾き（SL10。画面が今の傾きに直す）
    if (res.mesh.gpu2d && tiltFrame) res.mesh.gpu2d.frame = tiltFrame
    // 数値解から厳密解へ（文書 8 の OD2・D8）: 厳密解の一覧が届いて初めて厳密解で描けたら、古い曲線を 300 ms で薄くしながら消す
    if (req.odeExact && !res.mesh.transformOnly) {
      if (item.odeFade && EXACT_DRAWN.test(res.kind)) target.crossfade(item.id, 300)
      item.odeFade = false
    }
    // 断面として計算した図は、元の 3 座標のまま届く。覚えておいて、4 次元以上では世界の中に置く（世界を回すときは、置き直すだけ）
    const section = !ctx && !flat && !res.ndPlaced && shade.length === 0 ? { mesh: res.mesh.transformOnly ? ndSections.get(item.id)?.mesh : res.mesh, cap: res.cap, transform: res.mesh.transform, slice: [...req.space.slice] } : null
    if (section?.mesh && (ndLens || section.transform)) ndSections.set(item.id, { ...section, mesh: section.mesh })
    else if (!ctx) ndSections.delete(item.id)
    const inWorld = !ctx && placeSection(item)
    if (!ctx) syncShell(item)
    if (!ctx) syncCut(item)
    if (!ctx) askShade(item)
    if (!inWorld && !res.mesh.transformOnly) target.setPlot(item.id, item.auxFlatten ? flatMesh(item, res.mesh) : res.mesh, item)
    if (!ctx) twinItem(item)
    // 行をまたぐ結び目の図（#369）: この行の切る前の線を覚え、同じ表示の ⚙「結び目の図」の行をまとめて切り直す
    if (!res.mesh.transformOnly) noteKnotRow(item, req, res.mesh, target)
    // 3D のフラクタル（文書 3 の I3 の 4・I2）: 表示範囲が既定のままなら、図形の箱に合わせる（ほかに描く式があれば変えない）
    if (res.mesh.de && !flat && !res.mesh.transformOnly) fitDe(item, res.mesh.de.half)
    // 点の群の ▶ を、結果が届いたら始めるサンプル（文書 3 の I2）
    if (res.mesh.fractal && item.iterateState && playIterateOnArrive.delete(item.id) && !playingIterate.includes(item.id)) togglePlayIterate(item)
    // 方向微分の学習表示（文書 2 の W2）: 届いた標本で、今の θ の切り口を置く（setPlot が種類の変わった図形を消すので、その後）
    placeLesson(item)
    // 複素積分の図（文書 6 の Z4）: 図の行（下敷き）を描き直したら、経路・印も置き直す（setPlot が消すことがあるので、その後。
    // 表示範囲が変わったときは、矢じり・印の大きさも合わせる）
    if (item.auxComplex) {
      const src = items.find((x) => x.id === item.integralOf)
      if (src) drawContour(src)
    }
    // ためた格子（SL5）: メッシュの塗りを作った位置と鍵を覚え、重い値の塗りなら格子を頼み、格子の層を出すかを決め直す
    if (!res.mesh.transformOnly) afterPaint(item, req, res.mesh.valuePaint === true, flatPos, vKey, coarse, preview === null && !coarse, sizes)
    // 流れの絵の断面の積み重ね（SL9）: 画像の層の位置と鍵を覚え、3 次元の断面なら積み重ねを頼み、積み重ねの層を出すかを決め直す
    if (!res.mesh.transformOnly) afterFlow(item, req, res.mesh.raster, fKey, preview === null && !coarse)
    // 線積分の幕（IV4）: 色の帯の目盛りは幕の高さの色の範囲。幕の面積は、積分の値と比べる（節が足りない形の「幕は近似です」）
    if (item.curtain && !res.mesh.transformOnly) {
      item.auxColorScale = target.heightScale(item.id) ?? item.auxColorScale
      const area = target.curtainArea(item.id)
      item.auxCurtainArea = area !== undefined ? { latex: inputLatex, area } : undefined
    }
    // 被積分関数の曲面（IV6）の形が変わった: 色の範囲を借りている幕の、色の帯の目盛りを決め直す
    if (item.auxSurfaceRow && !res.mesh.transformOnly) {
      const view = items.find((x) => x.integralOf === item.integralOf && x.integralRole === undefined)
      if (view?.curtain && view.heightRangeOf === item.id) view.auxColorScale = viewerFor(view.id)?.heightScale(view.id) ?? view.auxColorScale
    }
    if (res.mesh.usesVertical) usesVertical.add(item.id)
    else usesVertical.delete(item.id)
    syncSurfaceNote()
    // 隅の小さな図（SL7）に入れる式かは 2D の返事だけで決める（3D の返事は縦の座標を使うかを調べないので、3D を挟んでも頼み直さない）
    if (req.flat && !res.mesh.transformOnly) {
      if (res.mesh.usesVertical) insetVertical.add(item.id)
      else insetVertical.delete(item.id)
    }
    if (flat && res.mesh.heat) heatRows.add(item.id)
    else heatRows.delete(item.id)
    // 選んだ行の細かい描き直しが届いた: 注目する点を頼み直す（文書 15 の 2.4 の (c)。粗い版・動かしている間は頼まない）。
    // ほかの行なら、選んだ行の交点の相手が変わったかを見る（PI4 の 6）
    if (flat && pickedId === item.id && !coarse && preview === null) requestPoi(item)
    else if (flat && pickedId !== null && !coarse && preview === null) partnersChanged()
    else target.dropPixelLayers(item.id) // 回した後の式で描いている光線は、向きだけが変わったらメッシュに戻す（回す前の式なら、setPlotTransform で回す）
    target.setPlotTransform(item.id, inWorld ? null : res.mesh.transform)
    if (!inWorld) target.setCap(item.id, res.cap, item)
    if (!ctx && !isAux(item) && trailGroups.includes(rotationGroup) && groupIdOf(item) === rotationGroup) {
      target.recordRotationTrail(item.id, pose.rotation, pose.center)
    }
    // 軌跡の行（文書 6 の L2）: スライダー（媒介変数と同じ名前）の値が変わった描き直しなら、今の点を残像に足す。
    // 回転・表示する軸・2D が変わったら（表示中の座標が変わる）残像は初めから
    if (!ctx && res.mesh.locus?.now && item.locusTrail !== false && !res.mesh.transformOnly) {
      target.recordParamTrail(item.id, `${pose.rotation.join()}|${pose.center.join()}|${space.axes.join()}|${flat}`)
    }
    // 軌跡の方程式（文書 6 の L4）。動かしている間で、まだ求めていない（pending）なら、前の答えを薄くして出したままにする
    if (!res.mesh.transformOnly) {
      const eq = res.mesh.locus?.equation
      const prev = item.locusEquationResult
      if (!eq) item.locusEquationResult = undefined
      // 方程式は覚えていたが、この範囲の除く所（L5）はまだ: 前の除く所の文章を薄くして出したままにする
      else if (eq.state === 'found' && eq.excludedPending && prev?.state === 'found')
        item.locusEquationResult = { ...eq, excluded: prev.excluded, excludedNote: prev.excludedNote, excludedStale: true }
      else if (eq.state !== 'pending') item.locusEquationResult = eq
      else if (item.locusEquationResult && item.locusEquationResult.state !== 'pending') item.locusEquationResult = { ...item.locusEquationResult, stale: true }
      else item.locusEquationResult = eq
    }
    // 点のドラッグの取っ手（文書 6 の N4）: 結果が届くたびに求め直す（1 点の計算なので軽い）
    if (res.odeT0 !== undefined && Number.isFinite(res.odeT0)) lastOdeT0.set(item.id, res.odeT0)
    {
      // 複素平面の点（1 点）の位置。positions は基準点（K0）からの差
      const ps = res.mesh.positions
      const o = res.mesh.origin ?? [0, 0, 0]
      if (/^複素平面の点/.test(res.kind) && ps.length >= 3 && [0, 1, 2].every((k) => Number.isFinite(ps[k]))) complexPointAt.set(item.id, [ps[0] + o[0], ps[1] + o[1], ps[2] + o[2]])
      else complexPointAt.delete(item.id)
      if (!ctx) {
        const at: [number, number] | null = res.mesh.curve && Number.isFinite(ps[0]) && Number.isFinite(ps[1]) ? [ps[0] + o[0], ps[1] + o[1]] : null
        drawnPoints.set(item.id, at)
        imageLayer?.rowDrawn(item, at)
      }
    }
    refreshHandles(item)
    recordBreakdown(item.id, { ...res.timing, transfer, setPlot: performance.now() - s0, source, kind: res.kind, reprojected: !!res.reprojected, transformOnly: !!res.mesh.transformOnly, triangles: res.mesh.indices.length / 3 })
    // 複素平面の点は値を書く（回転・表示する座標の入れ替えで、画面の位置が値と違うときは書かない）
    const plain = space.axes.every((a, k) => a === k) && space.rotation.every((a) => a === 0)
    // 漸化式の図は種類の欄で反復数や点・辺の数を示す。描画用の補間点と区切りは数えない。
    // 線形写像の行（文書 14 の LX1）は本体のメッシュが空（部品は別の層）なので、点・三角形の数を出さない（分野ごとの見方の絵だけの行も）
    const shaped = !!req.region
    if (shaped && req.flat) {
      const [a, b] = [flatSeen, req.domain]
      if (!a || a.xmin !== b.xmin || a.xmax !== b.xmax || a.ymin !== b.ymin || a.ymax !== b.ymax) flatSeen = b
    }
    const size = /^@(cobweb|orbit|orbitpoints|recurrence|bifurcation)\s*\(/.test(source) || /^@surface\s*\(/.test(source) || LINEAR_ROW.test(source) || res.mesh.scene?.over === false
      ? ''
      : /^複素平面の点/.test(res.kind) && plain && res.value
      ? '' // 値は式の行の右下に出す（V1）
      : /^複素平面の点/.test(res.kind) && plain && !res.mesh.curve
      ? '(表示範囲の外か、値が計算できません)'
      : /^複素平面の点/.test(res.kind)
      ? '点'
      : res.kind.startsWith('座標のベクトル') || /数。この(?:一覧|まとまり)の行で使います/.test(res.kind) || pointKind(res.kind) || countedKind(res.kind) || setKind(res.kind, isSetRow(item.latex))
      ? '' // 媒介変数を使わない組 (p, q)（文書 18 の区切りの決めごと 10）: 計算エンジンでは定数の曲線なので「401 個の点」は書かない。値は式の行の右下
      : res.vectorLimit || res.preimageLimit
      ? '' // ベクトルの極限（文書 2 の X6）・→ の左が式の極限（X5）: 図の曲線は元の関数の点線なので、点の数は出さない
      : res.mesh.de || /^(メンガーのスポンジ|マンデルバルブ)/.test(res.kind)
      ? '' // 3D のフラクタル（文書 3 の I3）: 光線で描く（メッシュは GPU が使えないときの面だけ）。大きさは説明の「立方体 8,000 個」で
      : res.mesh.indices.length === 0 && (STATEMENT_KIND.test(res.kind) || res.kind.startsWith('値: '))
      ? '' // 文を調べた行（文書 31）: 答えは真か偽か。値の無い積分・級数（文書 41 の CG3。「値: +∞ に発散」）
      : CONSTANT_KIND.test(res.kind) || (res.value && !res.mesh.curve && res.mesh.indices.length === 0)
      ? '' // 数の値だけの行（測度・リーマン和・定積分）と、2D で塗らない `z = 2`: 図は無い。値は式の行の右下
      : res.kind.startsWith('多変数の極限') && res.mesh.curve && res.mesh.positions.length === 0
      ? '' // 2D 表示の図は、経路の線・等高線・円板（メッシュの曲線は無い）
      : res.mesh.curve && shaped && res.mesh.positions.length === 0 && !res.mesh.extra?.length
      ? REGION_EMPTY
      : res.mesh.curve && res.mesh.positions.length === 0 && !res.mesh.extra?.length && emptyReason(res.kind)
      ? emptyReason(res.kind) // 線が 1 本も無いわけ（tanh(9x) = 1 は空）。「0 個の点」では、見つからないだけなのかが分からない
      : res.mesh.curve
      ? // 添えの点（孤立した点。x² + y² = 0 の原点）も数える（前は点を描いているのに「0 個の点」）
        curveSizeText((res.kind.includes('（数列の点') || res.kind.startsWith('点の列の') || res.kind.startsWith('IFS（') || (res.kind.startsWith('ニュートン法（') && !res.kind.includes('2 変数')) || res.kind.startsWith('収束（') ? res.mesh.positions.length / 9 : pointCount(res.mesh.positions)), res.mesh.extra)
      : surfaceSizeText(res.kind, res.mesh, shaped, res.cap)
    // 回転だけを変えた（形はそのまま）なら、三角形の数は前の表示のまま
    if (res.mesh.transformOnly) {
      if (item.info) item.info = item.info.replace(/ · [\d.]+ ms/, ` · ${res.ms.toFixed(0)} ms`)
    } else item.info = [withoutEmptyNote(withoutSectionNote(shownKind(sweptName(res.kind, !!item.complexCoords), source, !!res.value).replace('の値で断面を塗り分け', 'で塗り分け'))), ...(res.mesh.linear ? [...linearInfoTexts(res.mesh.linear.texts, item.linear), linearPathText({ ...res.mesh.linear.keys, path: item.linear?.path }, res.mesh.linear.stages)] : []), joint?.told, lifted ? `前の 3 つの座標への射影（ほかの向きから見るには、次元を ${joint.dims} にしてください）` : undefined, spanUse?.told ?? spanned.lost.get(item.id), size, `${res.ms.toFixed(0)} ms`].filter(Boolean).join(' · ')
    if (!res.mesh.transformOnly && res.regionError) item.info += ' · 表示範囲の式が読めないので、形で切っていません（理由は ⚙ 設定の「表示範囲」に表示）'
    if (!res.mesh.transformOnly && res.regionMissed) item.info += ` · ${res.regionMissed}`
    if (res.mesh.linear) linearTextsById.set(item.id, res.mesh.linear.texts)
    // 断面の積分のグラフ（SL6）: 式・パラメータ・平面などが変わっていれば頼み直す（位置・画面だけなら頼まない）
    refreshSliceArea(item)
    // どこの断面かの小さな図の粗い形（SL7）: 鍵が変わったときだけ頼む（位置・画面だけなら頼まない）
    refreshInsetShape(item)
    // 写像の行を選んだのに、その行が無い・誤りがある（文書 4 の C2）
    if (!res.mesh.transformOnly && item.mapCoord !== undefined && !mapRow) {
      const m = items.find((it) => it.id === item.mapCoord)
      // 線形写像の行（文書 14 の LX5）を選んでいた式は「線形写像の行」と書く
      const row = linearMapped.has(item.id) ? '線形写像の行' : '写像の行'
      if (!m) item.info += ` · ${row}が消えたので、直交座標で描きます`
      else if (m.error) item.info += ` · ${row}に誤りがあるので、直交座標で描きます`
      else if (linearMapped.has(item.id)) item.info += ' · 線形写像の行が描けない表示なので、直交座標で描きます'
    }
    item.unfinished = res.unfinished || undefined
    if (preview !== null) {
      // 2段階の表示: 粗い版を出したので、続けて細かく計算する（終わったら1回だけ差し替える）
      item.info += ' · 計算中'
      fineNext.add(item.id)
    } else if (res.unfinished) {
      // 時間で区切って途中で返した（項の多い Σ・素数の篩・リストの組み合わせ。docs/plan-bugfix.md の 2.3）: 途中の値・図を出して、
      // 同じ頼みをすぐもう一度出す（計算エンジンが覚えた所から続ける）。式・パラメータが変われば初めから。行を消す・隠すとやめる
      item.info += ' · 計算中'
      fineNext.add(item.id)
    }
    // 定数の式の値が縦の表示範囲の外なら、知らせる（値そのものは式の行の右下に出す。V1）。値は計算エンジンの f64 で、頂点の座標（f32）は読まない
    // 2D 表示（高さは色）・回した式・座標系の式は、頂点の縦の座標が値でないので調べない
    const upright = plain && !flat && !coordOf(item) && !mapRow && rotationOf(item).rotation.every((a: number) => a === 0)
    const constant = res.value?.shape === 'scalar' && res.value.items[0][0].im === 0 ? res.value.items[0][0].re : undefined
    const heights = / = f\(/.test(res.kind) && !res.mesh.curve && upright ? constant : undefined
    if (heights !== undefined && !Number.isNaN(heights) && res.mesh.indices.length === 0) {
      const [lo, hi] = [domain.zmin, domain.zmax]
      if (heights < lo || heights > hi) {
        item.info += ` · 値が表示範囲（${lo} 〜 ${hi}）の外なので、見えません`
        return
      }
    }
    // 陽関数の値がどこでも実数にならない（複素数の関数）なら、色分けで描けることを知らせる
    if (!res.mesh.curve && res.mesh.indices.length === 0 && constant === undefined && / = f\(/.test(res.kind) && (item.complexMode ?? 'off') === 'off') {
      // 値は実数だが表示範囲の外（y = 14・y = Σ_{n∈{1,4,9}} n。頂点は範囲の端に寄せた有限の値）なら、範囲の外と知らせる（AB3）
      if (upright && res.mesh.positions.some(Number.isFinite)) {
        if (!shaped) item.info += ' · 値が表示範囲の外なので、見えません'
        return
      }
      // 不等式で切り取った面が空なのは、条件を満たす所が無いから（わけは emptyFigure.ts の文）
      if (res.kind.includes('不等式で切り取り')) return
      // 値がどこでも定義されない（a = 0 の y = 1/a）なら、複素数の案内でなくその理由（#263）
      if (res.undefinedNote) {
        item.info += ` · ${res.undefinedNote}`
        return
      }
      item.info +=
        ' · 値が実数になりません。⚙ の「複素数の色分け」で |f| と偏角の色で描けます。' +
        '値を複素平面の点として描くなら、x, y の代わりに媒介変数 t を使ってください（例: e^{it} → 単位円）'
    }
  }

  function replotAll(delay = 200) {
    items.forEach((it) => schedule(it, delay))
  }

  // ---- 式の一覧の操作 ----

  function addItem() {
    pushItem(draftItem)
    draftItem = newItem('')
  }

  /** 文章だけの行を、一覧の終わりに足して打ち始める */
  async function addNote() {
    const made = newItem('', noteRow(''))
    pushItem(made)
    await tick()
    const row = listEl.querySelector<HTMLElement>(`li[data-item-id="${made.id}"]`)
    scrollJump(row, { block: 'nearest' })
    row?.querySelector('textarea')?.focus()
  }

  async function addAndFocus() {
    const id = draftItem.id
    addItem()
    await tick()
    listEl.querySelector<HTMLElement>(`li[data-item-id="${id}"] :is(math-field, textarea)`)?.focus()
  }

  /** 今打っている行。w を使う式になったら、空間の次元を 1 回だけ自動で上げる（取り消し・次元の欄で下げた後は、ボタンだけ） */
  let typedRow: { id: number; raised: boolean } | null = null
  function raiseFor(item: PlotItem) {
    if (typedRow?.id !== item.id || typedRow.raised) return
    const n = dimsToRaise(item.latex, item.error)
    if (n === null || n <= space.dims) return
    typedRow.raised = true
    setLayout(resizeSpace(space, n))
    showUndoNote(`w を使う式なので、空間を ${n} 次元にしました`)
  }
  function inputItem(item: PlotItem, latex: string) {
    const before = item === draftItem ? '' : item.latex
    if (item === draftItem) {
      if (!latex.trim()) return
      const field = document.activeElement
      addItem()
      // 空のフォルダ見出しをまたいで行が移動しても、入力を続けられるようにする。
      if (field instanceof HTMLElement && field.closest('[data-draft]')) {
        void tick().then(() => {
          if (field.isConnected && document.activeElement === document.body) field.focus()
        })
      }
    }
    if (typedRow?.id !== item.id) typedRow = { id: item.id, raised: false }
    // 打った w = f(x, y, z) は、色で値が読める見せ方で始める（保存した行・サンプルは変えない）
    const first = firstView(before, latex, hiddenNames(), item.hidden)
    if (first) {
      item.hidden = first.hidden
      item.volumeLook = first.look
    }
    setLatex(item, latex)
  }
  // w が複素数の文字（z, w ∈ ℂ の下の w = z²）なら、w は値の軸ではない。値の色で塗る見せ方は断面に戻す（宣言を後から足したときも）
  $effect(() => {
    for (const it of items) {
      if (!it.hidden || !paintsValues(it.hidden.mode) || !solvedFor(it.latex, complexNamesIn(declarations.get(it.id) ?? []))) continue
      untrack(() => {
        it.hidden = undefined
        it.volumeLook = undefined
        schedule(it, 0)
      })
    }
  })
  /** 画面に出していない座標の名前（まだ次元が足りない w・w₂ も） */
  const hiddenNames = () => Array.from({ length: 10 }, (_, k) => k).filter((k) => k >= 3 && !space.axes.includes(k)).map(coordName)

  /** 「＋ 行列」のマス目を開いているか、指しているマス */
  let matrixPicker = $state(false)
  let matrixHover = $state<[number, number] | null>(null)

  /** 行列の定義の行 `A = (…)` を足す（名前は、使っていない大文字の最初のもの）。計画 M6 */
  async function addMatrix(rows: number, cols: number) {
    matrixPicker = false
    matrixHover = null
    const used = new Set(items.map((it) => /^\s*([A-Z])\s*=/.exec(it.latex)?.[1]).filter(Boolean))
    const name = 'ABCDEFGHIJKLMNOPQRSUVWXYZ'.split('').find((c) => !used.has(c)) ?? 'A'
    const item = newItem(`${name}=${blankMatrix(rows, cols)}`, { autofocus: true })
    pushItem(item)
    await tick()
    const added = items.find((it) => it.id === item.id)
    if (added) added.autofocus = false
  }

  /**
   * 式を複製して、すぐ下に置く（式・見た目・範囲・回転・フォルダなど、保存する設定を全部写す）。
   * 色は、元の式と見分けられるように次の色にする
   */
  function duplicateItem(item: PlotItem) {
    // 積分の図は写さない（図のために隠した印・進み具合も要らない）
    const { color: _color, integralAutoHidden: _hidden, integralProgress: _progress, mapCoordRow: _row, inlineRegionsShown: _inline, ...saved } = $state.snapshot(savedItem(item)) as ReturnType<typeof savedItem>
    const copy = newItem(saved.latex, { ...structuredClone(saved), shadow: savedShadow({ ...saved.shadow, open: undefined }), lines: savedLines({ ...saved.lines, open: undefined }), mapCoord: mapOf(item)?.id })
    const k = items.indexOf(item) + 1
    items.splice(k, 0, copy)
    // 数の欄の式（文書 20 の PF2）も写すので、写した行の結果を作る
    if (items[k].fieldExprs) evalItemFieldKeys(items[k], Object.keys(items[k].fieldExprs))
    if (copy.note === undefined) schedule(items[k], 0)
  }

  /** エンター: その式のすぐ下で入力を始める */
  async function insertAfter(item: PlotItem) {
    const lastRow = rows.at(-2)
    if (!item.folder && lastRow?.kind === 'item' && lastRow.item === item) {
      listEl.querySelector<HTMLElement>('[data-draft] :is(math-field, textarea)')?.focus()
      return
    }
    const k = items.indexOf(item) + 1
    items.splice(k, 0, newItem('', { autofocus: true, folder: item.folder }))
    await tick()
    items[k].autofocus = false // 入力欄が作られて入力が始まったら、もう要らない
  }

  // ---- 並べ替え（#271。左端のつまみを上下にドラッグ・Alt+↑↓・▤ の「上へ」「下へ」）----
  // 式 1 本か、フォルダの見出しのつまみならフォルダの中身ごと動かす。並べ方の決まりは lib/reorder.ts。
  // ドラッグは、始めたときの並びから動かすものを抜いた残り（rest）のどこに入れるかで毎回並べ直す（元の位置へ戻せば元どおり）。
  // 一覧の上端・下端の近く（48 px）では一覧を自動でスクロールする（スマートフォンで画面の外へ運べるように）

  let listEl: HTMLElement
  let panelBodyEl: HTMLElement

  /**
   * プログラムで一覧を跳ばす（scrollIntoView）。跳ぶ前と、滑らかに流すときは流し終えたときにも、
   * 配置が動いたことをタップの守り（ML3）に知らせる（流れて指の下に来たボタンを押さないように）
   */
  function scrollJump(el: Element | null | undefined, opts: ScrollIntoViewOptions) {
    if (!el) return
    noteLayoutShift()
    if (opts.behavior === 'smooth' && panelBodyEl) {
      const body = panelBodyEl
      body.addEventListener('scrollend', noteLayoutShift, { once: true })
      // 流れなかったとき（もう見えている）に、あとの利用者のスクロールで知らせないよう外す
      setTimeout(() => body.removeEventListener('scrollend', noteLayoutShift), 1500)
    }
    el.scrollIntoView(opts)
  }
  let dragId = $state<number | null>(null)
  /** フォルダごとドラッグしているフォルダの番号 */
  let dragFolderId = $state<number | null>(null)
  /** ドラッグの様子: 動かすもの・残りの並び・指と上端のずれ・最後の指の高さ */
  let reorder: {
    pointer: number
    item?: PlotItem
    folder?: number
    /** 動かすフォルダの中身（フォルダのとき） */
    block: PlotItem[]
    rest: PlotItem[]
    /** 式の元のフォルダ */
    origFolder?: number
    grab: number
    y: number
    scroll: number
    /** 押した高さと、もう動かし始めたか（DRAG_SLOP より動くまでは何もしない） */
    from: number
    moving: boolean
    /** 始める前の並び（取り消し・「移動を戻す」） */
    before: Order
  } | null = null

  /** 動かすものの今の上端・下端（画面の座標）。見つからなければ null */
  function dragRect(): { top: number; bottom: number } | null {
    if (!reorder) return null
    const head = reorder.item
      ? listEl.querySelector<HTMLElement>(`li[data-item-id="${reorder.item.id}"]`)
      : listEl.querySelector<HTMLElement>(`li[data-folder-id="${reorder.folder}"]`)
    if (!head) return null
    const top = head.getBoundingClientRect().top
    let bottom = head.getBoundingClientRect().bottom
    for (const it of reorder.block) {
      const li = listEl.querySelector<HTMLElement>(`li[data-item-id="${it.id}"]`)
      if (li) bottom = Math.max(bottom, li.getBoundingClientRect().bottom)
    }
    return { top, bottom }
  }

  /** 動かすもの以外の行の位置と、その前・後ろに入れるときの残りの並びの位置 */
  function dropRows(): DropRow[] {
    if (!reorder) return []
    const rest = reorder.rest
    const out: DropRow[] = []
    for (const li of listEl.querySelectorAll<HTMLElement>('li[data-item-id], li[data-folder-id]')) {
      const r = li.getBoundingClientRect()
      if (li.dataset.itemId !== undefined) {
        const k = rest.findIndex((it) => it.id === Number(li.dataset.itemId))
        if (k >= 0) out.push({ top: r.top, bottom: r.bottom, before: k, after: k + 1 })
      } else {
        const fid = Number(li.dataset.folderId)
        if (fid === reorder.folder) continue
        const span = folderSpan(rest, fid)
        if (!span) continue // 空のフォルダ（一覧の最後）は入れる先にしない
        const f = folders.find((f) => f.id === fid)
        // 開いたフォルダの見出しの後ろ = 最初の式の前。折りたたんだフォルダは中身ごと
        out.push({ top: r.top, bottom: r.bottom, before: span[0], after: f?.collapsed ? span[1] : span[0] })
      }
    }
    return out
  }

  /** 残りの並びの位置 p に入れた並びにする（変わらなければ何もしない） */
  function applyDrop(p: number) {
    if (!reorder) return
    const aux = items.filter(isAux)
    let list: PlotItem[]
    let folder: number | undefined
    if (reorder.item) {
      const r = placeItem(reorder.rest, reorder.item, p, reorder.origFolder)
      list = r.list
      folder = r.folder
    } else list = placeBlock(reorder.rest, reorder.block, p)
    const main = items.filter((it) => !isAux(it))
    const same = list.length === main.length && list.every((it, k) => it === main[k])
    if (reorder.item && reorder.item.folder !== folder) reorder.item.folder = folder
    if (!same) {
      items = [...list, ...aux]
      noteLayoutShift() // 行が入れ替わった（タップの守り）
    }
  }

  /** 指の高さ y で、入れる位置を決め直す */
  function dragTo(y: number) {
    if (!reorder) return
    reorder.y = y
    const now = dragRect()
    if (!now) return
    const top = y - reorder.grab
    const p = dropPosition(dropRows(), top, top + (now.bottom - now.top), now.top, reorder.rest.length)
    applyDrop(p)
  }

  /** ドラッグ中の自動のスクロール（一覧の上端・下端の 48 px の中。近いほど速く） */
  function autoScroll() {
    if (!reorder) return
    const box = panelBodyEl.getBoundingClientRect()
    const edge = 48
    const up = reorder.y - box.top
    const down = box.bottom - reorder.y
    const speed = (d: number) => Math.ceil(((edge - Math.max(0, d)) / edge) * 18)
    // 一覧の端が見えたら止める（下のサンプルの欄まで流さない）
    const list = listEl.getBoundingClientRect()
    let dy = 0
    if (up < edge && list.top < box.top) dy = -Math.min(speed(up), box.top - list.top)
    else if (down < edge && list.bottom > box.bottom) dy = Math.min(speed(down), list.bottom - box.bottom)
    if (dy !== 0) {
      const before = panelBodyEl.scrollTop
      panelBodyEl.scrollTop += dy
      if (panelBodyEl.scrollTop !== before) dragTo(reorder.y)
    }
    reorder.scroll = requestAnimationFrame(autoScroll)
  }

  function startDrag(e: PointerEvent, d: { item?: PlotItem; folder?: number }) {
    endDrag()
    const main = items.filter((it) => !isAux(it))
    let block: PlotItem[] = []
    let rest: PlotItem[]
    if (d.item) rest = main.filter((it) => it !== d.item)
    else {
      const span = folderSpan(main, d.folder!)
      if (!span) return // 空のフォルダは動かさない
      block = main.slice(span[0], span[1])
      rest = [...main.slice(0, span[0]), ...main.slice(span[1])]
    }
    reorder = { pointer: e.pointerId, ...d, block, rest, origFolder: d.item?.folder, grab: 0, y: e.clientY, scroll: 0, from: e.clientY, moving: false, before: orderOf(main) }
    const now = dragRect()
    reorder.grab = now ? e.clientY - now.top : 0
    // 指・マウスの動きは window で受ける: 並べ直しで行の要素が動くと、つまみのポインターのキャプチャが外れる
    // （指では、その後の動きがつまみに届かず、1 行動いたところで止まっていた）
    window.addEventListener('pointermove', onReorderMove)
    window.addEventListener('pointerup', onReorderEnd)
    window.addEventListener('pointercancel', onReorderCancel)
    window.addEventListener('keydown', onReorderKey, true)
  }

  function onReorderMove(e: PointerEvent) {
    if (!reorder || e.pointerId !== reorder.pointer) return
    if (!reorder.moving) {
      if (Math.abs(e.clientY - reorder.from) < DRAG_SLOP) return // 押しただけ・指の震え
      reorder.moving = true
      dragId = reorder.item?.id ?? null
      dragFolderId = reorder.folder ?? null
      reorder.scroll = requestAnimationFrame(autoScroll)
    }
    dragTo(e.clientY)
  }

  function onReorderEnd(e: PointerEvent) {
    if (reorder && e.pointerId === reorder.pointer) endDrag()
  }

  /** ドラッグの取り消し（Esc・指の動きを画面のスクロールなどに取られたとき）: 始める前の並びに戻す */
  function onReorderCancel(e?: PointerEvent) {
    if (!reorder || (e && e.pointerId !== reorder.pointer)) return
    putOrder(reorder.before)
    endDrag()
  }

  function onReorderKey(e: KeyboardEvent) {
    if (e.key !== 'Escape' || !reorder) return
    e.preventDefault()
    e.stopPropagation()
    onReorderCancel()
  }

  /** 覚えた並びに戻す */
  function putOrder(before: Order) {
    const list = restoreOrder(items.filter((it) => !isAux(it)), before, (fid) => folders.some((f) => f.id === fid))
    items = [...list, ...items.filter(isAux)]
    noteLayoutShift()
  }

  function endDrag() {
    if (reorder) {
      cancelAnimationFrame(reorder.scroll)
      noteLayoutShift() // 落とした行が収まる（タップの守り）
    }
    reorder = null
    dragId = null
    dragFolderId = null
    window.removeEventListener('pointermove', onReorderMove)
    window.removeEventListener('pointerup', onReorderEnd)
    window.removeEventListener('pointercancel', onReorderCancel)
    window.removeEventListener('keydown', onReorderKey, true)
  }

  /** つまみを押したとき（動き・離したときは window で受ける。startDrag） */
  function dragItem(item: PlotItem, phase: 'start' | 'move' | 'end', e: PointerEvent) {
    if (phase === 'start') startDrag(e, { item })
  }

  function dragFolder(folder: Folder, phase: 'start' | 'move' | 'end', e: PointerEvent) {
    if (phase === 'start') startDrag(e, { folder: folder.id })
  }

  /**
   * 式・フォルダを 1 つ上・下へ（Alt+↑↓・▤ の「上へ」「下へ」）。押した行が画面の同じ高さに残るよう、一覧のスクロールを合わせる
   * （続けて押せるように）
   */
  async function stepRow(target: { item: PlotItem } | { folder: Folder }, dir: -1 | 1) {
    const main = items.filter((it) => !isAux(it))
    const list = 'item' in target ? stepItem(main, target.item, dir, (fid) => !!folders.find((f) => f.id === fid)?.collapsed) : stepFolder(main, target.folder.id, dir)
    if (!list) return
    const sel = 'item' in target ? `li[data-item-id="${target.item.id}"]` : `li[data-folder-id="${target.folder.id}"]`
    const before = listEl.querySelector<HTMLElement>(sel)?.getBoundingClientRect().top
    // 行の要素を動かすと焦点が外れるので、焦点のあった所（つまみ・▤ の上へ下へ）に戻す（Alt+↑↓ を続けて押せるように）
    const focused = document.activeElement instanceof HTMLElement && listEl.contains(document.activeElement) ? document.activeElement : null
    items = [...list, ...items.filter(isAux)]
    await tick()
    const after = listEl.querySelector<HTMLElement>(sel)?.getBoundingClientRect().top
    if (before !== undefined && after !== undefined) panelBodyEl.scrollTop += after - before
    if (focused && focused.isConnected && document.activeElement !== focused) focused.focus({ preventScroll: true })
  }

  // ---- フォルダ（式をまとめて折りたたむ）----

  let folders = $state<Folder[]>([])
  let nextFolderId = 1

  /** 一覧の1行: フォルダの見出し、式、または末尾の入力欄 */
  type Row =
    | { kind: 'folder'; folder: Folder; members: PlotItem[] }
    | { kind: 'item' | 'draft'; item: PlotItem; index: number }

  /**
   * 一覧に並べる行。フォルダの見出しは、そのフォルダの最初の式の前に出す。
   * 折りたたんだフォルダの式は出さない（グラフには描く）。空のフォルダは最後に出す
   */
  const rows = $derived.by(() => {
    const out: Row[] = []
    const seen = new Set<number>()
    items.forEach((item, index) => {
      if (isAux(item)) return // 積分の範囲・積分を描くための行は、一覧に出さない
      const f = item.folder ? folders.find((f) => f.id === item.folder) : undefined
      if (f && !seen.has(f.id)) {
        seen.add(f.id)
        out.push({ kind: 'folder', folder: f, members: items.filter((it) => it.folder === f.id) })
      }
      // 畳んでも、フォルダの頭のメモは残す（フォルダの説明として読めるように）
      const about = item.note !== undefined && !!f && items.find((it) => it.folder === f.id) === item
      if (!f || !f.collapsed || about) out.push({ kind: 'item', item, index })
    })
    for (const f of folders) if (!seen.has(f.id)) out.push({ kind: 'folder', folder: f, members: [] })
    const firstAux = items.findIndex(isAux)
    out.push({ kind: 'draft', item: draftItem, index: firstAux < 0 ? items.length : firstAux })
    return out
  })

  function addFolder(name = `フォルダ ${folders.length + 1}`, collapsed = false): Folder {
    folders.push({ id: nextFolderId++, name, collapsed })
    return folders[folders.length - 1]
  }

  /** 同じフォルダの式が続けて並ぶようにする（保存データを読み込んだとき）。無いフォルダの番号は消す */
  function normalizeFolders() {
    const ids = new Set(folders.map((f) => f.id))
    for (const it of items) if (it.folder && !ids.has(it.folder)) it.folder = undefined
    const out: PlotItem[] = []
    const done = new Set<number>()
    for (const it of items) {
      if (!it.folder) out.push(it)
      else if (!done.has(it.folder)) {
        done.add(it.folder)
        out.push(...items.filter((x) => x.folder === it.folder))
      }
    }
    items = out
  }

  /** 式をフォルダ fid に入れる（0 なら外に出す、'new' なら新しいフォルダを作って入れる） */
  function setItemFolder(item: PlotItem, fid: number | 'new') {
    const target = fid === 'new' ? addFolder().id : fid
    if ((item.folder ?? 0) === target) return
    const old = item.folder
    let k = items.indexOf(item)
    items.splice(k, 1)
    // 入れ先のフォルダの最後の式の後ろへ。入れ先が空（または外に出す）なら、元のフォルダの最後の式の後ろへ
    const lastOf = (f: number | undefined) => (f ? items.findLastIndex((it) => it.folder === f) : -1)
    const after = lastOf(target) >= 0 ? lastOf(target) : lastOf(old)
    if (after >= 0) k = after + 1
    items.splice(k, 0, item)
    items[k].folder = target || undefined
  }

  /** フォルダを消す。withItems なら中の式も消す。そうでなければ式は残す（フォルダの解除） */
  function removeFolder(folder: Folder, withItems: boolean) {
    const members = items.filter((it) => it.folder === folder.id)
    if (withItems) {
      if (members.length > 0 && !confirm(`フォルダ「${folder.name}」と、中の ${members.length} 個の式を削除します。よろしいですか？`)) return
      for (const it of members) removeItem(it)
    } else {
      for (const it of members) it.folder = undefined
    }
    folders.splice(folders.indexOf(folder), 1)
  }

  /** フォルダの中の式をまとめて表示・非表示にする（1つでも表示中なら、全部を非表示にする） */
  function toggleFolderVisible(members: PlotItem[]) {
    const plots = members.filter((it) => !it.param && it.note === undefined)
    const show = !plots.some((it) => it.visible)
    for (const it of plots) {
      // まとめて押したのも自分で選んだ表示・非表示なので、積分の図を消しても戻さない（行の ● と同じ）。
      // 積分の図のために非表示にしていた式は、すでに非表示で押し直されないが、これも「非表示のまま」にする
      hiddenForIntegral.delete(it.id)
      if (it.visible !== show) toggle(it)
    }
  }

  /** 行の ×（「元に戻す」で戻る。undoStep） */
  function deleteRow(item: PlotItem) {
    flushUndo()
    if (pickedId === item.id) clearPick()
    playingParams = playingParams.filter(id => id !== item.id)
    removeItem(item)
    touchUndo()
    commitUndo() // 待たずに「削除を戻す」を出す
  }

  function removeItem(item: PlotItem) {
    if (!items.includes(item)) return // すでに消してある（範囲を描く行は、使う式が消えると一緒に消える）
    viewerFor(item.id)?.removePlot(item.id)
    releaseItemCaches(item.id)
    placed.delete(item.id)
    if (handleSigs.delete(item.id)) handlesRev++
    lastBreakdown.delete(item.id)
    reusable.delete(item.id)
    upgrading.delete(item.id)
    upgradeMissed.delete(item.id)
    lastScale.delete(item.id)
    fineNext.delete(item.id)
    delete playing[-item.id]
    if (trailGroups.includes(-item.id)) trailGroups = trailGroups.filter((id) => id !== -item.id)
    items.splice(items.indexOf(item), 1)
    poiBase.delete(item.id)
    drawnPoints.delete(item.id)
    dropInsetShape(item.id)
    dropVolume(item.id)
    volumeKeys.delete(item.id)
    meshPaint.delete(item.id)
    volumeHold.delete(item.id)
    sliceStale.delete(item.id)
    insetVertical.delete(item.id)
    partnersChanged()
    if (item.param) paramsChanged([item.param.name])
    if (item.def) defsChanged([item.def])
    noteCompanion(item, null)
    if (!isAux(item)) recheckCoordConstants()
    lastDefSource.delete(item.id)
    fractalDefsChanged()
    // 積分の図を消したら、図を出すときに非表示にした元の式（積分だけの式）を表示に戻す
    if (item.integralOf !== undefined && item.integralRole === undefined) {
      const source = items.find((it) => it.id === item.integralOf)
      // 図を出すときに非表示にした式だけを表示に戻す（もとから非表示だった式は、非表示のまま）
      if (source && hiddenForIntegral.has(source.id) && !source.visible) toggle(source)
      if (source) hiddenForIntegral.delete(source.id)
      // 添えて描いていた矢印・点も消す（元の式がもう一覧から消えていても、番号で探す）
      for (const x of items.filter((it) => it.integralOf === item.integralOf && it.integralRole !== undefined)) removeItem(x)
      playingIntegral = playingIntegral.filter((x) => x !== item.integralOf)
    }
    if (!isAux(item)) {
      pruneRegionItems()
      // この式の積分を描いていたら、図と、添えて描いていた矢印・点を全部消す
      for (const x of items.filter((it) => it.integralOf === item.id)) removeItem(x)
    }
    // 念のため: 元の式が無くなった積分の図・矢印・点が残っていれば消す（どの道で消えても、グラフに残さない）
    for (const x of items.filter((it) => it.integralOf !== undefined && !items.some((s) => s.id === it.integralOf))) {
      removeItem(x)
    }
  }

  /**
   * 「a のスライダーを追加」: その式のすぐ上に a = 1 の行を足す。
   * 条件の行の範囲（range。a \in [0, 2] なら 0 〜 2、n \in \mathbb{N} なら 1 から刻み 1。Q2）があれば、その範囲のスライダーにする。
   * as が 'slider' なら、a(x^2-y^2) の形でも、関数の定義でなくスライダーにする（addButtons）
   */
  function addSlider(item: PlotItem, name: string, range?: RangeSlider, as?: 'slider') {
    const k = items.indexOf(item)
    // f(…) の形で使われていれば、スライダーではなく関数の定義 f(x) = x を足す
    const line = !range && as !== 'slider' && calledAsFunction(item.latex, name) ? `${latexName(name)}\\left(x\\right)=x` : `${latexName(name)}=${range ? plainNumber(range.value) : 1}`
    // 足した行には印（added）を付ける: r = 1 のような座標の名前の行でも、座標系の自動の判定に使わずパラメータにする（文書 21 の D14）
    const slider = { ...(range ? { min: range.min, max: range.max, complex: false, stack: false, ...(range.step ? { step: range.step, stepExpr: String(range.step) } : {}) } : { min: -10, max: 10, complex: false, stack: false }), added: true }
    items.splice(k, 0, newItem(line, { folder: item.folder, slider }))
    schedule(items[k], 0) // items[k] は Svelte の状態に入ったもの（元のオブジェクトではない）
  }

  /** 多変数の極限の行の［＋ 傾きが動く直線］: 傾きのスライダーを上に足し、その直線を経路に加える */
  function addSlopePath(item: PlotItem) {
    if (!item.multiLimit) return
    const taken = new Set(items.flatMap((it) => defNameOf(it) ?? it.param?.name ?? []))
    const { name, latex } = slopePath(item.multiLimit, taken)
    noteLayoutShift()
    addSlider(item, name, { name, value: 0.5, min: -3, max: 3 }, 'slider')
    setView(item, putPaths([...pathsOf(item.view), latex], latexToText).patch)
  }

  /** 決めていない文字を座標にする宣言（asCoordinates.ts）。同じメモのまとまりの、見えている行だけで考える */
  function axesFor(item: PlotItem) {
    const rows = items.filter((it) => it === item || (!it.param && !isAux(it) && !!it.error))
    const found = asCoordinates(rows.map((it) => ({ latex: it.latex, missing: missingParams(it.error, (first) => (it.missing?.[0] === first ? it.missing : [first])) })), rows.indexOf(item))
    return found && { ...found, above: rows[found.first] }
  }

  /** 「u, v を座標にする」: 宣言の行を上に足し、式の空間をその次元にする */
  function declareAxes(item: PlotItem) {
    const complex = item.error ? null : asComplexCoordinates(item.info)
    const found = complex ? { ...complex, above: item } : axesFor(item)
    if (!found) return
    const k = items.indexOf(found.above)
    items.splice(k, 0, newItem(found.latex, { folder: found.above.folder }))
    schedule(items[k], 0)
    if (flat) setFlat(false)
    if (found.dims > space.dims) setLayout(resizeSpace(space, found.dims))
  }

  /** 宣言の行 (x, y, z, u, v) ∈ ℝ⁵ を使う等式の行を、1 つの連立にまとめる行（rowSystem.ts）。宣言の行でないか、2 つ無ければ null */
  function systemOf(item: PlotItem) {
    if (item.param || isAux(item) || !/\\in(?![a-zA-Z])/.test(item.latex)) return null
    const uses = items.flatMap((it, k) => (!it.param && !isAux(it) && Object.values(declared.bound.get(it.id) ?? {}).some((b) => typeof b !== 'string' && b.row === item.id) ? [k] : []))
    return uses.length < 2 ? null : rowSystem(items.map((it) => it.latex), uses)
  }

  /** 「N つの等式の共通部分を描く」: まとめた行を、最後の等式のすぐ下に足す。もう一度押せば消す */
  function toggleSystem(item: PlotItem) {
    const found = systemOf(item)
    if (!found) return
    if (found.at >= 0) return removeItem(items[found.at])
    const last = Math.max(...found.of)
    items.splice(last + 1, 0, newItem(found.latex, { folder: items[last].folder }))
    schedule(items[last + 1], 0)
  }

  /** 名前の範囲だけの行 0 \le t \le 2\pi の、名前ごとの条件（宣言した座標の範囲になる候補。lib/declarations.ts） */
  function declaredSpans(item: PlotItem): { name: string; text: string }[] | undefined {
    if (item.param || isAux(item) || !/[<>]|\\(?:le|ge|lt|gt|in)(?![A-Za-z])/.test(item.latex)) return undefined
    const conds = parsedConditions(item.latex)
    const ranges = conds ? conditionRanges(conds) : []
    // 条件が、名前 1 つと両端だけの並び（端に別の範囲の名前が入る 0 ≤ s ≤ t は除く）
    if (ranges.length === 0 || conds!.length !== ranges.length || ranges.some((r) => r.integer || (r.lo === undefined && r.hi === undefined))) return undefined
    const out: { name: string; text: string }[] = []
    for (const r of ranges) {
      const name = latexName(r.name)
      const latex = `${r.lo === undefined ? '' : `${r.lo}${r.loOpen ? '<' : '\\le '}`}${name}${r.hi === undefined ? '' : `${r.hiOpen ? '<' : '\\le '}${r.hi}`}`
      const text = engineTextOf(latex, item.view)
      const own = engineTextOf(name, item.view)
      if (text === null || own === null) return undefined
      out.push({ name: own, text })
    }
    return out
  }

  /** 条件の行で、名前のスライダーがまだ無ければ、範囲つきで足すスライダー（Q2）。スライダーの行の計算待ちなら 'wait' */
  function missingRangeSliders(item: PlotItem): RangeSlider[] | 'wait' | null {
    if (item.param || isAux(item)) return null
    // 部分群の行 H≤G（views/givenRows.ts）
    if (isSubgroupRow(engineTextOf(item.latex, item.view))) return null
    const conds = parsedConditions(item.latex)
    if (!conds) return null
    const params = currentParams()
    const missing = conditionRanges(conds).filter((r) => !(r.name in params))
    if (missing.length === 0) return null
    // 座標系の座標の名前（極座標の r < 2・0 \le \theta \le \pi）は、領域の式なので今までどおり描く
    if (coordOf(item) || mapOf(item) || autoCoordOf(item)) return null
    // まだ計算の終わっていないスライダーの行（サンプル・開き直した直後）を待つ
    if (missing.some((r) => items.some((it) => it !== item && awaitsParam(it, r.name)))) return 'wait'
    // 決めていない名前 1 つの c \in [0, 1] は、「1 つ選ぶ」行（文書 28 の D2。式の下のボタンで、スライダーにもできる）
    const text = /\\in(?![A-Za-z])/.test(item.latex) ? engineTextOf(item.latex, item.view) : null
    if (text?.includes('∈') && viewDefinitionName(text) !== null) return null
    const defs = currentDefinitions(item)
    const retry = () => schedule(item, 0)
    const absent: typeof missing = []
    for (const r of missing) {
      const v = evalValue(latexName(r.name), params, retry, defs)
      if (v === null) return 'wait'
      if (!('value' in v)) absent.push(r) // 定義した定数の名前は除く
    }
    if (absent.length === 0) return null
    // 名前に値を入れれば、条件のどの式も計算できること（座標・ほかの未定義の名前を使う行は、領域の式などなので、今までどおり描く）
    const trial = { ...params, ...Object.fromEntries(absent.map((r) => [r.name, { re: 1, im: 0, complex: false }])) }
    for (const c of conds) {
      for (const p of c.parts) {
        const v = evalValue(p, trial, retry, defs)
        if (v === null) return 'wait'
        if ('error' in v && /変数 '.+?' は/.test(v.error)) return null
      }
    }
    const end = (s?: string) => {
      if (s === undefined) return undefined
      const v = evalValue(s, params, retry, defs)
      return v && 'value' in v ? v.value : undefined
    }
    return absent.map((r) => rangeSlider(r.name, end(r.lo), end(r.hi), r.loOpen, r.hiOpen, r.integer))
  }

  /** 1 行に 2 つ以上の定義を書いた行を、1 行に 1 つの定義の行に分ける（「N 行に分ける」。Q1）。最初の定義はその行に残す */
  /**
   * 臨界点の案内の候補（文書 3 の F7 の 3）を初項の行に入れる。初項の行（z_0 = … のスライダー・座標を使う初項の行）が無ければ、
   * 脱出時間の行の前に足す
   */
  function setCriticalStart(item: PlotItem, latex: string) {
    const h = item.criticalHint
    if (!h) return
    const name = latexName(h.name)
    const esc = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const head = new RegExp(`^\\s*${esc(name)}_(?:\\{\\s*${h.first}\\s*\\}|${h.first})\\s*=`)
    const sub = h.first >= 0 && h.first < 10 ? String(h.first) : `{${h.first}}`
    const line = `${name}_${sub}=${latex}`
    const row = items.find((it) => it !== item && head.test(it.latex))
    if (row) {
      setLatex(row, line)
      // スライダーの行（z_0 = 1）を座標の式にしたら、スライダーを先に外す（残ると、座標を使う初項より z₀ のスライダーが先に効き、陰関数の行と読まれる）
      dropParam(row)
      return
    }
    const k = items.indexOf(item)
    items.splice(k, 0, typedItem(line, { folder: item.folder }))
    schedule(items[k], 0)
  }

  /**
   * 「…」の略記の行を、計算エンジンが読んだ明示の形（Σ・Π・漸化式。文書 19 の D7・D6）に書き直す。漸化式は定義の行を前に足す。
   * 戻すのは今の取り消し
   */
  function rewriteEllipsis(item: PlotItem, rewritten: string) {
    const w = rewriteRow(item.latex, rewritten)
    if (!w) return
    const k = items.indexOf(item)
    w.before.forEach((line, j) => {
      items.splice(k + j, 0, typedItem(line, { folder: item.folder }))
      schedule(items[k + j], 0)
    })
    setLatex(item, w.row)
  }

  /** 2 つ以上の式を貼り付けた行の下に、2 つ目からの式を 1 行ずつ足す（lib/latexRows.ts） */
  function addPastedRows(item: PlotItem, rows: string[]) {
    // 末尾の入力欄に貼ったときは、貼った式がもう一覧の行になっている
    const at = items.findIndex((it) => it.id === item.id)
    const k = at < 0 ? items.length : at + 1
    rows.forEach((line, j) => {
      items.splice(k + j, 0, typedItem(line, { folder: item.folder }))
      schedule(items[k + j], 0)
    })
  }

  function splitRow(item: PlotItem) {
    const split = splitDefinitions(item.latex)
    if (!split) return
    const k = items.indexOf(item)
    setLatex(item, split.lines[0])
    split.lines.slice(1).forEach((line, j) => {
      items.splice(k + 1 + j, 0, typedItem(line, { folder: item.folder }))
      schedule(items[k + 1 + j], 0)
    })
  }

  /** 条件の部分 part（LaTeX）が、パラメータ name そのものか */
  const partIsName = (part: string, name: string) => latexNameOf(part) === name

  /** 整数だけの条件（n \in \mathbb{N}・n \in \mathbb{Z}。Q2）で、いま成り立っているものが name を整数に止めているか */
  function integerOnly(name: string, holding: { conds: ParamCondition[] }[]): boolean {
    return holding.some((h) => h.conds.some((c) => c.integer !== undefined && partIsName(c.parts[c.integer], name)))
  }

  /** スライダー・複素平面でパラメータの値を変えたとき */
  // ---- スライダーの値の条件（ab > 1 のような、パラメータだけの不等式の行）----
  //
  // 不等式だけで、値が数になる（座標を使わない）行は、図形を描かずに「条件」にする。
  // スライダーを動かして、いま成り立っている条件が成り立たなくなる値にしようとしたら、境目の手前で止める
  // （前の値と新しい値の間を二分法で詰める。どんな不等式でも使える）。非表示にした条件の行は使わない

  /** 式（LaTeX）→ 条件の並び（不等式だけの行でなければ null） */
  const conditionCache = new Map<string, ParamCondition[] | null>()
  function parsedConditions(latex: string): ParamCondition[] | null {
    if (!conditionCache.has(latex)) {
      if (conditionCache.size > 500) conditionCache.clear()
      conditionCache.set(latex, paramConditions(latex))
    }
    return conditionCache.get(latex)!
  }

  /**
   * 条件の並びの成り立ち（params の値で）。true / false。計算エンジンの準備中なら null、
   * 値が計算できない（座標を使う・0 で割る・√ の中が負など）なら 'error'（#192: 準備中と、定義されない値を分ける）
   */
  function conditionValue(
    conds: ParamCondition[],
    params: Record<string, ParamValue>,
    item?: PlotItem,
    onReady: () => void = () => {},
    /** 定義の行（同じ条件を何度も計算するときは、先に作って渡す） */
    defs = item ? currentDefinitions(item) : '',
    /** 渡せば、値に使ったパラメータの名前を足す（条件の行か主張の行かを決める。文書 23 の ST2・D20） */
    used?: string[],
  ): boolean | null | 'error' {
    let all = true
    for (const c of conds) {
      const vals: number[] = []
      for (const part of c.parts) {
        const v = evalValue(part, params, onReady, defs)
        if (v === null) return null
        if (!('value' in v)) return 'error'
        if (used) for (const n of lastUsedParams()) if (!used.includes(n)) used.push(n)
        vals.push(v.value)
      }
      if (!conditionHolds(c.rels, vals)) all = false
      // 整数だけの条件（n \in \mathbb{N}。Q2）
      if (c.integer !== undefined && !(Math.abs(vals[c.integer] - Math.round(vals[c.integer])) < 1e-9)) all = false
    }
    return all
  }

  /** 条件の値で、その値に動かしてよいか（成り立つか、準備中） */
  const conditionAllows = (v: boolean | null | 'error') => v === true || v === null

  /** 条件の行か（不等式だけで、今のパラメータで値が計算でき、パラメータを 1 つ以上使う） */
  function isCondition(item: PlotItem): boolean {
    if (item.param || isAux(item)) return false
    const conds = parsedConditions(item.latex)
    // 計算エンジンの準備がまだなら、準備ができてから読み直す
    if (conds === null) return false
    const used: string[] = []
    const v = conditionValue(conds, currentParams(), item, () => schedule(item, 0), undefined, used)
    // パラメータを 1 つも使わない不等式（1/3 ≤ 1/2・∫₀¹ x² dx ≤ 1）は、スライダーの値の条件でなく主張の行
    // （計算エンジンが「成り立つ（真）」「成り立たない（偽）」を出す。文書 23 の ST2・D20）
    return (v === true || v === false) && used.length > 0
  }

  /** 使う条件の行（表示中のもの）と、その条件 */
  function activeConditions(): { item: PlotItem; conds: ParamCondition[] }[] {
    // 書き換えている途中で条件として読めない行（a < まで消した所）は、読み直されるまで使わない（#201）
    return items.flatMap((it) => {
      const conds = it.visible && it.condition ? parsedConditions(it.latex) : null
      return conds ? [{ item: it, conds }] : []
    })
  }

  /**
   * パラメータ item を値 re にしたいとき、条件で止めた値。いま成り立っている条件だけを守る
   * （いま成り立っていない条件は、動かすのを止めない。止めると動かせなくなる）
   */
  function constrained(item: PlotItem, re: number): { value: number; clamped: boolean } {
    const name = item.param?.name
    const free = { value: re, clamped: false }
    if (!name || item.slider.complex) return free
    const conds = activeConditions()
    if (conds.length === 0) return free
    const base = currentParams()
    const at = (v: number) => ({ ...base, [name]: { re: v, im: 0, complex: false } })
    const holding = conds.filter((c) => conditionValue(c.conds, base, c.item) === true)
    if (holding.length === 0) return free
    // 成り立たない値と、条件の値が計算できない値（0 で割るなど）へは動かさない。準備中（null）は止めない
    const defs = holding.map((c) => currentDefinitions(c.item))
    const ok = (v: number) => holding.every((c, j) => conditionAllows(conditionValue(c.conds, at(v), c.item, undefined, defs[j])))
    // 整数だけの条件（n \in \mathbb{N}。Q2）: 近い整数にして、成り立たなければ前の値の側へ 1 つずつ戻す（二分法は使えない）
    if (integerOnly(name, holding)) {
      const target = Math.round(re)
      const prev = item.param!.re
      if (ok(target)) return { value: target, clamped: target !== re }
      const dir = Math.sign(prev - target)
      for (let v = target + dir, n = 0; dir !== 0 && n < 10000 && (dir > 0 ? v < prev : v > prev); v += dir, n++) {
        if (ok(v)) return { value: v, clamped: true }
      }
      return { value: prev, clamped: true }
    }
    if (ok(re)) return free
    // 前の値（成り立つ）と新しい値の間を詰める
    let good = item.param!.re
    let bad = re
    if (!ok(good)) return free
    for (let k = 0; k < 50; k++) {
      const mid = (good + bad) / 2
      if (ok(mid)) good = mid
      else bad = mid
    }
    // 刻みにそろえる（そろえて成り立たなくなるなら、前の値の側の刻みにする）
    const snapped = snapToStep(good, item.slider)
    if (snapped !== good && ok(snapped)) return { value: snapped, clamped: true }
    const step = sliderStep(item.slider)
    const toward = snapped + Math.sign(item.param!.re - snapped) * step
    if (snapped !== good && ok(toward)) return { value: toward, clamped: true }
    // 刻みが自動なら、書いたときに成り立つ、いちばん短い桁数の値にする（丸めて 1 になると a < 1 が成り立たない）
    for (let d = 2; d <= 12; d++) {
      const f = 10 ** d
      const t = (good > bad ? Math.ceil(good * f) : Math.floor(good * f)) / f
      if (ok(t)) return { value: t, clamped: true }
    }
    return { value: good, clamped: true }
  }

  /** 条件の行の説明（成り立っているか）を今の値で更新する */
  function refreshConditions() {
    const ps = currentParams()
    for (const it of items) {
      if (!it.condition) continue
      const conds = parsedConditions(it.latex)
      if (!conds) continue
      const v = conditionValue(conds, ps, it)
      // ∈ で書いた条件（a \in [0, 2]・n \in \mathbb{N}。Q2）は「範囲」「範囲の整数」と書く
      const holds = conds.some((c) => c.integer !== undefined) ? 'この範囲の整数' : /\\in(?![A-Za-z])/.test(it.latex) ? 'この範囲' : 'この不等式が成り立つ範囲'
      it.kind = v === 'error' ? '条件（今の値では計算できません。動かしても止めません）' : v === false ? '条件（今の値では成り立っていません。動かしても止めません）' : `条件（スライダーの値を、${holds}に制限）`
      it.info = it.kind
    }
  }

  /**
   * allowedMask の覚え（パラメータの行ごと）。画面の paramAllowed から、パラメータが変わるたびに（▶ の間は毎コマ）全部のスライダーの分が呼ばれる。
   * 自分の値は 48 点で置き換えるので、自分以外の値・範囲・条件・定義が同じなら作り直さない（ワイエルシュトラウス関数の a の ▶ で、
   * 条件の式の計算（1 回ごとに計算エンジンが式を読み直す）が 5 秒に約 1 秒あった）
   */
  const maskMemo = new Map<number, { key: string; mask: boolean[] }>()

  /** パラメータの行ごとの、スライダーの範囲の点（48 等分）でその値にできるか（条件の行が無ければ無い） */
  function allowedMask(item: PlotItem): boolean[] | undefined {
    const name = item.param?.name
    if (!name || item.slider.complex) return undefined
    const conds = activeConditions()
    if (conds.length === 0) return undefined
    const base = currentParams()
    const holding = conds.filter((c) => conditionValue(c.conds, base, c.item) === true)
    if (holding.length === 0) return undefined
    const n = 48
    const { min, max } = item.slider
    const defs = holding.map((c) => currentDefinitions(c.item))
    const others = Object.entries(base).filter(([k]) => k !== name).map(([k, v]) => `${k}=${v.re},${v.im},${v.complex}`)
    // 自分の名前も鍵に入れる（行の名前だけを変えたとき、ほかの値が同じでも、48 点で置き換える名前が変わる）
    const key = [name, min, max, ...holding.map((c, j) => `${c.item.id}:${c.item.latex}:${defs[j]}`), ...others].join('\n')
    const memo = maskMemo.get(item.id)
    if (memo?.key === key) return memo.mask
    // 計算エンジンの準備中（null）の点があれば覚えない（準備ができたら計算し直す）
    let pending = false
    // 整数だけの条件（Q2）なら、点の値を最も近い整数にして調べる（動かすと整数に止まる）
    const integer = integerOnly(name, holding)
    const mask = Array.from({ length: n }, (_, k) => {
      const x = min + ((k + 0.5) / n) * (max - min)
      const v = integer ? Math.round(x) : x
      const ps = { ...base, [name]: { re: v, im: 0, complex: false } }
      return holding.every((c, j) => {
        const r = conditionValue(c.conds, ps, c.item, undefined, defs[j])
        if (r === null) pending = true
        return conditionAllows(r)
      })
    })
    if (pending) maskMemo.delete(item.id)
    else maskMemo.set(item.id, { key, mask })
    return mask
  }

  function setParam(item: PlotItem, re: number, im: number, fromPlay = false) {
    if (!item.param) return
    if (!fromPlay) {
      // 手で動かしたら、再生はその値から続ける
      playPos.delete(item.id)
      turnPos.delete(item.id)
    }
    if (item.slider.stack && !item.slider.stackAt) item.slider = { ...item.slider, stackAt: true }
    const step = sliderStep(item.slider)
    // 刻みを決めているなら、最小値から刻みの整数倍の所にそろえる（Desmos の Step と同じ）。決めていなければ、行に書く桁
    // （自動の刻みの桁）に丸めて使う（#278。前は 3.61… で計算して行には a=3.6 と書いた）。▶ の再生中は刻みにそろえる前の値で
    // 進める（そろえると、自動の刻みの再生が刻みごとに止まって見える。止めたら stopValue で行と同じ値にそろえる）
    const align = (v: number) => (fromPlay ? snapToStep(v, item.slider) : sliderValue(v, item.slider))
    re = align(re)
    // 条件の行（ab > 1 など）が成り立たなくなる値なら、境目の手前で止める（そろえた後の値で調べる）
    const limit = im === 0 ? constrained(item, re) : { value: re, clamped: false }
    re = limit.value
    if (im !== 0) im = align(im) // 実数のときの虚部 0 はそのまま
    item.param.re = re
    item.param.im = im
    // 条件で止めた値は、丸めずに書く（丸めると境目を越えて、条件が成り立たなくなる）
    item.latex = `${latexName(item.param.name)}=${limit.clamped ? plainNumber(re) : complexLatex(re, im, step, item.slider.min)}`
    paramsChanged([item.param.name], item)
    refreshConditions()
    // 拡大の再生（文書 3 の K4）: このスライダーに結び付いた脱出時間の行があれば、画面を付いていかせる
    // （再生では、刻みにそろえる前の値で playFrame が呼ぶ。そろえた値では 0.15 桁ずつ跳ぶ）
    if (im === 0 && !fromPlay) zoomFollow(item.param.name, re)
    // 光線で描く式は、計算し直しを待たずに uniform を変える（計画 G7）
    const ps = currentParams()
    const values = Object.fromEntries(Object.entries(ps).map(([k, v]) => [k, v.re]))
    viewer?.setGpuParams(values)
    paneCtx?.viewer.setGpuParams(values)
  }

  function setLatex(item: PlotItem, latex: string) {
    // 押した点の印を出している式が書き換わったら、印を消す（値が古くなる）。
    // 2D では選びは残す（式を書き換えながら点の動きを見る。文書 15 の D18。点は描き直しが届いたら頼み直す）
    if (pickedId === item.id) {
      if (flat && pickOn()) {
        pickSeq++
        snapTo = null
        viewer?.showPick(null)
        viewer?.selectRow(item.id)
      } else clearPick()
    }
    viewerFor(item.id)?.clearRotationTrail(item.id)
    viewerFor(item.id)?.clearParamTrail(item.id)
    // 積分だけの行になった: 値が届いたら「∫ 積分を描く」の図を出して始める（文書 21 の D11）。積分だけの行でなくなったら取りやめる
    const wasIntegral = onlyIntegral(item)
    // 数の集合 1 つだけの行（ℝ・ℤ・ℝ_{>0}）になったら、集合の絵の印を付ける（文書 26 の SN5a。前に保存した行は、書き換えるまで今までの絵）
    item.view = withLineMark(item.view, item.latex, latex)
    if (item.latex !== latex) {
      item.zoomed = undefined
      // 入力欄が書き方だけを整えた（空白・かっこの大きさ）ときは、「元に戻す」を残す
      const opened = item.definition
      if (!(opened && 'after' in opened && engineTextOf(latex, item.view) === engineTextOf(opened.after, item.view))) item.definition = undefined
    }
    const wasMulti = multiSourceOf(item.latex) !== null
    if (item.latex !== latex) forgetHeights()
    item.latex = latex
    // 多変数関数の定義を打った: 図の無い型なら、初めの見方を付ける（前に保存した行・外した行はそのまま）
    const multi = wasMulti ? null : multiSourceOf(latex)
    if (multi && !item.multiRow && !item.param && !item.boolean) item.multiRow = newMultiRow(multi)
    if (!onlyIntegral(item)) integralAutoPending.delete(item.id)
    else if (!wasIntegral && !isAux(item) && !integralItem(item)) integralAutoPending.add(item.id)
    item.sequenceTable = undefined
    item.limit = undefined
    item.multiLimit = undefined
    item.vectorLimit = undefined
    item.preimageLimit = undefined
    item.value = undefined
    item.directional = undefined
    item.contour = undefined
    // 初めて出てきた範囲の名前（∬_D の D）には、範囲の欄に雛形を入れておく
    for (const r of regionsUsed(latex)) {
      if (!(r.name in regions)) regions[r.name] = r.template
    }
    setRegions(regions)
    pruneRegionItems()
    refreshInlineRegions(item)
    // 積分の数が減ったら、選んでいる積分の番号を範囲に収める（#198）
    if (item.integralTarget !== undefined) {
      const count = integralTargets(latex, regions).length
      item.integralTarget = count > 1 ? Math.min(item.integralTarget, count - 1) : undefined
    }
    updateIntegral(item)
    schedule(item)
    recheckCoordConstants(item)
  }

  // ---- 名前で書いた積分の範囲（∬_D f dA の D）----
  /** 範囲の名前 → 範囲（LaTeX）。同じ名前は、どの式でも同じ範囲 */
  let regions = $state<Record<string, string>>({})
  /** 範囲の欄で「向きを逆にする」を入れた範囲の名前（文書 11 の BD6。同じ名前を使う全部の積分で逆になる） */
  let reversedRegions = $state<string[]>([])

  /** 積分の範囲・積分を描くための行（式の一覧に出さず、保存もしない。一覧の最後に置く） */
  const isAux = (it: PlotItem) => it.regionName !== undefined || it.integralOf !== undefined

  /** 式の一覧に出す行（積分の範囲・積分を描くための行を除く） */
  const listed = () => items.filter((it) => !isAux(it))

  /**
   * シートの行で定義した集合（C: x^2+y^2=1・D = {…}。範囲の名前 → 集合の LaTeX）。範囲の欄が空のこの名前は、計算エンジンが
   * シートの定義を引くので、欄を隠す（2026-12-09 の AB4。debug-log の「区切りの質問の決定」の (5)）
   */
  const sheetDefs = $derived(
    listed().flatMap((it) => {
      const d = sheetSetDefinition(it.latex)
      return d && defNameOf(it) ? [{ id: it.id, name: d.name, set: d.set }] : []
    }),
  )
  /**
   * 打っている行の定義は、欄に入ったときのまま止めておき、欄から出たときに反映する（定義の行を打つ途中で、上の行の範囲の欄が
   * 出たり消えたりして、打っている行が動かないように。docs/ui-layout.md の「編集中の式を動かさない」）
   */
  let heldSheet = $state<{ id: number; defs: { name: string; set: string }[] } | null>(null)
  function holdSheetRow(item: PlotItem) {
    heldSheet = { id: item.id, defs: untrack(() => sheetDefs.filter((d) => d.id === item.id)) }
  }
  function releaseSheetRow(item: PlotItem) {
    if (heldSheet?.id === item.id) heldSheet = null
  }
  /** C(t) = … の行で決めた名前（変数 1 つ） */
  const pathNames = $derived(definedPaths(items.map((it) => (isAux(it) || it.param ? null : engineTextOf(it.latex, it.view)))))
  const sheetSets = $derived(
    Object.fromEntries([
      ...sheetDefs.filter((d) => d.id !== heldSheet?.id).map((d) => [d.name, d.set]),
      ...(heldSheet?.defs ?? []).map((d) => [d.name, d.set]),
    ]) as Record<string, string>,
  )
  /** 範囲つきの経路 C(t) = (…), a ≤ t ≤ b の行（範囲だけの行も）で決めた、∫_C の図の範囲 */
  const pathSets = $derived.by((): string => {
    const rows = items.filter((it) => !isAux(it) && !it.param && it.latex.includes('=') === false && /\\le|<|\\in(?![a-z])/.test(it.latex)).map((it) => it.latex)
    const found = items.flatMap((it) => (isAux(it) || it.param || !pathNames.size ? [] : [pathSetDefinition(it.latex, rows)].filter((d) => d !== null)))
    // 同じ名前は、上の行の定義
    return JSON.stringify(Object.fromEntries(found.reverse().map((d) => [d.name, d.set])))
  })
  $effect(() => {
    setPathSets(JSON.parse(pathSets))
    untrack(() => {
      for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
    })
  })
  $effect.pre(() => {
    setSheetSets(sheetSets)
    // 欄を隠した名前の範囲を「表示」で描いていたら、消すボタンが無くなるので片付ける（欄が空なので、描いても「描けません」の行）
    const hidden = Object.keys(sheetSets).filter((name) => regionFieldEmpty(regions[name]))
    untrack(() => {
      for (const name of hidden) {
        const it = regionItem(name)
        if (it) removeItem(it)
      }
    })
  })

  /** 式を一覧の最後に足す（積分の範囲を描くための行は、いつも最後に置く） */
  function pushItem(it: PlotItem) {
    const k = items.findIndex(isAux)
    if (k < 0) items.push(it)
    else items.splice(k, 0, it)
  }

  /** 範囲 name を描くための行（描いていなければ undefined） */
  const regionItem = (name: string) => items.find((it) => it.regionName === name)

  /** 式 item の直書きの範囲の名前（出てきた順） */
  const inlineKeys = (item: PlotItem) => inlineRegions(item.latex).map((_, k) => inlineKey(item.id, k))

  /** 範囲 name の中身（LaTeX）。名前で書いた範囲は範囲の欄、直書きの範囲は式の中の積分記号の下 */
  function regionSource(name: string): string {
    const m = /^#(\d+):(\d+)$/.exec(name)
    if (!m) return regions[name] ?? ''
    const it = items.find((x) => x.id === Number(m[1]))
    return it ? (inlineRegions(it.latex)[Number(m[2])] ?? '') : ''
  }

  /** 範囲 name をグラフに描く（半透明の面・線） */
  function showRegion(name: string) {
    if (regionItem(name)) return
    items.push(newItem(regionDisplayLatex(regionSource(name)) ?? '', { regionName: name, opacity: 0.45, vertical: false }))
    schedule(items[items.length - 1], 0)
  }

  /** 範囲の欄の「表示」ボタン: 範囲を描く・消す */
  function toggleRegion(name: string) {
    const it = regionItem(name)
    if (it) removeItem(it)
    else showRegion(name)
  }

  /** どの式も使わなくなった範囲は、描くのをやめる */
  function pruneRegionItems() {
    const used = new Set(listed().flatMap((it) => [...regionsUsed(it.latex).map((r) => r.name), ...inlineKeys(it)]))
    for (const it of items.filter((x) => x.regionName && !used.has(x.regionName))) removeItem(it)
  }

  /** 式 item の直書きの範囲を描いている行を、今の式に合わせて描き直す */
  function refreshInlineRegions(item: PlotItem) {
    for (const key of inlineKeys(item)) {
      const shown = regionItem(key)
      if (!shown) continue
      const latex = regionDisplayLatex(regionSource(key)) ?? ''
      if (latex === shown.latex) continue
      shown.latex = latex
      schedule(shown, 300)
    }
  }

  /** 範囲の欄に出す、描いている範囲の色と誤り（描いていない範囲は入れない） */
  const regionViews = $derived(
    Object.fromEntries(items.flatMap((it) => (it.regionName ? [[it.regionName, { color: it.color, error: it.error ?? (it.latex === '' ? 'この形の範囲は描けません' : undefined) }]] : []))),
  )

  /** 範囲の欄が書き換えられたとき: その範囲を使う式を全部計算し直す */
  function setRegion(name: string, latex: string) {
    regions[name] = latex
    setRegions(regions)
    const shown = regionItem(name)
    if (shown) {
      shown.latex = regionDisplayLatex(latex) ?? ''
      schedule(shown, 300)
    }
    for (const it of items) {
      if (!regionsUsed(it.latex).some((r) => r.name === name)) continue
      schedule(it, 300)
      updateIntegral(it, 300)
    }
  }

  /** 範囲の欄の「逆向き」のチェック: その範囲を使う式を全部計算し直す */
  function setRegionReversed(name: string, on: boolean) {
    reversedRegions = on ? [...reversedRegions.filter((n) => n !== name), name] : reversedRegions.filter((n) => n !== name)
    setReversedRegions(reversedRegions)
    for (const it of items) {
      if (!regionsUsed(it.latex).some((r) => r.name === name)) continue
      schedule(it, 0)
      updateIntegral(it, 0)
      // 隠した行（積分の図を出している間）は値が出直さないので、相手側（BD7）はここで計算し直す
      if (!it.visible) updatePartner(it)
    }
  }

  // ---- 積分を描く（被積分関数を、積分する範囲の上に描く）----
  /** 式 item の積分を描くための行（描いていなければ undefined） */
  /** もとの行の番号 → その積分の行（最初の 1 つ）。行ごとに一覧を探すと 行の数 × 行の数 回になる（docs/perf/load.md） */
  const integralViewOf = $derived.by(() => {
    const views = new Map<number, PlotItem>()
    for (const it of items) if (it.integralOf !== undefined && it.integralRole === undefined && !views.has(it.integralOf)) views.set(it.integralOf, it)
    return views
  })
  const integralItem = (item: PlotItem) => integralViewOf.get(item.id)
  /** 式 item の積分の図に添えて描いている行（矢印・点） */
  const integralExtras = (item: PlotItem) => items.filter((it) => it.integralOf === item.id && it.integralRole !== undefined)

  /** 添えて描くものの色 */
  /** 積分の図に添える矢印の役（「矢印」のボタンで消すもの） */
  const ARROW_ROLES = new Set<string>(['orientation', 'field', 'tangent', 'normal', 'vector', 'component'])
  const EXTRA_COLORS: Record<NonNullable<PlotItem['integralRole']>, string> = {
    path: '#3a3a40',
    field: '#6042a6',
    point: '#222222',
    tangent: '#2d70b3',
    normal: '#2d70b3',
    vector: '#c74440',
    component: '#fa7e19',
    riemann: '#2d70b3',
    negative: NEGATIVE_COLOR,
    integrand: '#4a4a52',
    accum: '#1f8a5b',
    guide: '#4a4a52',
    // 2 重積分の断面（IV7）: 立体（式の色・高さの色の杏と青）と見分けられる濃い色
    section: SECTION_COLOR,
    piece: '#2d70b3',
    orientation: '#d0336a',
  }

  /** 矢印の長さ（表示範囲の一番短い辺の 1/6。2D で画面に合わせるときは計算する範囲 R の。VW3） */
  const arrowScale = () => {
    const [[x0, x1], [y0, y1], [z0, z1]] = shownAxes()
    return Math.min(x1 - x0, y1 - y0, flat ? Infinity : z1 - z0) / 6
  }

  /** 積分の図の、進み具合までの積分の値（式の id → 値・誤り） */
  let integralValues = $state<Record<number, { partial?: string; value?: number; error?: string; whole?: number; parts?: { positive: number; negative: number }; length?: number; lengthError?: string }>>({})
  /** 式ごとの、値の計算の予定・最後に計算した時刻・最後の計算にかかった時間 */
  const integralValueJobs = new Map<number, { timer?: ReturnType<typeof setTimeout>; last: number; cost: number }>()
  /** 式ごとの、積分の図の値を頼んだ世代（古い run の呼び戻しが、後から古い進み具合の値で上書きしないように） */
  const integralValueGens = new Generations<number>()

  /**
   * 進み具合までの積分の値を計算し直す。スライダーを動かし続けている間（ドラッグ・▶ の再生）も、間をあけて計算する
   * （呼ばれるたびに予定を取り消して待ち直すと、動かしている間は一度も計算されない）。間は 80 ms か、
   * 前の計算にかかった時間の 2 倍の長いほう（重い積分で画面が止まらないように）。動かし終わった後の値も、必ず 1 回計算する。
   * withWhole なら式全体の値も計算する（積分が 2 つ以上の行で、進み具合が 1 のとき。値の行に並べる。#198）。
   * parts があれば、正の部分・負の部分の値も計算する（1 変数の定積分。D4）
   */
  function updateIntegralValue(item: PlotItem, partial: string | undefined, withWhole = false, parts?: { positive: string; negative: string }, length?: string) {
    const job = integralValueJobs.get(item.id) ?? { last: -Infinity, cost: 0 }
    integralValueJobs.set(item.id, job)
    clearTimeout(job.timer)
    const gen = integralValueGens.next(item.id)
    if (!partial) {
      integralValues[item.id] = {}
      return
    }
    // 値は値の Worker で計算する（面積分などは 1 回に 0.1 秒を超え、見せ方を切り替えるたびに画面が止まっていた）。
    // まだ届いていなければ null で、届いたら run がもう一度呼ばれる（覚えた結果を受け取って次の値を頼む）
    const value = (latex: string, part: string) => evalValueOff(latex, currentParams(), run, currentDefinitions(item), `integral-${part}:${item.id}`)
    const run = () => {
      // 新しく頼み直した後に届いた古い呼び戻しは捨てる（古い partial などを閉じ込めている）
      if (!integralValueGens.current(item.id, gen)) return
      const t0 = performance.now()
      const r = value(partial, 'partial')
      // 式全体の値（式が値でなければ（y = … など）出さない。行を隠していても出せるよう、行の値の表示とは別に計算する）
      const w = withWhole && r !== null ? value(item.latex, 'whole') : undefined
      // 正の部分・負の部分（値が出たときだけ。合計と同じく、計算できなければ出さない）
      const pp = parts && r !== null && 'value' in r ? value(parts.positive, 'positive') : undefined
      const pn = parts && pp && 'value' in pp ? value(parts.negative, 'negative') : undefined
      // 線積分の幕の曲線の長さ L = ∫|r′| dt（IV5。描いている所まで）
      const len = length && r !== null ? value(length, 'length') : undefined
      job.cost = performance.now() - t0
      if (r === null || w === null || pp === null || pn === null || len === null) return
      const whole = w && 'value' in w ? w.value : undefined
      const signed = pp && pn && 'value' in pp && 'value' in pn ? { positive: pp.value, negative: pn.value } : undefined
      const L = len ? ('value' in len ? { length: len.value } : { lengthError: len.error }) : {}
      integralValues[item.id] = 'error' in r ? { partial, error: r.error, ...L } : { partial, value: r.value, whole, parts: signed, ...L }
    }
    const gap = Math.max(80, 2 * job.cost)
    const wait = Math.max(0, job.last + gap - performance.now())
    job.timer = setTimeout(() => {
      job.last = performance.now()
      run()
    }, wait)
  }

  /** 積分の図を作るときに使う数値（曲線が平面の上にあるかを確かめる点など）。式とパラメータの値ごとに覚えておく */
  const integralNumbers = new Map<string, number>()
  /** 計算エンジンの準備ができたら積分の図を作り直す（式ごとに 1 つ。準備待ちの間に何度頼んでも 1 回だけ呼ばれる） */
  const integralRetry = new Map<number, () => void>()
  function integralEvaluator(item: PlotItem): NumberEval {
    const params = currentParams()
    const defs = currentDefinitions(item)
    const prefix = `${JSON.stringify(params)}\u0000${defs}\u0000`
    let retry = integralRetry.get(item.id)
    if (!retry) {
      retry = () => updateIntegral(item, 0)
      integralRetry.set(item.id, retry)
    }
    return (latex) => {
      const key = prefix + latex
      const hit = integralNumbers.get(key)
      if (hit !== undefined) return hit
      const r = evalValue(latex, params, retry, defs)
      if (r === null) return null
      const v = 'value' in r ? r.value : NaN
      if (integralNumbers.size > 20000) integralNumbers.clear()
      integralNumbers.set(key, v)
      return v
    }
  }

  /**
   * 2 重積分の薄切り（IV7）の断面積 A(x): 式の id → 65 点の値（undefined は求めていない、null は値なし）・A(x₀)。
   * key（パラメータ・定義・断面積の式・範囲）が変われば捨てて求め直す
   */
  let sectionCurves = $state<Record<number, { key: string; xs: number[]; ys: (number | null | undefined)[]; failed: number; at?: number; value?: number; valueError?: string }>>({})
  /** 断面積の値（パラメータ・定義・式ごと。integralNumbers と同じ覚え方。誤りは説明の文字） */
  const sectionNumbers = new Map<string, number | string>()
  /** 断面積を求めている式（1 コマに 8 点ずつ。式が変わったら古い予定は捨てる） */
  const sectionJobs = new Map<number, string>()
  const SECTION_PER_FRAME = 8

  /** 断面積を求めるときのパラメータ・定義と、それから作った覚えの鍵の頭 */
  type SectionInputs = { params: Record<string, ParamValue>; defs: string; prefix: string }

  /** 断面積 1 点（覚えていれば覚えた値。まだなら undefined で、届いたら again を呼ぶ） */
  function sectionValue(item: PlotItem, at: SectionInputs, latex: string, again: () => void, slot: string): number | string | undefined {
    const key = at.prefix + latex
    const hit = sectionNumbers.get(key)
    if (hit !== undefined) return hit
    // 値の Worker で（まだなら undefined。届いたら again）。鍵の prefix を作ったときのパラメータ・定義で計算する
    // （届くのは後なので、今のパラメータで計算すると、古いパラメータの鍵の下に新しい値を覚えてしまう）
    const r = evalValueOff(latex, at.params, again, at.defs, `${slot}:${item.id}`)
    if (r === null) return undefined
    const v = 'value' in r ? r.value : r.error
    if (sectionNumbers.size > 20000) sectionNumbers.clear()
    sectionNumbers.set(key, v)
    return v
  }

  /** 薄切りの断面積を求め直す（A(x₀) はすぐ、グラフの 65 点は 1 コマに 8 点ずつ。進み具合を動かしても 65 点は求め直さない） */
  function updateSection(item: PlotItem, sec: IntegralSection | undefined) {
    if (!sec || !('area' in sec)) {
      sectionJobs.delete(item.id)
      if (sectionCurves[item.id]) delete sectionCurves[item.id]
      return
    }
    const params = currentParams()
    const defs = currentDefinitions(item)
    const prefix = `${JSON.stringify(params)}\u0000${defs}\u0000`
    const inputs: SectionInputs = { params, defs, prefix }
    const key = `${prefix}${sec.formula}\u0000${sec.range.join(',')}`
    let cur = sectionCurves[item.id]
    if (!cur || cur.key !== key) {
      const xs = sectionXs(sec.range[0], sec.range[1])
      sectionCurves[item.id] = { key, xs, ys: xs.map(() => undefined), failed: 0 }
      cur = sectionCurves[item.id]
      sectionJobs.set(item.id, key)
      const area = sec.area
      const frame = () => {
        if (sectionJobs.get(item.id) !== key || !items.includes(item) || !integralItem(item)) return
        const now = sectionCurves[item.id]
        if (!now || now.key !== key) return
        const ys = [...now.ys]
        let failed = now.failed
        let fresh = 0
        let waiting = false
        for (let k = 0; k < ys.length; k++) {
          if (ys[k] !== undefined) continue
          const latex = area(now.xs[k])
          const cached = sectionNumbers.has(prefix + latex)
          if (!cached && fresh >= SECTION_PER_FRAME) break
          const v = sectionValue(item, inputs, latex, () => requestAnimationFrame(frame), 'section-curve')
          if (v === undefined) {
            waiting = true
            break
          }
          if (!cached) fresh++
          if (typeof v === 'number') ys[k] = v
          else {
            ys[k] = null
            failed++
          }
        }
        sectionCurves[item.id] = { ...now, ys, failed }
        if (!waiting && ys.some((y) => y === undefined)) requestAnimationFrame(frame)
      }
      requestAnimationFrame(frame)
    }
    // 今の x₀ の断面積（値の行と、グラフの点）
    const at = sec.at
    const v = sectionValue(item, inputs, sec.area(at), () => updateIntegral(item, 0), 'section-at')
    sectionCurves[item.id] = { ...cur, at, value: typeof v === 'number' ? v : undefined, valueError: typeof v === 'string' ? v : undefined }
  }

  /** 積分を描くための行 view の中身を、元の式 item から作り直す（添えて描く行も、足す・消す・作り直す） */
  function fillIntegral(view: PlotItem, item: PlotItem) {
    const d = integralDisplay(
      withIntegrandArguments(item.latex, items.map((it) => it.latex)),
      item.integralProgress ?? 1,
      arrowScale(),
      flat,
      item.integralColor ?? false,
      integralEvaluator(item),
      item.integralTarget ?? 0,
      accumAt(item),
      shownAxes()[0],
      valueKindOf(item.integralValueKind, item.integralFlatten),
    )
    const failed = d === null ? '積分がありません' : 'error' in d ? d.error : undefined
    const ok = d !== null && !('error' in d) ? d : null
    const field = ok?.field ?? false
    const wasField = view.hidden?.mode === 'field'
    view.latex = ok?.latex ?? ''
    view.auxNote = ok?.note
    view.auxError = failed
    // 3 重積分は、領域の中を値の色で塗る（陰関数の F の値の伝達関数）。それ以外は半透明の面
    if (field !== wasField || view.hidden === undefined) {
      view.hidden = field ? { ...DEFAULT_HIDDEN, mode: 'field', opacity: 'abs', colormap: 'turbo', density: 0.6, lit: true } : { ...DEFAULT_HIDDEN }
      view.opacity = field ? 1 : 0.55
    }
    view.auxField = field || undefined
    if (field) fieldLook(view, item)
    // 曲面・曲線を値の色で塗るか（塗るなら不透明に近く、曲線は太めに）。線積分の幕（IV4）は、値の色の曲線として頼み、
    // Viewer が節の列から幕を組み立てる（見た目は今までの幕: 半透明・格子線。色は高さの発散型（D6: 今の値の色と同じ色））
    const valueColor = ok?.valueColor ?? false
    const curtain = ok?.curtain
    const colorLook = valueColor && !curtain
    if (colorLook !== ((view.valueColor ?? false) && !view.curtain)) {
      // 値の色は不透明に、曲線は太めに。座標の格子線は色と等値線の邪魔になるので消す
      view.opacity = colorLook ? 1 : 0.55
      view.lineWidth = colorLook ? 6 : 3
      view.grid = { ...view.grid, enabled: !colorLook }
      view.auxColorScale = undefined
    }
    view.valueColor = valueColor || undefined
    // 半透明の面の図（領域そのもの・曲面）は、ちょうど重なる不透明な図（ほかの行の、境界を値の色で塗った面など）に譲る
    view.under = (!field && !colorLook && !curtain) || undefined
    view.curtain = curtain ? { e: curtain.e, inPlane: curtain.inPlane } : undefined
    view.auxCurtain = curtain ? { length: curtain.length, inPlane: curtain.inPlane } : undefined
    view.heightColor = curtain ? 'signed' : undefined
    view.auxPartial = ok?.partial
    view.auxColorChoice = ok?.colorChoice || undefined
    // 値の色の段（IV2）: 元の式の設定を、図の行の見た目にする（形は変わらない）
    view.bands = valueColor ? item.integralBands : undefined
    // 被積分関数の曲面と通して再生（IV6）: 出せる図のときだけ
    view.auxSurface = ok?.surface
    view.auxStory = ok?.story
    // 面積分の曲面を平らに広げる（IV8）: 媒介変数で書いた曲面のときだけ
    view.auxFlatten = ok?.flatten
    // 2 重積分の薄切り（IV7）: 断面積 A(x₀) と、小さなグラフの 65 点
    view.auxSection = ok?.section
    updateSection(item, ok?.section)
    // 持ち上げ（IV3）: 図の高さが縦の向き（3D 表示の幕・立体）なら、スライダーを出す
    view.auxLift = ok?.lift || undefined
    view.auxSweep = ok?.sweep
    // 複素積分（文書 6 の Z4）: 図の行は被積分関数の偏角の色の下敷き（薄く）。経路・特異点・途中までの値は drawContour が描く
    const complexView = ok?.complex === true
    if (complexView !== (view.auxComplex ?? false)) {
      view.auxComplex = complexView || undefined
      view.complexMode = complexView ? 'arg' : undefined
      view.opacity = complexView ? 0.35 : 0.55
      // 下敷きの格子線は、経路と紛れるので引かない
      view.grid = { ...view.grid, enabled: !complexView }
    }
    drawContour(item)
    view.auxTarget = ok?.target
    view.auxAccum = ok?.accum
    view.auxParts = ok?.parts
    // 1 変数の定積分は、図そのものが正の寄与（杏〜紅）、添えの行が負の寄与（青）。D4
    if (ok?.parts) view.color = POSITIVE_COLOR
    updateIntegralValue(item, ok?.partial, (ok?.target?.count ?? 0) > 1 && (item.integralProgress ?? 1) >= 1 && !ok?.accum, ok?.parts, curtain?.length)
    // 境界・縁の向きの矢印（文書 11 の BD7）・ベクトル場・接線などの矢印。「矢印」のボタンでまとめて消せる（経路だけをはっきり見るため）
    view.auxArrows = complexView || ok?.extras?.some((e) => ARROW_ROLES.has(e.role)) || undefined
    // 添えて描くもの（定積分の近似の図も、ここに足す）
    const want: (IntegralExtra & { surface?: boolean })[] = (ok?.extras ?? []).filter((e) => !ARROW_ROLES.has(e.role) || item.integralArrows !== false)
    const muted = item.integralArrows === false ? (ok?.extras ?? []).filter((e) => ARROW_ROLES.has(e.role)) : []
    view.auxMuted = muted.length > 0 ? muted.map((e) => ({ color: EXTRA_COLORS[e.role], label: e.label })) : undefined
    // 被積分関数の曲面（IV6）: 濃さを一度でも動かしたら行を作る（濃さ 0 は非表示。動かしていなければ今までと同じ行の数）
    if (ok?.surface && item.integralSurface !== undefined) want.push({ role: 'integrand', latex: ok.surface, label: '被積分関数の曲面 z = f(x, y)', surface: true })
    const rv = ok && item.riemann && ok.accum?.defined !== false ? riemannDisplay(item.latex, item.riemann.method, item.riemann.n, item.integralTarget ?? 0, accumAt(item)) : null
    // 上下の端が同じ（値は 0）なら、近似の図は出さない
    if (rv && !('error' in rv) && rv.latex) want.push({ role: 'riemann', latex: rv.latex, label: rv.label })
    updateRiemannValues(item, rv)
    // 同じ役の行が 2 つ以上あるとき（境界の部分。BD7）は key で見分ける
    const keyOf = (e: IntegralExtra) => e.key ?? e.role
    const itemKey = (it: PlotItem) => it.integralKey ?? it.integralRole
    for (const old of integralExtras(item)) {
      if (!want.some((e) => keyOf(e) === itemKey(old))) removeItem(old)
    }
    for (const e of want) {
      let x = integralExtras(item).find((it) => itemKey(it) === keyOf(e))
      const fresh = !x
      if (!x) {
        x = newItem('', {
          integralOf: item.id,
          integralRole: e.role,
          integralKey: e.key,
          vertical: false,
          color: EXTRA_COLORS[e.role],
          lineWidth: e.role === 'point' ? 9 : e.role === 'field' || e.role === 'riemann' || e.role === 'negative' || e.role === 'accum' || e.role === 'section' ? 3 : e.role === 'integrand' || e.role === 'guide' ? 2 : 5,
          // 経路・領域は、積分の図の下に薄く（曲線はくっきり、面は透かす）。近似の長方形は、積分の図と重なっても見分けられる濃さ。
          // 負の寄与は、図そのもの（正の寄与）と同じ濃さ。2 重積分の断面（IV7）は不透明にして、半透明の立体の x = x₀ の面より手前に描く
          // （0.9 の半透明では、同じ所にある立体の面と混ざって断面の色が見えなかった）
          opacity: e.role === 'field' ? 0.8 : e.role === 'path' ? 0.45 : e.role === 'riemann' ? 0.6 : e.role === 'negative' ? (view.opacity ?? 0.55) : 1,
          ...(e.role === 'section' ? { front: true } : {}),
          // 経路・領域の面は、同じ所に重なる図（境界を値の色で塗った面など）に譲る
          ...(e.role === 'path' ? { under: true } : {}),
          ranges: { t: ['0', '1'], u: ['0', '1'], v: ['0', '1'] },
          // 被積分関数の曲面（IV6）: 幕と同じ高さの色（発散型）。濃さは applySurface が入れる
          // 格子線は引かない（面を薄くしても線は不透明で残り、④ で「曲面が消えて幕が残る」にならない）
          ...(e.surface
            ? { auxSurfaceRow: true, heightColor: 'signed' as const, behind: true, opacity: 0, visible: false, grid: { enabled: false, x: 1, y: 1, z: 0, u: 24, v: 24, w: 24, width: 1 } }
            : {}),
        })
        items.push(x)
        x = items[items.length - 1]
      }
      x.auxNote = e.label
      // 図と同じ見た目の行（境界の 2 つ目からの部分。BD7）: 図の色・濃さ・値の色に合わせる（値の色が変われば描き直す）
      let restyled = false
      if (e.look === 'view') {
        restyled = (x.valueColor ?? false) !== (view.valueColor ?? false)
        x.color = view.color
        x.opacity = view.opacity
        x.lineWidth = view.lineWidth
        x.grid = { ...view.grid }
        x.valueColor = view.valueColor
        x.bands = view.bands
      }
      if (x.latex !== e.latex || fresh || restyled) {
        x.latex = e.latex
        schedule(x, fresh ? 0 : 60)
      }
    }
    applySurface(item)
  }

  /** 被積分関数の曲面の行の不透明度の上限（濃さ 1 のとき）。1 未満にして、濃さを動かしても半透明の描き方を切り替えない（シェーダーを作り直さない） */
  const SURFACE_OPACITY = 0.85

  /**
   * 被積分関数の曲面（IV6）の濃さ・色の段を、曲面の行に入れる（計算し直さない）。曲面を出している間は、幕・立体の高さの色の範囲を曲面から借り
   * （縁で色をそろえる。6 章）、2 重積分の立体も高さの色にする。曲面を出していなければ今までの図の見た目
   */
  function applySurface(item: PlotItem) {
    const view = integralItem(item)
    const row = integralExtras(item).find((it) => it.auxSurfaceRow)
    const s = item.integralSurface ?? 0
    const shown = row !== undefined && s > 0
    if (row) {
      const o = SURFACE_OPACITY * s
      if (row.opacity !== o || row.visible !== shown || row.bands !== item.integralBands) {
        row.opacity = o
        row.visible = shown
        row.bands = item.integralBands
        viewerFor(row.id)?.setStyle(row.id, row)
      }
    }
    if (!view) return
    const hc = view.curtain || shown ? ('signed' as const) : undefined
    const from = shown ? row.id : undefined
    const bands = view.valueColor || hc ? item.integralBands : undefined
    if (view.heightColor !== hc || view.heightRangeOf !== from || view.bands !== bands) {
      view.heightColor = hc
      view.heightRangeOf = from
      view.bands = bands
      viewerFor(view.id)?.setStyle(view.id, view)
      if (view.curtain) view.auxColorScale = viewerFor(view.id)?.heightScale(view.id) ?? view.auxColorScale
    }
  }

  /** 被積分関数の曲面の濃さを変える（IV6）。初めて動かしたときだけ曲面の行を作って計算し、その後は見た目だけ（計算し直さない） */
  function setIntegralSurface(item: PlotItem, v: number) {
    const first = item.integralSurface === undefined
    item.integralSurface = Math.min(1, Math.max(0, Number.isFinite(v) ? v : 0))
    if (first) updateIntegral(item, 0)
    else applySurface(item)
  }

  /** 定積分の近似の値（式の id → 近似の値・正確な値・誤り） */
  let riemannValues = $state<Record<number, { approx?: number; exact?: number; error?: string }>>({})
  const riemannTimers = new Map<number, ReturnType<typeof setTimeout>>()
  /** 式ごとの、近似の値を頼んだ世代（古い n の和を閉じ込めた呼び戻しを捨てる） */
  const riemannGens = new Generations<number>()

  /** 近似の値と正確な積分の値を計算し直す（n を動かし続けても固まらないよう、少し待ってから） */
  function updateRiemannValues(item: PlotItem, rv: ReturnType<typeof riemannDisplay>) {
    clearTimeout(riemannTimers.get(item.id))
    const gen = riemannGens.next(item.id)
    if (!rv) {
      delete riemannValues[item.id]
      return
    }
    if ('error' in rv) {
      riemannValues[item.id] = { error: rv.error }
      return
    }
    const run = () => {
      if (!riemannGens.current(item.id, gen)) return
      const defs = currentDefinitions(item)
      // 値の Worker で（届いたら run がもう一度呼ばれる）
      const a = evalValueOff(rv.sum, currentParams(), run, defs, `riemann-sum:${item.id}`)
      const e = evalValueOff(rv.exact, currentParams(), run, defs, `riemann-exact:${item.id}`)
      if (a === null || e === null) return
      const err = 'error' in a ? a.error : 'error' in e ? e.error : undefined
      riemannValues[item.id] = { approx: 'value' in a ? a.value : undefined, exact: 'value' in e ? e.value : undefined, error: err }
    }
    riemannTimers.set(item.id, setTimeout(run, 60))
  }

  /** 定積分の近似の方法と分割数を変える（method が null なら近似を消す） */
  function setRiemann(item: PlotItem, method: RiemannMethod | null, n: number) {
    holdHeights()
    item.riemann = method ? { method, n: Math.max(1, Math.min(400, Math.round(n))) } : undefined
    updateIntegral(item, 30)
  }

  /** 線積分の図を、図形（幕）と値の色で塗った曲線とで切り替える */
  function setIntegralColor(item: PlotItem, on: boolean) {
    stopStory(item)
    item.integralColor = on || undefined
    updateIntegral(item, 0)
  }

  /** 値の色で塗った積分の図の、色の段（IV2）を変える（n が無ければなめらか）。計算し直さず、図の行の見た目だけを変える */
  function setIntegralBands(item: PlotItem, n: number | undefined) {
    item.integralBands = n
    // 図の行（値の色・高さの色のとき）と、被積分関数の曲面の行（IV6）
    applySurface(item)
  }

  /** 行の高さの色（IV3。⚙ の「高さの色」）を変える（無ければ今までの塗り方）。計算し直さない */
  function setHeightColor(item: PlotItem, hc: HeightColor | undefined) {
    item.heightColor = hc
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  /**
   * 行の持ち上げ λ（IV3）。積分を描くための行は元の式の integralLift（図の高さが縦の向きのときだけ）、z = f(x, y) の行（3D）は lift。
   * kind は届いた図形の種類（無ければ今の種類）。持ち上げない行は undefined
   */
  function liftOf(it: PlotItem, kind = it.kind): number | undefined {
    if (it.integralOf !== undefined) {
      const src = items.find((x) => x.id === it.integralOf)
      return src && integralItem(src)?.auxLift ? src.integralLift : undefined
    }
    return isGraphSurface(kind) ? rowLift(it) : undefined
  }

  /** 持ち上げを使う z = f の行（一度でも動かした行。3D 表示）は、高さを箱の 16 倍まで作る（IV3。箱の外の高い所が、縮めると箱の中へ入ってくる） */
  function tallFor(item: PlotItem, flat: boolean): PlotRequest['integralView'] | null {
    // 被積分関数の曲面の行（IV6）も、図と一緒に持ち上げるので広く作る
    const tall = !flat && ((item.integralOf === undefined && rowLift(item) !== undefined) || item.auxSurfaceRow)
    // 面積分の曲面を平らに広げる（IV8）: 一度でも動かした図の行は、頂点ごとの入力側の位置 (u, v) も返してもらう
    const keepSource = flattenOf(item) !== undefined
    return tall || keepSource ? { ...(tall ? { tall: LIFT_TALL } : {}), ...(keepSource ? { keepSource: true } : {}) } : null
  }
  const LIFT_TALL = 16

  /** z = f の行の持ち上げ λ を変える（IV3）。形は作り直さない（初めて動かしたときだけ、高さを広く作り直す） */
  function setLift(item: PlotItem, v: number) {
    const first = item.lift === undefined
    item.lift = Math.min(1, Math.max(0, v))
    viewerFor(item.id)?.setLift(item.id, liftOf(item))
    if (first && !flat) schedule(item, 0)
  }

  /** 積分の図の持ち上げ λ を変える（IV3）。図の行と添えの行に同じ λ を渡すだけで、計算し直さない（高さ 0 の経路・区間は動かない） */
  function setIntegralLift(item: PlotItem, v: number) {
    item.integralLift = Math.min(1, Math.max(0, v))
    for (const it of items) if (it.integralOf === item.id) viewerFor(it.id)?.setLift(it.id, liftOf(it))
  }

  /** 線積分の幕を広げる割合 μ（IV5）。積分を描くための行で、幕を描いているときだけ（元の式の integralUnroll）。ほかは undefined */
  function unrollOf(it: PlotItem): number | undefined {
    if (it.integralOf === undefined || !it.curtain) return undefined
    return items.find((x) => x.id === it.integralOf)?.integralUnroll
  }

  /** 線積分の幕を広げる割合 μ を変える（IV5）。図の行の幕を組み立て直すだけで、計算し直さない（plot の依頼は 0 回） */
  function setIntegralUnroll(item: PlotItem, v: number) {
    holdHeights()
    item.integralUnroll = Math.min(1, Math.max(0, v))
    for (const it of items) if (it.integralOf === item.id && it.curtain) viewerFor(it.id)?.setCurtain(it.id, item.integralUnroll)
  }

  /**
   * 面積分の曲面を平らに広げる割合 s（IV8）。積分を描くための行（図そのもの）で、曲面を広げられる図のとき、元の式の integralFlatten
   * （一度も動かしていなければ undefined: 入力側の位置を頼まない = 今までの図）。ほかは undefined
   */
  function flattenOf(it: PlotItem): number | undefined {
    if (it.integralOf === undefined || it.integralRole !== undefined || !it.auxFlatten) return undefined
    return items.find((x) => x.id === it.integralOf)?.integralFlatten
  }

  /**
   * 届いた面積分の曲面（IV8）の入力側の位置 (u, v, 0) を、表示範囲の真ん中に長方形の真ん中が来るよう平行移動する（高さは持ち上げの
   * 基準 z₀。2D 表示は 0。拡大はしない）。色が面積の伸び J なら、発散型でなく viridis・範囲 0〜最大で塗る（J は 0 以上。D15）
   */
  function flatMesh(view: PlotItem, mesh: MeshData): MeshData {
    let out = mesh
    if (mesh.target && mesh.target.length === mesh.positions.length) {
      const z0 = flat ? 0 : liftBase(domain.zmin, domain.zmax)
      out = { ...out, target: placeFlat(mesh.target, [(domain.xmin + domain.xmax) / 2, (domain.ymin + domain.ymax) / 2], z0) }
    }
    if (view.auxFlatten?.kind === 'stretch' && mesh.valueRange) {
      const max = stretchMax(mesh.complexValues)
      out = { ...out, diverging: false, valueRange: [0, max] }
      view.auxColorScale = max
    }
    return out
  }

  /**
   * 面積分の曲面を平らに広げる割合を変える（IV8）。初めて動かしたときだけ、入力側の位置を頼んで作り直す（色の種類を選んでいなければ、
   * そのとき f · J にする）。その後は位置を混ぜるだけで、計算し直さない（plot の依頼は 0 回）
   */
  function setIntegralFlatten(item: PlotItem, v: number) {
    holdHeights()
    const first = item.integralFlatten === undefined
    item.integralFlatten = Math.min(1, Math.max(0, Number.isFinite(v) ? v : 0))
    const view = integralItem(item)
    if (first) updateIntegral(item, 0)
    else if (view) viewerFor(view.id)?.setMorph(view.id, item.integralFlatten)
  }

  /** 面積分の曲面の色の種類を変える（IV8。D15）。色の値の式が変わるので計算し直す */
  function setIntegralValueKind(item: PlotItem, k: IntegralValueKind) {
    if (valueKindOf(item.integralValueKind, item.integralFlatten) === k && item.integralValueKind === k) return
    item.integralValueKind = k
    updateIntegral(item, 0)
  }

  /** 平らに広げるの再生: 0 から 1 まで PARAM_PLAY_SECONDS 秒で動かして止まる（1 のとき押すと 0 から。もう一度押すと止める） */
  function togglePlayFlatten(item: PlotItem) {
    playSlider(`flatten:${item.id}`, item, () => item.integralFlatten ?? 0, (v) => setIntegralFlatten(item, v))
  }

  /** 持ち上げ・広げるを再生している式の id（z = f の行は 'row'、積分の図の持ち上げは 'integral'、広げるは 'unroll' を付けて区別する） */
  let playingLift = $state<string[]>([])
  /** 幕を広げるの再生: 0 から 1 まで PARAM_PLAY_SECONDS 秒で動かして止まる（1 のとき押すと 0 から。もう一度押すと止める） */
  function togglePlayUnroll(item: PlotItem) {
    playSlider(`unroll:${item.id}`, item, () => item.integralUnroll ?? 0, (v) => setIntegralUnroll(item, v))
  }
  /** 持ち上げの再生: 0 から 1 まで PARAM_PLAY_SECONDS 秒で動かして止まる（もう一度押すと止める） */
  function togglePlayLift(item: PlotItem, integral: boolean) {
    const get = () => (integral ? item.integralLift : item.lift) ?? 1
    const put = (v: number) => (integral ? setIntegralLift(item, v) : setLift(item, v))
    playSlider(`${integral ? 'integral' : 'row'}:${item.id}`, item, get, put)
  }
  /** 色の付いた面を平面へつぶす・元の高さへ戻す（0.5 秒で動かし、どの点がどこへ行くかが見えるようにする） */
  function flipLift(item: PlotItem) {
    const key = `row:${item.id}`
    const from = item.lift ?? 1
    const to = from > 0.5 ? 0 : 1
    playingLift = playingLift.filter((k) => k !== key)
    const start = performance.now()
    let last = from
    const frame = (now: number) => {
      // 途中でスライダー・▶ が触られたら、そちらに任せる
      if (!items.includes(item) || playingLift.includes(key) || (item.lift ?? 1) !== last) return
      const t = Math.min(1, Math.max(0, (now - start) / 500))
      setLift(item, t === 1 ? to : from + (to - from) * t * t * (3 - 2 * t))
      last = item.lift ?? 1
      if (t < 1) requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }
  /** 0〜1 の値を 0 から 1 まで PARAM_PLAY_SECONDS 秒で動かして止まる（1 のときは 0 から。再生中にもう一度押すと止める） */
  function playSlider(key: string, item: PlotItem, get: () => number, put: (v: number) => void) {
    if (playingLift.includes(key)) {
      playingLift = playingLift.filter((k) => k !== key)
      return
    }
    if (get() >= 1 - 1e-9) put(0)
    playingLift = [...playingLift, key]
    let last = performance.now()
    const frame = (now: number) => {
      if (!playingLift.includes(key) || !items.includes(item)) return
      const dt = Math.min(0.1, (now - last) / 1000)
      last = now
      const v = Math.min(1, get() + dt / PARAM_PLAY_SECONDS)
      put(v)
      if (v >= 1) {
        playingLift = playingLift.filter((k) => k !== key)
        return
      }
      requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }

  // ---- 通して再生（文書 12 の IV6）----
  // 線積分 ∫_C f ds の説明（① 平面を塗る → ② 経路を引く → ③ 持ち上げる → ④ 曲面を薄くする → ⑤ 広げる → ⑥ 止まる）を 1 つの ▶ で動かす。
  // 時間 → 状態は integralStory.ts。毎コマ、持ち上げ・曲面の濃さ・広げる・経路の割合を Viewer に渡すだけで、計算し直さない（plot の依頼 0 回）

  /** 通して再生している式の id → 段の組・持ち上げを使うか・速さ 1 に直した経過時間・前のコマの時刻・図が描けたか・最後に入れた状態 */
  const stories = new Map<number, { kind: StoryKind; lift: boolean; base: number; last: number; ready: boolean; state?: StoryState; faded?: number }>()
  /** 通して再生している式の id → 今の段の名前・図が描けるのを待っているか（画面に出す） */
  let playingStory = $state<Record<number, { stage?: string; waiting: boolean }>>({})

  /** 式 item の積分の図で、通して再生できる段の組（幕・2 重積分の図のとき。値の色の曲線・描けない図では null） */
  function storyOf(item: PlotItem): { kind: StoryKind; lift: boolean } | null {
    const view = integralItem(item)
    const kind = view?.auxStory
    if (!view || !kind || view.auxError) return null
    // 幕の段（経路を引く・広げる）は、節の列から組み立てる幕のときだけ
    if (kind !== 'double' && !view.curtain) return null
    return { kind, lift: !flat && !!view.auxLift }
  }

  /** 積分の図の行の、通して再生の途中の経路の割合（幕を曲線に沿って伸ばす割合。再生していなければ 1） */
  function storyUpTo(view: PlotItem): number {
    return view.integralOf === undefined ? 1 : (stories.get(view.integralOf)?.state?.upTo ?? 1)
  }

  /** ①② の間はまだ出さない行（経路・領域・今の点と矢印。2 重積分は立体も。ベクトル場の矢印と被積分関数の曲面は出したまま） */
  function storyFadeRows(item: PlotItem, kind: StoryKind): PlotItem[] {
    const rows = integralExtras(item).filter((it) => !it.auxSurfaceRow && it.integralRole !== 'field')
    const view = integralItem(item)
    if (kind === 'double' && view) rows.push(view)
    return rows
  }

  /** 行を割合 f の濃さで描く（f = 1 で元の見た目。行の設定は書き換えず、Viewer に渡す見た目だけ） */
  function fadeRows(rows: PlotItem[], f: number) {
    for (const r of rows) viewerFor(r.id)?.setStyle(r.id, f >= 1 ? r : { ...r, visible: r.visible && f > 0, opacity: r.opacity * f })
  }

  /** 通して再生の状態 s を図に入れる（前のコマから変わった値だけ） */
  function applyStory(item: PlotItem, s: StoryState) {
    const run = stories.get(item.id)
    if (!run) return
    const prev = run.state
    run.state = s
    const view = integralItem(item)
    if (run.lift && s.lift !== prev?.lift) setIntegralLift(item, s.lift)
    if (run.kind !== 'vectorLine' && s.surface !== prev?.surface) {
      item.integralSurface = s.surface
      applySurface(item)
    }
    if (view?.curtain && (s.unroll !== prev?.unroll || s.upTo !== prev?.upTo)) {
      item.integralUnroll = s.unroll
      viewerFor(view.id)?.setCurtain(view.id, s.unroll, s.upTo)
    }
    // 幕の図は、経路を引き終わるまで経路の行を隠す（幕の底の縁が経路を引く）。2 重積分は、領域と立体を ② で濃くする。
    // applySurface が図の行の見た目を入れ直すことがあるので、途中の間は毎コマ入れる
    const f = run.kind === 'double' ? s.upTo : s.upTo >= 1 ? 1 : 0
    if (f < 1 || run.faded !== f) fadeRows(storyFadeRows(item, run.kind), f)
    run.faded = f
    const shown = playingStory[item.id]
    const stage = STORY_STAGE_NAMES[s.stage]
    if (shown && (shown.stage !== stage || shown.waiting !== !run.ready)) playingStory[item.id] = { waiting: !run.ready, stage }
  }

  /** 通して再生に要る行（図・経路・被積分関数の曲面）が描けているか（頼んだ計算が終わり、幕は節の列から組み立ててある） */
  function storyReady(item: PlotItem): boolean {
    const view = integralItem(item)
    if (!view) return false
    const rows = [view, ...integralExtras(item)]
    if (!rows.every((it) => !pendingPlot.has(it.id) && !running.has(it.id) && !again.has(it.id))) return false
    return !view.curtain || view.error !== undefined || viewerFor(view.id)?.curtainArea(view.id) !== undefined
  }

  /** 通して再生を止める。経路の割合と隠していた行は元に戻し、持ち上げ・広げる・濃さは止めた所の値のまま（スライダーで続きを動かせる） */
  function stopStory(item: PlotItem) {
    const run = stories.get(item.id)
    if (!run) return
    stories.delete(item.id)
    delete playingStory[item.id]
    const view = integralItem(item)
    if (view?.curtain) viewerFor(view.id)?.setCurtain(view.id, item.integralUnroll ?? 0, 1)
    fadeRows(storyFadeRows(item, run.kind), 1)
  }

  /**
   * 通して再生（▶。再生中に押すと止める）。進み具合を 1 にし、被積分関数の曲面の行を作り、描けるのを待ってから時間を進める。
   * 最後は ⑤ の状態（広げた図）で止まる（D13）。同じ値を動かす持ち上げ・広げるの ▶ は止め、進み具合・近似・パラメータ・回転の再生は止めない
   */
  function togglePlayStory(item: PlotItem) {
    if (stories.has(item.id)) {
      stopStory(item)
      return
    }
    const st = storyOf(item)
    if (!st) return
    playingLift = playingLift.filter((k) => k !== `integral:${item.id}` && k !== `unroll:${item.id}`)
    let refill = false
    if ((item.integralProgress ?? 1) < 1) {
      playingIntegral = playingIntegral.filter((x) => x !== item.id)
      item.integralProgress = 1
      refill = true
    }
    if (st.kind !== 'vectorLine' && item.integralSurface === undefined) {
      item.integralSurface = 0
      refill = true
    }
    if (refill) updateIntegral(item, 0)
    const run = { ...st, base: 0, last: performance.now(), ready: false }
    stories.set(item.id, run)
    playingStory[item.id] = { waiting: true }
    applyStory(item, storyState(st.kind, 0, 1, st.lift))
    const frame = (now: number) => {
      if (stories.get(item.id) !== run) return
      if (!items.includes(item) || !storyOf(item)) {
        stopStory(item)
        return
      }
      const dt = Math.min(0.1, (now - run.last) / 1000)
      run.last = now
      if (!run.ready) {
        run.ready = storyReady(item)
        if (!run.ready) {
          requestAnimationFrame(frame)
          return
        }
      } else run.base += dt * (item.integralStorySpeed ?? 1)
      const s = storyState(run.kind, run.base, 1, run.lift)
      applyStory(item, s)
      if (s.done) {
        stopStory(item)
        return
      }
      requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }

  /** 通して再生の速さ（½・1・2 倍）。再生中に変えても、そこから速さだけが変わる */
  function setStorySpeed(item: PlotItem, v: number) {
    item.integralStorySpeed = v === 1 ? undefined : v
  }

  /** 行の色の段（IV2。⚙ の「色の段」）を変える（n が無ければなめらか）。計算し直さない */
  function setBands(item: PlotItem, n: number | undefined) {
    item.bands = n
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  /**
   * 図・途中の値・近似を当てる積分を選ぶ（#198。チップ「∫₁」「∫₂」…）。進み具合は 1 に戻し、近似の方法と分割数はそのまま。
   * 前の積分の値が新しい番号と一緒に見えないよう、値は計算し直すまで消しておく
   */
  function setIntegralTarget(item: PlotItem, k: number) {
    if ((item.integralTarget ?? 0) === k) return
    stopStory(item)
    item.integralTarget = k > 0 ? k : undefined
    playingIntegral = playingIntegral.filter((x) => x !== item.id)
    item.integralProgress = 1
    integralValues[item.id] = {}
    delete riemannValues[item.id]
    updateIntegral(item, 0)
  }

  /** 積分の図の進み具合を変える（スライダー・再生） */
  function setIntegralProgress(item: PlotItem, v: number) {
    holdHeights()
    item.integralProgress = Math.min(1, Math.max(0, v))
    // 複素積分の図（文書 6 の Z4）: 途中までの値の列はもうあるので、描き直すだけ（計算エンジンに頼まない）
    if (integralItem(item)?.auxComplex) {
      drawContour(item)
      return
    }
    updateIntegral(item, 0)
  }

  /** 累積関数の図の x₀（#167。決めていなければ横の表示範囲の 3/4 の所） */
  const accumAt = (item: PlotItem) => item.accumAt ?? domain.xmin + 0.75 * (domain.xmax - domain.xmin)

  /** 累積関数の図の x₀ を変える（スライダー・再生。進み具合と同じ道で作り直す） */
  function setAccumAt(item: PlotItem, v: number) {
    holdHeights()
    if (!Number.isFinite(v)) return
    item.accumAt = v
    updateIntegral(item, 0)
  }

  /** 進み具合（累積関数の図なら x₀）を再生している式の id */
  let playingIntegral = $state<number[]>([])
  /** 式の id → 動いている再生の番号（すぐ止めてまた始めても、前の再生が残って 2 倍の速さにならないように） */
  const integralPlays = new Map<number, number>()
  function togglePlayIntegral(item: PlotItem) {
    if (playingIntegral.includes(item.id)) {
      playingIntegral = playingIntegral.filter((x) => x !== item.id)
      return
    }
    // 累積関数の図: x₀ をいつも横の表示範囲の左の端から右の端まで（進み具合は、100% のときだけ 0 から）
    const accum = integralItem(item)?.auxAccum !== undefined
    /** 今の進み具合（0〜1）と、進み具合を入れる */
    const span = () => domain.xmax - domain.xmin
    const get = () => (accum ? (accumAt(item) - domain.xmin) / span() : (item.integralProgress ?? 1))
    const put = (v: number) => (accum ? setAccumAt(item, domain.xmin + v * span()) : setIntegralProgress(item, v))
    if (accum || get() >= 1 - 1e-9) put(0)
    playingIntegral = [...playingIntegral, item.id]
    // 手で動かすときと同じに、毎コマ値を進め、持ち時間に収まる細かさで計算する（shapeChanging）。止まったら細かく計算し直す
    viewer?.setBusy(true)
    const turn = (integralPlays.get(item.id) ?? 0) + 1
    integralPlays.set(item.id, turn)
    let last = performance.now()
    const frame = (now: number) => {
      if (integralPlays.get(item.id) !== turn) return
      if (!playingIntegral.includes(item.id) || !items.includes(item)) {
        playingIntegral = playingIntegral.filter((x) => x !== item.id)
        refine()
        return
      }
      const dt = Math.min(0.1, Math.max(0, now - last) / 1000)
      last = now
      const v = Math.min(1, Math.max(0, get()) + dt / INTEGRAL_PLAY_SECONDS)
      if (v >= 1) playingIntegral = playingIntegral.filter((x) => x !== item.id)
      put(v)
      if (v >= 1) refine()
      else requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }

  /** 式 item の積分をグラフに描く */
  function showIntegral(item: PlotItem) {
    if (integralItem(item) || isAux(item)) return
    items.push(newItem('', { integralOf: item.id, vertical: false }))
    // 添えて描く行は fillIntegral が後ろに足すので、図の行は足した直後に取っておく（最後の行ではない）
    const view = items[items.length - 1]
    fillIntegral(view, item)
    schedule(view, 0)
  }

  /** 「積分を描く」ボタン: 描く・消す */
  function toggleIntegral(item: PlotItem) {
    integralAutoPending.delete(item.id)
    const view = integralItem(item)
    if (view) {
      removeItem(view)
      return
    }
    item.integralProgress = 1
    showIntegral(item)
    // 積分だけの式（値が 1 つの数）は、高さがその値の平面として描かれていて、積分の図を隠す（∫_0^{2π} sin x dx = 0 の平面は、
    // 面積の図とちょうど重なる）。図を出している間は、平面のほうを非表示にする（● でいつでも戻せる。図を消すと表示に戻す）
    // 3D 表示の累積関数の行（y = ∫_0^x …）も同じ: 行は曲面 y = F(x)（縦の壁）で、xz 平面の幕と曲線を隠す（#167）
    // 複素積分（文書 6 の Z4）の行は描く図形が無く、経路と途中までの値・留数の表は行の計算の結果から出すので、隠さない（隠すとスライダーで計算し直さない）
    // 値だけの行（種類「積分の値」）は平面を描かないので隠さない（文書 21 の D11。隠すとスライダーで値を計算し直さない）
    if (item.visible && !integralItem(item)?.auxComplex && ((onlyIntegral(item) && !integralValueRow(item)) || (!flat && integralItem(item)?.auxAccum !== undefined))) {
      toggle(item)
      hiddenForIntegral.add(item.id)
    }
  }

  /** 計算エンジンが「積分の値」とした行（積分で始まる値だけの行。高さの平面を描かない。文書 21 の D11） */
  const integralValueRow = (item: PlotItem) => /^積分の値/.test(item.kind ?? '')

  /**
   * 「∫ 積分を描く」を押した状態で始める行の id（文書 21 の D11）。行を書き換えて積分だけの行になったときに入れ、
   * 計算エンジンの結果が「積分の値」で届いたら図を出して外す。ボタンで図を出し消ししたら外す（押して消した図は出し直さない）。
   * 開いた・サンプルの行は入れない（保存した状態のまま）。保存しない
   */
  const integralAutoPending = new Set<number>()

  /** 結果が届いた行 item が、図を出して始める行なら図を出す（図が作れない積分なら出さない） */
  function integralAutoShow(item: PlotItem) {
    if (!integralAutoPending.has(item.id) || !integralValueRow(item) || item.error) return
    integralAutoPending.delete(item.id)
    if (integralItem(item)) return
    item.integralProgress = 1
    showIntegral(item)
    const view = integralItem(item)
    if (view?.auxError) removeItem(view)
  }

  /** 積分の図を出したときに、図のほうで非表示にした元の式の id（図を消したら、これだけを表示に戻す） */
  const hiddenForIntegral = new Set<number>()

  /** 式が積分だけ（積分記号で始まる）か */
  const onlyIntegral = (item: PlotItem) => /^\s*\\(?:o?i{1,3}nt|intop|smallint)(?![A-Za-z])/.test(item.latex)

  /**
   * 複素積分の図（文書 6 の Z4）: 元の式の計算の結果（item.contour）から、図の行の上に経路・向き・特異点と留数・途中までの値の点と軌跡を描く。
   * 進み具合を動かしても計算し直さない（途中までの値の列は、計算エンジンが一度に作ってある）。図が無ければ消す
   */
  function drawContour(item: PlotItem) {
    const view = integralItem(item)
    if (!viewer || !view) return
    const data = view.auxComplex && !item.error ? item.contour : undefined
    const drawing = data && !anyLog(logNow()) ? contourDrawing(data, item.integralProgress ?? 1, Math.max(domain.xmax - domain.xmin, domain.ymax - domain.ymin)) : undefined
    if (drawing && item.integralArrows === false) drawing.arrows = []
    viewerFor(view.id)?.setContour(view.id, drawing, item.color)
  }

  /** 元の式・範囲の欄が書き換えられたとき: 描いている積分を作り直す（積分が無くなったら消す） */
  /** 積分の図の、計算の頼みに入るもの（同じなら、頼み直しても同じ図） */
  const integralLook = (v: PlotItem) => JSON.stringify([v.latex, v.hidden, v.opacity, v.valueColor, v.heightColor, v.heightRangeOf, v.curtain, v.complexMode, v.grid, v.bands, v.under, v.lineWidth])

  /** `ifMoved` なら、図の中身が変わったときだけ頼む（使っている値が変わった行は、呼ぶ側が頼む） */
  function updateIntegral(item: PlotItem, delay = 200, ifMoved = false) {
    const view = integralItem(item)
    if (!view) return
    if (!hasIntegral(item.latex)) {
      removeItem(view)
      return
    }
    const before = ifMoved ? integralLook(view) : ''
    fillIntegral(view, item)
    if (view.latex === '') viewerFor(view.id)?.removePlot(view.id)
    if (!ifMoved || view.error || integralLook(view) !== before) schedule(view, delay)
  }

  /**
   * 線積分の幕（IV4）の面積が、積分の値と 10⁻³（値が 1 より大きければ値の 10⁻³ 倍）を超えてずれているか（節は曲線の形で細かくなり、
   * 高さの変化では細かくならない。速く振動する高さで面積がずれる。6 章）。幕と値が同じ図（同じ式・同じ途中までの積分）のときだけ比べる
   */
  function curtainApprox(view: PlotItem, val: { partial?: string; value?: number } | undefined): boolean {
    const a = view.auxCurtainArea
    if (!view.curtain || !a || a.latex !== view.latex || val?.value === undefined || val.partial !== view.auxPartial) return false
    return Math.abs(a.area - val.value) > 1e-3 * Math.max(1, Math.abs(val.value))
  }

  /**
   * 「矢印」を非表示にした積分が使っている、ベクトル場の定義の行（F(x, y, z) = …）。場の矢印が経路を隠すので、一緒に消す。
   * 行の表示の印は変えない（「表示」に戻せば、元のとおり）
   */
  const quietFields = $derived.by(() => {
    const rows = items.filter((it) => it.integralArrows === false && integralItem(it)).map((it) => engineTextOf(it.latex, it.view) ?? '')
    if (rows.length === 0) return new Set<number>()
    const names = new Set(rows.flatMap((t) => t.match(/[\p{L}_][\p{L}\p{N}_]*/gu) ?? []))
    // 矢印つきの名前は、波括弧で包まれて来る（{vec_F} (x,y,z)=…）
    const name = (it: PlotItem) => /^\s*\{?([\p{L}_][\p{L}\p{N}_]*)\}?\s*(?:\([^()=]*\)\s*)?=/u.exec(engineTextOf(it.latex, it.view) ?? '')?.[1]
    return new Set(items.filter((it) => !isAux(it) && /ベクトル場/.test(it.kind ?? '') && it.field?.draw !== 'lic' && names.has(name(it) ?? '')).map((it) => it.id))
  })
  let quieted: ReadonlySet<number> = new Set()
  $effect(() => {
    const now = quietFields
    untrack(() => {
      const changed = [...new Set([...quieted, ...now])].filter((id) => quieted.has(id) !== now.has(id))
      quieted = now
      viewer?.setQuietFields(now)
      paneCtx?.viewer?.setQuietFields(now)
      for (const it of items) if (changed.includes(it.id)) viewerFor(it.id)?.setStyle(it.id, it)
    })
  })

  /** 式の id → 描いている積分の色・説明・誤り（描いていない式は入れない） */
  const integralViews = $derived(
    Object.fromEntries(
      items.flatMap((it) => {
        if (it.integralOf === undefined || it.integralRole !== undefined) return []
        const source = items.find((x) => x.id === it.integralOf)
        const extras = source ? integralExtras(source) : []
        const val = source ? integralValues[source.id] : undefined
        return [
          [
            it.integralOf,
            {
              color: it.color,
              // 定義されない x₀ では矢印（接線）が無いが、動かしている棒がずれないように、選ぶ行は残す
              arrows: (it.auxArrows || it.auxAccum?.defined === false) && source ? source.integralArrows !== false : undefined,
              note: curtainApprox(it, val) ? `${it.auxNote ?? ''}。幕は近似です（節の間を直線でつないだ幕の面積が、積分の値と 0.1% 以上ずれています）` : it.auxNote,
              error: it.auxError ?? it.error,
              sweep: it.auxSweep,
              // 複素積分（Z4）: 途中までの値と積分の値・留数定理の和（元の行の計算の結果から）
              contour: it.auxComplex && source
                ? (() => {
                    const c = source.contour
                    const p = source.integralProgress ?? 1
                    return {
                      partial: c ? partialText(c, p) : undefined,
                      value: c ? complexText(c.value, 10) : undefined,
                      theorem: c?.theorem ? complexText(c.theorem, 10) : undefined,
                      closed: c?.closed ?? false,
                      missing: c !== undefined && c.partial.length === 0,
                    }
                  })()
                : undefined,
              field: it.auxField ? { look: volumeLookOf(it), scale: it.shownScale } : undefined,
              valueColor: it.auxColorChoice ? !!it.valueColor && !it.curtain : undefined,
              colorScale: it.valueColor && it.auxFlatten?.kind !== 'stretch' ? it.auxColorScale : undefined,
              bands: it.valueColor ? it.bands : undefined,
              lift: it.auxLift && !flat && source ? (source.integralLift ?? 1) : undefined,
              liftPlaying: source ? playingLift.includes(`integral:${source.id}`) : false,
              // 幕を広げる（IV5）: 幕の図のとき（値の色・平面の上に無い曲線では幕が無いので出さない）
              unroll: it.curtain && it.auxCurtain && source
                ? {
                    mu: source.integralUnroll ?? 0,
                    playing: playingLift.includes(`unroll:${source.id}`),
                    inPlane: it.auxCurtain.inPlane,
                    flat,
                    length: val?.length,
                    lengthError: val?.lengthError,
                  }
                : undefined,
              // 被積分関数の曲面の濃さと通して再生（IV6）
              surface: it.auxSurface && source ? (source.integralSurface ?? 0) : undefined,
              // 面積分の曲面を平らに広げる（IV8）: 媒介変数で書いた曲面のとき
              flatten: it.auxFlatten && source
                ? {
                    s: source.integralFlatten ?? 0,
                    playing: playingLift.includes(`flatten:${source.id}`),
                    kind: it.auxFlatten.kind,
                    stretchMax: it.auxFlatten.kind === 'stretch' ? it.auxColorScale : undefined,
                  }
                : undefined,
              story:
                source && it.auxStory && (it.auxStory === 'double' || it.curtain)
                  ? { playing: playingStory[source.id] !== undefined, speed: source.integralStorySpeed ?? 1, stage: playingStory[source.id]?.stage, waiting: playingStory[source.id]?.waiting }
                  : undefined,
              // 2 重積分の薄切り（IV7）: 断面積の値と小さなグラフ（出せない範囲なら説明だけ）
              section: it.auxSection && source
                ? 'area' in it.auxSection
                  ? (() => {
                      const sc = sectionCurves[source.id]
                      const at = it.auxSection.at
                      return {
                        variable: it.auxSection.variable,
                        at,
                        formula: it.auxSection.formula,
                        xs: sc?.xs ?? [],
                        ys: sc ? sc.ys.map((y) => y ?? null) : [],
                        value: sc?.at === at ? sc.value : undefined,
                        valueError: sc?.at === at ? sc.valueError : undefined,
                        error: sc && sc.failed === sc.xs.length && sc.valueError ? it.auxSection.cannot : undefined,
                      }
                    })()
                  : { variable: it.auxSection.variable, at: 0, xs: [], ys: [], error: it.auxSection.error }
                : undefined,
              progress: source?.integralProgress ?? 1,
              playing: source ? playingIntegral.includes(source.id) : false,
              value: val?.value,
              valueError: val?.error,
              whole: val?.whole,
              parts: it.auxParts ? val?.parts : undefined,
              accum: it.auxAccum && source
                ? {
                    at: it.auxAccum.at,
                    min: Math.min(domain.xmin, it.auxAccum.at),
                    max: Math.max(domain.xmax, it.auxAccum.at),
                    reversed: it.auxAccum.reversed,
                    defined: it.auxAccum.defined,
                    formula: it.auxAccum.formula,
                    slope: it.auxAccum.slopeValue,
                    integrandAt: it.auxAccum.integrandAt,
                  }
                : undefined,
              legend: [
                ...extras.map((x) => ({ color: x.color, label: x.auxNote ?? '', error: x.error, off: false })),
                ...(it.auxMuted ?? []).map((m) => ({ ...m, error: undefined, off: true })),
              ],
              target: it.auxTarget,
              riemann: (() => {
                // 1 変数の定積分だけ、近似の操作を出す（選んでいる積分が 1 変数の定積分のとき。累積関数の図は今の x₀ で）
                const probe = source ? riemannDisplay(source.latex, 'left', 4, source.integralTarget ?? 0, accumAt(source)) : null
                if (!probe || 'error' in probe) return undefined
                const rv = riemannValues[source!.id]
                return { method: source!.riemann?.method ?? null, n: source!.riemann?.n ?? 8, ...(source!.riemann ? rv : {}) }
              })(),
            },
          ],
        ]
      }),
    ) as Record<number, IntegralViewInfo>,
  )

  function setColor(item: PlotItem, color: string) {
    item.color = color
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  /** 図が使っている値の色が変わった（式の下の帯） */
  function tellScale(id: number, s: DrawnScale | null) {
    const it = items.find((x) => x.id === id)
    if (it) it.shownScale = s ?? undefined
  }
  /** 値で塗る図の配色（どの図でも同じ選び方）。計算し直さない */
  function setValueColors(item: PlotItem, c: ValueColors | undefined) {
    item.valueColors = c
    restyle(item)
  }
  /** 見た目だけを変えた行を描き直す。体積分の図の行には、元の式の設定を写す */
  function restyle(item: PlotItem) {
    viewerFor(item.id)?.setStyle(item.id, item)
    const view = integralItem(item)
    if (!view?.auxField) return
    fieldLook(view, item)
    viewerFor(view.id)?.setStyle(view.id, view)
  }
  function fieldLook(view: PlotItem, item: PlotItem) {
    view.volumeLook = item.volumeLook ?? 'shells'
    view.cutDepth = item.cutDepth
    view.valueColors = item.valueColors
    if (sightOf(item.view) || sightOf(view.view)) view.view = patchView(view.view, { [SIGHT]: sightOf(item.view) ?? undefined })
  }
  /** ［3 断面］の十字を動かす小窓を、一緒に開け閉めする */
  function showSlices(item: PlotItem, on: boolean) {
    const { [TRIPLE_ON]: _, ...rest } = item.view ?? {}
    item.view = on ? { ...rest, [TRIPLE_ON]: true } : rest
  }
  /** 値の格子の描き方（切り欠き・霧）。同じ格子を使うので、計算し直さない */
  function setVolumeLook(item: PlotItem, look: VolumeLook) {
    if ((item.volumeLook === 'slices') !== (look === 'slices')) showSlices(item, look === 'slices')
    item.volumeLook = look
    // 見せ方を選んだら、奥行きをまとめるのはやめる
    if (sightOf(item.view)) return setView(item, { [SIGHT]: undefined })
    restyle(item)
  }
  function setCutDepth(item: PlotItem, v: number) {
    item.cutDepth = Math.min(1, Math.max(0, v))
    restyle(item)
  }

  /** 値の塗りの色の範囲を手で決める（undefined なら自動に戻す）。計算し直さずに描き方だけ変える（文書 10 の 2.6） */
  function setPaintRange(item: PlotItem, range: [number, number] | undefined) {
    item.paintRange = validRange(range)
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  function setOpacity(item: PlotItem, opacity: number) {
    item.opacity = opacity
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  function setBackColor(item: PlotItem, color: string | undefined) {
    item.backColor = color
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  function setLineWidth(item: PlotItem, width: number) {
    item.lineWidth = width
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  function setRange(item: PlotItem, name: string, side: 0 | 1, value: string) {
    item.ranges[name][side] = value
    // 範囲を後ろの括弧に書いた媒介変数の行（AB3）は、行の括弧も書き直す（行と欄が食い違わないように。空の欄は書き直さない）
    const row = paramRangeRow(item.latex)
    if (row && name in row.ranges && value.trim() !== '') {
      const latex = withParamRanges(item.latex, { [name]: item.ranges[name] })
      if (latex !== null) {
        const next = paramRangeRow(latex)
        if (next) item.rangeRowSynced = JSON.stringify(next.ranges)
        setLatex(item, latex)
        return
      }
    }
    schedule(item, 300)
  }

  /** 行の後ろの括弧の範囲（AB3）を、変わっていれば行の範囲の欄へ写す */
  function syncRangeRow(item: PlotItem, row: ParamRangeRow) {
    const key = JSON.stringify(row.ranges)
    if (item.rangeRowSynced === key) return
    item.rangeRowSynced = key
    // 写像の行の範囲を r・θ で書いたら、範囲の欄も極座標に
    if (row.polar !== undefined && (item.conformal?.polar ?? false) !== row.polar) item.conformal = { ...item.conformal, polar: row.polar || undefined }
    for (const [name, r] of Object.entries(row.ranges)) item.ranges[name] = [...r]
  }

  /** 範囲の欄に、行に書いた媒介変数の名前を出す（付け替えた名前だけ。AB3） */
  function rangeLabelsOf(item: PlotItem): Record<string, string> | undefined {
    // 多変数関数の定義の行の［曲面］（multiRow.ts）
    const multi = item.multiRow ? multiSourceOf(item.latex) : null
    if (multi?.args.length === 1) return { t: multi.args[0] }
    if (multi && item.multiRow?.view === 'surface' && !item.multiRow.norm) return { u: multi.args[0], v: multi.args[1] }
    const joint = jointed.joints.get(item.id)
    if (joint) return Object.fromEntries([...joint.figure.fields].filter(([n, k]) => n !== k).map(([n, k]) => [k, n.replace(/^\\/, '')]))
    const row = /[<>]|\\(?:le|ge|lt|gt|in)/.test(item.latex) ? paramRangeRow(item.latex) : null
    if (!row) return undefined
    const out = Object.fromEntries(Object.entries(row.written).filter(([k, w]) => w !== k).map(([k, w]) => [k, w.replace(/^\\/, '')]))
    return Object.keys(out).length > 0 ? out : undefined
  }

  function setLayers(item: PlotItem, layers: number) {
    item.layers = Math.max(1, Math.round(layers))
    schedule(item, 0)
  }

  /** 描画の方法を変えたとき: 計算し直して、届いた結果で描き方を決め直す */
  function setRender(item: PlotItem, mode: RenderMode) {
    item.render = mode
    schedule(item, 0)
  }

  /** 測地線の欄を計算エンジン用にする（描かないなら空の文字列。空欄は既定の値。計画 N3） */
  function geodesicFor(item: PlotItem): string {
    const g = item.geodesic
    if (!g) return ''
    const text = (s: string | undefined) => (!s || s.trim() === '' ? '' : latexToText(s))
    const n = item.geodesicVars?.length ?? g.start.length
    const start = Array.from({ length: n }, (_, k) => text(g.start[k]))
    return [...start, text(g.theta), text(g.length)].join('\n')
  }

  /** 測地線を描く・やめる、欄を変えたとき（計算し直す） */
  function setGeodesic(item: PlotItem, g: PlotItem['geodesic']) {
    item.geodesic = g
    schedule(item, 0)
  }

  /** 曲率の色分けを変えたとき（頂点の値は計算エンジンが求めるので、計算し直す） */
  function setCurvature(item: PlotItem, mode: CurvatureMode | undefined) {
    item.curvature = mode
    schedule(item, 0)
  }

  /** 極小曲面の格子（長方形・極）を変えたとき（文書 4 の J0） */
  function setWeierstrassPolar(item: PlotItem, on: boolean) {
    item.weierstrassPolar = on || undefined
    schedule(item, 0)
  }

  /** なぞって描いている周転円の行（文書 4 の E2。描いていなければ null） */
  let drawingFor = $state<number | null>(null)

  /**
   * 周転円の行の「✎ なぞって描く」（文書 4 の E2）。押すと 2D 表示が描く状態になり、指を離すと、なぞった点を
   * 間引いて（表示範囲の 2 × 10⁻³ 倍・256 点まで）点のリストの定義の行 P_k を足し、周転円の行の γ をその名前にする
   */
  function toggleFreehand(item: PlotItem) {
    if (!viewer) return
    if (drawingFor !== null) {
      const same = drawingFor === item.id
      viewer.stopFreehand()
      drawingFor = null
      if (same) return
    }
    const ok = viewer.startFreehand((raw) => {
      drawingFor = null
      if (!items.includes(item)) return
      const span = Math.max(domain.xmax - domain.xmin, domain.ymax - domain.ymin)
      const pts = simplifyFreehand(raw, 2e-3 * span, 256)
      if (pts.length < 3) return // 線になっていない（押しただけ）
      const taken = items.map((it) => /^\s*P_\{?(\d+)\}?\s*=/.exec(it.latex)).filter((m) => m !== null).map((m) => `P_${m![1]}`)
      const name = freeListName(taken)
      const replaced = replaceEpicycleCurve(item.latex, name)
      if (replaced === null) return
      const k = items.indexOf(item)
      const def = newItem(`${name}=${pointsToLatex(pts, digitsFor(span))}`, { folder: item.folder })
      items.splice(k, 0, def)
      item.latex = replaced
      schedule(def, 0)
      schedule(item, 0)
    })
    if (ok) drawingFor = item.id
  }

  // 2D 表示をやめたら、なぞって描く状態も終える
  $effect(() => {
    if (!flat && drawingFor !== null) {
      viewer?.stopFreehand()
      drawingFor = null
    }
  })

  /** 軌跡の行の残像を残すか（文書 6 の L2。オフにしたら今の残像も消す） */
  function setLocusTrail(item: PlotItem, on: boolean) {
    item.locusTrail = on ? undefined : false
    if (!on) viewerFor(item.id)?.clearParamTrail(item.id)
  }

  /** 軌跡の行の作図の線（名前付きの点と線分）を描くか（計算し直さない） */
  function setLocusConstruction(item: PlotItem, on: boolean) {
    item.locusConstruction = on ? undefined : false
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  /** 軌跡の方程式を求めるか（文書 6 の L4。オフにしたら式の下の方程式も消す） */
  function setLocusEquation(item: PlotItem, on: boolean) {
    item.locusEquation = on ? undefined : false
    if (!on) item.locusEquationResult = undefined
    schedule(item, 0)
  }

  /** 周転円の並べ方（半径の大きい順・k の順）を変えたとき（文書 4 の E1・D14） */
  /**
   * 脱出時間の図の ⚙（文書 3 の F2・D3）。脱出半径は計算エンジンに渡すので頼み直す（GPU の描き方では GLSL は同じで uniform だけが変わる）。
   * 色の周期・ずれ・内側の色は見た目だけ（計算し直さない）
   */
  function setFractal(item: PlotItem, patch: FractalOptions) {
    // 点の数を変える前の値（描けなかったら戻す。文書 3 の F5 の決めたこと 3）
    if ('grid' in patch) iteratePrevGrid.set(item.id, iterateGrid(item.fractal?.grid))
    if ('grid' in patch || 'box' in patch || 'motion' in patch) iterateNote(item, undefined)
    item.fractal = savedFractal({ ...item.fractal, ...patch })
    // 見せ方を固定に戻したら再生を止める
    if ('motion' in patch && !patch.motion) playingIterate = playingIterate.filter((x) => x !== item.id)
    viewerFor(item.id)?.setStyle(item.id, item)
    // 脱出半径は計算エンジンに渡す。GLSL に移せない式は、見せ方・範囲・数でも計算し直す（固定の予備の画像 ⇄ 前もって計算する軌道）
    const cpu = item.iterateState?.cpu === true
    // 2 変数のニュートン法の曲線の切り替え（F6 の 2）も計算エンジンが曲線を作るので描き直す
    // 深い拡大で回数を深さに合わせて増やす（K4・D9）も計算エンジンに渡すので、深い拡大の間なら描き直す
    if ('radius' in patch || 'curves' in patch || ('deepIter' in patch && deepFrame) || (cpu && ('motion' in patch || 'grid' in patch || 'box' in patch))) schedule(item, 0)
  }

  // ---- 反復の写像で点の群を動かす（文書 3 の F5。lib/iterateMaterial.ts）----

  /** 点の数を変える前の値（式の番号 → [横, 縦]） */
  const iteratePrevGrid = new Map<number, [number, number]>()

  /** 点の群の知らせ（点の数を戻した理由など）を書く・消す */
  function iterateNote(item: PlotItem, note: string | undefined) {
    if (!item.iterateState) return
    const { note: _old, ...rest } = item.iterateState
    item.iterateState = note ? { ...rest, note } : rest
  }

  /**
   * 点の群を描けなかった（GPU のテクスチャ・メモリが取れない・WebGL の文脈が失われた）: 点の数を前の値（無ければ既定）に戻し、理由を出す。
   * 戻す値が今と同じなら何もしない（false）
   */
  function iterateFailed(item: PlotItem, reason: string): boolean {
    const now = iterateGrid(item.fractal?.grid)
    const prev = iteratePrevGrid.get(item.id) ?? iterateGrid(undefined)
    iteratePrevGrid.delete(item.id)
    if (prev[0] === now[0] && prev[1] === now[1]) {
      iterateNote(item, reason)
      return false
    }
    item.fractal = savedFractal({ ...item.fractal, grid: prev })
    item.error = undefined
    iterateNote(item, `${reason}。点の数を ${prev[0]} × ${prev[1]} に戻しました`)
    viewerFor(item.id)?.setStyle(item.id, item)
    schedule(item, 0)
    return true
  }

  /** 回数 t を変える（uniform だけ。計算し直さない） */
  function setIterateT(item: PlotItem, t: number) {
    holdHeights()
    const max = item.iterateState?.max ?? 0
    item.fractal = savedFractal({ ...item.fractal, t: Math.min(max, Math.max(0, t)) })
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  /** 回数 t を再生している行 */
  let playingIterate = $state<number[]>([])
  /** 結果が届いたら回数 t の ▶ を始める行（サンプルの playIterate。文書 3 の I2） */
  const playIterateOnArrive = new Set<number>()

  /** 前に 3D のフラクタルに合わせた表示範囲（利用者が変えていなければ、べき p を変えたときに合わせ直す） */
  let deFitted: Domain | undefined
  /** 3D のフラクタルを打っただけのとき、表示範囲を図形の箱 [-h, h]³ に合わせる（lib/deFit.ts。ほかに描く式があれば変えない） */
  function fitDe(item: PlotItem, half: number) {
    const fractal3d = (it: PlotItem) => /^(メンガーのスポンジ|マンデルバルブ)/.test(it.kind ?? '')
    const others = listed().some((it) => it !== item && it.visible && !it.param && !it.def && !it.error && it.latex.trim() !== '' && !fractal3d(it))
    const next = deFitDomain(domain, half, deFitted, others)
    // 表示範囲を式で決めている（文書 20 の PF0）なら、利用者が決めた範囲なので合わせない
    if (!next || Object.keys(fieldExprs).some((k) => domainKeyOf(k))) return
    domain = next
    deFitted = { ...next }
    domainError = ''
    viewer?.setDomain(viewerDomain(), true)
    updateSpaceRangeErrors()
    replotAll(0)
  }

  /** 回数 t の再生（1 回あたり 0.5 秒で N まで進めて止まる。N にいるときは 0 から） */
  function togglePlayIterate(item: PlotItem) {
    if (playingIterate.includes(item.id)) {
      playingIterate = playingIterate.filter((x) => x !== item.id)
      return
    }
    const max = item.iterateState?.max ?? 0
    if (iterateT(item.fractal, max) >= max) setIterateT(item, 0)
    playingIterate = [...playingIterate, item.id]
    if (playingIterate.length > 1) return
    let last = performance.now()
    const frame = (now: number) => {
      if (playingIterate.length === 0) return
      const dt = Math.min(0.1, (now - last) / 1000)
      last = now
      for (const id of playingIterate) {
        const it = items.find((x) => x.id === id)
        if (!it || !it.iterateState) {
          playingIterate = playingIterate.filter((x) => x !== id)
          continue
        }
        const m = it.iterateState.max
        const v = Math.min(m, iterateT(it.fractal, m) + dt / ITERATE_SECONDS_PER_STEP)
        setIterateT(it, v)
        if (v >= m) playingIterate = playingIterate.filter((x) => x !== id)
      }
      if (playingIterate.length > 0) requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }

  // ---- マンデルブロ集合の点 c のジュリア集合の小窓（文書 3 の F4。lib/juliaWindow.ts）----

  /** 小窓を出す式: 2D 表示で、⚙ の「ジュリア集合の小窓」を入れた、見えている・使える行の最初の 1 つ */
  const juliaItem = $derived(
    flat && !viewerError ? items.find((it) => it.visible && !it.error && it.juliaAvailable && it.fractal?.julia === true) : undefined,
  )
  /** 小窓の大きさ（CSS px）と右下からの位置。SL7 の隅の図がある場面では、その上に置く（隅の図を畳んでも動かない） */
  const juliaBox = $derived.by(() => {
    const { w, h } = juliaSize(narrowNow)
    return { w, h, right: JULIA_MARGIN, bottom: JULIA_MARGIN + (insetActive ? insetPx + INSET_MARGIN : 0) }
  })
  /** カーソルに追従している c（Viewer が知らせる。小窓の上の値） */
  let juliaHoverC = $state<[number, number]>([...JULIA_START_C])
  /** 小窓の上に書く c */
  const juliaShownC = $derived(juliaItem?.fractal?.juliaC ?? juliaHoverC)

  /** 小窓の点 c を固定する（undefined でカーソルに追従に戻す）。保存し、取っ手（印）を置き直す。GLSL は作り直さない（uniform だけ） */
  function setJuliaC(item: PlotItem, c: [number, number] | undefined) {
    const next = { ...item.fractal }
    if (c) next.juliaC = c
    else delete next.juliaC
    item.fractal = savedFractal(next)
    refreshHandles(item)
  }

  $effect(() => {
    const it = juliaItem
    const fixed = it?.fractal?.juliaC
    viewer?.setJuliaWindow(it ? { id: it.id, fixed: fixed ? [fixed[0], fixed[1]] : null, ...juliaBox } : null)
  })
  // 小窓を出す式が変わったとき（入れた・切った・2D ⇄ 3D）: 固定した点の取っ手を出す・消す
  let juliaHandleId: number | null = null
  $effect(() => {
    const id = juliaItem?.id ?? null
    if (id === juliaHandleId) return
    const before = juliaHandleId
    juliaHandleId = id
    for (const k of [before, id]) {
      const it = k === null ? undefined : items.find((x) => x.id === k)
      if (it) untrack(() => refreshHandles(it))
    }
  })

  /** 小窓の中のホイール（拡大縮小）。グラフの視点には渡さない */
  function juliaWheel(e: WheelEvent) {
    e.preventDefault()
    const el = e.currentTarget as HTMLElement
    const r = el.getBoundingClientRect()
    viewer?.zoomJulia(Math.exp(e.deltaY * 0.002), (e.clientX - r.left) / r.width, 1 - (e.clientY - r.top) / r.height)
  }

  /** 小窓の上に書く c の値（c = −0.745 + 0.113i） */
  function juliaLabel(c: [number, number]): string {
    const f = (v: number) => (Math.abs(v) < 5e-4 ? '0' : v.toFixed(3).replace('-', '−'))
    const im = Math.abs(c[1]) < 5e-4 ? '' : `${c[1] < 0 ? ' − ' : ' + '}${Math.abs(c[1]).toFixed(3)}i`
    return `c = ${f(c[0])}${im}`
  }

  // ---- パラメータの平面の小窓（文書 18 の PP1。lib/paramPane.ts）----
  // 点の行の ⚙「この点で小窓を動かす」を入れると、点が使う文字（束ねた文字）を使う行を、右下の小窓（2 つ目の Viewer。自前のキャンバス）に出す。
  // 小窓の行は、ふつうの行と同じ道（replotNow）で頼み、描く先（target・viewerFor）と表示範囲（小窓の FlatCompute）・細かさ（1/2）・矢印の本数だけを替える。
  // 値はスライダーの 1 つだけ（D3）なので、スライダー・点のドラッグ・▶ は今のまま小窓の行も頼み直す。追従は PP2、保存は PP3（今は開き直すと切）

  /** 取っ手の動かせる文字が変わった回数（取っ手は Viewer が持っていて $state でないので、小窓を出す点・束ねた文字を決め直す合図にする） */
  let handlesRev = $state(0)
  const handleSigs = new Map<number, string>()
  /**
   * 行の動かせる取っ手（最後に置いたもの）。小窓を出す点はこれで決める。Viewer の取っ手（handlesOf）は、結果が届くたびに一度空になってから
   * 同じものが置き直されるので、その間に決め直すと「点が無い」になり、文字が同じなので合図も出ずに小窓が閉じたままになった
   */
  const paneHandles = new Map<number, Handle[]>()
  /** 行の取っ手を置いた: 動かせる取っ手の文字が変わっていれば合図を出す */
  function notePaneHandles(id: number, list: readonly Handle[]) {
    paneHandles.set(id, list.filter(movable))
    const sig = list.filter(movable).map((h) => (h.kind === 'along' ? h.param : h.params.join(','))).join('|')
    if ((handleSigs.get(id) ?? '') === sig) return
    if (sig) handleSigs.set(id, sig)
    else handleSigs.delete(id)
    handlesRev++
  }
  /** 小窓を出す点の行（2D・3D によらない） */
  const paneHostItem = $derived.by(() => {
    void handlesRev
    return paneHost(items, (id) => paneHandles.get(id) ?? [])
  })
  /** 束ねた文字（小窓を出す点の動かせる取っ手の文字） */
  const paneBound = $derived.by(() => {
    void handlesRev
    return paneHostItem ? boundNames(paneHandles.get(paneHostItem.id) ?? []) : []
  })
  /** 出す場所を決めるときの図の様子（文書 25 の FV14a）: 点の ⚙ を切ってあるか（小窓を選んだ行だけでは開き直さない）・本体が 3D 表示か */
  const paneState = $derived.by(() => {
    void handlesRev
    return { closed: !paneHostItem && paneClosed(items, (id) => paneHandles.get(id) ?? []), view3d: !flat }
  })
  /** 行の出す場所（小窓を作れたかによらない。⚙ の行・小窓を出すかを決める） */
  const placeWant = (item: PlotItem) => placeOf(item, paneHostItem, paneBound, mapPlace(item), paneState)
  /** 小窓の行のうち見えているもの */
  const paneShown = $derived(items.filter((it) => it.visible && placeWant(it) === 'pane'))
  /** 小窓に写した先を出す写像の行（文書 25 の FV14b。無ければ undefined） */
  const imageItem = $derived(imageRow(items))
  /** 小窓の範囲・大きさの欄を持つ行: 小窓を出す点の行。無ければ小窓を選んだ行のどれか 1 つ（もう 1 つの図。文書 25 の FV14a） */
  const paneOwner = $derived(paneHostItem ?? (panePending(items) ? undefined : (imageItem ?? paneSettingsRow(items, (it) => it.place === 'pane' && placeWant(it) === 'pane'))))
  let imageLayer = $state<ReturnType<typeof ImagePaneLayer> | null>(null)
  /** 点 1 つの行の、本体に描いた場所（小窓の点を、本体の点と同じコマで動かすため） */
  const drawnPoints = new Map<number, [number, number] | null>()
  // 写した先の絵の部品ができたら、もう描いてある行を渡す
  $effect(() => {
    const layer = imageLayer
    if (layer) untrack(() => layer.start(viewRect, paneCtx?.viewRect ?? null, [...drawnPoints].filter(([id]) => items.some((it) => it.id === id))))
  })
  /** 小窓を作れなかった点の行と理由（点の ⚙ の下に出す。⚙ を切ると消える。PP0 の測定から足したこと 5） */
  let paneError = $state<{ id: number; text: string } | null>(null)
  /** 小窓を出すか（小窓を出す点か、小窓を選んだ見えている行がある。2D・3D のどちらの表示でも、小窓の中は 2D。作れなかったら出さない） */
  const paneOpen = $derived(!viewerError && !!paneOwner && paneError?.id !== paneOwner.id)
  /** 小窓の Viewer の入れ物（枠の中の専用の div。Viewer の dispose が入れ物を空にするので、札・× は入れ物の外に置く） */
  let paneEl = $state<HTMLDivElement | null>(null)
  /** 小窓の大きさと位置: 右下（SL7 の隅の図・F4 の小窓があればその上）。図の高さに収まらなければ左下（D9） */
  const paneBoxNow = $derived.by(() => {
    const below = (insetActive ? insetPx + INSET_MARGIN : 0) + (juliaItem ? juliaBox.h + JULIA_MARGIN : 0)
    return paneBox(paneOwner?.pane?.size ?? 's', narrowNow, below, viewerH)
  })
  /** 法線の写す先の小窓（文書 30 の DF6）を出す行と、その場所（ほかの小窓があれば、その上に積む） */
  const sphereItem = $derived(flat ? undefined : sphereRow(items))
  const sphereBoxNow = $derived.by(() => sphereBox(narrowNow, paneOpen && paneBoxNow.right !== undefined ? paneBoxNow.bottom + paneBoxNow.h : 0, viewerH))
  // ---- 3 つの断面（文書 30 の DF12。lib/tripleSlices.ts・views/TripleSlices.svelte）: 行と頼みの元を渡し、十字を書き込む口だけ ----
  /** 断面を出す行（⚙「3 つの断面」を入れた、見えている行）。無ければ部品ごと無いので、何も計算しない */
  const sliceRows = $derived(viewerError ? [] : slicedRows(items))
  /** 断面を出す行の、本体の頼みが変わった回数 */
  let sliceRev = $state(0)
  const sliceParams = $derived(Object.fromEntries(Object.entries(currentParams()).map(([k, v]) => [k, v.re])))
  /** 行の最後の頼みを、傾き・平面の巡回・座標面を外した形にする（1 枚の断面の頼みに直す前） */
  function sliceBase(item: PlotItem): PlotRequest | null {
    const b = poiBase.get(item.id)
    if (!b) return null
    const own = untiltedSpace.get(item.id) ?? b.space
    return { ...b, coord: b.surface?.same ? coordRequest(item) : b.coord, space: { ...own, axes: [...space.axes], perspective: perspectiveDistance(hiddenDepth(), domain) } }
  }
  /** 十字を at に: 断面を出す全部の行の ⚙ に書く。欄をスライダーの名前に結んだ座標は、スライダーを動かす */
  function setSliceCross(at: P3) {
    const sliderName = (latex: string) => items.find((it) => it.param && !it.error && latexName(it.param.name) === latex.trim())?.param?.name ?? null
    for (const row of sliceRows) {
      const { patch, sliders } = crossWrites(row, at, domain, sliderName)
      for (const [name, v] of Object.entries(sliders)) {
        const s = items.find((it) => it.param?.name === name && !it.error)
        if (s && sliderValue(v, s.slider) !== s.param!.re) setParam(s, v, 0)
      }
      if (Object.keys(patch).length > 0) setViewByHand(row, patch)
    }
  }
  // ---- 体積の図の、押した視線の上の値（lib/sight.ts・views/SightCard.svelte） ----
  /** 行の値の図を描いている行（3 重積分の行では、図のために足した行）。値の図でなければ undefined */
  function sightPlot(item: PlotItem): PlotItem | undefined {
    if (hasSight(item)) return item
    const view = integralItem(item)
    return view?.auxField && hasSight(view) ? view : undefined
  }
  const sightCard = $derived.by(() => {
    if (flat || viewerError) return null
    const item = items.find((it) => it.visible && !it.param && it.integralOf === undefined && rayOf(it.view) && sightPlot(it))
    const plot = item && sightPlot(item)
    return item && plot ? { item, plot, ray: rayOf(item.view)! } : null
  })
  /** 値の図を押した: その視線を行に覚える（札は 1 つだけ） */
  function openSight(id: number, s: { eye: readonly number[]; dir: readonly number[] }) {
    const plot = items.find((it) => it.id === id)
    const item = plot && (items.find((it) => it.id === plot.integralOf) ?? plot)
    if (!item || !sightPlot(item)) return
    for (const it of items) if (it !== item && rayOf(it.view)) setView(it, rayPatch(null))
    setView(item, rayPatch(rayFrom(s.eye, s.dir, domain)))
  }
  /** 小窓の値の札（(p, q) = (0.50, −1.20)）。点の行が無ければ、小窓の行が使うスライダーの値（無ければ空で、札を出さない） */
  const paneLabelText = $derived.by(() => {
    const params = currentParams()
    const names = paneHostItem ? paneBound : paneLabelNames(paneShown, items.flatMap((it) => (it.param && (!it.slider.stack || it.slider.stackAt) && !it.slider.complex ? [it.param.name] : [])))
    return paneHostItem || names.length > 0 ? paneLabel(names, params, prettyName) : ''
  })

  /**
   * 行の今の出す場所。小窓を作れなかったら本体。小窓ができるまでの間は、点の行のある 2D 表示なら本体（前からの動き）、
   * 3D 表示・点の行が無い小窓なら描かずに待つ（本体に一瞬描かない。3D の本体に 2D の式の面を作ると重いこともある）
   */
  function placeNow(item: PlotItem): Place {
    if (placeWant(item) !== 'pane') return 'main'
    if (paneCtx) return 'pane'
    return paneOpen && !(flat && paneHostItem) ? 'off' : 'main'
  }
  /**
   * 座標系に選んだ線形写像の行（文書 14 の LX5）の出す場所（PP8。写される式は自動なら写像の行に付いていく）。
   * 線形写像の行を選んでいなければ undefined（写像の行の出す場所は、写像の行が座標系を選べないので 1 段だけ）
   */
  function mapPlace(item: PlotItem): 'pane' | 'main' | undefined {
    const m = mapOf(item)
    return m?.linearLabel ? placeOf(m, paneHostItem, paneBound, undefined, paneState) : undefined
  }
  /** 行の出す場所を今のものにする。変わったら、元の Viewer から消す（選んだ行なら注目する点の選びも外す） */
  function movePlace(item: PlotItem): Place {
    const where = placeNow(item)
    const was = placed.get(item.id) ?? 'main'
    if (where === was) return where
    if (was === 'pane') paneCtx?.viewer.removePlot(item.id)
    else if (was === 'main') viewer?.removePlot(item.id)
    if (where !== 'main' && pickedId === item.id) clearPick()
    placed.set(item.id, where)
    return where
  }
  /** 小窓の行のうち、動かしている間は描き直さない行: CPU の画像で描く脱出時間の図（GPU に移せない規則・回数の塗り方。PP4 のやらないこと） */
  function paneHoldsImage(item: PlotItem): boolean {
    return /^脱出時間/.test(item.kind ?? '') && !!(item.iterateState?.cpu || item.iterateState?.raster)
  }
  /** 小窓ができるのを待っている行: 描かず、前に頼んだ返事も捨てる（小窓ができたら、出す場所の見張りが小窓で頼み直す） */
  function offPane(item: PlotItem) {
    latest.set(item.id, (latest.get(item.id) ?? 0) + 1)
  }
  /** 出す場所が変わった行: 今の場所で頼み直す（頼んだときと場所が違う返事は描かない） */
  function replotElsewhere(item: PlotItem) {
    if (movePlace(item) === 'off') offPane(item)
    else schedule(item, 0)
  }
  // 出す場所が変わった行（小窓の入り切り・出す場所の ⚙・束ねた文字・種類が分かった）: 元の Viewer から消して、今の場所で頼み直す
  $effect(() => {
    const want = items.map((it) => [it, placeNow(it)] as const)
    untrack(() => {
      for (const [it, where] of want) if ((placed.get(it.id) ?? 'main') !== where) replotElsewhere(it)
    })
  })

  /** 自動の判定で画素ごとの描き方をやめ、メッシュに回したとき（端末・測った速さ・打ち切り）: 式の ⚙ に理由を出す（本体と小窓の Viewer） */
  function gpuFellBack(id: number, reason: string) {
    const it = items.find((x) => x.id === id)
    if (it && it.render !== 'gpu') {
      // 理由が空なら、測り直して画素ごとに戻った
      it.gpuAvailable = !reason
      it.gpuReason = reason
    }
  }

  /** 光線・画素ごとの層の uniform に渡すスライダーの値 */
  const gpuParamValues = () => Object.fromEntries(Object.entries(currentParams()).map(([k, v]) => [k, v.re]))

  /** 小窓を作る（枠の中の入れ物 el に、2 つ目の Viewer）。作れなければ小窓を出さず、点の ⚙ の下に理由を出す */
  function openPane(el: HTMLDivElement) {
    const host = paneOwner
    if (!viewer || !host) return
    let v: Viewer
    try {
      // 縦の軸の名前は値の札（・狭い画面の「追従」の札）の下に出す（文書 18 の区切りの決めごと 12）
      v = new Viewer(el, () => false, { pane: true, nameTop: () => paneNameTop(narrow.matches) })
    } catch (e) {
      console.error('小窓（WebGL）を作れませんでした', e)
      el.replaceChildren()
      paneError = { id: host.id, text: `小窓を作れません（${e instanceof Error ? e.message : String(e)}）` }
      return
    }
    const ctx: ViewCtx = { viewer: v, compute: new FlatCompute(), viewRect: null, moving: false, domainKey: '' }
    v.onViewRect = (r, moving) => {
      if (paneCtx === ctx) onPaneViewRect(ctx, r, moving)
    }
    // 小窓の自動の判定でメッシュに回した小窓の行: 本体と同じく ⚙ に理由を出す
    v.onGpuFallback = (id, reason) => {
      if (paneCtx === ctx && placed.get(id) === 'pane') gpuFellBack(id, reason)
    }
    // 小窓の文脈が失われて戻った: 小窓の行を描き直す
    v.onContextRestored = () => {
      if (paneCtx === ctx) for (const it of items) if (placed.get(it.id) === 'pane') schedule(it, 0)
    }
    // 小窓の中のつかめる点（スライダーに書き戻すものだけ。paneSceneHandles）
    v.onDragHandle = dragHandle
    v.onDragState = (on) => {
      draggingHandle = on
      if (!on) refine()
    }
    v.setControlMode(controlMode)
    v.setDark(dark)
    v.setAxisNames(paneAxisNames)
    // 本体の自動の判定で画素ごとに決まった GLSL は測り直さない（PP0 の測定から足したこと 4）
    v.adoptGpuAccepted(viewer)
    v.gpuParamsNow = gpuParamValues
    paneCtx = ctx
    // 表示範囲は点の ⚙ の欄（空なら設定の表示範囲の x・y。PP3）。2D にして真上から見る（本体の 2D への切り替えと同じ順）
    paneDomain(ctx)
    v.setFlat(true)
    v.setPerspective(0)
    v.resetCamera()
  }
  /** 小窓を消す（Viewer の dispose が WebGL の文脈も手放す。小窓の行は、出す場所の見張りが本体に戻して頼み直す） */
  function closePane() {
    const ctx = paneCtx
    if (!ctx) return
    paneCtx = null
    ctx.viewer.dispose()
  }
  /**
   * 小窓の表示範囲を欄（空なら設定の表示範囲）に合わせる。x・y が変わったときだけ視点を戻す（範囲が全部入る距離。Viewer の resetCamera）。
   * 開いた後で欄を変えたときは、止める箱（homeFor）も変わるので小窓の行を頼み直す
   */
  function paneDomain(ctx: ViewCtx, d: Domain = paneViewDomain()) {
    const xy = `${d.xmin},${d.xmax},${d.ymin},${d.ymax}`
    const all = `${xy},${d.zmin},${d.zmax}`
    if (all === ctx.domainKey) return
    const first = ctx.domainKey === ''
    const moved = !ctx.domainKey.startsWith(`${xy},`)
    ctx.domainKey = all
    ctx.viewer.setDomain(d, moved)
    if (moved && !first) for (const it of items) if (placed.get(it.id) === 'pane' && it.visible) schedule(it, 0)
  }

  // ---- 小窓の表示範囲の欄・大きさ・平面の軸の名前（文書 18 の PP3）----
  /** 範囲の欄を読み直す合図（計算エンジンの準備ができたとき） */
  let paneRangeRev = $state(0)
  /**
   * 範囲の欄 4 つの値。読めなければ理由と決めていない名前（「a のスライダーを追加」）、計算エンジンの準備待ちなら null。
   * a などの名前を使う欄は、今のパラメータと定義で読む（文書 20 の PF1。式の行と同じ名前。数だけの欄はパラメータを読まないので、
   * a を動かしても読み直さない。名前を使う欄は currentParams を読むので、a が動くと paneRangeNow が読み直す）
   */
  function readPaneRange(r: PaneRange): number[] | { error: string; missing: string[] } | null {
    const out: number[] = []
    let params: Record<string, ParamValue> | undefined
    let defs = ''
    for (const text of r) {
      let v = evalNumber(text, () => paneRangeRev++)
      if (v === null) return null
      if ('error' in v && /変数 '.+?' はここでは使えません/.test(v.error)) {
        if (!params) {
          params = currentParams()
          defs = currentDefinitions({} as PlotItem)
        }
        v = evalValue(text, params, () => paneRangeRev++, defs)
        if (v === null) return null
      }
      if ('error' in v) return { error: `小窓の表示範囲: ${v.error}`, missing: missingOf(v.error) }
      out.push(v.value)
    }
    return out
  }
  /** 保存するとき、範囲の欄が読めるか（準備待ちで分からなければ残す） */
  function paneRangeReadable(r: PaneRange): boolean {
    return !(readPaneRange(r) as { error?: string } | null)?.error
  }
  /** 点の行の小窓の範囲（欄が 4 つとも読めて最小 < 最大なら [横の最小, 横の最大, 縦の最小, 縦の最大]。ほかは null で設定の表示範囲）と、欄の下の 1 行 */
  function paneRangeState(item: PlotItem): { range: [number, number, number, number] | null; note: string; missing?: string[] } {
    void paneRangeRev
    const r = item.pane?.range
    const keep = '空なら設定の表示範囲。小窓の中で動かした範囲は保存しません（ダブルクリックで欄の範囲）'
    if (!r || r.every((t) => t.trim() === '')) return { range: null, note: keep }
    if (!paneRangeFilled(r)) return { range: null, note: '4 つとも書くと小窓の範囲になります（今は設定の表示範囲）' }
    const v = readPaneRange(r)
    if (v === null) return { range: null, note: '' }
    // 決めていない名前があれば、欄の下にボタン（BF23 の addButtons）を出すので、ボタンの言い直しは省く
    if (!Array.isArray(v))
      return { range: null, note: `${v.missing.length > 0 ? v.error.replace(/（パラメータとして定義してください）$/, '') : v.error}（今は設定の表示範囲）`, missing: v.missing }
    const out = paneRangeOf(v, [prettyName(paneNames[0]), prettyName(paneNames[1])])
    return 'range' in out ? { range: out.range, note: keep } : { range: null, note: `${out.error}（今は設定の表示範囲）` }
  }
  /** 小窓の範囲（欄を持つ行の欄。null なら設定の表示範囲） */
  const paneRangeNow = $derived(paneOwner ? paneRangeState(paneOwner).range : null)
  /** 小窓の Viewer の箱: 設定の表示範囲の x・y を欄の範囲に替えたもの（縦の範囲・色の範囲は設定のまま） */
  function paneViewDomain(): Domain {
    const d = viewerDomain(true)
    const r = paneRangeNow
    return r ? { ...d, xmin: r[0], xmax: r[1], ymin: r[2], ymax: r[3] } : d
  }
  /**
   * 本体の軸の名前を束ねた文字にする（D12）: `(p,q)` なら横 p・縦 q、`(r,0)` なら横だけ r。小窓が出ている間だけで、
   * 3D 表示・傾けた断面・座標面（自分の名前を持つ軸）では替えない。小窓を切ると元に戻る
   */
  const paneAxes = $derived.by((): [string | null, string | null] | null => {
    void handlesRev
    if (!flat || !paneOpen || !paneHostItem) return null
    const n = planeAxisNames((paneHandles.get(paneHostItem.id) ?? []).find(movable))
    return n[0] === null && n[1] === null ? null : n
  })
  /** 小窓の中のダブルクリック: 欄の範囲（空なら設定の表示範囲）に戻す */
  function paneHome() {
    paneCtx?.viewer.resetCamera()
  }
  function setPaneRange(item: PlotItem, k: number, text: string) {
    const r: PaneRange = [...(item.pane?.range ?? ['', '', '', ''])] as PaneRange
    r[k] = text
    item.pane = { ...item.pane, range: r.every((t) => t.trim() === '') ? undefined : r }
  }
  function setPaneSize(item: PlotItem, size: 's' | 'm' | 'l') {
    item.pane = { ...item.pane, size: size === 's' ? undefined : size }
  }
  /** 小窓の画面の範囲が変わった・止まった（本体の onViewRect の小窓の分）: 計算する範囲を決め直し、要る小窓の行だけ頼み直す */
  function onPaneViewRect(ctx: ViewCtx, v: Rect, moving: boolean) {
    ctx.viewRect = v
    const stopped = ctx.moving && !moving
    ctx.moving = moving
    const list = (): ViewItem[] => items.filter((it) => !it.param && placed.get(it.id) === 'pane').map((it) => ({ id: it.id, gpu: ctx.viewer.gpuShown(it.id), image: isImageItem(it) }))
    const { again, ids } = ctx.compute.onView(v, moving, list)
    if (again) ctx.viewer.setFlatCompute(surfaceClip(ctx.compute.computed))
    for (const id of ids) {
      const it = items.find((x) => x.id === id)
      if (!it) continue
      if (it.visible) schedule(it, 0, true)
      else it.stale = true
    }
    if (stopped) refine()
    if (!moving) imageLayer?.viewMoved(viewRect, v)
  }
  // 小窓を出す・消す（paneOpen の間だけ。入れ物は {#if} の中なので、DOM ができてから作る）
  $effect(() => {
    const el = paneEl
    const open = paneOpen
    untrack(() => {
      if (open && el && !paneCtx) openPane(el)
      else if ((!open || !el) && paneCtx) closePane()
    })
  })
  // 小窓の配色・操作のモード・軸の名前・表示範囲は本体に合わせる
  $effect(() => {
    paneCtx?.viewer.setDark(dark)
  })
  $effect(() => {
    paneCtx?.viewer.setControlMode(controlMode)
  })
  $effect(() => {
    const names = paneAxisNames
    paneCtx?.viewer.setAxisNames(names)
  })
  $effect(() => {
    const ctx = paneCtx
    if (!ctx) return
    const d = paneViewDomain()
    untrack(() => paneDomain(ctx, d))
  })

  /** 点の行の ⚙ の小窓の項目（ExpressionItem の paneOption）。入れていて動かせる点なら、範囲の欄・大きさも（PP3） */
  type PaneOptionView = { on: boolean; note: string } & Partial<PaneFieldsView>
  /** 点の行の ⚙「この点で小窓を動かす」（動かせる点の行と、入れている行だけ）。note は下の 1 行（今の様子・作れない理由） */
  function paneOptionOf(item: PlotItem): PaneOptionView | undefined {
    void handlesRev
    if (item.param) return undefined
    const names = boundNames(paneHandles.get(item.id) ?? []).map(prettyName).join(', ')
    const on = item.pane?.on === true
    if (!on && !names) return undefined
    const host = paneHostItem
    let note: string
    if (paneError?.id === item.id) note = paneError.text
    else if (!on) note = `${names} を使う行を、右下の小窓に出します`
    else if (!names) note = '動かせる点でないので、小窓を出せません'
    else if (host && host.id !== item.id) note = '小窓は 1 つだけです（上の行の点で動かしています）'
    else {
      const n = paneShown.length
      // 点の操作の案内（PP2）: マウスは追従 ⇄ 固定、指（ホバーが無い）は押した所へ。3D 表示では平面の点が決まらないので、つかんで動かすだけ
      const how = !flat ? '点をつかむかスライダーで動きます' : !paneCanHover ? '平面を押すと点がそこへ動きます' : paneFollow ? '追従中。押すと固定' : '何も無い所を押すと追従'
      note = n > 0 ? `${names} を使う ${n} 行を小窓に出しています（${how}）` : `${names} を使う行がまだありません`
    }
    return !on || !names ? { on, note } : { on, note, ...paneFieldsOf(item) }
  }
  /** 小窓の範囲の欄・大きさ（PP3。小窓を出す点の行か、点の行が無いとき欄を持つ行）: 欄の空の所には設定の表示範囲を薄く出す */
  function paneFieldsOf(item: PlotItem): PaneFieldsView {
    const d = viewerDomain(true)
    const home = [d.xmin, d.xmax, d.ymin, d.ymax].map((v) => String(Math.round(v * 1e6) / 1e6)) as PaneRange
    const rangeState = paneRangeState(item)
    return {
      range: item.pane?.range ?? ['', '', '', ''],
      home,
      axes: [prettyName(paneNames[0]), prettyName(paneNames[1])],
      rangeNote: rangeState.note,
      rangeMissing: rangeState.missing,
      size: item.pane?.size ?? 's',
      narrow: narrowNow,
    }
  }
  /**
   * 行の ⚙「出す場所」（選んだもの）と今の場所の理由。点の行そのもの・パラメータ・定義・積分の図の行には出さない。
   * 小窓を出す点が無ければ（文書 25 の FV14a）、小窓に出せる種類の行と、もう選んである行だけ（3D 表示では、2D の種類がまだ分からない行にも出す）。範囲・大きさの欄（fields）は、欄を持つ行に出す
   */
  function panePlaceOf(item: PlotItem): PanePlaceView | undefined {
    const host = paneHostItem
    if (item === imageItem) return { choice: 'auto', why: '', point: !!host, image: true, fields: paneOwner?.id === item.id ? paneFieldsOf(item) : undefined }
    if (item.id === host?.id || item.param || item.def !== undefined || isAux(item) || item.latex.trim() === '') return undefined
    const kind = flat ? item.kind : item.kind2d?.latex === item.latex ? item.kind2d.kind : undefined
    if (!host && item.place === undefined && !(kind === undefined && !flat ? item.kind !== undefined && !item.condition : paneKind(kind))) return undefined
    const w = placeWhy(item, host, paneBound, mapPlace(item), paneState)
    const own = !host && w.place === 'pane' ? paneOwner : undefined
    const why =
      paneError && paneError.id === own?.id
        ? paneError.text
        : own
          ? `今は小窓（範囲と大きさは、${own.id === item.id ? '下の欄で' : `式 ${items.indexOf(own) + 1} の ⚙ で`}決めます）`
          : w.why
    return { choice: item.place ?? 'auto', why, point: !!host, fields: own?.id === item.id ? paneFieldsOf(item) : undefined }
  }
  /** 行の ⚙・式の下の文を 2D 表示のものにするか（本体が 2D 表示か、小窓に出している行） */
  const rowFlat = (item: PlotItem): boolean => flat || (paneOpen && placeWant(item) === 'pane')
  function setPaneOn(item: PlotItem, on: boolean) {
    item.pane = { ...item.pane, on }
    if (paneError?.id === item.id) paneError = null
  }
  function setPlace(item: PlotItem, place: 'pane' | 'main' | undefined) {
    item.place = place
    // 点の ⚙ を切った後に小窓を選んだ: 小窓を出したいので、切った印を外す（点の行が無い小窓として開く。文書 25 の FV14a）
    if (place === 'pane' && !paneHostItem) for (const it of items) if (it.pane?.on === false) it.pane = { ...it.pane, on: undefined }
    if (paneError?.id === item.id) paneError = null
  }
  /** 小窓の ×: 点の行があればその ⚙ を切る。無ければ、小窓を選んだ行を自動に戻す（本体に描く。範囲・大きさは、選び直したときのために残す） */
  function closePaneRows() {
    for (const it of items) if (it.view?.[IMAGE_ON] === true) setView(it, { [IMAGE_ON]: undefined })
    if (paneHostItem) return setPaneOn(paneHostItem, false)
    for (const it of items) if (it.place === 'pane') it.place = undefined
  }

  /**
   * 誤りの出ている行・まだ何も出ていない行の、返事の遅い計算（返り値で終える）。頼み直した計算が 0.7 秒を超えたら、前の誤りを消して
   * 「計算中」と経った秒数を出す（直る前の「n の値が決まっていません」が、計算が終わるまで残っていた）
   */
  function slowWatch(item: PlotItem, token: number): () => void {
    if (item.param || (!item.error && item.info)) return () => {}
    const t0 = performance.now()
    const show = () => {
      if (latest.get(item.id) !== token || !items.includes(item)) return stop()
      item.error = undefined
      const s = Math.floor((performance.now() - t0) / 1000)
      item.info = s < 2 ? '計算中' : `計算に ${s} 秒かかっています`
    }
    let tick: ReturnType<typeof setInterval> | undefined
    const first = setTimeout(() => {
      show()
      tick = setInterval(show, 1000)
    }, 700)
    const stop = () => {
      clearTimeout(first)
      clearInterval(tick)
    }
    return stop
  }

  /** 小窓の行の、走っている依頼の数と、その最大（確かめる用。行ごとに 1 本以下のはず） */
  const paneInFlight = new Map<number, number>()
  const paneInFlightMax = new Map<number, number>()
  /**
   * 小窓の行の依頼を見張る（返り値で終える）。細かい依頼（fine）は、2 秒を超えたら、届くまで 1 秒ごとに説明の行へ経った秒数を出す
   */
  function paneWatch(item: PlotItem, token: number, fine: boolean): () => void {
    const n = (paneInFlight.get(item.id) ?? 0) + 1
    paneInFlight.set(item.id, n)
    paneInFlightMax.set(item.id, Math.max(n, paneInFlightMax.get(item.id) ?? 0))
    const t0 = performance.now()
    let tick: ReturnType<typeof setInterval> | undefined
    const show = () => {
      if (latest.get(item.id) !== token || !items.includes(item)) return stop()
      item.info = `小窓の計算に ${Math.floor((performance.now() - t0) / 1000)} 秒かかっています`
    }
    const first = fine
      ? setTimeout(() => {
          show()
          tick = setInterval(show, 1000)
        }, 2000)
      : undefined
    const stop = () => {
      clearTimeout(first)
      clearInterval(tick)
    }
    let done = false
    return () => {
      if (done) return
      done = true
      stop()
      paneInFlight.set(item.id, (paneInFlight.get(item.id) ?? 1) - 1)
    }
  }

  // ---- 点の操作: 追従 ⇄ 固定（文書 18 の PP2）----
  // 追従中は、マウスが平面の上を動くと（押さなくても）小窓を出す点が付いてくる（点のドラッグと同じく、取っ手 → 値 → setParam）。
  // マウスは、固定のとき平面の何も無い所を押すと追従に、追従のときはどこを押しても（取っ手をつかんでも）そこで固定。
  // 指（ホバーが無い）は、押した所へ点を動かして固定。取っ手のドラッグは今のまま。入れた直後・開いた直後は固定（D4。追従は保存しない。D10）

  /** マウスのある端末か（ホバーが無い指だけの端末では、追従の案内を出さない） */
  const paneCanHover = typeof matchMedia === 'undefined' || matchMedia('(hover: hover)').matches
  /** 追従しているか（保存しない。開いた直後・小窓を出す点が替わったときは固定） */
  let paneFollow = $state(false)
  /** 追従で最後に動いてから 150 ms 後に細かく描き直す時計 */
  let paneStillTimer: ReturnType<typeof setTimeout> | undefined
  /** 小窓を出す点の、動かせる最初の取っ手（2D で小窓を出している間だけ） */
  function paneHandle(): { item: PlotItem; h: Handle } | null {
    const item = paneHostItem
    const h = item && paneCtx ? viewer?.handlesOf(item.id).find(movable) : undefined
    return item && h ? { item, h } : null
  }
  /** 束ねた文字を ▶ で再生しているか（その間は追従しない） */
  const panePlaying = () => items.some((it) => it.param && playingParams.includes(it.id) && paneBound.includes(it.param.name))
  /** 追従で動いている印を外し、細かく描き直す */
  function paneStill() {
    clearTimeout(paneStillTimer)
    paneStillTimer = undefined
    if (!paneMoving) return
    paneMoving = false
    refine()
  }
  /** マウスが平面の上を動いた: 追従中なら点をそこへ（動いている間は粗く、最後の動きから 150 ms で細かく） */
  function paneHover(p: Vec3, pixel: number, span: number) {
    const t = paneFollow ? paneHandle() : null
    if (!t || panePlaying()) return
    paneMoving = true
    viewer?.setBusy(true)
    moveHandleTo(t.item, t.h, p, pixel, span)
    clearTimeout(paneStillTimer)
    paneStillTimer = setTimeout(paneStill, 150)
  }
  /** 平面を押した: マウスは追従 ⇄ 固定、指は押した所へ点を動かして固定（押した点の札はこの後で今までどおり出す） */
  function onPanePress(p: Vec3, pixel: number, span: number, touch: boolean, hit: boolean) {
    const t = paneHandle()
    const act = t ? panePressAction(paneFollow, touch, hit) : null
    if (act === 'fix') {
      paneFollow = false
      paneStill()
      if (!panePlaying()) moveHandleTo(t!.item, t!.h, p, pixel, span)
    } else if (act === 'follow') {
      paneFollow = true
      paneHover(p, pixel, span)
    }
  }
  // 本体の Viewer に、平面の上の動き・押下をつなぐ（2D 表示で、点の行の小窓を出している間だけ）
  $effect(() => {
    const on = flat && paneOpen && !!paneCtx && !!paneHostItem
    // 写した先の小窓（文書 25 の FV14b）: カーソル（指なら押した所）の点を写す
    const image = flat && imageLayer
    if (!viewer) return
    viewer.onFlatHover =
      on || image
        ? (p, pixel, span) => {
            if (on) paneHover(p, pixel, span)
            if (image) image.hover(p[0], p[1])
          }
        : null
    viewer.onFlatPress =
      on || image
        ? (p, pixel, span, touch, hit) => {
            if (on) onPanePress(p, pixel, span, touch, hit)
            if (image) image.hover(p[0], p[1])
          }
        : null
  })
  // 小窓を閉じた・出す点が替わった・2D ⇄ 3D: 固定に戻す（D4）
  $effect(() => {
    void (flat && paneOpen ? paneHostItem?.id : undefined)
    untrack(() => {
      paneFollow = false
      paneStill()
    })
  })

  function setEpicyclesByK(item: PlotItem, on: boolean) {
    item.epicyclesByK = on || undefined
    schedule(item, 0)
  }

  /** ポアンカレ断面の設定を変えた（文書 4 の B6・D7。null なら断面をやめる） */
  function setSection(item: PlotItem, patch: Partial<OdeSection> | null) {
    item.section = patch === null ? undefined : { kind: 'plane', ...item.section, ...patch }
    schedule(item, 0)
  }

  /** 吸引域の設定を変えた（文書 4 の B5・D5。null なら描かない） */
  function setBasin(item: PlotItem, patch: Partial<OdeBasin> | null) {
    item.basin = patch === null ? undefined : { ...item.basin, ...patch }
    schedule(item, 0)
  }

  /** FTLE の設定を変えた（文書 4 の B4。null なら描かない）。塗り方だけなら計算し直さない */
  function setFtle(item: PlotItem, patch: FtleOptions | null) {
    item.ftle = patch === null ? undefined : { ...item.ftle, ...patch }
    if (patch !== null && onlyColorKeys(patch, ['ridge'])) viewerFor(item.id)?.setStyle(item.id, item)
    else schedule(item, 0)
  }

  /** 吸引域の設定を、計算エンジン用にする（行き先は計算エンジン用の式。画面の大きさで画像の画素の数を決める） */
  /**
   * 流れの絵の画像（文書 4 の B0）の頼み方: 常微分方程式の行の吸引域（B5）か、ベクトル場の行の LIC（B3）。どちらでもなければ null。
   * 計算エンジンは、その行が常微分方程式・ベクトル場のときだけ画像を作るので、ここでは式の種類を見ない
   */
  function flowFor(item: PlotItem, scale = 1, target: Viewer | null = viewer): PlotRequest['flow'] | null {
    // 画素の数は画面の大きさで決まるので、細かさの倍率（操作中・2 段階の表示の粗い版）は画面の大きさに掛ける
    // （陰関数などの細かさだけを下げても、画像は速くならない）。小窓の行（文書 18 の PP4）は小窓の画面の大きさ
    const [w, h] = target ? target.viewSize() : [800, 600]
    const px: [number, number] = scale === 1 ? [w, h] : [Math.max(64, Math.round(w * scale)), Math.max(64, Math.round(h * scale))]
    const b = item.basin
    const f = item.ftle
    if (f && !b) {
      const time = f.time !== undefined && Number.isFinite(f.time) && f.time > 0 ? f.time : 10
      const dir = f.dir === 'backward' ? 2 : f.dir === 'both' ? 3 : 1
      const centers = (f.centers ?? '').trim() === '' ? '' : latexToText(f.centers ?? '')
      // 点の置き方（B9）: 「一面に」なら点の数の目安を、細かさの倍率を掛ける前の画面の大きさと表示範囲の横 ÷ 縦から
      // （動かしている間に点の数が変わらないように）
      const sheet = f.blobLayout === 'sheet' ? sheetCount(w, h, (domain.xmax - domain.xmin) / (domain.ymax - domain.ymin)) : 0
      return { kind: 2, time, length: 0, targets: '', px, ftle: { dir, blobs: f.blobs !== false, centers, sheet } }
    }
    if (b) {
      const targets = (b.targets ?? '').trim() === '' ? '' : latexToText(b.targets ?? '')
      const time = b.time !== undefined && Number.isFinite(b.time) && b.time > 0 ? b.time : 50
      return { kind: 3, time, length: 0, targets, px }
    }
    const draw = item.field?.draw ?? 'arrows'
    if (draw !== 'arrows') {
      // LIC: time は矢印も描くか（1 なら LIC と矢印）、length はたどる歩数
      return { kind: 1, time: draw === 'both' ? 1 : 0, length: item.field?.licLength ?? 20, targets: '', px }
    }
    return null
  }

  /** ポアンカレ断面の設定を、計算エンジン用にする（欄の LaTeX は計算エンジン用の式に。常微分方程式の行でなければ null） */
  function sectionFor(item: PlotItem): OdeSectionRequest | null {
    const s = item.section
    if (!s) return null
    const text = (latex: string | undefined) => ((latex ?? '').trim() === '' ? '' : latexToText(latex ?? ''))
    return {
      kind: s.kind === 'period' ? 2 : 1,
      coord: s.coord ?? '',
      value: text(s.value),
      both: s.both ?? false,
      period: text(s.period),
      skip: text(s.skip),
      curves: s.curves ?? false,
    }
  }

  /** 写像の行の移行 s（文書 4 の C0・D3。無ければ 1） */
  function conformalMorph(item: PlotItem): number {
    return Math.min(1, Math.max(0, item.conformal?.morph ?? 1))
  }

  /** 写像の行の格子（極・本数）を変えたとき（計算し直す） */
  function setConformalGrid(item: PlotItem, patch: { polar?: boolean; lines?: number }) {
    item.conformal = { ...item.conformal, ...patch }
    if (patch.polar !== undefined && !patch.polar) item.conformal.polar = undefined
    schedule(item, 0)
  }

  /** 座標を使う入れ子の … の段 m を変える（文書 19 の D13。undefined なら極限。上限は付けない） */
  function setNestStage(item: PlotItem, m: number | undefined) {
    holdHeights()
    const v = m === undefined || !Number.isFinite(m) || m < 0 ? undefined : Math.floor(m)
    if (v === undefined) playingNestStage = playingNestStage.filter((x) => x !== item.id)
    if (item.nestStage === v) return
    item.nestStage = v
    schedule(item, 0)
  }

  /** 段 m を再生している行 */
  let playingNestStage = $state<number[]>([])

  /** 段 m の再生（0.5 秒ごとに 1 段ずつ、スライダーの右端 20 段まで増やして止まる。極限なら 0 段から） */
  function togglePlayNestStage(item: PlotItem) {
    if (playingNestStage.includes(item.id)) {
      playingNestStage = playingNestStage.filter((x) => x !== item.id)
      return
    }
    if (item.nestStage === undefined || item.nestStage >= NEST_STAGE_PLAY_END) setNestStage(item, 0)
    playingNestStage = [...playingNestStage, item.id]
    const id = item.id
    const timer = setInterval(() => {
      const it = items.find((x) => x.id === id)
      if (!it || !playingNestStage.includes(id) || it.nestStage === undefined) {
        clearInterval(timer)
        playingNestStage = playingNestStage.filter((x) => x !== id)
        return
      }
      setNestStage(it, it.nestStage + 1)
      if ((it.nestStage ?? 0) >= NEST_STAGE_PLAY_END) {
        clearInterval(timer)
        playingNestStage = playingNestStage.filter((x) => x !== id)
      }
    }, 500)
  }

  /** 写像の行の移行 s を変える（位置を混ぜ直すだけ。計算し直さない） */
  function setConformalMorph(item: PlotItem, s: number) {
    const v = Math.min(1, Math.max(0, s))
    item.conformal = { ...item.conformal, morph: v >= 1 ? undefined : v }
    viewerFor(item.id)?.setMorph(item.id, v)
    // この行を座標系に選んだ式も一緒に移す（文書 4 の C2）
    for (const it of items) if (it.mapCoord === item.id && mapOf(it) === item) viewerFor(it.id)?.setMorph(it.id, v)
  }

  /** 段 m の再生の終わり（文書 19 の D13。ExpressionItem のスライダーの右端と同じ） */
  const NEST_STAGE_PLAY_END = 20

  /** 移行を再生している写像の行 */
  let playingConformal = $state<number[]>([])

  /** 写像の行の移行の再生（1 まで動かして止まる。1 にいるときは 0 から。座標系の移行の再生と同じ速さ） */
  function togglePlayConformal(item: PlotItem) {
    if (playingConformal.includes(item.id)) {
      playingConformal = playingConformal.filter((x) => x !== item.id)
      return
    }
    if (conformalMorph(item) >= 1) setConformalMorph(item, 0)
    playingConformal = [...playingConformal, item.id]
    if (playingConformal.length > 1) return
    let last = performance.now()
    const frame = (now: number) => {
      if (playingConformal.length === 0) return
      const dt = Math.min(0.1, (now - last) / 1000)
      last = now
      for (const id of playingConformal) {
        const it = items.find((x) => x.id === id)
        if (!it) {
          playingConformal = playingConformal.filter((x) => x !== id)
          continue
        }
        const v = Math.min(1, conformalMorph(it) + dt / PARAM_PLAY_SECONDS)
        setConformalMorph(it, v)
        if (v >= 1) playingConformal = playingConformal.filter((x) => x !== id)
      }
      if (playingConformal.length > 0) requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }

  // ---- 線形写像の行（文書 14 の LX1）----

  /** 線形写像の行の段の数 k（移行 s は 0〜k。合成は因子ごとに 1 段。LX7）。結果が来ていなければ 1 */
  function linearStageCount(item: PlotItem): number {
    return linearKeysOf.get(item.id)?.k ?? item.linearStages?.k ?? 1
  }

  /** 線形写像の行の移行 s（無ければ段の数 k = 最後まで写した絵）。k は結果の鍵の段の数（無ければ覚えている値） */
  function linearMorph(item: PlotItem, k = linearStageCount(item)): number {
    return Math.min(k, Math.max(0, item.linear?.morph ?? k))
  }

  /** 線形写像の行の移行 s を変える（層の頂点を K(s) で作り直すだけ。計算し直さない） */
  function setLinearMorph(item: PlotItem, s: number) {
    const k = linearStageCount(item)
    const v = Math.min(k, Math.max(0, s))
    item.linear = { ...item.linear, morph: v >= k ? undefined : v }
    viewerFor(item.id)?.setLinearMorph(item.id, v)
    // この行を座標系に選んだ式も同じ s で動かす（文書 14 の LX5。鍵を掛け直すだけ）
    for (const it of items) if (it.mapCoord === item.id && mapOf(it) === item) viewerFor(it.id)?.setMorph(it.id, v)
  }

  /** 線形写像の行の部品のチェック（bits の役を出す・出さない。計算し直さない） */
  function setLinearHidden(item: PlotItem, bits: number, shown: boolean) {
    // 既定で出す部品は hide、既定で出さない部品（固有ベクトル・特異値の軸。LX3）は show のビット
    const before = item.linear
    item.linear = { ...item.linear, ...linearToggled(item.linear, bits, shown) }
    viewerFor(item.id)?.setLinearHidden(item.id, linearHiddenBits(item.linear))
    // 固有値・特異値の文はチェックが入っているときだけ説明に足す（計算し直さず、説明の中の文だけを入れ替える）
    const texts = linearTextsById.get(item.id)
    if (texts && item.info) item.info = swapLinearInfo(item.info, texts, before, item.linear)
  }

  /** 線形写像の行の ⚙「順に写す」（LX7。積・べきの因子ごとに段に分ける。既定はオン）: 頼み直す。移行は最後まで写した絵にする */
  function setLinearStaged(item: PlotItem, on: boolean) {
    playingLinear = playingLinear.filter((x) => x !== item.id)
    item.linear = { ...item.linear, staged: on ? undefined : false, morph: undefined }
    schedule(item, 0)
  }

  /** 線形写像の行の止まった文（計算エンジンの linear_texts。式の id → 文。チェックを変えたときに説明を入れ替えるため） */
  const linearTextsById = new Map<number, string[]>()

  /**
   * 線形写像の行の ⚙「動かし方」（LX9。自動・まっすぐ・回転として）: 層の頂点を作り直し、式の下の「動かし方: …」の文を差し替えるだけ（計算し直さない）
   */
  function setLinearPath(item: PlotItem, path: 'auto' | 'straight' | 'turn') {
    item.linear = { ...item.linear, path: path === 'auto' ? undefined : path }
    viewerFor(item.id)?.setLinearPath(item.id, item.linear.path)
    // この行を座標系に選んだ式も同じ道で動かす（LX5 で写す式。鍵を掛け直すだけ）
    for (const it of items) if (it.mapCoord === item.id && linearMapped.has(it.id)) viewerFor(it.id)?.setLinearKeys(it.id, mappedLinearKeys(item))
    const lt = item.linearTurn
    if (lt && item.info) {
      const text = linearPathText({ ...lt.keys, path: item.linear.path }, lt.names)
      item.info = item.info
        .split(' · ')
        .map((part) => (part.startsWith('動かし方: ') ? text : part))
        .join(' · ')
    }
  }

  /** 移行を再生している線形写像の行 */
  let playingLinear = $state<number[]>([])

  /** 再生している線形写像の行の経過時間（秒。linearCompose.ts の stagePlayAt に渡す。段の境で止まる時間を含む） */
  const linearPlayTime = new Map<number, number>()

  /**
   * 線形写像の行の移行の再生（段の数 k まで動かして止まる。k にいるときは 0 から。1 段は写像の行の ▶ と同じ速さ）。
   * 段が 2 つ以上（合成。LX7）なら、段の境で 0.4 秒止まる
   */
  function togglePlayLinear(item: PlotItem) {
    if (playingLinear.includes(item.id)) {
      playingLinear = playingLinear.filter((x) => x !== item.id)
      return
    }
    if (linearMorph(item) >= linearStageCount(item)) setLinearMorph(item, 0)
    linearPlayTime.set(item.id, stagePlayTime(linearMorph(item), linearStageCount(item), PARAM_PLAY_SECONDS))
    playingLinear = [...playingLinear, item.id]
    if (playingLinear.length > 1) return
    let last = performance.now()
    const frame = (now: number) => {
      if (playingLinear.length === 0) return
      const dt = Math.min(0.1, (now - last) / 1000)
      last = now
      for (const id of playingLinear) {
        const it = items.find((x) => x.id === id)
        if (!it) {
          playingLinear = playingLinear.filter((x) => x !== id)
          continue
        }
        const k = linearStageCount(it)
        const t = (linearPlayTime.get(id) ?? 0) + dt
        linearPlayTime.set(id, t)
        const v = stagePlayAt(t, k, PARAM_PLAY_SECONDS)
        setLinearMorph(it, v)
        if (v >= k) playingLinear = playingLinear.filter((x) => x !== id)
      }
      if (playingLinear.length > 0) requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
  }

  /**
   * 行列の定義の行（2×2・3×3・3×2・2×3。LX6）の ⚙「線形写像の図を追加」: すぐ下に \vec{x}\mapsto A\vec{x} の行を足す（D1）。
   * 同じ行がもうあれば、足さずにその行へ移る（設定を閉じて、その行を見える所へ）
   */
  async function addLinearRow(item: PlotItem) {
    const m = matrixShape(item.latex)
    if (!m) return
    const latex = linearRowLatex(m.name)
    const same = items.find((it) => it !== item && it.latex.replace(/\s+/g, '') === latex.replace(/\s+/g, ''))
    for (const row of items) row.showSettings = false
    let row = same
    if (!row) {
      const k = items.indexOf(item) + 1
      items.splice(k, 0, newItem(latex, { folder: item.folder }))
      row = items[k]
      schedule(row, 0)
    }
    await tick()
    scrollJump(listEl?.querySelector<HTMLElement>(`li[data-item-id="${row.id}"]`), { block: 'nearest', behavior: 'smooth' })
  }

  /**
   * 方向微分の学習表示（文書 2 の W2）の、今の θ の切り口の平面・曲線・接線・点を置く（標本が無い・2D 表示・隠した式なら消す）。
   * θ を動かすたびに呼ぶ。計算エンジンには頼まない（標本の補間）
   */
  function placeLesson(item: PlotItem) {
    if (!viewer) return
    const data = item.directionalLessonData
    if (!item.directionalLesson || !data || flat || item.error) {
      viewerFor(item.id)?.setDirectionalLesson(item.id, null)
      return
    }
    const theta = item.directionalLesson.theta ?? initialTheta(data)
    viewerFor(item.id)?.setDirectionalLesson(item.id, {
      plane: sectionPlane(data, theta, domain.zmin, domain.zmax),
      curve: sectionCurve(data, theta),
      tangent: tangentSegments(data, theta),
      point: [data.point[0], data.point[1], data.fa],
      color: item.color,
    })
  }

  /** 方向微分の学習表示を入れる・やめる（文書 2 の W2。入れている間だけ計算エンジンに標本を頼むので、計算し直す） */
  function setDirectionalLesson(item: PlotItem, on: boolean) {
    item.directionalLesson = on ? { theta: item.directionalLesson?.theta } : undefined
    if (!on) {
      item.directionalLessonData = undefined
      viewerFor(item.id)?.setDirectionalLesson(item.id, null)
    }
    schedule(item, 0)
  }

  /** 学習表示の向き θ を変える（計算し直さない。保存はする） */
  function setLessonTheta(item: PlotItem, theta: number) {
    if (!item.directionalLesson) return
    item.directionalLesson = { theta: wrapAngle(theta) }
    placeLesson(item)
  }

  /** 内部・境界・外部の塗り分けを入れる・やめるとき（文書 11 の PT0。外部の三角形は計算エンジンが作るので、計算し直す） */
  function setSetPaint(item: PlotItem, on: boolean) {
    item.setPaint = on || undefined
    schedule(item, 0)
  }

  /** 連結成分を数える・やめるとき（文書 11 の PT2。成分ごとの色の画像は計算エンジンが作るので、計算し直す） */
  function setSetComponents(item: PlotItem, on: boolean) {
    item.setComponents = on || undefined
    schedule(item, 0)
  }

  /**
   * 重なりの回数の色分けを変えたとき（文書 13 の MP0・D9。null なら既定 = 自動・向きなし）。向きだけなら計算し直さない
   * （個数の画像に写像度も入っている）。自動・いつも・しないは、画像を返すかが変わるので計算し直す
   */
  function setMultiplicity(item: PlotItem, patch: MultiplicityOptions | null) {
    const next = patch === null ? {} : { ...item.multiplicity, ...patch }
    item.multiplicity = next.mode || next.signed ? { ...(next.mode ? { mode: next.mode } : {}), ...(next.signed ? { signed: true } : {}) } : undefined
    if (patch !== null && onlyColorKeys(patch, ['signed'])) viewerFor(item.id)?.setStyle(item.id, item)
    else schedule(item, 0)
  }

  /**
   * 関係の ⚙（判定・反例の印・「写像か」・見せ方。[[`RelationOptions`]]）の一部を変える。ほかの項目はそのまま残し、
   * undefined の項目は消す（全部消えたら undefined）
   */
  function patchRelation(item: PlotItem, patch: Partial<RelationOptions>) {
    const next = Object.fromEntries(Object.entries({ ...item.relation, ...patch }).filter(([, v]) => v !== undefined)) as RelationOptions
    item.relation = Object.keys(next).length > 0 ? next : undefined
  }

  /** 関係の判定の ⚙ を変えたとき（文書 13 の RL7。undefined は自動。計算し直す） */
  function setRelationJudge(item: PlotItem, judge: 'on' | 'off' | undefined) {
    patchRelation(item, { judge })
    schedule(item, 0)
  }

  /** 「写像か」の ⚙ を変えたとき（文書 13 の RL8。undefined は自動。計算し直す） */
  function setRelationCounts(item: PlotItem, counts: RelationCounts | undefined) {
    patchRelation(item, { counts })
    schedule(item, 0)
  }

  /** 有限集合の見せ方の ⚙ を変えたとき（文書 13 の FN1。undefined は格子の点）。円は次の計算の表示範囲に並べ直す */
  function setRelationView(item: PlotItem, view: RelationView | undefined) {
    patchRelation(item, { view })
    item.relationFrame = undefined
    schedule(item, 0)
  }

  /**
   * 情報の行の ✗ の語を押したとき（文書 13 の D6）: その性質の反例の印を出す（1 度に 1 つ。同じ語をもう一度押すと消す）。
   * 計算エンジンは前の判定を覚えているので、印だけを作り直す
   */
  function toggleRelationWitness(item: PlotItem, k: number) {
    patchRelation(item, { witness: item.relation?.witness === k ? undefined : k })
    schedule(item, 0)
  }

  /** 同値類の行の「類ごとに塗る」（文書 13 の QT0）を入れる・切るとき（計算し直す） */
  function setClassPaint(item: PlotItem, on: boolean) {
    item.classPaint = on || undefined
    schedule(item, 0)
  }

  /** 逆関数の枝（文書 13 の MP1）を入れる・切るとき（計算し直す） */
  /** 凸か調べる（文書 13 の PO1）を入れる・切るとき（計算し直す。切ったら反例の弦の印も消す） */
  function setConvex(item: PlotItem, on: boolean) {
    item.convex = on || undefined
    if (!on) item.convexWitness = undefined
    schedule(item, 0)
  }

  /** 情報の行の「凸でない ✗」を押したとき（文書 13 の PO1）: 反例の弦の印を出す・もう一度押すと消す。計算エンジンは前の判定を覚えている */
  function toggleConvexWitness(item: PlotItem) {
    item.convexWitness = item.convexWitness ? undefined : true
    schedule(item, 0)
  }

  function setInverseBranches(item: PlotItem, on: boolean) {
    item.inverseBranches = on || undefined
    schedule(item, 0)
  }

  /** 点の列の項の数を変えたとき（文書 11 の PT3。10〜100,000。2,000 なら既定に戻す。計算し直す） */
  function setSetTerms(item: PlotItem, n: number | undefined) {
    item.setTerms = savedTerms(n)
    schedule(item, 0)
  }

  /** 双曲平面の模型を変えたとき（文書 3 の Y0。点の読み方と描く形が変わるので計算し直す） */
  function setHyperbolicModel(item: PlotItem, model: 'upper' | undefined) {
    item.hyperbolicModel = model
    schedule(item, 0)
  }

  /** IFS のカオス・ゲームの点の数を変えたとき（文書 3 の I1。計算し直す）。前の値を覚えて、描けなければ戻す */
  function setIfsPoints(item: PlotItem, n: number | undefined) {
    // 同じ数（欄の change が 2 回来たときなど）なら何もしない（前の値を今の値で上書きしない）
    if (savedIfsPoints(n) === item.ifsPoints) return
    ifsPrevPoints.set(item.id, item.ifsPoints)
    item.ifsNote = undefined
    item.ifsPoints = savedIfsPoints(n)
    schedule(item, 0)
  }
  /** 点の数を変える前の値（undefined は既定）。入れる場所が取れない・WebGL の文脈が失われたときに戻す */
  const ifsPrevPoints = new Map<number, number | undefined>()
  /**
   * IFS の点を描けなかった（計算エンジンで入れる場所が取れない・WebGL の文脈が失われた）: 点の数を前の値に戻して理由を出す
   * （上限は置かないので、利用者の機械で取れなかったときだけ戻す。2026-12-11 に利用者が決めた）。戻す値が無い・今と同じなら false
   */
  function ifsFailed(item: PlotItem, reason: string): boolean {
    if (!ifsPrevPoints.has(item.id)) return false
    const prev = ifsPrevPoints.get(item.id)
    ifsPrevPoints.delete(item.id)
    if (prev === item.ifsPoints) return false
    item.ifsPoints = prev
    item.error = undefined
    item.ifsNote = `${reason}。点の数を ${(prev ?? 100_000).toLocaleString()} に戻しました`
    schedule(item, 0)
    return true
  }

  /** 保存した IFS の点の数（1 以上の整数。上限は置かない。既定の 100,000・壊れた値は無し。文書 3 の I1） */
  function savedIfsPoints(n: unknown): number | undefined {
    if (typeof n !== 'number' || !Number.isFinite(n)) return undefined
    const k = Math.max(1, Math.round(n))
    return k === 100_000 ? undefined : k
  }

  /** 保存した点の列の項の数（10〜100,000 の整数。既定の 2,000・壊れた値は無し。文書 11 の PT3） */
  function savedTerms(n: unknown): number | undefined {
    if (typeof n !== 'number' || !Number.isFinite(n)) return undefined
    const k = Math.min(100_000, Math.max(10, Math.round(n)))
    return k === 2000 ? undefined : k
  }

  /** 保存した「点を調べる」の欄（壊れた・別の版の保存データは捨てる。文書 11 の PT1） */
  function savedProbe(p: unknown): PlotItem['setProbe'] {
    if (!p || typeof p !== 'object') return undefined
    const { point, eps, metric } = p as Record<string, unknown>
    return { point: typeof point === 'string' ? point : '', eps: typeof eps === 'string' ? eps : '', metric: metric === 1 || metric === 0 ? metric : 2 }
  }

  /** 点を調べる欄を計算エンジン用にする（調べないなら空の文字列。点・半径・距離の種類を改行でつなぐ。文書 11 の PT1） */
  function probeFor(item: PlotItem): string {
    const p = item.setProbe
    if (!p) return ''
    const text = (s: string) => (s.trim() === '' ? '' : latexToText(s))
    return [text(p.point), text(p.eps), String(p.metric)].join('\n')
  }

  /** 点を調べる・やめる、欄を変えたとき（計算し直す。文書 11 の PT1） */
  function setSetProbe(item: PlotItem, p: PlotItem['setProbe']) {
    item.setProbe = p
    schedule(item, 0)
  }

  /** 結び目の図の切れ目の長さ（文書 1 の U4。線の太さの 5 倍の画素を、表示の座標で。有効数字 2 桁。
   *  2026-12-10 の文書 1 の区切りで 3 倍から広げた（下を通る線の切れ目が見えにくかった）） */
  function knotGapFor(item: PlotItem): number {
    const px = viewer ? viewer.pixelSizeAt([0, 0, 0]) : 0
    const gap = 5 * (item.lineWidth ?? 2) * px
    return gap > 0 && Number.isFinite(gap) ? Number(gap.toPrecision(2)) : 0
  }

  /**
   * 行をまたぐ結び目の図（#369）: 2D 表示の ⚙「結び目の図」の行の、切る前の線と計算エンジンが返したメッシュ（その行の中だけを切ったもの）。
   * 計算エンジンは行ごとに計算するので、別の行の線との交わり（絡み目の成分を行に分けた例）は画面がまとめて切る（knotLinks.ts）
   */
  const knotRows = new Map<number, KnotRow & { viewer: Viewer }>()
  /** 行をまたいで切った線で描いている行（行が減ったら、計算エンジンが返したメッシュに戻す） */
  const knotAcross = new Set<number>()

  /** 行の結果が届いたとき（setPlot の後）: 結び目の図の行なら線を覚え、そうでなくなった行は忘れて、切り直す */
  function noteKnotRow(item: PlotItem, req: PlotRequest, mesh: MeshData, target: Viewer) {
    const had = knotRows.has(item.id)
    if (req.flat && item.knotDiagram && mesh.knotLines && req.knotGap) {
      knotRows.set(item.id, { key: knotKey(req.space, mesh.origin), mesh, lines: mesh.knotLines, gap: req.knotGap, viewer: target })
    } else knotRows.delete(item.id)
    knotAcross.delete(item.id) // setPlot が計算エンジンのメッシュで描き直した
    if (had || knotRows.has(item.id)) relinkKnots()
  }

  /** 同じ画面・同じ表示の、見えている結び目の図の行をまとめて切り直す（行が 1 つだけになった行は、計算エンジンのメッシュに戻す） */
  function relinkKnots() {
    const byViewer = new Map<Viewer, Map<number, KnotRow>>()
    for (const [id, row] of knotRows) {
      const item = items.find((it) => it.id === id)
      // 消した行・⚙ を切った行・別の画面へ移った行は忘れる
      if (!item || !item.knotDiagram || viewerFor(id) !== row.viewer) {
        knotRows.delete(id)
        knotAcross.delete(id)
        continue
      }
      // 隠した行は、ほかの行を切らない（覚えておき、表示したら切り直す）
      if (!item.visible) continue
      let group = byViewer.get(row.viewer)
      if (!group) byViewer.set(row.viewer, (group = new Map()))
      group.set(id, row)
    }
    for (const [target, group] of byViewer) {
      const out = cutAcrossRows(group, (lines, lens, gaps) => knotCutRows(lines, lens, gaps, relinkKnots))
      if (!out) return // 画面のスレッドの WASM を読み込み中（読み終わったら呼び直す）
      for (const [id, positions] of out) {
        const row = group.get(id)!
        const item = items.find((it) => it.id === id)!
        if (positions !== row.mesh.positions) {
          target.setPlot(id, { ...row.mesh, positions }, item)
          knotAcross.add(id)
        } else if (knotAcross.delete(id)) target.setPlot(id, row.mesh, item)
      }
    }
  }

  // 結び目の図の行を隠した・表示した・消したとき、残りの行を切り直す（#369）
  $effect(() => {
    void items.filter((it) => it.knotDiagram).map((it) => `${it.id}:${it.visible}`).join(',')
    untrack(() => {
      if (knotRows.size > 0) relinkKnots()
    })
  })

  /** 結び目の図を描く・やめるとき（文書 1 の U4。計算エンジンが切るので、計算し直す） */
  function setKnotDiagram(item: PlotItem, on: boolean) {
    item.knotDiagram = on || undefined
    schedule(item, 0)
  }

  /**
   * リーマン面で描くか（文書 1 の R2・R4）。3D 表示で、複素数の色分けをしている陽関数か、方程式 {(z, w) | P(z, w) = 0} の行
   * （計算エンジンはそれ以外の行ではビットを読まない。方程式の行かは計算エンジンが決めるので、色分けをしていなくても渡す。
   * 保存した行を開いた最初の描画では、まだ方程式の行か分からないため）
   */
  function riemannOn(item: PlotItem, flat: boolean): boolean {
    return !!item.riemannSurface && !flat && item.complexMode !== 'param'
  }

  /** 保存したリーマン面の枚数（D2。1〜9 の整数。既定の 3 と壊れた値は無しにする） */
  function savedRiemannSheets(n: unknown): number | undefined {
    if (typeof n !== 'number' || !Number.isFinite(n)) return undefined
    const k = Math.min(RIEMANN_SHEETS_MAX, Math.max(1, Math.round(n)))
    return k === RIEMANN_SHEETS_DEFAULT ? undefined : k
  }

  /** リーマン面で描く・やめるとき（文書 1 の R2・D1。計算し直す） */
  function setRiemannSurface(item: PlotItem, on: boolean) {
    item.riemannSurface = on || undefined
    schedule(item, 0)
  }

  /** リーマン面の打ち切りの枚数（D2。計算し直す） */
  function setRiemannSheets(item: PlotItem, n: number) {
    item.riemannSheets = savedRiemannSheets(n)
    schedule(item, 0)
  }

  /** 次元を測る・やめるとき（文書 3 の I4。計算エンジンが測るので、計算し直す） */
  function setDimension(item: PlotItem, on: boolean) {
    item.dimension = on || undefined
    schedule(item, 0)
  }

  /** 位相を調べる・やめるとき（文書 1 の U0。計算エンジンが測るので、計算し直す） */
  function setTopology(item: PlotItem, on: boolean) {
    item.topology = on || undefined
    schedule(item, 0)
  }

  /** ⚙ の「描き方」（文書 16 の D3）: 標本の面・辺だけ・外側の境界 */
  function setDrawMode(item: PlotItem, mode: DrawMode) {
    item.edges = mode === 'edges'
    item.apparent = mode === 'outline' || mode === 'section' ? mode : undefined
    schedule(item, 0)
  }

  /** 常微分方程式の初期値の欄を、計算エンジン用の式にする（変換できない欄は空 = 既定の値。誤りは計算エンジンに任せない） */
  function odeInitFor(item: PlotItem): string[] {
    return (item.ode?.init ?? []).map((s) => (s.trim() === '' ? '' : latexToText(s)))
  }

  /** 常微分方程式の初期値の欄を変えた（計画 M9） */
  function setOdeInit(item: PlotItem, k: number, latex: string) {
    // 条件が別の行にあれば、その行を書き換える（文書 33 の TI7）。打ち直しで空になった間は、行を消さない
    for (const other of items.filter((it) => odeGiven.get(item.id)?.rows.includes(it.id))) {
      const states = writtenStates(item.latex, item.odeStates)
      if (!states || !odeConditions(other.latex).some((c) => c.label === states[k])) continue
      const next = latex.trim() === '' ? null : rowWithInit(other.latex, states, k, latex)
      if (next !== null) setLatex(other, next)
      return
    }
    const init = [...(item.ode?.init ?? [])]
    while (init.length <= k) init.push('')
    init[k] = latex
    item.ode = { init, t0: item.ode?.t0 }
    // 行に条件 y(0) = … があれば、行も書き換える（#168）
    const row = item.odeStates ? rowWithInit(item.latex, writtenStates(item.latex, item.odeStates)!, k, latex) : null
    if (row !== null) setLatex(item, row)
    else schedule(item, 0)
  }

  /** 常微分方程式の初期時刻の欄を変えた（#131。空なら 0） */
  function setOdeStart(item: PlotItem, latex: string) {
    const others = items.filter((it) => odeGiven.get(item.id)?.rows.includes(it.id))
    if (others.length > 0) {
      for (const other of others) {
        const next = latex.trim() === '' ? null : rowWithStart(other.latex, latex)
        if (next !== null) setLatex(other, next)
      }
      return
    }
    item.ode = { init: [...(item.ode?.init ?? [])], t0: latex }
    item.odeLegacy = undefined
    // 行に条件 y(0) = … があれば、条件の点も書き換える（#168）
    const row = rowWithStart(item.latex, latex)
    if (row !== null) setLatex(item, row)
    else schedule(item, 0)
  }

  /** ベクトル場の矢印の数・長さをそろえるか（計画 M8） */
  function setField(item: PlotItem, patch: FieldOptions) {
    item.field = { ...item.field, ...patch }
    // 白黒だけの切り替えは、画像の塗り方だけ（計算し直さない）
    if (onlyColorKeys(patch, ['licMono'])) viewerFor(item.id)?.setStyle(item.id, item)
    else schedule(item, 0)
  }

  function setWalls(item: PlotItem, on: boolean) {
    item.walls = on
    schedule(item, 0)
  }

  /** 式の中の実数を複素数として評価するか（#135） */
  function setComplexEval(item: PlotItem, on: boolean) {
    item.complexEval = on || undefined
    schedule(item, 0)
  }

  /**
   * z を複素数 x + iy として読むか（文書 6 の Z6）。入れたとき、複素数の色分けが「しない」なら「高さ |f|」にし（2D は偏角の色の塗り）、
   * 外したら入れる前の色分けに戻す
   */
  function setComplexZ(item: PlotItem, on: boolean) {
    // 行の「ℂ」を使ったことのある行は、そちらの覚えた見た目で切り替える
    if (item.complexRow || !on) return setComplexRow(item, on)
    if (!item.complexZ) {
      item.complexZFrom = item.complexMode ?? 'off'
      if (item.complexZFrom === 'off') item.complexMode = 'abs'
    }
    item.complexZ = true
    schedule(item, 0)
  }

  /** 行をブール代数（論理回路の記法）として読むか（文書 9 の BL1） */
  function setBoolean(item: PlotItem, on: boolean) {
    item.boolean = on || undefined
    schedule(item, 0)
  }

  /** 表示していない座標の見せ方を変える。見せ方・枚数が変わったら計算し直し、色・不透明度だけなら描き方だけ変える */
  function setHidden(item: PlotItem, patch: Partial<HiddenStyle>) {
    const prev = hiddenOf(item.hidden, item.valueSign)
    const next = { ...prev, ...patch }
    // 霧の設定を初めて変えても、今の描き方（切り欠きか霧か）は変えない
    item.volumeLook ??= volumeLookOf(item)
    // 陰関数の F の値に切り替えたら、F = 0 の面がぼやけて見える形にする。色は式の色の明暗（ぼやけた面は F ≈ 0 の所だけなので、
    // viridis・turbo だと真ん中の 1 色になる）
    if (next.mode === 'field' && prev.mode !== 'field' && !patch.opacity) {
      next.opacity = 'zero'
      next.count = 4
      if (next.colormap === 'viridis') next.colormap = 'shade'
    }
    item.hidden = next
    // 見せ方を選んだら、奥行きをまとめるのはやめる
    if (patch.mode && sightOf(item.view)) setView(item, { [SIGHT]: undefined })
    // ほかの見せ方のために用意した範囲は、値の色塗りに持ち込まない（自分で決めた範囲は残す）
    if (paintsValues(next.mode) && !paintsValues(prev.mode)) {
      for (const [n, r] of Object.entries(item.ranges)) if (/^w\d*$/.test(n) && r[0] === String(space.sliceMin) && r[1] === String(space.sliceMax)) delete item.ranges[n]
    }
    if (usesHiddenRanges(next.mode)) ensureHiddenRanges(item)
    // 見せ方を切り替えたら、面の濃さをその見せ方の既定値にする（自分で動かした値は変えない）。
    // 等値面・塗り分けは重なった面が見えるように薄く、伝達関数は面の濃さを全体の不透明度に掛けるので 100%
    // 複素数の等式の跡は面（色 = 動かした座標）なので、薄くしない
    if (next.mode !== prev.mode && (item.opacity === 1 || item.opacity === HIDDEN_OPACITY[prev.mode])) {
      item.opacity = next.mode === 'stack' && (item.complexCoords || /^複素数/.test(item.kind ?? '')) ? 1 : HIDDEN_OPACITY[next.mode]
    }
    // 不等式の領域: 境目の面は最初から半透明（45%）にしているので、霧にするときは不透明に、境目の面に戻すときは 45% に戻す
    if (/^不等式の領域/.test(item.kind ?? '')) {
      if (next.mode === 'fog' && prev.mode !== 'fog' && item.opacity === 0.45) item.opacity = 1
      if (prev.mode === 'fog' && next.mode === 'slice' && item.opacity === 1) item.opacity = 0.45
    }
    syncShell(item)
    syncCut(item)
    const recompute = next.mode !== prev.mode || (next.count !== prev.count && next.mode !== 'volume' && next.mode !== 'field')
    if (recompute) schedule(item, next.mode === prev.mode ? 150 : 0)
    else viewerFor(item.id)?.setStyle(item.id, item)
  }

  /** 隠れた座標を範囲で動かす見せ方の間は、今の値の切り口をその図に重ねる（見せ方は変えない） */
  function showCut(item: PlotItem) {
    if (item.hidden && usesHiddenRanges(item.hidden.mode) && !item.hidden.now) setHidden(item, { now: true })
  }
  /** この行の図が、座標 k の断面の値によらないか（その座標を範囲で動かして描いている） */
  function sweepsCoord(item: PlotItem, k: number): boolean {
    const [mode, name] = [item.hidden?.mode, coordName(k)]
    return !!mode && usesHiddenRanges(mode) && !flat && !ndView && !item.error && (!!item.ranges[name] || (paintsValues(mode) && solvedFor(item.latex, [name])))
  }

  /** この式の断面の値（式だけの値があればそれ、無ければ次元の設定の値） */
  function sliceFor(item: PlotItem): number[] {
    return space.slice.map((v, k) => item.slice?.[coordName(k)] ?? v)
  }

  /** この式だけの断面の値を決める（null なら、次元の設定の値に戻す） */
  function setItemSlice(item: PlotItem, name: string, v: number | null) {
    const next = { ...(item.slice ?? {}) }
    if (v === null) delete next[name]
    else next[name] = v
    item.slice = next
    schedule(item, v === null ? 0 : 30)
  }

  /**
   * 座標を複素数にする・やめる。する場合、次元が 6 未満なら 6 にする（虚部に w, w₂, w₃ を使う）。
   * やめたら、ほかに入れている行が無ければ、入れる前の次元と表示する軸に戻す（lib/complexCoords.ts。文書 14 の区切りの直し 組 A）
   */
  function setComplexCoords(item: PlotItem, on: boolean) {
    if (on && item.complexShadow) setShade(item, false)
    item.complexCoords = on
    const others = items.filter((it) => it !== item)
    // 虚部の軸は 3D でしか見えないので、2D から入れたら 3D にする（外したら 2D に戻す）
    const back = !on && !flat && space.complexFrom?.flat
    const next = on ? complexCoordsOn(space, !items.some((it) => mentionsZ(it.latex)), flat) : complexCoordsOff(space, others.some((it) => it.complexCoords), dimsFor(others.flatMap((it) => it.usedParams)))
    if (next && next.dims !== space.dims) setLayout(next)
    else if (next) space = next
    if (on ? flat : back && !space.complexFrom) setFlat(!on)
    schedule(item, 0)
  }

  /** 見せ方ごとの面の濃さの既定値 */
  const HIDDEN_OPACITY: Record<HiddenStyle['mode'], number> = { slice: 1, layers: 1, planes: 0.6, volume: 1, stack: 0.45, field: 1, fog: 1 }

  /** 表示していない座標の範囲の欄を使う見せ方か（断面・陰関数の F の値・不等式の領域の霧は、断面の値を使う） */
  const usesHiddenRanges = (mode: HiddenStyle['mode']) => mode !== 'slice' && mode !== 'field' && mode !== 'fog'

  /** 見せ方が断面でないとき、式が使っている表示していない座標の範囲の入力欄を用意する（断面のスライダーの範囲）。用意したら true */
  function ensureHiddenRanges(item: PlotItem): boolean {
    let added = false
    // 値の色塗り（w = f）の範囲は、決めていなければ値の全体
    if (item.hidden && paintsValues(item.hidden.mode)) return false
    // 1 つ目の座標だけ断面のスライダーの範囲にし、ほかは今の断面の値で止める（範囲の無い座標は、計算エンジンが断面の値を使う）。
    // 全部を動かすと、組み合わせの数だけ図形が増えて重く、見たい形も分からなくなる
    // （6 次元の (x + iw)² + (y + iw₂)² + (z + iw₃)² = 1 で z・w₂・w₃ の 64 通り）
    let first = !Object.keys(item.ranges).some((n) => {
      const k = Array.from({ length: space.dims }, (_, j) => j).find((j) => coordName(j) === n)
      return k !== undefined && !space.axes.includes(k)
    })
    for (let k = 0; k < space.dims; k++) {
      const name = coordName(k)
      if (space.axes.includes(k) || !item.usedParams.includes(name) || name in item.ranges) continue
      if (!first) continue
      item.ranges[name] = [String(space.sliceMin), String(space.sliceMax)]
      first = false
      added = true
    }
    return added
  }

  /** 計算担当に渡す見せ方（断面なら null） */
  function hiddenRequest(item: PlotItem): { mode: number; count: number } | null {
    const h = item.hidden
    if (!h || h.mode === 'slice') return null
    return { mode: HIDDEN_MODE_ORDER.indexOf(h.mode), count: h.count }
  }

  function setComplexMode(item: PlotItem, mode: ComplexMode) {
    // ℂ を押した行の ⚙ の「高さ」は、式の下の［高さ］と同じ
    if (item.complexZ && item.complexRow && mode !== 'off' && mode !== 'param') return setComplexView(item, { view: 'height', height: mode })
    item.complexMode = mode
    schedule(item, 0)
  }

  function setGrid(item: PlotItem, grid: GridStyle) {
    item.grid = grid
    viewerFor(item.id)?.setStyle(item.id, item)
  }

  function toggle(item: PlotItem) {
    item.visible = !item.visible
    viewerFor(item.id)?.setStyle(item.id, item)
    partnersChanged()
    // 非表示の間に変わっていたら、表示したときに計算し直す
    if (item.visible && item.stale) schedule(item, 0)
    recheckCoordConstants(item)
  }

  // ---- 表示範囲 ----

  const axes = ['x', 'y', 'z'] as const

  // ---- 次元（4次元以上）----

  /** ⚙ の「4次元の遠近感」が指す強さ。4 次元以上で見ているときはその透視、3D・2D では隠れた座標の縮み方（軸と目盛りは縮まないので、標準は 0） */
  const depth4 = () => (ndView ? strengthOf(ndView) : space.perspective)
  /** byHand: 欄・スライダーを手で動かした（計測を抜ける）。式で決めた欄の更新では抜けない */
  function setDepth4(v: number, byHand = true) {
    if (byHand) setMeasuring(false)
    if (ndView) changeNdView({ strength: v })
    else {
      space.perspective = v
      replotAll(0)
    }
  }
  let space = $state<Space>({
    dims: 3,
    axes: [0, 1, 2],
    slice: [0, 0, 0],
    sliceMin: SLICE_RANGE[0],
    sliceMax: SLICE_RANGE[1],
    ranges: [null, null, null],
    samples: 24,
    rotation: Array(10).fill(0), // 5次元の回転（5C2 = 10 通り）
    center: Array(5).fill(0),
    perspective: 0,
    flatPlane: 2,
    flatPos: [0, 0, 0],
    flatTilt: [0, 0],
  })
  /** 断面の値の範囲の欄（次元の設定と、射影と断面の札） */
  const sliceEnds = $derived<SliceEndsHost>({
    range: [space.sliceMin, space.sliceMax],
    note: sliceRangeNote,
    fields: { of: (key) => fieldBinding(key), onAddSlider: addSliderTop },
    onEnd: (k, v) => applySliceRange(k, v),
    onDone: () => applySliceRange(),
  })

  /** 「範囲で重ねる」にしている、表示していない座標の番号（式の下の「断面」「影」の文に使う） */
  const rangedCoords = $derived(space.ranges.flatMap((r, k) => (r && !space.axes.includes(k) ? [k] : [])))
  /** 虚部の座標を Im x・Im y・Im z と呼ぶか: 座標を複素数にした行があり、w などを実の座標として使う行が無い */
  const partsNamed = $derived(
    items.some((it) => it.complexCoords && it.visible) && !items.some((it) => !it.complexCoords && it.visible && ['w', 'w2', 'w3'].some((n) => it.usedParams.includes(n))),
  )
  /** 宣言 (x, y, z) ∈ ℂ³ の一覧の、軸の呼び名（x = Re x, y = Im x, z = Re y, …）。宣言を使わずに座標で描く行が混ざれば、座標の名前のまま */
  const givenAxes = $derived.by(() => {
    const drawn = items.filter((it) => it.visible && !it.param && !it.error && !isAux(it) && !!it.kind && !it.kind.includes('この一覧の行で使います'))
    const named = drawn.map((it) => placedNames(it.kind))
    return named.some((n) => n !== null) ? sharedNames(named.filter((n, k) => n !== null || /(?:^|[^a-zA-Z\\])[xyzw](?![a-zA-Z])/.test(drawn[k].latex))) : null
  })
  /** 画面に出す座標の名前 */
  const axisText = (n: string) => givenAxes?.[n] ?? (partsNamed ? partName(n) : prettyName(n))
  /** 画面の横・奥・縦の軸に表示している座標の名前 */
  const axisNames = $derived((!flat && ndView && isMany(ndView) ? wideAxes(space, ndView) : space.axes).map(coordName))
  /**
   * 画面の横・奥・縦に出している座標の名前（2D では断面の平面に合わせて巡回させた後の名前。文書 10 の SL2）。
   * 設定の欄（表示範囲・3D の切り口）は axisNames（巡回させない）
   */
  const screenNames = $derived((flat ? cycle(space.axes, planeOf(space)) : space.axes).map(coordName))
  /** 小窓の横・縦・奥の座標の名前（中はいつも 2D。本体が 3D 表示でも、2D 表示のときと同じ平面） */
  const paneNames = $derived(cycle(space.axes, planeOf(space)).map(coordName))
  /** 小窓の軸の名前: 小窓の行がどれも同じスライダー 2 つの平面なら、そのスライダーの名前（core/src/views/tensor_picture/plane.rs）。ほかは座標の名前 */
  const paneAxisKey = $derived.by((): string => {
    const own = paneShown.map((it) => (it.scene?.feature === 'tensor_picture' ? (it.scene.knobs ?? []).map((k) => k.name) : []))
    return own.length > 0 && own.every((n) => n.length === 2 && n[0] === own[0][0] && n[1] === own[0][1]) ? own[0].join(' ') : ''
  })
  /** 文字列で比べてから配列にする（点を動かすたびに、軸の枠を作り直さない） */
  const paneAxisNames = $derived(paneAxisKey ? paneAxisKey.split(' ') : paneNames.map(prettyName))

  /** 図をたたいて点を足している行（⚙「点を足す」。いなければ null） */
  let addingPointsId = $state<number | null>(null)
  /** 点を足せる表示か: 元の座標のままの、xy 平面の 2D */
  const pointsAddable = $derived(flat && planeOf(space) === 2 && space.flatCoord === undefined && space.axes.every((a, k) => a === k) && space.rotation.every((a) => a === 0))
  const pointAdder = $derived(pointsAddable && addingPointsId !== null ? items.find((it) => it.id === addingPointsId) : undefined)
  $effect(() => {
    if (addingPointsId !== null && !pointAdder) addingPointsId = null
  })
  function toggleAddPoints(item: PlotItem) {
    zoomPickId = null
    addingPointsId = addingPointsId === item.id ? null : item.id
  }
  /** 分割の行なら、たたいた所（縦の軸に置いていれば高さ）を、増える順の所に足した LaTeX（文書 28。もうある点の上なら、そのまま） */
  function withCut(item: PlotItem, p: [number, number], span: number): string | null {
    const dots = item.scene?.feature === 'partition' ? item.scene.points[0] : undefined
    if (!dots || !canPutItem(item.latex) || axisOrigin(domain.xmin, domain.xmax) !== 0 || axisOrigin(domain.ymin, domain.ymax) !== 0) return null
    const at = part(item.scene!, dots)
    const up = at.length > 5 && at[0] === at[at.length - 3]
    const nodes = Array.from({ length: at.length / 3 }, (_, k) => at[3 * k + (up ? 1 : 0)])
    const text = fieldText(p[up ? 1 : 0], span)
    const k = cutIndex(nodes, Number(text))
    return k === null ? item.latex : putItem(item.latex, k, text)
  }
  /** たたいた所を、行の点の並びの終わりに足す（表示範囲の幅の 10⁻³ の刻みに丸める） */
  function addPointAt(item: PlotItem, p: [number, number]): boolean {
    const span = viewer?.viewSpan() ?? 20
    const latex = withCut(item, p, span) ?? withPoint(item.latex, [Number(fieldText(p[0], span)), Number(fieldText(p[1], span))])
    if (latex === null) {
      addingPointsId = null
      return false
    }
    setLatex(item, latex)
    schedule(item, 0)
    return true
  }

  // 数式キーボードの「変数」のタブに、今の次元の座標を並べる
  $effect(() => setKeyboardDims(space.dims))

  $effect(() => {
    // 斜めの断面（SL10）の 2D の軸は、面の中の座標 u・v（目盛りは面の中の距離）
    const tilted = flat && flatSlice && isTilted(flatTiltView)
    // 座標面（SL12）の 2D の軸は、画面に置いた座標系の座標の名前
    const sv = surfaceView
    // 長さで開いた図（SL13）の横・奥は、倍率の元の名前を付けた長さ（円柱の「ρθ」）
    const shape = surfaceShape
    const open = !!sv && !!shape && surfaceUnrollable && sv.st.unroll !== false
    const placed = sv && open && shape ? [unrolledName(shape, 0, sv.placed[0], sv.names[sv.st.plane]), unrolledName(shape, 1, sv.placed[1], sv.names[sv.st.plane]), sv.placed[2]] : sv?.placed
    // パラメータの平面（文書 18 の PP3）: 小窓が出ている間、横・縦の名前を束ねた文字に（傾けた断面・座標面の名前は替えない）
    const plane = !placed && !tilted ? paneAxes : null
    const names = screenNames.map(axisText).map((n, i) => (i < 2 && plane?.[i] ? prettyName(plane[i]) : n))
    viewer?.setAxisNames(placed ? placed : tilted ? ['u', 'v', prettyName(screenNames[2])] : names)
  })

  function setLayout(next: Space) {
    if (next.dims !== space.dims || next.axes.some((axis, i) => axis !== space.axes[i])) viewer?.clearRotationTrails()
    // 次元が変わったら、グループの回転も同じ座標の組の角度を引き継いで作り直す
    if (next.dims !== space.dims) {
      resizeRotations(space.dims, next.dims)
    }
    space = next
    // 数の欄の式（文書 20 の PF1）: 「固定」でなくなった座標の断面の値・回転の次元より先の座標の回転の式は外す
    // （グループの鍵 group.N.rot.ij も staleLayoutKeys が見る）
    const stale = (keys: string[]) => new Set(staleLayoutKeys(keys, isFixedCoord, rotDims(next.dims)))
    const global = stale(Object.keys(fieldExprs))
    dropFieldKeys(undefined, (k) => global.has(k))
    for (const it of items) {
      if (!it.fieldExprs) continue
      const own = stale(Object.keys(it.fieldExprs))
      dropFieldKeys(it, (k) => own.has(k))
    }
    updateSpaceRangeErrors()
    replotAll(0)
  }

  // ---- 回転（式ごとの回転・複数の式の同期）----
  //
  // 標準では、式ごとに自分だけの回転（item.rotation, item.center）で描く。
  // 「全体と同じ」にした式は全体の回転（space.rotation, space.center）で描く。
  // 同じグループの式は、そのグループの回転で描く（角度を変えると、まとめて回る）。
  // 回転の番号（gid）: 0 は全体、正の数はグループ、負の数 −id は式 id だけの回転

  let groups = $state<RotationGroup[]>([])
  let nextGroupId = 1
  /** 全体の回転の、再生の速さの比（座標の組 '0.3' → 比。1 の組は書かない。グループは RotationGroup の rates、この式だけの回転は item.rotRates） */
  let rotRates = $state<Record<string, number> | undefined>()

  /** 式が使う回転の番号（この式だけなら −id。入っていたグループが無くなっていれば全体） */
  function groupIdOf(item: PlotItem): number {
    const g = item.rotGroup
    if (g === undefined) return -item.id
    return g && groups.some((x) => x.id === g) ? g : GLOBAL_GROUP
  }

  /** 回転角がすべて 0、中心が原点 */
  function zeroRotation(dims = space.dims) {
    return { rotation: pairs(rotDims(dims)).map(() => 0), center: Array(rotDims(dims)).fill(0) }
  }

  /** 回転 gid の回転角と中心 */
  function rotationIn(gid: number): { rotation: number[]; center: number[] } {
    if (gid < 0) {
      const it = items.find((x) => x.id === -gid)
      const zero = zeroRotation()
      return { rotation: it?.rotation ?? zero.rotation, center: it?.center ?? zero.center }
    }
    const g = groups.find((x) => x.id === gid)
    return g ? { rotation: g.rotation, center: g.center } : { rotation: space.rotation, center: space.center }
  }

  /** 回転 gid の、再生の速さの比 */
  function ratesIn(gid: number): Record<string, number> {
    return (gid < 0 ? items.find((x) => x.id === -gid)?.rotRates : gid === GLOBAL_GROUP ? rotRates : groups.find((x) => x.id === gid)?.rates) ?? {}
  }
  function setRates(gid: number, all: Record<string, number>) {
    const rates = savedRates(Object.fromEntries(Object.entries(all).filter(([, r]) => r !== 1)))
    const owner = gid < 0 ? items.find((x) => x.id === -gid) : undefined
    const g = groups.find((x) => x.id === gid)
    if (owner) owner.rotRates = rates
    else if (g) g.rates = rates
    else if (gid === GLOBAL_GROUP) rotRates = rates
  }

  /** 次元が変わったとき、グループと式ごとの回転を、同じ座標の組の角度を引き継いで作り直す */
  function resizeRotations(from: number, to: number) {
    groups = groups.map((g) => ({ ...g, ...resizeRotation(g.rotation, g.center, from, to) }))
    for (const it of items) {
      if (!it.rotation) continue
      const r = resizeRotation(it.rotation, it.center ?? [], from, to)
      it.rotation = r.rotation
      it.center = r.center
    }
  }

  /** 式を描くときの回転角と中心 */
  function rotationOf(item: PlotItem) {
    return rotationIn(groupIdOf(item))
  }

  /** 回転 gid を変える。その回転で描く式だけを計算し直す */
  function setRotation(gid: number, rotation: number[], center: number[]) {
    if (gid < 0) {
      const it = items.find((x) => x.id === -gid)
      if (!it) return
      it.rotation = rotation
      it.center = center
      if (!it.param) schedule(it, 0)
      return
    }
    const g = groups.find((x) => x.id === gid)
    if (g) {
      g.rotation = rotation
      g.center = center
    } else {
      space.rotation = rotation
      space.center = center
    }
    for (const it of items) if (!it.param && groupIdOf(it) === (g ? gid : GLOBAL_GROUP)) schedule(it, 0)
  }

  /** 新しいグループを作る。回転は from（グループの番号）の今の回転を引き継ぐ */
  function createGroup(from: number): number {
    const { rotation, center } = rotationIn(from)
    const used = new Set(groups.map((g) => g.name))
    let n = 1
    while (used.has(`グループ ${n}`)) n++
    const g: RotationGroup = { id: nextGroupId++, name: `グループ ${n}`, rotation: [...rotation], center: [...center], rates: savedRates({ ...ratesIn(from) }) }
    groups.push(g)
    return g.id
  }

  /**
   * 式をグループ gid に入れる（'new' なら新しいグループを作って入れる、OWN_GROUP ならこの式だけの回転にする）。
   * 新しいグループ・この式だけの回転は、今の回転を引き継ぐ
   */
  function setItemGroup(item: PlotItem, gid: number | 'new') {
    const from = groupIdOf(item)
    if (gid === OWN_GROUP) {
      if (from < 0) return
      const { rotation, center } = rotationIn(from)
      item.rotation = [...rotation]
      item.center = [...center]
      item.rotRates = savedRates({ ...ratesIn(from) })
      item.rotGroup = undefined
    } else {
      const to = gid === 'new' ? createGroup(from) : gid
      if (to === from) return
      item.rotGroup = to
    }
    if (from < 0) delete playing[from] // この式だけの回転の再生は、ほかの回転に移ったら止める
    // この式だけの回転の欄の式（文書 20 の PF1）は、ほかの回転に移ったら外す（移った先の回転の値は動かさない）
    if (from < 0) dropFieldKeys(item, (k) => rotPartOf(k) !== null)
    if (from < 0) trailGroups = trailGroups.filter((id) => id !== from)
    viewerFor(item.id)?.clearRotationTrail(item.id)
    schedule(item, 0)
  }

  function renameGroup(gid: number, name: string) {
    const g = groups.find((x) => x.id === gid)
    if (g && name.trim()) g.name = name.trim()
  }

  /** グループを解散する（入っていた式は、グループの今の回転を引き継いで、その式だけの回転になる） */
  function removeGroup(gid: number) {
    for (const it of items) {
      if (it.rotGroup === gid) setItemGroup(it, OWN_GROUP)
    }
    groups = groups.filter((g) => g.id !== gid)
    // グループの回転の欄の式（文書 20 の PF1）も外す
    dropFieldKeys(undefined, (k) => k.startsWith(`group.${gid}.`))
    delete playing[gid]
    trailGroups = trailGroups.filter((id) => id !== gid)
    if (rotTab === gid) rotTab = GLOBAL_GROUP
    animationChanged()
  }

  /** グループごとの式の数 */
  const groupSizes = $derived.by(() => {
    const out: Record<number, number> = {}
    for (const it of items) if (it.rotGroup) out[it.rotGroup] = (out[it.rotGroup] ?? 0) + 1
    return out
  })

  /** グラフを描く式（パラメータの行でないもの） */
  const plotItems = $derived(items.filter((it) => !it.param && !isAux(it)))

  // ---- 座標系（計画 9 章の S37） ----

  let coordSystems = $state<CoordSystem[]>([])
  let nextCoordId = 1
  /** 座標系の設定で表示している座標系の番号 */
  let coordTab = $state(0)
  /** 移行を再生している座標系の番号 */
  let playingMorph = $state<number[]>([])
  /** 再生中の移行の向き（+1 で 1 へ、−1 で 0 へ） */
  const morphDir = new Map<number, number>()

  /** 式が使う座標系（選んでいない・消えていれば undefined） */
  function coordOf(item: PlotItem): CoordSystem | undefined {
    return item.coordSys === undefined ? undefined : coordSystems.find((c) => c.id === item.coordSys)
  }

  /**
   * 座標系を選んでいない式が θ・φ・ρ を使っていれば、自動で使う座標系（2D は極座標、3D は円柱座標・球座標）。
   * 同じ名前のパラメータ・定義があれば使わない。
   * 座標の名前の定数の行（r = 0.5）は、ほかの見えている行がその名前を座標でない意味で使っているか、「スライダーを追加」で足した行なら
   * パラメータ（文書 21 の D14）。この行はパラメータになった後も毎回決め直す（使う行を消せば円・円柱・球に戻る）
   */
  function autoCoordOf(item: PlotItem): AutoCoord | null {
    if (item.coordSys !== undefined && coordOf(item)) return null
    if (mapOf(item)) return null
    if (item.param && !COORD_PARAM_NAMES.has(item.param.name)) return null
    // 微分方程式 \dot\theta=\omega の θ は、座標でなく時間で変わる状態
    const states = odeLine(item.latex)
    if (states && [...states.unknowns.keys()].some((n) => COORD_PARAM_NAMES.has(n))) return null
    let text: string
    try {
      text = rowText(item.latex, item.view)
    } catch {
      return null
    }
    // 係数を回す道 c=ke^{iθ} と、その範囲 0≤θ≤2π の θ は、座標でなく道の文字（views/braidRows.ts）
    if (/theta|phi/.test(text) && tracesRoots(item)) return null
    const own = coordConstantName(text)
    if (item.param && item.param.name !== own) return null
    const defined = new Set<string>(Object.keys(currentParams()))
    // この行そのもののパラメータ（前に決めた r）は除く（ほかの行の同じ名前のパラメータ・定義は下で足し直す）
    if (item.param) defined.delete(item.param.name)
    // 成分・行列で決める ρ_{ii'}=Σ…・φ=e_1⊗e_1 の ρ・φ は、この行が決める名前
    const head = /^\s*(rho|phi)\s*=|^\s*\{?(rho|phi|theta)\}?_\([^()]*\)\s*=/.exec(text)
    if (head && (head[2] || valueDefs.get(item.id) === head[1])) defined.add(head[1] ?? head[2])
    const nonCoord = new Set<string>()
    let metric = false
    for (const it of items) {
      if (it === item) continue
      // 計量の行がある一覧の g_{ij}V^iV^j=1+4r²・K=1/r² の r は、計量の座標（曲線の式でない）
      if (!metric && /^\s*(?:ds|g)/.test(it.latex)) {
        try {
          metric = metricRow(rowText(it.latex, it.view))
        } catch {
          // 変換できない行は使わない
        }
      }
      const d = defNameOf(it)
      if (d) defined.add(d)
      if (it.param) defined.add(it.param.name)
      else for (const n of odeLine(it.latex)?.unknowns.keys() ?? []) if (COORD_PARAM_NAMES.has(n)) defined.add(n)
      if (own && it.visible && !it.param && !isAux(it)) {
        try {
          const row = rowText(it.latex, it.view)
          for (const n of nonCoordUses(row)) nonCoord.add(n)
          // 係数を回す道 c=re^{iθ} の r は、道の半径のパラメータ（views/braidRows.ts）
          if (own === 'r' && /(?:^|[^A-Za-z{])r(?:e\^|[^A-Za-z]|$)/.test(row) && tracesRoots(it)) nonCoord.add('r')
        } catch {
          // 変換できない行は使わない
        }
      }
    }
    return autoCoord(text, flat, defined, nonCoord, !!item.slider.added, metric)
  }

  /** パラメータになっていても座標系の自動の判定を決め直す名前（座標の名前の定数の行。D14） */
  const COORD_PARAM_NAMES = new Set(['r', 'theta', 'phi', 'rho'])
  /** 座標の名前の定数の行（r = 0.5・\phi = …）らしい LaTeX（決め直す行を安く選ぶため） */
  const COORD_CONSTANT_LATEX = /^\s*(r|\\(?:var)?(?:theta|phi|rho))\s*=/

  /**
   * ほかの行を書き換えた・消した・表示を切り替えたとき、座標の名前の定数の行（r = 0.5）の、座標系かパラメータかの判定が変われば計算し直す（D14）
   */
  function recheckCoordConstants(except?: PlotItem) {
    for (const it of items) {
      if (it === except || isAux(it) || !COORD_CONSTANT_LATEX.test(it.latex)) continue
      const now = !!it.autoCoord && !it.param
      if (!!autoCoordOf(it) !== now) schedule(it, 0)
    }
  }

  /** 自動の座標系の角度（theta・phi）の範囲（LaTeX。書き換えていなければ、式から決めた初期値） */
  function angleRangeOf(item: PlotItem, angle: string): [string, string] {
    const own = item.angleRanges?.[angle]
    if (own) return own
    let text = ''
    try {
      text = rowText(item.latex, item.view)
    } catch {
      // 初期値は 0〜2π
    }
    return defaultAngleRange(text, angle)
  }

  /** 自動の座標系の角度の範囲を書き換えた */
  function setAngleRange(item: PlotItem, angle: string, side: 0 | 1, value: string) {
    const r = [...angleRangeOf(item, angle)] as [string, string]
    r[side] = value
    item.angleRanges = { ...(item.angleRanges ?? {}), [angle]: r }
    schedule(item, 300)
  }

  /** 計算担当に渡す座標系（計算エンジン用の式に変換する。LaTeX の誤りは投げる） */
  function coordRequest(item: PlotItem): { map: string; ranges: [string, string][]; names: string } | null {
    const m = mapOf(item)
    if (m) {
      item.autoCoord = undefined
      // 線形写像の行（文書 14 の LX5）: 恒等の座標系で、作る範囲は表示範囲。行列は画面が掛ける
      if (m.linearLabel) {
        linearMapped.add(item.id)
        return linearCoordRequest(shownAxes())
      }
      linearMapped.delete(item.id)
      return mapRequest(m)
    }
    const c = coordOf(item)
    if (!c) {
      const a = autoCoordOf(item)
      item.autoCoord = a?.kind
      item.writtenAngles = a ? Object.keys(a.written).filter((n) => a.written[n].lo !== undefined && a.written[n].hi !== undefined) : undefined
      if (!a) return null
      // 半径の範囲は図の範囲（2D で画面に合わせるときは R。VW3）から
      const axes = shownAxes()
      const angle = (name: string): [string, string] => {
        const [lo, hi] = angleRangeOf(item, name)
        // 欄で変えていなければ、行に書いた範囲 0 ≤ θ ≤ 6π を作る範囲にする（条件で切るだけだと、既定の範囲の外が落ちる）
        const own = item.angleRanges?.[name] ? {} : (a.written[name] ?? {})
        const t = (v: string, side: string) => {
          const s = latexToText(v)
          if (s.trim() === '') throw new Error(`${GREEK_NAMES[name] ?? name} の${side}が空です`)
          return s
        }
        return [own.lo ?? t(lo, '最小値'), own.hi ?? t(hi, '最大値')]
      }
      const third: [string, string] = a.kind === 'sphere' ? angle('phi') : [String(domain.zmin), String(domain.zmax)]
      return { map: a.map, ranges: [autoRadius(a.kind, axes, a.signedRadius), angle('theta'), third], names: a.names.join(',') }
    }
    item.autoCoord = undefined
    const text = (latex: string, what: string) => {
      const t = latexToText(latex)
      if (t.trim() === '') throw new Error(`座標系「${c.name}」の${what}が空です`)
      return t
    }
    return {
      map: `(${c.map.map((m, k) => text(m, ` ${'XYZ'[k]} の式`)).join(', ')})`,
      ranges: coordRanges(c).map(([a, b], k) => [text(a, ` ${'xyz'[k]} の範囲`), text(b, ` ${'xyz'[k]} の範囲`)] as [string, string]),
      names: coordNames(c),
    }
  }

  /** 座標系の、描くときに使う範囲（表示範囲に合わせる座標は、今の表示範囲。2D で画面に合わせるときは R。VW3） */
  function coordRanges(c: CoordSystem): CoordSystem['ranges'] {
    return effectiveRanges(c, shownAxes())
  }

  /**
   * 座標の範囲を表示範囲に合わせるかを変える。合わせている間も、書いた範囲（c.ranges）は書き換えないので、
   * やめたときは合わせる前に書いた範囲に戻る（前は、やめたときの表示範囲で上書きして、元の範囲に戻せなかった）
   */
  function setCoordFollow(cid: number, k: number, on: boolean) {
    const c = coordSystems.find((x) => x.id === cid)
    if (!c) return
    const follow = [...(c.follow ?? [false, false, false])] as [boolean, boolean, boolean]
    follow[k] = on
    c.follow = follow
    for (const it of items) if (it.coordSys === cid) schedule(it)
  }

  /**
   * 計算担当に渡す座標の名前（カンマ区切り。計画 S38）。名前が無い・x, y, z のままなら空。
   * 空の名前の座標は x, y, z の名前のまま。同じ名前が 2 つあればエラー
   */
  function coordNames(c: CoordSystem): string {
    const n = (c.names ?? ['x', 'y', 'z']).map((s, k) => engineName(s) ?? 'xyz'[k])
    if (n.join(',') === 'x,y,z') return ''
    if (new Set(n).size < 3) throw new Error(`座標系「${c.name}」の座標の名前が重なっています`)
    // 計算エンジンは英字の並びを 1 文字ずつの変数に分けるので、名前は英字 1 文字か、1 つの名前として読むギリシャ文字（e と i は定数）
    const ok = (s: string) => s in GREEK_NAMES || (/^[A-Za-z]$/.test(s) && s !== 'e' && s !== 'i')
    if (!n.every(ok)) throw new Error(`座標系「${c.name}」の座標の名前は、英字 1 文字（e・i 以外）か θ・φ・ρ・σ・τ・μ・ν にしてください`)
    return n.join(',')
  }

  /** 座標の名前を変えた: その座標系の式を計算し直す */
  function setCoordNames(cid: number, names: [string, string, string]) {
    const c = coordSystems.find((x) => x.id === cid)
    if (!c) return
    c.names = names
    for (const it of items) if (it.coordSys === cid) schedule(it)
  }

  /** 座標系を作る（用意した座標系から。名前は重ならないようにする）。番号を返す */
  function createCoord(preset: CoordSystem['preset']): number {
    const p = COORD_PRESETS[preset]
    const used = new Set(coordSystems.map((c) => c.name))
    let name = p.name
    for (let k = 2; used.has(name); k++) name = `${p.name} ${k}`
    const c: CoordSystem = {
      id: nextCoordId++,
      name,
      preset,
      map: [...p.map],
      names: [...p.names],
      ranges: p.ranges.map((r) => [...r]) as CoordSystem['ranges'],
      // 長さの座標（直交・半径・高さ）は、最初は表示範囲に合わせる（角度などは用意した範囲のまま）
      follow: presetFollow(preset),
      grid: { on: true, faces: 4 },
      morph: 1,
    }
    coordSystems.push(c)
    return c.id
  }

  /**
   * 行列の定義の行（2×2・3×3）を、座標系 T(q) = A q として使う（計画 M7 の線形変換）。同じ行列の座標系がもうあれば、それを開く。
   * 成分は A_{i,j} の形で書くので、行列の成分（スライダーの文字を含む）を変えると座標系も動く
   */
  function useMatrixAsCoord(item: PlotItem) {
    const m = matrixDefinition(item.latex)
    if (!m) return
    const { name, size } = m
    const row = (i: number) => Array.from({ length: size }, (_, j) => `${name}_{${i + 1},${j + 1}}${'xyz'[j]}`).join('+')
    const map: CoordSystem['map'] = [row(0), row(1), size === 3 ? row(2) : 'z']
    const label = `行列 ${latexToText(name).replace(/[{}]/g, '').replace(/^vec_/, '')}`
    let c = coordSystems.find((x) => x.preset === 'custom' && x.map.join('|') === map.join('|'))
    if (!c) {
      c = {
        id: nextCoordId++,
        name: label,
        preset: 'custom',
        map,
        names: ['x', 'y', 'z'],
        ranges: [['-5', '5'], ['-5', '5'], ['-5', '5']],
        follow: [true, true, true],
        grid: { on: true, faces: 4 },
        morph: 1,
      }
      coordSystems.push(c)
    }
    openCoord(c.id)
  }

  /** 座標系の式・範囲を変えた: その座標系の式を計算し直す */
  function setCoordShape(cid: number, map: CoordSystem['map'], ranges: CoordSystem['ranges']) {
    const c = coordSystems.find((x) => x.id === cid)
    if (!c) return
    c.map = map
    c.ranges = ranges
    for (const it of items) if (it.coordSys === cid) schedule(it)
  }

  /** 移行のスライダー: 位置を混ぜ直すだけ（計算し直さない） */
  function setMorph(cid: number, s: number) {
    const c = coordSystems.find((x) => x.id === cid)
    if (!c) return
    c.morph = Math.min(1, Math.max(0, s))
    for (const it of items) if (it.coordSys === cid) viewerFor(it.id)?.setMorph(it.id, c.morph)
    viewer?.setCoordGridMorph(cid, c.morph)
  }

  function renameCoord(cid: number, name: string) {
    const c = coordSystems.find((x) => x.id === cid)
    if (c && name.trim() !== '') c.name = name.trim()
  }

  /** 座標系を消す: 使っていた式は直交座標に戻す */
  function removeCoord(cid: number) {
    coordSystems = coordSystems.filter((c) => c.id !== cid)
    // 座標面で切っていた座標系なら、平面の切り口に戻す（SL12）
    if (space.flatCoord === cid) setFlatCoord(null)
    space.flatCoordState = withoutCoordState(space, cid)
    playingMorph = playingMorph.filter((x) => x !== cid)
    // 座標系の移行 s・座標面の位置の欄の式（文書 20 の PF1）も外す
    dropFieldKeys(undefined, (k) => k.startsWith(`coord.${cid}.`) || k.startsWith(`flatCoord.${cid}.`))
    for (const it of items) {
      if (it.coordSys !== cid) continue
      it.coordSys = undefined
      schedule(it, 0)
    }
  }

  /** 式の座標系を選ぶ（undefined なら直交座標。'new' なら球座標を作って選ぶ） */
  function setItemCoord(item: PlotItem, cid: number | 'new' | undefined) {
    const id = cid === 'new' ? createCoord('sphere') : cid
    if (item.coordSys === id && item.mapCoord === undefined) return
    item.coordSys = id
    item.mapCoord = undefined
    schedule(item, 0)
  }

  // ---- 写像の行を座標系に使う（文書 4 の C2） ----

  /** 式が座標系に選んだ写像の行（選んでいない・消えた・写像の行でない・誤りがあれば undefined） */
  function mapOf(item: PlotItem): PlotItem | undefined {
    if (item.mapCoord === undefined) return undefined
    const m = items.find((it) => it.id === item.mapCoord)
    return m && m !== item && !m.error && (mapCoordLabel(m.kind) || m.linearLabel) ? m : undefined
  }

  /** 座標系の一覧に出す写像の行（自分は除く。写像の行そのものは座標系を選べないので出さない） */
  function mapRowsFor(item: PlotItem): { id: number; label: string; linear?: boolean }[] {
    // 線形写像の行（文書 14 の LX5・D7）も自動で入る。行の種類は結果の鍵で決めた linearLabel（説明の文字列は読まない）
    if (mapCoordLabel(item.kind) || item.linearLabel) return []
    return items.flatMap((m) => {
      if (m === item || m.error) return []
      if (m.linearLabel) return [{ id: m.id, label: m.linearLabel, linear: true }]
      const label = mapCoordLabel(m.kind)
      return label ? [{ id: m.id, label }] : []
    })
  }

  /** 式の座標系に写像の行を選ぶ */
  function setItemMapCoord(item: PlotItem, mid: number) {
    if (item.mapCoord === mid) return
    item.mapCoord = mid
    item.coordSys = undefined
    schedule(item, 0)
  }

  /**
   * 写像の行を座標系にする依頼。式は z = x + iy の平面に描き、(x, y) を (Re f, Im f) へ移す。
   * 作る範囲は写像の行の範囲（長方形なら Re z・Im z、極なら |z| ≤ r の最大を囲む正方形）、縦は表示範囲
   */
  function mapRequest(m: PlotItem): { map: string; ranges: [string, string][]; names: string } {
    const text = (latex: string, what: string) => {
      const t = latexToText(latex)
      if (t.trim() === '') throw new Error(`写像の行の${what}が空です`)
      return t
    }
    const range = (n: string, what: string): [string, string] => {
      const [a, b] = m.ranges[n] ?? CONFORMAL_RANGE[n]
      return [text(a, `${what}の最小値`), text(b, `${what}の最大値`)]
    }
    const z: [string, string] = [String(domain.zmin), String(domain.zmax)]
    if (m.conformal?.polar) {
      const r = range('r', ' r ')[1]
      return { map: latexToText(m.latex), ranges: [[`-(${r})`, r], [`-(${r})`, r], z], names: '' }
    }
    return { map: latexToText(m.latex), ranges: [range('re', ' Re z '), range('im', ' Im z '), z], names: '' }
  }

  /** 写像の行ごとの、描き方を決める値（変わったら、その行を選んだ式を計算し直す） */
  const mapKeys = new Map<number, string>()
  $effect(() => {
    const seen = new Set<number>()
    for (const m of items) {
      seen.add(m.id)
      const key = !m.error && mapCoordLabel(m.kind) ? JSON.stringify([m.latex, m.ranges.re, m.ranges.im, m.ranges.r, m.conformal?.polar ?? false]) : ''
      if ((mapKeys.get(m.id) ?? '') === key) continue
      mapKeys.set(m.id, key)
      untrack(() => {
        for (const it of items) if (it.mapCoord === m.id) schedule(it, 0)
      })
    }
    for (const id of [...mapKeys.keys()]) {
      if (seen.has(id)) continue
      mapKeys.delete(id)
      untrack(() => {
        for (const it of items) if (it.mapCoord === id) schedule(it, 0)
      })
    }
  })

  // ---- 線形写像の行を座標系に使う（文書 14 の LX5） ----

  /** 線形写像の行の鍵（行の id → 鍵。結果が来るたびに入れ替える。写される式に渡す） */
  const linearKeysOf = new Map<number, LinearKeys>()
  /** 線形写像の行を選んで、恒等の座標系で頼んだ式（行が消えた・誤りのときの説明に使う） */
  const linearMapped = new Set<number>()

  /**
   * 線形写像の行の結果が来た: 座標系の一覧の名前と鍵を覚え、この行を選んで恒等の座標系で描いた式に鍵を渡す
   * （行列の成分を動かしても、写される式は計算し直さず、頂点に掛け直すだけ）。鍵が無い結果（描けない表示）なら一覧から外す
   */
  function noteLinearRow(item: PlotItem, source: string, data: MeshData['linear']) {
    if (!data) {
      linearKeysOf.delete(item.id)
      if (item.linearLabel !== undefined) item.linearLabel = undefined
      return
    }
    linearKeysOf.set(item.id, data.keys)
    // 段の数と因子の名前（LX7。スライダーの右端と段の名前・⚙「順に写す」）
    const stages = item.linearStages
    if (!stages || stages.k !== data.keys.k || stages.names.join('\n') !== data.stages.join('\n')) item.linearStages = { k: data.keys.k, names: data.stages }
    const label = linearCoordLabel(source) ?? '線形写像: x ↦ A x'
    if (item.linearLabel !== label) item.linearLabel = label
    for (const it of items) if (it.mapCoord === item.id && linearMapped.has(it.id)) viewerFor(it.id)?.setLinearKeys(it.id, mappedLinearKeys(item))
  }

  /** 線形写像の行の、最後の返事の式・定義・「順に写す」（式の id → linearSig。文書 18 の PP8 の moveLinearKeys が、同じときだけ鍵を作り直す） */
  const linearBase = new Map<number, string>()
  const linearSig = (source: string, defs: string, staged: boolean) => `${staged ? 1 : 0}\u0000${defs}\u0000${source}`
  /**
   * 小窓の線形写像の行の鍵だけを今のパラメータで作り直し、画面の層と、この行を座標系にした式に渡す（文書 18 の PP8。計算を頼まない）。
   * 部品（格子・単位正方形など）は前の返事のままで、行列で決まる部品（固有ベクトル・核と像）は返事が来るまで出さない（LinearLayer.setKeys）。
   * 式の下の動く 1 行（det K(s)）は新しい鍵から、止まった文は前のまま薄く（linearLoose）。
   * 作り直せない（式・定義・「順に写す」・段の数が前の返事と違う・WASM の準備がまだ・層が無い）なら false（呼んだ側が計算を頼む）
   */
  function moveLinearKeys(item: PlotItem, target: Viewer): boolean {
    const base = linearKeysOf.get(item.id)
    const sig = linearBase.get(item.id)
    if (!base || sig === undefined) return false
    let source: string
    try {
      source = rowText(item.latex, item.view)
    } catch {
      return false
    }
    const defs = currentDefinitions(item)
    const staged = stagedOn(item.linear)
    if (linearSig(source, defs, staged) !== sig) return false
    const now = linearKeysNow(source, currentParams(), defs, staged)
    if (!now || now.keys[0] !== base.n || now.keys[1] !== base.k) return false
    const keys: LinearKeys = { ...base, m: now.keys.slice(2), turns: now.turns }
    if (!target.moveLinearKeys(item.id, keys)) return false
    // 前に頼んだ返事（前の値）は捨てる
    latest.set(item.id, (latest.get(item.id) ?? 0) + 1)
    linearKeysOf.set(item.id, keys)
    if (item.linearTurn) item.linearTurn = { ...item.linearTurn, keys }
    item.linearDet = { collapse: now.collapse, final: '' }
    item.linearLoose = true
    for (const it of items) if (it.mapCoord === item.id && linearMapped.has(it.id)) viewerFor(it.id)?.setLinearKeys(it.id, mappedLinearKeys(item))
    return true
  }

  /** 写される式に渡す鍵（行の動かし方 item.linear.path を入れたもの。LX9 の申し送り・LX2）。同じ鍵と動かし方なら同じ物を返す（Viewer が掛け直さない） */
  const mappedKeysMemo = new Map<number, { base: LinearKeys; path: LinearKeys['path']; keys: LinearKeys }>()
  function mappedLinearKeys(row: PlotItem): LinearKeys | null {
    const base = linearKeysOf.get(row.id)
    if (!base) return null
    const path = row.linear?.path
    if (!path) return base
    const memo = mappedKeysMemo.get(row.id)
    if (memo && memo.base === base && memo.path === path) return memo.keys
    const keys = { ...base, path }
    mappedKeysMemo.set(row.id, { base, path, keys })
    return keys
  }

  /** 線形写像の行が一覧に入った・外れた（誤り・描けない表示・消した）: その行を選んだ式を頼み直す（恒等の座標系と直交座標の切り替え） */
  const linearRowKeys = new Map<number, boolean>()
  $effect(() => {
    const seen = new Set<number>()
    for (const m of items) {
      seen.add(m.id)
      const on = !m.error && m.linearLabel !== undefined
      if ((linearRowKeys.get(m.id) ?? false) === on) continue
      linearRowKeys.set(m.id, on)
      untrack(() => {
        for (const it of items) if (it.mapCoord === m.id) schedule(it, 0)
      })
    }
    for (const id of [...linearRowKeys.keys()]) {
      if (seen.has(id)) continue
      const was = linearRowKeys.get(id)
      linearRowKeys.delete(id)
      linearKeysOf.delete(id)
      if (was) untrack(() => {
        for (const it of items) if (it.mapCoord === id) schedule(it, 0)
      })
    }
  })

  // ---- 座標系の格子（座標曲線。計画 S39） ----

  /** 格子を描いている座標系の番号と、最新の依頼の番号（古い返事を捨てる） */
  const gridShown = new Set<number>()
  const gridToken = new Map<number, number>()
  let gridTimer: ReturnType<typeof setTimeout> | undefined

  /** 格子の設定を変える */
  function setCoordGrid(cid: number, grid: { on: boolean; faces: number }) {
    const c = coordSystems.find((x) => x.id === cid)
    if (c) c.grid = grid
  }

  /** 座標系を使う、表示中の式がある座標系の格子を頼み直す（それ以外の座標系の格子は消す） */
  function refreshCoordGrids() {
    if (!viewer) return
    const params = currentParams()
    const wanted = new Set<number>()
    for (const c of coordSystems) {
      const grid = c.grid ?? { on: true, faces: 4 }
      if (!grid.on || !items.some((it) => it.visible && !it.param && it.coordSys === c.id)) continue
      let req: ReturnType<typeof coordRequest>
      try {
        req = coordRequest({ coordSys: c.id } as PlotItem)
      } catch {
        continue // 式の誤りは、式の行に出る
      }
      if (!req) continue
      wanted.add(c.id)
      const token = (gridToken.get(c.id) ?? 0) + 1
      gridToken.set(c.id, token)
      requestCoordGrid({ ...req, params, lines: 8, faces: grid.faces, flat, definitions: currentDefinitions({} as PlotItem) }).then((res) => {
        if (gridToken.get(c.id) !== token) return
        const now = coordSystems.find((x) => x.id === c.id)
        if (res.ok && now) {
          viewer?.setCoordGrid(c.id, res.positions, res.target, now.morph)
          gridShown.add(c.id)
        } else {
          viewer?.setCoordGrid(c.id, null, null, 0)
          gridShown.delete(c.id)
        }
      })
    }
    for (const id of [...gridShown]) {
      if (wanted.has(id)) continue
      gridToken.set(id, (gridToken.get(id) ?? 0) + 1)
      viewer?.setCoordGrid(id, null, null, 0)
      gridShown.delete(id)
    }
  }

  // 座標系（移行の値を除く）・式の座標系と表示・パラメータ・2D 表示が変わったら、少し待ってから格子を頼み直す
  $effect(() => {
    const key = JSON.stringify([
      coordSystems.map((c) => [c.id, c.map, coordRanges(c), c.names, c.grid]),
      items.map((it) => [it.coordSys, it.visible, !!it.param, it.param?.name, it.param?.re, it.param?.im, it.def ? it.latex : '']),
      flat,
    ])
    void key
    clearTimeout(gridTimer)
    gridTimer = setTimeout(refreshCoordGrids, 150)
  })

  /** 式の ⚙ の「座標系」から、その座標系の設定を開く */
  function openCoord(cid: number | undefined) {
    if (cid !== undefined) coordTab = cid
    settingsCat = 'coords'
    settingsOpen = true
  }

  /**
   * 移行の再生: 1 まで動かして止まる（1 にいるときは 0 まで。端から端まで PARAM_PLAY_SECONDS 秒）。
   * 計算し直さないので、操作中の粗い計算にはしない
   */
  function togglePlayMorph(cid: number) {
    if (playingMorph.includes(cid)) {
      playingMorph = playingMorph.filter((x) => x !== cid)
      return
    }
    const c = coordSystems.find((x) => x.id === cid)
    morphDir.set(cid, c && c.morph >= 1 ? -1 : 1)
    playingMorph = [...playingMorph, cid]
    if (playingMorph.length === 1) {
      let last = performance.now()
      const frame = (now: number) => {
        if (playingMorph.length === 0) return
        const dt = Math.min(0.1, (now - last) / 1000)
        last = now
        for (const id of playingMorph) {
          const c = coordSystems.find((x) => x.id === id)
          if (!c) continue
          const dir = morphDir.get(id) ?? 1
          const v = Math.min(1, Math.max(0, c.morph + (dir * dt) / PARAM_PLAY_SECONDS))
          setMorph(id, v)
          // 端（最大値・最小値）まで来たら止まる
          if ((dir > 0 && v >= 1) || (dir < 0 && v <= 0)) playingMorph = playingMorph.filter((x) => x !== id)
        }
        if (playingMorph.length > 0) requestAnimationFrame(frame)
      }
      requestAnimationFrame(frame)
    }
  }

  // ---- 回転の再生（角度を自動で動かす）----

  /** 再生中の回転（グループの番号 → 回転角の番号） */
  let playing = $state<Record<number, number[]>>({})
  let trailGroups = $state<number[]>([])

  function clearTrail(gid: number) {
    for (const item of items) if (groupIdOf(item) === gid) viewerFor(item.id)?.clearRotationTrail(item.id)
  }

  function setTrail(gid: number, enabled: boolean) {
    if (enabled) {
      if (trailGroups.includes(gid)) return
      trailGroups = [...trailGroups, gid]
      const { rotation, center } = rotationIn(gid)
      for (const item of items) {
        if (!isAux(item) && groupIdOf(item) === gid) viewer?.recordRotationTrail(item.id, rotation, center)
      }
    } else {
      trailGroups = trailGroups.filter((id) => id !== gid)
      clearTrail(gid)
    }
  }
  /** 再生中の角の、丸める前の値（rotationPlay.ts） */
  const rotPos = new Map<string, number>()
  let lastFrame = 0

  const anyRotPlaying = () => Object.values(playing).some((ks) => ks.length > 0)

  function togglePlay(gid: number, k: number) {
    const cur = playing[gid] ?? []
    playing[gid] = cur.includes(k) ? cur.filter((j) => j !== k) : [...cur, k]
    animationChanged()
  }

  /** 回転の再生を止める（リセットしたとき） */
  function stopPlay(gid: number, ks: number[]) {
    playing[gid] = (playing[gid] ?? []).filter((j) => !ks.includes(j))
    animationChanged()
  }

  /** そのグループの回転で描いている、表示中のグラフがあるか（無ければ回転の再生は意味が無いので止める） */
  function groupHasVisible(gid: number): boolean {
    return items.some((it) => !it.param && it.visible && it.latex.trim() !== '' && groupIdOf(it) === gid)
  }

  // ---- 次元の断面の値の再生（w, w₂ などのスライダーを自動で動かす）----

  /** 断面の値を自動で動かしている座標の番号 */
  let playingSlices = $state<number[]>([])
  /** 再生中の断面の値（刻みにそろえる前の値） */
  const slicePos = new Map<number, number>()
  /** 最小値へ戻る向きに動いている座標 */
  const sliceBack = new Set<number>()

  function togglePlaySlice(k: number) {
    slicePos.delete(k)
    sliceBack.delete(k)
    playingSlices = playingSlices.includes(k) ? playingSlices.filter((j) => j !== k) : [...playingSlices, k]
    animationChanged()
  }

  function stopSlice(k: number) {
    if (!playingSlices.includes(k)) return
    playingSlices = playingSlices.filter((j) => j !== k)
    animationChanged()
  }

  /** 座標 k が今も「固定」（断面）か。軸や範囲にしたり、次元を減らしたりしたら再生をやめる */
  const isFixedCoord = (k: number) => k < space.dims && !space.axes.includes(k) && !space.ranges[k]

  // ---- パラメータの再生（スライダーの値を自動で動かす）----

  /** 再生中のパラメータの行（式の id） */
  let playingParams = $state<number[]>([])
  /** パラメータの再生: 最小値から最大値まで 4 秒で動かし、最大値に来たら最小値に戻る */
  const PARAM_PLAY_SECONDS = 4
  /** 写像の行（文書 4 の C0）の範囲の既定。計算エンジンと同じ Re z・Im z ∈ [−2, 2]、r ∈ [0, 2]・θ ∈ [−π, π] */
  const CONFORMAL_RANGE: Record<string, [string, string]> = { re: ['-2', '2'], im: ['-2', '2'], r: ['0', '2'], theta: ['-\\pi', '\\pi'] }
  /** 積分の図の進み具合を、0 から 1 まで再生する秒数 */
  const INTEGRAL_PLAY_SECONDS = 6

  /** 再生中のパラメータの、刻みにそろえる前の値（行の id → 値） */
  const playPos = new Map<number, number>()
  /** 回している複素数の値（同じく、そろえる前） */
  const turnPos = new Map<number, [number, number]>()

  function togglePlayParam(item: PlotItem) {
    playPos.delete(item.id)
    turnPos.delete(item.id)
    const stopping = playingParams.includes(item.id)
    playingParams = stopping
      ? playingParams.filter((id) => id !== item.id)
      : [...playingParams, item.id]
    // 止めたら、値を刻み（自動の刻みも）にそろえる。行の LaTeX は刻みの桁で書くので、そろえないと
    // 使っている値（-3.7265000000000033）と行・保存（-3.7）が食い違う（文書 6 の L4 の続き。2026-12-08 に決定）
    if (stopping && item.param && item.slider.complex) setParam(item, item.param.re, item.param.im)
    else if (stopping && item.param && item.param.im === 0) setParam(item, stopValue(item.param.re, item.slider), 0)
    animationChanged()
  }

  let animating = false
  function animationChanged() {
    const any = anyRotPlaying() || playingParams.length > 0 || playingSlices.length > 0 || playingFlat || playingTilt
    if (any && !animating) {
      animating = true
      viewer?.setBusy(true)
      lastFrame = performance.now()
      requestAnimationFrame(playFrame)
    } else if (!any) {
      refine() // 再生を止めたら、細かく計算し直す
    }
  }

  function playFrame(now: number) {
    if (viewer) viewer.zoomPlayback = playingParams.some(id => {
      const name = items.find(it => it.id === id)?.param?.name
      return !!name && !!zoomOf(name)
    })
    // グラフを消した・非表示にした回転のグループは、再生を止める
    for (const [key, ks] of Object.entries(playing)) {
      if (ks.length > 0 && !groupHasVisible(Number(key))) playing[Number(key)] = []
    }
    playingSlices = playingSlices.filter(isFixedCoord)
    if (playingFlat && !(flat && (flatSlice || paintShown))) stopFlatPlay()
    if (playingTilt && !(flat && flatSlice)) stopTiltPlay()
    if (!anyRotPlaying() && playingParams.length === 0 && playingSlices.length === 0 && !playingFlat && !playingTilt) {
      animating = false
      refine() // 止まったら、細かく計算し直す
      return
    }
    const dt = Math.min(0.1, (now - lastFrame) / 1000)
    lastFrame = now
    for (const [key, ks] of Object.entries(playing)) {
      if (ks.length === 0) continue
      const gid = Number(key)
      const cur = rotationIn(gid)
      const rates = ratesIn(gid)
      const planes = pairs(rotDims(space.dims))
      // −180〜180 の範囲で回り続ける（小数第1位まで）
      setRotation(gid, advance(rotPos, key, cur.rotation, ks, ks.map((k) => rates[rateKey(...planes[k])] ?? 1), dt), cur.center)
    }
    // 断面の値: 最小値と最大値の間を往復する
    for (const k of playingSlices) {
      const { sliceMin: min, sliceMax: max } = space
      if (!(min < max)) continue
      // 端から端まで 4 秒の往復（端から端へ飛ぶと、図が 1 コマで別の形に替わってちらついて見える）
      let v = Math.min(max, Math.max(min, slicePos.get(k) ?? space.slice[k])) + (sliceBack.has(k) ? -1 : 1) * ((max - min) / PARAM_PLAY_SECONDS) * dt
      if (v >= max) [v] = [Math.max(min, 2 * max - v), sliceBack.add(k)]
      else if (v <= min) [v] = [Math.min(max, 2 * min - v), sliceBack.delete(k)]
      slicePos.set(k, v)
      setSlice(k, Number(v.toPrecision(6)))
    }
    // 2D の断面の位置: 往復（刻みに丸めない。D14）
    if (playingFlat) flatPlayFrame(dt)
    // 面の傾き θ: 0° → 90° → 0° の往復（SL10）
    if (playingTilt) tiltPlayFrame(dt)
    for (const id of playingParams) {
      const it = items.find((x) => x.id === id)
      if (!it || it.error) {
        playingParams = playingParams.filter((x) => x !== id) // 消された・パラメータでなくなった
        continue
      }
      if (!it.param) continue // まだ計算が終わっていない
      const { min, max } = it.slider
      if (!(min < max)) continue
      // 複素数の値は、絶対値を変えずに円に沿って回す
      if (it.slider.complex) {
        const next = turned(turnPos.get(id) ?? [it.param.re, it.param.im], it.slider, TURN_PER_SECOND * dt)
        turnPos.set(id, next)
        setParam(it, next[0], next[1], true)
        continue
      }
      // 刻みにそろえる前の値で進める（刻みが粗いと、そろえた値からでは1コマで次の刻みまで進めない）
      // 拡大は最速で毎秒 1.5 桁。未完成の画像を拡大し続けないよう描画に合わせる。
      const zoom = zoomOf(it.param.name)
      const speed = zoom && deepFrame && zoom.re === deepFrame.re && zoom.im === deepFrame.im ? viewer?.zoomSpeed() ?? 1 : 1
      if (speed === 0) {
        driveZoom()
        continue
      }
      const rate = zoom ? ZOOM_PLAY_PER_SECOND * speed : (max - min) / PARAM_PLAY_SECONDS
      let v = (playPos.get(id) ?? it.param.re) + rate * dt
      if (v > max) v = min // 最後まで行ったら最初から
      playPos.set(id, v)
      setParam(it, v, 0, true)
      zoomFollow(it.param.name, v)
    }
    requestAnimationFrame(playFrame)
  }

  // ---- ベンチマーク（?bench=1。計画 S0 の 6。lib/bench.ts） ----

  const BENCH = new URLSearchParams(location.search).get('bench') === '1'
  /** ベンチマークの進み具合と結果（画面の左上に出す） */
  let benchText = $state('')

  /** 計算が全部終わり、0.6 秒たっても次の依頼が無くなるまで待つ */
  async function benchIdle() {
    const until = performance.now() + 180_000
    while (performance.now() < until) {
      await new Promise((r) => setTimeout(r, 100))
      const busy = running.size > 0 || again.size > 0 || fineNext.size > 0 || animating
      if (!busy && performance.now() - lastPlotActivity > 600) return
    }
  }

  // 画面の台本（scripts/check-phone.cjs・check-steady.cjs）用: 計算が残っているか・一覧を空にして初めの状態にする
  if (import.meta.env.DEV)
    (window as unknown as { __check: unknown }).__check = {
      busy: () => running.size > 0 || again.size > 0 || fineNext.size > 0 || animating || performance.now() - lastPlotActivity < 350,
      /** 待っている計算が 1 つも無い（scripts/check-same-after.mjs） */
      idle: () => pendingPlot.size + running.size + again.size + fineNext.size + exactTimers.size + partnerJobs.size + plotsWaiting() === 0 && !exactBusy() && !valuesBusy() && !animating,
      loaded: () => loaded && undoLog !== null,
      stop: () => stopAllPlaying(),
      state: () => snapshot(),
      share: shareUrl,
      decode: decodeState,
      /** 保存した状態を、起動したときと同じ道で開く（ページは読み込み直さない） */
      open(saved: SavedState) {
        if (!isState(saved)) throw new Error('保存した状態の形でない')
        loaded = false
        for (const it of [...items]) removeItem(it)
        openSaved(saved)
        startUndo()
      },
      /** 何も書いていない初めのグラフに戻す（見方・座標系・設定も） */
      blank() {
        if (blankState) (this as unknown as { open(s: SavedState): void }).open(JSON.parse(JSON.stringify(blankState)))
      },
      settleUndo: () => flushUndo(),
      /** 行ごとの答え（計算の結果として画面に出すもの） */
      rows: () => listed().map((it) => $state.snapshot({
        id: it.id, latex: it.latex, visible: it.visible, error: it.error, info: it.info, kind: it.kind, paramNote: it.paramNote,
        notes: it.scene?.notes, value: it.value, exact: it.exact && { kind: it.exact.kind, latex: 'latex' in it.exact ? it.exact.latex : undefined },
        limit: it.limit, param: it.param && [it.param.name, it.param.re, it.param.im], stale: it.stale, defs: currentDefinitions(it),
      })),
      clear() {
        for (const it of [...items]) removeItem(it)
        folders = []
        for (const c of [...coordSystems]) removeCoord(c.id)
        prepareSampleSlice(undefined)
        if (flat) setFlat(false)
        applyView({ dims: 3, half: 5 })
        pushItem(newItem(''))
      },
    }

  async function startBench(v: Viewer) {
    // ?bench=1&set=samples: サンプルを全部、ふつうに追加したときと同じ道で描いて測る（set=flow なら流れの絵だけ。文書 4 の B8）
    const set = new URLSearchParams(location.search).get('set')
    if (set === 'samples' || set === 'flow' || set === 'frames') {
      const { runSampleSweep, flowBenchGroups } = await import('./lib/bench')
      const stopAll = () => {
        for (const key of Object.keys(playing)) playing[Number(key)] = []
        playingParams = []
        playingSlices = []
        playingMorph = []
        stopFlatPlay()
        stopTiltPlay()
        animationChanged()
      }
      const host: import('./lib/bench').SweepHost = {
          viewer: v,
          idle: benchIdle,
          stopAll,
          animating: () => anyRotPlaying() || playingParams.length > 0 || playingSlices.length > 0 || playingMorph.length > 0 || playingFlat || playingTilt,
          errors: () => items.filter((it) => it.error).map((it) => ({ latex: it.latex, error: it.error! })),
          async load(s) {
            stopAll()
            for (const it of [...items]) removeItem(it)
            folders = []
            for (const c of [...coordSystems]) removeCoord(c.id)
            // 断面の例（群「断面」）の平面・位置・傾きを、次の例に持ち越さない
            prepareSampleSlice(undefined)
            if (flat) setFlat(false)
            syncViewerFlatPos()
            resolution = 150
            implicitResolution = 80
            applyView({ dims: 3, half: 5 })
            await benchIdle()
            pushItem(newItem(''))
            await addSample(s, 'fit')
          },
      }
      // set=frames: スライダー・回転・拡大の 1 コマを、計算・転送・描画に分けて測る（docs/perf/frames.md）
      if (set === 'frames') {
        const { runFrames } = await import('./lib/benchFrames')
        await runFrames(
          {
            ...host,
            sliders: () => items.flatMap((it) => (it.param && !it.error && !it.slider.complex && it.slider.min < it.slider.max ? [{ id: it.id, name: it.param.name, value: it.param.re, min: it.slider.min, max: it.slider.max }] : [])),
            grab(on) {
              pointerOnControl = on
              if (on) v.setBusy(true)
              else refine()
            },
            setSlider(id, value) {
              const it = items.find((x) => x.id === id)
              if (it) setParam(it, value, 0)
            },
            turns: () => space.dims > 3,
            turn: (deg) => setRotation(GLOBAL_GROUP, space.rotation.map((a, k) => (k === 2 ? a + deg : a)), space.center),
            busy: () => running.size > 0 || again.size > 0 || soonTimers.size > 0,
            flat: () => flat,
          },
          SAMPLE_GROUPS,
          (text) => (benchText = text),
        )
        return
      }
      await runSampleSweep(host, set === 'flow' ? flowBenchGroups(SAMPLE_GROUPS) : SAMPLE_GROUPS, (text) => (benchText = text))
      return
    }
    // ?bench=1&set=catalog: 式・概念集の一括の試し（tools/catalog-check/run.cjs が開く）。window.__catalog の load で、
    // 今の式を全部消してから行を貼り、足りない名前は「スライダーを追加」と同じ道で足して（2 回まで）、落ち着くまで待つ。report で行ごとの様子を返す
    if (set === 'catalog') {
      const { missingParams, readAsUnused } = await import('./lib/params')
      const { lastBreakdown } = await import('./lib/timings')
      const clear = async (toFlat: boolean, dims: number, half: number, center?: [number, number]) => {
        for (const it of [...items]) removeItem(it)
        folders = []
        for (const c of [...coordSystems]) removeCoord(c.id)
        prepareSampleSlice(undefined)
        if (flat !== toFlat) setFlat(toFlat)
        syncViewerFlatPos()
        resolution = 150
        implicitResolution = 80
        applyView(center ? { dims: 3, half, xy: [center[0] - half, center[0] + half, center[1] - half, center[1] + half] } : { dims: 3, half })
        if (dims > 3) setLayout(resizeSpace(space, dims))
        await benchIdle()
      }
      ;(globalThis as { __catalog?: unknown }).__catalog = {
        async load(lines: string[], opts: { flat: boolean; dims: number; half?: number; center?: [number, number]; budget?: number; sliders?: boolean }) {
          await clear(opts.flat, opts.dims, opts.half ?? 5, opts.center)
          for (const l of lines) pushItem(typedItem(l)) // 打った行と同じ読み方（波括弧・区間だけの行は集合。文書 26 の D1）
          // 打った行と同じく、積分だけの行は「∫ 積分を描く」の図を出して始める（文書 21 の D11）
          for (const it of items) if (onlyIntegral(it)) integralAutoPending.add(it.id)
          for (const it of items) schedule(it, 0)
          const until = performance.now() + (opts.budget ?? 30_000)
          const idleBy = async () => {
            while (performance.now() < until) {
              await new Promise((r) => setTimeout(r, 100))
              // 裏で組み立てているシェーダー（伝達関数の箱・光線の層）が終わって画面に出るまでも待つ（RC9）
              const busy = running.size > 0 || again.size > 0 || fineNext.size > 0 || v.shadersCompiling > 0
              if (!busy && performance.now() - lastPlotActivity > 600) return true
            }
            return false
          }
          let settled = await idleBy()
          const added: string[] = []
          // ほかの行が左辺で定義している名前（A = … の A など）にスライダーを足すと「すでに定義」になるので足さない（RD0）
          const defined = new Set<string>()
          for (const it of items) {
            const d = defNameOf(it)
            if (d) defined.add(d)
            // 誤りで定義になれなかった行（A = π − (α + β + γ) の A など）も、左辺の名前（名前 =・名前(…) =・名前_{…} =）は定義とみなす
            try {
              const m = /^\s*([A-Za-z][A-Za-z0-9]*(?:_\(?[^=()]*\)?)?)\s*(?:\([^()=]*\))?\s*=(?!=)/.exec(rowText(it.latex, it.view))
              if (m) defined.add(m[1])
            } catch {
              // 変換できない行は使わない
            }
          }
          for (let round = 0; round < 2 && settled && opts.sliders !== false; round++) {
            let any = false
            for (const it of [...items]) {
              if (!it.error) continue
              const names = missingParams(it.error, (first) => (it.missing?.[0] === first ? it.missing : [first])).filter((n) => !added.includes(n) && !defined.has(n))
              for (const n of names) {
                addSlider(it, n)
                added.push(n)
                any = true
              }
            }
            if (!any) break
            settled = await idleBy()
          }
          return { settled, added }
        },
        report() {
          return listed().map((it) => {
            const b = lastBreakdown.get(it.id)
            let text = ''
            try {
              text = rowText(it.latex, it.view)
            } catch (e) {
              text = `!${(e as Error).message}`
            }
            return {
              latex: it.latex,
              text,
              param: !!it.param,
              error: it.error ?? null,
              info: it.info ?? null,
              unfinished: it.unfinished ?? null,
              kind: (it.param ? it.paramNote : it.kind) ?? null,
              value: it.value ? JSON.stringify(it.value).slice(0, 300) : null,
              path: b?.kind ?? null,
              triangles: b?.triangles ?? null,
              total: b?.total ?? null,
              // 画素ごとの描き方（2D）・光線（3D）で描いているか（catalog-check の gpu。文書 22 の RC0）
              gpu: !!(viewerFor(it.id)?.gpuShown(it.id) || viewerFor(it.id)?.gpu3dShown(it.id)),
              // GPU を使わなかった理由（⚙ の描画の方法の欄と同じ。f32 で桁が足りない式を数える。文書 22 の RC3）
              gpuReason: it.gpuReason || null,
              // 誤りの下に出す読み替えのボタン（「x を v と読む」。RD10）
              buttons: [readAsUnused(it.error, it.latex, text)?.label, !it.boolean && !it.param && offersLogic(it.latex, it.kind, it.error) ? 'ブール代数として読む' : undefined].filter(Boolean),
              // 「∫ 積分を描く」の図の行（一覧に出ない行。文書 21 の D11）
              integralView: (() => {
                const v = integralItem(it)
                if (!v) return null
                const vb = lastBreakdown.get(v.id)
                return { error: v.auxError ?? v.error ?? null, info: v.info ?? null, kind: v.kind ?? null, triangles: vb?.triangles ?? null }
              })(),
            }
          })
        },
        state: () => ({ flat, dims: space.dims, domain: { ...domain } }),
      }
      benchText = 'catalog ready'
      return
    }
    // ?bench=1&set=view2d&view2d=1: 2D で画面を動かしたときのコマの間隔・依頼の数（文書 10 の VW2）
    if (set === 'view2d') {
      const { runView2d } = await import('./lib/bench')
      await runView2d(
        {
          viewer: v,
          idle: benchIdle,
          requests: () => [...plotRequests.values()].reduce((a, b) => a + b, 0),
          async load(latex) {
            for (const it of [...items]) removeItem(it)
            folders = []
            for (const c of [...coordSystems]) removeCoord(c.id)
            resolution = 150
            implicitResolution = 80
            if (!flat) setFlat(true)
            applyView({ dims: 3, half: 5 })
            await benchIdle()
            pushItem(newItem(latex))
            schedule(items[items.length - 1], 0)
            await benchIdle()
          },
        },
        (text) => (benchText = text),
      )
      return
    }
    // ?bench=1&set=slices: 2D の断面を ▶ で 1 往復したときのコマの間隔・依頼の数（文書 10 の SL2・D1）
    if (set === 'slices') {
      const { runSlices } = await import('./lib/bench')
      await runSlices(
        {
          viewer: v,
          idle: benchIdle,
          requests: () => [...plotRequests.values()].reduce((a, b) => a + b, 0),
          play(on) {
            if (on !== playingFlat) toggleFlatPlay()
          },
          position: currentFlatPos,
          gpu: () => items.some((it) => it.latex !== '' && !!viewerFor(it.id)?.gpuShown(it.id)),
          volume: () => items.some((it) => !!viewer?.sliceVolumeShown(it.id)),
          async load(latex, surface) {
            stopFlatPlay()
            for (const it of [...items]) removeItem(it)
            folders = []
            for (const c of [...coordSystems]) removeCoord(c.id)
            setFlatCoord(null)
            resolution = 150
            implicitResolution = 80
            if (!flat) setFlat(true)
            applyView({ dims: 3, half: 5 })
            setFlatPlane(2)
            setFlatSlice(true)
            setFlatPos(0)
            // 座標面で切る（SL12）: 座標系を作って選び、座標 0（r・ρ・a）を固定する。位置は範囲の中ほど
            if (surface) {
              const cid = surface.coord === 'torus' ? createSurfaceCoord() : createCoord(surface.coord)
              setFlatCoord(cid)
              setFlatPlane(0)
              if (!!surface.swap !== coordStateOf(space).swap[0]) setFlatSwap()
            }
            await benchIdle()
            pushItem(newItem(latex))
            schedule(items[items.length - 1], 0)
            await benchIdle()
            // 画素ごとの層の自動の判定（測る）が済むまで待つ
            await new Promise((r) => setTimeout(r, 800))
            await benchIdle()
            // 座標面の GLSL は写像の段の分だけ大きく、Windows の Chrome（Direct3D）では組み立てに数秒かかる（裏で組み立てる間はメッシュ）。
            // 組み立てて測り終えるまで待ってから往復する（待った時間は console に出す）
            if (surface) {
              const id = items[items.length - 1]?.id
              const t0 = performance.now()
              while (id !== undefined && viewerFor(id)?.hasGpu2d(id) && !viewerFor(id)?.gpuShown(id) && performance.now() - t0 < 60_000) await new Promise((r) => setTimeout(r, 100))
              console.info(`[SL12] 画素ごとの層を待った ${Math.round(performance.now() - t0)} ms`)
              await benchIdle()
            }
          },
        },
        (text) => (benchText = text),
      )
      return
    }
    const { runBench, runFogCheck } = await import('./lib/bench')
    // ?bench=1&set=fog: 霧の歩幅可変の比べ（docs/plan-performance.md の Q7。tools/fog-check）
    await (set === 'fog' ? runFogCheck : runBench)(
      {
        viewer: v,
        idle: benchIdle,
        play(k) {
          playing[GLOBAL_GROUP] = k === null ? [] : [k]
          animationChanged()
        },
        async load(c) {
          for (const key of Object.keys(playing)) playing[Number(key)] = []
          playingParams = []
          playingSlices = []
          animationChanged()
          for (const it of [...items]) removeItem(it)
          folders = []
          resolution = c.res ?? 150
          implicitResolution = c.ires ?? 80
          pushItem(newItem(''))
          await addSample({
            label: c.label,
            items: c.items,
            view: { dims: c.dims, half: c.half, rotation: c.rotation, perspective: c.perspective },
          }, 'fit')
          await benchIdle()
        },
      },
      (text) => (benchText = text),
    )
  }

  // ---- 例の読み込み ----

  /** 定義の行と見える左辺 `A = …`（行列・定数など）。座標・媒介変数の名前の等式（y = …・r = …）は入れない */
  const PLAIN_DEF_HEAD = /^\s*([A-Za-z])_?(\d*)\s*=/
  const NOT_DEF_NAMES = new Set(['x', 'y', 'z', 'w', 'r', 't', 'u', 'v'])

  /** 計算する前の行の式の形だけで決める、定義の名前（無ければ null） */
  function staticDefName(latex: string): string | null {
    const src = engineTextOf(latex)
    if (src === null) return null
    const head = PLAIN_DEF_HEAD.exec(src)
    const name = sourceDefinitionName(src) ?? (head ? head[1] + head[2] : null)
    return name && !NOT_DEF_NAMES.has(name) ? name : null
  }

  /** 今のグラフの定義・パラメータの名前（#280） */
  function currentRowNames(): RowNames {
    const out: RowNames = { defs: new Set(), params: new Map() }
    for (const it of items) {
      if (isAux(it) || !it.latex.trim()) continue
      const p = it.param?.name ?? (looksLikeParam(it.latex) ? latexParamName(it.latex) : undefined)
      if (p) out.params.set(p, sliderKey(it.latex, it.slider))
      else {
        const d = it.def ?? staticDefName(it.latex)
        if (d) out.defs.add(d)
      }
    }
    return out
  }

  /** サンプルの定義・パラメータの名前（#280） */
  function sampleRowNames(sample: Sample): RowNames {
    const out: RowNames = { defs: new Set(), params: new Map() }
    for (const si of sample.items) {
      const p = si.param || looksLikeParam(si.latex) ? (latexParamName(si.latex) ?? si.param) : undefined
      if (p) out.params.set(p, sliderKey(si.latex, si.options?.slider))
      else {
        const d = staticDefName(si.latex)
        if (d) out.defs.add(d)
      }
    }
    return out
  }

  function showSampleNotice(text: string) {
    clearTimeout(sampleNoticeTimer)
    sampleNotice = text
    sampleNoticeTimer = setTimeout(() => (sampleNotice = ''), 15_000)
  }

  /**
   * サンプルを開く（#280）。定義の名前や、値・範囲の違うスライダーの名前が今のグラフとぶつかるサンプルは、新しいグラフで開く
   * （今のグラフは一覧に残す。読み込み直した後に addSample で足し、知らせる）。ぶつからなければ今のグラフに足す
   */
  async function openSample(sample: Sample) {
    const clash = nameClashes(currentRowNames(), sampleRowNames(sample), regions, sample.regions)
    const builtin = SAMPLE_GROUPS.some((g) => g.samples.includes(sample))
    if (clash.length && loaded && savePendingSample(sessionStorage, sample, clash, builtin)) {
      handRange()
      linkGraph(graphId, sample.label, 'past')
      reloadInto(markNew)
      return
    }
    flushUndo()
    await addSample(sample)
    commitUndo(sample.label)
  }

  const KEEP_RANGE_KEY = 'graphploter:sampleKeepRange'
  /** 「表示範囲を変えない」（文書 38 の D9）: サンプルを開いても、今の範囲のままにする */
  let keepRange = $state(localStorage.getItem(KEEP_RANGE_KEY) === '1')
  /** 最後に開いた例の範囲と、開く前の範囲・2D の画面（スイッチを押したとき、行き来する） */
  let sampleRange: { want: Box; before: Box; screen: Screen | null; flat: boolean } | null = null

  /** 今見えている範囲（2D の xy 平面なら画面、3D なら設定の箱）。例の範囲と比べられない見方なら null */
  function seenRange(): { screen: Screen | null } | null {
    if (deepFrame || !sameLog(log2d, LINEAR) || aspect2d !== 1) return null
    if (!flat) return { screen: null }
    if (flatSlice && (planeOf(space) !== 2 || space.flatCoord !== undefined)) return null
    const r = viewer?.flatView()
    return r ? { screen: { xmin: r.x0, xmax: r.x1, ymin: r.y0, ymax: r.y1 } } : null
  }

  function showScreen(r: Screen) {
    viewer?.setFlatView({ cx: (r.xmin + r.xmax) / 2, cy: (r.ymin + r.ymax) / 2, height: r.ymax - r.ymin }, true)
  }

  const RANGE_HANDOFF = 'graphploter:sampleRange'
  /** 名前がぶつかって新しいグラフで開くとき（読み込み直しをはさむ）、今の範囲と画面を渡す。戻すほう（take）は 1 回だけ */
  function handRange() {
    const seen = seenRange()
    try {
      if (seen) sessionStorage.setItem(RANGE_HANDOFF, JSON.stringify({ domain, flat, screen: seen.screen }))
    } catch { /* 既定の範囲で開く */ }
  }
  function takeRange() {
    try {
      const v = JSON.parse(sessionStorage.getItem(RANGE_HANDOFF) ?? 'null') as { domain: Box; flat: boolean; screen: Screen | null } | null
      sessionStorage.removeItem(RANGE_HANDOFF)
      if (!v) return
      if (v.flat !== flat) setFlat(v.flat)
      showRange(v.domain, v.screen)
    } catch { /* 既定の範囲で開く */ }
  }

  /** 範囲を入れ替えて、画面もそこへ合わせる */
  function showRange(next: Box, screen: Screen | null = null) {
    domain = { ...next }
    domainError = ''
    dropDomainExprs()
    savedView = undefined
    viewer?.setDomain(viewerDomain(), true)
    if (screen && flat) showScreen(screen)
    updateSpaceRangeErrors()
    replotAll(0)
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
  }

  /** スイッチを押したとき: 入れたら例を開く前の範囲へ、切ったら例の範囲へ。間に自分で範囲を変えていたら、動かさない */
  function setKeepRange(on: boolean) {
    keepRange = on
    try { localStorage.setItem(KEEP_RANGE_KEY, on ? '1' : '0') } catch { /* この画面だけで保持 */ }
    const last = sampleRange
    if (!last || last.flat !== flat || !seenRange()) return
    if (JSON.stringify(domain) !== JSON.stringify(on ? last.want : last.before)) return
    if (on) showRange(last.before, last.screen)
    else showRange(last.want)
  }

  /**
   * サンプルを一覧の最後に追加する（今ある式は消さない）。range が 'fit' なら、いつも例の範囲にする（計測。どの順で開いても同じ絵にする）
   */
  async function addSample(sample: Sample, range: 'auto' | 'fit' = 'auto') {
    const view = sample.view
    // 何も書いていないグラフの初めの例は、例の範囲で（「表示範囲を変えない」を入れていれば、今の範囲のまま）
    const seen = range === 'fit' || (currentEmpty() && !keepRange) ? null : seenRange()
    const wasFlat = flat
    if (view) {
      // 次元・回転・表示範囲を変える例: 今ある式は非表示にする（見え方が変わってしまうため）
      for (const it of items) {
        if (!it.visible) continue
        it.visible = false
        viewerFor(it.id)?.setStyle(it.id, it)
      }
    }
    // 4次元の例などは、次元が足りなければ増やす
    if (!view && sample.dims && space.dims < sample.dims) setLayout(resizeSpace(space, sample.dims))
    // 断面を使う例は、前の例が狭めた断面のスライダーの範囲（view.sliceRange）を既定に戻す
    if (!view && sample.dims && (space.sliceMin !== SLICE_RANGE[0] || space.sliceMax !== SLICE_RANGE[1])) {
      space = { ...space, sliceMin: SLICE_RANGE[0], sliceMax: SLICE_RANGE[1] }
    }
    if (!view && sample.dims) dropSliceRangeExprs()
    // 空の式が1つだけなら、それはサンプルで置き換える
    // （一覧に出ない行（積分の範囲・積分の図）が前にあることもあるので、一覧の行で調べる）
    const only = listed()
    if (only.length === 1 && only[0].latex === '' && only[0].note === undefined) removeItem(only[0])
    // 同じ名前のパラメータがすでにあれば足さない（名前は文字の形で比べる。si.param は「\varepsilon」のように LaTeX のこともある）
    const sameParam = (si: SampleItem) => {
      const name = si.param ? (latexParamName(si.latex) ?? si.param) : undefined
      return name === undefined ? undefined : items.find((it) => (it.param?.name ?? latexParamName(it.latex)) === name)
    }
    const adding = sample.items.filter((si) => !sameParam(si))
    // 今ある式を全部隠す例では、同じ名前のパラメータを、例の値・範囲にして表示し直す
    // （隠した式の値が変わるだけ。そのままだと、例の式が前の例の値・範囲で描かれ、つまみも隠れて動かせない）
    if (view) {
      for (const si of sample.items) {
        const it = sameParam(si)
        if (!it) continue
        it.latex = si.latex
        if (si.options?.slider) it.slider = { ...si.options.slider }
        it.visible = true
        viewerFor(it.id)?.setStyle(it.id, it)
        schedule(it, 0)
      }
    }
    // 式が3つ以上の例は、フォルダにまとめる（4つ以上なら折りたたんでおく）
    const folder = adding.length >= 3 ? addFolder(sample.label.replace(/（.*$| — .*$/, ''), adding.length >= 4 && !sample.openFolder).id : undefined
    // 題の長い説明は、文章だけの行にして、式の上に置く（一覧の題は途中で切れて読めないため）
    // 説明の表（samples/notes/）に文のある例は、その文。式の間に置く文は、その行を足す直前に入れる
    const notes = sampleNotes(sample, SAMPLE_GROUPS.some((g) => g.samples.includes(sample)), adding)
    const noteItem = notes.top ? newItem('', { ...noteRow(notes.top), folder }) : undefined
    if (noteItem) pushItem(noteItem)
    // 座標系で描く例: 用意した座標系（式・範囲が初期値のまま）があれば使い回し、無ければ作る
    let coordSys: number | undefined
    if (sample.coord) {
      const { preset, morph, play, flat: toFlat } = sample.coord
      const p = COORD_PRESETS[preset]
      const ranges = sample.coord.ranges ?? p.ranges
      const same = coordSystems.find(
        (c) => c.preset === preset && JSON.stringify([c.map, c.ranges]) === JSON.stringify([p.map, ranges]),
      )
      coordSys = same?.id ?? createCoord(preset)
      const made = coordSystems.find((c) => c.id === coordSys)
      if (made && !same && sample.coord.ranges) {
        // 範囲を指定した例（極座標で負の半径も描くなど）は、表示範囲に合わせない
        made.ranges = ranges.map((r) => [...r]) as CoordSystem['ranges']
        made.follow = [false, false, false]
      }
      playingMorph = playingMorph.filter((x) => x !== coordSys)
      setMorph(coordSys, morph)
      if (play) togglePlayMorph(coordSys)
      if (toFlat && !flat) setFlat(true)
    }
    // 断面の例（文書 10 の SL11）は 2D の切り口で開く。断面の状態は式を足す前に決め、頼み直しは最後に 1 回（finishSampleSlice）
    if (view || sample.slice) prepareSampleSlice(sample.slice)
    if (view && regionSpec.shape !== 'box') {
      regionSpec = BOX_REGION
      regionHome = undefined
    }
    const toFlat = sample.slice ? true : sample.flat
    if (toFlat !== undefined && toFlat !== flat) setFlat(toFlat)
    // 範囲の欄の中身と「向きを逆にする」（文書 11 の BD8）。式を足す前に入れる
    for (const [name, latex] of Object.entries(sample.regions ?? {})) setRegion(name, latex)
    for (const name of sample.reversed ?? []) if (!reversedRegions.includes(name)) setRegionReversed(name, true)
    // 写像の行を座標系に使う式（文書 4 の C2）は、その行の式の番号を覚えておく
    const added = new Map<SampleItem, PlotItem>()
    for (const si of adding) {
      // 次元・回転を変える例は、全体の回転で描く（例の回転・再生は全体の回転に入れる）
      const mapTo = si.mapRow === undefined ? undefined : added.get(sample.items[si.mapRow])?.id
      const made = newItem(si.latex, { ...si.options, folder, ...(view ? { rotGroup: GLOBAL_GROUP } : {}), ...(coordSys !== undefined ? { coordSys } : {}), ...(mapTo !== undefined ? { mapCoord: mapTo } : {}) })
      const between = notes.before.get(si)
      if (between) pushItem(newItem('', { ...noteRow(between), folder }))
      pushItem(made)
      // 前の例の積分の図の行は一覧の最後にあり、式はその前に入る。最後の行ではなく id で探す
      const row = items.find((x) => x.id === made.id)!
      added.set(si, row)
      if (!view) schedule(row, 0)
    }
    let keep: 'no' | 'screen' | 'all' = 'no'
    if (notes.after) pushItem(newItem('', { ...noteRow(notes.after), folder }))
    if (view) {
      if (!sameLog(log2d, sample.log ?? LINEAR)) {
        log2d = sample.log ?? LINEAR
        flatCompute.reset()
      }
      linearRange = [null, null]
      viewer?.setLogs(logNow())
      setAspect2d(sample.aspect ?? 1)
      // 対数の軸・縦の倍率・断面の例は、その範囲でないと図にならないので、いつも例の範囲で開く
      const free = seen && !sample.slice && !sample.log && (sample.aspect ?? 1) === 1
      const screen = free && flat && wasFlat ? seen.screen : null
      const want = sampleBox(view)
      const before = { ...domain }
      keep = !free ? 'no' : keepRange ? 'all' : fitsNow(want, screen ?? domain) ? 'screen' : 'no'
      sampleRange = free ? { want, before, screen, flat } : null
      applyView(view, keep)
      if (sample.beside) {
        setViewDims(sample.beside.n)
        measuring = false
        compare = sample.beside.compare
      }
      const kept = sampleNd && sampleNd.now === ndView ? sampleNd : undefined
      if (sample.nd) {
        const { before, last } = kept ?? { before: ndView, last: lastNd }
        setViewDims(sample.nd.n)
        measuring = false
        ndView = parseView({ v: 1, look: 'lens', ...sample.nd })
        ndPlane = null
        redrawWorld()
        sampleNd = { now: ndView!, before, last }
      } else {
        if (kept && !sample.beside) {
          if (!flat) setViewDims(kept.before?.n ?? 3)
          ndView = kept.before
          lastNd = kept.last
        }
        sampleNd = undefined
      }
    }
    if (view || sample.slice) finishSampleSlice(sample.slice, keep === 'no')
    // 射影と断面の札を開いて見る例（options.shadow）
    const carded = [...added.values()].find((it) => it.shadow?.open)
    if (carded) openShadow(carded)
    // 積分の図を出す例（学習用。進み具合を途中にしておく）。integralView は、見せ方の設定（文書 12 の IV9）も開いたときの値にする
    if (sample.integral !== undefined || sample.integralView) {
      const iv = sample.integralView
      // （前の例の積分の図の行は一覧の最後にあるので、追加した式は added から取る）
      const rows = adding.flatMap((si) => added.get(si) ?? [])
      for (const [k, it] of rows.entries()) {
        if (sample.integralRows && !sample.integralRows.includes(k)) continue
        if (!hasIntegral(it.latex) || integralItem(it)) continue
        toggleIntegral(it)
        // 断面の例（SL11）: 積分だけの行は図を出すと隠れるが、断面の積分のグラフ A(c) は見えている行に出るので、表示に戻す
        // （2D の切り口では、この行は何も描かない。3D では値の高さの平面）
        if (sample.slice && hiddenForIntegral.delete(it.id)) toggle(it)
        if (sample.integral !== undefined) setIntegralProgress(it, sample.integral)
        if (sample.riemann) setRiemann(it, sample.riemann.method, sample.riemann.n)
        if (iv) openIntegralView(it, iv)
        // 図を出すと行は隠れて値が出ないので、定理の相手側（文書 11 の BD7）の値と差はここで求める
        updatePartner(it)
      }
    }
    // 立体を平面で切って開く例（入れ子の面の内側を見せる）
    if (sample.cut && !flat) void setCut({ enabled: true, flip: false, ...sample.cut })
    if (sample.playLift) {
      const row = [...added.values()].find((it) => it.kind === 'z = f(x, y)' || /^\s*z\s*=/.test(it.latex))
      if (row) togglePlayLift(row, false)
    }
    // 拡大の再生のある例（文書 3 の K4。群「フラクタル」の深い拡大の名所）: スライダーの値の幅で中心へ（深い拡大の座標で開く）
    for (const si of adding) {
      const z = si.options?.fractal?.zoom
      const d = Number(adding.find((x) => x.param && x.param === z?.param)?.latex.split('=')[1])
      if (z && added.has(si) && Number.isFinite(d)) zoomTo(z, d)
    }
    // 点の群の回数 t を再生する例（文書 3 の I2）: 回数の上限 N は結果が届いてから分かるので、届いたら始める
    if (sample.playIterate) for (const si of adding) if (si.options?.fractal?.motion && added.has(si)) playIterateOnArrive.add(added.get(si)!.id)
    // 分野ごとの見方の絵の ▶（文書 25）: 絵が届いたら、式の下の部品（ViewPanel）が始める
    if (sample.playFrames) for (const row of added.values()) if (!row.param) row.playFrames = true
    // 線形写像の行の移行 s を再生する例（文書 14 の LX8。移行を 0 に戻して、0 から最後まで）
    if (sample.playLinear) {
      for (const si of adding) {
        const row = added.get(si)
        if (row && LINEAR_ROW.test(latexToText(row.latex))) {
          setLinearMorph(row, 0)
          if (!playingLinear.includes(row.id)) togglePlayLinear(row)
        }
      }
    }
    // 表示範囲の形: 例が決めていればそれに、図を作り直す例（view）で決めていなければ直方体に戻す
    if (sample.region) setRegionSpec({ ...BOX_REGION, ...sample.region, center: sample.region.center ?? ['0', '0', '0'] })
    // 数の欄を式で決める例（文書 20）: 式の名前のスライダーを足した後で結び、その後で ▶ を始める
    for (const [key, latex] of Object.entries(sample.fieldExprs ?? {})) bindField(key, latex)
    // パラメータを再生する例
    if (sample.play) {
      const p = items.find((it) => (it.param?.name ?? latexParamName(it.latex)) === sample.play)
      if (p && !playingParams.includes(p.id)) togglePlayParam(p)
    }
    // 追加した式が見えるところまで一覧を動かす（説明のある例は、説明とその下の初めの式が見えるように、説明を上に）
    await tick()
    const noteEl = noteItem && listEl.querySelector<HTMLElement>(`li[data-item-id="${noteItem.id}"]`)
    if (noteEl) scrollJump(noteEl, { block: 'start', behavior: 'smooth' })
    else scrollJump(listEl.lastElementChild, { block: 'nearest', behavior: 'smooth' })
  }

  /**
   * サンプルの断面の状態（文書 10 の SL11）: 再生を止め、切り口・平面・位置・傾き・座標面を例の値にする（slice が無ければ既定:
   * 投影・xy 平面・位置 0・傾き 0・平面で切る。view の例が前の例の傾きや座標面を持ち越さないように）。式を足す前に呼び、state を書くだけ（頼まない）
   */
  function prepareSampleSlice(sl: SampleSlice | undefined) {
    stopFlatPlay()
    stopTiltPlay()
    clearPick()
    viewer?.clearPoi()
    planeError = ''
    flatSlice = !!sl
    space.flatPlaneText = undefined
    // 断面の位置を式で決めていた前の例の式は外す（この例の式は addSample が後で結ぶ）
    dropFieldKeys(undefined, (k) => k.startsWith('flat.pos.') || k.startsWith('flatCoord.'))
    space.flatTilt = sl?.tilt && !sl.coord ? [sl.tilt[0], sl.tilt[1]] : undefined
    space.flatCoord = undefined
    space.flatPlane = undefined
    space.flatPos = undefined
    if (!sl) return
    if (sl.coord) {
      const id = sampleSliceCoord(sl.coord)
      const st = coordStateOf(space, id)
      const k = sl.plane ?? 0
      st.plane = k
      st.swap[k] = !!sl.swap
      if (sl.unroll === false) st.unroll = false
      else delete st.unroll
      space.flatCoordState = withCoordState(space, id, st)
      space.flatCoord = id
      return
    }
    const plane = sl.plane ?? 2
    const pos: [number, number, number] = [0, 0, 0]
    pos[plane] = sl.pos ?? 0
    space.flatPlane = plane
    space.flatPos = pos
  }

  /** 座標面で切る例の座標系: 用意した座標系（式・範囲が初めのまま）があれば使い回し、無ければ作る（座標面で切るだけなので、3D の座標系の格子は切る） */
  function sampleSliceCoord(preset: CoordPreset): number {
    const p = COORD_PRESETS[preset]
    const same = coordSystems.find((c) => c.preset === preset && JSON.stringify([c.map, c.ranges]) === JSON.stringify([p.map, p.ranges]))
    if (same) return same.id
    const id = createCoord(preset)
    const made = coordSystems.find((c) => c.id === id)
    if (made) made.grid = { on: false, faces: made.grid?.faces ?? 4 }
    return id
  }

  /** サンプルの断面の仕上げ（applyView の後。座標面の位置は設定の箱から決まる作る範囲で決める）: 全部を 1 回頼み直し、▶ を始める */
  function finishSampleSlice(sl: SampleSlice | undefined, resetCamera: boolean) {
    const sys = surfaceSys()
    if (sl?.coord && sys) {
      // 固定した座標は例の値（無ければ作る範囲の中ほど）、ほかの座標は範囲の外なら中ほど
      const st = coordStateOf(space)
      const rs = surfaceRanges(sys)
      for (const k of [0, 1, 2] as const) {
        if (k === st.plane) st.pos[k] = sl.pos ?? startPosition(rs[k])
        else if (!(st.pos[k] >= rs[k][0] && st.pos[k] <= rs[k][1])) st.pos[k] = startPosition(rs[k])
      }
      space.flatCoordState = withCoordState(space, sys.id, st)
    }
    surfaceRearranged(resetCamera)
    if (sl?.play) toggleFlatPlay()
    if (sl?.playTilt) toggleTiltPlay()
  }

  /** 積分の図を、サンプルの設定（見どころの状態）で開く。順番は、計算し直す設定（対象・色の種類・曲面・平らに広げる）を先に、動かすだけの設定を後に */
  function openIntegralView(item: PlotItem, iv: IntegralViewSetting) {
    if (iv.target) setIntegralTarget(item, iv.target)
    if (iv.bands !== undefined) setIntegralBands(item, iv.bands)
    if (iv.accumAt !== undefined) setAccumAt(item, iv.accumAt)
    if (iv.valueKind) {
      if (iv.flatten !== undefined) item.integralValueKind = iv.valueKind
      else setIntegralValueKind(item, iv.valueKind)
    }
    if (iv.flatten !== undefined) setIntegralFlatten(item, iv.flatten)
    if (iv.surface !== undefined) setIntegralSurface(item, iv.surface)
    if (iv.lift !== undefined) setIntegralLift(item, iv.lift)
    if (iv.unroll !== undefined) setIntegralUnroll(item, iv.unroll)
    if (iv.play === 'unroll') togglePlayUnroll(item)
    else if (iv.play === 'lift') togglePlayLift(item, true)
    else if (iv.play === 'flatten') togglePlayFlatten(item)
    else if (iv.play === 'accum') togglePlayIntegral(item)
    if (iv.story) togglePlayStory(item)
  }

  /** 「a=1」のような式なら、そのパラメータの名前（まだ計算していない式のため、文字の形だけで調べる） */
  function latexParamName(latex: string): string | undefined {
    const one = /^([a-zA-Z])\s*=/.exec(latex)?.[1]
    if (one) return one
    // 数の添え字の名前（初項のスライダー z_{0}=1 は z0。深い拡大の共有リンクで開くと、計算前のこの行を見てフラクタルの行が待つ。文書 3 の K3 で見つけた）
    const sub = /^([a-zA-Z])_\{?(\d+)\}?\s*=/.exec(latex)
    if (sub) return sub[1] + sub[2]
    const minus = /^([a-zA-Z])_\{-(\d+)\}\s*=/.exec(latex)
    if (minus) return `${minus[1]}_neg${minus[2]}`
    // 名前に使える文字（\alpha=1・\hat{x}=1。計画 M13）
    try {
      // 座標の名前にも使うギリシャ文字（θ・τ など）は {} で囲まれずに 1 つの名前になる（周転円の τ。文書 4 の E3）
      const text = latexToText(latex)
      return /^\s*\{(\w+)\}\s*=/.exec(text)?.[1] ?? /^\s*(theta|phi|rho|sigma|tau|mu|nu)\s*=/.exec(text)?.[1]
    } catch {
      return undefined
    }
  }

  /** まだ計算していない行が、パラメータ（スライダー）の行に見えるか: 「c=0.5」「\varepsilon=0.25」「a=2\pi」のように、右辺に文字の変数が無い */
  function looksLikeParam(latex: string): boolean {
    if (latexParamName(latex) === undefined) return false
    const rhs = latex.slice(latex.indexOf('=') + 1).replace(/\\(pi|frac|left|right|cdot|sqrt|times)\b/g, '')
    return !/[a-zA-Z]/.test(rhs)
  }

  /** サンプルの見え方（次元・回転・4次元の遠近感・表示範囲・回転の再生）にして、すべて計算し直す */
  /** keep: 'no' = 例の範囲に合わせる、'screen' = 画面は動かさない（2D では計算の範囲だけ例に合わせる）、'all' = 範囲も画面もそのまま */
  function applyView(view: SampleView, keep: 'no' | 'screen' | 'all' = 'no') {
    const dims = view.dims
    // グループの回転も、次元に合わせて作り直す
    if (dims !== space.dims) {
      resizeRotations(space.dims, dims)
    }
    const rotation = pairs(rotDims(dims)).map((_, k) => view.rotation?.[k] ?? 0)
    space = {
      ...space,
      dims,
      axes: [0, 1, 2],
      slice: Array.from({ length: dims }, (_, k) => view.sliceAt?.[k] ?? 0),
      ranges: Array(dims).fill(null),
      rotation,
      center: Array(rotDims(dims)).fill(0),
      sliceMin: view.sliceRange?.[0] ?? SLICE_RANGE[0],
      sliceMax: view.sliceRange?.[1] ?? SLICE_RANGE[1],
      perspective: view.perspective ?? (dims > 3 ? DEPTH_4D : 0),
      // 次元を決める例なので、「座標を複素数にする」の前の次元の覚えは捨てる
      complexFrom: undefined,
    }
    dropSliceRangeExprs()
    // 図形が大きく見えるよう、表示範囲を合わせて視点もリセットする
    if (keep === 'no' || (keep === 'screen' && flat)) {
      domain = sampleBox(view)
      domainError = ''
      // 表示範囲を決める例: 表示範囲の欄の式は外す（読み込んだ範囲になる。文書 20 の D4）
      dropDomainExprs()
    }
    // 2D の画面も設定の箱の長方形に戻す（VW4。視点のリセットの跳びでも無しになるが、画面の大きさが分からない間も確実に）
    if (keep === 'no') savedView = undefined
    viewer?.setDomain(viewerDomain(), keep === 'no')
    updateSpaceRangeErrors()
    replotAll(0)
    // 全体の回転の再生は、この例のものだけにする
    for (const k of [...(playing[GLOBAL_GROUP] ?? [])]) if (k !== view.play) togglePlay(GLOBAL_GROUP, k)
    if (view.play !== undefined && !(playing[GLOBAL_GROUP] ?? []).includes(view.play)) togglePlay(GLOBAL_GROUP, view.play)
    // 断面の値の再生も、この例のものだけにする（文書 23 の ST16。4 次元の単体は w を ▶ で動かして開く）
    slicePos.clear()
    playingSlices = view.playSlice !== undefined && view.playSlice < dims ? [view.playSlice] : []
    animationChanged()
  }

  /** パラメータのスライダーの設定を変えたとき。範囲で重ねる設定が変われば、それを使う式を計算し直す */
  function setSlider(item: PlotItem, next: SliderStyle) {
    const prev = item.slider
    item.slider = next
    // 範囲・刻みの式が変わったなら計算し直す（範囲で重ねているなら、それを使う式も計算し直す）
    if (next.bounds || next.stepExpr !== undefined) updateSliderBounds()
    else item.sliderError = undefined
    next = item.slider
    const stackChanged = prev.stack !== next.stack || prev.stackAt !== next.stackAt || (next.stack && (prev.min !== next.min || prev.max !== next.max))
    // 複素数のスライダーにした・戻したときも、それを使う式を計算し直す（定数の式が点になる・平面に戻る）
    if (item.param && (stackChanged || prev.complex !== next.complex)) paramsChanged([item.param.name], item)
  }

  /** 表示しない座標の断面の値を変えたとき: その座標を使う式だけを計算し直す */
  function setSlice(k: number, value: number) {
    holdHeights()
    space.slice[k] = value
    // 表示していない座標の速い道（SL5 の 5・D10）: 画素ごとの層の 1 次式の定数項だけを今の値にする。動かしている間に、その層だけで描ける式は頼まない
    const coarse = isCoarse()
    const skip: PlotItem[] = []
    for (const it of items) {
      if (!viewer) break
      const covered = viewerFor(it.id)?.setGpuSlice(it.id, sliceFor(it), k)
      // この式だけの断面の値（⚙）で決めている座標は、全体のスライダーでは変わらない
      if (covered && coarse && it.slice?.[coordName(k)] === undefined) skip.push(it)
    }
    for (const it of skip) {
      sliceStale.add(it.id)
      sliceFastSkips++
    }
    // 値によらない図は計算し直さず、重ねた切り口だけを動かす
    const swept = items.filter((it) => it.usedParams.includes(coordName(k)) && sweepsCoord(it, k) && viewerFor(it.id)?.hasPlot(it.id))
    paramsChanged([coordName(k)], undefined, [...skip, ...swept])
    for (const it of swept) syncCut(it)
  }

  // ---- 見る空間の次元 ----

  /** 2D・3D・4D… から見る。式・回転・断面の値は変えない */
  function setViewDims(n: number) {
    if (ndView) lastNd = ndView
    ndView = n >= 4 ? enter(n, ndView ?? lastNd) : undefined
    if (!ndView) ndSix = false
    viewer?.clearRotationTrails()
    if (flat !== (n === 2)) setFlat(n === 2)
    else replotAll(0)
  }
  /** 4D 以上で見るときの、隠れた座標の範囲の半幅（画面の 3 座標の一番広い半幅。透視の強さの基準にも使う） */
  const ndHalf = $derived(Math.max(domain.xmax - domain.xmin, domain.ymax - domain.ymin, domain.zmax - domain.zmin) / 2)
  /** 世界の座標 → 画面の 3 座標の変換（グラフの点と、軸・格子・外枠で同じもの） */
  const ndLens = $derived(flat || !ndView ? null : lensFor(ndView, seenNd!.look))
  function lensFor(v: NdView, look: NdView['look']): NdLens {
    const distance = look === 'lens' ? lensDistance(strengthOf(v), ndHalf) : 0
    if (isMany(v)) return wideLens(space, v, distance)
    const size = rotDims(Math.max(space.dims, v.n, 1 + Math.max(...space.axes)))
    const seen = observedAxes(space, v.n, v.depth)
    const second = secondLens(space, v, look, ndHalf)
    return { world: lensMatrix(space, v, size), axes: space.axes, depth: seen[3], distance, ...(second ? { second } : {}), at: Array.from({ length: size }, (_, k) => (seen.includes(k) ? (v.eye?.[k] ?? 0) : 0)) }
  }
  /** 座標の番号 → 範囲（画面の 3 座標は表示範囲、隠れた座標は ±ndHalf）。見ていない座標は無し */
  const ndRanges = $derived.by((): Record<number, readonly [number, number]> => {
    if (!ndView) return {}
    const shown: Box3 = shownBox()
    if (isMany(ndView)) {
      const seen = wideAxes(space, ndView)
      return Object.fromEntries(Array.from({ length: ndView.n }, (_, k) => [k, shown[seen.indexOf(k)] ?? [-ndHalf, ndHalf]]))
    }
    return Object.fromEntries(observedAxes(space, ndView.n).map((k, i) => [k, i < 3 ? shown[i] : [-ndHalf, ndHalf]]))
  })
  const shownBox = (): Box3 => [[domain.xmin, domain.xmax], [domain.ymin, domain.ymax], [domain.zmin, domain.zmax]]
  /** 計算エンジンに渡す、同じ変換と箱 */
  const ndWorld = $derived(ndLens && ndView ? worldFor(ndLens, ndView) : undefined)
  function worldFor(lens: NdLens, v: NdView): PlotRequest['space']['nd'] {
    if (isMany(v)) return wideWorld(lens, v.range === 'screen' ? null : ndRanges)
    const end = (side: 0 | 1, none: number) => (v.range === 'screen' ? new Float64Array(0) : Float64Array.from(lens.world, (_, k) => ndRanges[k]?.[side] ?? none))
    return { turn: Float64Array.from(lens.world.flat()), depth: lens.depth, distance: lens.distance, lo: end(0, -Infinity), hi: end(1, Infinity), at: Float64Array.from(lens.at ?? []), ...(lens.second ? { second: lens.second } : {}) }
  }
  const ndShown = $derived(ndLens && ndView ? frameFor(ndLens, ndView) : null)
  $effect(() => viewer?.setNdFrame(ndShown))
  const ndName = (k: number) => (isMany(ndView) ? axisName(k) : axisText(coordName(k)))
  /** 軸・目盛り・格子・外枠。trade は入れ替えた 2 本の軸（格子は、入れ替えた後の床に敷く） */
  function frameFor(lens: NdLens, v: NdView, trade: readonly number[] = []) {
    const wide = isMany(v)
    const seen = wide ? activeAxes(space, v) : observedAxes(space, v.n)
    const f = ndFrame(lens, { observed: seen, ranges: ndRanges, names: ndName, grids: (wide ? [[seen[0], seen[1]] as [number, number]] : ndGrids(seen)).map((p) => p.map((k) => (k === trade[0] ? trade[1] : k === trade[1] ? trade[0] : k)) as [number, number]), ...(shapeNow && !wide ? { clip: { cut: shapeNow.cut, screen: regionFixed } } : {}) })
    if (wide) f.box = cubeLines(lens, space, v, ndRanges)
    const fixed = v.range === 'screen'
    if (fixed) f.box = boxLines(shownBox())
    if (shapeNow && !wide) f.box = fixed ? Array.from(shapeNow.frame) : regionLines(lens, shapeNow.frame, lens.world.length)
    return fixed ? { ...f, fixed: true } : f
  }

  // ---- 見方を比べる（lib/compareView.ts・comparePane.ts・CompareBar.svelte） ----
  /** 「前の回転」を覚える。操作の区切りは、押したとき・キーを打ったとき */
  const poses = new PoseMemory()
  const nextPose = (e: Event) => { if (!(e as KeyboardEvent).repeat) poses.next() }
  /** 右の窓の見方を決める分だけの文字（仕切りを動かしても、右の図は作り直さない） */
  const compareWhat = $derived(compare && !flat ? JSON.stringify({ v: 1, with: compare.with, swap: compare.swap, turn: compare.turn, eye: compare.eye }) : '')
  const right = $derived.by(() => {
    const c = compareWhat ? (JSON.parse(compareWhat) as CompareView) : null
    if (!c) return null
    const own = { from: rightFrom(c), perspective: rightPerspective(c, ndView, measured, perspective / 100) }
    if (!ndView || !ndLens) return { ...own, lens: null, view: undefined, frame: null, twins: false }
    const r = rightView(c, ndView, measured)
    const plain = lensFor(r.view, r.look)
    const trade = shownWith(c, ndView) === 'swap' ? swapPair(c, space, ndView) : null
    const lens = trade ? swapped(plain, ...trade) : plain
    const twins = JSON.stringify(lens) !== JSON.stringify(ndLens)
    return { ...own, lens, view: r.view, frame: twins ? frameFor(lens, r.view, trade ?? []) : ndShown, twins }
  })
  $effect(() => {
    if (!viewer) return
    viewer.setCompare(right && compare ? { wipe: !!compare.wipe, at: compare.at ?? 0.5, perspective: right.perspective, from: right.from, frame: right.frame, twins: right.twins, spare: compareSpare } : null)
  })
  /** 上下に並べるときに空ける高さ: 右上の欄（世界の回転の行まで。NdMode.svelte の位置）と、下の帯 */
  const compareSpare = $derived<[number, number]>([ndView ? 140 : measuring ? 98 : 52, 52])
  /** 右の窓の変換が変わったときだけ、写しを置き直す */
  const rightKey = $derived(right?.twins ? JSON.stringify([right.lens, right.view?.range]) : '')
  $effect(() => {
    if (!rightKey || !viewer) return
    untrack(() => {
      if (ndOrigin) clearPick()
      for (const it of items) if (viewerFor(it.id)?.hasPlot(it.id)) twinItem(it)
      for (const it of items) {
        if (cuts.has(it.id)) twinCut(it)
        if (shells.has(it.id)) twinShell(it)
      }
    })
  })
  /** 断面として計算した図を、右の窓の世界に置いたもの */
  const inRightWorld = (mesh: MeshData, slice: readonly number[]) => placeInWorld(placement(right!.lens!, slice), right!.view!.range === 'screen' ? null : shownBox(), mesh)
  /** 頼んでいる写し: 鍵 → 頼んでいる間に変わったか */
  const twinRuns = new Map<string, boolean>()
  /** 描いた依頼と同じ図形を、右の窓の世界の見方で写してもらう（点は計算担当が覚えているので、式は計算し直さない） */
  function askTwin(key: string, item: PlotItem, ask: (nd: PlotRequest['space']['nd']) => Promise<PlotResponse> | null, put: (mesh: MeshData | null) => void) {
    if (twinRuns.has(key)) return void twinRuns.set(key, true)
    const run = right?.twins ? ask(worldFor(right.lens!, right.view!)) : null
    if (!run) return
    twinRuns.set(key, false)
    const done = (res: PlotResponse | null) => {
      const again = twinRuns.get(key)
      twinRuns.delete(key)
      if (!right?.twins || !items.includes(item)) return
      put(res?.ok && !res.param ? res.mesh : null)
      if (again) askTwin(key, item, ask, put)
    }
    run.then(done, () => done(null))
  }
  function twinItem(item: PlotItem) {
    if (!right?.twins || !viewer || viewerFor(item.id) !== viewer) return
    const s = ndSections.get(item.id)
    if (s) return viewer.setTwin(item.id, inRightWorld({ ...s.mesh, transform: s.transform }, s.slice), item)
    askTwin(`${item.id}`, item, (nd) => {
      const base = poiBase.get(item.id)
      if (!base?.space.nd || !viewer?.hasPlot(item.id) || ndSections.has(item.id)) return null
      const { field: _f, strip: _s, ...rest } = base
      return requestInsetShape({ ...rest, space: { ...base.space, nd } }, item.id)
    }, (mesh) => { if (!ndSections.has(item.id) && viewer?.hasPlot(item.id)) viewer.setTwin(item.id, mesh, item) })
  }
  function twinCut(item: PlotItem) {
    const c = cuts.get(item.id)
    if (right?.twins) viewer?.setTwin(item.id, c?.mesh ? inRightWorld(c.mesh, c.slice!) : null, item, 'cut')
  }
  function twinShell(item: PlotItem) {
    const c = shells.get(item.id)
    if (!right?.twins || !viewer) return
    const show = (mesh: MeshData | null) => { if (shells.has(item.id)) viewer?.setTwin(item.id, mesh, item, 'shell') }
    if (!c?.mesh || !c.req) return show(null)
    if (c.placed) return show(inRightWorld(c.mesh, c.placed))
    // 隠れた座標を消去した影は、写す向きごとに形が違うので、右の窓の向きで求める
    askTwin(`shell ${item.id}`, item, (nd) => {
      const req = shells.get(item.id)?.req
      return req ? requestSlicePane({ ...req, space: { ...req.space, nd } }) : null
    }, (mesh) => show(mesh && !mesh.curve ? closedShell(mesh, null) : null))
  }
  /** 選んだ点を、両方の窓に置く: 右で押したときは左の場所も求める */
  function markBoth(points: readonly (readonly number[])[], pt: [number, number, number] | null) {
    if (!right?.twins || !right.lens || !ndLens) return
    const at = pt && images(ndLens, points.slice(0, 1))[0]
    if (pt && at) pt.splice(0, 3, ...at)
    return () => viewer?.setRightPicks(images(right!.lens!, points))
  }
  /** 右の窓を「前の回転」にする（前の操作を始める前の、世界の回転と視点） */
  function compareBefore() {
    const { turn: _t, eye: _e, name: _n, ...rest } = compare!
    compare = { ...rest, with: 'before', ...poses.before }
  }
  function savePicture() {
    const url = viewer?.picture()
    if (!url) return
    const a = document.createElement('a')
    a.href = url
    a.download = `${graphTitle || UNTITLED}.png`
    a.click()
  }
  /** 帯で選んだ面（回している面）。床と違う面なら、その格子も出す */
  let ndPlane = $state<string | null>(null)
  const ndGrids = (seen: number[]): [number, number][] => {
    const own = ndPlane?.split('.').map(Number) ?? []
    const more = own.length === 2 && own.every((k) => seen.includes(k)) && !own.every((k) => k === seen[0] || k === seen[1])
    return [[seen[0], seen[1]], ...(more ? [[own[0], own[1]] as [number, number]] : [])]
  }
  /** 表示範囲の形（設定の「表示範囲」。直方体のほかは、欄の文字から条件の式を作る） */
  let regionSpec = $state.raw<RegionSpec>(BOX_REGION)
  /** 直方体から替える前の範囲（［直方体］で戻す） */
  let regionHome = $state.raw<{ domain: Domain; exprs: FieldExprs } | undefined>()
  /** 替える前の範囲の半幅（形の大きさのスライダーの端。形に合わせて縮んだ箱からは決めない） */
  const regionHalf = $derived.by(() => {
    const d = regionHome?.domain ?? domain
    return Math.min(d.xmax - d.xmin, d.ymax - d.ymin, d.zmax - d.zmin) / 2
  })
  const regionN = $derived(ndView?.n ?? 3)
  /** 計算エンジン用の条件の文（空なら無し） */
  const region = $derived(regionText(regionSpec, regionN).text)
  /** 4 次元以上で、範囲を画面に固定しているか */
  const regionFixed = $derived(!!region && ndView?.range === 'screen')
  /** 保存データ・元に戻すから */
  function openRegion(v: unknown) {
    regionSpec = savedRegion(v)
    const home = (v as { home?: { domain?: unknown; exprs?: unknown } } | undefined)?.home
    regionHome = regionSpec.shape !== 'box' && validDomain(home?.domain) ? { domain: home.domain, exprs: validFieldExprs(home.exprs, 'global') ?? {} } : undefined
  }
  /**
   * 形・欄を変えた。球・円柱・トーラスは、設定の箱（計算する範囲）もその形がちょうど入る箱にする（欄がスライダーの式なら、箱の端も式で決めて一緒に動く）。
   * 直方体に戻すと、箱も替える前のものに戻す
   */
  function setRegionSpec(next: RegionSpec) {
    const [before, picked] = [region, next.shape !== regionSpec.shape]
    if (regionSpec.shape === 'box' && next.shape !== 'box') regionHome = { domain: { ...domain }, exprs: Object.fromEntries(Object.entries(fieldExprs).filter(([key]) => domainKeyOf(key))) }
    regionSpec = next
    if (picked && regionHome && (next.shape === 'box' || next.shape === 'formula' || next.shape === 'cylinder')) {
      dropDomainExprs()
      domain = { ...regionHome.domain }
      Object.assign(fieldExprs, regionHome.exprs)
      if (next.shape === 'box') regionHome = undefined
    }
    const ends = regionEnds(next)
    for (const [k, v] of Object.entries(ends)) {
      const i = space.axes.indexOf(Number(k) as (typeof space.axes)[number])
      if (i < 0) continue
      const a = (['x', 'y', 'z'] as const)[i]
      ;[fieldExprs[`domain.${a}min`], fieldExprs[`domain.${a}max`]] = v
    }
    evalFieldKeys(Object.keys(fieldExprs).filter((key) => domainKeyOf(key)), 60)
    // 新しい枠（4 次元以上では、写した外枠の広がり）が渡ってから、画面を合わせる
    if (picked) void tick().then(() => viewer?.setDomain(viewerDomain(), true))
    if (region !== before) replotAll(regionSpec.shape === 'formula' ? 300 : 60)
  }
  /** 枠を作るときの、ほかの行の定義とスライダーの値（文にして、変わったときだけ枠を作り直す） */
  const regionDefs = $derived(region && items.length > 0 ? `${currentDefinitions(items[0])}\n${engineTextOf(items[0].latex, items[0].view)}` : '')
  const regionParams = $derived(region ? JSON.stringify(currentParams()) : '{}')
  /** 枠を頼んだときに WASM の準備待ちだったら、準備ができて増える */
  let regionReady = $state(0)
  /** 式で決めた範囲の外枠（境目の線・包む面・線分を切る口）。点は座標の番号の順（画面に固定なら画面の 3 座標）。読めない式なら、そのわけ */
  const regionMade = $derived.by(() => {
    if (!region || isMany(ndView)) return null
    if (flat) {
      // 2D: 見ている平面（縦の座標は切り口の位置、投影では 0）での切り口の輪郭だけ
      if (anyLog(log2d)) return null
      const size = Math.max(space.dims, 3)
      const seen = flatSeen ?? domain
      const { lo, hi } = regionBounds({ [space.axes[0]]: [seen.xmin, seen.xmax], [space.axes[1]]: [seen.ymin, seen.ymax] }, size)
      for (let k = 0; k < size; k++) if (k !== space.axes[0] && k !== space.axes[1]) lo[k] = hi[k] = k === space.axes[2] ? (flatSlice ? currentFlatPos() : 0) : (space.slice[k] ?? 0)
      void regionReady
      return regionScene(region, regionDefs, JSON.parse(regionParams), lo, hi, null, () => regionReady++)
    }
    const turning = !!ndView && !regionFixed
    const size = turning ? (ndLens?.world.length ?? 3) : ndView ? 3 : Math.max(space.dims, 3)
    const { lo, hi } = regionBounds(turning ? ndRanges : Object.fromEntries(shownBox().map((r, k) => [ndView ? k : space.axes[k], r])), size)
    // 3 次元: 画面に無い座標は、断面の値
    if (!ndView) for (let k = 0; k < size; k++) if (!space.axes.includes(k)) lo[k] = hi[k] = space.slice[k] ?? 0
    void regionReady
    return regionScene(region, regionDefs, JSON.parse(regionParams), lo, hi, turning ? null : ndView ? [0, 1, 2] : space.axes, () => regionReady++)
  })
  /** 2D で最後に描いた範囲（画面。輪郭線を引く所） */
  let flatSeen = $state.raw<Domain | null>(null)
  const shapeNow = $derived(regionMade && typeof regionMade !== 'string' ? regionMade : null)
  $effect(() => {
    if (!viewer) return
    if (!shapeNow || !flat) return viewer.setFlatShape(null)
    const [f, n, a, b] = [shapeNow.frame, shapeNow.lo.length, space.axes[0], space.axes[1]]
    const out: number[] = []
    for (let k = 0; k + 2 * n <= f.length; k += 2 * n) out.push(f[k + a], f[k + b], 0, f[k + n + a], f[k + n + b], 0, NaN, NaN, NaN)
    viewer.setFlatShape(new Float32Array(out))
  })
  $effect(() => {
    if (!viewer) return
    if (!shapeNow || flat) return viewer.setShape(null)
    if (ndView) return viewer.setShape({ frame: null, shell: shapeNow.shell })
    // 3 次元: 画面の横・奥・縦の座標で、4 次元以上と同じ枠を作る（格子・軸・目盛りは範囲の中だけ）
    const size = shapeNow.lo.length
    const lens = { world: Array.from({ length: size }, (_, i) => Array.from({ length: size }, (_, j) => (i === j ? 1 : 0))), axes: space.axes as [number, number, number], depth: 0, distance: 0 }
    const f = ndFrame(lens, {
      observed: space.axes,
      ranges: Object.fromEntries(space.axes.map((k) => [k, [shapeNow.lo[k], shapeNow.hi[k]] as const])),
      names: (k) => axisText(coordName(k)),
      grids: [[space.axes[0], space.axes[1]]],
      clip: { cut: shapeNow.cut, screen: false },
      rest: shapeNow.lo,
    })
    viewer.setShape({ frame: { ...f, box: regionLines(lens, shapeNow.frame, size), fixed: true }, shell: shapeNow.shell })
  })
  /** 断面として計算した図の、元の 3 座標のメッシュ（行の id → 図・行の回転・断面の値） */
  const ndSections = new Map<number, { mesh: MeshData; cap: CapData | null; transform: Float64Array | null; slice: number[] }>()
  // ---- 通過範囲（影）を断面の図に重ねる（rangeShell.ts） ----
  /** 行の id → 今の層の形の鍵・計算中か・計算中に変わったか */
  const shells = new Map<number, { key: string; busy: boolean; again: boolean; seen?: boolean; mesh?: MeshData | null; req?: PlotRequest; placed?: number[] }>()
  /** 行の範囲の欄（LaTeX）の数。式で書いた範囲・無い範囲なら null */
  function spanNumbers(item: PlotItem, name: string): readonly [number, number] | null {
    const r = item.ranges[name]
    if (!r) return null
    const v = r.map((s) => (/^\s*-\s*\\infty\s*$/.test(s) ? -Infinity : /^\s*\\infty\s*$/.test(s) ? Infinity : s.trim() === '' ? NaN : Number(s)))
    return v[0] < v[1] ? [v[0], v[1]] : null
  }
  /**
   * 影で消去する座標と範囲: 式が使う隠れた座標の 1 つ目（4 次元以上の見方なら、その奥行き）と、行の範囲を決めたほかの座標。
   * 4 次元以上の見方で範囲を決めていなければ、見ている箱の奥行き
   */
  function shadeSpans(item: PlotItem): Span[] {
    if (item.params.length > 0 || item.param) return []
    const used = Array.from({ length: space.dims }, (_, k) => k).filter((k) => !space.axes.includes(k) && item.usedParams.includes(coordName(k)))
    if (used.length === 0) return []
    const world = ndLens && ndWorld && !isMany(ndView!)
    if (world && ndLens!.depth >= space.dims) return []
    const first = world ? ndLens!.depth : used[0]
    const fallback: readonly [number, number] = world ? [-ndHalf, ndHalf] : [space.sliceMin, space.sliceMax]
    return [first, ...used.filter((k) => k !== first)].flatMap((k, i) => {
      const range = spanNumbers(item, coordName(k)) ?? (i === 0 ? fallback : null)
      return range ? [{ k, name: coordName(k), range }] : []
    })
  }
  /** 式の下の欄で、隠れた座標の動かす範囲を決める（null なら、断面の値で止める） */
  function setSpan(item: PlotItem, k: number, span: readonly [number, number] | null) {
    const end = (v: number) => (v === Infinity ? '\\infty' : v === -Infinity ? '-\\infty' : String(v))
    if (span) item.ranges[coordName(k)] = [end(span[0]), end(span[1])]
    else delete item.ranges[coordName(k)]
    schedule(item, 0)
  }
  function syncShell(item: PlotItem) {
    const base = poiBase.get(item.id)
    const spans = item.hidden?.shell && item.hidden.mode === 'slice' && !flat && !item.error && base && placed.get(item.id) !== 'pane' ? shadeSpans(item) : []
    // 範囲で重ねるパラメータを動かしている間は、その通る領域
    const swept = Object.entries(currentStacks(true)).filter(([n]) => item.usedParams.includes(n) || item.params.includes(n))
    const sweeping = swept.length > 0 && !item.error && placed.get(item.id) !== 'pane'
    if ((spans.length === 0 && !sweeping) || !base) {
      if (shells.delete(item.id)) {
        viewer?.setRangeShell(item.id, null)
        viewer?.setTwin(item.id, null, undefined, 'shell')
      }
      return
    }
    const state = shells.get(item.id) ?? { key: '', busy: false, again: false }
    shells.set(item.id, state)
    if (state.busy) return void (state.again = true)
    const world = ndLens && ndWorld && !isMany(ndView!) ? ndWorld : undefined
    const from = sweeping ? sweptRequest(base, Object.fromEntries(swept)) : base
    // 初めて出すときは、まず粗い層を出してから細かくする（細かい計算だけだと、終わるまで何も出ない）
    const rough = turningWorld() || (spans.length > 0 && !state.seen)
    const req = spans.length === 0 ? from : shellRequest(from, { spans, axes: space.axes, nd: world, resolution: rough ? Math.min(28, implicitResolution) : implicitResolution })
    if (!rough) req.flags &= ~PLOT_NO_REFINE
    const key = shellKey(req)
    // 変数を動かした通る領域は、断面と同じ 3 座標で計算して、世界の中に置く（回すときは置き直すだけ）
    const put = () => {
      const m = state.mesh ?? null
      const at = m && spans.length === 0 && ndLens ? placeInWorld(placement(ndLens, [...base.space.slice]), ndView?.range === 'screen' ? null : shownBox(), m) : m
      viewer?.setRangeShell(item.id, at, item)
      state.req = req
      state.placed = spans.length === 0 ? [...base.space.slice] : undefined
      twinShell(item)
    }
    if (key === state.key && viewer?.hasRangeShell(item.id)) return spans.length === 0 && ndLens ? put() : undefined
    state.busy = true
    void requestSlicePane(req).then((res) => {
      if (shells.get(item.id) !== state) return
      state.busy = false
      state.seen = true
      state.key = key
      state.mesh = res.ok && !res.param && !res.mesh.curve ? closedShell(res.mesh, res.cap) : null
      put()
      if (state.again || (rough && !turningWorld())) {
        state.again = false
        syncShell(item)
      }
    }, () => shells.delete(item.id))
  }
  /** 今の値の切り口を重ねる層: 行の id → 描いた切り口の鍵・計算中か・計算中に変わったか */
  const cuts = new Map<number, { key: string; busy: boolean; again: boolean; mesh?: MeshData | null; slice?: number[] }>()
  function syncCut(item: PlotItem) {
    const base = poiBase.get(item.id)
    if (!item.hidden?.now || !usesHiddenRanges(item.hidden.mode) || flat || item.error || !item.visible || !base || placed.get(item.id) === 'pane') {
      if (cuts.delete(item.id)) {
        viewer?.setNowCut(item.id, null)
        viewer?.setTwin(item.id, null, undefined, 'cut')
      }
      return
    }
    const state = cuts.get(item.id) ?? { key: '', busy: false, again: false }
    cuts.set(item.id, state)
    if (state.busy) return void (state.again = true)
    const moving = isCoarse()
    const req = nowCutRequest(base, sliceFor(item), moving ? Math.min(48, implicitResolution) : implicitResolution)
    req.flags = moving ? req.flags | PLOT_NO_REFINE : req.flags & ~PLOT_NO_REFINE
    const key = shellKey(req)
    if (key === state.key && viewer?.hasNowCut(item.id)) return
    state.busy = true
    void requestSlicePane(req).then((res) => {
      if (cuts.get(item.id) !== state) return
      state.busy = false
      state.key = key
      const lens = ndLens && !isMany(ndView!) ? ndLens : null
      const mesh = res.ok && !res.param ? (lens ? placeInWorld(placement(lens, [...req.space.slice]), ndView?.range === 'screen' ? null : shownBox(), res.mesh) : res.mesh) : null
      viewer?.setNowCut(item.id, mesh, item)
      state.mesh = res.ok && !res.param ? res.mesh : null
      state.slice = [...req.space.slice]
      twinCut(item)
      if (state.again || (moving && !isCoarse())) {
        state.again = false
        syncCut(item)
      }
    }, () => cuts.delete(item.id))
  }
  /** 世界を回している間か（層を粗く作る。止まったら細かく作り直す） */
  let worldTurnedAt = -Infinity
  let shellTimer = 0
  const turningWorld = () => performance.now() - worldTurnedAt < 180
  // ---- 複素数まで広げた解の影（lib/complexShadow.ts・ComplexShadowCard.svelte） ----
  /** 影を出している行（1 つだけ） */
  const shadeItem = $derived(items.find((it) => it.complexShadow && it.visible && !it.error && !it.param) ?? null)
  let shadeRead = $state.raw<{ id: number; key: string; summary: ShadowSummary | null; over: Figures | null; problem: string } | null>(null)
  const shadeRun = { busy: false, again: false, drawn: '' }
  function setShade(item: PlotItem, on: boolean) {
    for (const it of items) if (it !== item && it.complexShadow) setShade(it, false)
    if (on && item.complexCoords) setComplexCoords(item, false)
    item.complexShadow = on ? { side: 're', at: [] } : undefined
    if (on) return askShade(item)
    shadeRead = null
    shadeRun.drawn = ''
    viewer?.setRangeShell(item.id, null)
  }
  function changeShade(item: PlotItem, patch: Partial<ComplexShadow>) {
    if (!item.complexShadow) return
    item.complexShadow = { ...item.complexShadow, ...patch }
    askShade(item)
  }
  /** 影の形（式・スライダーが変わったときだけ）と、今の点の上の解を頼む。計算中に変わったら、終わってからもう 1 回 */
  function askShade(item: PlotItem) {
    const base = poiBase.get(item.id)
    if (!item.complexShadow || item !== shadeItem || !base) return
    if (shadeRun.busy) return void (shadeRun.again = true)
    shadeRun.busy = true
    void (async () => {
      const key = JSON.stringify([base.source, base.params, base.definitions])
      let now = shadeRead?.id === item.id && shadeRead.key === key ? shadeRead : null
      try {
        if (!now?.summary) {
          const summary = (await askView(base, 'complexshadow', 'summary')).head as unknown as ShadowSummary
          now = { id: item.id, key, summary, over: shadeRead?.id === item.id ? shadeRead.over : null, problem: '' }
          if (item.complexShadow) shadeRead = now
        }
        const n = now.summary!.vars.length
        const s = item.complexShadow
        if (!s) return
        const vars = now.summary!.vars.join(',')
        const solve = async (c: ComplexShadow) => (await askView(base, 'complexshadow', `${c.side === 're' ? 'over' : 'under'};${vars};${c.at.join(',')}`)).head.solutions as Figures
        if (s.at.length !== n) {
          // 開いたとき: 上に解のある点から始める（無ければ 1 つ目）
          const starts = [...shadeStarts(n, Math.min(domain.xmax - domain.xmin, domain.ymax - domain.ymin) / 2), ...(now.summary!.re.parts ?? []).flatMap((p) => p.points ?? [])]
          let at = starts[0]
          for (const c of now.summary!.re.state === 'empty' ? [] : starts) if ((await solve({ ...s, at: c })).state !== 'empty') { at = c; break }
          if (!item.complexShadow) return
          item.complexShadow = { ...item.complexShadow, at }
        }
        await paintShade(item, base, now.summary!)
        if (!item.complexShadow) return
        const over = await solve(item.complexShadow)
        if (item.complexShadow) shadeRead = { ...now, over, problem: '' }
      } catch (e) {
        if (item.complexShadow) shadeRead = { id: item.id, key, summary: now?.summary ?? null, over: null, problem: e instanceof Error ? e.message : String(e) }
      }
    })().finally(() => {
      shadeRun.busy = false
      if (shadeRun.again) {
        shadeRun.again = false
        askShade(item)
      }
    })
  }
  /** 実部への射影を、図に薄く重ねる（虚部への射影は別の空間なので、図には重ねない） */
  async function paintShade(item: PlotItem, base: PlotRequest, summary: ShadowSummary) {
    const text = item.complexShadow?.side === 're' && shadeAxes(summary.vars) ? shadeText(summary.re) : null
    if (!text) {
      shadeRun.drawn = ''
      return viewer?.setRangeShell(item.id, null)
    }
    const { poiOnly: _p, sliceArea: _a, field: _f, strip: _s, ...rest } = base
    const req: PlotRequest = { ...rest, itemId: SHADOW_ID_BASE + 128 * (item.id % 2 ** 21) + 102, source: text, written: undefined, inset: true, flags: base.flags & ~PLOT_NO_REFINE }
    const key = shellKey(req)
    if (key === shadeRun.drawn) return
    const res = await requestSlicePane(req)
    if (!item.complexShadow || item.complexShadow.side !== 're') return
    shadeRun.drawn = key
    viewer?.setRangeShell(item.id, res.ok && !res.param && !res.mesh.curve ? closedShell(res.mesh, res.cap, !flat) : null, item)
  }
  /** 図の上の印: 影の点 p（つかめる）と、その上の解。虚部 q は p + q の所に、虚部への射影なら解の実部をそのままの所に */
  const shadePicture = $derived.by((): (ComplexMarks & { id: number; handle: Vec3 | null }) | null => {
    const [it, s, now] = [shadeItem, shadeItem?.complexShadow, shadeRead]
    if (!it || !s || !now?.summary || now.id !== it.id || s.at.length !== now.summary.vars.length) return null
    const axes = shadeAxes(now.summary.vars)
    const plain = flat ? pointsAddable && !tiltActive() : space.axes.every((a, k) => a === k) && rotationOf(it).rotation.every((a: number) => a === 0)
    if (!axes || !plain) return null
    const real = s.side === 're'
    const drawn = now.over ? drawFigures(now.over, domain.xmax - domain.xmin) : { lines: [], dots: [] }
    const at = (q: readonly number[]) => onScreen(real ? q.map((v, k) => v + s.at[k]) : q, axes, [0, 0, 0])
    const p = real ? onScreen(s.at, axes, [0, 0, 0]) : null
    return { id: it.id, handle: p, line: [], cross: drawn.lines.map((l) => ({ points: l.map(at), color: '#d81b3c' })), dots: drawn.dots.map((q) => ({ at: at(q), kind: 'root' as const })), points: p ? [{ at: p, big: true, label: 'p' }] : [] }
  })
  function dragShade(item: PlotItem, p: Vec3, span: number) {
    const axes = shadeRead?.summary && shadeAxes(shadeRead.summary.vars)
    if (axes) changeShade(item, { at: axes.map((k) => roundTo(p[k], span)) })
  }
  function turnShells() {
    if (shells.size === 0) return
    worldTurnedAt = performance.now()
    const all = () => { for (const it of items) if (shells.has(it.id)) syncShell(it) }
    all()
    clearTimeout(shellTimer)
    shellTimer = window.setTimeout(all, 200)
  }
  /** 断面の図を、今の世界の見方で置く。4 次元以上で見ていない・断面の図でないなら false */
  function placeSection(item: PlotItem): boolean {
    const s = ndSections.get(item.id)
    if (!ndLens || !s) return false
    const [at, box] = [placement(ndLens, s.slice), ndView?.range === 'screen' ? null : shownBox()]
    viewerFor(item.id)?.setPlot(item.id, placeInWorld(at, box, { ...s.mesh, transform: s.transform }), item)
    viewerFor(item.id)?.setCap(item.id, s.cap && placeCap(at, box, s.cap), item)
    return true
  }
  /** 押した点に重なっている元の点（lib/ndFiber.ts・OriginList.svelte）。before は、断面へ移る前の断面の値か、射影と断面の札の状態 */
  let ndOrigin = $state.raw<{ item: PlotItem; o: NdOrigins; told: Told | null; lens: NdLens; seen: number[] } | null>(null)
  let ndBefore = $state.raw<{ slices: { k: number; v: number }[]; shadow?: { state: ShadowState | undefined; open: number | null } } | null>(null)
  function dropOrigins() {
    ndOrigin = null
    ndBefore = null
    viewer?.setPickExtra(null)
  }
  /** 札の、段ごとの像と倍率（押した窓の見方で） */
  const originStages = (p: readonly number[]) => (ndOrigin ? stageLines(p, stagesOf(ndOrigin.lens, worldOf(ndOrigin.o, p), ndOrigin.seen), originName) : [])
  /** 札での座標の名前。奥行きの向きを変えていれば、奥行きは d、ほかの見えない座標は w′（向きに垂直な座標） */
  function originName(k: number): string {
    const o = ndOrigin!
    const hidden = [o.lens.depth, ...o.seen.filter((j) => !o.lens.axes.includes(j) && j !== o.lens.depth)]
    return !hidden.includes(k) || !isMixed(ndView, hidden) ? ndName(k) : k === o.lens.depth ? 'd' : `${ndName(k)}′`
  }
  const placeOrigins = (el: HTMLElement) => viewer?.setPickExtra(el)
  function pickOrigins(item: PlotItem, seq: number, pt: [number, number, number], show: () => void, say: (note: string) => void, fromRight = false) {
    dropOrigins()
    const again = () => { if (seq === pickSeq) pickOrigins(item, seq, pt, show, say, fromRight) }
    const view = pickView(item, again)
    const world = fromRight && right?.twins ? worldFor(right.lens!, right.view!) : ndWorld
    if (view === 'wait' || !viewer || !world) return
    const tol = 3 * viewer.pixelSizeAt(pt)
    let o = view ? ndOrigins(ownSpace(view, space.dims), world, pt, tol, again) : 'none'
    // 式の空間より多い座標を使う行（3 次元のまま打った 4 つの成分の点など）は、見る次元の空間で読む
    if (o === 'none' && view && view.dims > space.dims) {
      o = ndOrigins(view, world, pt, tol, again)
      if (o && o !== 'none' && o.how === 'whole') o = 'none'
    }
    if (o === null) return
    if (o === 'none') say('重なっている元の点は、この図形では調べられません')
    else pt.splice(0, 3, ...o.y)
    if (o === 'none') {
      // 元の点が分からなければ、もう一方の窓のどこかも分からない: 押した窓だけに置く
      if (!fromRight) show()
      else viewer.setRightPicks([pt])
      return
    }
    const found = o
    const mark = (told: Told | null) => {
      const at = told?.items.map((i) => i.p) ?? []
      const put = markBoth(at.length > 0 ? at : [found.base], fromRight ? pt : null)
      show()
      put?.()
    }
    const at = fromRight && right?.lens ? { lens: right.lens, view: right.view! } : { lens: ndLens!, view: ndView! }
    const seen = observedAxes(space, at.view.n, at.view.depth)
    ndOrigin = { item, o, told: tellOrigins(o, space.axes), lens: at.lens, seen }
    if (ndOrigin.told) return mark(ndOrigin.told)
    if (!fromRight) show()
    // 値を聞いて探す: 画面を止めず、少しずつ続ける
    const run = searchOrigins(o, space.axes, (k) => ndRanges[k] ?? [-ndHalf, ndHalf], ndFiberValues, view ? view.slice : [])
    const work = () => {
      if (ndOrigin?.o !== o) return
      const end = performance.now() + 12
      let r = run.next()
      while (!r.done && performance.now() < end) r = run.next()
      if (r.done) {
        ndOrigin = { item, o, lens: at.lens, seen, told: r.value ?? { head: '重なっている元の点は、この図形では調べられません', items: [], note: '' } }
        mark(ndOrigin.told)
      }
      else setTimeout(work)
    }
    work()
  }
  /** 断面へ移れるか: 等式・不等式は本体の断面の値、点の座標で決まる図形は射影と断面の札の切る値 */
  const ndMove = $derived.by(() => {
    const as = ndOrigin && space.dims >= 4 ? shownAs(ndOrigin.item.kind, ndOrigin.item.params.length) : null
    return as === 'placed' && space.dims > 4 ? null : as
  })
  const ndNow = $derived.by(() => {
    if (!ndOrigin?.told || !ndMove) return -1
    const { item, o, told } = ndOrigin
    const at = ndMove === 'relation' ? sliceFor(item) : null
    const cut = item.shadow?.open && !item.shadow.normal ? item.shadow.cut : undefined
    return told.items.findIndex((i) => sectionOfOrigin(o, space.axes, i.p).every(({ k, v }) => Math.abs(v - (at ? (at[k] ?? 0) : (cut ?? NaN))) < 1e-6 * (1 + Math.abs(v))))
  })
  const setItemHidden = (item: PlotItem, k: number, v: number) => (item.slice?.[coordName(k)] !== undefined ? setItemSlice(item, coordName(k), v) : setSlice(k, v))
  function setShadowState(item: PlotItem, state: ShadowState | undefined) {
    item.shadow = savedShadow(state)
    if (shadowId === item.id) shadowCard?.load(item.shadow)
  }
  function goOrigin(n: number) {
    if (!ndOrigin?.told || !ndMove) return
    const { item, o, told } = ndOrigin
    const to = sectionOfOrigin(o, space.axes, told.items[n].p)
    if (ndMove === 'relation') {
      ndBefore ??= { slices: to.map(({ k }) => ({ k, v: sliceFor(item)[k] ?? 0 })) }
      for (const { k, v } of to) setItemHidden(item, k, v)
      return
    }
    ndBefore ??= { slices: [], shadow: { state: item.shadow, open: shadowId } }
    setShadowState(item, { open: true, cut: to[0].v })
    if (multiCardId !== null) closeMultiCard()
    openShadow(item)
  }
  function backOrigin() {
    if (!ndOrigin || !ndBefore) return
    const { item } = ndOrigin
    for (const { k, v } of ndBefore.slices) setItemHidden(item, k, v)
    if (ndBefore.shadow) {
      setShadowState(item, ndBefore.shadow.state)
      openShadow(items.find((it) => it.id === ndBefore?.shadow?.open) ?? null)
    }
    ndBefore = null
  }
  /** 見方だけが変わった: 断面の図は置き直すだけ、点の座標で決まる図は写し直しを頼む */
  function redrawWorld() {
    // 押した点の場所は、前の見方のもの
    if (ndOrigin) clearPick()
    // 画面に固定した形の範囲は、世界を回すたびに切り口が変わるので、断面の図も計算し直す
    for (const it of items) if (!it.visible || !viewerFor(it.id)?.hasPlot(it.id) || regionFixed || !placeSection(it)) schedule(it, 0)
    turnShells()
  }
  function changeNdView(change: Partial<NdView>) {
    if (!ndView) return
    if (('turn' in change || 'eye' in change) && poses.note(ndView) && compare?.with === 'before') compareBefore()
    const next = { ...ndView, ...change }
    if (!next.turn || Object.keys(next.turn).length === 0) delete next.turn
    if (!next.eye || Object.keys(next.eye).length === 0) delete next.eye
    if (!next.range) delete next.range
    if (next.second === undefined) delete next.second
    if (!next.mix) delete next.mix
    ndView = next
    redrawWorld()
  }
  /** 世界全体を回す（度）。全部の行・軸・格子・外枠が一緒に回る。行の回転角は変えない */
  const setWorldTurn = (turn: Record<string, number>) => changeNdView({ turn: Object.fromEntries(Object.entries(turn).filter(([, a]) => a !== 0)) })
  /** 奥行きの向き（見えない座標の 1 次結合。ndMix.ts）。選ぶと透視にし、もとに戻すと、選ぶ前の見方（隠れた座標を落とすだけなら、それ）に戻す */
  function changeDepthMix(mix: DepthMix | undefined) {
    if (!ndView) return
    if (!mix) return changeNdView({ mix: undefined, ...(ndView.mix?.from === 'keep' ? { look: 'keep' as const } : {}) })
    setMeasuring(false)
    const from = ndView.mix ? ndView.mix.from : ndView.look === 'keep' ? ('keep' as const) : undefined
    changeNdView({ mix: { at: { ...mix.at }, ...(from ? { from } : {}) }, look: 'lens' })
  }
  /** 軸が多いとき（manyAxes.ts）の項目を変える。画面の軸・色・影は、図を作り直す */
  function changeMany(change: Partial<ManyAxes>) {
    if (!ndView) return
    const many = Object.fromEntries(Object.entries({ ...ndView.many, ...change }).filter(([, v]) => v !== undefined))
    ndView = enter(ndView.n, { ...ndView, many })
    if ('axes' in change || 'color' in change || 'quadric' in change) replotAll(0)
    else if ('depth' in change) redrawWorld()
  }
  /** 式の空間より先の座標の断面の値 */
  function setSliceAt(k: number, v: number) {
    if (k < space.dims) return setSlice(k, v)
    const at: Record<string, number> = { ...ndView?.many?.at, [k]: v }
    if (v === 0) delete at[k]
    changeMany({ at: Object.keys(at).length > 0 ? at : undefined })
    paramsChanged([coordName(k)])
  }
  /** 見ている全部の軸を、画面の中で同じ長さにする */
  function equalizeAxes() {
    if (!ndView || !ndLens) return
    if (isMany(ndView)) return setWorldTurn(equalTurn(space, ndView))
    const size = ndLens.world.length
    const angles = givensAngles(equalAxes(observedAxes(space, ndView.n, ndView.depth), size))
    setWorldTurn(Object.fromEntries(pairs(size).map(([i, j], k) => [`${i}.${j}`, (angles[k] * 180) / Math.PI])))
  }
  /** 向きを探すための、描いてある図の点（見ている座標の並び） */
  const ndSamples = () => worldPoints(items.filter((it) => it.visible && !it.error && viewerFor(it.id)?.hasPlot(it.id)).map((it) => ({ base: poiBase.get(it.id), section: ndSections.get(it.id) })), observedAxes(space, ndView!.n, ndView!.depth), requestSlicePane)
  /** 複素数の行の札を、本体と同じ向きで描くための、本体の見方（4 次元以上で見ていなければ無し） */
  function complexBodyOf(item: PlotItem) {
    if (!ndLens || !ndView) return undefined
    return bodyView(space, ndView, { size: ndLens.world.length, distance: ndLens.distance, second: ndLens.second, ranges: ndRanges, row: rotationIn(groupIdOf(item)), fixed: ndView.range === 'screen' })
  }
  // ---- 2D 表示 ----

  function setFlat(on: boolean) {
    // 切り替え前の計算結果を新しい表示に載せない。進行中の式は終了後に最新の条件で描く。
    for (const id of running) latest.set(id, (latest.get(id) ?? 0) + 1)
    reusable.clear()
    upgrading.clear()
    upgradeMissed.clear()
    // 計算する範囲は、2D に入るたびに画面から決め直す（viewer.setFlat の視点のリセットが onViewRect を呼ぶ。VW2）
    flatCompute.reset()
    computedRect = null
    viewMoving = false
    viewRect = null
    shownRect = null
    savedView = undefined
    // 選びと注目する点は、2D と 3D で求め方が違うので消す（2D は選んだ行だけ・3D は描き直しの頼みで全部の行）
    clearPick()
    viewer?.clearPoi()
    flat = on
    if (!on) stopFlatPlay()
    // ためた格子（SL5）は 2D だけ
    if (!on) {
      for (const id of [...volumes.keys()]) dropVolume(id)
      meshPaint.clear()
      volumeHold.clear()
      for (const id of [...flowStacks.keys()]) dropFlowStack(id)
      flowExact.clear()
    }
    viewer?.clearRotationTrails()
    // 2D の箱は断面の平面に合わせて巡回させたもの（SL2）。setFlat の視点のリセットがこの箱を使う
    // 切り替え先の遠近感と箱で、目盛りの作成と視点のリセットを一度で済ませる。
    viewer?.setPerspective(on || measured ? 0 : perspective / 100)
    syncViewerFlatPos()
    viewer?.setFlat(on, viewerDomain())
    viewer?.setCut(cutRequest())
    replotAll(0)
    // 複素積分の図（文書 6 の Z4）は 2D 表示だけで描くので、図を出している式は作り直す（3D では説明だけ、2D に戻れば描く）
    for (const it of items) {
      const v = integralItem(it)
      if (v && (v.auxComplex || v.auxError?.includes('2D 表示で描きます'))) updateIntegral(it, 0)
    }
  }

  // ---- 2D の断面の平面と位置（文書 10 の SL2。2.4・2.5・D5・D7・D14）----
  // 平面（xy・yz・zx）は、依頼を作るときに軸と設定の箱を巡回させるだけ（flatRequest）。位置は切り口のときだけ計算エンジンに渡す。
  // 速い道: 位置が変わるたびに Viewer の uPos を変える（画素ごとに描いている式は、それだけで新しい位置の絵）。
  // 計算担当に頼むのは、縦の座標を使う（usesVertical）式のうち、画素ごとに描けていない式だけ。止まったら全部を頼み直す（裏のメッシュ・説明）

  /** 2D で値の塗り（3 変数の関数など。SL3）を出している式があるか。あれば投影でも位置のスライダーを出す（2.4） */
  const paintShown = $derived(flat && items.some((it) => it.visible && it.valuePaint !== undefined))

  /** 断面の ▶（往復）を再生中か・進む向き・速さ（速さは保存しない） */
  let playingFlat = $state(false)
  let flatDir: 1 | -1 = 1
  let flatSpeed = $state(1)
  /**
   * 再生中の位置（今の平面の）。再生中は space に書かない（毎コマ保存の写しを作らない。6 章の 15）。止めたときに space に入れる
   * （共有リンクには止めたときの位置が入る）
   */
  let flatLive = $state<number | null>(null)
  /** 位置を動かしている間に頼まなかった、画素ごとに描いている式（止まったら頼み直す） */
  const flatPosStale = new Set<number>()
  /** 位置を変えた回数（確かめる用。?framestats の __view2d） */
  let flatPosChanges = 0

  /** Viewer の画素ごとの層の位置: 切り口なら今の位置（投影は 0）、値の塗りの層は 2D ならいつも今の位置（SL4） */
  function syncViewerFlatPos() {
    viewer?.setFlatPos(flatRequest().pos, flat ? currentFlatPos() : 0)
    viewer?.setInsetPlane(planeOf(space), currentFlatPos(), insetPolygon(currentFlatPos()))
    syncSurfaceAt(currentFlatPos())
    viewer?.setSliceVolumePlane(planeOf(space))
    syncTiltOutline(currentFlatPos())
    viewer?.setFlatTilt(tiltFrames())
  }

  /** 今の平面の位置（再生中は再生の位置） */
  function currentFlatPos(): number {
    if (flatLive !== null) return flatLive
    // 座標面（SL12）: 固定した座標の位置
    if (surfaceSys()) {
      const st = coordStateOf(space)
      return st.pos[st.plane]
    }
    return positionOf(space)
  }
  /** 平面ごとの位置（再生中の位置を入れたもの） */
  function flatState(): { flatPlane: FlatPlane; flatPos: [number, number, number] } {
    const plane = planeOf(space)
    const pos = positionsOf(space)
    if (flatLive !== null) pos[plane] = flatLive
    return { flatPlane: plane, flatPos: pos }
  }

  /** 今の平面（座標面なら固定した座標）の位置を space に入れる */
  function storeFlatPos(c: number) {
    const sys = surfaceSys()
    if (sys) {
      const st = coordStateOf(space)
      st.pos[st.plane] = c
      space.flatCoordState = withCoordState(space, sys.id, st)
      return
    }
    const pos = positionsOf(space)
    pos[planeOf(space)] = c
    space.flatPos = pos
  }

  // ---- 座標系の座標面で切る（文書 10 の SL12。2.8・D20〜D25）----
  // 2D の切り口の「平面 = 位置」の代わりに「座標系の座標 = c」の面で切る。画面の横・奥・縦には座標系の座標を置き（flatCoord.ts）、
  // 計算エンジンには写像・名前・並びを添えて頼む（req.surface）。関係の行と 3 変数の関数は、元の座標に写像を代入した式を平面の上に描き、
  // 画素ごとの描き方の GLSL は座標系・並び・式だけで決まる（位置 c は uPos、回転・断面の値は 1 次式）。媒介変数表示などは描かない（説明に出す）

  /** 座標面で切っている座標系（2D の切り口で、選んだ座標系があるとき）。無ければ null（平面で切る） */
  function surfaceSys(): CoordSystem | null {
    if (!flat || !flatSlice || space.flatCoord === undefined) return null
    return coordSystems.find((c) => c.id === space.flatCoord) ?? null
  }
  /** テンプレート用: 座標面の座標系・状態・画面に置いた座標の名前（横, 奥, 縦）・座標の名前（座標系の順） */
  const surfaceView = $derived.by(() => {
    if (!flat || !flatSlice || space.flatCoord === undefined) return null
    const sys = coordSystems.find((c) => c.id === space.flatCoord)
    if (!sys) return null
    const st = coordStateOf(space)
    const names = (sys.names ?? ['x', 'y', 'z']).map((n, k) => prettyCoordName(engineName(n) ?? 'xyz'[k])) as [string, string, string]
    const order = surfaceOrder(st.plane, st.swap[st.plane])
    return { sys, st, names, placed: order.map((k) => names[k]) as [string, string, string] }
  })

  /** 表示中のどの式も固定した座標によらない（座標面が位置によらない 1 枚の曲面。スライダーの横に「この曲面は a によりません」） */
  let surfaceNoVertical = $state(false)
  function syncSurfaceNote() {
    const shown = items.filter((it) => it.visible && !it.param && !it.error)
    surfaceNoVertical = !!surfaceSys() && shown.length > 0 && !shown.some((it) => usesVertical.has(it.id))
  }

  /** 座標面の座標系の、座標ごとの範囲（数。表示範囲に合わせる座標は 3D の設定の箱に合わせる。計算できない欄は前の値か 0〜1） */
  let surfaceRangeMemo: { key: string; ranges: [number, number][] } | null = null
  function surfaceRanges(sys: CoordSystem): [number, number][] {
    const box: [number, number][] = [[domain.xmin, domain.xmax], [domain.ymin, domain.ymax], [domain.zmin, domain.zmax]]
    const rs = effectiveRanges(sys, box)
    const key = JSON.stringify([sys.id, rs])
    if (surfaceRangeMemo?.key === key) return surfaceRangeMemo.ranges
    let waiting = false
    const params = currentParams()
    const ranges = rs.map(([a, b], k): [number, number] => {
      const lo = evalValue(a, params, surfaceRangeReady)
      const hi = evalValue(b, params, surfaceRangeReady)
      if (lo === null || hi === null) waiting = true
      if (lo && 'value' in lo && hi && 'value' in hi && lo.value < hi.value) return [lo.value, hi.value]
      return surfaceRangeMemo?.ranges[k] ?? [0, 1]
    })
    if (!waiting) surfaceRangeMemo = { key, ranges }
    return ranges
  }
  /** 範囲の式の計算の準備ができた（WASM の読み込みの後）: 箱を置き直して頼み直す */
  function surfaceRangeReady() {
    if (!surfaceSys()) return
    viewer?.setDomain(viewerDomain(), true)
    // ゆがみの種類（極・継ぎ目の印）も頼み直す: 準備の前に頼んだものは、作る範囲が仮の 0〜1 だった（球の上の地図を最初に開くと、
    // 南極 θ = π の極の印と φ の継ぎ目が出なかった）
    refreshSurfaceShape()
    replotAll(0)
  }
  /** 計算する範囲 R（画素ごとの層・切る平面を置く長方形）: 座標面なら座標の範囲の箱に収める（重ならなければ箱） */
  function surfaceClip(r: Rect | null): Rect | null {
    if (!r || !surfaceSys()) return r
    return clipToDomain(r, viewerDomain())
  }
  /** 座標系の写像の組（計算エンジンの式。座標の名前の式） */
  function surfaceMapText(c: CoordSystem): string {
    return `(${c.map.map((m, k) => {
      const t = latexToText(m)
      if (t.trim() === '') throw new Error(`座標系「${c.name}」の ${'XYZ'[k]} の式が空です`)
      return t
    }).join(', ')})`
  }

  /** 座標面で切る座標系を選ぶ（null なら平面で切る。'new' なら曲面を書く型の座標系を作って選び、その設定を開く） */
  function setFlatCoord(id: number | null | 'new') {
    if (id === 'new') {
      const cid = createSurfaceCoord()
      setFlatCoord(cid)
      openCoord(cid)
      return
    }
    if ((space.flatCoord ?? null) === id) return
    stopFlatPlay()
    stopTiltPlay()
    clearPick()
    viewer?.clearPoi()
    space.flatCoord = id ?? undefined
    space.flatPlaneText = undefined
    planeError = ''
    if (id !== null && flat && flatSlice) {
      // 位置が座標の範囲の外なら、範囲の中ほどにする（初めて選んだときは全部の座標が中ほど）
      const sys = coordSystems.find((c) => c.id === id)
      if (sys) {
        const fresh = space.flatCoordState?.[String(id)] === undefined
        const st = coordStateOf(space, id)
        const rs = surfaceRanges(sys)
        for (const k of [0, 1, 2]) {
          const [a, b] = rs[k]
          if (fresh || !(st.pos[k] >= a && st.pos[k] <= b)) st.pos[k] = startPosition(rs[k])
        }
        space.flatCoordState = withCoordState(space, id, st)
      }
    }
    surfaceRearranged()
  }

  /** 固定する座標を k にする（座標面のとき。平面のボタン） */
  function setSurfacePlane(k: CoordPlane) {
    const id = space.flatCoord
    const st = coordStateOf(space)
    if (id === undefined || st.plane === k) return
    stopFlatPlay()
    clearPick()
    viewer?.clearPoi()
    st.plane = k
    space.flatCoordState = withCoordState(space, id, st)
    surfaceRearranged()
  }

  /** 横と奥を入れ替える（⇄。今の固定した座標の並びだけ） */
  function setFlatSwap() {
    const id = space.flatCoord
    if (id === undefined) return
    const st = coordStateOf(space)
    st.swap[st.plane] = !st.swap[st.plane]
    space.flatCoordState = withCoordState(space, id, st)
    clearPick()
    viewer?.clearPoi()
    surfaceRearranged()
  }

  /** 座標面の座標系・固定する座標・並びが変わった: 箱・計算する範囲を決め直し、全部を頼み直す */
  function surfaceRearranged(resetCamera = true) {
    flatCompute.reset()
    computedRect = null
    viewRect = null
    // 前の座標系・並びのゆがみ・曲面は使わない（届くまで、倍率 1・印なし・隅の図の面なし）
    if (surfaceShape && surfaceShapeKeyNow() !== surfaceShapeReqKey) {
      surfaceShape = null
      viewer?.setInsetSurface(null, 0, 1)
    }
    syncViewerFlatPos()
    viewer?.setDomain(viewerDomain(), resetCamera)
    if (!resetCamera) viewer?.tellView()
    refreshSurfaceShape()
    replotAll(0)
  }

  // ---- 曲がった断面のゆがみ（文書 10 の SL13・D21・D24・D25）----
  // 座標系・並び・範囲・パラメータが変わったときだけ、計算担当に c の 65 点のゆがみの種類と、隅の図の 17 枚の曲面を頼む（'surface'）。
  // 位置を動かしている間は頼まず、届いた点から: 長さで開く倍率（両隣の線形補間。Viewer.setFlatScale）・継ぎ目と極の印（setSurfaceMarks）・
  // ゆがみの 1 行（一番近い点）・隅の図の曲面（両隣の枚の補間。sliceInset）

  /** 届いたゆがみの種類と曲面（今の座標系・並び・範囲のもの。違えば null） */
  let surfaceShape = $state.raw<SurfaceShapeData | null>(null)
  /** 頼んだ（届いた）鍵と、頼みの数（確かめる用） */
  let surfaceShapeReqKey = ''
  let surfaceShapeRequests = 0
  /** ゆがみの 1 行（今の c） */
  let surfaceDistortion = $state('')

  /** 今の座標面の形の頼み（座標面でなければ null） */
  function surfaceShapeRequest() {
    const sys = surfaceSys()
    if (!sys) return null
    try {
      const st = coordStateOf(space)
      const order = surfaceOrder(st.plane, st.swap[st.plane])
      const d = surfaceDomain(surfaceRanges(sys), order)
      return {
        map: surfaceMapText(sys),
        names: coordNames(sys),
        order,
        ranges: [d.xmin, d.xmax, d.ymin, d.ymax, d.zmin, d.zmax] as [number, number, number, number, number, number],
        params: currentParams(),
        definitions: currentDefinitions({} as PlotItem),
        cs: surfaceNodes(d.zmin, d.zmax),
      }
    } catch {
      return null
    }
  }
  function surfaceShapeKeyNow(): string {
    const r = surfaceShapeRequest()
    return r ? surfaceShapeKey(r) : ''
  }

  /** 鍵が変わっていれば、ゆがみの種類と曲面を頼み直す */
  async function refreshSurfaceShape() {
    const req = surfaceShapeRequest()
    const key = req ? surfaceShapeKey(req) : ''
    if (key === surfaceShapeReqKey) return
    surfaceShapeReqKey = key
    if (!req) {
      surfaceShape = null
      viewer?.setInsetSurface(null, 0, 1)
      syncSurfaceAt(currentFlatPos())
      return
    }
    surfaceShapeRequests++
    const res = await requestSurfaceShape(req)
    if (surfaceShapeReqKey !== key) return
    const infos = res.ok ? readSurfaceInfo(res.info, req.cs) : null
    if (!res.ok || !infos) {
      surfaceShape = null
      viewer?.setInsetSurface(null, 0, 1)
    } else {
      surfaceShape = { cs: req.cs, infos, layers: res.layers, lo: req.ranges[4], hi: req.ranges[5] }
      viewer?.setInsetSurface(res.layers, req.ranges[4], req.ranges[5])
    }
    viewer?.setInsetPlane(planeOf(space), currentFlatPos(), insetPolygon(currentFlatPos()))
    const before = viewer?.flatScaleNow().join(',')
    syncSurfaceAt(currentFlatPos())
    // 長さで開いた図に初めて切り替わった: 開いた長方形に視点を合わせ直す（保存した画面があれば、その座標の範囲の中心・高さ）
    if (viewer && before !== viewer.flatScaleNow().join(',') && before === '1,1') {
      const sv = savedView
      if (sv) viewer.setFlatView(sv, true)
      else refitUnrolled()
    }
  }

  /** 長さで開くか（座標面の状態。既定は入）と、今の座標面が開けるか */
  const unrollOn = () => coordStateOf(space).unroll !== false
  const surfaceUnrollable = $derived(!!surfaceView && unrollable(surfaceShape))

  /** 今の c の長さで開く倍率（開かないなら null） */
  function unrollNow(c: number): [number, number] | null {
    if (!surfaceSys() || !surfaceShape || !unrollOn() || !unrollable(surfaceShape)) return null
    return unrollScale(surfaceShape, c)
  }

  /** 位置 c のゆがみを画面に: 長さで開く倍率・継ぎ目と極の印・ゆがみの 1 行（毎コマ呼んでよい。頼まない） */
  function syncSurfaceAt(c: number) {
    const sys = surfaceSys()
    const info = sys && surfaceShape ? infoAt(surfaceShape, c) : null
    const s = unrollNow(c)
    // 球座標の θ を奥に置いた地図は、上下を反転して北極 θ = 0 を上に（flatCoord.ts の surfaceFlip）
    const st = coordStateOf(space)
    const flip = !!sys && surfaceFlip(sys, surfaceOrder(st.plane, st.swap[st.plane]))
    viewer?.setFlatScale(s ? s[0] : 1, s ? s[1] : 1, flip)
    viewer?.setSurfaceMarks(surfaceMarks(info))
    const fixed = surfaceView ? surfaceView.names[surfaceView.st.plane] : ''
    const text = sys ? distortionText(info, !!s, fixed) : ''
    if (text !== surfaceDistortion) surfaceDistortion = text
  }

  /** 開いた図・開かない図に切り替えた: 視点を新しい長方形に合わせ直し、計算する範囲を決め直す */
  function refitUnrolled() {
    flatCompute.reset()
    computedRect = null
    viewRect = null
    viewer?.setDomain(viewerDomain(), true)
  }

  /** 「長さで開く」の入・切（座標系ごとに保存） */
  function toggleUnroll() {
    const id = space.flatCoord
    if (id === undefined) return
    const st = coordStateOf(space)
    if (st.unroll === false) delete st.unroll
    else st.unroll = false
    space.flatCoordState = withCoordState(space, id, st)
    syncSurfaceAt(currentFlatPos())
    refitUnrolled()
  }

  // パラメータ・定義・箱が変わったら頼み直す（鍵が同じなら何もしない）
  // （位置を動かしても surfaceView は作り直されるので、鍵は位置を除いた文字にする）
  const surfaceShapeDeps = $derived(
    surfaceView ? JSON.stringify([surfaceView.sys.id, surfaceView.sys.map, surfaceView.sys.names, surfaceView.sys.ranges, surfaceView.sys.follow, surfaceView.st.plane, surfaceView.st.swap[surfaceView.st.plane]]) : '',
  )
  const surfaceParamDeps = $derived(items.map((it) => (it.param ? `${it.param.name}=${it.param.re}` : '')).join(','))
  $effect(() => {
    void [surfaceShapeDeps, surfaceParamDeps, domain]
    untrack(() => refreshSurfaceShape())
  })

  /** 「曲面を書く…」: トーラスの型（名前 a, u, v。a を固定する座標）の自作の座標系を作る（D25） */
  function createSurfaceCoord(): number {
    const used = new Set(coordSystems.map((c) => c.name))
    let name = '曲面'
    for (let k = 2; used.has(name); k++) name = `曲面 ${k}`
    const c: CoordSystem = {
      id: nextCoordId++,
      name,
      preset: 'custom',
      map: ['(2+a\\cos v)\\cos u', '(2+a\\cos v)\\sin u', 'a\\sin v'],
      names: ['a', 'u', 'v'],
      ranges: [['0.2', '1.5'], ['0', '2\\pi'], ['0', '2\\pi']],
      follow: [false, false, false],
      grid: { on: false, faces: 4 },
      morph: 1,
    }
    coordSystems.push(c)
    return c.id
  }

  /** 断面の位置を c にする（スライダー・数の欄・再生・⟲） */
  function setFlatPos(c: number, fromPlay = false) {
    if (!Number.isFinite(c)) return
    if (fromPlay) flatLive = c
    else {
      // 手で動かしたら、再生はその値から続ける
      if (playingFlat) flatLive = c
      else storeFlatPos(c)
    }
    // 面の式の欄（SL10）: 書いた式は、位置・傾きを動かしたら今の面の式（灰色）に変わる
    if (!fromPlay && space.flatPlaneText !== undefined) space.flatPlaneText = undefined
    if (!flat) return
    flatPosChanges++
    // 隅の小さな図の面（SL7）: 同じコマで動かす（面の行列だけ）。斜めの断面なら箱を切った多角形（SL10）。座標面なら曲面（SL13）
    viewer?.setInsetPlane(planeOf(space), c, insetPolygon(c))
    syncTiltOutline(c)
    // 座標面のゆがみ（SL13）: 長さで開く倍率・継ぎ目と極の印・ゆがみの 1 行を、同じコマで（頼まない）
    syncSurfaceAt(c)
    // 投影: 位置で変わるのは値の塗り（3 変数の関数など。SL3）だけ。画素ごとの層の uPos は 0 のまま（値の塗りの層は位置。SL4）
    viewer?.setFlatPos(flatSlice ? c : 0, c)
    // 選んだ行の注目する点と札は、位置が変わったら隠す（PI6）
    hideSlicePoi()
    const coarse = isCoarse()
    for (const it of items) {
      if (!usesVertical.has(it.id) || (!flatSlice && !it.valuePaint)) continue
      // 画素ごとに描けている式は、動かしている間は頼まない（道 1）
      if (coarse && viewerFor(it.id)?.gpuShown(it.id)) {
        flatPosStale.add(it.id)
        continue
      }
      // ためた格子がある式は、格子の層を出し（メッシュの塗りは前の位置のもの）、動かしている間は頼まない（道 3。SL5 の 4）
      syncVolume(it)
      if (coarse && volumeUsable(it)) {
        flatPosStale.add(it.id)
        continue
      }
      // 流れの絵の断面の積み重ねがある式も同じ（SL9。積み重ねから切って塗る）。ただし矢印も描くベクトル場（FTLE と矢印・LIC と矢印）は
      // 矢印が位置で変わる（SL8）ので、今までどおり粗く頼む（画像は積み重ねの層の下に隠れたまま。止まったら正確な 1 枚）
      syncFlowStack(it)
      if (coarse && flowStackUsable(it) && !flowStackArrows(it)) {
        flatPosStale.add(it.id)
        continue
      }
      flatPosStale.delete(it.id)
      schedule(it, 0, true)
    }
    // 動かしていない（数の欄・⟲）: すぐ頼む（描き直す行なら、届いたときに）
    if (!coarse) resumeSlicePoi()
  }

  /** 断面の平面を切り替える: 位置は平面ごと。カメラを設定の箱の（新しい横・奥の）長方形に合わせ直し、全部を頼み直す */
  function setFlatPlane(p: FlatPlane) {
    // 座標面（SL12）: 固定する座標を替える
    if (surfaceSys()) return setSurfacePlane(p)
    if (planeOf(space) === p) return
    stopFlatPlay()
    // 選んだ点・注目する点は平面の座標なので消す
    clearPick()
    viewer?.clearPoi()
    space.flatPlane = p
    space.flatPos = positionsOf(space)
    // 傾きは新しい平面の縦から測る（SL10）ので、書いた面の式は合わなくなる
    space.flatPlaneText = undefined
    planeError = ''
    flatCompute.reset()
    computedRect = null
    viewRect = null
    syncViewerFlatPos()
    viewer?.setDomain(viewerDomain(), true)
    replotAll(0)
  }

  /** 投影・切り口を切り替える（投影は位置によらない） */
  function setFlatSlice(on: boolean) {
    if (flatSlice === on) return
    flatSlice = on
    if (!on) stopFlatPlay()
    syncViewerFlatPos()
    replotAll(0)
  }

  function toggleFlatPlay() {
    if (playingFlat) return stopFlatPlay()
    flatLive = currentFlatPos()
    playingFlat = true
    animationChanged()
  }

  /** 断面の再生を止める（位置を space に入れる）。止まったら、細かく計算し直す */
  function stopFlatPlay() {
    if (!playingFlat && flatLive === null) return
    if (flatLive !== null) {
      storeFlatPos(flatLive)
      flatLive = null
    }
    playingFlat = false
    animationChanged()
  }

  /** 再生の 1 コマ（playFrame から）: 往復で進める（D14） */
  function flatPlayFrame(dt: number) {
    const [min, max] = flatRange()
    if (!(min < max)) return
    const r = bounceStep(currentFlatPos(), flatDir, min, max, playStep(min, max, dt, flatSpeed))
    flatDir = r.dir
    setFlatPos(r.pos, true)
  }

  // ---- 斜めの断面（文書 10 の SL10・D8・D17）----
  // 面の法線を、今の平面の縦の軸から φ の向きに θ だけ倒す。依頼の回転に傾きの回転を掛ける（計算エンジンから見るとただの回転。flatTilt.ts）。
  // 画素ごとに描けている式（道 1）は、1 次式を画面で直すだけ（Viewer.setFlatTilt。GLSL も依頼も無し）。ほかの式は位置と同じく粗く頼み、
  // 止まったら細かく（ためた格子（SL5）・断面の積み重ね（SL9）は鍵に回転が入っているので、傾けると作り直す）。
  // 位置 c は傾き 0 のときの縦の座標の値と同じ物差し（面は n·(q̂ − B) = c − B縦。B は設定の箱の中心）

  /** 面の傾きの ▶（θ を 0° → 90° → 0° で往復）を再生中か・向き */
  let playingTilt = $state(false)
  let tiltDir: 1 | -1 = 1
  /** 再生中の傾き（space に書かない。止めたときに入れる。flatLive と同じ） */
  let tiltLive = $state<[number, number] | null>(null)
  /** 面の式の欄の誤り（欄の下に出す） */
  let planeError = $state('')
  /** 傾きを変えた回数・式ごとの傾けた依頼の数（確かめる用。?framestats の __view2d） */
  let flatTiltChanges = 0
  const tiltRequests = new Map<number, number>()
  /** 式ごとの、傾きを掛ける前の依頼の空間（隅の図の粗い形は傾けない） */
  const untiltedSpace = new Map<number, PlotRequest['space']>()

  /** 今の傾き（再生中は再生の傾き） */
  function currentTilt(): [number, number] {
    return tiltLive ?? tiltOf(space)
  }
  const flatTiltView = $derived<[number, number]>(tiltLive ?? tiltOf(space))
  /** 斜めの断面か（2D の切り口で θ ≠ 0） */
  function tiltActive(): boolean {
    // 座標面で切っている間は傾けない（D20）
    return flat && flatSlice && isTilted(currentTilt()) && !surfaceSys()
  }

  // ---- 複素数の行（行の「ℂ」。lib/complexRow.ts）----
  //
  // 図は今までの複素数の色分け（complexZ・complexMode・lift）。ここは入口と、押した点・断面の線の印、札（ComplexCard）への橋渡しだけ

  // ---- 多変数関数の定義の行の見方（文書 44 の CN11。lib/multiRow.ts・MultiStrip.svelte） ----

  /** テンソルを決める行 T=u⊗v⊗w・T_{ijk}=… の名前 → 行（いちばん上） */
  const tensorOwners = $derived.by(() => {
    const out = new Map<string, number>()
    for (const it of items) {
      const head = isAux(it) || it.param ? null : tensorHead(engineTextOf(it.latex, it.view) ?? '')
      if (head && !out.has(head.name)) out.set(head.name, it.id)
    }
    return out
  })
  /** 見方の帯を出せる定義の行の読み方。ほかの行で決めたテンソルに矢印を渡した等式 T(u,v,w)=… は、関数の定義ではないので null */
  function multiOf(item: PlotItem): MultiSource | null {
    const s = multiSourceOf(item.latex)
    const owner = s ? tensorOwners.get(s.name) : undefined
    return owner === undefined || owner === item.id ? s : null
  }

  /** 見方を付けて描く定義の行なら、その読み方。同じ名前の定義が上にある行（方程式として読む）は null */
  function multiShown(item: PlotItem): MultiSource | null {
    if (!item.multiRow || item.param || item.boolean || isAux(item) || declared.images.has(item.id) || shadowedDefs[item.id] || (item.multiRow.view !== 'path' && spanned.uses.has(item.id))) return null
    const s = multiOf(item)
    return s && multiPlot(s, item.multiRow, () => 1) !== null ? s : null
  }
  const multiLevelCache = new Map<number, { key: string; levels: { c: number; lo: number; hi: number }[] }>()
  let multiReady = $state(0)
  /** 成分ごとの、等値面の初めの値とスライダーの範囲（箱の中の点の値から）。式を書き換えたときだけ決め直す（拡大・スライダーで値が跳ばない） */
  function multiLevels(item: PlotItem, s: MultiSource): { c: number; lo: number; hi: number }[] {
    void multiReady
    if (s.args.length < 3) return []
    const old = multiLevelCache.get(item.id)
    if (old?.key === s.def) return old.levels
    const at = s.args.slice(3).map((_, k) => item.multiRow?.at[k] ?? 1)
    const [params, defs] = [currentParams(), `${currentDefinitions(item, false)}\n${s.def}`]
    const box = [[domain.xmin, domain.xmax], [domain.ymin, domain.ymax], [domain.zmin, domain.zmax]] as const
    const points = samplePoints(box)
    const levels: { c: number; lo: number; hi: number }[] = []
    // 組を値にする関数では、最後に大きさ |F|
    for (let part = 0; part < s.outs + (s.outs > 1 ? 1 : 0); part++) {
      const size = s.outs > 1 && part === s.outs
      const pick = s.outs === 1 || size ? '' : `\\cdot\\left(${Array.from({ length: s.outs }, (_, k) => (k === part ? 1 : 0)).join(',')}\\right)`
      const values: number[] = []
      for (const p of points) {
        const value = `${s.latexName}\\left(${[...p, ...at].join(',')}\\right)${pick}`
        const got = evalValue(size ? `\\left|${value}\\right|` : value, params, () => { multiReady++; schedule(item, 0) }, defs)
        // 計算エンジンの準備待ち
        if (got === null) return []
        if ('value' in got) values.push(got.value)
      }
      levels.push(levelsFrom(values) ?? { c: 1, lo: -10, hi: 10 })
    }
    multiLevelCache.set(item.id, { key: s.def, levels })
    return levels
  }
  const multiPaintCache = new Map<number, { key: string; range: [number, number] | undefined }>()
  /** 4 変数以上の関数の値の色の範囲（透かし・切り欠き・粒・3 断面・霧）。残りの引数のスライダーの範囲の全部から決め、断面を替えても同じ色が同じ値になるようにする */
  function multiPaint(item: PlotItem, s: MultiSource): [number, number] | undefined {
    const size = s.outs > 1 && !!item.multiRow?.norm
    if (s.args.length < 4 || (s.outs > 1 && !size) || !['shells', 'cut', 'grains', 'fog', 'slices'].includes(item.multiRow?.view ?? '')) return undefined
    const old = multiPaintCache.get(item.id)
    if (old?.key === s.def + size) return old.range
    const [params, defs] = [currentParams(), `${currentDefinitions(item, false)}\n${s.def}`]
    const points = paintPoints([[domain.xmin, domain.xmax], [domain.ymin, domain.ymax], [domain.zmin, domain.zmax]])
    const values: number[] = []
    // 残りの引数は 3 通り（どれも同じ割合の所に。2 つ以上あっても点は増やさない）
    for (const cut of [0, 0.5, 1]) {
      const at = s.args.slice(3).map((_, k) => domain.zmin + (domain.zmax - domain.zmin) * (k % 2 ? 1 - cut : cut))
      for (const p of points) {
        const value = `${s.latexName}\\left(${[...p, ...at].join(',')}\\right)`
        const got = evalValue(size ? `\\left|${value}\\right|` : value, params, () => schedule(item, 0), defs)
        if (got === null) return undefined
        if ('value' in got) values.push(got.value)
      }
    }
    const range = paintFrom(values) ?? undefined
    multiPaintCache.set(item.id, { key: s.def + size, range })
    return range
  }
  function setMulti(item: PlotItem, choice: MultiChoice | null) {
    const s = multiOf(item)
    if (!s) return
    const row = (item.multiRow ??= newMultiRow(s))
    row.view = choice?.view ?? 'off'
    row.norm = undefined
    if (choice) row.part = choice.part
    const look = VOLUME_LOOKS.find((l) => l === row.view)
    if (look) item.volumeLook = look
    showSlices(item, look === 'slices')
    schedule(item, 0)
  }
  function multiViewOf(item: PlotItem) {
    const s = item.param || item.boolean ? null : multiOf(item)
    if (!s || declared.images.has(item.id) || (s.args.length > 1 && spanned.uses.has(item.id))) return undefined
    const change = (list: 'c' | 'at', k: number, v: number) => {
      const row = (item.multiRow ??= newMultiRow(s))
      while (row[list].length < k) (row[list] as (number | null)[]).push(list === 'c' ? null : 1)
      row[list][k] = v
      schedule(item, 0)
    }
    return {
      levels: item.multiRow && item.multiRow.view !== 'off' ? multiLevels(item, s) : [],
      range: [domain.zmin, domain.zmax] as const,
      dims: space.dims,
      onChoose: (choice: MultiChoice | null) => setMulti(item, choice),
      onLevel: (part: number, v: number) => change('c', part, v),
      onAt: (k: number, v: number) => change('at', k, v),
      open: multiCardId === item.id,
      onOpen: () => {
        if (multiCardId === item.id) return closeMultiCard()
        multiCardId = item.id
        openShadow(null)
        markMulti(item, s)
      },
    }
  }

  /** 点の値の札（MultiCard）を開いている行 */
  let multiCardId = $state<number | null>(null)
  const multiCard = $derived.by(() => {
    const item = multiCardId === null ? undefined : items.find((it) => it.id === multiCardId)
    const source = item && item.visible && !item.param && !item.boolean ? multiOf(item) : null
    return item?.multiRow && source ? { item, source, row: item.multiRow } : null
  })
  function closeMultiCard() {
    multiCardId = null
    clearPick()
  }
  const multiDefs = (item: PlotItem, s: MultiSource) => `${currentDefinitions(item, false)}\n${s.def}`
  /** 式の値を順に（値の無い所は NaN）。計算の準備待ちなら null */
  function multiValues(item: PlotItem, s: MultiSource, asks: readonly string[], onReady = () => {}): number[] | null {
    void multiReady
    const [params, defs] = [currentParams(), multiDefs(item, s)]
    const out: number[] = []
    for (const ask of asks) {
      const got = evalValue(ask, params, () => { multiReady++; onReady() }, defs)
      if (got === null) return null
      out.push('value' in got ? got.value : NaN)
    }
    return out
  }
  /** 曲線の t の範囲（ほかの型では使わない） */
  function multiRange(item: PlotItem, s: MultiSource): [number, number] {
    const r = s.args.length === 1 ? rangesOf(item).t : undefined
    const b = r && evalBounds(r, currentParams(), () => multiReady++, currentDefinitions(item))
    return b && 'min' in b ? [b.min, b.max] : [0, 2 * Math.PI]
  }
  /** 押した点（まだなら初めの点） */
  function multiPoint(item: PlotItem, s: MultiSource): number[] {
    const [p, n] = [item.multiRow?.probe, Math.min(3, s.args.length)]
    if (p?.length === n) return [...p]
    return firstPoint(s, [[domain.xmin, domain.xmax], [domain.ymin, domain.ymax], [domain.zmin, domain.zmax]], multiRange(item, s))
  }
  const multiArgs = (item: PlotItem, s: MultiSource) => [...multiPoint(item, s), ...s.args.slice(3).map((_, k) => item.multiRow?.at[k] ?? 1)]
  /** 押した点の印と、全部の成分の値の札を、図に出す。軸を入れ替えた・回した画面では、場所が違うので出さない */
  function markMulti(item: PlotItem, s: MultiSource) {
    const drawn = multiPlot(s, item.multiRow, () => 1) !== null || (s.args.length <= 3 && s.outs === 3)
    const shown = !flat && item.visible && drawn && space.axes.every((a, k) => a === k) && rotationOf(item).rotation.every((a: number) => a === 0)
    const args = shown ? multiArgs(item, s) : []
    const got = shown ? multiValues(item, s, valueAsk(s, args), () => markMulti(item, s)) : null
    if (!shown || !got) return
    const at = s.args.length >= 3 || (s.args.length === 2 && item.multiRow?.view === 'off') ? [...args, 0] : item.multiRow?.norm ? [...args, Math.hypot(...got)] : got
    const p: [number, number, number] = [at[0], at[1], at[2]]
    if (!p.every(Number.isFinite)) return
    // 札（MultiCard）を開いている間は、値は札に出ているので印だけ
    viewer?.showPick(p, multiCardId === item.id ? '' : pointText(s, args, got), item.color, item.id, null)
    pickLabelFor = { id: item.id, key: pickKey(item, poiBase.get(item.id)), redo: () => markMulti(item, s) }
  }
  function setMultiPoint(item: PlotItem, s: MultiSource, p: number[]) {
    const row = (item.multiRow ??= newMultiRow(s))
    row.probe = p
    markMulti(item, s)
  }
  /** 多変数関数の定義の図を押した: 押した点での全部の成分の値を出す（「押したら値を出す」を切っていても） */
  function pickMulti(r: PickResult): boolean {
    const item = items.find((it) => it.id === r.id)
    const s = item && !flat ? multiShown(item) : null
    if (!item || !s || !viewer) return false
    if (!space.axes.every((a, k) => a === k) || rotationOf(item).rotation.some((a: number) => a !== 0)) return false
    const seq = ++pickSeq
    const tidy = (v: number) => Number(v.toPrecision(8))
    const run = () => {
      if (seq !== pickSeq || !viewer) return
      // 図の三角形・折れ線の上の点を、式の上の点に戻す
      const view = pickView(item, run)
      if (view === 'wait') return
      const got = view && pickOnto(view, [...r.point], 3 * viewer.pixelSizeAt(r.point), run)
      if (view && got === null) return
      const on = got && got !== 'none' ? got : null
      if (s.args.length >= 3 || item.multiRow?.norm) return setMultiPoint(item, s, (on?.point ?? r.point).slice(0, Math.min(3, s.args.length)).map(tidy))
      const vars = (s.args.length === 1 ? ['t'] : ['u', 'v']).map((n) => on?.vars.find(([m]) => m === n)?.[1])
      if (vars.every((v) => v !== undefined)) setMultiPoint(item, s, vars.map((v) => tidy(v!)))
    }
    run()
    return true
  }
  function setMultiNorm(item: PlotItem, s: MultiSource, view: MultiView | null) {
    const first = newMultiRow(s)
    const row = (item.multiRow ??= first)
    row.norm = view ? true : undefined
    row.view = view ?? first.view
    row.part = first.part
    const look = VOLUME_LOOKS.find((l) => l === row.view)
    if (look) item.volumeLook = look
    showSlices(item, false)
    schedule(item, 0)
    markMulti(item, s)
  }
  /** 式の計算の答え（ヤコビ行列の成分の式。exactClient.ts）。行の厳密値と別の番号で頼む */
  let multiJob = 0
  function multiSymbolic(item: PlotItem, s: MultiSource, asks: readonly string[]): Promise<(string | null)[]> {
    const params = currentParams()
    const names = Object.keys(params)
    const job = { defs: multiDefs(item, s), names, values: names.flatMap((n) => [params[n].re, params[n].im]), written: writtenSliders() }
    return Promise.all(asks.map(async (source) => {
      // 混んでいる計算機では、計算エンジンを読み込むだけで打ち切りの時間を過ぎることがある。もう 2 度まで頼む（空白は、覚えてある答えを使わないため）
      for (let k = 0; k < 3; k++) {
        const got = await requestExact(-1_000_000 - multiJob++, { source: source + ' '.repeat(k), ...job })
        if (got?.kind === 'found') return got.latex
        if (got?.kind !== 'notFound' || got.reason !== '時間切れ') return null
      }
      return null
    }))
  }

  // ---- 定義域に描いた線の像（lib/lineImage.ts・lineImageSource.ts・LineImageCard.svelte） ----

  /** 「s ∈ ℂ」の行で複素数と決めた文字 */
  const complexNamed = $derived.by(() => {
    const rows = items.flatMap((it) => (!isAux(it) && /\\in\b/.test(it.latex) && /C/.test(it.latex) ? [it.latex] : []))
    return rows.length === 0 ? [] : [...'abcdghkmnpqrstuvxyz'].filter((a) => declaresComplex(rows, a))
  })
  /** 線を描ける写像の行なら、その読み方 */
  function lineMap(item: PlotItem): LineMap | null {
    if (item.param || item.boolean || isAux(item) || shadowedDefs[item.id]) return null
    return lineMapOf(item.latex, (letter) => complexNamed.includes(letter))
  }
  /** 札を開いている行（開いた札のあるサンプルを足したときは、後から足した行） */
  const lineCard = $derived.by(() => {
    const item = items.findLast((it) => it.lines?.open && it.visible)
    const map = item && lineMap(item)
    return item?.lines && map ? { item, map, lines: item.lines } : null
  })
  let lineReady = $state(0)
  function openLines(item: PlotItem | null) {
    for (const it of items) if (it.lines?.open && it !== item) it.lines = savedLines({ ...$state.snapshot(it.lines), open: undefined })
    if (!item) return
    if (multiCardId !== null) closeMultiCard()
    openShadow(null)
    item.lines = { strokes: item.lines?.strokes ?? [], open: true }
  }
  const setStrokes = (item: PlotItem, strokes: Stroke[]) => (item.lines = { ...item.lines, strokes })
  const lineDefs = (item: PlotItem, map: LineMap) => `${currentDefinitions(item, false)}${map.own ? `\n${map.own}` : ''}`
  /** 値の決まる物の全部。同じなら、像は計算し直さない（使わないスライダーは入れない） */
  function lineStamp(item: PlotItem, map: LineMap): string {
    const used = Object.entries(currentParams()).filter(([n]) => item.usedParams.includes(n) || item.params.includes(n))
    return JSON.stringify([lineReady, map.asks, lineDefs(item, map), used])
  }
  /** 点ごとの、全部の成分の値 */
  function lineValues(item: PlotItem, map: LineMap, points: LinePoint[]) {
    const [defs, params] = [lineDefs(item, map), currentParams()]
    const got: ([number, number] | null)[][] = []
    for (const source of map.asks) {
      const one = planeValues({ source, defs, params }, points, () => lineReady++)
      if (!one || 'error' in one) return one
      got.push(one.ok)
    }
    return joinValues(got)
  }
  /** 定義域の図の範囲: ℂ・(x, y) は見えている範囲、媒介変数 (u, v) は行の範囲 */
  function lineRect(item: PlotItem, map: LineMap): readonly [number, number, number, number] {
    if (map.complex || (map.args[0] === 'x' && map.args[1] === 'y')) return complexRect
    const ends = map.args.map((a, k) => {
      const r = rangesOf(item)[a] ?? rangesOf(item)[k === 0 ? 'u' : 'v']
      const b = r && evalBounds(r, currentParams(), () => lineReady++, currentDefinitions(item))
      return b && 'min' in b ? [b.min, b.max] : null
    })
    const [u, v] = [ends[0] ?? [complexRect[0], complexRect[1]], ends[1] ?? [complexRect[2], complexRect[3]]]
    return [u[0], u[1], v[0], v[1]]
  }

  // ---- 射影と断面の並べ見（文書 44 の CN9・CN10。lib/shadowSection.ts・ShadowCard.svelte） ----

  /** 並べ見の札が、断面の値を動かしている間 */
  let shadowMoving = false
  let shadowCard = $state.raw<ReturnType<typeof ShadowCard>>()
  /** 並べ見を開いている行 */
  let shadowId = $state<number | null>(null)
  /** 札を開く行（null なら閉じる）。開いた札は、行と一緒に保存する */
  function openShadow(item: PlotItem | null) {
    for (const it of items) if (it.shadow?.open && it !== item) keepShadow(it, { ...it.shadow, open: undefined })
    if (item) item.shadow = { ...item.shadow, open: true }
    shadowId = item?.id ?? null
  }
  const keepShadow = (item: PlotItem, state: ShadowState) => (item.shadow = savedShadow(state))
  /** その行の描く依頼が新しくなった回数（poiBase は状態でないので） */
  let shadowRev = $state(0)
  const shadowView = $derived.by(() => {
    void shadowRev
    const item = shadowId === null ? undefined : items.find((it) => it.id === shadowId)
    if (!item || !item.visible || item.error || space.dims < 4) return null
    const as = shownAs(item.kind, item.params.length)
    const base = poiBase.get(item.id)
    return as && base && base.space.dims === space.dims ? { item, base, placed: as === 'placed' } : null
  })
  /** 等式・不等式の、条件ごとの「左辺 − 右辺」の値（不等式は、成り立つ所が負）。読めない条件が 1 つでもあれば null */
  function shadowRelation(item: PlotItem, base: PlotRequest) {
    const parts = conditionsOf(base.source)?.map((c) => shadowCondition(item, base, c))
    if (!parts || !parts.every((c) => c !== null)) return null
    return { ready: parts.every((c) => c.ready), parts }
  }
  function shadowCondition(item: PlotItem, base: PlotRequest, r: Condition) {
    const flip = r.op === '>' || r.op === '≥'
    // (z, w, v) ∈ ℂ³ の宣言を使う行: 式はその文字の関数にして、実部と虚部を渡す（宣言の文は、文字の意味が重なるので外す）
    const letters = complexLetters(currentDefinitions(item), base.space.dims)
    const defs = letters ? currentDefinitions(item).split('\n').filter((l) => !complexLetters(l, base.space.dims)).join('\n') : currentDefinitions(item)
    // ほかの行で使っていない名前の関数にして、点を代入する
    const [name, inner] = [...'QHKJUVW'].filter((c) => !new RegExp(`(?<![A-Za-z])${c}(?![A-Za-z])`).test(`${defs}\n${base.source}`))
    if (!name || (letters && !inner)) return null
    // 5 つ目からの座標 w2, … は仮引数の名前にできないので、使っていない文字に替える
    const free = [...'abcdghjklmnpqrsuv'].filter((c) => !new RegExp(`(?<![A-Za-z])${c}(?![A-Za-z])`).test(`${defs}\n${base.source}`) && !(c in currentParams()))
    const args = Array.from({ length: base.space.dims }, (_, k) => (k < 4 ? coordName(k) : free[k - 4]))
    if (args.includes(undefined as unknown as string)) return null
    const gap = r.op === 'ℤ' ? `(${r.left})` : flip ? `(${r.right})-(${r.left})` : `(${r.left})-(${r.right})`
    const body = gap
      .replace(/(?<![A-Za-z_])w_?(\d+)(?!\w)/g, (all, k) => args[Number(k) + 2] ?? all)
      // 番号の座標 x_1, x_2, …（core/src/numbered.rs）
      .replace(/(?<![A-Za-z_])x_(\d+)(?!\w)/g, (all, k) => args[Number(k) - 1] ?? all)
    const def = letters
      ? `${inner}(${letters.join(',')})=${gap}\n${name}(${args.join(',')})=${inner}(${letters.map((_, k) => `${args[2 * k]}+${args[2 * k + 1]}*i`).join(',')})`
      : `${name}(${args.join(',')})=${body}`
    const params = currentParams()
    // 計算エンジン（画面のスレッド）の準備ができたら、作り直す
    void complexReady
    const trial = evalValue(`${name}\\left(${args.map((_, k) => 0.37 + 0.11 * k).join(',')}\\right)`, params, () => complexReady++, `${defs}\n${def}`)
    // この道では読めない式（番号で動く和など）
    if (trial && 'error' in trial && !trial.error.includes('有限')) return null
    // 3e-8 のような指数の形は式として読めないので、小数で書く。桁は落とさない
    const num = (t: number) => (/e-/.test(String(t)) ? `(${t.toFixed(Math.min(36, 17 - Math.floor(Math.log10(Math.abs(t))))).replace(/\.?0+$/, '')})` : `(${t})`)
    return {
      /** 左辺 − 右辺（> と ≥ は、右辺 − 左辺）と 0 の関係。ℤ は、左の式の値が整数 */
      op: r.op === '=' || r.op === 'ℤ' ? r.op : r.op === '<' || r.op === '>' ? ('<' as const) : ('≤' as const),
      ready: trial !== null,
      // 平面 p + s u + t v の上の値を、まとめて（隠れた座標が 2 つ以上のとき）
      plane: (p: readonly number[], u: readonly number[], v: readonly number[], at: Point[]): (number | null)[] | null => {
        const q = [...'QHKJUVW'].find((c) => c !== name && c !== inner && !new RegExp(`(?<![A-Za-z])${c}(?![A-Za-z])`).test(`${defs}\n${base.source}`))
        if (!q) return null
        const source = `${q}(x,y)=(${name}(${p.map((c, k) => `${num(c)}+${num(u[k])}*x+${num(v[k])}*y`).join(',')}),0)`
        const got = planeValues({ source, defs: `${defs}\n${def}`, params }, at, () => {})
        return got && 'ok' in got ? got.ok.map((w) => w && w[0]) : null
      },
    }
  }

  /** 最後に触った複素数の行 */
  let complexTouched = $state<number | null>(null)
  /** 計算エンジン（画面のスレッド）の準備ができた回数（できたら値を計算し直す） */
  let complexReady = $state(0)

  /** ℂ を押したまま、f(z) の形でなくなった行（書き換えの途中など）: 押す前の見た目で描く */
  function complexIdle(item: PlotItem): boolean {
    return !!item.complexZ && !!item.complexRow && complexSourceOf(item.latex) === null
  }
  const rowLift = (item: PlotItem) => (complexIdle(item) ? item.complexRow?.plain?.lift : item.lift)
  /** 高さ |f| を圧縮している行か */
  const squeezedHeight = (item: PlotItem) => !!item.complexRow?.compress && item.complexRow.view === 'height' && item.complexMode === 'abs'

  /** 札・点・線を出す行: 見えている複素数の行のうち、最後に触ったもの */
  const complexItem = $derived.by(() => {
    const on = items.filter((it) => it.visible && it.complexZ && it.complexRow && complexSourceOf(it.latex))
    return on.find((it) => it.id === complexTouched) ?? on[0] ?? null
  })
  /** 横が Re z・縦が Im z の画面か（軸を入れ替えた・回した・別の平面で切った画面では、点を置かない） */
  const complexPlain = $derived(
    flat ? pointsAddable && !tiltActive() : space.axes.every((a, k) => a === k) && !!complexItem && rotationOf(complexItem).rotation.every((a: number) => a === 0),
  )
  /** 見えている範囲 [x0, x1, y0, y1] */
  const complexRect = $derived.by((): [number, number, number, number] => {
    const r = flat ? shownRect : null
    return r ? [r.x0, r.x1, r.y0, r.y1] : [domain.xmin, domain.xmax, domain.ymin, domain.ymax]
  })
  const complexHalf = () => Math.min(complexRect[1] - complexRect[0], complexRect[3] - complexRect[2]) / 2

  /** 複素数の行の、点ごとの値（準備待ち・計算できない行は null） */
  function complexValuesOf(item: PlotItem, points: Point[]): (Point | null)[] | null {
    void complexReady
    const src = complexSourceOf(item.latex)
    const got = src && planeValues({ source: src.map, defs: currentDefinitions(item, false), params: currentParams() }, points, () => complexReady++)
    return got && 'ok' in got ? got.ok : null
  }

  /** 枝を続けた値・枝分かれの点・逆像を、計算エンジンに頼む（lib/complexBranch.ts） */
  function complexAsk(item: PlotItem): { key: string; ask: (args: string) => unknown } | null {
    const src = complexSourceOf(item.latex)
    if (!src) return null
    const view = { source: src.map, defs: currentDefinitions(item, false), params: currentParams() }
    return { key: JSON.stringify(view), ask: (args) => complexRowAsk(view, args, () => complexReady++) }
  }
  const complexFollowers = new Map<number, Follower>()
  function complexFollow(item: PlotItem): Followed | null {
    void complexReady
    const to = complexAsk(item)
    if (!to || !item.complexRow) return null
    let f = complexFollowers.get(item.id)
    if (!f) complexFollowers.set(item.id, (f = new Follower()))
    return f.run(to.key, item.complexRow, to.ask)
  }

  /** 行ごとの、押した点の値（スライダーを動かしても、計算するのはこの 1 点だけ）と、枝を続けた値 */
  const complexReads = $derived.by(() => {
    const out: Record<number, { value: Point | null | undefined; text: string; follow: Followed | null }> = {}
    for (const it of items) {
      const src = it.complexZ && it.complexRow?.probe ? complexSourceOf(it.latex) : null
      if (!src) continue
      const at = it.complexRow!.probe!
      const got = complexValuesOf(it, [at])
      const value = got ? got[0] : undefined
      const follow = complexFollow(it)
      out[it.id] = { value, text: readoutText(src, at, value) + readoutTail(follow), follow }
    }
    return out
  })

  /** 札を出す行の、枝を続けた様子（多価の関数が無い行は null） */
  const complexGoing = $derived.by(() => {
    const it = complexItem
    const f = it && complexReads[it.id]?.follow
    return f && (f.none !== undefined || f.spots.length > 0) ? f : null
  })
  let branchAsked: { key: string; rect: number[]; points: Point[] } | null = null
  /** 枝分かれの起きる点（見えている範囲と、動かした道のある所） */
  const complexBranchPoints = $derived.by((): Point[] => {
    const it = complexItem
    if (!it?.complexRow || !complexGoing?.spots.length) return []
    const [r, path] = [complexRect, trailPoints(it.complexRow)]
    const box = path.reduce((b, p) => [Math.min(b[0], p[0]), Math.max(b[1], p[0]), Math.min(b[2], p[1]), Math.max(b[3], p[1])], [...r])
    const to = complexAsk(it)
    if (!to) return []
    // 見えている範囲を少し動かしただけなら、前に広めに聞いた答えを使う
    const old = branchAsked
    const inside = old && old.key === to.key && box[0] >= old.rect[0] && box[1] <= old.rect[1] && box[2] >= old.rect[2] && box[3] <= old.rect[3] && (old.rect[1] - old.rect[0]) < 8 * (box[1] - box[0])
    if (!inside) {
      const [w, h] = [box[1] - box[0], box[3] - box[2]]
      // 切りのよくない縁にして、切りのよい所の点が縁に乗らないようにする
      const rect = [box[0] - 0.4137 * w, box[1] + 0.4291 * w, box[2] - 0.4073 * h, box[3] + 0.4219 * h]
      const got = to.ask(`branches;${rect.join(',')}`) as { points: Point[] } | null
      if (!got) return []
      branchAsked = { key: to.key, rect, points: got.points }
    }
    return branchAsked!.points.filter((p) => p[0] >= box[0] && p[0] <= box[1] && p[1] >= box[2] && p[1] <= box[3])
  })
  const complexLines = $derived.by(() => {
    const it = complexItem
    const src = it && complexSourceOf(it.latex)
    return it?.complexRow && src && complexGoing ? branchLines(src, complexGoing, trailPoints(it.complexRow), complexBranchPoints) : null
  })
  /** ［写像］の右の平面で押した点 w の逆像 */
  const complexPreimage = $derived.by((): (Preimage & { head: string; note: string }) | null => {
    const it = complexItem
    const w = it?.complexRow?.view === 'map' ? it.complexRow.target : undefined
    if (!it || !w) return null
    void complexReady
    const [to, src] = [complexAsk(it), complexSourceOf(it.latex)]
    const got = to && (to.ask(`preimage;${complexRect.join(',')};${w.join(',')}`) as Preimage | null)
    return got && src ? { ...got, ...preimageText(src, w, got) } : null
  })

  /** 複素数の行の点 z を置く高さ（3D。平らな色の図は基準の高さ、高さの図は曲面の上） */
  function complexHeight(item: PlotItem, value: Point | null | undefined): number {
    if (flat) return 0
    const base = liftBase(domain.zmin, domain.zmax)
    if (item.complexRow?.view !== 'height') return base
    if (!value) return base
    const abs = Math.hypot(value[0], value[1])
    const h = { re: value[0], im: value[1], arg: Math.atan2(value[1], value[0]), abs: squeezedHeight(item) ? compress(abs) : abs }[item.complexRow.height]
    return Math.min(domain.zmax, Math.max(domain.zmin, h))
  }

  /** 図の上の印: 取っ手と、写像の円・線分・断面の線 */
  const complexPicture = $derived.by(() => {
    const it = complexItem
    const c = it?.complexRow
    if (!it || !c || !complexPlain) return null
    const base = complexHeight(it, null)
    const at = (p: Point, z = base): Vec3 => [p[0], p[1], z]
    const handles: Extract<Handle, { kind: 'probe' }>[] = []
    let line: Vec3[] = []
    if (c.view === 'section') {
      line = [0, 1].map((s) => at(sectionPoint(sectionOf(c), complexRect, s)))
      if (c.section.line === 'free') handles.push({ kind: 'probe', role: 'p', at: at(c.section.p) }, { kind: 'probe', role: 'q', at: at(c.section.q) })
    } else if (c.view === 'map' && c.map.shape === 'segment') line = [at(c.map.p), at(c.map.q)]
    else if (c.view === 'map' && c.map.shape === 'circle')
      line = Array.from({ length: 97 }, (_, k) => at([c.map.center[0] + c.map.r * Math.cos((k * Math.PI) / 48), c.map.center[1] + c.map.r * Math.sin((k * Math.PI) / 48)]))
    if (c.probe) handles.push({ kind: 'probe', role: 'probe', at: at(c.probe, complexHeight(it, complexReads[it.id]?.value)) })
    // 式に入っている複素数のスライダーの値（つかんで動かせる）
    const params = items.flatMap((p) => (p.param && !p.error && p.slider.complex && !p.slider.stack && it.usedParams?.includes(p.param.name) ? [{ kind: 'complex' as const, param: p.param.name, at: at([p.param.re, p.param.im]) }] : []))
    // ［写像］の格子: 押した点を通る横線と縦線（札の中の太い線と同じ色）
    const r = complexRect
    const cross = c.view === 'map' && c.map.shape === 'grid' && c.probe
      ? [{ points: [at([r[0], c.probe[1]]), at([r[1], c.probe[1]])], color: '#e08a00' }, { points: [at([c.probe[0], r[2]]), at([c.probe[0], r[3]])], color: '#0a9396' }]
      : []
    // 動かした道（枝の無い関数では出さない）・枝分かれの起きる点・逆像の解
    const dots: NonNullable<ComplexMarks['dots']> = complexBranchPoints.map((p) => ({ at: at(p), kind: 'branch' as const }))
    const path = complexGoing?.spots.length ? trailPoints(c) : []
    if (path.length > 1) {
      cross.push({ points: path.map((p) => at(p)), color: '#7b2cbf' })
      dots.push({ at: at(path[0]), kind: 'start' })
    }
    for (const s of complexPreimage?.roots ?? []) dots.push({ at: at([s[0], s[1]]), kind: 'root', ...(s[2] > 1 ? { label: `${s[2]} 重` } : {}) })
    return { id: it.id, handles, params, line, cross, dots }
  })
  const complexLetter = $derived.by(() => {
    const letter = (complexItem && complexSourceOf(complexItem.latex)?.variable) ?? 'z'
    return letter === 'zeta' ? 'ζ' : letter
  })
  const complexSize = $derived.by(() => {
    const src = complexItem && complexSourceOf(complexItem.latex)
    const text = complexItem && src ? sizeText(src, complexReads[complexItem.id]?.value) : ''
    // 続けた値が違うときは、どちらの値かを書く
    return text && complexGoing?.spots.length && (complexGoing.stop || apart(complexGoing)) ? `${text}（主値）` : text
  })
  let complexShown: number | null = null
  $effect(() => {
    const now = complexPicture
    const shade = shadePicture
    if (!loaded || !viewer) return
    untrack(() => {
      viewer!.setComplexMarks(!now ? shade : { line: now.line, cross: now.cross, dots: now.dots, points: [
        ...now.params.map((h) => ({ at: h.at, big: true, round: true, label: prettyName(h.param) })),
        ...now.handles.map((h) => ({ at: h.at, big: h.role === 'probe', ...(h.role === 'probe' ? { label: complexLetter, sub: complexSize } : {}) })),
      ] })
      for (const id of new Set([complexShown, now?.id ?? shade?.id ?? null])) {
        const it = items.find((x) => x.id === id)
        if (it) refreshHandles(it)
      }
      complexShown = now?.id ?? shade?.id ?? null
    })
  })
  /** 圧縮した高さの縦の目盛りは、元の値で書く（ほかの図が同じ縦の軸を使っていれば、ふつうの数のまま） */
  $effect(() => {
    const it = complexItem
    const alone = !!it && !flat && squeezedHeight(it) && !items.some((o) => o !== it && o.visible && !o.param && o.note === undefined && o.latex.trim() !== '' && !o.def)
    if (loaded) viewer?.setZTickText(alone ? expandedTick : null)
  })

  /** 複素数の行を触った（札・点を出す行にする） */
  function touchComplex(item: PlotItem) {
    complexTouched = item.id
  }

  /** 行の「ℂ」 */
  function setComplexRow(item: PlotItem, on: boolean) {
    // 点の値をすぐ出せるように、計算エンジンを画面のスレッドにも読み込んでおく
    if (on) warmWasm()
    switchComplex(item, on, complexHalf())
    touchComplex(item)
    clearPick()
    viewerFor(item.id)?.setStyle(item.id, item)
    schedule(item, 0)
  }

  /** 見方（色・高さ・写像・断面）・高さの種類・圧縮 */
  function setComplexView(item: PlotItem, patch: Parameters<typeof chooseView>[1]) {
    const before = JSON.stringify([item.complexMode, rowLift(item), squeezedHeight(item)])
    chooseView(item, patch, complexHalf())
    // 見方を選んだら、「ほかの見せ方」の札は閉じる
    if (patch.view && item.complexRow) item.complexRow.more = undefined
    touchComplex(item)
    // 写像 ⇔ 断面 ⇔ 色は同じ図なので、計算し直さない
    if (JSON.stringify([item.complexMode, rowLift(item), squeezedHeight(item)]) !== before) schedule(item, 0)
  }

  /** 点を動かす（jump: 動かしたのでなく、そこに置いた）。枝の無い関数では、道を覚えない */
  function setComplexProbe(item: PlotItem, p: Point, how: { jump?: boolean; every?: boolean } = {}) {
    const c = item.complexRow
    if (!c || (!how.jump && c.probe && c.probe[0] === p[0] && c.probe[1] === p[1])) return
    moveProbe(c, p, complexSpan(), complexFollowers.get(item.id)?.single ? { jump: true } : how)
  }
  const complexSpan = () => Math.max(complexRect[1] - complexRect[0], complexRect[3] - complexRect[2])

  /** 図を押した: 複素数の行の所なら、そこに点を置く（ほかの行の曲線・面なら今までどおり） */
  function pressComplex(r: PickResult | null, x: number, y: number): boolean {
    // 複素数の解の射影: 押した所を、影の点にする（2D）
    if (flat && !complexItem && shadeItem?.complexShadow?.side === 're' && (!r || r.id === shadeItem.id) && viewer) {
      const p = viewer.levelPoint(x, y, 0)
      if (p) dragShade(shadeItem, p, viewer.viewSpan())
      return !!p
    }
    const hit = r && items.find((it) => it.id === r.id)
    if (hit && hit !== complexItem && hit.complexZ && hit.complexRow) touchComplex(hit)
    const it = complexItem
    if (!it?.complexRow || !viewer || !complexPlain || (r && r.id !== it.id)) return false
    if (!flat && it.complexRow.view === 'height' && !r) return false
    const p = r && !flat ? r.point : viewer.levelPoint(x, y, complexHeight(it, null))
    if (!p) return false
    if (!flat && (p[0] < domain.xmin || p[0] > domain.xmax || p[1] < domain.ymin || p[1] > domain.ymax)) return false
    const span = viewer.viewSpan()
    setComplexProbe(it, [roundTo(p[0], span), roundTo(p[1], span)], { jump: true })
    clearPick()
    // 重なったスライダーの点より、今置いた点を先につかむ
    void tick().then(() => viewer?.touchHandle(it.id, (h) => h.kind === 'probe' && h.role === 'probe'))
    return true
  }

  /** ひし形の点をつかんで動かした */
  function dragComplex(item: PlotItem, role: 'probe' | 'p' | 'q', p: Vec3, span: number) {
    const c = item.complexRow
    if (!c) return
    const at: Point = [roundTo(p[0], span), roundTo(p[1], span)]
    if (role === 'probe') setComplexProbe(item, at)
    else c.section[role] = at
  }
  /** 巡回させた設定の箱 */
  const tiltBox = (): Domain => flatRequest().domain

  /** 位置のスライダーの範囲（傾けたら、箱の中心から角までの法線の向きの距離） */
  function flatRange(): [number, number] {
    // 座標面（SL12）: 固定した座標の範囲
    if (surfaceSys()) {
      const d = flatRequest().domain
      return [d.zmin, d.zmax]
    }
    const t = currentTilt()
    return flat && flatSlice && isTilted(t) ? tiltRange(tiltBox(), t[0], t[1]) : planeRange(domain, planeOf(space))
  }
  const flatRangeView = $derived.by(() => {
    void [flatTiltView, domain, space.flatPlane, space.axes, flat, flatSlice, surfaceView]
    return untrack(flatRange)
  })

  /** 面の式の欄に出す文字: 書いた式、無ければ今の面の式（灰色。D17） */
  function planeTextShown(): string {
    if (space.flatPlaneText !== undefined) return space.flatPlaneText
    const [th, ph] = currentTilt()
    return planeTextOf(th, ph, currentFlatPos(), planeOf(space), axisNames as [string, string, string], boxCenter(tiltBox()))
  }
  const planeTextView = $derived.by(() => {
    void [flatTiltView, domain, space.flatPlane, space.flatPos, space.flatPlaneText, space.axes, flatLive]
    return untrack(planeTextShown)
  })

  /** 依頼に傾きを掛ける（斜めの断面のときだけ）。依頼の位置は c + delta（回す中心が箱の中心でない式だけ delta ≠ 0）。掛けた枠を返す */
  function applyTilt(req: PlotRequest): TiltFrame | null {
    if (!tiltActive()) return null
    const [th, ph] = currentTilt()
    const r = composeTilt(req.space.rotation, req.space.center, req.space.axes as [number, number, number], tiltMatrix(th, ph), boxCenter(tiltBox()))
    req.space = { ...req.space, rotation: r.rotation, center: r.center }
    const c = currentFlatPos() + r.frame.delta
    if (c !== 0) req.flatPos = c
    else delete req.flatPos
    tiltRequests.set(req.itemId, (tiltRequests.get(req.itemId) ?? 0) + 1)
    return r.frame
  }

  /** 式ごとの今の傾きの枠（傾けていなければ null）。Viewer が画素ごとの層の 1 次式を直す */
  function tiltFrames(): Map<number, TiltFrame | null> {
    const out = new Map<number, TiltFrame | null>()
    const on = tiltActive()
    const [th, ph] = currentTilt()
    const T = on ? tiltMatrix(th, ph) : null
    const B = on ? boxCenter(tiltBox()) : null
    const axes = flatRequest().axes
    for (const it of items) {
      if (!T || !B) out.set(it.id, null)
      else {
        const pose = rotationOf(it)
        out.set(it.id, tiltFrameOf(pose.rotation.map((d: number) => (d * Math.PI) / 180), pose.center, axes, T, B))
      }
    }
    return out
  }

  /** 隅の図の面（斜めの断面なら、設定の箱を面で切った多角形。設定の座標。傾けていなければ null = 平面の長方形） */
  function insetPolygon(c: number): V3[] | null {
    // 座標面: 平面は出さない（空の多角形）。曲面は届いた 17 枚から隅の図が補間する（SL13・setInsetSurface）
    if (surfaceSys()) return []
    if (!tiltActive()) return null
    const [th, ph] = currentTilt()
    const plane = planeOf(space)
    return slicePolygon(tiltBox(), th, ph, c).pts.map((p) => uncycle(p, plane))
  }

  /** 2D の設定の箱の輪郭（D7 の c）: 斜めの断面なら箱を面で切った多角形 */
  function syncTiltOutline(c: number) {
    if (!tiltActive()) return viewer?.setBoxOutlinePolygon(null)
    const [th, ph] = currentTilt()
    viewer?.setBoxOutlinePolygon(slicePolygon(tiltBox(), th, ph, c).uv)
  }

  /** 面の傾きを t にする（スライダー・再生・面の式の欄・⟲） */
  function setFlatTilt(t: [number, number], fromPlay = false) {
    const next: [number, number] = [Math.min(90, Math.max(0, Number.isFinite(t[0]) ? t[0] : 0)), wrapDegrees(t[1])]
    if (fromPlay || playingTilt) tiltLive = next
    else space.flatTilt = next
    if (!fromPlay && space.flatPlaneText !== undefined) space.flatPlaneText = undefined
    planeError = ''
    if (!flat || !flatSlice) return
    flatTiltChanges++
    tiltChanged()
  }

  /** 傾きが変わった後: 隅の図・輪郭・画素ごとの層の 1 次式を同じコマで直し、直せない式を頼む（SL10 の 4） */
  function tiltChanged() {
    const c = currentFlatPos()
    viewer?.setInsetPlane(planeOf(space), c, insetPolygon(c))
    syncTiltOutline(c)
    const covered = viewer?.setFlatTilt(tiltFrames()) ?? new Set<number>()
    const coarse = isCoarse()
    for (const it of items) {
      if (it.param) continue
      // 画素ごとに描けている式は、動かしている間は頼まない（道 1）。止まったら裏のメッシュを作り直す
      if (coarse && covered.has(it.id)) {
        flatPosStale.add(it.id)
        continue
      }
      flatPosStale.delete(it.id)
      schedule(it, 0)
    }
  }

  function toggleTiltPlay() {
    if (playingTilt) return stopTiltPlay()
    tiltLive = currentTilt()
    space.flatPlaneText = undefined
    playingTilt = true
    animationChanged()
  }

  /** 傾きの再生を止める（傾きを space に入れる）。止まったら、細かく計算し直す */
  function stopTiltPlay() {
    if (!playingTilt && tiltLive === null) return
    if (tiltLive !== null) {
      space.flatTilt = tiltLive
      tiltLive = null
    }
    playingTilt = false
    animationChanged()
  }

  /** 傾きの再生の 1 コマ: θ を 0〜90° で往復（片道 4 秒 ÷ 速さ。φ はそのまま） */
  function tiltPlayFrame(dt: number) {
    const t = currentTilt()
    const r = bounceStep(t[0], tiltDir, 0, 90, playStep(0, 90, dt, flatSpeed))
    tiltDir = r.dir
    setFlatTilt([r.pos, t[1]], true)
  }

  /** 面の式の欄（D17）: 1 次式から傾きと位置を決める（角度は丸めない）。誤りなら面は動かさない */
  function applyPlaneText(text: string) {
    const r = evalPlane(text, axisNames as [string, string, string], () => applyPlaneText(text))
    if (r === null) return
    if ('error' in r) {
      planeError = r.error
      return
    }
    const plane = planeOf(space)
    const f = planeFromCoefficients(r.a, r.d, plane, currentTilt()[1], boxCenter(tiltBox()))
    stopTiltPlay()
    stopFlatPlay()
    planeError = ''
    space.flatTilt = f.tilt
    setFlatPos(f.pos)
    space.flatPlaneText = text.trim()
    if (flat && flatSlice) {
      flatTiltChanges++
      tiltChanged()
    }
  }

  // 箱・平面・位置・傾きが変わったら、隅の図の面と輪郭の多角形を合わせる（setFlatPos・setFlatTilt は同じコマで先に直す）
  $effect(() => {
    void [domain, flatTiltView, flat, flatSlice, space.flatPlane, space.flatPos, flatLive, space.axes]
    untrack(() => {
      const c = currentFlatPos()
      viewer?.setInsetPlane(planeOf(space), c, insetPolygon(c))
      syncTiltOutline(c)
    })
  })

  // ---- どこの断面かの小さな 3D の図と、設定の箱の輪郭（文書 10 の SL7・D7 の b と c）----
  // 2D で断面を見ている（位置のスライダーが出ている）間、画面の右下に設定の箱・軸・今の平面の半透明の面を小さく描き、2D の図に設定の箱の輪郭を点線で描く。
  // 面は位置に合わせて毎コマ動く（Viewer の行列だけ。計算担当に頼まない）。縦の座標を使う面の図形は、3D・粗い細かさで 1 回だけ頼んで重ねる
  // （鍵は式・定義・パラメータ・設定の箱・軸・隠れた座標・回転。位置・画面では頼み直さない）。30 ms を超えた式は次から入れない

  /** 隅の図を開いているか（右上の小さなボタンで畳む。保存する） */
  let insetOpen = $state(true)
  /** 狭い画面か（図を小さくする） */
  let narrowNow = $state(narrow.matches)
  narrow.addEventListener('change', (e) => (narrowNow = e.matches))
  // スマホの並びでは、キャンバスは全画面のまま、シート・⚙・キーボードが下を隠す高さ（graphBottom）を Viewer に渡す。
  // Viewer はキャンバスの大きさを変えず、図の中心を見えている所の真ん中に置く（文書 24 の ML1・D1。PC の並びは 0）
  $effect(() => viewer?.setBottomInset(narrowNow ? graphBottom : 0))
  /** 図と輪郭を出す場面か: 2D で断面を見ている（切り口、または値の塗りがある投影） */
  const insetActive = $derived(flat && (flatSlice || paintShown))
  const insetPx = $derived(insetSize(narrowNow))
  /** 式ごとの粗い形の鍵（頼んだもの）・頼んでいる最中か・その間に鍵が変わったか */
  const insetShapes = new Map<number, { key: string; busy: boolean; again: boolean }>()
  /** 30 ms を超えた式（式の番号と式の文字。式を書き換えたら、もう一度だけ試す） */
  const insetSlow = new Set<string>()
  /** 粗い形の頼みの数（確かめる用。?framestats の __view2d） */
  let insetRequests = 0
  /** 2D の最後の返事で、縦の座標を使っていた式（usesVertical と同じだが、3D の返事では変えない） */
  const insetVertical = new Set<number>()
  /** 式ごとの、最後の粗い形の計算の時間（ms。確かめる用） */
  const insetMs = new Map<number, number>()

  $effect(() => {
    viewer?.setSliceInset(insetActive && insetOpen, insetPx)
    viewer?.setBoxOutline(insetActive)
  })
  $effect(() => {
    viewer?.setInsetBox({ ...domain }, axisNames.map(prettyName) as [string, string, string])
  })
  // 表示・非表示・色・図を出す場面が変わったとき: 粗い形を頼む・消す・色を変える
  $effect(() => {
    const active = insetActive && insetOpen
    const rows = items.map((it) => ({ it, visible: it.visible, color: it.color }))
    untrack(() => {
      const ids = new Set(rows.map((r) => r.it.id))
      for (const id of [...insetShapes.keys()]) if (!ids.has(id)) dropInsetShape(id)
      for (const r of rows) {
        if (insetShapes.has(r.it.id)) viewer?.setInsetShapeColor(r.it.id, r.color)
        if (active) refreshInsetShape(r.it)
      }
    })
  })

  /** 式 id の粗い形を消す */
  function dropInsetShape(id: number) {
    insetShapes.delete(id)
    viewer?.setInsetShape(id, null, '')
  }

  /** 粗い形を入れる式か: 見えている・誤りが無い・パラメータや添え物の行でない・縦の座標を使う・値の塗りでない */
  const insetTarget = (it: PlotItem) => it.visible && !it.error && !it.param && !isAux(it) && insetVertical.has(it.id) && !it.valuePaint && (placed.get(it.id) ?? 'main') === 'main'

  /** 式 it の粗い形を、鍵が変わっていれば頼む（図を出す場面でない・畳んでいるときは何もしない。消しもしない） */
  async function refreshInsetShape(it: PlotItem) {
    if (!insetActive || !insetOpen) return
    if (!insetTarget(it)) {
      if (insetShapes.has(it.id)) dropInsetShape(it.id)
      return
    }
    const tilted = poiBase.get(it.id)
    if (!tilted) return
    // 座標面（SL12）と同じ座標系を選んだ式は、座標系の式を外して頼んでいるので、3D の形を作れない（出さない）
    if (tilted.surface?.same) {
      if (insetShapes.has(it.id)) dropInsetShape(it.id)
      return
    }
    // 隅の図の形は傾けない（傾けるのは面だけ。SL10）: 傾きを掛ける前の回転で頼む。座標面の頼みは外す（3D の形）
    const base = { ...tilted, space: untiltedSpace.get(it.id) ?? tilted.space, surface: undefined }
    const req = insetRequest(base, domain, space.axes, perspectiveDistance(hiddenDepth(), domain))
    const key = insetKey(req)
    const st = insetShapes.get(it.id)
    if (st?.key === key) return
    // 前に 30 ms を超えた式: 鍵が変わったら（今の形はもう合わない）消し、頼み直さない（箱と面だけ）
    if (insetSlow.has(`${it.id}\u0000${base.source}`)) {
      if (st) dropInsetShape(it.id)
      return
    }
    if (st?.busy) {
      st.again = true
      return
    }
    const now = { key, busy: true, again: false }
    insetShapes.set(it.id, now)
    insetRequests++
    const res = await requestInsetShape(req, it.id)
    now.busy = false
    if (insetShapes.get(it.id) !== now || !items.includes(it)) return
    if (res.ok) insetMs.set(it.id, Math.round(res.ms * 10) / 10)
    if (!res.ok) viewer?.setInsetShape(it.id, null, '')
    else {
      // 30 ms を超えた式は、次（鍵が変わったとき）から頼まない。今届いた形は出す（計算はもう済んでいる）
      if (res.ms > INSET_SHAPE_BUDGET_MS) insetSlow.add(`${it.id}\u0000${base.source}`)
      const m = res.mesh
      // 面の図形だけ（曲線・値の塗り・霧だけの式は入れない）
      viewer?.setInsetShape(it.id, !m.curve && !m.valuePaint && !m.raster && m.indices.length > 0 ? m : null, it.color)
    }
    if (now.again) {
      now.again = false
      refreshInsetShape(it)
    }
  }

  // ---- ためた格子から切る（文書 10 の SL5。道 3）----
  // GLSL に移せない重い値の塗り（積分・級数・特殊関数を含む式）は、正確な 1 枚が届いた後、設定の箱の格子（32³ → 64³ → 96³）を頼んでおき、
  // 断面の位置を動かしている間は、そこから切り出した絵（Viewer の格子の層）を出す。止まって正確な 1 枚が届いたらメッシュの塗りに戻す。
  // 鍵（sliceVolume.ts の volumeKey）は、依頼から位置・画面の範囲・細かさを抜いたもの。鍵が変わる頼み直し（schedule）をしたら、
  // 依頼を作るまで格子の層を出さず、作った依頼の鍵が違えば格子を捨てる（次のコマに古い式の絵が出ない）

  /** 式ごとのためた格子（鍵・届いた段・頼んでいる最中か・段ごとの時間 ms・誤り） */
  type VolumeState = { key: string; n: number; channels: number; busy: boolean; moving: boolean; ms: Record<number, number>; error?: string }
  const volumes = new Map<number, VolumeState>()
  /** 式ごとの今の鍵（最後に作った描く依頼の） */
  const volumeKeys = new Map<number, string>()
  /** 鍵が変わる頼み直しをして、まだ依頼を作っていない式（格子の層を出さない） */
  const volumeSuspect = new Set<number>()
  /** 式ごとの、メッシュの塗りを作った断面の位置と鍵と、細かい計算か（粗い版・操作中の粗い計算でない。届いた描く依頼の） */
  const meshPaint = new Map<number, { pos: number; key: string; fine: boolean }>()
  /** 断面の位置を動かして格子の層を出した式（今の位置の細かいメッシュの塗りが届くまで出し続ける。粗い版・画面を動かした粗い計算では戻さない） */
  const volumeHold = new Set<number>()
  /** 格子の頼みの数（段ごと。確かめる用。?framestats の __view2d） */
  let volumeRequests = 0
  /** 表示していない座標の速い道（SL5 の 5）で、動かしている間に頼まなかった式（止まったら頼み直す） */
  const sliceStale = new Set<number>()
  /** 速い道で頼まなかった回数（確かめる用） */
  let sliceFastSkips = 0

  /** 依頼 req の格子の鍵（設定の箱・巡回させない軸・設定の箱で決めた 4 次元の遠近法） */
  function volumeKeyOf(req: PlotRequest): string {
    return volumeKey(volumeRequest(req, domain, space.axes, perspectiveDistance(hiddenDepth(), domain)))
  }

  /** 描く依頼を作った: 鍵が決まった。前の格子の鍵と違えば捨てる */
  function noteVolumeKey(item: PlotItem, key: string) {
    volumeKeys.set(item.id, key)
    volumeSuspect.delete(item.id)
    const st = volumes.get(item.id)
    if (st && st.key !== key) dropVolume(item.id)
    syncVolume(item)
  }

  /** 式 id のためた格子を捨てる（鍵が変わった・式を消した・隠した・誤り・3D） */
  function dropVolume(id: number) {
    volumeSuspect.delete(id)
    volumeHold.delete(id)
    if (!volumes.delete(id)) return
    viewerFor(id)?.setSliceVolume(id, null)
  }

  /**
   * 格子の層を出すか: 格子の鍵が今の鍵で、メッシュの塗りが今の位置のものでない（位置を動かした）間と、その後、今の位置の細かいメッシュの塗り
   * （正確な 1 枚）が届くまで（SL5 の 4）。画面を動かしただけ（位置は同じ）なら出さない（粗いメッシュのまま。格子は設定の箱の中だけなので）
   */
  function syncVolume(item: PlotItem) {
    if (!viewer) return
    const usable = volumeUsable(item)
    const mp = meshPaint.get(item.id)
    const key = volumes.get(item.id)?.key
    if (!usable || !mp) volumeHold.delete(item.id)
    else if (mp.pos !== currentFlatPos() || mp.key !== key) volumeHold.add(item.id)
    else if (mp.fine) volumeHold.delete(item.id)
    viewerFor(item.id)?.showSliceVolume(item.id, usable && volumeHold.has(item.id))
  }

  /** 断面の位置を動かしている間、頼まずに格子の層で描ける式か */
  const volumeUsable = (it: PlotItem) => {
    const st = volumes.get(it.id)
    return flat && it.visible && !!st && st.n > 0 && st.key === volumeKeys.get(it.id) && !volumeSuspect.has(it.id)
  }

  /**
   * 描く依頼の返事を出した後（メッシュの塗りの位置と鍵を覚える）。値の塗りで、道 1（画素ごと）が使えず、
   * 最後の 1 枚の計算の見積もりが 12 ms を超えた式なら、格子を頼む（SL5 の 1。鍵が毎コマ変わる操作中は 32³ だけ）
   */
  function afterPaint(item: PlotItem, req: PlotRequest, paint: boolean, pos: number, key: string, coarse: boolean, fine: boolean, sizes: { res: number; ires: number }) {
    // 座標面（SL12）ではためた格子を作らない（画素ごとの描き方は位置によらない。計算エンジンも作らない）
    if (!flat || !paint || req.surface) {
      meshPaint.delete(item.id)
      volumeHold.delete(item.id)
      dropVolume(item.id)
      return
    }
    meshPaint.set(item.id, { pos, key, fine })
    const est = flatBudget.estimate(item.id, sizes)
    const heavy = est !== null && est > VOLUME_MIN_MS
    if (item.visible && heavy && !viewerFor(item.id)?.hasGpu2d(item.id) && volumeBoxOk(domain)) void buildVolume(item, req, key, coarse)
    else if (viewerFor(item.id)?.hasGpu2d(item.id)) dropVolume(item.id)
    syncVolume(item)
  }

  /** 格子を、届いた段の次から頼み、届いたら層に置く。次の段は計算担当が全部空いてから（鍵が変わった・式が消えたらやめる） */
  async function buildVolume(item: PlotItem, base: PlotRequest, key: string, moving: boolean) {
    let st = volumes.get(item.id)
    if (st && st.key !== key) {
      dropVolume(item.id)
      st = undefined
    }
    if (st?.error) return
    if (st?.busy) {
      // 頼んでいる最中: 次の段へ進むかだけを今の頼み方にする（止まった後の細かい描き直しなら、96³ まで進む）
      st.moving = moving
      return
    }
    if (!st) {
      st = { key, n: 0, channels: 0, busy: false, moving, ms: {} }
      volumes.set(item.id, st)
    }
    st.moving = moving
    const now = st
    const gone = () => volumes.get(item.id) !== now || !items.includes(item) || volumeKeys.get(item.id) !== key
    const box = { ...domain }
    const req = volumeRequest(base, box, space.axes, perspectiveDistance(hiddenDepth(), box))
    for (let first = true; ; first = false) {
      const n = nextVolumeStage(now.n, now.moving, now.ms[64])
      if (n === null) return
      now.busy = true
      // 2 段目からは、計算担当が全部空いてから（描く依頼の邪魔をしない）
      if (!first) await whenIdle()
      if (gone()) return
      volumeRequests++
      const res = await requestSliceVolume(req, n, gone)
      now.busy = false
      if (gone()) return
      if (!res.ok) {
        now.error = res.error
        return
      }
      now.ms[n] = Math.round(res.ms * 10) / 10
      now.n = n
      now.channels = res.channels
      const data: SliceVolumeData = { n, channels: res.channels, data: res.data, box }
      viewerFor(item.id)?.setSliceVolume(item.id, data, key)
      syncVolume(item)
    }
  }

  // 表示・非表示: 隠した式の格子は捨てる（表示したときに計算し直して、頼み直す）
  $effect(() => {
    const rows = items.map((it) => ({ id: it.id, visible: it.visible }))
    untrack(() => {
      const ids = new Set(rows.map((r) => r.id))
      for (const id of [...volumes.keys()]) if (!ids.has(id)) dropVolume(id)
      for (const r of rows) if (!r.visible) dropVolume(r.id)
    })
  })

  // ---- 流れの絵の断面の積み重ね（文書 10 の SL9）----
  // 3 次元の流れの絵の断面（3 成分の場の LIC・FTLE、3 つの状態の式の吸引域・FTLE。画像に断面の位置があるもの）は、細かい正確な 1 枚が
  // 届いた後、位置の範囲（設定の箱の縦）を等分した断面を 17 → 33 → 65 枚頼んで積み重ね（flowStack.ts）、断面の位置を動かしている間は
  // そこから切って塗る（Viewer の積み重ねの層）。止まって今の位置の細かい正確な 1 枚が届いたら画像の層に戻す。
  // 鍵（flowStackKey）は、依頼から位置・細かさ・画面の大きさ・計算する範囲を抜いたもの。鍵が変わる頼み直し（schedule）をしたら、
  // 依頼を作るまで積み重ねの層を出さず、作った依頼の鍵が違えば捨てる（式・パラメータを変えた後に古い断面を出さない）。
  // 画面を動かした後は、細かい正確な 1 枚の範囲が積み重ねの範囲と違うので、捨てて作り直す

  /** 式ごとの積み重ね（鍵・届いた断面の数・頼んでいる最中か・段ごとの時間・断面 1 枚の画素・誤り・届いた積み重ね） */
  type FlowStackState = { key: string; n: number; w: number; h: number; busy: boolean; ms: Record<number, number>; perSlice?: number; error?: string; data: FlowStackData | null }
  const flowStacks = new Map<number, FlowStackState>()
  /** 式ごとの今の鍵（最後に作った描く依頼の） */
  const flowStackKeys = new Map<number, string>()
  /** 鍵が変わる頼み直しをして、まだ依頼を作っていない式（積み重ねの層を出さない） */
  const flowSuspect = new Set<number>()
  /** 式ごとの、画像の層（正確な 1 枚）の断面の位置と鍵と、細かい計算か */
  const flowExact = new Map<number, { pos: number; key: string; fine: boolean; rect: [number, number, number, number] }>()
  /** 積み重ねの層を出している式（今の位置の細かい正確な 1 枚が届くまで出し続ける） */
  const flowHold = new Set<number>()
  /** 積み重ねの頼みの数（段ごと。確かめる用。?framestats の __view2d） */
  let flowStackRequests = 0

  /** 描く依頼を作った: 鍵が決まった。前の積み重ねの鍵と違えば捨てる */
  function noteFlowKey(item: PlotItem, key: string) {
    flowStackKeys.set(item.id, key)
    flowSuspect.delete(item.id)
    const st = flowStacks.get(item.id)
    if (st && st.key !== key) dropFlowStack(item.id)
    syncFlowStack(item)
  }

  /** 式 id の積み重ねを捨てる（鍵が変わった・画面を動かした・式を消した・隠した・誤り・3D） */
  function dropFlowStack(id: number) {
    flowSuspect.delete(id)
    flowHold.delete(id)
    if (!flowStacks.delete(id)) return
    viewerFor(id)?.setFlowStack(id, null)
  }

  /** 断面の位置を動かしている間、頼まずに積み重ねの層で描ける式か */
  const flowStackUsable = (it: PlotItem) => {
    const st = flowStacks.get(it.id)
    return flat && flatSlice && it.visible && !!st && st.n > 0 && st.key === flowStackKeys.get(it.id) && !flowSuspect.has(it.id)
  }

  /** 積み重ねのほかに、位置で変わる矢印も描く式か（ベクトル場で、描き方が LIC だけでない。常微分方程式の解曲線は位置によらない） */
  const flowStackArrows = (it: PlotItem) => !it.odeStates && it.field?.draw !== 'lic'

  /**
   * 積み重ねの層を出すか: 積み重ねの鍵が今の鍵で、画像の層が今の位置のものでない（位置を動かした）間と、その後、今の位置の細かい正確な 1 枚が
   * 届くまで。画面を動かしただけ（位置は同じ）なら出さない
   */
  function syncFlowStack(item: PlotItem) {
    if (!viewer) return
    const usable = flowStackUsable(item)
    const ex = flowExact.get(item.id)
    if (!usable || !ex) flowHold.delete(item.id)
    else if (ex.pos !== currentFlatPos() || ex.key !== flowStacks.get(item.id)?.key) flowHold.add(item.id)
    else if (ex.fine) flowHold.delete(item.id)
    viewerFor(item.id)?.showFlowStack(item.id, usable && flowHold.has(item.id))
  }

  /**
   * 描く依頼の返事を出した後: 画像の層の断面の位置と鍵を覚える。3 次元の断面の細かい 1 枚なら、積み重ねを頼む（画面を動かして範囲が
   * 変わっていたら、捨てて作り直す）。3 次元の断面でなければ捨てる
   */
  function afterFlow(item: PlotItem, req: PlotRequest, raster: RasterInfo | undefined, key: string, fine: boolean) {
    if (!flat || !flatSlice || !raster || raster.slice === undefined) {
      flowExact.delete(item.id)
      dropFlowStack(item.id)
      return
    }
    flowExact.set(item.id, { pos: raster.slice, key, fine, rect: raster.rect })
    const st = flowStacks.get(item.id)
    if (fine && st?.data && st.data.rect.some((v, k) => v !== raster.rect[k])) dropFlowStack(item.id)
    if (fine && item.visible) void buildFlowStack(item, req, key, raster.kind)
    syncFlowStack(item)
  }

  /** 積み重ねを、届いた段の次から頼み、届いたら層に置く。次の段は計算担当が全部空いてから（鍵が変わった・式が消えたらやめる） */
  async function buildFlowStack(item: PlotItem, base: PlotRequest, key: string, kind: RasterInfo['kind']) {
    let st = flowStacks.get(item.id)
    if (st && st.key !== key) {
      dropFlowStack(item.id)
      st = undefined
    }
    if (st?.error || st?.busy) return
    if (!st) {
      st = { key, n: 0, w: 0, h: 0, busy: false, ms: {}, data: null }
      flowStacks.set(item.id, st)
    }
    const now = st
    const gone = () => flowStacks.get(item.id) !== now || !items.includes(item) || flowStackKeys.get(item.id) !== key
    const req = flowStackRequest(base, viewer ? viewer.viewSize() : [800, 600])
    const rect: [number, number, number, number] = [base.domain.xmin, base.domain.xmax, base.domain.ymin, base.domain.ymax]
    const [z0, z1] = [base.domain.zmin, base.domain.zmax]
    if (!(z1 > z0)) return
    for (let first = true; ; first = false) {
      const next = nextFlowStage(now.n, now.perSlice)
      if (next === null) return
      now.busy = true
      // 2 段目からは、計算担当が全部空いてから（描く依頼の邪魔をしない）
      if (!first) await whenIdle()
      if (gone()) return
      const all = stackPositions(next, z0, z1)
      const fresh = newSlices(now.n, next)
      flowStackRequests++
      const res = await requestFlowStack(req, fresh.map((k) => all[k]), gone)
      now.busy = false
      if (gone()) return
      if (!res.ok || (now.n > 0 && (res.w !== now.w || res.h !== now.h))) {
        now.error = res.ok ? '断面の画像の大きさが変わった' : res.error
        return
      }
      now.ms[next] = Math.round(res.ms)
      now.perSlice = res.ms / fresh.length
      now.w = res.w
      now.h = res.h
      const size = res.w * res.h * 2
      const data: FlowStackData = { kind, w: res.w, h: res.h, rect, n: next, z0, z1, data: mergeStack(now.data?.data ?? null, now.n, next, res.slices, size) }
      now.n = next
      now.data = data
      viewerFor(item.id)?.setFlowStack(item.id, data, key)
      // FTLE の色の帯の目盛りは、積み重ねの範囲（Viewer が両方の層をこの範囲で塗る）
      const sample = viewerFor(item.id)?.flowStackSample(item.id)
      if (item.ftle && sample && kind === 1) {
        const d = rasterDefaults(sample, 'smooth')
        const range = d.channel === 1 ? d.range2 : d.range
        item.ftleRange = { lo: range[0], hi: range[1], backward: d.channel === 1 }
      }
      syncFlowStack(item)
    }
  }

  // 表示・非表示: 隠した式の積み重ねは捨てる
  $effect(() => {
    const rows = items.map((it) => ({ id: it.id, visible: it.visible }))
    untrack(() => {
      const ids = new Set(rows.map((r) => r.id))
      for (const id of [...flowStacks.keys()]) if (!ids.has(id)) dropFlowStack(id)
      for (const r of rows) if (!r.visible) dropFlowStack(r.id)
    })
  })

  // ---- 断面の積分のグラフ A(c)（文書 10 の SL6・D6）----
  // 対象は 3 重積分の行（図の式 cases(f, 領域) = 0 で頼む）・不等式の領域（断面積）・3 変数の関数（領域は設定の箱）。
  // 頼むのは式の行の細かい描き直しが届いたとき（式・パラメータ・定義・平面・設定の箱が変わった）と、グラフを出したとき。
  // 鍵（sliceAreaKey）に位置・画面は入れないので、断面を動かしても頼まない（印は届いた点の補間多項式から毎コマ読む）。
  // 点は 9 → 17 → 33 → 65 と増やして頼み、届いた分で線を引き直す（計算担当が前の点の値を覚えている）

  /** 式ごとの断面の積分（鍵・届いた値・届いた点の数・誤り） */
  let sliceAreas = $state<Record<number, { key: string; data: SliceAreaData | null; stage: number; error?: string }>>({})
  /** 断面の積分の頼みの数（確かめる用。?framestats の __view2d） */
  let sliceAreaRequests = 0

  /** 断面の積分の対象の種類（対象でなければ null） */
  function sliceKind(item: PlotItem): 'integral' | 'region' | 'scalar' | null {
    if (item.param || item.error || isAux(item)) return null
    if (hasIntegral(item.latex)) return integralCases(item) ? 'integral' : null
    const info = item.info ?? ''
    if (info.startsWith('3 変数の関数')) return 'scalar'
    if (info.startsWith('不等式の領域')) return 'region'
    return null
  }

  /** 3 重積分の行の、断面の積分を頼む式（cases(f, 領域) = 0。3 重積分でなければ undefined） */
  function integralCases(item: PlotItem): string | undefined {
    // 画面を描き直すたび（断面の再生中は毎コマ）に呼ばれるので、式ごとに覚える（範囲の欄の中身も鍵に入れる）
    const full = withIntegrandArguments(item.latex, items.map((it) => it.latex))
    const memoKey = `${full}\u0000${item.integralTarget ?? 0}\u0000${JSON.stringify(regions)}`
    if (casesMemo.has(memoKey)) return casesMemo.get(memoKey)
    const d = integralDisplay(full, 1, 1, true, false, undefined, item.integralTarget ?? 0)
    const cases = d && !('error' in d) ? d.cases : undefined
    if (casesMemo.size > 200) casesMemo.clear()
    casesMemo.set(memoKey, cases)
    return cases
  }
  const casesMemo = new Map<string, string | undefined>()

  /** ⚙ の「断面の積分のグラフ」が入か（無ければ既定: 3 重積分の行で入、ほかは切） */
  const sliceGraphOn = (item: PlotItem) => item.sliceGraph ?? sliceKind(item) === 'integral'

  /** グラフを出すか: 2D で断面を見ている（位置のスライダーが出ている）・行が見えている・入・対象 */
  // 斜めの断面（SL10）では出さない（A(c) は縦の座標で切った断面の積分。傾けた面の向きの積分はまだ無い。0 章）
  // 座標面（SL13）では、面積要素を掛けた本当の面積の積分（計算エンジンの slice_area_on_surface）
  const sliceGraphShown = (item: PlotItem) => flat && (flatSlice || paintShown) && !(flatSlice && isTilted(flatTiltView)) && item.visible && sliceKind(item) !== null && sliceGraphOn(item)

  /** 断面の積分を頼み直す（鍵が同じなら何もしない）。段ごとに頼み、鍵が変わったら途中でやめる */
  async function refreshSliceArea(item: PlotItem) {
    if (!sliceGraphShown(item)) return
    const base = poiBase.get(item.id)
    if (!base) return
    let source: string | undefined
    if (sliceKind(item) === 'integral') {
      try {
        source = latexToText(integralCases(item) ?? '')
      } catch (e) {
        sliceAreas[item.id] = { key: '', data: null, stage: 0, error: e instanceof Error ? e.message : String(e) }
        return
      }
    }
    // 座標面（SL13）: c の範囲は固定した座標の作る範囲、横・奥は座標の作る範囲の全体（依頼の範囲で渡す。画面の範囲では切らない）
    const surface = !!surfaceSys() && !!base.surface
    const range: [number, number] = surface ? flatRange() : planeRange(domain, planeOf(space))
    const req = surface ? { ...base, domain: viewerDomain() } : base
    const key = sliceAreaKey({ ...req, source: source ?? base.source }, range)
    if (sliceAreas[item.id]?.key === key) return
    // 前の線は、新しい値が届くまで残す（点の数は 0 に戻して「細かくしています」）
    const prev = sliceAreas[item.id]
    sliceAreas[item.id] = { key, data: prev?.data ?? null, stage: 0 }
    for (let n = nextStage(0); n !== undefined; n = nextStage(n)) {
      sliceAreaRequests++
      const res = await requestSliceArea(req, { lo: range[0], hi: range[1], n }, source)
      const now = sliceAreas[item.id]
      if (!now || now.key !== key || !items.includes(item)) return
      if (!res.ok) {
        sliceAreas[item.id] = { key, data: null, stage: 0, error: res.error.replace(/（\d+文字目）/g, '') }
        return
      }
      sliceAreas[item.id] = { key, data: readSliceArea(res.data), stage: n }
    }
  }

  /** ⚙ の「断面の積分のグラフ」 */
  function setSliceGraph(item: PlotItem, on: boolean) {
    item.sliceGraph = on === (sliceKind(item) === 'integral') ? undefined : on
    refreshSliceArea(item)
  }

  // ---- 立体の切り口 ----

  /** 陰関数・範囲で重ねた立体・不等式の領域の式（切り口のふたを計算担当が作る） */
  const capKinds = ['陰関数', '範囲で重ねた立体', '不等式の領域']
  /** 切り口のふたの細かさ（陰関数の格子の2倍。再生・ドラッグ中は、その式の計算と同じ倍率を掛ける） */
  const capResolution = (id: number) =>
    Math.max(16, Math.round(implicitResolution * 2 * (isCoarse() ? (lastScale.get(id) ?? 0.5) : 1)))
  /** ふたの依頼の番号（古い結果を捨てるため） */
  const capToken = new Map<number, number>()

  /** 切り口を変えたとき: 描画側の切り落としを変え、陰関数などのふただけを作り直す（式は計算し直さない） */
  async function setCut(next: Partial<CutStyle>) {
    Object.assign(cut, next)
    const req = cutRequest()
    viewer?.setCut(req)
    await Promise.all(
      items
        .filter((it) => it.visible && !it.error && placed.get(it.id) !== 'pane' && it.info && (capKinds.some((k) => it.info!.startsWith(k)) || region !== ''))
        .map(async (it) => {
          const token = (capToken.get(it.id) ?? 0) + 1
          capToken.set(it.id, token)
          const res = await requestCap(it.id, req, capResolution(it.id))
          if (capToken.get(it.id) !== token) return
          const s = ndSections.get(it.id)
          if (s && ndLens) {
            ndSections.set(it.id, { ...s, cap: res.cap })
            placeSection(it)
          } else viewerFor(it.id)?.setCap(it.id, res.cap, it)
        }),
    )
  }

  /** 切り口の軸の範囲（表示範囲） */
  const cutRange = $derived(
    [
      [domain.xmin, domain.xmax],
      [domain.ymin, domain.ymax],
      [domain.zmin, domain.zmax],
    ][cut.axis],
  )

  /** 描けない大きさの表示範囲の理由（#268。DOMAIN_DRAW_MAX = 10³⁸） */
  function domainTooBig(): string {
    return '表示範囲の端が大きすぎて描けません（GPU の 32 ビットの数で描くので、端は 10³⁸ より小さくしてください）'
  }
  function setBound(key: keyof Domain, value: number) {
    if (!Number.isFinite(value)) return
    // 描けない大きさ（#268）: 値を入れずに前の値のまま、理由を出す（上限で切って別の値にはしない）
    if (Math.abs(value) >= DOMAIN_DRAW_MAX) {
      domainError = `${domainTooBig()}。前の値 ${domain[key]} のままにしました`
      return
    }
    if (outsideLog(key, value)) {
      domainError = `${LOG_POSITIVE}。前の値 ${domain[key]} のままにしました`
      return
    }
    domain[key] = value
    if (domain.xmin >= domain.xmax || domain.ymin >= domain.ymax || domain.zmin >= domain.zmax) {
      domainError = '最小値は最大値より小さくしてください'
      return
    }
    domainError = ''
    // 2D で画面の横・縦の欄を書き換えたら、いつも画面をその範囲に合わせる（D12。平面に垂直な座標の欄は画面を動かさない）。3D は今までどおり、はみ出すときだけ
    const fit = flat && (screenAxes(planeOf(space)) as string[]).includes(key.slice(0, 1))
    viewer?.setDomain(viewerDomain(), fit)
    if (!flat) viewer?.fitDomainIfNeeded()
    replotAll(300)
    // 積分の図の矢印の長さは表示範囲で決めるので、作り直す
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 300)
  }

  /** 「表示範囲をリセット」: 設定の箱を既定に戻し、画面（2D の拡大・移動、3D の視点）もその範囲に合わせる */
  function resetDomain() {
    dropDomainExprs()
    regionSpec = { ...regionSpec, shape: 'box' }
    regionHome = undefined
    domain = { ...HOME_DOMAIN }
    domainError = ''
    log2d = LINEAR
    linearRange = [null, null]
    viewer?.setLogs(logNow())
    setAspect2d(1)
    savedView = undefined
    viewer?.setDomain(viewerDomain(), true)
    updateSpaceRangeErrors()
    replotAll(0)
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 0)
  }

  /** 「今の画面を表示範囲にする」（D12）: 設定の箱の、画面の横・縦の座標の範囲を今の画面にする（書く桁に丸める）。画面は動かさない */
  function useViewAsDomain() {
    const r = viewer?.flatView() ?? shownRect
    if (!flat || !r) return
    dropDomainExprs()
    domain = domainWithView(domain, r, planeOf(space), logNow())
    domainError = ''
    viewer?.setDomain(viewerDomain())
    replotAll(300)
    for (const it of items) if (!isAux(it) && integralItem(it)) updateIntegral(it, 300)
  }
</script>

<svelte:window
  onpointerdowncapture={nextPose}
  onkeydowncapture={nextPose}
  bind:innerHeight={windowHeight}
  onkeydown={(e) => {
    if (e.key !== 'Escape') return
    if (zoomPicker) zoomPickId = null
    if (pointAdder) addingPointsId = null
    else if (settingsOpen) closeSettings()
  }}
/>

{#if conflict}
  <div class="conflict" role="alert">
    {#if conflict === 'changed'}
      <p>このグラフは別のタブで変更されました。このタブの変更はまだ保存していません。</p>
      <div class="conflict-actions">
        <button class="primary" onclick={saveConflictAsNew}>このタブの内容を別のグラフとして保存</button>
        <button onclick={loadConflictTheirs}>あちらの内容を読み込む（このタブの変更は捨てる）</button>
      </div>
    {:else}
      <p>このグラフは別のタブで削除されました。このタブの内容はまだ残っています。</p>
      <div class="conflict-actions">
        <button class="primary" onclick={recreateDeleted}>このタブの内容で作り直す</button>
        <button onclick={closeDeleted}>閉じる（作り直さない）</button>
      </div>
    {/if}
  </div>
{/if}

{#if sampleNotice}
  <!-- 定義の名前がぶつかるサンプルを新しいグラフで開いた知らせ（#280）。画面の上に重ねる（ほかの位置は動かさない） -->
  <div class="sample-notice" role="status">
    <p>{sampleNotice}</p>
    <button onclick={() => (sampleNotice = '')} aria-label="知らせを閉じる">閉じる</button>
  </div>
{/if}

{#if undoNote}
  <!-- 何を戻したか（押せる物の無い札。下のボタンを押せるように、押しても通り抜ける） -->
  <div class="undo-note" role="status">{undoNote}</div>
{/if}

{#if graphsOpen}
  <GraphsDialog
    graphs={graphList}
    currentId={graphId}
    {saveFailed}
    {shareMessage}
    onClose={() => (graphsOpen = false)}
    onOpen={openGraph}
    onNew={newGraph}
    onDelete={removeGraph}
    onDuplicate={copyGraph}
    onRename={renameAny}
    onShare={copyShareLink}
  />
{/if}

<div
  class="app"
  style:--keyboard-h="{keyboardHeight}px"
  style:--graph-bottom="{graphBottom}px"
  style:--panel-w={panelWidth === null ? null : `${panelWidth}px`}
>
  <aside
    class="panel"
    style:--sheet-h="{sheetHeight}px"
  >
    <!-- スマホではここがシートのつまみになる -->
    <header
      class="title"
      role="button"
      tabindex="0"
      aria-label="式の一覧を出し入れする"
      onpointerdown={sheetDown}
      onpointermove={sheetMove}
      onpointerup={sheetUp}
      onpointercancel={sheetUp}
      onlostpointercapture={sheetUp}
      onkeydown={sheetKey}
    >
      <span class="grip"></span>
      <!-- 元に戻す・やり直す（Ctrl+Z・Ctrl+Shift+Z と同じ）。題の場所に入れ替わりで出す。続けて押せるように、左端の位置と幅は変えない -->
      {#if undoInfo.past || undoInfo.future}
        <button class="graphs-btn undo-delete" disabled={!undoInfo.past} onpointerdown={(e) => e.stopPropagation()} onclick={() => undoStep('undo')}
          title="直前の操作を元に戻す（Ctrl+Z。残り {undoInfo.past} 段）">↶ {undoInfo.name}</button>
        {#if undoInfo.future}
          <button class="graphs-btn undo-redo" onpointerdown={(e) => e.stopPropagation()} onclick={() => undoStep('redo')}
            title="戻した操作をやり直す（Ctrl+Shift+Z。残り {undoInfo.future} 段）" aria-label="やり直す">↷</button>
        {/if}
      {:else}
      <h1>
        <svg aria-hidden="true" viewBox="0 0 28 28" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round">
          <path d="M2 17 13 4l13 6-11 14zM2 17Q12 16 15 24M13 4q3 8 13 6M7.5 10.5 20.5 17M8.5 20.5 19.5 7" />
        </svg>
        graphploter
      </h1>
      {/if}
      <!-- グラフの名前は表示だけ（変えるのはグラフの一覧の ✎）。押すと帯と同じく出し入れになる。
           入力欄だった頃は、入力中に帯を押すと高さの調整が止まって画面が固まった -->
      <span class="graph-title" title="グラフの名前（グラフの一覧から変更）">{graphTitle}</span>
      <!-- 一覧のボタン。シートのつまみのドラッグにならないよう、押した操作をここで止める -->
      <button
        class="graphs-btn"
        onpointerdown={(e) => e.stopPropagation()}
        onclick={openGraphs}
        title="グラフの一覧（新しいグラフ・開く・共有）"
        aria-label="グラフの一覧"
      ><svg aria-hidden="true" viewBox="0 0 20 20"><path d="M2 5h16M2 10h16M2 15h16" /></svg>グラフ</button>
    </header>

    <div class="panel-workspace">
    <div class="panel-body" bind:this={panelBodyEl}>

      <ul class="list" bind:this={listEl}>
        {#each rows as row (row.kind === 'folder' ? `f${row.folder.id}` : row.item.id)}
          {#if row.kind === 'folder'}
            {@const f = row.folder}
            {@const errors = row.members.filter((it) => it.error).length}
            {@const shown = row.members.some((it) => !it.param && it.visible)}
            <li class="folder" class:collapsed={f.collapsed} class:dragging={dragFolderId === f.id} data-folder-id={f.id}>
              <!-- 並べ替えのつまみ（フォルダの中身ごと動かす。#271）。Alt+↑↓ でも動く -->
              <span
                class="folder-grip"
                role="button"
                tabindex={row.members.length > 0 ? 0 : -1}
                aria-label="フォルダ「{f.name}」を中身ごと動かす（上下にドラッグ・Alt+↑↓）"
                title="上下にドラッグして、フォルダを中身ごと並べ替え（Alt+↑↓ でも動きます）"
                onpointerdown={(e) => {
                  if (row.members.length === 0) return
                  e.currentTarget.setPointerCapture(e.pointerId)
                  dragFolder(f, 'start', e)
                }}
                onpointermove={(e) => dragFolder(f, 'move', e)}
                onpointerup={(e) => dragFolder(f, 'end', e)}
                onpointercancel={(e) => dragFolder(f, 'end', e)}
                onkeydown={(e) => {
                  if (!e.altKey || (e.key !== 'ArrowUp' && e.key !== 'ArrowDown')) return
                  e.preventDefault()
                  stepRow({ folder: f }, e.key === 'ArrowUp' ? -1 : 1)
                }}>⋮⋮</span>
              <button class="fold" aria-expanded={!f.collapsed} aria-label={f.collapsed ? 'フォルダを開く' : 'フォルダを折りたたむ'}
                title={f.collapsed ? '開く' : '折りたたむ'} onclick={() => (f.collapsed = !f.collapsed)}>{f.collapsed ? '▸' : '▾'}</button>
              <input class="folder-name" value={f.name} aria-label="フォルダの名前"
                onchange={(e) => (f.name = e.currentTarget.value.trim() || f.name)} />
              <span class="folder-count" class:has-error={errors > 0}
                >{row.members.filter((it) => it.note === undefined).length} 個{errors > 0 ? `（エラー ${errors}）` : ''}</span>
              <button class="folder-btn" title="サンプルに入れる" aria-label="フォルダをサンプルに入れる"
                onclick={() => registerSample(row.members, f.name)}>☆</button>
              <button class="folder-btn" title={shown ? '中の式をまとめて非表示にする' : '中の式をまとめて表示する'}
                aria-label={shown ? '中の式をまとめて非表示にする' : '中の式をまとめて表示する'}
                onclick={() => toggleFolderVisible(row.members)}>{shown ? '●' : '○'}</button>
              <button class="folder-btn" title="フォルダを解除（式は残す）" aria-label="フォルダを解除（式は残す）"
                onclick={() => removeFolder(f, false)}>⇱</button>
              <button class="folder-btn" title="フォルダごと削除" aria-label="フォルダごと削除"
                onclick={() => removeFolder(f, true)}>×</button>
            </li>
          {:else}
            {@const item = row.item}
            {@const i = row.index}
            {@const draft = row.kind === 'draft'}
          {#if item.note !== undefined}
            <NoteItem
              {item}
              index={i}
              dragging={dragId === item.id || (dragFolderId !== null && item.folder === dragFolderId)}
              onInput={(text) => (item.note = text)}
              onRemove={() => deleteRow(item)}
              onDuplicate={() => duplicateItem(item)}
              onDrag={(phase, e) => dragItem(item, phase, e)}
              onStep={(dir) => stepRow({ item }, dir)}
            />
          {:else}
          <ExpressionItem
            {item}
            {draft}
            premise={premiseIds.has(item.id)}
            assumed={assumedIds.has(item.id)}
            onToggleSequenceTable={() => {
              item.showSequenceTable = !item.showSequenceTable
              if (item.showSequenceTable) schedule(item, 0)
              else item.sequenceTable = undefined
            }}
            index={i}
            {domain}
            {axisNames}
            onInput={(s) => inputItem(item, s)}
            {regions}
            {sheetSets}
            {pathNames}
            onRegion={setRegion}
            {regionViews}
            onRegionShow={toggleRegion}
            {reversedRegions}
            onRegionReverse={setRegionReversed}
            partner={partners[item.id]}
            onAddPartner={() => addPartnerRow(item)}
            onIntegralArrows={(on) => {
              item.integralArrows = on ? undefined : false
              updateIntegral(item, 0)
            }}
            integralView={integralViews[item.id]}
            onIntegralShow={() => toggleIntegral(item)}
            onRiemannRows={() => addRiemannRows(item)}
            onRegionSum={() => addRegionSum(item)}
            sumNote={sumNotes[item.id]?.latex === item.latex ? sumNotes[item.id].text : ''}
            onIntegralProgress={(v) => {
              playingIntegral = playingIntegral.filter((x) => x !== item.id)
              stopStory(item)
              setIntegralProgress(item, v)
            }}
            onIntegralPlay={() => togglePlayIntegral(item)}
            onAccumAt={(v) => {
              playingIntegral = playingIntegral.filter((x) => x !== item.id)
              setAccumAt(item, v)
            }}
            onIntegralColor={(on) => setIntegralColor(item, on)}
            onIntegralBands={(n) => setIntegralBands(item, n)}
            onBands={(n) => setBands(item, n)}
            onValueColors={(c) => setValueColors(item, c)}
            valueAt={valueAt?.id === item.id ? valueAt.value : null}
            onVolumeLook={(l) => setVolumeLook(item, l)}
            onCutDepth={(v) => setCutDepth(item, v)}
            onHeightColor={(hc) => setHeightColor(item, hc)}
            onLift={(v) => {
              playingLift = playingLift.filter((k) => k !== `row:${item.id}`)
              setLift(item, v)
            }}
            onFlipLift={() => flipLift(item)}
            onPlayLift={() => togglePlayLift(item, false)}
            playingLift={playingLift.includes(`row:${item.id}`)}
            onIntegralLift={(v) => {
              playingLift = playingLift.filter((k) => k !== `integral:${item.id}`)
              stopStory(item)
              setIntegralLift(item, v)
            }}
            onIntegralLiftPlay={() => {
              stopStory(item)
              togglePlayLift(item, true)
            }}
            onIntegralUnroll={(v) => {
              playingLift = playingLift.filter((k) => k !== `unroll:${item.id}`)
              stopStory(item)
              setIntegralUnroll(item, v)
            }}
            onIntegralUnrollPlay={() => {
              stopStory(item)
              togglePlayUnroll(item)
            }}
            onIntegralSurface={(v) => {
              stopStory(item)
              setIntegralSurface(item, v)
            }}
            onIntegralFlatten={(v) => {
              playingLift = playingLift.filter((k) => k !== `flatten:${item.id}`)
              setIntegralFlatten(item, v)
            }}
            onIntegralFlattenPlay={() => togglePlayFlatten(item)}
            onIntegralValueKind={(k) => setIntegralValueKind(item, k)}
            onIntegralStory={() => togglePlayStory(item)}
            onIntegralStorySpeed={(v) => setStorySpeed(item, v)}
            onRiemann={(m, n) => setRiemann(item, m, n)}
            onIntegralTarget={(k) => setIntegralTarget(item, k)}
            paramAllowed={item.param ? allowedMask(item) : undefined}
            onColor={(c) => setColor(item, c)}
            onGrid={(g) => setGrid(item, g)}
            onOpacity={(o) => setOpacity(item, o)}
            onBackColor={(c) => setBackColor(item, c)}
            onPaintRange={(r) => setPaintRange(item, r)}
            sliceGraphAvailable={flat && sliceKind(item) !== null ? sliceGraphOn(item) : undefined}
            onSliceGraph={(on) => setSliceGraph(item, on)}
            sliceGraph={sliceGraphShown(item)
              ? {
                  ...(sliceAreas[item.id] ?? { data: null, stage: 0 }),
                  range: surfaceView ? flatRangeView : planeRange(domain, planeOf(space)),
                  pos: flatLive ?? (surfaceView ? surfaceView.st.pos[surfaceView.st.plane] : positionOf(space)),
                  name: surfaceView ? surfaceView.names[surfaceView.st.plane] : prettyName(axisNames[planeOf(space)]),
                  what: sliceKind(item) === 'region' ? '断面積' : '断面の積分',
                }
              : undefined}
            onSlicePos={(c) => setFlatPos(c)}
            onComplexMode={(m) => setComplexMode(item, m)}
            onHidden={(patch) => setHidden(item, patch)}
            onComplexCoords={(on) => setComplexCoords(item, on)}
            onComplexShadow={(on) => setShade(item, on)}
            globalSlice={space.slice}
            {rangedCoords}
            sliceMin={space.sliceMin}
            sliceMax={space.sliceMax}
            onSlice={(name, v) => setItemSlice(item, name, v)}
            onWalls={(on) => setWalls(item, on)}
            onBoolean={(on) => setBoolean(item, on)}
            jointHint={jointed.hints.get(item.id)}
            jointOffer={jointed.offers.get(item.id)}
            jointRow={[...jointed.offers.values()].some((o) => o.rows.includes(item.id))}
            onJoint={() => {
              const offer = jointed.offers.get(item.id)
              if (offer) for (const it of items) if (offer.rows.includes(it.id)) it.joined = offer.joined ? undefined : true
            }}
            onComplexEval={(on) => setComplexEval(item, on)}
            onComplexZ={(on) => setComplexZ(item, on)}
            multiView={multiViewOf(item)}
            shadowOpen={shadowId === item.id}
            onCut={(k, v) => {
              showCut(item)
              if (item.slice?.[coordName(k)] !== undefined ) setItemSlice(item, coordName(k), v)
              else setSlice(k, v)
            }}
            playingCuts={playingSlices}
            onPlayCut={(k) => {
              if (playingSlices.includes(k)) return stopSlice(k)
              showCut(item)
              // 自動の動きは、全体の断面の値を動かす（この式だけの値・欄の式は外す）
              if (item.slice?.[coordName(k)] !== undefined) setItemSlice(item, coordName(k), null)
              bindField(`slice.${k}`, null)
              togglePlaySlice(k)
            }}
            onHomeCut={(k) => {
              stopSlice(k)
              bindField(`slice.${k}`, null)
              if (item.slice?.[coordName(k)] !== undefined) setItemSlice(item, coordName(k), 0)
              else setSlice(k, 0)
              if (item.hidden?.now) setHidden(item, { now: undefined })
            }}
            cutRange={[space.sliceMin, space.sliceMax]}
            onSpan={(k, span) => setSpan(item, k, span)}
            linesOpen={!!item.lines?.open}
            onLines={lineMap(item) ? () => openLines(item.lines?.open ? null : item) : undefined}
            onShadow={() => { if (multiCardId !== null) closeMultiCard(); openShadow(shadowId === item.id ? null : item) }}
            onComplexRow={(on) => setComplexRow(item, on)}
            onComplexView={(view) => setComplexView(item, { view })}
            complexHint={!item.complexZ && declaresComplex(items.map((it) => it.latex), complexSourceOf(item.latex)?.variable ?? '')}
            complexReadout={complexReads[item.id]?.text ?? ''}
            onField={(patch) => setField(item, patch)}
            odeFields={odeFields(item)}
            onOdeInit={(k, s) => setOdeInit(item, k, s)}
            onOdeStart={(s) => setOdeStart(item, s)}
            flatView={rowFlat(item)}
            onSetFlat={setFlat}
            paneOption={paneOptionOf(item)}
            onPane={(on) => setPaneOn(item, on)}
            onPaneRange={(k, text) => setPaneRange(item, k, text)}
            onPaneSize={(size) => setPaneSize(item, size)}
            panePlace={panePlaceOf(item)}
            onPlace={(p) => setPlace(item, p)}
            onLayers={(n) => setLayers(item, n)}
            onDrawMode={(mode) => setDrawMode(item, mode)}
            onRender={(mode) => setRender(item, mode)}
            onCurvature={(mode) => setCurvature(item, mode)}
            onTopology={(on) => setTopology(item, on)}
            onDimension={(on) => setDimension(item, on)}
            onRiemannSurface={(on) => setRiemannSurface(item, on)}
            onRiemannSheets={(n) => setRiemannSheets(item, n)}
            onKnotDiagram={(on) => setKnotDiagram(item, on)}
            onDirectionalLesson={(on) => setDirectionalLesson(item, on)}
            onLessonTheta={(t) => setLessonTheta(item, t)}
            onSetPaint={(on) => setSetPaint(item, on)}
            onSetProbe={(p) => setSetProbe(item, p)}
            onSetComponents={(on) => setSetComponents(item, on)}
            onMultiplicity={(patch) => setMultiplicity(item, patch)}
            onInverseBranches={(on) => setInverseBranches(item, on)}
            onConvex={(on) => setConvex(item, on)}
            onConvexWitness={() => toggleConvexWitness(item)}
            onRelationJudge={(judge) => setRelationJudge(item, judge)}
            onRelationCounts={(counts) => setRelationCounts(item, counts)}
            onRelationWitness={(k) => toggleRelationWitness(item, k)}
            onRelationView={(view) => setRelationView(item, view)}
            onClassPaint={(on) => setClassPaint(item, on)}
            onSetTerms={(n) => setSetTerms(item, n)}
            onSurfaceModel={(on) => {
              item.surfaceModel = on ? undefined : false
              schedule(item, 0)
            }}
            onWeierstrassPolar={(on) => setWeierstrassPolar(item, on)}
            onEpicyclesByK={(on) => setEpicyclesByK(item, on)}
            onFractal={(p) => {
              if ('zoom' in p) {
                pauseZoom(item)
                zoomPickId = null
              }
              setFractal(item, p)
            }}
            onZoomHere={(coords) => zoomHere(item, coords)}
            zoomPicking={zoomPicker?.id === item.id}
            onZoomPick={() => {
              pauseZoom(item)
              zoomPickId = zoomPickId === item.id ? null : item.id
            }}
            onIterateT={(t) => setIterateT(item, t)}
            onPlayIterate={() => togglePlayIterate(item)}
            playingIterate={playingIterate.includes(item.id)}
            onIfsPoints={(n) => setIfsPoints(item, n)}
            onHyperbolicModel={(m) => setHyperbolicModel(item, m)}
            onLocusTrail={(on) => setLocusTrail(item, on)}
            onLocusConstruction={(on) => setLocusConstruction(item, on)}
            onLocusEquation={(on) => setLocusEquation(item, on)}
            onClearLocusTrail={() => viewerFor(item.id)?.clearParamTrail(item.id)}
            onSection={(patch) => setSection(item, patch)}
            onBasin={(patch) => setBasin(item, patch)}
            onFtle={(patch) => setFtle(item, patch)}
            onBlobFrame={(s) => viewerFor(item.id)?.setBlobFrame(item.id, s)}
            onFreehand={() => toggleFreehand(item)}
            drawing={drawingFor === item.id}
            onConformalGrid={(patch) => setConformalGrid(item, patch)}
            onNestStage={(m) => setNestStage(item, m)}
            onPlayNestStage={() => togglePlayNestStage(item)}
            playingNestStage={playingNestStage.includes(item.id)}
            onConformalMorph={(s) => setConformalMorph(item, s)}
            onPlayConformal={() => togglePlayConformal(item)}
            playingConformal={playingConformal.includes(item.id)}
            onLinearMorph={(s) => setLinearMorph(item, s)}
            onPlayLinear={() => togglePlayLinear(item)}
            playingLinear={playingLinear.includes(item.id)}
            onLinearHidden={(bits, shown) => setLinearHidden(item, bits, shown)}
            onLinearStaged={(on) => setLinearStaged(item, on)}
            onLinearPath={(p) => setLinearPath(item, p)}
            onLinearRow={() => addLinearRow(item)}
            onGeodesic={(g) => setGeodesic(item, g)}
            onFieldExpr={(key, l) => bindItemField(item, key, l)}
            onView={(patch) => setView(item, patch)}
            onAskView={(what, args) => {
              const base = poiBase.get(item.id)
              return base ? askView(base, what, args) : Promise.reject(new Error('まだ計算していません'))
            }}
            onViewFrame={(k) => setViewFrame(item, k)}
            onViewCursor={(x) => viewerFor(item.id)?.setSceneCursor(item.id, x)}
            onSceneAction={(a) => runSceneAction(item, a)}
            onOpenDefinition={hasDefinition(item) ? () => toggleDefinition(item) : undefined}
            {pointsAddable}
            addingPoints={pointAdder?.id === item.id}
            onAddPoints={() => toggleAddPoints(item)}
            onFieldAddSlider={(name, inRow) => addFieldSlider(item, name, inRow)}
            onFieldMove={(moves) => moveItemFields(item, moves)}
            onSetDims={(n) => { if (n > 10) return setViewDims(n); if (flat && n > 3) setFlat(false); if (n > space.dims) setLayout(resizeSpace(space, n)) }}
            asAxes={item.error?.startsWith("変数 '") ? (axesFor(item)?.label ?? null) : item.error ? null : (asComplexCoordinates(item.info)?.label ?? null)}
            onAsAxes={() => declareAxes(item)}
            system={systemOf(item)}
            onSystem={() => toggleSystem(item)}
          onLineWidth={(w) => setLineWidth(item, w)}
          onRange={(name, side, v) => setRange(item, name, side, v)}
          rangeLabels={rangeLabelsOf(item)}
          rangesElsewhere={Object.keys(spanned.uses.get(item.id)?.ranges ?? {})}
          autoCoordName={item.autoCoord && AUTO_COORD_NAMES[item.autoCoord]}
          autoAngles={item.autoCoord ? (item.autoCoord === 'sphere' ? ['theta', 'phi'] : ['theta']).filter((name) => item.angleRanges?.[name] || !item.writtenAngles?.includes(name)).map((name) => ({ name, range: angleRangeOf(item, name) })) : []}
          onAngleRange={(name, side, v) => setAngleRange(item, name, side, v)}
            onToggle={() => {
              // 自分で ● を押したら、その表示・非表示に従う（積分の図を消しても戻さない）
              hiddenForIntegral.delete(item.id)
              toggle(item)
            }}
            onToggleSettings={() => {
              const open = !item.showSettings
              for (const row of items) row.showSettings = open && row.id === item.id
            }}
            onLimitValue={(visible) => {
              item.limitValueHidden = !visible
              if (!visible && pickedId === item.id) clearPick()
              viewerFor(item.id)?.setStyle(item.id, item)
            }}
            onLimitSource={(visible) => {
              item.limitSourceHidden = !visible
              viewerFor(item.id)?.setStyle(item.id, item)
            }}
          onToggleVertical={() => (item.vertical = !item.vertical)}
            onRemove={() => deleteRow(item)}
            onRegister={() => registerSample([item])}
            onDuplicate={() => duplicateItem(item)}
            onParam={(re, im) => setParam(item, re, im)}
            onSlider={(sl) => setSlider(item, sl)}
            paramPlaying={playingParams.includes(item.id)}
            onPlayParam={() => togglePlayParam(item)}
            onAsRange={!flat && !item.param && regionRow(item.latex) ? () => regionFromRow(item) : undefined}
            onZoomSettings={flat && item.param && zoomOf(item.param.name) ? () => openZoomSettings(item.param!.name) : undefined}
            onSlope={() => addSlopePath(item)}
            onAddSlider={(name, range, as) => addSlider(item, name, range, as)}
            onPasteRows={(rows) => addPastedRows(item, rows)}
            onSplitRow={() => splitRow(item)}
            onRewriteEllipsis={(latex) => rewriteEllipsis(item, latex)}
            onCriticalStart={(latex) => setCriticalStart(item, latex)}
            onAddRow={(latex, opts) => addExactRow(item, latex, opts?.boolean)}
            onEnter={() => { if (!draft) insertAfter(item) }}
            onFocusRow={() => { holdSheetRow(item); if (!draft) focusRow(item) }}
            onBlurRow={() => releaseSheetRow(item)}
            onDrag={(phase, e) => dragItem(item, phase, e)}
            onStep={(dir) => stepRow({ item }, dir)}
            shadowedDef={shadowedDefs[item.id]}
            awaited={waitsFor(item.error, () => items.filter((o) => o !== item).map((o) => ({ name: defNameOf(o), error: o.error, missing: o.missing })))}
            dragging={dragId === item.id || (dragFolderId !== null && item.folder === dragFolderId)}
            dims={space.dims}
            viewAxes={space.axes}
            viewDims={flat ? undefined : ndView?.n}
            {groups}
            groupId={groupIdOf(item)}
            {groupSizes}
            rotation={rotationOf(item).rotation}
            center={rotationOf(item).center}
            rotPlaying={playing[groupIdOf(item)] ?? []}
            onRotate={(r, c) => setRotation(groupIdOf(item), r, c)}
            onPlayRot={(k) => togglePlay(groupIdOf(item), k)}
            onStopRot={(ks) => stopPlay(groupIdOf(item), ks)}
            rotFields={rotationFields(groupIdOf(item))}
            trailEnabled={trailGroups.includes(groupIdOf(item))}
            onTrail={(enabled) => setTrail(groupIdOf(item), enabled)}
            onClearTrail={() => clearTrail(groupIdOf(item))}
            onGroup={(g) => setItemGroup(item, g)}
            {coordSystems}
            onCoord={(c) => setItemCoord(item, c)}
            mapRows={mapRowsFor(item)}
            onMapCoord={(m) => setItemMapCoord(item, m)}
            onOpenCoord={() => openCoord(item.coordSys)}
            onOpenRotation={() => openRotation(groupIdOf(item))}
            onMatrixCoord={() => useMatrixAsCoord(item)}
            {folders}
            onFolder={(fid) => setItemFolder(item, fid)}
          />
          {/if}
          {/if}
        {/each}
      </ul>
      <div class="add-row">
        <button class="add" onclick={addAndFocus}>＋ 式を追加</button>
        <button class="add" onclick={addNote} title="文章だけの行を足す（$ ではさむと数式）">＋ メモ</button>
        <button class="add" onclick={() => addFolder()}>＋ フォルダ</button>
        <button class="add" aria-expanded={matrixPicker} onclick={() => (matrixPicker = !matrixPicker)}>＋ 行列</button>
        {#if matrixPicker}
          <!-- 行列の大きさを選ぶマス目（押したマスの大きさの行列の定義の行ができる） -->
          <div class="matrix-grid" role="group" aria-label="行列の大きさ" onpointerleave={() => (matrixHover = null)}>
            {#each Array(MATRIX_MAX) as _, r}
              {#each Array(MATRIX_MAX) as _, c}
                <button
                  class="cell"
                  class:on={matrixHover ? r <= matrixHover[0] && c <= matrixHover[1] : false}
                  aria-label="{r + 1} × {c + 1}"
                  onpointerenter={() => (matrixHover = [r, c])}
                  onclick={() => addMatrix(r + 1, c + 1)}
                ></button>
              {/each}
            {/each}
            <span class="label">{matrixHover ? `${matrixHover[0] + 1} × ${matrixHover[1] + 1}` : '大きさを選ぶ'}</span>
          </div>
        {/if}
      </div>
      <SampleBrowser bind:this={sampleBrowser} {keepRange} onKeepRange={setKeepRange} onAdd={openSample} restoreOptions={restoredSettings} onRegisterAll={() => registerSample(listed())} />


    </div>
    </div>
    <!-- PC: 式の一覧の幅を変えるつまみ（右の端をドラッグ。ダブルクリックで元の幅） -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="panel-resizer"
      class:active={widthDrag !== null}
      title="ドラッグで式の欄の幅を変える（ダブルクリックで元に戻す）"
      onpointerdown={widthDown}
      onpointermove={widthMove}
      onpointerup={widthUp}
      onpointercancel={widthUp}
      ondblclick={() => setPanelWidth(null)}
    ></div>
  </aside>

  <!-- 指で式を編集している間のグラフのタップでは、入力欄からフォーカスを外さない（キーボードを閉じない。文書 24 の D2） -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <main class="viewer" class:choosing-zoom={!!zoomPicker || !!pointAdder} bind:clientHeight={viewerH} bind:clientWidth={viewerW} onmousedown={keepFieldFocus}>
    <!-- キャンバスの入れ物（Viewer の container）。main.viewer は見えている所（枠・札の置き場）で、スマホではこの入れ物だけが
         シート・⚙・キーボードの下まで伸びて全画面になる（文書 24 の ML1・D1 の重ねる方式。シートが動いてもキャンバスの大きさは変わらない） -->
    <div class="viewer-stage" bind:this={stageEl}></div>
    {#if zoomPicker}
      <div class="zoom-prompt" role="status">
        拡大したい点をタップ
        <button onclick={() => (zoomPickId = null)}>取消</button>
      </div>
    {:else if pointAdder}
      <div class="zoom-prompt" role="status">
        足す点をタップ
        <button onclick={() => (addingPointsId = null)}>終わる</button>
      </div>
    {/if}
    {#if viewerError}
      <div class="viewer-error" role="alert">
        <p><strong>このブラウザではグラフを描けません</strong>（WebGL を使えません）。</p>
        <p>式の入力・計算した値・保存したグラフや共有リンクの読み込みは、このまま使えます。
          グラフを見るには、ブラウザの設定でハードウェアアクセラレーション（WebGL）を有効にするか、別のブラウザで開いてください。</p>
        <p class="detail">{viewerError}</p>
      </div>
    {/if}
    <!-- どこの断面かの小さな 3D の図（SL7）: 図そのものは Viewer が画面の右下に描く。ここは枠と畳む・開くボタンだけ（図の上の操作はグラフに通す） -->
    {#if insetActive && !viewerError}
      {#if insetOpen}
        <div class="slice-inset" style:width="{insetPx}px" style:height="{insetPx}px" style:right="{INSET_MARGIN}px" style:bottom="{INSET_MARGIN}px">
          <button class="inset-fold" title="どこの断面かの小さな図を畳む" aria-label="どこの断面かの図を畳む" onclick={() => (insetOpen = false)}>−</button>
        </div>
      {:else}
        <button class="inset-open" style:right="{INSET_MARGIN}px" style:bottom="{INSET_MARGIN}px" title="どこの断面かの小さな 3D の図を出す" onclick={() => (insetOpen = true)}>▣ 断面の図</button>
      {/if}
    {/if}
    <!-- マンデルブロ集合の点 c のジュリア集合の小窓（文書 3 の F4）: 図そのものは Viewer が右下に描く。ここは枠・c の値・閉じるボタンと、
         小窓の中のホイール（拡大縮小）・ダブルクリック（元の範囲）を受ける（グラフの視点には渡さない） -->
    <!-- 深い拡大（文書 3 の K1）: 幅・中心・ほかの式を描かない説明。図の上の操作はグラフに通す（押せる物は置かない） -->
    {#if !deepText && deepProgress?.plain && !deepProgress.done}
      <!-- 回数 N の多い脱出時間の図を、ふつうの画面で少しずつ描いている間（文書 8 の区切り。深い拡大の枠と同じ所。押せる物は置かない） -->
      <div class="deep-view" role="status">
        <div class="deep-progress">回数 N が多いので少しずつ描いています {deepProgress.pct ?? 0}%</div>
      </div>
    {/if}
    {#if deepText}
      <div class="deep-view" role="status">
        <div class="deep-head">深い拡大<span class="deep-width">幅 {deepText.width}</span>{#if deepText.iter}<span class="deep-width">{deepText.iter}</span>{/if}</div>
        <div class="deep-center">中心 {deepText.re}<br />{deepText.im} i{#if deepText.long}<span class="deep-digits">（{deepText.digits.toLocaleString()} 桁）</span>{/if}</div>
        <div class="deep-progress">{deepProgressText}</div>
        {#if deepHeavyText}<div class="deep-heavy">{deepHeavyText}</div>{/if}
        <!-- 押せるのは「中心をコピー」だけ（いちばん下の行。上の行が増えても、枠の下端からの位置は変わらない） -->
        <div class="deep-foot">
          <span class="deep-note">深い拡大の間は、フラクタルの式だけを描きます</span>
          <button class="deep-copy" title="中心の座標をすべての桁でコピーする（再生の中心の欄などに貼り付けられます）" onclick={copyDeepCenter}>{deepCopied ? 'コピーしました' : '中心をコピー'}</button>
        </div>
      </div>
    {/if}
    <!-- 複素数の行の、枝を続けた値と逆像（complexBranch.ts）。下の札の上に積むので、出入りしても下の札は動かない -->
    {#snippet complexNotes(it: PlotItem)}
      {@const small = viewerW < 600 || viewerH < 640}
      {@const w = viewerW < 600 ? Math.max(150, Math.min(190, viewerW * 0.42)) : Math.min(viewerW - 16, 360)}
      {#if complexLines && it.complexRow?.probe && !(small && complexPreimage)}
        {#key it.id}
          <BranchCard
            index={items.indexOf(it) + 1}
            width={w}
            {small}
            lines={complexLines}
            probe={it.complexRow.probe}
            around={complexBranchPoints}
            stopped={!!complexGoing?.stop}
            moved={trailPoints(it.complexRow).length > 1}
            none={complexGoing?.none !== undefined}
            span={complexSpan()}
            onMove={(p) => setComplexProbe(it, p, { every: true })}
            onReset={() => restartTrail(it.complexRow!)}
          />
        {/key}
      {/if}
      {#if complexPreimage}
        <PreimageCard width={w} {small} head={complexPreimage.head} note={complexPreimage.note} solutions={complexPreimage.roots} onClose={() => (it.complexRow!.target = undefined)} />
      {/if}
    {/snippet}
    <!-- 複素数の行の［高さ］［写像］［断面］（complexRow.ts）。図の左下に重ねるので、式の一覧は動かない -->
    {#if compare && right && !viewerError}
      <CompareBar {compare} view={ndView} {space} nameOf={ndName} parallel={measured || (perspective === 0 && ndView?.look !== 'lens')} width={viewerW} height={viewerH} spare={compareSpare} turns={ndView?.turns ?? []} onChange={(c) => (compare = c)} onBefore={compareBefore} onPicture={savePicture} onClose={() => (compare = undefined)} />
    {/if}
    {#if ndSix && ndLens && ndView && !isMany(ndView) && !viewerError}
      <NdSix lens={ndLens} half={ndHalf} view={ndView} {space} width={viewerW} height={viewerH} onTurn={setWorldTurn} onClose={() => (ndSix = false)} />
    {/if}
    {#if lineCard && !viewerError}
      {@const { item: lItem, map: lMap, lines: lLines } = lineCard}
      {#key lItem.id}
        <LineImageCard
          index={items.indexOf(lItem) + 1}
          map={lMap}
          lines={lLines}
          rect={lineRect(lItem, lMap)}
          equal={lMap.complex || (lMap.args[0] === 'x' && lMap.args[1] === 'y')}
          stamp={lineStamp(lItem, lMap)}
          width={viewerW}
          height={viewerH}
          values={(points) => lineValues(lItem, lMap, points)}
          {dark}
          onStrokes={(strokes) => setStrokes(lItem, strokes)}
          undo={undoInfo}
          onUndo={undoStep}
          onClose={() => openLines(null)}
        />
      {/key}
    {:else if shadowView && !viewerError}
      {@const { item: sItem, base: sBase, placed: sPlaced } = shadowView}
      {#key sItem.id}
        <ShadowCard
          bind:this={shadowCard}
          index={items.indexOf(sItem) + 1}
          base={sBase}
          axes={space.axes}
          slice={sliceFor(sItem)}
          ranged={space.ranges.flatMap((r, k) => (r && !space.axes.includes(k) ? [k] : []))}
          range={[space.sliceMin, space.sliceMax]}
          ends={sliceEnds}
          placed={sPlaced}
          color={hiddenColorOf(sItem.kind)?.name}
          params={sItem.params.length}
          width={viewerW}
          height={viewerH}
          ask={requestSlicePane}
          relation={sPlaced ? null : shadowRelation(sItem, sBase)}
          letters={complexLetters(currentDefinitions(sItem), space.dims)}
          onSlice={(k, v) => (sItem.slice?.[coordName(k)] !== undefined ? setItemSlice(sItem, coordName(k), v) : setSlice(k, v))}
          onRotation={(r) => setRotation(groupIdOf(sItem), r.map((a) => +((a * 180) / Math.PI).toFixed(6)), rotationOf(sItem).center)}
          rotation={rotationOf(sItem).rotation}
          playing={playing[groupIdOf(sItem)] ?? []}
          rates={ratesIn(groupIdOf(sItem))}
          bound={pairs(rotDims(space.dims)).flatMap(([i, j], k) => (rotationFields(groupIdOf(sItem)).of(rotKey(i, j)).expr !== undefined ? [k] : []))}
          onTurn={(r) => setRotation(groupIdOf(sItem), r, rotationOf(sItem).center)}
          onPlay={(ks) => {
            playing[groupIdOf(sItem)] = ks
            animationChanged()
          }}
          onRates={(r) => setRates(groupIdOf(sItem), r)}
          onMoving={(on) => {
            shadowMoving = on
            refine()
          }}
          state={sItem.shadow}
          onState={(s) => keepShadow(sItem, { ...s, open: true })}
          onClose={() => openShadow(null)}
        />
      {/key}
    {:else if multiCard && !viewerError}
      {@const { item: mItem, source: mSource, row: mRow } = multiCard}
      {#key mItem.id}
        <MultiCard
          index={items.indexOf(mItem) + 1}
          source={mSource}
          row={mRow}
          point={multiPoint(mItem, mSource)}
          range={multiRange(mItem, mSource)}
          defs={multiDefs(mItem, mSource)}
          width={viewerW}
          height={viewerH}
          values={(asks) => multiValues(mItem, mSource, asks)}
          chart={(ask, ts) => {
            void multiReady
            const got = planeValues({ source: ask, defs: multiDefs(mItem, mSource), params: currentParams() }, ts.map((t) => [t, 0]), () => multiReady++)
            return got && 'ok' in got ? got.ok.map((v) => v && v[0]) : null
          }}
          symbolic={(asks) => multiSymbolic(mItem, mSource, asks)}
          onPoint={(p) => setMultiPoint(mItem, mSource, p)}
          onAt={(k, v) => { multiViewOf(mItem)?.onAt(k, v); markMulti(mItem, mSource) }}
          onNorm={(view) => setMultiNorm(mItem, mSource, view)}
          onClose={closeMultiCard}
        />
      {/key}
    {:else if complexItem?.complexRow && complexItem.complexRow.view !== 'color' && !viewerError}
      {@const cItem = complexItem}
      {@const cSource = complexSourceOf(cItem.latex)}
      {#if cSource}
        <div class="complex-dock">
        {@render complexNotes(cItem)}
        {#if cItem.complexRow!.more}
        <ComplexMore
          index={items.indexOf(cItem) + 1}
          more={cItem.complexRow!.more}
          source={cSource}
          rect={complexRect}
          probe={cItem.complexRow!.probe}
          width={viewerW}
          height={viewerH}
          values={(points) => complexValuesOf(cItem, points)}
          onMore={(more) => (cItem.complexRow!.more = more)}
          onProbe={(p) => setComplexProbe(cItem, p)}
        />
        {:else}
        <ComplexCard
          index={items.indexOf(cItem) + 1}
          row={cItem.complexRow!}
          source={cSource}
          rect={complexRect}
          {flat}
          width={viewerW}
          height={viewerH}
          values={(points) => complexValuesOf(cItem, points)}
          onHeight={(height) => setComplexView(cItem, { height })}
          onCompress={(on) => setComplexView(cItem, { compress: on })}
          onTurn4={(turn) => (cItem.complexRow!.turn4 = turn)}
          body={complexBodyOf(cItem)}
          look={() => viewer?.cameraLook()}
          onProbe={(p, jump) => setComplexProbe(cItem, p, { jump })}
          trail={complexGoing?.spots.length ? trailPoints(cItem.complexRow!) : []}
          going={complexGoing?.values ?? []}
          solutions={complexPreimage?.roots ?? []}
          onTarget={(w) => { cItem.complexRow!.target = w }}
          onMap={(patch) => Object.assign(cItem.complexRow!.map, patch)}
          onSection={(patch) => Object.assign(cItem.complexRow!.section, patch)}
          on3d={() => setFlat(false)}
          onMore={() => (cItem.complexRow!.more = newMore())}
        />
        {/if}
        </div>
      {/if}
    {:else if complexItem?.complexRow && complexLines && !viewerError}
      <div class="complex-dock">{@render complexNotes(complexItem)}</div>
    {:else if shadeItem?.complexShadow && !viewerError}
      {@const zItem = shadeItem}
      <div class="complex-dock">
        <ComplexShadowCard
          index={items.indexOf(zItem) + 1}
          shadow={zItem.complexShadow!}
          summary={shadeRead?.id === zItem.id ? shadeRead.summary : null}
          over={shadeRead?.id === zItem.id ? shadeRead.over : null}
          problem={shadeRead?.id === zItem.id ? shadeRead.problem : ''}
          width={viewerW}
          height={viewerH}
          onSide={(side) => changeShade(zItem, { side })}
          onPoint={(at) => changeShade(zItem, { at })}
          onClose={() => setShade(zItem, false)}
        />
      </div>
    {/if}
    {#if juliaItem}
      {@const jItem = juliaItem}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="julia-window"
        style:width="{juliaBox.w}px"
        style:height="{juliaBox.h}px"
        style:right="{juliaBox.right}px"
        style:bottom="{juliaBox.bottom}px"
        title="ジュリア集合 J_c（ホイールで拡大縮小・ダブルクリックで元の範囲）"
        onwheel={juliaWheel}
        ondblclick={() => viewer?.resetJuliaView()}
        onpointerdown={(e) => e.stopPropagation()}
      >
        <span class="julia-c" class:fixed={!!jItem.fractal?.juliaC}>{juliaLabel(juliaShownC)}{jItem.fractal?.juliaC ? '（固定）' : ''}</span>
        <button class="julia-close" title="ジュリア集合の小窓を閉じる" aria-label="ジュリア集合の小窓を閉じる" onclick={() => setFractal(jItem, { julia: false })}>×</button>
      </div>
    {/if}
    <!-- パラメータの平面の小窓（文書 18 の PP1）: 2 つ目の Viewer（自前のキャンバス）を入れ物 pane-canvas に作る。値の札と × は入れ物の外
         （Viewer の dispose が入れ物を空にする）。小窓の中の操作（ドラッグ・ホイール・指の拡大）は小窓の視点だけを動かし、グラフには渡さない -->
    {#if paneOpen}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="julia-window pane-window"
        class:waiting={!paneHostItem && !imageItem && !paneReady(paneShown, paneState)}
        style:width="{paneBoxNow.w}px"
        style:height="{paneBoxNow.h}px"
        style:right={paneBoxNow.right === undefined ? undefined : `${paneBoxNow.right}px`}
        style:left={paneBoxNow.left === undefined ? undefined : `${paneBoxNow.left}px`}
        style:bottom="{paneBoxNow.bottom}px"
        onpointerdown={(e) => e.stopPropagation()}
        ondblclick={paneHome}
      >
        <div class="pane-canvas" bind:this={paneEl}></div>
        <!-- 写した先（文書 25 の FV14b）: 小窓の Viewer に絵を足すだけで、画面には何も置かない -->
        {#if imageItem && paneCtx && viewer}
          {#key imageItem.id}
            <ImagePaneLayer
              bind:this={imageLayer}
              map={imageItem}
              {items}
              main={viewer}
              pane={paneCtx.viewer}
              domain={viewerDomain(true)}
              paneDomain={paneViewDomain()}
              plain={planeOf(space) === 2 && space.flatCoord === undefined && space.axes.every((a, k) => a === k) && space.rotation.every((a) => a === 0)}
              {flat}
              {dark}
              source={engineTextOf(imageItem.latex, imageItem.view)}
              params={currentParams()}
              definitions={currentDefinitions(imageItem)}
              inMain={(it) => placeWant(it) !== 'pane'}
              request={(id) => poiBase.get(id)}
              onInfo={(patch) => untrack(() => { if (imageItem) imageItem.image = patch && { ...imageItem.image, ...patch } || undefined })}
            />
          {/key}
        {/if}
        <!-- 値の札。追従中は「（追従）」。マウスのある端末では「（追従）」の幅を先に取り、入り切りで札の幅が変わらない（PP2）。
             狭い画面の小窓（160 px）は札に収まらないので、札の下に別の札で出す（札・× は動かない） -->
        {#if paneLabelText}<span class="julia-c pane-label">{paneLabelText}{#if !narrowNow && paneHostItem && flat}<span class="pane-follow" class:on={paneFollow}>（追従）</span>{/if}</span>{/if}
        {#if narrowNow && paneFollow}<span class="julia-c pane-follow-tag">追従</span>{/if}
        <button class="julia-close" title={imageItem && !paneHostItem ? '小窓を閉じる（写像の ⚙ の「写した先を小窓に出す」を切る）' : paneHostItem ? '小窓を閉じる（点の ⚙ の「この点で小窓を動かす」を切る）' : '小窓を閉じる（小窓の行を本体に描く。式の ⚙ の「出す場所」でまた出せる）'} aria-label="小窓を閉じる" onclick={closePaneRows}>×</button>
      </div>
    {/if}
    {#if viewer && !flat && region}
      <SightMasks rows={items.filter((it) => it.visible && hasSight(it) && sightOf(it.view))} {viewer} box={domain} rev={sliceRev} base={sliceBase} />
    {/if}
    {#if sightCard && viewer}
      {@const { item: yItem, plot: yPlot, ray: yRay } = sightCard}
      {@const yAt = yItem.view?.[RAY_AT]}
      <SightCard
        index={items.indexOf(yItem) + 1}
        color={yItem.color}
        plot={yPlot.id}
        hidden={/ の値の伝達関数/.test(yPlot.kind ?? '') && !/^陰関数/.test(yPlot.kind ?? '')}
        ray={yRay}
        at={typeof yAt === 'number' && Number.isFinite(yAt) ? yAt : undefined}
        main={viewer}
        box={domain}
        cut={JSON.stringify(cut)}
        base={() => sliceBase(yPlot)}
        rev={sliceRev}
        {dark}
        width={viewerW}
        height={viewerH}
        raised={sliceRows.length > 0 || !!shadowView || !!multiCard || !!complexItem?.complexRow}
        crossing={sliceRows.includes(yItem)}
        onCross={setSliceCross}
        onAt={(v) => setView(yItem, { [RAY_AT]: v })}
        onClose={() => setView(yItem, rayPatch(null))}
      />
    {/if}
    {#if sliceRows.length > 0 && viewer}
      <TripleSlices
        rows={sliceRows}
        main={viewer}
        mainPlane={flat ? (isTilted(flatTiltView) || surfaceView ? undefined : planeOf(space)) : null}
        box={domain}
        names={axisNames.map(prettyName) as [string, string, string]}
        {dark}
        narrow={narrowNow}
        params={sliceParams}
        sizes={{ res: resolution, ires: implicitResolution }}
        thorough={findSmall}
        rev={sliceRev}
        base={sliceBase}
        onCross={setSliceCross}
        onView={(patch) => sliceRows.forEach((it) => setView(it, patch))}
        onClose={() => sliceRows.forEach((it) => setView(it, { [TRIPLE_ON]: undefined }))}
      />
    {/if}
    {#if sphereItem && viewer}
      {@const sItem = sphereItem}
      <SpherePane item={sItem} main={viewer} {dark} box={sphereBoxNow} onClose={() => setView(sItem, { [NORMALS]: undefined })} />
    {/if}
  </main>
  {#if BENCH}
    <pre class="bench-report">{benchText}</pre>
  {/if}

  <!-- 設定: ボタンで項目の一覧を出し、選んだ項目だけを表示する（下までスクロールしなくてよいように） -->
  <div
    class="settings-anchor"
    style:--settings-h="{settingsHeight}px"
  >
    <div class="tool-row">
      <button class="settings-toggle" onclick={() => viewer?.resetCamera()} title="視点を最初の位置に戻す"
        aria-label="視点を最初の位置に戻す"><svg aria-hidden="true" viewBox="0 0 20 20"><path d="M3 8a7 7 0 1 1 1 6M3 3v5h5" /></svg>視点</button>
      <button class="settings-toggle" onclick={() => redrawAll()} title="すべての式を計算し直して描き直す（式が表示されないときに）"
        aria-label="すべての式を計算し直して描き直す"><svg aria-hidden="true" viewBox="0 0 20 20"><path d="M3 8a7 7 0 0 1 13-2l1 2M17 4v4h-4M17 12a7 7 0 0 1-13 2l-1-2M3 16v-4h4" /></svg>再描画</button>
      <button
        class="settings-toggle"
        class:on={settingsOpen}
        onclick={() => (settingsOpen ? closeSettings() : (settingsOpen = true))}
        aria-expanded={settingsOpen}
        title="設定"
      ><svg aria-hidden="true" viewBox="0 0 20 20"><path d="M2 6h3m4 0h9M2 14h9m4 0h3"/><circle cx="7" cy="6" r="2"/><circle cx="13" cy="14" r="2"/></svg>設定</button>
    </div>
    {#if settingsOpen}
      <div class="settings-card" role="dialog" aria-label="設定">
        <div class="card-head">
          {#if settingsCat}
            <button class="back" onclick={() => (settingsCat = null)} aria-label="項目の一覧に戻る">‹</button>
            <span class="card-title">{SETTINGS_CATS.find((c) => c.id === settingsCat)?.label}</span>
          {:else}
            <span class="card-title">設定</span>
          {/if}
          <button class="close" onclick={closeSettings} aria-label="設定を閉じる">×</button>
        </div>
        <div class="card-body">
          <!-- 式で決めている設定の欄の値と誤り（文書 20 の D4・D5）。まとまりの一番下に置く（出入りしても欄・スライダー・ボタンは動かない） -->
          {#snippet settingLines(keys: string[])}
            {#each keys as key (key)}
              {#if fieldExprs[key] !== undefined}
                <FieldExprLine label={ruleOf(key)?.label ?? key} latex={fieldExprs[key]} state={fieldState[key]} onAddSlider={addSliderTop} twoLines />
              {/if}
            {/each}
          {/snippet}
          {#if !settingsCat}
            <div class="cat-list">
              {#each SETTINGS_CATS as c (c.id)}
                <button class="cat" onclick={() => (settingsCat = c.id)}>
                  <span class="cat-icon">{c.icon}</span>
                  <span class="cat-text">
                    <span class="cat-label">{c.label}</span>
                    <span class="cat-desc">{c.desc}</span>
                  </span>
                </button>
              {/each}
            </div>
          {:else if settingsCat === 'dims'}
            <SpacePanel
              {space}
              rangeErrors={spaceRangeErrors}
              onLayout={setLayout}
              onSlice={setSlice}
              onAddSlider={addSliderTop}
              playing={playingSlices}
              onPlaySlice={togglePlaySlice}
              onResetSlice={(k) => {
                stopSlice(k)
                bindField(`slice.${k}`, null)
                setSlice(k, 0)
              }}
              fields={{ of: (key) => fieldBinding(key, (l) => { if (l !== null) stopSlice(Number(key.slice('slice.'.length))) }), onAddSlider: addSliderTop }}
              ends={sliceEnds}
              onResetEnds={() => {
                dropSliceRangeExprs()
                space.sliceMin = SLICE_RANGE[0]
                space.sliceMax = SLICE_RANGE[1]
              }}
            />

          {:else if settingsCat === 'rotate'}
            <div class="group-tabs" role="tablist" aria-label="回転のグループ">
              <button role="tab" class="chip" class:selected={rotTab === GLOBAL_GROUP} aria-selected={rotTab === GLOBAL_GROUP}
                onclick={() => (rotTab = GLOBAL_GROUP)}>全体</button>
              {#each groups as g (g.id)}
                <button role="tab" class="chip" class:selected={rotTab === g.id} aria-selected={rotTab === g.id}
                  onclick={() => (rotTab = g.id)}>{g.name}</button>
              {/each}
              <button class="chip" onclick={() => (rotTab = createGroup(rotTab))} title="新しいグループを作る（今のタブの回転を引き継ぐ）">＋ グループ</button>
            </div>
            {@const tabGroup = groups.find((g) => g.id === rotTab)}
            {#if tabGroup}
              <div class="group-head">
                <input class="group-name" value={tabGroup.name} aria-label="グループの名前"
                  onchange={(e) => renameGroup(tabGroup.id, e.currentTarget.value)} />
                <button class="secondary small" onclick={() => { removeGroup(tabGroup.id); rotTab = GLOBAL_GROUP }}>解散</button>
              </div>
            {/if}
            <p class="note">
              {rotTab === GLOBAL_GROUP
                ? '式は標準では、その式だけの回転で描きます（式の ⚙ →「回転」）。チェックした式は、この全体の回転で一緒に動きます。'
                : '同じグループの式は同じ回転で動きます（同期）。チェックした式がこのグループに入ります。'}
            </p>
            <div class="members">
              {#each plotItems as it (it.id)}
                {@const k = items.indexOf(it)}
                {@const gid = groupIdOf(it)}
                <label class="member">
                  <input type="checkbox" checked={gid === rotTab}
                    onchange={(e) => setItemGroup(it, e.currentTarget.checked ? rotTab : OWN_GROUP)} />
                  <span class="dot" style:background={it.color}></span>
                  <span class="member-name">式 {k + 1}</span>
                  {#if gid !== rotTab}
                    <span class="member-group">（{gid < 0 ? 'この式だけ' : gid === GLOBAL_GROUP ? '全体' : groups.find((g) => g.id === gid)?.name}）</span>
                  {/if}
                </label>
              {/each}
            </div>
            {@const rot = rotationIn(rotTab)}
            <RotationPanel
              dims={space.dims}
              axes={space.axes}
              rotation={rot.rotation}
              center={rot.center}
              onRotate={(r, c) => setRotation(rotTab, r, c)}
              playing={playing[rotTab] ?? []}
              rates={ratesIn(rotTab)}
              onPlay={(k) => togglePlay(rotTab, k)}
              onStop={(ks) => stopPlay(rotTab, ks)}
              trailEnabled={trailGroups.includes(rotTab)}
              onTrail={(enabled) => setTrail(rotTab, enabled)}
              onClearTrail={() => clearTrail(rotTab)}
              fields={rotationFields(rotTab)}
              viewDims={flat ? undefined : ndView?.n}
            />
          {:else if settingsCat === 'coords'}
            <div class="group-tabs" role="tablist" aria-label="座標系">
              {#each coordSystems as c (c.id)}
                <button role="tab" class="chip" class:selected={coordTab === c.id} aria-selected={coordTab === c.id}
                  onclick={() => (coordTab = c.id)}>{c.name}</button>
              {/each}
              <select class="chip add-coord" value="" aria-label="座標系を足す"
                onchange={(e) => {
                  const v = e.currentTarget.value as CoordSystem['preset'] | ''
                  e.currentTarget.value = ''
                  if (v) coordTab = createCoord(v)
                }}>
                <option value="">＋ 座標系を足す</option>
                {#each Object.entries(COORD_PRESETS) as [key, p] (key)}
                  <option value={key}>{p.name}</option>
                {/each}
              </select>
            </div>
            {@const tabCoord = coordSystems.find((c) => c.id === coordTab) ?? coordSystems[0]}
            {#if tabCoord}
              <div class="group-head">
                <input class="group-name" value={tabCoord.name} aria-label="座標系の名前"
                  onchange={(e) => renameCoord(tabCoord.id, e.currentTarget.value)} />
                <button class="secondary small" onclick={() => removeCoord(tabCoord.id)}>削除</button>
              </div>
              <p class="note">チェックした式を、この座標系で描きます（式の ⚙ →「座標系」でも選べます）。</p>
              <div class="members">
                {#each plotItems as it (it.id)}
                  {@const k = items.indexOf(it)}
                  {@const other = coordOf(it)}
                  <label class="member">
                    <input type="checkbox" checked={it.coordSys === tabCoord.id}
                      onchange={(e) => setItemCoord(it, e.currentTarget.checked ? tabCoord.id : undefined)} />
                    <span class="dot" style:background={it.color}></span>
                    <span class="member-name">式 {k + 1}</span>
                    {#if other && other.id !== tabCoord.id}
                      <span class="member-group">（{other.name}）</span>
                    {/if}
                  </label>
                {/each}
              </div>
              <CoordPanel
                sys={tabCoord}
                effective={coordRanges(tabCoord)}
                onFollow={(k, on) => setCoordFollow(tabCoord.id, k, on)}
                onShape={(m, r) => setCoordShape(tabCoord.id, m, r)}
                onNames={(n) => setCoordNames(tabCoord.id, n)}
                onGrid={(g) => setCoordGrid(tabCoord.id, g)}
                onMorph={(v) => setMorph(tabCoord.id, v)}
                playing={playingMorph.includes(tabCoord.id)}
                onPlay={() => togglePlayMorph(tabCoord.id)}
                fields={{
                  of: () => fieldBinding(`coord.${tabCoord.id}.morph`, (l) => { if (l !== null) playingMorph = playingMorph.filter((x) => x !== tabCoord.id) }),
                  onAddSlider: addSliderTop,
                }}
              />
            {:else}
              <p class="note">
                式を極座標・球座標・自作の座標系で描きます。式は x, y, z で書き、それを座標の値（球座標なら半径・z 軸からの角・xy 平面での角）として読みます。
                「移行」のスライダーで、直交座標の見え方となめらかに行き来できます。上のボタンで座標系を足してください。
              </p>
            {/if}
          {:else if settingsCat === 'range'}
            <RegionPanel spec={regionSpec} n={regionN} {flat} half={regionHalf}
              error={typeof regionMade === 'string' ? regionMade : ''} onChange={setRegionSpec}
              turning={ndView && !isMany(ndView) ? ndView.range !== 'screen' : undefined} onTurning={(on) => changeNdView({ range: on ? undefined : 'screen' })}>
            <div class="ranges">
              <!-- 形で端が決まっている座標の欄は出さない（円柱の高さ・式の範囲だけ） -->
              {#each axes.filter((_, i) => !(space.axes[i] in regionEnds(regionSpec))) as a (a)}
                <div class="range-row">
                  <!-- a などのパラメータの式も書ける（文書 20 の PF0。式は欄に出したまま、値は下の 1 行） -->
                  <NumberInput
                    value={domain[`${a}min`]}
                    label="{axisNames[axes.indexOf(a)]} の最小値"
                    onChange={(v) => setBound(`${a}min`, v)}
                    expr={fieldExprs[`domain.${a}min`]}
                    onExpr={(l) => bindField(`domain.${a}min`, l)}
                    exprState={fieldState[`domain.${a}min`]}
                  />
                  <span class="axis">≤ {axisText(axisNames[axes.indexOf(a)])} ≤</span>
                  <NumberInput
                    value={domain[`${a}max`]}
                    label="{axisNames[axes.indexOf(a)]} の最大値"
                    onChange={(v) => setBound(`${a}max`, v)}
                    expr={fieldExprs[`domain.${a}max`]}
                    onExpr={(l) => bindField(`domain.${a}max`, l)}
                    exprState={fieldState[`domain.${a}max`]}
                  />
                </div>
              {/each}
            </div>
            </RegionPanel>
            <!-- 理由や「今の画面」の行より上に置く（出入りしてもボタンが動かない。docs/ui-layout.md） -->
            <button class="secondary range-reset" onclick={resetDomain}
              title="表示範囲を既定（横・奥は -10 〜 10、縦は -6 〜 6）に戻し、画面もその範囲に合わせる">表示範囲をリセット</button>
            {#if flat}
              <!-- 縦の倍率（文書 25 の FV23a） -->
              <div class="range-row aspect-row">
                <span class="axis">縦の倍率 ×</span>
                <NumberInput value={aspect2d} label="縦の倍率" onChange={setAspect2d} />
                <button class="secondary" onclick={fitAspect2d}
                  title="今の横の範囲に映っている図形が、画面の縦いっぱいに入るようにする（表示範囲もその範囲になる）">図形に合わせる</button>
              </div>
              <p class="note">縦の 1 目盛りを、横の何倍の長さで描くか。1 でないときは、円は楕円に、直角は直角でなく見えます</p>
              <!-- 対数の軸（文書 25 の FV23b） -->
              {@const logOk = planeOf(space) === 2 && !surfaceSys() && !tiltActive()}
              <div class="log-row">
                {#each [0, 1] as const as k (k)}
                  <div class="log-axis" role="group" aria-label="{k === 0 ? '横' : '縦'}の軸の目盛り">
                    <span class="axis">{k === 0 ? '横' : '縦'}の軸</span>
                    {#each [false, true] as on (on)}
                      <button class="secondary small" aria-pressed={log2d[k] === on} disabled={!logOk}
                        title={logOk ? (on ? '1・10・100 が同じ間隔に並ぶ目盛りにする（範囲の欄は本当の値のまま）' : '等間隔の目盛りにする') : '対数の軸は、xy 平面の 2D 表示で使えます'}
                        onclick={() => setLogAxis(k, on)}>{on ? '対数' : 'ふつう'}</button>
                    {/each}
                  </div>
                {/each}
              </div>
              <p class="note">対数の軸では 0 以下の所は描けません。べき乗は両方、指数関数は縦だけを対数にすると直線になります</p>
              {#if aspectNote}<p class="error">{aspectNote}</p>{/if}
            {/if}
            {#if domainError}<p class="error">{domainError}</p>{/if}
            <!-- 式で決めている欄の値・誤り（文書 20 の D4・D5）。リセットのボタンより下なので、出入りしてもボタンと欄は動かない -->
            {#if domainExprNote}<p class="error">{domainExprNote}</p>{/if}
            {#each axes as a (a)}
              {#each ['min', 'max'] as const as side (side)}
                {@const key = `domain.${a}${side}`}
                {#if fieldExprs[key] !== undefined}
                  <FieldExprLine
                    label="{prettyName(axisNames[axes.indexOf(a)])} の{side === 'min' ? '最小' : '最大'}"
                    latex={fieldExprs[key]}
                    state={fieldState[key]}
                    onAddSlider={addSliderTop}
                  />
                {/if}
              {/each}
            {/each}
            {#if flat && Object.keys(fieldExprs).some((k) => { const d = domainKeyOf(k); return d !== null && (screenAxes(planeOf(space)) as string[]).includes(d.slice(0, 1)) })}
              <p class="note">2D の画面は、式のパラメータが動くたびに表示範囲に合わせます</p>
            {/if}
            {#if flat && shownRect}
              {@const [h, v] = cycle([0, 1, 2] as const, planeOf(space))}
              <p class="view-now">今の画面: {viewText(shownRect, prettyName(axisNames[h]), prettyName(axisNames[v]), logNow())}</p>
              <button class="secondary" onclick={useViewAsDomain} title="設定の表示範囲の横・縦を、今 2D の画面に映っている範囲にする（3D の箱・⟲ で戻る画面になる）">今の画面を表示範囲にする</button>
            {/if}


          {:else if settingsCat === 'detail'}
            <div class="slider">
              <span>
                曲面の細かさ:
                <EditableValue value={resolution} label="曲面の細かさ" suffix=" × {resolution}" field="resolution"
                  onChange={(v) => { resolution = v; replotAll(0) }} {...settingField('resolution')} />
              </span>
              <input
                type="range"
                disabled={fieldExprs.resolution !== undefined}
                title={fieldExprs.resolution !== undefined ? BOUND_TITLE : undefined}
                aria-label="曲面の細かさ"
                min="20"
                max="400"
                step="10"
                bind:value={resolution}
                onchange={() => replotAll(0)}
              />
            </div>
            <div class="slider">
              <span>
                範囲で重ねる枚数:
                <EditableValue value={space.samples} label="範囲で重ねる枚数" field="space.samples"
                  onChange={(v) => { space.samples = v; replotAll(0) }} {...settingField('space.samples')} />
                {#if rangedCoords.length > 1 && usedSamples(rangedCoords.length, space.samples) < space.samples}<span title="座標 {rangedCoords.length} つの組の数は {MAX_COMBOS} までなので、1 座標の段を減らしています">（実際は {usedSamples(rangedCoords.length, space.samples)}）</span>{/if}
              </span>
              <input
                type="range"
                disabled={fieldExprs['space.samples'] !== undefined}
                title={fieldExprs['space.samples'] !== undefined ? BOUND_TITLE : undefined}
                aria-label="範囲で重ねる枚数"
                min="4"
                max="64"
                step="2"
                bind:value={space.samples}
                onchange={() => replotAll(0)}
              />
            </div>
            <div class="slider">
              <span>
                陰関数・立体の細かさ:
                <EditableValue value={implicitResolution} label="陰関数・立体の細かさ" suffix="³（重いので注意）" field="implicitResolution"
                  onChange={(v) => { implicitResolution = v; replotAll(0) }} {...settingField('implicitResolution')} />
              </span>
              <input
                type="range"
                disabled={fieldExprs.implicitResolution !== undefined}
                title={fieldExprs.implicitResolution !== undefined ? BOUND_TITLE : undefined}
                aria-label="陰関数・立体の細かさ"
                min="20"
                max="200"
                step="10"
                bind:value={implicitResolution}
                onchange={() => replotAll(0)}
              />
            </div>
            <label class="check-row">
              <input type="checkbox" checked={findSmall} onchange={(e) => { findSmall = e.currentTarget.checked; replotAll(0) }} />
              陰関数の細かい図形を念入りに探す（遅くなる）
            </label>
            <p class="note">格子より小さい図形（小さい球・細い輪など）は、オフでもある程度探して細かく描きます。オンにすると、探す手間と細かさの上限を上げます。</p>
            {@render settingLines(['resolution', 'space.samples', 'implicitResolution'])}


          {:else if settingsCat === 'look'}
            <div class="slider">
              <span>視点を動かしている間の画質:</span>
              {#each MOTION_MODES as m (m.mode)}
                <label class="check-row">
                  <input type="radio" name="motion-mode" checked={motionMode === m.mode} onchange={() => setMotionMode(m.mode)} />
                  {m.label}
                </label>
              {/each}
              <!-- 説明は 3 つを同じ所に重ね、選んだものだけ見せる（一番長い説明の高さを保ち、選び直しても下の項目が動かない。docs/ui-layout.md） -->
              <span class="note motion-notes">
                {#each MOTION_MODES as m (m.mode)}
                  <span class:shown={m.mode === motionMode} aria-hidden={m.mode !== motionMode}>{m.note}</span>
                {/each}
              </span>
            </div>
            <div class="slider">
              <span>
                4次元の遠近感:
                <EditableValue value={depth4()} label="4次元の遠近感" suffix={depth4() === 0 ? '%（なし: 平行な射影）' : '%'}
                  field="space.perspective" onChange={setDepth4} {...settingField('space.perspective')} />
              </span>
              <input
                type="range"
                disabled={fieldExprs['space.perspective'] !== undefined}
                title={fieldExprs['space.perspective'] !== undefined ? BOUND_TITLE : undefined}
                aria-label="4次元の遠近感"
                min="0"
                max="100"
                step="1"
                value={depth4()}
                oninput={(e) => setDepth4(e.currentTarget.valueAsNumber)}
              />
              <span class="note">w などの奥にある部分ほど小さく描く。4D 以上の表示では軸も一緒に縮む。3D 表示では軸と目盛りは縮まないので、最初は 0% で、4D とは別の値になる</span>
            </div>
            <div class="slider">
              <span>
                遠近感:
                <EditableValue value={perspective} label="遠近感" suffix={perspective === 0 ? '%（平行投影）' : '%'} field="perspective"
                  onChange={(v) => { perspective = v; setMeasuring(false); viewer?.setPerspective(cameraStrength()) }} {...settingField('perspective')} />
              </span>
              <input
                type="range"
                disabled={fieldExprs.perspective !== undefined}
                title={fieldExprs.perspective !== undefined ? BOUND_TITLE : undefined}
                aria-label="遠近感"
                min="0"
                max="100"
                step="1"
                bind:value={perspective}
                oninput={() => { setMeasuring(false); viewer?.setPerspective(cameraStrength()) }}
              />
            </div>
            <div class="buttons">
              <button class="secondary" onclick={() => viewer?.resetCamera()}>視点をリセット</button>
              <button class="secondary" onclick={() => (dark = !dark)}>{dark ? '明るい背景' : '暗い背景'}</button>
            </div>
            {@render settingLines(['space.perspective', 'perspective'])}

          {:else if settingsCat === 'control'}
            {#snippet modeCard(mode: 'A' | 'B', title: string, rows: [string, string][])}
              <label class="mode-card" class:selected={controlMode === mode}>
                <span class="mode-head">
                  <input type="radio" name="control-mode" checked={controlMode === mode} onchange={() => (controlMode = mode)} />
                  {title}
                </span>
                <span class="mode-rows">
                  {#each rows as [k, v] (k)}
                    <span class="mode-key">{k}</span><span>{v}</span>
                  {/each}
                </span>
              </label>
            {/snippet}
            {@render modeCard('A', '操作 A（標準）', [
              ['左ドラッグ', '回転'],
              ['右ドラッグ', '平行移動'],
              ['Shift + 左ドラッグ', '平行移動'],
              ['ホイール・中ドラッグ', '拡大縮小（B と同じ動き。中ドラッグは押した位置に向かう）'],
            ])}
            {@render modeCard('B', '操作 B（Google Earth 風）', [
              ['左ドラッグ', '平行移動'],
              ['右ドラッグ', '押した位置を中心に、上下で縮小・拡大、左右で回転'],
              ['左を2回押してドラッグ', '押した位置を中心に回転（視点は動かさない）'],
              ['Shift + 左ドラッグ', '押した位置を中心に回転（視点は動かさない）'],
              ['Ctrl（⌘）+ 左ドラッグ', 'その場から見回す'],
              ['ホイール', '拡大縮小'],
              ['中ドラッグ', '平行移動'],
            ])}
            <p class="note">パソコンのマウスの操作だけが変わります（スマホの指の操作は同じ）。</p>
            <label class="check-row">
              <input type="checkbox" checked={pick2d} onchange={(e) => setPickSetting('2d', e.currentTarget.checked)} />
              2D でグラフを押したら値と注目する点を出す
            </label>
            <label class="check-row">
              <input type="checkbox" checked={pick3d} onchange={(e) => setPickSetting('3d', e.currentTarget.checked)} />
              3D でグラフを押したら値と注目する点を出す
            </label>
            <p class="note">
              オンにすると、曲線・曲面を押した所に印と座標が出ます。y = f(x)・z = f(x, y) の式では、極大・極小・零点などの点も灰色の印で出て、押すと種類と座標が出ます。
              2D では、式の欄に入るとその式の点が出て、マウスで点に乗ると札が薄く出ます。2D は標準でオン、3D はタッチで操作すると印が出て見づらいので標準はオフです（このブラウザに覚えます）。
            </p>
            <label class="check-row">
              <input type="checkbox" checked={exactValues} onchange={(e) => setExactValues(e.currentTarget.checked)} />
              厳密値を計算する
            </label>
            <p class="note">
              オンにすると、定数の式の右下に厳密値（√2、π²/6 など）を出します。厳密値は別の計算担当で計算し、別の方法で計算した値と照らし合わせてから出します。
              見つからないときは何も出しません（このブラウザに覚えます）。
            </p>
          {:else if settingsCat === 'cut'}
            {#if flat}<p class="note">2D 表示では使えません</p>{/if}
            <label class="check-row" class:disabled={flat}>
              <input type="checkbox" checked={cut.enabled} onchange={(e) => setCut({ enabled: e.currentTarget.checked })} />
              立体を平面で切って、切り口を見る
            </label>
            {#if cut.enabled}
              <div class="cut-axes" role="group" aria-label="切る向き">
                {#each [0, 1, 2] as const as k (k)}
                  <button
                    class="secondary"
                    class:selected={cut.axis === k}
                    onclick={() => {
                      const [lo, hi] = [
                        [domain.xmin, domain.xmax],
                        [domain.ymin, domain.ymax],
                        [domain.zmin, domain.zmax],
                      ][k]
                      // 位置を式で決めていれば、同じ式の値を新しい軸の位置にする（外さない。文書 20 の 6 章）。表示範囲の外なら同じくそろえる
                      const st = fieldState['cut.pos']
                      const from = fieldExprs['cut.pos'] !== undefined && st && 'value' in st ? st.value : cut.pos
                      setCut({ axis: k, pos: Math.min(hi, Math.max(lo, from)) })
                    }}>{prettyName(axisNames[k])} = 一定</button
                  >
                {/each}
              </div>
              <div class="slider">
                <span>
                  位置: {prettyName(axisNames[cut.axis])}
                  <EditableValue
                    value={cut.pos}
                    prefix="= "
                    format={(v) => String(Number(v.toPrecision(4)))}
                    label="切り口の位置"
                    onChange={(v) => setCut({ pos: v })}
                    {...settingField('cut.pos')}
                  />
                </span>
                <input
                  type="range"
                  min={cutRange[0]}
                  max={cutRange[1]}
                  step={(cutRange[1] - cutRange[0]) / 200}
                  value={cut.pos}
                  disabled={fieldExprs['cut.pos'] !== undefined}
                  title={fieldExprs['cut.pos'] !== undefined ? BOUND_TITLE : undefined}
                  aria-label="切り口の位置"
                  oninput={(e) => setCut({ pos: e.currentTarget.valueAsNumber })}
                />
              </div>
              <div class="buttons">
                <button class="secondary" onclick={() => setCut({ flip: !cut.flip })}>
                  {cut.flip ? `${prettyName(axisNames[cut.axis])} ≥ ${Number(cut.pos.toPrecision(4))} を表示中` : `${prettyName(axisNames[cut.axis])} ≤ ${Number(cut.pos.toPrecision(4))} を表示中`}（反対側にする）
                </button>
              </div>
              <p class="note">
                立体（陰関数・範囲で重ねた立体・媒介変数3つの立体）の切り口はふたをして塗ります。陰関数は、式の両側のうち表示範囲の中で狭いほうを中身とします
              </p>
              {@render settingLines(['cut.pos'])}
            {/if}


          {:else if settingsCat === 'save'}
            <p class="note">
              式と設定は、グラフごとにこのブラウザに自動で保存されます。次にサイトを開くと、最後に開いたグラフが開きます。
              共有リンクには、グラフのすべての式と設定が入ります（サーバーには送りません）。リンクを開いた人の一覧には、新しいグラフとして入ります。
            </p>
            <div class="buttons">
              <button class="secondary" onclick={() => { closeSettings(); openGraphs() }}>グラフの一覧</button>
              <button class="secondary" onclick={copyShareLink}>共有リンクをコピー</button>
              <button class="secondary" onclick={resetAll}>最初の状態に戻す</button>
            </div>
            {#if shareMessage}<p class="note">{shareMessage}</p>{/if}


          {:else if settingsCat === 'help'}
            <div class="help">
              <ul>
                <li>陽関数: <code>z = x^2 - y^2</code>（<code>z =</code> は省略可）、<code>y = sin(x) z</code> なども可</li>
                <li>陰関数: <code>x^2 + y^2 + z^2 = 4</code>、<code>sin x + sin y + sin z = 0</code></li>
                <li>曲線: <code>(cos t, sin t, t/4)</code>（t を使う。範囲は式の下で指定）</li>
                <li>
                  複素平面: <code>e^(it)</code> のように、座標を使わず t（または u, v）だけの式は、値を複素平面（横 = 実部、奥 = 虚部）に描く（単位円）。
                  式の下の帯［縦の軸］で t・|f|・arg f を縦にとれる（らせん）。<code>1 + 2i</code> や複素数のパラメータ <code>c</code>、<code>c^2</code> は複素平面の点になる
                </li>
                <li>曲面: <code>(u cos v, u sin v, u)</code>（u と v を使う）</li>
                <li>掛け算の <code>*</code> は省略可: <code>2xy</code>, <code>x sin(y)</code></li>
                <li>定数: <code>pi</code>, <code>e</code>, <code>i</code>（虚数単位）</li>
                <li>
                  関数: sin cos tan sec csc cot arcsin arccos arctan sinh cosh tanh arcsinh arccosh arctanh exp ln log sqrt cbrt（実数の立方根: <code>cbrt(-8) = -2</code>。<code>{'\\sqrt[3]{x}'}</code> も同じ。<code>x^(1/3)</code> は複素数の主値） abs
                floor ceil round sign Re Im conj arg、2つの引数: mod min max nCr nPr、整数の関数: gcd lcm totient（オイラーの φ）modinv（合同式の逆元）stirling（第 2 種スターリング数）isprime（素数なら 1）、階乗: <code>n!</code>
              </li>
              <li>
                特殊関数（すべて複素数で使えます。数式キーボードの「特殊」タブにすべてあり、◀ ▶ でページをめくれます。「f(x)」「特殊」「∑∫∈」「行列」「abc」はページ名を押すと目次が開きます）
                <ul>
                  <li>ガンマ系: gamma(z)（Γ）, gamma(a, z)（上側不完全）, gammaP(a, z), gammaQ(a, z), loggamma, beta(a, b), beta(z, a, b), betaRegularized(z, a, b), digamma（psi, ψ）, polygamma(n, z), pochhammer(a, n), binomial(n, k)</li>
                  <li>ゼータ系: zeta(s)（ζ）, zeta(s, a)（フルヴィッツ）, polylog(s, z)（Li）, dirichletEta(s)</li>
                  <li>誤差関数・積分: erf, erfc, erfi, dawson, fresnelS, fresnelC, Ei, En(n, z), li, Si, Ci, Shi, Chi, sinc</li>
                  <li>ベッセル系: besselJ(ν, z), besselY, besselI, besselK, hankelH1, hankelH2, sphericalJ(n, z), sphericalY, airyAi(z), airyBi, airyAiPrime, airyBiPrime</li>
                  <li>直交多項式: legendreP(n, x), legendreP(n, m, x), hermiteH(n, x), laguerreL(n, x), laguerreL(n, a, x), chebyshevT(n, x), chebyshevU, gegenbauerC(n, a, x), jacobiP(n, a, b, x), sphericalHarmonicY(l, m, θ, φ)</li>
                  <li>超幾何関数: hyp0F1(b, z), hyp1F1(a, b, z), hyp2F1(a, b, c, z), hypU(a, b, z)</li>
                  <li>楕円系（m = k²）: ellipticK(m), ellipticE(m), ellipticE(φ, m), ellipticF(φ, m), ellipticPi(n, m), ellipticPi(n, φ, m), jacobiSN(u, m), jacobiCN, jacobiDN</li>
                  <li>その他: lambertW(z)（productLog）, lambertW(k, z)（第 k 枝）</li>
                </ul>
              </li>
                <li>複素数の結果が実数でない点は描かれません</li>
                <li>
                入力欄は数式の見た目のまま編集できます。<code>/</code> で分数、<code>^</code> でべき乗、<code>pi</code> →
                π、<code>sqrt</code> → √ に自動で変わります
              </li>
              <li>入力欄に入ると数式用のキーボードが出ます。右上に三角があるキーは、長押しして候補まで指を滑らせ、離すと入力できます（例：＝ で不等号、sin で arcsin・sinh、π で e・i・∞）。キーの名前はマウスを重ねるか長押しで確認できます</li>
              <li>「f(x)」の newton は、先に別の行で <code>f(z)=z^3-1</code> などを定義し、<code>newton(f,20)</code> の形で 2D 表示にします。⇥ で次の空欄へ進みます。引数の段の 1 を長押しすると 2〜9 も入ります。</li>
              <li>
                4次元以上: 「次元」を増やすと座標 w、w₂、w₃… が使えます（4次元目が w、5次元目が w₂。w₁ と書くと w と同じ）。
                表示する3つの座標を選び、残りはスライダーで固定した断面を描きます
              </li>
              <li>
                添字: 文字の後ろに数字を打つと添字になります（<code>w2</code> → w₂、<code>t10</code> → t₁₀）。
                「abc」でも x₂ キーで添字を付けられます。「変数」では t の長押しで t₁〜t₈ を選べます
              </li>
              <li>
                多変数: 媒介変数は t₁, t₂, t₃, t₄, … といくつでも使えます（8個まで）。4つ以上のときは、
                媒介変数を2つずつ動かした面（残りは範囲の両端に固定）をたくさん描いて形を表します。
                例: <code>(t1, t2, t3, t4)</code> は4次元の立方体の面 24 枚。⚙ の「中の面」で、中を通る面も描けます
              </li>
              <li>
                範囲で重ねる: 座標を「範囲」にするか、パラメータの「範囲で重ねる」を押すと、その範囲で動かしたときに
                図形が通る領域（曲面 → 立体、曲線 → 曲面）を描きます
              </li>
              <li>
                回転: 中心の点と、座標の組（xy, xw など）ごとの角度で図形を回せます。▶ で回し続けます。
                「4次元の遠近感」を上げると、w の奥にある部分ほど小さく描きます
              </li>
              <li>
                リスト: <code>(t, [-1,1], [-1,1], [-1,1])</code> や <code>x^2 + y^2 + z^2 = [1, 4, 9]</code>
                のように書くと、組み合わせの数だけまとめて描きます
              </li>
              <li>立体: <code>((3 + t cos v) cos u, (3 + t cos v) sin u, t sin v)</code>（u, v, t の3つを使う）</li>
              <li>2D 表示: グラフ右上の「3D」を押すと 2D になり、真上から見た平面に描きます（もう一度押すと 3D）（z = f(x, y) は値の塗り分け）</li>
              <li>
                見せ方: 式のすぐ下のボタンで替えます。<code>w = x^2 + y^2 - z^2</code> は［透かし］［切り欠き］［粒］で値を色に、<code>x^2 + y^2 + z^2 + w^2 = 4</code> は［断面］［通過範囲］［両方］。
                ［ℂ］は座標を複素数にします（実数の図の外にある解も見えます）。［射影］は、複素数の解の実部がとりうる範囲を薄く重ね、選んだ点に対応する虚部をすべて表示します
              </li>
              <li>媒介変数は t（曲線）、u と v（曲面）、または t₁ と t₂。組 (…) の外では t, u, v もパラメータにできます</li>
              <li>
                パラメータ: <code>a=1</code> と書くとスライダーになり、ほかの式で <code>a</code> を使えます。
                「複素数」を押すと、複素平面の上で点を動かして値を決められます
              </li>
              <li>
                数学の記法（数式キーボードの「∑∫∈」のタブに、雛形があります。◀ ▶ で「微積」「積分」「範囲」「ベクトル」「微分の種類」「微分形式」「方程式」「数論」「漸化式」「集合」「極限・上限」「論理・定義」「分割とリーマン和」「測度」のページ）
                <ul>
                  <li>関数: <code>f(x) = x^2</code> と定義して <code>z = f(x) - f(y)</code>。合成 <code>(f∘g)(x)</code>、導関数 <code>f′(x)</code>、逆関数 <code>y = f^(-1)(x)</code></li>
                  <li>微積: <code>Σ</code>・<code>Π</code>（中身は直後の項）、<code>d/dx</code>・<code>∂/∂x</code>、差分 <code>Δₓ</code>、場合分け</li>
                  <li>積分: 範囲の次元で並べてあります。1 次元は定積分 <code>∫ₐᵇ f dx</code>（区間）と線積分（曲線）。範囲は下付きだけでも書けます: <code>∫_A f dx</code> の下に <code>[0, 1]</code>・<code>0 ≤ x ≤ 1</code>・<code>[0,1]∪[2,3]</code>・集合の名前（<code>Σ</code>・<code>Π</code> も <code>k ∈ A</code>・<code>1 ≤ k ≤ 9</code>。上の枠は空のままでよい）、2 次元は 2 重積分 <code>∬_D f dA</code>（平面の領域）と面積分（曲面）、3 次元は 3 重積分 <code>∭_V f dV</code>。線積分・面積分は、定積分・2 重積分の範囲を曲がった曲線・曲面に広げたもので、それぞれスカラー場 <code>f ds</code>・<code>f dS</code>（長さ・面積で足す）とベクトル場 <code>F · dr</code>・<code>F · dS</code>（接線・法線の成分を足す。向きで符号が変わる）があります。範囲は「範囲」のページの雛形で、集合 <code>{'{(x, y) | x² + y² = 1}'}</code> でも媒介変数表示 <code>{'{(cos t, sin t) | 0 ≤ t ≤ 2π}'}</code> でも書けます。積分の記号はどれで書いてもよく、式の下に、範囲と被積分関数から判定した「何の積分か」が出ます</li>
                  <li>ベクトルと行列: 組は列ベクトル。行列の積・<code>det</code>・逆行列・転置・<code>ker A</code>・<code>Im A</code>（像）。行列の中にカーソルを置くと、行・列を追加・削除するバーが出ます（Enter で行、<code>,</code> で列、空の行で ⌫ で消す）。行列の定義の行の ⚙ →「座標系」で、線形変換の座標系にできます</li>
                  <li>ベクトル場: <code>(-y, x, 0)</code>・<code>∇f</code>・<code>∇×F</code> は矢印で描きます（⚙ で矢印の数・流線）</li>
                  <li>常微分方程式: <code>x′ = 10(y - x), y′ = x(28 - z) - y, z′ = xy - 8z/3</code>（独立変数 t）、<code>y′ = x - y</code>（傾きの場も）、<code>y″ + y = 0</code>。初期値は式の下の欄（リストで何本も）</li>
                  <li>数列: <code>a_(n+1) = a_n/2 + 1</code> と初項 <code>a_1 = 8</code>。式の中では <code>a_(10)</code>。<code>|z_(20)| = 2</code>（z_(n+1) = z_n² + x + iy）でマンデルブロ集合の縁</li>
                  <li>集合と論理: <code>&#123;(x, y, z) | x^2 + y^2 ≤ 1, z ≥ 0&#125;</code>、<code>∧ ∨ ¬ ⇒ ∩ ∪ ∖ ∈</code>、ℤ・ℕ、<code>⋃</code>・<code>⋂</code></li>
                  <li>∃・∀・max（近似が混ざる）: <code>∃a ∈ [0, 1], x^2 + y^2 + (z - a)^2 = 1</code>、<code>z = max_(t ∈ [0, 1]) sin(xt) y</code></li>
                  <li>名前: ギリシャ文字 <code>α</code>・アクセント <code>x̂</code>・書体 <code>𝒜</code> もスライダーの名前にできます。小さな記号: <code>≡ (mod n)</code>・<code>mod</code>・<code>⊥</code>・<code>∥</code>・共役 <code>z^∗</code>・<code>gcd</code>・<code>lcm</code></li>
                </ul>
              </li>
              <li>式の欄でエンター（⏎）を押すと、すぐ下に新しい式を追加します。左端の番号をつまんで上下にドラッグすると並べ替えられます</li>
              <li>式の ⚙ ボタンで、色・格子線・回転を式ごとに変えられます。回転は標準では式ごとに別々で、「全体と同じ」やグループを選ぶと、同じものを選んだ式が一緒に回ります（同期）</li>
                <li>マウスの操作は「⚙ 設定」→「マウス操作」で、操作 A（標準: 左ドラッグで回転、右ドラッグで移動）と操作 B（Google Earth 風）を切り替えられます。右上の「⟲ 視点」で最初の視点に戻ります</li>
              </ul>

            </div>
          {/if}
        </div>
      </div>
    {/if}
  </div>
  {#if flat}
    <div class="flat-mode" role="radiogroup" aria-label="2D 表示の描き方">
      <button role="radio" aria-checked={!flatSlice} class:selected={!flatSlice}
        title="3次元の図形を、真上から平面へ射影して描く。z = f(x, y) は値で塗り分ける"
        onclick={() => setFlatSlice(false)}>投影</button>
      <button role="radio" aria-checked={flatSlice} class:selected={flatSlice}
        title="縦の座標 = 一定の平面で切って、図形と交わる線を描く（z = f(x, y) なら等高線 f = c。平面と位置は下で選ぶ）"
        onclick={() => setFlatSlice(true)}>切り口</button>
    </div>
    <FlatSliceBar
      names={axisNames.map(prettyName) as [string, string, string]}
      plane={surfaceView ? surfaceView.st.plane : planeOf(space)}
      pos={flatLive ?? (surfaceView ? surfaceView.st.pos[surfaceView.st.plane] : positionOf(space))}
      range={flatRangeView}
      slice={flatSlice || paintShown}
      playing={playingFlat}
      speed={flatSpeed}
      onPlane={setFlatPlane}
      onPos={(c) => setFlatPos(c)}
      onPlay={toggleFlatPlay}
      onSpeed={(v) => (flatSpeed = v)}
      onReset={() => {
        stopFlatPlay()
        bindField(flatFieldKey(), null)
        setFlatPos(surfaceView ? startPosition(flatRangeView) : 0)
      }}
      fields={{ of: () => fieldBinding(flatFieldKey(), (l) => { if (l !== null) stopFlatPlay() }), onAddSlider: addSliderTop }}
      resetTo={surfaceView ? startPosition(flatRangeView) : 0}
      coordOptions={coordSystems.map((c) => ({ id: c.id, name: c.name }))}
      coordId={surfaceView ? surfaceView.sys.id : null}
      onCoord={setFlatCoord}
      coordNames={surfaceView ? surfaceView.names : null}
      swapped={surfaceView ? surfaceView.st.swap[surfaceView.st.plane] : false}
      onSwap={setFlatSwap}
      note={surfaceView && surfaceNoVertical ? `この曲面は ${surfaceView.names[surfaceView.st.plane]} によりません` : ''}
      distortion={surfaceView ? surfaceDistortion : ''}
      unrollShown={surfaceUnrollable}
      unrolled={!!surfaceView && surfaceView.st.unroll !== false}
      onUnroll={toggleUnroll}
      tiltShown={flatSlice && !surfaceView}
      tilt={flatTiltView}
      tiltPlaying={playingTilt}
      onTilt={(t) => setFlatTilt(t)}
      onTiltPlay={toggleTiltPlay}
      onTiltReset={() => {
        stopTiltPlay()
        setFlatTilt([0, 0])
      }}
      planeText={planeTextView}
      planeTextUser={space.flatPlaneText !== undefined}
      {planeError}
      onPlaneText={applyPlaneText}
      compact={narrowNow}
    />
  {/if}
  <button
    class="mode-toggle"
    onclick={() => setViewDims(flat ? 3 : 2)}
    title={flat ? '今は 2D 表示。押すと 3D に切り替わります' : `今は ${ndView?.n ?? 3}D 表示。押すと 2D（真上から見た平面）に切り替わります`}
    aria-label={flat ? '2D 表示（押すと 3D へ）' : `${ndView?.n ?? 3}D 表示（押すと 2D へ）`}
  >
    <!-- 今の表示の名前（押した先ではない。2026-12-27） -->
    {flat ? '2D' : `${ndView?.n ?? 3}D`}
  </button>
  {#if ndOrigin}
    <OriginList told={ndOrigin.told} now={ndNow} movable={ndMove !== null} moved={ndBefore !== null} onGo={goOrigin} onBack={backOrigin} stages={originStages} place={placeOrigins} />
  {/if}
  <NdMode {flat} view={ndView} {space} onDims={setViewDims} {measuring} onMeasure={(on) => setMeasuring(on)} onPeek={() => setMeasuring(!peeking, true)} onLook={(look) => { setMeasuring(false); changeNdView({ look }) }} onRange={(range) => changeNdView({ range })} lens={ndLens} half={ndHalf} onPlane={(p) => (ndPlane = p)} onDepth={(depth) => changeNdView({ depth, ...(ndView?.second === depth ? { second: observedAxes(space, ndView.n, ndView.depth)[3] } : {}) })} onSecond={(second) => { if (second !== undefined) setMeasuring(false); changeNdView({ second, ...(second !== undefined ? { look: 'lens' as const } : {}) }) }} onStrength={(stage, v) => { setMeasuring(false); changeNdView(stage === 1 ? { strength: v } : { strength2: v }) }} onMix={changeDepthMix} onEye={(eye) => changeNdView({ eye: Object.fromEntries(Object.entries(eye).filter(([, a]) => a !== 0)) })} onHome={() => { ndPlane = null; changeNdView({ turn: undefined, eye: undefined }) }} onTurn={setWorldTurn} onEqual={equalizeAxes} onMany={changeMany} onSliceAt={setSliceAt} onTour={() => (ndTourOpen = true)} onSix={() => (ndSix = true)} comparing={!!compare} onCompare={() => (compare = compare ? undefined : { v: 1, with: ndView && !measured && ndView.look === 'lens' ? 'look' : 'flat' })} covered={(ndSix || !!lineCard) && viewerW < NARROW_SIX} />
  {#if ndTourOpen && ndView && !isMany(ndView) && !flat}
    <NdTour view={ndView} {space} distance={ndLens?.distance ?? 0} second={ndLens?.second} ranges={ndView.range === 'screen' ? undefined : ndRanges} points={ndSamples} onView={(change) => ('turn' in change ? changeNdView(change) : ndView && (ndView = { ...ndView, ...change }))} onMoving={(on) => { ndTouring = on; if (on) viewer?.setBusy(true); else refine() }} onClose={() => (ndTourOpen = false)} />
  {/if}
</div>

<style>
  .app {
    --ink: light-dark(#08665d, #75dace);
    --gutter: light-dark(#edf3f2, #262e30);
    --hover: light-dark(#e6f2ef, #263938);
    --sidebar-width: clamp(300px, var(--panel-w, 380px), 70vw);
    display: grid;
    grid-template-columns: var(--sidebar-width) 1fr;
    height: 100dvh;
  }
  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid var(--border);
    background: var(--panel);
  }
  .panel-resizer {
    position: absolute;
    top: 0;
    right: -4px;
    bottom: 0;
    z-index: 5;
    width: 8px;
    cursor: col-resize;
    touch-action: none;
  }
  .panel-resizer:hover,
  .panel-resizer.active {
    background: color-mix(in srgb, var(--accent, #2f6fb5) 35%, transparent);
  }
  .panel-workspace {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    --settings-bottom: var(--keyboard-h);
  }
  .panel-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    /* PC: 画面上の数式キーボードに隠れる分、下まで送れるようにする */
    padding-bottom: var(--keyboard-h);
  }
  .panel-body:has(:global(.row-settings)) {
    visibility: hidden;
    overflow-y: hidden;
  }
  .title {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  .grip {
    display: none;
  }
  h1, .graphs-btn, .settings-toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  h1 {
    margin: 0;
    font-size: 17px;
    letter-spacing: -0.04em;
  }
  h1 svg {
    width: 26px;
    color: var(--ink);
  }
  .graphs-btn svg, .settings-toggle svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  :is(.graphs-btn, .settings-toggle, .add, .mode-toggle):focus-visible {
    outline: 2px solid var(--ink);
    outline-offset: 2px;
  }
  .graph-title {
    flex: 1;
    min-width: 0;
    font: inherit;
    font-size: 13px;
    color: var(--muted);
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 3px 6px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .graphs-btn.undo-delete, .graphs-btn.undo-redo {
    color: var(--ink);
    background: var(--hover);
  }
  .graphs-btn.undo-delete {
    justify-content: center;
    min-width: 108px;
  }
  .graphs-btn.undo-delete:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .graphs-btn {
    flex-shrink: 0;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    padding: 4px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
    cursor: pointer;
  }
  .graphs-btn:hover {
    background: var(--hover);
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .add-row {
    position: relative;
    flex-wrap: wrap;
    display: flex;
    gap: 5px;
    margin: 8px 16px;
  }
  /* 4 つを 1 段に収める（狭ければ次の段へ） */
  .add-row .add {
    padding: 8px 6px;
    font-size: 13px;
    white-space: nowrap;
  }
  .add-row .add:not(:first-child) {
    flex: 0 0 auto;
  }
  .folder {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 6px 4px 2px;
    border-bottom: 1px solid var(--border);
    background: var(--gutter);
  }
  .folder.dragging {
    position: relative;
    z-index: 2;
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.2);
  }
  /* フォルダの並べ替えのつまみ（#271）。式のつまみと同じ ⋮⋮ */
  .folder-grip {
    position: relative;
    flex: none;
    width: 14px;
    padding: 6px 0;
    text-align: center;
    font-size: 9px;
    letter-spacing: -2px;
    color: var(--muted);
    opacity: 0.7;
    cursor: grab;
    touch-action: none; /* ドラッグ中に画面がスクロールしないように */
    user-select: none;
    border-radius: 4px;
  }
  .folder-grip:hover {
    background: var(--hover);
  }
  .folder-grip:active {
    cursor: grabbing;
  }
  /* 指: 見た目は小さいまま、当たり判定を 44 × 44 px 以上に広げる（透明な余白） */
  @media (pointer: coarse) {
    .folder-grip {
      width: 32px;
    }
    .folder-grip::before {
      content: '';
      position: absolute;
      left: -6px;
      right: -6px;
      top: 50%;
      height: 44px;
      transform: translateY(-50%);
    }
    /* 広げた当たり判定が隣の ▾ にかかっても、▾ を押せるように */
    .folder .fold {
      position: relative;
      z-index: 1;
    }
  }
  .fold,
  .folder-btn {
    flex: none;
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font-size: 15px;
    cursor: pointer;
  }
  .fold:hover,
  .folder-btn:hover {
    background: var(--hover);
    color: var(--text);
  }
  .folder-name {
    flex: 1;
    min-width: 0;
    padding: 3px 6px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: var(--text);
    font-size: 14px;
    font-weight: 600;
  }
  .folder-name:hover,
  .folder-name:focus {
    border-color: var(--border-strong);
    background: var(--bg);
    outline: none;
  }
  .folder-count {
    flex: none;
    font-size: 12px;
    color: var(--muted);
  }
  .folder-count.has-error {
    color: var(--error);
  }
  .matrix-grid {
    flex-basis: 100%;
    display: grid;
    grid-template-columns: repeat(6, 28px);
    gap: 3px;
    justify-content: end;
    padding: 4px 0;
  }
  .matrix-grid .cell {
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 3px;
    background: var(--bg);
    cursor: pointer;
  }
  .matrix-grid .cell.on {
    background: var(--accent);
    border-color: var(--accent);
  }
  .matrix-grid .label {
    grid-column: 1 / -1;
    text-align: center;
    font-size: 12px;
    color: var(--muted);
  }
  .add {
    display: block;
    flex: 1;
    padding: 8px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: none;
    color: var(--text);
    font-size: 14px;
    cursor: pointer;
  }
  .add:first-child {
    background: var(--ink);
    color: var(--panel);
    font-weight: 600;
    border-color: transparent;
  }
  .add:first-child:hover {
    background: color-mix(in srgb, var(--ink) 85%, var(--text));
  }
  .add:hover {
    background: var(--hover);
  }
  /* 設定（グラフの右上の ⚙ から開くカード） */
  .settings-anchor {
    position: fixed;
    top: 12px;
    right: 88px;
    z-index: 20;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }
  .tool-row {
    display: flex;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.06);
  }
  .settings-toggle {
    height: 34px;
    padding: 0 clamp(6px, 2.4vw, 12px);
    border: none;
    background: transparent;
    color: var(--text);
    font-weight: 600;
    cursor: pointer;
  }
  .settings-toggle + .settings-toggle { border-left: 1px solid var(--border) }
  .settings-toggle:first-child { border-radius: 5px 0 0 5px }
  .settings-toggle:last-child { border-radius: 0 5px 5px 0 }
  .settings-toggle:hover, .mode-toggle:hover { background: var(--hover) }
  /* 開いているとき: 塗りつぶす（式の ⚙ と同じ見せ方） */
  .settings-toggle.on {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
  }
  .settings-card {
    position: absolute;
    top: 44px;
    right: -76px;
    width: min(380px, calc(100vw - 24px));
    max-height: calc(100dvh - 68px - var(--keyboard-h));
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--panel);
    box-shadow: 0 6px 28px rgb(0 0 0 / 0.2);
    overflow: hidden;
  }
  .card-head {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 8px 8px 14px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }
  .card-title {
    flex: 1;
    font-weight: 600;
    font-size: 14px;
  }
  .back,
  .close {
    width: 30px;
    height: 30px;
    border: none;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font-size: 20px;
    line-height: 1;
    cursor: pointer;
  }
  .back {
    margin-left: -8px;
  }
  .back:hover,
  .close:hover {
    background: var(--hover);
  }
  .card-body {
    overflow-y: auto;
    padding: 10px 14px 14px;
  }
  .cat-list {
    display: grid;
    gap: 4px;
  }
  .cat {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
    border: none;
    border-radius: 8px;
    background: none;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .cat:hover {
    background: var(--hover);
  }
  .cat-icon {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border-radius: 7px;
    background: var(--hover);
    font-size: 15px;
    flex-shrink: 0;
  }
  .cat-text {
    display: grid;
  }
  .cat-label {
    font-size: 14px;
    font-weight: 600;
  }
  .cat-desc {
    font-size: 11px;
    color: var(--muted);
  }
  .group-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 8px;
  }
  .chip.selected {
    border-color: #2d70b3;
    background: var(--hover);
    font-weight: 600;
  }
  .group-head {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .group-name {
    flex: 1;
    min-width: 0;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-size: 13px;
  }
  .secondary.small {
    padding: 4px 10px;
    font-size: 12px;
  }
  .mode-card {
    display: grid;
    gap: 6px;
    padding: 10px 12px;
    margin-bottom: 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    cursor: pointer;
  }
  .mode-card.selected {
    border-color: #2d70b3;
    background: var(--hover);
  }
  .mode-head {
    display: flex;
    align-items: center;
    gap: 6px;
    font-weight: 600;
    font-size: 14px;
  }
  .mode-rows {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 10px;
    font-size: 12px;
    color: var(--muted);
  }
  .mode-key {
    color: var(--text);
    white-space: nowrap;
  }
  .members {
    display: grid;
    gap: 2px;
    margin: 4px 0 10px;
    max-height: 160px;
    overflow-y: auto;
  }
  .member {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  .member-group {
    font-size: 11px;
    color: var(--muted);
  }
  .ranges {
    display: grid;
    gap: 6px;
  }
  .range-reset {
    margin-top: 8px;
  }
  .view-now {
    margin: 8px 0 4px;
    font-size: 0.9em;
    opacity: 0.8;
  }
  .range-row {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 8px;
  }
  .aspect-row {
    grid-template-columns: auto 1fr auto;
    margin-top: 10px;
  }
  .log-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 20px;
    margin-top: 10px;
  }
  .log-axis {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .log-axis button[aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 12%, transparent);
  }
  .axis {
    font: 14px var(--mono);
    color: var(--muted);
  }
  .slider {
    display: grid;
    gap: 4px;
    margin: 14px 0;
    font-size: 13px;
    color: var(--muted);
  }
  .chip {
    padding: 5px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg);
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
  }
  .chip:hover {
    background: var(--hover);
  }
  .note {
    font-size: 11px;
  }
  .motion-notes {
    display: grid;
  }
  .motion-notes > span {
    grid-area: 1 / 1;
    visibility: hidden;
  }
  .motion-notes > span.shown {
    visibility: visible;
  }
  .buttons {
    display: flex;
    gap: 8px;
  }
  .secondary {
    padding: 6px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    cursor: pointer;
  }
  .error {
    color: var(--error);
    font-size: 12px;
    margin: 6px 0 0;
  }
  .check-row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    margin: 8px 0;
  }
  .cut-axes {
    display: flex;
    gap: 6px;
    margin-top: 8px;
  }
  .secondary.selected {
    border-color: var(--accent, #2d70b3);
    background: var(--hover);
    font-weight: 600;
  }
  .help {
    font-size: 13px;
    color: var(--muted);
  }
  .help ul {
    padding-left: 18px;
    margin: 0;
    line-height: 1.7;
  }
  code {
    font-family: var(--mono);
    background: var(--hover);
    padding: 0 4px;
    border-radius: 4px;
  }
  .viewer {
    position: relative;
    overflow: hidden;
    min-height: 0;
  }
  /* キャンバスの入れ物（Viewer の container）。PC では main.viewer と同じ所。中身で main.viewer の大きさが決まらないよう、流れの外に置く */
  .viewer-stage {
    position: absolute;
    inset: 0;
  }
  /* どこの断面かの小さな図（SL7）の枠。中身は WebGL で描く（枠の中の操作はグラフに通す） */
  .slice-inset {
    position: absolute;
    z-index: 2;
    box-sizing: border-box;
    border: 1px solid var(--border-strong);
    pointer-events: none;
  }
  .inset-fold {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--muted);
    font-size: 14px;
    line-height: 16px;
    cursor: pointer;
    pointer-events: auto;
  }
  /* ジュリア集合の小窓（文書 3 の F4）の枠。中身は WebGL で描く。枠の中のホイール・ダブルクリックは小窓が受ける */
  /* 深い拡大（文書 3 の K1）: グラフの左下。押せる物は無いので、操作はグラフに通す */
  .choosing-zoom :global(canvas) { cursor: crosshair !important; }
  .zoom-prompt {
    position: absolute; left: 50%; top: 56px; transform: translateX(-50%); z-index: 5;
    display: flex; align-items: center; gap: 10px; padding: 5px 10px; border-radius: 10px;
    background: #163d60; color: white; white-space: nowrap; font-size: 13px; pointer-events: none;
  }
  .zoom-prompt button { pointer-events: auto; padding: 5px 8px; color: white; background: transparent; border: 1px solid #fffa; border-radius: 6px; }
  .deep-view {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 2;
    max-width: min(420px, calc(100% - 16px));
    max-height: 40%;
    overflow: hidden;
    padding: 4px 8px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--panel) 85%, transparent);
    color: var(--text);
    font-size: 12px;
    line-height: 17px;
    pointer-events: none;
    font-variant-numeric: tabular-nums;
  }
  .deep-head {
    font-weight: 600;
  }
  .deep-width {
    margin-left: 8px;
    font-weight: normal;
  }
  .deep-center {
    word-break: break-all;
  }
  /* 深い拡大を GPU で描く進み具合（文書 3 の K3）。いつも 1 行 */
  .deep-progress {
    white-space: nowrap;
  }
  .deep-note {
    opacity: 0.7;
  }
  /* 中心の桁数・重さの知らせ（文書 3 の K4） */
  .deep-digits {
    margin-left: 4px;
    opacity: 0.7;
  }
  .deep-heavy {
    color: var(--warn, #b26a00);
  }
  /* 説明と「中心をコピー」（押せるのはこのボタンだけ。枠のほかの所の操作はグラフに通す）。ボタンの幅は文字が変わっても同じ */
  .deep-foot {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .deep-copy {
    pointer-events: auto;
    flex: none;
    min-width: 8.5em; /* 「コピーしました」が入る幅 */
    padding: 0 6px;
    font-size: 11px;
    line-height: 18px;
  }
  .complex-dock {
    position: absolute;
    left: 8px;
    bottom: 8px;
    z-index: 3;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    pointer-events: none;
  }
  .complex-dock > :global(*) {
    pointer-events: auto;
  }
  .julia-window {
    position: absolute;
    z-index: 2;
    box-sizing: border-box;
    border: 1px solid var(--border-strong);
    touch-action: none;
  }
  /* パラメータの平面の小窓（文書 18 の PP1）: 枠は F4 の小窓と同じ。中の入れ物いっぱいに 2 つ目の Viewer のキャンバス */
  .pane-window {
    overflow: hidden;
    background: var(--panel);
  }
  /* 3D 表示で、小窓に出せる種類の行かがまだ分からない間（文書 25 の FV14a） */
  .pane-window.waiting {
    visibility: hidden;
  }
  .pane-canvas {
    position: absolute;
    inset: 0;
  }
  .julia-c {
    position: absolute;
    left: 2px;
    top: 2px;
    max-width: calc(100% - 30px);
    padding: 1px 5px;
    border-radius: 4px;
    background: color-mix(in srgb, var(--panel) 85%, transparent);
    color: var(--text);
    font-size: 11px;
    line-height: 16px;
    pointer-events: none;
    font-variant-numeric: tabular-nums;
  }
  /* 小窓の値の札（文書 18 の PP2）: 1 行に収め（狭い画面で 2 行にしない）、「（追従）」はマウスのある端末だけ場所を取る */
  .pane-label {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pane-follow {
    visibility: hidden;
  }
  .pane-follow.on {
    visibility: visible;
  }
  @media (hover: none) {
    .pane-follow {
      display: none;
    }
  }
  .julia-c.pane-follow-tag {
    top: 22px;
  }
  .julia-close {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--muted);
    font-size: 14px;
    line-height: 16px;
    cursor: pointer;
  }
  .inset-open {
    position: absolute;
    z-index: 2;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--muted);
    font-size: 12px;
    cursor: pointer;
  }
  .conflict {
    position: fixed;
    top: 12px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 900;
    width: min(560px, calc(100vw - 32px));
    padding: 12px 16px;
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    border: 1px solid #d9822b;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
  }
  .conflict p {
    margin: 0 0 8px;
  }
  .sample-notice {
    position: fixed;
    top: 12px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 890;
    width: min(560px, calc(100vw - 32px));
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    border: 1px solid #2d70b3;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
  }
  .undo-note {
    position: fixed;
    top: 62px; /* 上のボタンの列の下 */
    left: 50%;
    transform: translateX(-50%);
    z-index: 891;
    max-width: calc(100vw - 32px);
    padding: 8px 14px;
    border-radius: 8px;
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--border-strong);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
    font-size: 13px;
    pointer-events: none;
  }
  .sample-notice p {
    flex: 1;
    margin: 0;
  }
  .sample-notice button {
    flex: none;
  }
  .conflict-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .viewer-error {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 8px;
    max-width: 520px;
    margin: auto;
    padding: 24px 16px;
    color: var(--text);
    line-height: 1.6;
  }
  .viewer-error p {
    margin: 0;
  }
  .viewer-error .detail {
    font-size: 12px;
    opacity: 0.6;
    word-break: break-word;
  }
  /* 2D / 3D の切り替え（グラフの右上） */
  .flat-mode {
    position: fixed;
    top: 56px;
    right: 12px;
    display: flex;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    overflow: hidden;
    background: var(--panel);
    z-index: 5;
  }
  .flat-mode button {
    padding: 8px 12px;
    border: none;
    background: none;
    color: var(--muted);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  .flat-mode button.selected {
    background: var(--hover);
    color: var(--text);
  }
  .mode-toggle {
    position: fixed;
    top: 12px;
    right: 40px;
    z-index: 5;
    min-width: 40px;
    height: 36px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px 0 0 6px;
    background: var(--panel);
    color: var(--text);
    font-weight: 600;
    cursor: pointer;
    box-shadow: 0 2px 5px rgb(0 0 0 / 0.06);
  }

  /* 幅が狭いときは下に式の一覧を置く。横向きで高さが限られるときは、式とグラフを横に並べる。 */
  @media (max-width: 560px), (max-width: 720px) and (min-height: 501px) {
    /* スマホ: 設定はグラフを隠さないよう、下から出るシートにする（式の一覧の上に重ねる） */
    .settings-card {
      position: fixed;
      top: auto;
      left: 0;
      right: 0;
      bottom: var(--keyboard-h);
      width: auto;
      height: var(--settings-h);
      max-height: none;
      border-radius: 14px 14px 0 0;
      box-shadow: 0 -3px 14px rgb(0 0 0 / 0.10);
    }
    .app {
      display: block;
    }
    .panel-resizer {
      display: none;
    }
    /* main.viewer は見えている所（枠・札の置き場）。キャンバスの入れ物だけをシート・⚙・キーボードの下まで伸ばして全画面にする
       （文書 24 の ML1・D1。高さは main.viewer + --graph-bottom = 窓の高さで、シートが動いても変わらない。隠れた高さは Viewer に渡す） */
    .viewer {
      position: fixed;
      inset: 0 0 var(--graph-bottom) 0;
      overflow: visible;
    }
    .viewer-stage {
      bottom: calc(-1 * var(--graph-bottom));
    }
    .panel {
      position: fixed;
      left: 0;
      right: 0;
      bottom: var(--keyboard-h);
      z-index: 10;
      height: var(--sheet-h);
      border-right: none;
      border-radius: 14px 14px 0 0;
      box-shadow: 0 -3px 14px rgb(0 0 0 / 0.10);
      /* キーボードを閉じる瞬間に bottom と height が別々にアニメーションして跳ねないようにする。 */
      transition: none;
      overflow: hidden;
    }
    .panel-body {
      padding-bottom: 0; /* シートごとキーボードの上に乗せている */
    }
    .panel-workspace {
      --settings-bottom: 0px;
    }
    .title {
      position: relative;
      padding: 22px 16px 12px;
      touch-action: none; /* ドラッグ中に画面がスクロールしないように */
      cursor: grab;
      user-select: none;
    }
    .grip {
      display: block;
      position: absolute;
      top: 8px;
      left: 50%;
      width: 40px;
      height: 5px;
      margin-left: -20px;
      border-radius: 3px;
      background: var(--border-strong);
    }
  }
  /* ベンチマーク（?bench=1）の結果。左上に重ねる */
  .bench-report {
    position: fixed;
    top: 8px;
    left: 8px;
    z-index: 1000;
    max-width: min(900px, calc(100vw - 16px));
    max-height: 45vh;
    overflow: auto;
    margin: 0;
    padding: 8px 10px;
    font-size: 11px;
    line-height: 1.35;
    background: rgba(255, 255, 255, 0.92);
    color: #1f1f24;
    border: 1px solid #ccc;
    border-radius: 6px;
    white-space: pre;
  }
</style>
