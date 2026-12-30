// 分野ごとの見方（文書 25）のサンプル。機能ごとのファイルに「欄の題名 → サンプル」を書くと、samples.ts がその欄の終わりに足す
// （samples.ts とこのファイルは触らない）
import type { Sample, SampleGroup } from '../../samples.ts'
import { SAMPLES as CLIP_CAPS } from './clipCaps.ts'
import { SAMPLES as RANDOM } from './random.ts'
import { SAMPLES as DATA } from './data.ts'
import { SAMPLES as EVOLVE } from './evolve.ts'
import { SAMPLES as EVOLVE2 } from './evolve2.ts'
import { SAMPLES as STEPS } from './steps.ts'
import { SAMPLES as TABLE } from './table.ts'
import { SAMPLES as ACT } from './act.ts'
import { SAMPLES as AMOEBAS } from './amoebas.ts'
import { SAMPLES as STATES } from './states.ts'
import { SAMPLES as VECTOR_ODE } from './vectorOde.ts'
import { SAMPLES as SIGNAL } from './signal.ts'
import { SAMPLES as SOUND } from './sound.ts'
import { SAMPLES as FRAME } from './frame.ts'
import { SAMPLES as CELLS } from './cells.ts'
import { SAMPLES as FAMILY } from './family.ts'
import { SAMPLES as GRID } from './grid.ts'
import { SAMPLES as FIGURE } from './figure.ts'
import { SAMPLES as QUOTIENT } from './quotient.ts'
import { SAMPLES as CURVE_ENDS } from './curveEnds.ts'
import { SAMPLES as PARTITION } from './partition.ts'
import { SAMPLES as CHAIN } from './chain.ts'
import { SAMPLES as TENSOR_USES } from './tensorUses.ts'
import { SAMPLES as PERMUTATION } from './permutation.ts'
import { SAMPLES as NETWORKS } from './networks.ts'
import { SAMPLES as CHOICE } from './choice.ts'
import { SAMPLES as DARBOUX } from './darboux.ts'
import { SAMPLES as RIEMANN } from './riemann.ts'
import { SAMPLES as INTEGRALS } from './integrals.ts'
import { SAMPLES as MEASURE } from './measure.ts'
import { SAMPLES as NETLIMIT } from './netlimit.ts'
import { SAMPLES as NEIGHBORHOOD } from './neighborhood.ts'
import { SAMPLES as DISC } from './disc.ts'
import { SAMPLES as SINGULAR } from './singular.ts'
import { SAMPLES as GERM } from './germ.ts'
import { SAMPLES as VARIETIES } from './varieties.ts'
import { SAMPLES as CUTS } from './cuts.ts'
import { SAMPLES as AROUND_ZEROS } from './aroundZeros.ts'
import { SAMPLES as ZEROS } from './zeros.ts'
import { SAMPLES as ND_STAGES } from './ndStages.ts'
import { SAMPLES as LINE_IMAGES } from './lineImages.ts'
import { SAMPLES as APPROACH } from './approach.ts'
import { SAMPLES as PATHS_AND_EDGES } from './pathsAndEdges.ts'
import { SAMPLES as EXPANSION } from './expansion.ts'
import { SAMPLES as SET_FAMILY } from './setFamily.ts'
import { SAMPLES as PLANE } from './plane.ts'
import { SAMPLES as SET_MATH } from './setMath.ts'
import { SAMPLES as SET_QUANTITIES } from './setQuantities.ts'
import { SAMPLES as LINE_TOPOLOGY } from './lineTopology.ts'
import { SAMPLES as LOG_AXES } from './logAxes.ts'
import { SAMPLES as IMAGE_PANE } from './imagePane.ts'
import { SAMPLES as COMPLEX_MAP } from './complexMap.ts'
import { SAMPLES as COMPLEX_SETS } from './complexSets.ts'
import { SAMPLES as SET_OF_SETS } from './setOfSets.ts'
import { SAMPLES as UNIVERSE } from './universe.ts'
import { SAMPLES as SET_LIMITS } from './setLimits.ts'
import { SAMPLES as SPREAD } from './spread.ts'
import { SAMPLES as SUBSPACES } from './subspaces.ts'
import { SAMPLES as TENSOR_PICTURE } from './tensorPicture.ts'
import { SAMPLES as ELIMINATION } from './elimination.ts'
import { SAMPLES as DECOMPOSE } from './decompose.ts'
import { SAMPLES as SUPREMUM } from './supremum.ts'
import { SAMPLES as EVIDENCE } from './evidence.ts'
import { SAMPLES as LIMIT_VALUES } from './limitValues.ts'
import { SAMPLES as WORDED } from './wordedProperties.ts'
import { SAMPLES as SURFACE_GEOMETRY } from './surfaceGeometry.ts'
import { SAMPLES as CONSTRUCT } from './construct.ts'
import { SAMPLES as CONVEXITY } from './convexity.ts'
import { SAMPLES as DEFINITION_PAIRS } from './definitionPairs.ts'
import { SAMPLES as CONVERGENCE } from './convergence.ts'
import { SAMPLES as TEXTBOOK_REST } from './textbookRest.ts'
import { SAMPLES as TEXTBOOK_SECOND } from './textbookSecond.ts'
import { SAMPLES as TIME_FREQUENCY } from './timeFrequency.ts'
import { SAMPLES as JOINT } from './joint.ts'
import { SAMPLES as TRANSPORT } from './transport.ts'
import { SAMPLES as PLANE_TRANSFORM } from './planeTransform.ts'
import { SAMPLES as PARTIAL_SUMS } from './partialSums.ts'
import { SAMPLES as TRIPLE_SLICES } from './tripleSlices.ts'
import { SAMPLES as SIGHT } from './sight.ts'
import { SAMPLES as VALUE_LOGIC } from './valueLogic.ts'
import { SAMPLES as ALGEBRA } from './algebra.ts'
import { SAMPLES as ELEMENTS } from './elements.ts'
import { SAMPLES as NOT_LINEAR } from './notLinear.ts'
import { SAMPLES as RINGS } from './rings.ts'
import { SAMPLES as QUOTIENT_REST } from './quotientRest.ts'
import { SAMPLES as STRUCTURES } from './structures.ts'
import { SAMPLES as GROUPS } from './groups.ts'
import { SAMPLES as CUBE } from './cube.ts'
import { SAMPLES as WALSH } from './walsh.ts'
import { SAMPLES as TRUTH_FORMS } from './truthForms.ts'
import { SAMPLES as TAIL_BOUNDS } from './tailBounds.ts'
import { SAMPLES as ORDER } from './order.ts'
import { SAMPLES as SET_ALGEBRA } from './setAlgebra.ts'
import { SAMPLES as FUZZY } from './fuzzy.ts'
import { SAMPLES as TRANSITIONS } from './transitions.ts'
import { SAMPLES as WAVEFORM } from './waveform.ts'
import { SAMPLES as MODAL } from './modal.ts'
import { SAMPLES as EDGE_BITS } from './edgeBits.ts'
import { SAMPLES as DEFINITIONS } from './definitions.ts'
import { SAMPLES as TEXTBOOK_VALUES } from './textbookValues.ts'
import { SAMPLES as DETERMINANTS } from './determinants.ts'
import { SAMPLES as AXIOMS } from './axioms.ts'
import { SAMPLES as EXTERIOR } from './exterior.ts'
import { SAMPLES as TENSOR_RANKS } from './tensorRanks.ts'
import { SAMPLES as TENSORS } from './tensors.ts'
import { SAMPLES as TENSOR_FIELDS } from './tensorFields.ts'
import { SAMPLES as EXTERIOR_PICTURES } from './exteriorPictures.ts'
import { SAMPLES as AREAS } from './areas.ts'
import { SAMPLES as CLIFFORD } from './clifford.ts'
import { SAMPLES as PRODUCTS } from './products.ts'
import { SAMPLES as FROM_KEYS } from './fromKeys.ts'
import { SAMPLES as CANONICAL } from './canonical.ts'
import { SAMPLES as VECTOR_CALCULUS } from './vectorCalculus.ts'
import { SAMPLES as FORMS } from './forms.ts'
import { SAMPLES as FORM_PICTURES } from './formPictures.ts'
import { SAMPLES as FORM_REGIONS } from './formRegions.ts'
import { SAMPLES as COMPLEX_FORMS } from './complexForms.ts'
import { SAMPLES as MATRIX_FORMS } from './matrixForms.ts'
import { SAMPLES as CLOSED_FORMS } from './closedForms.ts'
import { SAMPLES as CHANCE } from './chance.ts'
import { SAMPLES as CHANCE_EXPANSIONS } from './chanceExpansions.ts'
import { SAMPLES as PROCESSES } from './processes.ts'
import { SAMPLES as CONDITION_MAPS } from './conditionMaps.ts'
import { SAMPLES as MATRIX_LANGUAGE } from './matrixLanguage.ts'
import { SAMPLES as TAYLOR_TERMS } from './taylorTerms.ts'
import { SAMPLES as MATRIX_INTEGRAL } from './matrixIntegral.ts'
import { SAMPLES as HISTORIES } from './histories.ts'
import { SAMPLES as BOOL_FINISH } from './boolFinish.ts'
import { SAMPLES as MATRIX_FAMILY } from './matrixFamily.ts'
import { SAMPLES as SPACES } from './spaces.ts'
import { SAMPLES as KERNEL } from './kernel.ts'
import { SAMPLES as OPERATORS } from './operators.ts'
import { SAMPLES as LINEAR_THEOREMS } from './linearTheorems.ts'
import { SAMPLES as LINEAR_REST } from './linearRest.ts'
import { SAMPLES as MAPPINGS } from './mappings.ts'
import { SAMPLES as FIBRES } from './fibres.ts'
import { SAMPLES as SHORTHAND } from './shorthand.ts'
import { SAMPLES as UNBOUNDED } from './unbounded.ts'
import { SAMPLES as HOMOTOPY } from './homotopy.ts'
import { SAMPLES as OPENED } from './opened.ts'
import { SAMPLES as SHARED_INDEX } from './sharedIndex.ts'
import { SAMPLES as LESSONS } from './lessons.ts'
import { SAMPLES as ANTIDERIVATIVES } from './antiderivatives.ts'
import { SAMPLES as POLYNOMIALS } from './polynomials.ts'
import { SAMPLES as MOTION } from './motion.ts'

