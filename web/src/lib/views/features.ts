// 分野ごとの見方の機能（文書 25）の名前と、行がどの機能の行かの見分け。⚙ の項目・式の下の欄（panels.ts）を出す行を決める。
// 部品（.svelte）を読み込まないので、テストからも使える
import type { PlotItem } from '../types'
import { isMapRow } from '../imagePane.ts'
import { isDataLatex, isSpreadShow } from './spreadLanes.ts'
import { isPairRow, isRandomCurve } from './jointRow.ts'
import { neighborhoodKind } from './neighborhoodRow.ts'
import { isConstructRow } from './constructRow.ts'
import { supremumKind } from './supremumRow.ts'
import { isEvidenceRow } from './evidenceRow.ts'
import { isApproximation } from './convergence.ts'
import { isPowerSeries } from './disc.ts'
import { isPartialSum } from './partialSums.ts'
import { isChainRow } from '../chainView.ts'
import { matrixViews } from '../subspacesView.ts'
import { isSurfaceRow } from './sphere.ts'
import { isFlowRow } from './flowRow.ts'
import { canSlice } from '../tripleSlices.ts'
import { hasSight } from '../sight.ts'
import { VIEW_NAMES } from './viewNames.ts'
import { isBinaryRow } from './fuzzyView.ts'
import { isEquationRow } from './sdeRow.ts'
import { isManyLimit } from './approachPaths.ts'
import { isTensorPictureRow } from './tensorPicture.ts'
import { expansionKind } from './expansionRows.ts'
import { isFibreRow } from './fibreRow.ts'
import { isGermRow } from './germRow.ts'
import { isTaylorRow } from './taylorTerms.ts'
import { isOpenable, isPlainTable } from './openedRow.ts'
import { hasTruthForms } from './truthForms.ts'
import { lessonOf } from './lessonRow.ts'
import { polynomialOf } from './polynomialRow.ts'
import { motionOf } from './motionRow.ts'
import { zerosOf } from './zerosRow.ts'
import { isComplexMapRow } from './complexMapRow.ts'

/** 機能の名前（core/src/views/ のファイルの名前と同じ。netlimit は core/src/netlimit.rs。計算エンジンが絵の見出し `feature` に入れて返す）。sound と jumps は画面だけの機能、timefreq はほかの機能の行にも重ねるので行の形で決める */
export const VIEW_FEATURES = [
  'random', 'data', 'evolve', 'steps', 'table', 'act', 'states', 'signal', 'frame', 'cells', 'family', 'grid', 'numbers', 'quotient',
  'partition', 'choice', 'darboux', 'riemann', 'measure', 'netlimit', 'lines', 'imagepane', 'surface_geometry', 'spread', 'timefreq', 'sound', 'jumps', 'neighborhood', 'chain', 'subspaces', 'convexity', 'joint', 'bands', 'convergence', 'transport', 'plane_transform', 'tripleslices', 'construct', 'supremum', 'evidence', 'disc',
  // 複素数の等式の、対数・偏角の平面での像（core/src/views/amoebas.rs）
  'amoebas',
  // 掃き出し・分解（文書 37 の LN3）
  'elimination',
  // 点の集まりを広がりの向きから見る図（⚙ は subspaces の「見せ方」）
  'principal',
  // 同値な条件の表（文書 37 の LN8）
  'conditions',
  // 内積・直交化・分解と誤差（文書 37 の LN6）
  'decompose',
  // 行列の標準形（文書 37 の LN4）
  'canonical',
  // 集合の集合・集合だけで作る世界（文書 31 の LF7）
  'set_of_sets',
  // ブール代数とその拡張（文書 32）
  'algebra', 'cube', 'walsh', 'order', 'set_algebra', 'fuzzy', 'transitions', 'waveform', 'modal', 'edge_bits', 'orbit',
  // 写像の宣言・合成・写像の集まり・添字の付いた族の文（文書 42 の ST3・ST2）
  'mappings', 'pairwise',
  // 有限の位相（文書 42 の ST6）
  'finite_topology',
  // 段の共通部分・p 進・直積・濃度・順序数・逆極限（文書 42 の ST9）
  'unbounded',
  // 外積の図（文書 40 の EA5）
  'exterior',
  // 曲面の面積の、座標面ごとの寄与（core/src/areas/surface.rs。⚙ の項目は SurfaceAreaSettings.svelte が行の形で出す）
  'surface_area',
  // 置換と行列式の項（文書 35 の DT1）
  'permutation',
  // 縮約の順とテンソルネットワークの図
  'networks',
  // 環・体・加群の図（文書 42 の ST8）
  'rings',
  // 平面の点が共有する添字・素数ごとの大きさ・体の埋め込み
  'shared_index',
  // 対称性での分け方: 行列の 3 つの部分・I, X, Y, Z の和・1 次式の累乗の和
  'symmetry',
  // 確率微分方程式（文書 36 の RG1）
  'sde',
  // 微分形式の図（文書 39 の WF5）
  'forms',
  // 劣微分を支える直線・平面（文書 41 の CG7）
  'support',
  // 多変数の極限の、自分の経路（issue 127）
  'approach',
  // 状態の分割・モールの円・注意の重み
  'tensor_uses',
  // スライダー 2 つの平面・テンソルの成分の図（core/src/views/tensor_picture.rs）
  'tensor_picture',
  // 積分核と、両端の決まった積分方程式（core/src/views/kernel.rs）
  'kernel',
  // 行列と流れの展開（core/src/views/expansion.rs）
  'expansion',
  // 有限和の展開を 1 項ずつ見る（core/src/views/partial_sums.rs）
  'partial_sums',
  // 順序と履歴の展開: 道の反復積分・遅れの積・順番のある指数・遠くから見た電荷（core/src/views/histories.rs）
  'histories',
  // 体積の図の奥行きの読み方
  'sight',
  // 像の 1 点に来る元の点（core/src/views/fibres.rs）
  'fibres',
  // テイラー展開の見せ方（core/src/expansion/view.rs）
  'taylor_terms',
  // 足した番号を開いて見る（core/src/views/opened.rs）
  'opened',
  // 0・1 の関数の 4 つの展開を並べる（core/src/views/truth_forms.rs）
  'truth_forms',
  // 教材の図: 上端を動かす積分・両辺を並べる積分定理（core/src/views/upper_end.rs・both_sides.rs）
  'upper_end', 'both_sides',
  // 複素数の曲線の特異点のまわり（core/src/views/singular/around.rs）
  'singular',
  // 不定積分の曲線の族（core/src/antiderivatives.rs）
  'antiderivatives',
  // 多項式の項の矢印・重根をもつ所（core/src/views/term_arrows.rs・root_shadow.rs）
  'term_arrows', 'root_shadow',
  // 複素の時間と経路を動かして見る図（core/src/views/motion.rs）
  'motion',
  // 複素数の零点の集合を実部と虚部に分けて見る（core/src/views/complex_zeros.rs）
  'complex_zeros',
  // 複素関数の写し方（core/src/views/complex_map.rs）
  'complex_map',
] as const
export type ViewFeature = (typeof VIEW_FEATURES)[number]

type Row = Pick<PlotItem, 'latex' | 'kind' | 'scene' | 'error' | 'param' | 'geodesicVars' | 'value'> & Partial<Pick<PlotItem, 'usedParams' | 'params'>> & { view?: PlotItem['view']; integralOf?: number; valuePaint?: [number, number] }

/** 命令の名前 `\operatorname{act}` → 機能（誤りの行・まだ計算していない行でも ⚙ を出すため） */
const NAMED = new Map(VIEW_NAMES.map((v) => [v.name, v.feature]))

/** 行に書いてある命令の機能 */
function named(latex: string): ViewFeature[] {
  const found = [...latex.matchAll(/\\operatorname\{([A-Za-z]+)\}/g)].map((m) => NAMED.get(m[1])).filter((f) => f !== undefined)
  return [...new Set(found)]
}

/** 1 変数の関数のグラフの行（`y = …`・`f(x) = …`）か */
export function isCurveRow(item: Row): boolean {
  return !item.error && /^(?:.* の定義（)?y = [^（）]*\(x\)/.test(item.kind ?? '')
}