/** 旧い欄の題名（samples.ts の OLD_SAMPLE_GROUPS の title）→ 足すサンプル。画面の欄は placement.ts が決める */
export type ViewSamples = Record<string, Sample[]>

const ALL: readonly ViewSamples[] = [CLIP_CAPS, TAYLOR_TERMS, RANDOM, DATA, EVOLVE, STEPS, TABLE, ACT, AMOEBAS, STATES, SIGNAL, SOUND, FRAME, CELLS, FAMILY, GRID, FIGURE, QUOTIENT, CURVE_ENDS, PARTITION, CHOICE, DARBOUX, RIEMANN, INTEGRALS, MEASURE, NETLIMIT, SET_FAMILY, PLANE, EVOLVE2, SET_MATH, SET_QUANTITIES, LINE_TOPOLOGY, LOG_AXES, IMAGE_PANE, COMPLEX_MAP, COMPLEX_SETS, SET_OF_SETS, UNIVERSE, TEXTBOOK_VALUES, SET_LIMITS, SPREAD, NEIGHBORHOOD, APPROACH, PATHS_AND_EDGES, SUBSPACES, SURFACE_GEOMETRY, CONVEXITY, TIME_FREQUENCY, JOINT, CONVERGENCE, TRANSPORT, PLANE_TRANSFORM, PARTIAL_SUMS, CHAIN, TRIPLE_SLICES, CONSTRUCT, SUPREMUM, DISC, DEFINITION_PAIRS, EVIDENCE, WORDED, LIMIT_VALUES, TEXTBOOK_SECOND, PERMUTATION, NETWORKS, ELIMINATION, DECOMPOSE, TEXTBOOK_REST,
  // ブール代数とその拡張（文書 32）
  VALUE_LOGIC, ALGEBRA, STRUCTURES, GROUPS, ELEMENTS, NOT_LINEAR, RINGS, QUOTIENT_REST, CUBE, WALSH, ORDER, SET_ALGEBRA, FUZZY, TRANSITIONS, WAVEFORM, MODAL, EDGE_BITS, BOOL_FINISH,
  // 不定積分の曲線の族
  ANTIDERIVATIVES,
  // 写像の宣言・写像の集まり・添字の付いた族（文書 42 の ST3・ST2）
  MAPPINGS,
  // 像の 1 点に来る元の点
  FIBRES,
  // 文字の元の写像・Log・直交する部分空間（文書 42 の ST1・ST10）
  SHORTHAND,
  // 無限の側（文書 42 の ST9）
  UNBOUNDED,
  // 基本群・ホモロジー群・弱収束
  HOMOTOPY,
  // 添字の共有・素数ごとの大きさ・体の埋め込み
  SHARED_INDEX,
  // 定義の棚（文書 31 の LF8）
  DEFINITIONS,
  // 行列式の定理（文書 35 の DT2）
  DETERMINANTS,
  // 性質だけで決めた写像（文書 35 の DT3）
  AXIOMS,
  EXTERIOR, EXTERIOR_PICTURES, AREAS,
  // テンソルの階数と分解
  TENSOR_RANKS,
  // 添字つきのテンソル（core/src/tensors.rs）
  TENSORS, TENSOR_FIELDS,
  // クリフォード代数の積（文書 40 の EA6）
  CLIFFORD,
  // 構造定数で決める積・対称性での分け方
  PRODUCTS,
  FROM_KEYS,
  // 固有値・標準形・行列の関数（文書 37 の LN4）
  CANONICAL,
  // ベクトル解析（文書 36 の RG2）
  VECTOR_CALCULUS,
  // 微分形式（文書 39 の WF0〜WF2b）
  FORMS, COMPLEX_FORMS,
  // 微分形式の図（文書 39 の WF5）
  FORM_PICTURES,
  FORM_REGIONS,
  // 微分形式の応用（文書 39 の WF7）
  MATRIX_FORMS, CLOSED_FORMS,
  // 条件つきの平均・確率微分方程式（文書 36 の RG1）
  CHANCE,
  CHANCE_EXPANSIONS,
  // 確率の不等式
  TAIL_BOUNDS,
  PROCESSES,
  // 条件で決める写像（文書 36 の RG5）
  CONDITION_MAPS,
  // 行列の式の書き方（文書 37 の LN1）
  MATRIX_LANGUAGE,
  EXPANSION,
  // 値が行列の積分と、積の積分（文書 41 の CG6）
  MATRIX_INTEGRAL,
  // 順序と履歴を忘れない展開（道の反復積分・遅れの積・順番のある指数・遠くから見た電荷）
  HISTORIES,
  // 0・1 の関数の 4 つの展開
  TRUTH_FORMS,
  // 大きさが文字 n の行列（文書 37 の LN2）
  MATRIX_FAMILY,
  // 空間と写像（文書 37 の LN5）
  SPACES,
  // 数列・多項式・関数の作用素（文書 37 の LN7）
  KERNEL,
  OPERATORS,
  // 線型代数の定理のつながり（文書 37 の LN8）
  LINEAR_THEOREMS,
  // 線型代数の続き（文書 37 の LN9）
  LINEAR_REST,
  // 2 枚の行列を混ぜる図・成分の格子
  TENSOR_PICTURE,
  // 特異点のほどき・絡み目
  SINGULAR, GERM, SIGHT,
  VARIETIES,
  CUTS,
  AROUND_ZEROS,
  ZEROS,
  // 5 次元から 2 段で透視する
  ND_STAGES, LINE_IMAGES,
  // 足した番号を開いて見る
  OPENED,
  // テンソルを使う題材: 状態の分割・応力・ひずみ・注意の重み
  TENSOR_USES,
  // 教材の図（上端を動かす・両辺を並べる・収束する範囲）
  LESSONS, POLYNOMIALS,
  // 複素の時間・経路の変形・随伴族の曲面・複素ベクトルの回転
  MOTION,
  VECTOR_ODE,
]

/** 今の欄の終わりに、機能のサンプルを足した欄の並び */
export function withViewSamples(groups: SampleGroup[]): SampleGroup[] {
  return groups.map((g) => {
    // ▶・小さなグラフ・注が式の下に出るので、フォルダは開いておく。スライダーの ▶ が無い例は、絵の ▶ を始める
    const more = ALL.flatMap((s) => s[g.title] ?? []).map((s) => ({ openFolder: true, playFrames: s.play === undefined, ...s }))
    return more.length > 0 ? { ...g, samples: [...g.samples, ...more] } : g
  })
}

/** 欄に足した、機能のサンプルの数。欄の数のテスト（sampleTopics.test.ts・samples.test.ts）はこの分を引いて数えるので、機能のサンプルを足しても直さなくてよい */
export function viewSampleCount(title: string): number {
  return ALL.reduce((n, s) => n + (s[title]?.length ?? 0), 0)
}

/** 欄の題名の書き間違い（どの欄にも入らないサンプル。views.test.ts が空かを見る） */
export function strayTitles(groups: SampleGroup[]): string[] {
  return ALL.flatMap((s) => Object.keys(s)).filter((t) => !groups.some((g) => g.title === t))
}