/** 跳びの端の丸が付く行か: 変数の文字によらない 1 変数の関数のグラフ（`x = f(y)` も）と、定義域を付けたもの（`y = …, 0 < x < 3`） */
function canJump(item: Row): boolean {
  const kind = item.kind ?? ''
  if (item.error) return false
  return /^(?:.* の定義（)?[^ （）]+ = [^ （）]*\([^ ,（）]+\)/.test(kind) || (kind.startsWith('陰関数の曲線（不等式で切り取り') && /^\s*(?:[a-zA-Z]|[a-zA-Z]\\left\([a-z]\\right\)|[a-zA-Z]\([a-z]\))\s*=/.test(item.latex))
}

/** 数列の点の行か */
export function isSequenceRow(item: Row): boolean {
  return !item.error && /（数列の点/.test(item.kind ?? '')
}

/** 分布の見せ方を選べる、乱数の入らない行か: 数の並び・有限集合・数列・その組（選んだ後の誤りの行も、選び直せるように） */
function isDataRow(item: Row): boolean {
  if (item.scene?.feature === 'spread') return true
  // 選ぶ前は誤りの組 (X, L) にも出す
  if (item.error) return (isSpreadShow(item.view?.show) || isDataLatex(item.latex)) && !item.latex.includes('\\sim')
  if (item.scene?.feature === 'random') return false
  const kind = item.kind ?? ''
  // 数 2 つのスライダーの点 (A, B) は、並びの組ではない
  return /数の並び（/.test(kind) || isSequenceRow(item) || (isDataLatex(item.latex) && !/^点(?!.*×)|^極限/.test(kind))
}

/** 平面の集合の行か（支持線・極集合・分ける直線の ⚙ を出す。文書 30 の DF10）: 不等式の領域・点の並びの凸包と、もう ⚙ を入れた行 */
function isPlaneSet(item: Row): boolean {
  if (item.error || item.param) return false
  if (item.view?.support === true || item.view?.polar || item.view?.with) return true
  // 行の全体（定義なら右辺）が、凸包か極集合
  const hull = /^\s*(?:[^=]*=)?\s*\\operatorname\{(?:hull|conv|polar)\}[^=]*$/.test(item.latex)
  const solid = /(?:^|[^A-Za-z])z(?![A-Za-z])/.test(item.latex)
  if (solid) return false
  // 条件で書いた集合は、要素が全部分かれば「有限集合（2 個: …）」と出る（文書 33 の TI13）。⚙ は「像集合」のときと同じ
  const finite = /^(?:有限集合|空集合)/.test(item.kind ?? '') && /\\mid/.test(item.latex)
  if (hull || finite || /不等式の領域|^像集合/.test(item.kind ?? '')) return !/\\in(?![a-z])/.test(item.latex) || /\\mid/.test(item.latex)
  // 定義の行の種類の文は「A の定義」だけ: 平面の点 (x, y) の条件・直積か、名前だけの演算（数直線の集合は、線の絵 lines が付く）
  const own = /=(.*)$/.exec(item.latex)?.[1] ?? ''
  return /^[^（]+ の定義(?:（(?:有限集合|空集合).*)?$/.test(item.kind ?? '') && item.scene?.feature !== 'lines' && (/^\s*(?:\\left)?\\\{\s*(?:\\left)?\([^()]*,[^()]*\)\s*\\mid/.test(own) || /\\times/.test(own) || /^[A-Z\d_{}\s]*(?:(?:\\c[ua]p|\\setminus|\+)[A-Z\d_{}\s]*)+$/.test(own))
}

/** 平面の上の値を決める行か（周波数の図・直線の積分の図の ⚙ を出す。文書 30 の DF9）: 2 変数の関数 z = f(x, y) と、平面の集合 */
export function isPlaneValue(item: Row): boolean {
  if (item.error || item.param) return false
  if (item.view?.pfMode) return true
  // 値だけの行（∫₀¹x²dx など。3D では高さが値の平面で、種類の文は同じ z = f(x, y)）
  if (item.value) return false
  // 2D の表示では「z の値で塗り分け」
  return /(?:^|の定義（)z (?:= [^（）]*\(x, y\)|の値で塗り分け)/.test(item.kind ?? '') || isPlaneSet(item)
}

/** 番号の付いた乱数の宣言の行（X_k ∼ N(0, 1)）か */
const isIndexedDraw = (item: Row) => item.scene?.feature === 'random' && /^(?!.*\\[lc]?dots)\s*[^=]*_(?:[a-z]|\{[a-z]\})\s*\\sim/.test(item.latex)

/** 時間と周波数の図・自己相関（文書 30 の DF8）の相手の種類: 1 変数の関数・媒介変数の曲線・番号ごとの値。使えない行なら null */
export function signalKind(item: Row): 'function' | 'curve' | 'terms' | null {
  const kind = item.kind ?? ''
  if (item.error || item.param) return null
  if (isCurveRow(item)) return 'function'
  if (isSequenceRow(item) || /数の並び（|数列の軌道（/.test(kind) || isIndexedDraw(item)) return 'terms'
  return /^媒介変数表示の曲線(?!.*×)|の定義（曲線/.test(kind) ? 'curve' : null
}

/** その機能の ⚙・欄を出す行か */
export function hasFeature(item: Row, feature: ViewFeature): boolean {
  switch (feature) {
    // 音（FV9）: 1 変数の関数の行と、数列の行
    case 'sound':
      return isCurveRow(item) || isSequenceRow(item)
    case 'timefreq':
      return signalKind(item) !== null
    // 誤差の図と傾き（文書 30 の DF5）: 番号か刻みで変わる値の行。⚙ を入れる前から出す
    case 'convergence':
      return isApproximation(item)
    // べき級数の収束円と部分和（文書 33 の TS4）: ⚙ を入れる前から出す
    case 'disc':
      return isPowerSeries(item)
    // 有限和の展開を 1 項ずつ: ⚙ を入れる前から出す
    case 'partial_sums':
      return isPartialSum(item)
    // 0・1 の関数の 4 つの展開: ボタンを入れる前から出す
    // 複素関数の写し方: ボタンを入れる前から出す
    case 'complex_map':
      return isComplexMapRow(item)
    case 'truth_forms':
      return hasTruthForms(item)
    // 教材の図: ボタンを入れる前から出す
    case 'upper_end':
    case 'both_sides':
      return lessonOf(item) === feature
    // 多項式の項と根: ボタンを入れる前から出す
    case 'term_arrows':
    case 'root_shadow':
      return polynomialOf(item) === feature
    // 複素の時間・経路の変形・随伴族の曲面・複素ベクトルの回転: ボタンを入れる前から出す
    case 'motion':
      return motionOf(item) !== null
    // 複素数の零点の集合: 計算エンジンが印を付けた行（見せ方を選ぶ前から）
    case 'complex_zeros':
      return zerosOf(item) !== null
    // 跳びの端の ○●（FV20）: 1 変数の関数の行（定義域つき・x = g(y) も）
    case 'jumps':
      return canJump(item)
    // 分布の見せ方（文書 30 の DF1）: 乱数の入らないデータの行
    case 'spread':
      return isDataRow(item)
    // 2 つの量の点の図の見方・ばらつく曲線の帯（文書 30 の DF2）: 乱数の行・データの行の ⚙ に足す
    case 'joint':
      return isPairRow(item)
    case 'bands':
      return isRandomCurve(item)
    // ε と δ（文書 30 の DF3）: 極限・関数・数列の行。⚙ を入れる前から出す
    case 'neighborhood':
      return neighborhoodKind(item) !== null
    // 点の計算の途中の点と補助線（文書 33 の TS5）: 点の計算の行・軌跡の行。⚙ を入れる前から出す
    case 'construct':
      return isConstructRow(item)
    // 上限の証拠（文書 33 の TS1）: 上限・下限・最大・最小だけの行と、その定義の文。⚙ を入れる前から出す
    case 'supremum':
      return supremumKind(item) !== null
    // 文の証拠と反例（文書 33 の TS2・文書 31 の LF5）: 真か偽かを答える ∀・∃ の文の行。⚙ を入れる前から出す
    case 'evidence':
      return isEvidenceRow(item)
    // 写した先の小窓（FV14b）: 平面から平面への写像の行
    case 'imagepane':
      return isMapRow(item)
    // 推移の図（文書 30 の DF11）: 正方行列の行
    case 'chain':
      return isChainRow(item)
    // 行列の部分空間・最小二乗・直交化（文書 30 の DF4）: 行列の行・点の並びの行・Ax = b
    case 'subspaces':
      return matrixViews(item).length > 0
    // 掃き出しの手順（文書 37 の LN3）: 描いた行と、手順を選んだまま誤りになった行（手を選び直せるように）
    case 'elimination':
      return item.scene?.feature === 'elimination' || (!!item.error && (item.view?.linalg === 'elim' || item.view?.elimops !== undefined))
    // 曲面の法線・主方向・平行移動（文書 30 の DF6）: 測地線を引ける面の行
    case 'surface_geometry':
      return isSurfaceRow(item)
    // 流れの線・運ばれる領域（文書 30 の DF7）: ベクトル場・時間で変わる場・座標の微分方程式の行
    case 'transport':
      return isFlowRow(item)
    case 'plane_transform':
      return isPlaneValue(item)
    case 'convexity':
      return isPlaneSet(item)
    // 3 つの断面（文書 30 の DF12）: 3 変数の関数・陰関数の曲面・立体の行
    case 'tripleslices':
      return canSlice(item)
    // 体積の図の奥行きの読み方: 値の格子を描く行
    case 'sight':
      return hasSight(item)
    // 漸化式の項の ∀n∈ℕ・有界・極限（文書 33）: 調べた番号の数の注が付いた行
    case 'orbit':
      return !item.error && /= \d+〜\d+ (?:まで|で)調べた近似。/.test(item.kind ?? '')
    // [0, 1] の演算として見る（文書 32 の BA7）: 2 変数の関数の行。⚙ を入れる前から出す
    case 'fuzzy':
      return item.scene?.feature === 'fuzzy' || isBinaryRow(item)
    // 確率微分方程式（文書 36 の RG1）: 方程式の行は、誤りのときも（刻みを戻せるように）
    case 'sde':
      return item.scene?.feature === 'sde' || (!!item.error && isEquationRow(item.latex))
    // 支える直線・平面（文書 41 の CG7）: 劣微分だけの行。1 変数の集合の図は lines の行のままなので、行の形で決める
    case 'support':
      return !item.error && /（劣微分/.test(item.kind ?? '') && /^\s*\\partial\s*(?!_|\^)[^=<>∈]*\)\s*$/.test(item.latex) && !/\\in(?![a-z])/.test(item.latex)
    // 多変数の極限の、自分の経路（issue 127）: ⚙ に経路を書く前から、誤りのときも
    // 行列と流れの展開: 式の形で決まる。⚙ を入れる前から、誤りのときも（入れたとき）出す
    case 'expansion':
      return expansionKind(item) !== null
    case 'approach':
      return isManyLimit(item)
    // スライダー 2 つの平面: スライダーを 2 つ以上使う、数の等式・不等式の行。⚙ を入れる前から出す
    case 'tensor_picture':
      return isTensorPictureRow(item)
    // 像の 1 点に来る元の点: 集合・乱数の行の絵に重ねるので、ボタンの付いた行と、もう入れてある行
    case 'fibres':
      return isFibreRow(item)
    // 特異点のまわり: ボタンの付いた行と、もう入れてある行
    case 'singular':
      return isGermRow(item)
    // テイラー展開: 見せるものを選ぶ前から、誤りのときも
    case 'taylor_terms':
      return isTaylorRow(item)
    // 番号ごとの項: 開く前から出す。数だけの表には、開けない理由を
    case 'opened':
      return isOpenable(item) || isPlainTable(item)
    default:
      // 描いた機能は計算エンジンが知らせる。誤りのとき（絵が無い）は、書いてある命令の名前で決める
      return item.scene ? item.scene.feature === feature : named(item.latex).includes(feature)
  }
}
