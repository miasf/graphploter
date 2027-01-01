// 分野ごとの見方（文書 25）の名前・キー・説明の表と、行の左辺の名前。部品（.svelte）を読み込まない。
//
// - VIEW_NAMES: `\operatorname{名前}` で書く命令（計算エンジンの表は core/src/views/mod.rs の VIEWS・CALLS。両方に同じ名前があることを
//   views.test.ts が確かめる）。4 文字以上の名前は、打った字を立体の名前に変える表（autoNames.ts）にも入る。
//   `fit`・`act` は文字の積（f·i·t）と紛れるので、キーと \operatorname だけ
// - VIEW_KEYS: 数式キーボードの頁「分野」のキー（FV0b が calcKeys.ts で頁にする）。命令の名前の無い書き方（X ∼ N(0,1) など）も入れる
import type { ViewFeature } from './features.ts'
import { operatorDefinition } from '../operatorText.ts'
import { spaceDefinition } from '../spaceText.ts'
import { operationDefinition } from '../operationText.ts'
import { groupDefinition } from '../groupText.ts'
import { quotientDefinition } from '../numberQuotients.ts'
import { declaredPolynomials } from '../polynomialRings.ts'
import { hasLetter } from './curveRows.ts'
import { tensorName } from '../tensorRows.ts'

export interface ViewName {
  name: string
  feature: ViewFeature
  /** 説明（1 行） */
  ja: string
  /** 引数の並び（説明とキーの空欄に使う） */
  args: string[]
}

export const VIEW_NAMES: readonly ViewName[] = [
  // 複素数の等式の、対数・偏角の平面での像（core/src/views/amoebas.rs）
  { name: 'amoeba', feature: 'amoebas', args: ['1+z+w+3zw'], ja: '複素数の等式 f(z, w) = 0 の解の集合を、(ln|z|, ln|w|) の平面に写した領域（アメーバ）' },
  { name: 'coamoeba', feature: 'amoebas', args: ['1+z+w+3zw'], ja: '複素数の等式 f(z, w) = 0 の解の集合を、偏角 (arg z, arg w) の正方形に写した領域（コアメーバ）' },
  { name: 'dominant', feature: 'amoebas', args: ['1+z+w+3zw'], ja: '大きさが最大の項ごとに (ln|z|, ln|w|) の平面を塗り分け、最大が 2 つ並ぶ折れ線を引く（max(0, x, y) のような 1 次式の max も）' },
  { name: 'termpolygon', feature: 'amoebas', args: ['1+z+w+3zw', '\\left(1+i,-1\\right)'], ja: '点 (z₀, w₀) での各項の値を、頭と尾でつないだ矢印（閉じない隙間が f(z₀, w₀)）' },
  { name: 'fit', feature: 'data', args: ['P', 'ax+b'], ja: '点の並び P に式を当てはめる（スライダーの無い文字を決める）' },
  { name: 'interp', feature: 'data', args: ['P'], ja: 'すべての点を通る多項式' },
  { name: 'spline', feature: 'data', args: ['P'], ja: '点を滑らかに通る 3 次スプライン' },
  { name: 'bezier', feature: 'data', args: ['P'], ja: 'ベジエ曲線（点は制御点）' },
  // 平面の点が共有する添字（core/src/views/shared_index.rs）
  { name: 'share', feature: 'shared_index', args: ['\\left\\{P,Q,R\\right\\}', '2'], ja: '点の集まりが d 個の値の添字を共有するテンソル D_I(d) と、線の長さ w（凸包の周の半分 × log₂ d）' },
  { name: 'cuts', feature: 'shared_index', args: ['Y'], ja: '点を 2 つに分ける切り方ごとの、テンソルの階数（cuts(Y, U) は 2 つを並べて比べる）' },
  { name: 'detour', feature: 'shared_index', args: ['P', 'Q', 'R'], ja: 'P と Q が共有する添字を R にも配るときの、長さの増えと、増えが等しい楕円' },
  { name: 'twoerrors', feature: 'shared_index', args: ['Y^{\\otimes n}', 'Z_n', 'G_n', 'L_n'], ja: 'Y^{⊗n} = Z_n + G_n + L_n の確かめ: 等式・G_n の 2 で割れる回数・Z_n の分母・L_n の大きさ・使った線' },
  { name: 'places', feature: 'shared_index', args: ['\\frac{45}{28}'], ja: '有理数の、通常の絶対値と p 進絶対値 |x|_p を並べる（すべての積は 1）' },
  { name: 'embeddings', feature: 'shared_index', args: ['1+\\sqrt{2}'], ja: '根号の数の、体の埋め込みごとの値と、トレース（和）・ノルム（積）' },
  { name: 'hull', feature: 'data', args: ['P'], ja: 'すべての点を含む最小の凸集合（凸包。area(hull(P)) のように集合としても使える）' },
  { name: 'voronoi', feature: 'data', args: ['P'], ja: '最も近い点ごとに平面を分ける（ボロノイ図）' },
  { name: 'delaunay', feature: 'data', args: ['P'], ja: '点を結ぶ三角形分割（ドロネー。⚙ で外接円・最小全域木）' },
  { name: 'descent', feature: 'steps', args: ['f', '(4,1)', '0.1', '20'], ja: '勾配降下法（関数・初期値・刻み幅・反復回数）' },
  { name: 'act', feature: 'act', args: ['S', 'f', 'g'], ja: '図形 S を写像 f, g とその逆で何回でも写す' },
  { name: 'frame', feature: 'frame', args: ['\\gamma', 'a'], ja: '曲線 γ の t = a での動く標構と接触円' },
  { name: 'spectrum', feature: 'signal', args: ['f'], ja: '関数 f のスペクトル（周波数ごとの大きさ）' },
  { name: 'table', feature: 'table', args: ['c', 'm', 'n'], ja: '番号の関数 c(i, j) の表を色のマス目で（table(f, N) は 1〜N を並べる）' },
  { name: 'partition', feature: 'partition', args: ['[0,1]', 'n'], ja: '区間を n 個に等分した分割（partition(0, 0.3, 1) は点を並べたもの）' },
  { name: 'mesh', feature: 'partition', args: ['\\Delta'], ja: '分割 Δ の一番広い幅（|Δ|・‖Δ‖・d(Δ) と同じ）' },
  { name: 'quantile', feature: 'random', args: ['X', '0.9'], ja: '分位: それ以下になる割合が p の値（乱数・数の並び・有限集合。分かる分布なら正確に）' },
  { name: 'median', feature: 'random', args: ['X'], ja: '中央値（小さい順の真ん中の値）' },
  { name: 'ecdf', feature: 'random', args: ['X', 'x'], ja: '経験分布: 標本・データのうち x 以下の割合' },
  { name: 'std', feature: 'random', args: ['X'], ja: '標準偏差（分散の平方根。データは個数 n で割った分散）' },
  { name: 'cov', feature: 'subspaces', args: ['P'], ja: '共分散行列（点の並び P か、1 行が 1 つの点の行列。点の個数 n で割る）' },
  { name: 'iqr', feature: 'random', args: ['X'], ja: '四分位範囲: 1/4 分位から 3/4 分位までの幅' },
  { name: 'cells', feature: 'cells', args: ['S', 'h'], ja: '図形 S を 1 辺 h のマスで測る（中のマスと境目のマス）' },
  { name: 'pinv', feature: 'subspaces', args: ['A'], ja: '擬似逆行列 A⁺（A^{+} と同じ。逆行列の無い行列・正方でない行列にも。A⁺b は Ax = b の最小の長さの最小二乗解）' },
  { name: 'cond', feature: 'subspaces', args: ['A'], ja: '条件数 σ_max/σ_min（大きいほど、Ax = b の解が b の小さなずれで大きく動く）' },
  // 空間と写像（文書 37 の LN5）
  { name: 'relations', feature: 'subspaces', args: ['v_1', 'v_2', 'v_3'], ja: '1 次関係の空間 {c | c₁v₁ + c₂v₂ + … = 0}（係数の棒をつかむと、つないだ矢印が 0 に戻ったまま動く）' },
  { name: 'extend', feature: 'subspaces', args: ['v_1', 'v_2'], ja: '独立なベクトルに足して、全体の基底にするベクトル（基底の延長）' },
  { name: 'adj', feature: 'subspaces', args: ['A'], ja: '余因子行列（A と掛けると det(A) 倍の単位行列。行列式が 0 でもある）' },
  { name: 'diag', feature: 'subspaces', args: ['1', '2', '3'], ja: '対角行列（数・行列を対角に並べ、ほかは 0）' },
  { name: 'rref', feature: 'elimination', args: ['A'], ja: '簡約した階段形（掃き出しの終わりの形。行列から 1 つに決まる）' },
  { name: 'echelon', feature: 'elimination', args: ['A'], ja: '階段形（ピボットの下だけを 0 にした形）' },
  { name: 'linv', feature: 'elimination', args: ['A'], ja: '左逆行列の 1 つ（BA = I。列が 1 次独立なとき）' },
  { name: 'rinv', feature: 'elimination', args: ['A'], ja: '右逆行列の 1 つ（AB = I。行が 1 次独立なとき）' },
  { name: 'plu', feature: 'elimination', args: ['A'], ja: '分解 PA = LU（1 行にそれだけ。部品は (P,L,U)=plu(A) か PA=LU の行で名前を付ける）' },
  { name: 'invertible', feature: 'conditions', args: ['A'], ja: '行列 A は可逆か（真偽と、可逆と同値な 8 つの条件の表。「A は可逆」と書いてもよい）' },
  { name: 'ldl', feature: 'elimination', args: ['A'], ja: '対称行列の分解 A = LDLᵀ（1 行にそれだけ。部品は A=LDLᵀ の行で名前を付ける）' },
  // 内積・直交化・分解と誤差（文書 37 の LN6）
  { name: 'gramschmidt', feature: 'decompose', args: ['A'], ja: '直交化して長さを 1 にそろえた行列（列どうしが直角。ベクトルを並べてもよい。内積は添字に: gramschmidt_H(u, v)。H は行列か、2 つのベクトル・関数の内積）' },
  { name: 'orthogonalize', feature: 'decompose', args: ['A'], ja: '直交化（長さはそろえない。内積は添字に: orthogonalize_H(1, x, x²)）' },
  { name: 'qr', feature: 'decompose', args: ['A'], ja: 'QR 分解 (Q, R) = qr(A)（Q は列が直角で長さ 1、R は上三角。A = QR）' },
  { name: 'svd', feature: 'decompose', args: ['A'], ja: '特異値分解 (U, Σ, V) = svd(A)（A = UΣVᵀ。回す・伸ばす・回す の 3 段の図）' },
  { name: 'chol', feature: 'decompose', args: ['A'], ja: 'コレスキー分解の L（正定値の A = LLᵀ。L は下三角）' },
  { name: 'proj', feature: 'decompose', args: ['u'], ja: '正射影: proj_V(u) は u の V（ベクトル・行列の列・ベクトルの並び）への正射影。内積を決めるなら proj_V(u, H)' },
  { name: 'lstsq', feature: 'decompose', args: ['A', 'b'], ja: 'Ax = b の最小二乗解（重みを付けるなら lstsq(A, b, W)。解が複数あれば、長さが最小のもの）' },
  { name: 'lowrank', feature: 'decompose', args: ['A', 'k'], ja: '階数 k 以下の行列の中で A に最も近いもの（番号の式の絵なら lowrank(c, k, 行の数, 列の数)）' },
  { name: 'inertia', feature: 'decompose', args: ['A'], ja: '二次形式 xᵀAx の分類: 正・負・0 の向きの数（対称行列。平方の和に直した式も出る）' },
  { name: 'roundsolve', feature: 'decompose', args: ['A', 'b', 'd'], ja: 'Ax = b を、1 回計算するたびに d 桁に丸めて解いた答え（割る数を選ばない）' },
  { name: 'pivotsolve', feature: 'decompose', args: ['A', 'b', 'd'], ja: 'Ax = b を d 桁に丸めて解いた答え（割る数に、列で絶対値が最大の成分を選ぶ）' },
  { name: 'vec', feature: 'subspaces', args: ['A'], ja: '行列 A の列を、左から順に縦に積んだベクトル' },
  { name: 'stationary', feature: 'chain', args: ['P'], ja: '確率の行列 P（行の和が 1）の定常分布 π（πP = π となる割合。1 つに決まるとき）' },
  { name: 'absorb', feature: 'chain', args: ['P'], ja: '吸収確率（行が初めの状態、列が、入ると出られない状態の集まり（吸収類））' },
  { name: 'absorbtime', feature: 'chain', args: ['P'], ja: '状態ごとの、吸収までの平均ステップ数' },
  { name: 'softmax', feature: 'tensor_uses', args: ['S'], ja: '指数の和で割った重み e^{s_j}/Σ e^{s_k}（行列は行ごと。どの行も足すと 1。成分が 1000 でも溢れない）' },
  { name: 'attention', feature: 'tensor_uses', args: ['Q', 'K', 'V'], ja: '注意の重み softmax(QKᵀ/√d)V の 1 つの出力への、行ごとの寄与の棒（4 つ目に出力の番号）' },
  { name: 'mohr', feature: 'tensor_uses', args: ['\\sigma', '\\theta'], ja: '対称な応力 σ のモールの円と、向き θ（かベクトル n）の面の法線成分・せん断成分（引張が正）' },
  { name: 'schmidt', feature: 'tensor_uses', args: ['\\psi'], ja: '状態 ψ_{ij}（か e_1⊗e_1 などの和）を 2 つに分けた係数・ρ の固有値・エントロピー。schmidt(ψ, {1,2}) で分け方を選ぶ' },
  // 見えない状態の列（core/src/views/chain/hidden.rs）
  { name: 'viterbi', feature: 'chain', args: ['\\pi', 'A', 'B', 'o'], ja: '隠れ状態の、最も確率の高い経路（初めの確率 π・推移 A・状態ごとの観測の確率 B・観測の番号の並び o）' },
  { name: 'forward', feature: 'chain', args: ['\\pi', 'A', 'B', 'o'], ja: '前向きの和: 行が時刻、列が状態の表 P(初めからその時刻までの観測, その時刻の状態)' },
  { name: 'posterior', feature: 'chain', args: ['\\pi', 'A', 'B', 'o'], ja: 'すべての観測を知ったときの、時刻ごとの状態の確率の表' },
  { name: 'rkorder', feature: 'expansion', args: ['A', 'b'], ja: 'ルンゲ・クッタの表 (A, b) の次数（根のある木の重みが、何次の木まですべて合うか）' },
  { name: 'hodge', feature: 'expansion', args: ['K'], ja: '三角形の網 K = [(1,2,3),…] の辺の上の流れで、頂点の値の差でも三角形を回る流れでもない、残りの次元（穴の数）' },
  { name: 'incidence', feature: 'expansion', args: ['K', '1'], ja: '三角形の網 K の、向きの付いた接続行列（1: 辺 → 頂点、2: 三角形 → 辺）' },
  { name: 'perm', feature: 'permutation', args: ['A'], ja: 'パーマネント: 行列式の定義式から符号を外した和' },
  // 縮約の順とテンソルネットワークの図
  { name: 'network', feature: 'networks', args: ['ABC'], ja: '行列の積・Σ の式を、頂点（テンソル）と線（番号）の図に（▶ で 1 手ずつまとめる。掛け算の数と、途中の大きさ）' },
  { name: 'contractionorder', feature: 'networks', args: ['A', 'B', 'C'], ja: 'まとめる順ごとの、掛け算の数・途中の成分の数の最大・同時に持つ数（Σ の式も渡せる）' },
  // 行列の標準形（文書 37 の LN4）
  // 道の反復積分（core/src/views/histories/paths.rs）
  { name: 'sig', feature: 'histories', args: ['X'], ja: '道 X の反復積分（通る順で変わる数）: 1 次・2 次・3 次の値と、囲む符号つきの面積。sig₁₂(X) は ∫_{s<t} dX¹ dX² の値' },
  { name: 'concat', feature: 'histories', args: ['X', 'Y'], ja: '折れ線の道 X の終点から、Y を続けた道' },
  { name: 'reverse', feature: 'histories', args: ['X'], ja: '折れ線の道 X を、終点から始点へ戻る道' },
  { name: 'charpoly', feature: 'canonical', args: ['A'], ja: '固有多項式 det(tI − A) と、その因数分解・グラフ（2 つ目に 𝔽₅ と書くと、5 で割った余りの世界で）' },
  { name: 'minpoly', feature: 'canonical', args: ['A'], ja: '最小多項式: A を入れると零行列になる、次数が最小の多項式（minpoly(A, v) はベクトル v だけを消すもの）' },
  { name: 'parts', feature: 'symmetry', args: ['T'], ja: '行列を、跡・交代・跡の無い対称の 3 つに分ける（番号 3 つの T_{ijk} なら、全対称・全交代・残り）' },
  { name: 'pauli', feature: 'symmetry', args: ['A'], ja: '2×2・4×4 … の行列を、I, X, Y, Z のテンソル積の和で書く（係数は 2⁻ⁿ tr(P*A)）' },
  { name: 'powersum', feature: 'symmetry', args: ['6x^2y'], ja: '次数のそろった多項式を、1 次式の累乗の和で書く（2 変数の 3 次なら、最小の個数も）' },
  { name: 'jordanblocks', feature: 'canonical', args: ['A'], ja: 'ジョルダン細胞の大きさを、固有値ごとの箱で' },
  { name: 'gershgorin', feature: 'canonical', args: ['A'], ja: '固有値の入る円板（ゲルシュゴリン）。▶ で対角行列から A まで動かす' },
  { name: 'neumann', feature: 'canonical', args: ['A'], ja: 'I + A + A² + … が収束するか（スペクトル半径）と、‖Aᵏ‖ の動き' },
  { name: 'matpow', feature: 'canonical', args: ['A'], ja: 'A のべき Aᵏ を、文字 k の式で' },
  { name: 'rcf', feature: 'canonical', args: ['A'], ja: '有理標準形: 固有値を求めずに決まる、不変因子の形' },
  { name: 'smith', feature: 'canonical', args: ['A'], ja: 'スミス標準形 UMV = D（整数か、1 文字の多項式の行列）' },
  { name: 'hermite', feature: 'canonical', args: ['A'], ja: '行のエルミート標準形 UM = H（整数か、1 文字の多項式の行列）' },
  { name: 'triangularize', feature: 'canonical', args: ['A'], ja: '三角化 P⁻¹AP = T（2 つ目に ℝ・ℂ・𝔽₅ など、数の範囲を書ける）' },
  { name: 'simdiag', feature: 'canonical', args: ['A', 'B'], ja: '同時対角化: 1 つの P で A も B も対角に' },
  { name: 'schur', feature: 'canonical', args: ['A'], ja: 'シュア分解 A = QTQ*（小数。T は上三角）' },
  { name: 'realschur', feature: 'canonical', args: ['A'], ja: '実シュア分解 A = QTQᵀ（小数。共役な固有値は 2×2 のブロック）' },
  // ブール代数とその拡張（文書 32 の BA0）
  { name: 'cube', feature: 'cube', args: ['f'], ja: 'ブール関数 f を、0・1 の点の立方体に描く' },
  { name: 'Inf', feature: 'cube', args: ['f'], ja: '影響度: 1 つの変数を反転すると値が変わる割合（変数は添字に Inf_x(f)）' },
  { name: 'anf', feature: 'cube', args: ['f'], ja: '代数標準形: 積の ⊕ だけで書いた形' },
  { name: 'maj', feature: 'cube', args: ['x', 'y', 'z'], ja: '多数決: 1 のほうが多ければ 1' },
  { name: 'walsh', feature: 'walsh', args: ['f'], ja: 'ブール関数 f のスペクトル（変数の組ごとの係数）' },
  { name: 'mle', feature: 'walsh', args: ['f'], ja: '0・1 の点の値を通り、変数ごとに 1 次の、実数への拡張' },
  { name: 'Stab', feature: 'walsh', args: ['f'], ja: '雑音安定性: 入力を少し乱したときに値が変わりにくいか（ρ は添字に）' },
  { name: 'hasse', feature: 'order', args: ['K'], ja: '代数・順序 K のハッセ図' },
  { name: 'atoms', feature: 'order', args: ['K'], ja: '束 K の原子（0 のすぐ上の元）' },
  { name: 'gen', feature: 'order', args: ['\\land', '\\lor'], ja: '演算の組から作れる関数の全体' },
  { name: 'ideals', feature: 'set_algebra', args: ['K'], ja: '代数 K のイデアルの全体（0 が入り、∨ に閉じ、下に閉じる集まり）' },
  { name: 'filters', feature: 'set_algebra', args: ['K'], ja: '代数 K のフィルターの全体（1 が入り、∧ に閉じ、上に閉じる集まり）' },
  { name: 'ultrafilters', feature: 'set_algebra', args: ['K'], ja: '代数 K の超フィルターの全体（0 の入らないフィルターで、どの x も x か ¬x が入るもの）' },
  { name: 'luk', feature: 'fuzzy', args: ['x', 'y'], ja: 'max(0, x+y−1)（ファジィの「かつ」の 1 つ）' },
  { name: 'transitions', feature: 'transitions', args: ['G'], ja: '0・1 の状態の動き G の図（固定点・周期）' },
  { name: 'bdd', feature: 'waveform', args: ['f', 'x', 'y', 'z'], ja: '決定図: 変数を順に 0・1 で分け、同じ部分をまとめた図' },
  { name: 'entropy', feature: 'edge_bits', args: ['f'], ja: '出力の情報の量（ビット）。密度行列 ρ なら固有値の −Σ λ log₂ λ、確率の並び p なら −Σ p log₂ p' },
]

export interface ViewKey {
  /** 頁「分野」の中のまとまり */
  group: string
  feature: ViewFeature
  label: string
  /** 入れる LaTeX（#? は空欄） */
  insert: string
  ja: string
  /** 長押しの候補 */
  variants?: readonly { label: string; insert: string; ja: string }[]
}

/** 命令のキー（空欄は引数の数だけ） */
function command(group: string, name: string): ViewKey {
  const v = VIEW_NAMES.find((n) => n.name === name)!
  const args = v.args.map((a) => (/^[A-Za-z]$|^\\gamma$/.test(a) ? '#?' : a)).join(',')
  return { group, feature: v.feature, label: name, insert: `\\operatorname{${name}}\\left(${args}\\right)`, ja: v.ja }
}

export const VIEW_KEYS: readonly ViewKey[] = [
  {
    ...command('複素曲線', 'amoeba'), ja: '複素数の等式の解の集合を、対数の絶対値の平面に写した領域（長押しで、定義の式のままの書き方・点の上の解の数）',
    variants: [
      { label: '(ln|z|,ln|w|)', insert: '\\left(\\ln\\left|z\\right|,\\ln\\left|w\\right|\\right)', ja: '定義の式のまま（(z,w)∈ℂ² の行と、等式の行 z+w=1 の下で）' },
      { label: '{(ln|z|,ln|w|) | …}', insert: '\\left\\{\\left(\\ln\\left|z\\right|,\\ln\\left|w\\right|\\right)\\mid\\left(z,w\\right)\\in\\mathbb{C}^{2},z+w=1\\right\\}', ja: '集合で書いた像' },
      { label: '(ln|z|,ln|w|)=(a,b)', insert: '\\left(\\ln\\left|z\\right|,\\ln\\left|w\\right|\\right)=\\left(0,0\\right),z+w=1', ja: '点の上の解の数（(z,w)∈ℂ² の行の下で）' },
    ],
  },
  {
    ...command('複素曲線', 'coamoeba'),
    variants: [{ label: '(arg z,arg w)', insert: '\\left(\\arg z,\\arg w\\right)', ja: '定義の式のまま（(z,w)∈ℂ² の行と、等式の行の下で）' }],
  },
  {
    ...command('複素曲線', 'dominant'),
    variants: [{ label: 'dominant(max)', insert: '\\operatorname{dominant}\\left(\\max\\left(0,x,y\\right)\\right)', ja: '1 次式の max が折れる線' }],
  },
  {
    ...command('複素曲線', 'termpolygon'),
    variants: [
      { label: 'termpolygon(f,z₀)', insert: '\\operatorname{termpolygon}\\left(z^{3}-2z+2,1+i\\right)', ja: '複素数 1 つの多項式の、点 z₀ での項の矢印（根では閉じる）' },
      { label: 'disc_z(…)=0', insert: '\\operatorname{disc}_{z}\\left(xz^{2}+yz+1\\right)=0', ja: 'z の根が重なる (x, y) の曲線（方程式の行のボタン「重根をもつ所を見る」と同じ線）' },
    ],
  },
  // 空間と写像（文書 37 の LN5）
  {
    group: '空間', feature: 'subspaces', label: 'U∩W', insert: 'U\\cap W', ja: '部分空間の共通部分（次元と基底が出る。長押しで、和・直和・商・次元・直交する空間・1 次関係・基底の延長・𝔽₅ の上の空間）',
    variants: [
      { label: 'U+W', insert: 'U+W', ja: '和の空間（次元の公式も出る）' },
      { label: 'V=U⊕W', insert: '\\mathbb{R}^{3}=U\\oplus W', ja: '直和か（和が全体で、共通部分が 0 だけか）の真偽' },
      { label: 'V/U', insert: '\\mathbb{R}^{3}/U', ja: '商の空間: U に平行な層。代表をつかめる' },
      { label: 'dim', insert: '\\dim\\left(U\\cap W\\right)', ja: '次元（式の中でも数として使える）' },
      { label: 'U⊥', insert: 'U^{\\perp}', ja: 'U の零化空間（U のすべての元で 0 になる 1 次式の全体）' },
      { label: 'relations', insert: '\\operatorname{relations}\\left(\\left(1,0\\right),\\left(0,1\\right),\\left(1,1\\right)\\right)', ja: '1 次関係の空間と、0 に戻る折れ線' },
      { label: 'extend', insert: '\\operatorname{extend}\\left(\\left(1,0,1\\right),\\left(0,1,1\\right)\\right)', ja: '基底の延長' },
      { label: 'span 𝔽₅', insert: '\\operatorname{span}_{\\mathbb{F}_{5}}\\left\\{\\left(1,2\\right),\\left(3,1\\right)\\right\\}', ja: '5 で割った余りの世界で張る空間' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: 'T:V→W', insert: 'T:\\mathbb{R}^{3}\\to\\mathbb{R}^{2},\\ \\left(x,y,z\\right)\\mapsto\\left(x+y,y-z\\right)', ja: '空間の間の写像（線型か・階数・核・像・行列。線型でなければ反例。長押しで、多項式の微分・転置・Hom・逆像・準同型定理）',
    variants: [
      { label: 'D: p↦p′', insert: 'D:\\mathbb{R}\\left[t\\right]_{\\le3}\\to\\mathbb{R}\\left[t\\right]_{\\le2},\\ p\\mapsto p\'', ja: '微分は、多項式の空間の線型写像' },
      { label: 'X↦Xᵀ', insert: 'T:M_{2}\\left(\\mathbb{R}\\right)\\to M_{2}\\left(\\mathbb{R}\\right),\\ X\\mapsto X^{T}', ja: '転置は、行列の空間の線型写像' },
      { label: 'T∈Hom', insert: 'T\\in\\operatorname{Hom}\\left(\\mathbb{R}^{3},\\mathbb{R}^{2}\\right)', ja: '線型写像か' },
      { label: 'T⁻¹({b})', insert: 'T^{-1}\\left(\\left\\{\\left(1,2\\right)\\right\\}\\right)', ja: '逆像（平行移動した核）' },
      { label: 'V/ker T≃Im T', insert: '\\mathbb{R}^{3}/\\ker T\\simeq\\operatorname{Im}T', ja: '準同型定理: 核に平行な層 1 枚が、像の 1 点' },
      { label: 'T:U→V', insert: 'T:U\\to\\mathbb{R}^{2},\\ \\left(x,y,z\\right)\\mapsto\\left(x+z,y\\right)', ja: '始まりが部分空間 U の写像（U = span{…} の行と一緒に）' },
      { label: 'V/W→ℝ', insert: 'f:\\mathbb{R}^{2}/W\\to\\mathbb{R},\\ \\left[\\left(x,y\\right)\\right]\\mapsto x-y', ja: '商から出る写像。代表の取り方で値が変わらないかも確かめる（W = span{…} の行と一緒に）' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: 'φ∈V*', insert: '\\varphi\\in\\left(\\mathbb{R}^{2}\\right)^{\\ast}', ja: '双対空間の元（値が数の線型写像）か（長押しで、縦のベクトルで決めた 1 次式・双対基底）',
    variants: [
      { label: 'φ(x;y)=', insert: '\\varphi\\begin{pmatrix}x\\\\ y\\end{pmatrix}=2x-5y', ja: '縦のベクトルで決めた写像' },
      { label: '𝓑*', insert: '\\mathcal{B}^{\\ast}', ja: '双対基底（座標を取り出す 1 次式）' },
      { label: 'b₁*(v)', insert: 'b_1^{\\ast}\\left(3,1\\right)', ja: '双対基底の 1 本を関数として使う（𝓑 = … の行と一緒に）' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: 'S(a)=(0,…)', insert: 'S\\left(a\\right)=\\left(0,a_1,a_2,\\dots\\right)', ja: '終わりの無い数列を右へ 1 つずらす作用素（▶ で項が動く。長押しで、左へずらす・n 番目の項で決める・2 乗の和が有限か a ∈ ℓ²・長さ ‖a‖₂）',
    variants: [
      { label: 'T(a)=(a₂,…)', insert: 'T\\left(a\\right)=\\left(a_2,a_3,\\dots\\right)', ja: '左へ 1 つずらす作用素（先頭が消える）' },
      { label: 'T(a)ₙ=', insert: 'T\\left(a\\right)_{n}=a_{n+1}-a_{n}', ja: '作用素を、n 番目の項で決める（差分・対角など）' },
      { label: 'a∈ℓ²', insert: 'a\\in\\ell^{2}', ja: '数列 a（a_n = 1/n など）の 2 乗の和が有限か（ℓ¹・ℓ^∞・c₀・c₀₀ も）' },
      { label: '‖a‖₂', insert: '\\left\\Vert a\\right\\Vert_{2}', ja: '数列の長さ（‖a‖₁・‖a‖_∞ も）' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: 'D(p)=p′', insert: "D\\left(p\\right)=p'", ja: '多項式を微分する作用素（長押しで、x を掛ける作用素・交換子 [D, M]・作用素の行列・随伴・直交する関数への射影・すべての元で成り立つか）',
    variants: [
      { label: 'M(p)=xp', insert: 'M\\left(p\\right)=xp', ja: 'x を掛ける作用素（D(p) = p′ の行と一緒に）' },
      { label: '[D,M]=I', insert: '\\left[D,M\\right]=I', ja: '交換子 DM − MD が、何もしない作用素に等しいか' },
      { label: '[D]₄', insert: '\\left[D\\right]_{4}', ja: '作用素の行列の、左上 4×4' },
      { label: '⟨Tf,g⟩=⟨f,Ug⟩', insert: '\\left\\langle T\\left(f\\right),g\\right\\rangle=\\left\\langle f,U\\left(g\\right)\\right\\rangle', ja: 'U が T の随伴か（T(f)(x) = ∫…・⟨f, g⟩ = ∫… の行と一緒に）' },
      { label: 'Σ⟨f,sₖ⟩sₖ', insert: 'y=\\sum_{k=1}^{3}\\frac{\\left\\langle f,s_k\\right\\rangle}{\\left\\langle s_k,s_k\\right\\rangle}s_k\\left(x\\right)', ja: '直交する関数の列への射影（s_k(x) = sin(kx)・⟨f, g⟩ = ∫… の行と一緒に）' },
      { label: '∀p,q∈V', insert: '\\forall p,q\\in\\mathbb{R}\\left[t\\right]_{\\le3}\\left(\\left(p+q\\right)\'=p\'+q\'\\right)', ja: '空間のすべての元で成り立つかを、式の計算で' },
      { label: '∀v(P⇒Q)', insert: '\\forall v\\in\\mathbb{R}^{2},\\ \\left(v\\cdot v=0\\Rightarrow v=0\\right)', ja: '空間のすべての元で「P なら Q」か（偽なら反例）' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: '[T]ᴮ', insert: '\\left[T\\right]_{\\mathcal{C}\\leftarrow\\mathcal{B}}', ja: '基底 𝓑・𝓒 での表現行列（長押しで、基底の行・元の座標・双対基底）',
    variants: [
      { label: '𝓑=', insert: '\\mathcal{B}=\\left(\\left(1,1\\right),\\left(1,-1\\right)\\right)', ja: '基底の並び（多項式なら (1, t, t²)）' },
      { label: '[v]ᴮ', insert: '\\left[\\left(3,1\\right)\\right]_{\\mathcal{B}}', ja: '元の座標' },
      { label: '𝓑*', insert: '\\mathcal{B}^{\\ast}', ja: '双対基底（座標を取り出す 1 次式）' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: 'ℝ[t]≤n', insert: 'V=\\mathbb{R}\\left[t\\right]_{\\le2}', ja: 'n 次以下の多項式の空間（長押しで、行列の空間・条件で決めた部分空間・係数の範囲を書いた次元）',
    variants: [
      { label: 'M₂₃(ℝ)', insert: '\\dim M_{2,3}\\left(\\mathbb{R}\\right)', ja: '行列の空間の次元' },
      { label: '{p | p(1)=0}', insert: 'U=\\left\\{p\\in\\mathbb{R}\\left[t\\right]_{\\le3}\\mid p\\left(1\\right)=0\\right\\}', ja: '1 次の条件で決めた部分空間' },
      { label: 'dim ℂ', insert: '\\dim_{\\mathbb{R}}\\mathbb{C}', ja: '係数の範囲を書いた次元' },
      { label: 'span ℂ', insert: '\\operatorname{span}_{\\mathbb{C}}\\left\\{\\left(1,i\\right),\\left(i,-1\\right)\\right\\}', ja: '複素数倍も許して張る空間（span_ℝ なら実数倍だけ）' },
      { label: '{A | A*=A}', insert: 'H=\\left\\{A\\in M_{2}\\left(\\mathbb{C}\\right)\\mid A^{\\ast}=A\\right\\}', ja: '複素数の行列の、条件で決めた空間（ℝ の上の空間になる例）' },
      { label: 'A,B∈M₂(ℝ)', insert: 'A,B\\in M_{2}\\left(\\mathbb{R}\\right)', ja: '決めていない行列の宣言（A・B の入ったほかの等式を、どの行列でも成り立つか確かめる）' },
    ],
  },
  {
    group: '空間', feature: 'subspaces', label: '(V,⊕,⊙)', insert: 'V=\\left(\\mathbb{R}_{>0},\\oplus,\\odot\\right)', ja: '自分で決めた和 ⊕ と定数倍 ⊙ で、ベクトル空間の法則を 1 つずつ確かめる（長押しで、⊕・⊙ を決める行）',
    variants: [
      { label: 'x⊕y=xy', insert: 'x\\oplus y=xy', ja: '自分で決めた和（a⊙x = … と V = (ℝ₍＞0₎, ⊕, ⊙) の行と一緒に）' },
      { label: 'a⊙x=xᵃ', insert: 'a\\odot x=x^{a}', ja: '自分で決めた定数倍' },
    ],
  },
  {
    group: '空間', feature: 'histories', label: '∫dX¹dX²', insert: '\\int_{s<t}dX^1_s\\,dX^2_t', ja: '道 X の反復積分: s < t の順に、1 番目の成分の増え × 2 番目の成分の増え（X = [(0,0),(1,0),(1,1)] か X(t) = (t, t²) を先に。長押しでほかの書き方）',
    variants: [
      { label: 'sig', insert: '\\operatorname{sig}\\left(X\\right)', ja: '道の図と、3 次までの反復積分・囲む面積' },
      { label: 'sig₁₂', insert: '\\operatorname{sig}_{12}\\left(X\\right)', ja: '反復積分の値 ∫_{s<t} dX¹ dX²（番号は 1 桁ずつ）' },
      { label: 'concat', insert: '\\operatorname{concat}\\left(X,Y\\right)', ja: 'X の後に Y を続けた道' },
      { label: 'reverse', insert: '\\operatorname{reverse}\\left(X\\right)', ja: '逆向きの道' },
      { label: 'Σhu+ΣHuu', insert: 'y_t=\\sum_{i=1}^{2}h_iu_{t-i}+\\sum_{i=1}^{2}\\sum_{j=1}^{2}H_{ij}u_{t-i}u_{t-j}', ja: '遅れの積: 過去の入力の 1 次と 2 次の和で決まる出力（h・H・u を先に。下のボタンで、寄与した組の格子）' },
      { label: 'I+∫A+∫∫AA+⋯', insert: 'I+\\int_0^1A\\left(s\\right)\\,ds+\\int_0^1\\int_0^sA\\left(s\\right)A\\left(r\\right)\\,dr\\,ds+\\cdots', ja: '順番のある指数の級数（A(s) を先に。下のボタンで、項ごとに開く）' },
    ],
  },
  {
    group: '行列', feature: 'canonical', label: 'charpoly', insert: '\\operatorname{charpoly}\\left(A\\right)', ja: '固有多項式 det(tI − A) とそのグラフ（長押しで最小多項式・A のべき・固有値の入る円板・級数 I + A + A² + … ・e^{tA}・√A）',
    variants: [
      { label: 'minpoly', insert: '\\operatorname{minpoly}\\left(A\\right)', ja: '最小多項式' },
      { label: 'minpoly(A,v)', insert: '\\operatorname{minpoly}\\left(A,\\left(1,0\\right)\\right)', ja: 'ベクトル v の最小多項式（v, Av, A²v, … の図）' },
      { label: 'matpow', insert: '\\operatorname{matpow}\\left(A\\right)', ja: 'A のべきを文字 k の式で' },
      { label: 'gershgorin', insert: '\\operatorname{gershgorin}\\left(A\\right)', ja: '固有値の入る円板' },
      { label: 'neumann', insert: '\\operatorname{neumann}\\left(A\\right)', ja: 'I + A + A² + … が収束するか' },
      { label: 'eᵗᴬ', insert: 'e^{tA}', ja: '行列の指数関数（A を先に定義する）' },
      { label: '√A', insert: '\\sqrt{A}', ja: '行列の平方根（主値）' },
      { label: 'ln A', insert: '\\ln\\left(A\\right)', ja: '行列の対数（主値）' },
    ],
  },
  {
    group: '置換', feature: 'symmetry', label: 'parts', insert: '\\operatorname{parts}\\left(T\\right)', ja: '跡・交代・跡の無い対称に分ける（長押しで、I, X, Y, Z の和・1 次式の累乗の和・自分で決める積の表）',
    variants: [
      { label: 'pauli', insert: '\\operatorname{pauli}\\left(A\\right)', ja: 'I, X, Y, Z のテンソル積の和で書く' },
      { label: 'c_P=…', insert: 'A=\\sum_{P}c_PP,\\ c_P=2^{-1}\\operatorname{tr}\\left(P^{*}A\\right)', ja: '同じ和を、定義の式で（4×4 なら 2⁻²）' },
      { label: 'powersum', insert: '\\operatorname{powersum}\\left(6x^2y\\right)', ja: '次数のそろった多項式を、1 次式の累乗の和で' },
      { label: 'eᵢeⱼ', insert: 'e_ie_j=\\sum_kC^k_{ij}e_k', ja: '係数 C で決める積（C の行と一緒に）' },
      { label: 'Cᵏᵢⱼ', insert: 'C^k_{ij}=\\left[k\\equiv i+j\\pmod 3\\right],\\ 0\\le i,j,k\\le2', ja: '積の係数を、番号の式で' },
      { label: 'e²=s', insert: 'e^2=-1', ja: '基底 1, e の積（−1 なら複素数、0 なら二重数、1 なら分かれる）' },
    ],
  },
  {
    group: '行列', feature: 'canonical', label: 'jordanblocks', insert: '\\operatorname{jordanblocks}\\left(A\\right)', ja: 'ジョルダン細胞の大きさの図（長押しでジョルダン標準形・有理標準形・スミス標準形・エルミート標準形）',
    variants: [
      { label: 'jordan', insert: '\\operatorname{jordan}\\left(A\\right)', ja: 'ジョルダン標準形' },
      { label: 'rcf', insert: '\\operatorname{rcf}\\left(A\\right)', ja: '有理標準形（不変因子）' },
      { label: 'smith', insert: '\\operatorname{smith}\\left(A\\right)', ja: 'スミス標準形 UMV = D' },
      { label: 'hermite', insert: '\\operatorname{hermite}\\left(A\\right)', ja: '行のエルミート標準形 UM = H' },
    ],
  },
  {
    group: '行列', feature: 'canonical', label: '対角化 ℝ', insert: '\\operatorname{diagonalize}\\left(A,\\mathbb{R}\\right)', ja: 'ℝ の上での対角化（ℚ・ℂ も書ける。長押しで、𝔽₅ の上・三角化・2 つを 1 つの P で・一般化固有値・シュア分解）',
    variants: [
      { label: '対角化 𝔽₅', insert: '\\operatorname{diagonalize}\\left(A,\\mathbb{F}_{5}\\right)', ja: '5 で割った余りの世界での対角化' },
      { label: 'triangularize', insert: '\\operatorname{triangularize}\\left(A\\right)', ja: '三角化 P⁻¹AP = T' },
      { label: 'simdiag', insert: '\\operatorname{simdiag}\\left(A,B\\right)', ja: '1 つの P で A も B も対角に' },
      { label: 'Ax=λBx', insert: '\\operatorname{eig}\\left(A,B\\right)', ja: '一般化固有値' },
      { label: 'schur', insert: '\\operatorname{schur}\\left(A\\right)', ja: 'シュア分解（小数）' },
      { label: 'realschur', insert: '\\operatorname{realschur}\\left(A\\right)', ja: '実シュア分解（小数）' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'X∼N', insert: 'X\\sim N\\left(0,1\\right)', ja: '正規分布の乱数 X ∼ N(平均, 分散)（長押しで独立な 2 つ・乱数で進む漸化式）',
    variants: [
      { label: 'X,Y∼N', insert: 'X,Y\\sim N\\left(0,1\\right)', ja: '独立な 2 つの乱数' },
      { label: 'X,Z∼ⁱⁱᵈN', insert: 'X,Z\\overset{\\mathrm{iid}}{\\sim}N\\left(0,1\\right)', ja: '独立で同じ分布の乱数（iid の印は、無くても同じ意味）' },
      { label: '(X,Y)∼N(μ,Σ)', insert: '\\left(X,Y\\right)\\sim N\\left(\\left(0,0\\right),\\begin{pmatrix}2&1\\\\1&2\\end{pmatrix}\\right)', ja: '2 次元の正規分布: 平均の点と、分散・共分散の行列（散布図に 1σ・2σ の楕円）' },
      { label: 'Sₙ₊₁=Sₙ+Xₙ', insert: 'S_{n+1}=S_n+X_n', ja: '乱数で進む標本経路（X_n ∼ …と、初めの段 S_0 = 0 の行と一緒に）' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'X∼U', insert: 'X\\sim U\\left(0,1\\right)', ja: '一様分布の乱数 X ∼ U(a, b)（長押しでサイコロ・自分で決めた密度）',
    variants: [
      { label: 'X∼{1,…,6}', insert: 'X\\sim\\left\\{1,2,3,4,5,6\\right\\}', ja: '書き並べた値のどれか（どれも等しい確率）' },
      { label: 'X₁,…,Xₙ∼ⁱⁱᵈU', insert: 'X_1,\\ldots,X_n\\overset{\\mathrm{iid}}{\\sim}U\\left(0,1\\right)', ja: '独立で同じ分布の n 個の乱数（n = 3 のような行と一緒に。ほかの行で X_1・X_i）' },
      { label: 'maxXᵢ', insert: 'M=\\max_{1\\le i\\le n}X_i', ja: 'n 個の乱数の最大（X_1,…,X_n ∼ … の行と一緒に。分布関数 P(M ≤ a) は正確な値）' },
      { label: 'X⊥Y', insert: 'X\\perp Y', ja: '独立か（X⊥(Y,Z)・X⊥X+Y も。宣言した乱数の式だけ）' },
      { label: 'X∼f', insert: 'X\\sim f', ja: '自分で決めた密度 f(x) ≥ 0（f(x) = … の行を決めておく。合計は 1 に直す）' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'X∼Exp', insert: 'X\\sim\\operatorname{Exp}\\left(1\\right)', ja: '指数分布（長押しで、ガンマ・ベータ・t・χ²・F・コーシー・対数正規・ワイブル。続いた値の分布）',
    variants: [
      { label: 'Gamma(k,θ)', insert: 'X\\sim\\operatorname{Gamma}\\left(#?,#?\\right)', ja: 'ガンマ分布（平均 kθ）' },
      { label: 'Beta(a,b)', insert: 'X\\sim\\operatorname{Beta}\\left(#?,#?\\right)', ja: 'ベータ分布（0 から 1 の値）' },
      { label: 't(ν)', insert: 'X\\sim t\\left(#?\\right)', ja: 't 分布（自由度 ν）' },
      { label: 'χ²(ν)', insert: 'X\\sim\\chi^2\\left(#?\\right)', ja: 'カイ二乗分布（自由度 ν）' },
      { label: 'F(d₁,d₂)', insert: 'X\\sim F\\left(#?,#?\\right)', ja: 'F 分布（自由度 2 つ）' },
      { label: 'Cauchy(x₀,γ)', insert: 'X\\sim\\operatorname{Cauchy}\\left(0,1\\right)', ja: 'コーシー分布（真ん中と幅。平均が無い）' },
      { label: 'LogNormal(μ,σ²)', insert: 'X\\sim\\operatorname{LogNormal}\\left(0,1\\right)', ja: '対数正規分布: ln X が正規分布 N(μ, σ²)' },
      { label: 'Weibull(k,λ)', insert: 'X\\sim\\operatorname{Weibull}\\left(#?,#?\\right)', ja: 'ワイブル分布（形と尺度）' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'X∼Bin', insert: 'X\\sim\\operatorname{Bin}\\left(#?,#?\\right)', ja: '二項分布: 確率 p で当たるくじを n 回引いた当たりの数（長押しで、ベルヌーイ・ポアソン・幾何・負の二項・超幾何。とびとびの値の分布）',
    variants: [
      { label: 'Ber(p)', insert: 'X\\sim\\operatorname{Ber}\\left(#?\\right)', ja: 'ベルヌーイ分布: 確率 p で 1、ほかは 0' },
      { label: 'Poisson(λ)', insert: 'X\\sim\\operatorname{Poisson}\\left(#?\\right)', ja: 'ポアソン分布: 平均 λ 回起きることの回数' },
      { label: 'Geom(p)', insert: 'X\\sim\\operatorname{Geom}\\left(#?\\right)', ja: '幾何分布: 確率 p のくじに初めて当たるまでに引く回数（1 以上）' },
      { label: 'NB(r,p)', insert: 'X\\sim\\operatorname{NB}\\left(#?,#?\\right)', ja: '負の二項分布: 確率 p のくじに r 回当たるまでに引く回数' },
      { label: 'HG(N,K,n)', insert: 'X\\sim\\operatorname{HG}\\left(#?,#?,#?\\right)', ja: '超幾何分布: N 個のうち K 個が当たりの袋から、戻さずに n 個引いたときの当たりの数' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'Xₖ∼', insert: 'X_k\\sim N\\left(0,1\\right)', ja: '番号ごとに独立な乱数 X₁, X₂, …（長押しで、時刻とともに揺れて進む確率微分方程式・ポアソン過程）',
    variants: [
      { label: 'N∼PP(λ)', insert: 'N\\sim\\operatorname{PP}\\left(2\\right)', ja: 'ポアソン過程: 1 ずつ跳ぶ階段（率 2。間の長さは指数分布）。ほかの行で N_t・N_3' },
      { label: 'dXₜ=…dWₜ', insert: 'dX_t=-X_t\\,dt+0.5\\,dW_t', ja: '確率微分方程式: 揺れながら進む道（初めの値 X_0 = 1 の行と一緒に。W_t はブラウン運動）' },
      { label: 'dSₜ=Sₜ(…)', insert: 'dS_t=0.1S_t\\,dt+0.2S_t\\,dW_t', ja: '割合で揺れる値段の動き（幾何ブラウン運動。初めの値 S_0 = 1 の行と一緒に）' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'Wₜ∼Brown', insert: 'W_t\\sim\\operatorname{Brown}', ja: 'ブラウン運動: 0 から始まり、不規則に変動する連続な過程（増分は平均 0・分散が時間の長さの正規分布。長押しで、相関のある 2 つ・伊藤積分・ストラトノビッチ積分・2 次変分）',
    variants: [
      { label: 'dWₜdBₜ=ρdt', insert: 'dW_t\\,dB_t=0.5\\,dt', ja: '相関のある 2 つのブラウン運動 W_t・B_t（同じ時刻の増えの相関が 0.5。−1〜1 の数かスライダーに）' },
      { label: '∫f dWₜ', insert: '\\int_{0}^{#?}#?\\,dW_t', ja: '伊藤積分: 道に沿って、間ごとの左の端の値 × 道の増え を足したもの（中身は W_t と t の式）' },
      { label: '∫f∘dWₜ', insert: '\\int_{0}^{#?}#?\\circ dW_t', ja: 'ストラトノビッチ積分: 左の端の代わりに、両端の平均の値で足したもの' },
      { label: '(W,B)∼Brown(ρ)', insert: '\\left(W_t,B_t\\right)\\sim\\operatorname{Brown}\\left(0.5\\right)', ja: '2 つのブラウン運動: 相関 ρ（dW dB = ρ dt）。ρ を書かない W_t,B_t∼Brown なら独立' },
      { label: '∫₀^∞∼N', insert: '\\int_{0}^{\\infty}e^{-t}\\,dW_t\\sim N\\left(0,\\frac{1}{2}\\right)', ja: '道に沿った積分の分布: 平均と分散（∫f² dt）が合う正規分布か' },
      { label: '[W]_T', insert: '\\left[W\\right]_T', ja: '2 次変分: 増えの 2 乗を足したものの極限（ブラウン運動なら T）' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'P(X≤a)', insert: 'P\\left(X\\le #?\\right)', ja: '確率（標本の割合）（長押しで条件つき確率）',
    variants: [
      { label: 'P(X≤a | Y>b)', insert: 'P\\left(X\\le #?\\mid Y>#?\\right)', ja: '条件つき確率' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'f_X(x)', insert: 'f_{X}\\left(x\\right)', ja: '乱数 X の密度（とびとびの値なら、その値になる確率。組の密度 f_{X,Y}(x,y) も。長押しで分布関数・条件つきの密度・範囲を書かない Σ）',
    variants: [
      { label: 'F_X(x)', insert: 'F_{X}\\left(x\\right)', ja: '分布関数 P(X ≤ x)' },
      { label: 'f_{Y∣X}(y∣x)', insert: 'f_{Y\\mid X}\\left(x\\mid1\\right)', ja: 'X の値を決めたときの Y の密度（(X,Y) ∼ N(μ,Σ) のような行と一緒に）' },
      { label: 'Σₓ x P(X=x)', insert: '\\sum_{k}kP\\left(X=k\\right)', ja: 'とびとびの値の乱数の平均の定義: k は X のとるすべての値を動く' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: '𝔼[X]', insert: '\\mathbb{E}\\left[X\\right]', ja: '平均（長押しで条件つきの平均・分散・共分散・相関）',
    variants: [
      { label: 'E[X | X>a]', insert: 'E\\left[X\\mid X>#?\\right]', ja: '条件つきの平均: 条件に合うときだけの平均' },
      { label: 'E[X | Y]', insert: 'E\\left[X\\mid Y\\right]', ja: 'Y の値ごとの X の平均（Y が連続な量なら、散布図の上の曲線）' },
      { label: 'Var(X)', insert: '\\operatorname{Var}\\left(X\\right)', ja: '分散（V(X)・𝕍[X] とも書ける）' },
      { label: 'σ(X)', insert: '\\sigma\\left(X\\right)', ja: '標準偏差（分散の平方根）' },
      { label: 'Cov(X,Y)', insert: '\\operatorname{Cov}\\left(X,Y\\right)', ja: '共分散 E[(X − E[X])(Y − E[Y])]' },
      { label: 'ρ(X,Y)', insert: '\\rho\\left(X,Y\\right)', ja: '相関係数（−1 から 1。Corr(X, Y) とも書ける）' },
      { label: '𝕍[X]', insert: '\\mathbb{V}\\left[X\\right]', ja: '分散' },
      { label: 'std', insert: '\\operatorname{std}\\left(X\\right)', ja: '標準偏差' },
    ],
  },
  {
    group: '乱数', feature: 'random', label: 'κ₃(X)', insert: '\\kappa_{3}\\left(X\\right)', ja: 'キュムラント: ln E[e^(tX)] の係数（κ₁ は平均、κ₂ は分散、κ₃ はゆがみの元。独立な和では足し算になる）',
    variants: [
      { label: 'κ(X,Y,Z)', insert: '\\kappa\\left(X,Y,Z\\right)', ja: 'いくつかの乱数のキュムラント（2 つなら共分散。独立な 2 つの組に分けられれば 0）' },
      { label: 'ln E[e^(tX)]', insert: '\\ln E\\left[e^{tX}\\right]', ja: 'キュムラントの元の関数（t で k 回微分して t = 0 と置くと κ_k）' },
      { label: 'X⊕Y', insert: 'X\\oplus Y', ja: '0 か 1 の乱数の排他的論理和（どちらか片方だけが 1 のとき 1）' },
      { label: 'Heₖ(x)', insert: '\\operatorname{He}_{#?}\\left(x\\right)', ja: 'エルミート多項式（先頭の係数が 1 のほう。正規分布の重みで直交する）' },
    ],
  },
  {
    ...command('乱数', 'quantile'), insert: '\\operatorname{quantile}\\left(X,#?\\right)', ja: '分位: それ以下になる割合が p の値（乱数 X・数の並び L・有限集合。長押しで中央値・四分位範囲・経験分布）',
    variants: [
      { label: 'median', insert: '\\operatorname{median}\\left(X\\right)', ja: '中央値' },
      { label: 'iqr', insert: '\\operatorname{iqr}\\left(X\\right)', ja: '四分位範囲（箱ひげ図の箱の幅）' },
      { label: 'ecdf', insert: '\\operatorname{ecdf}\\left(X,x\\right)', ja: '経験分布: 標本・データのうち x 以下の割合（y = ecdf(X, x) は階段の曲線）' },
    ],
  },
  {
    ...command('データ', 'fit'), ja: '点の並び P に式を当てはめる（スライダーの無い文字を決める。長押しで、点の並び・数の並びの決め方）',
    variants: [
      { label: 'P=[(,),…]', insert: 'P=\\left[\\left(#?,#?\\right),\\left(#?,#?\\right),\\left(#?,#?\\right)\\right]', ja: '名前を付けた点の並び' },
      { label: 'eig(Cov(P))', insert: '\\operatorname{eig}\\left(\\operatorname{Cov}\\left(P\\right)\\right)', ja: '点の並び P の主成分: 共分散行列の固有値と向きに、1σ・2σ の楕円を重ねる' },
      { label: 'cov', insert: '\\operatorname{cov}\\left(P\\right)', ja: '点の並び P の共分散行列（点の個数 n で割る）。4 成分以上の点の行は、⚙「見せ方」で広がりの向きから見られる' },
      { label: 'L=[,,]', insert: 'L=\\left[#?,#?,#?\\right]', ja: '名前を付けた数の並び（L_1 が 1 番目。(L, L²) は番号ごとの点）' },
      { label: 'L=[A,B]', insert: 'L=\\left[A,B\\right]', ja: '名前のある点 A・B の並び（A・B が数なら区間）。L_1 が 1 番目、length(L) が個数' },
    ],
  },
  command('データ', 'interp'), command('データ', 'spline'),
  {
    ...command('データ', 'bezier'), ja: 'ベジエ曲線（点は制御点。長押しで、定義の和・B スプラインの重み・ハール・J_m の零点・球面の波の、番号 2 つの書き方）',
    variants: [
      { label: 'Bᵢⁿ(t)=', insert: 'B_i^n\\left(t\\right)=\\binom{n}{i}t^i\\left(1-t\\right)^{n-i}', ja: 'ベジエの重みの定義（番号 i と次数 n）' },
      { label: 'ΣBᵢPᵢ', insert: '\\sum_{i=0}^{3}B_i^3\\left(t\\right)P_i,0\\le t\\le1', ja: '制御点 P_0〜P_3 の和（B_i^n と P_i の行の下で。⚙「展開として見る」で、選んだ点での重み）' },
      { label: 'N_{i,p}(t)=', insert: 'N_{i,p}\\left(t\\right)=\\frac{t-i}{p}N_{i,p-1}\\left(t\\right)+\\frac{i+p+1-t}{p}N_{i+1,p-1}\\left(t\\right)', ja: 'B スプラインの重みの漸化式（始めの N_{i,0} の行と一緒に）' },
      { label: 'N_{i,0}(t)=', insert: 'N_{i,0}\\left(t\\right)=\\begin{cases}1&i\\le t<i+1\\\\0&\\text{otherwise}\\end{cases}', ja: 'B スプラインの重みの始め（区間 [i, i+1) で 1）' },
      { label: 'ψ_{j,k}(x)=', insert: '\\psi_{j,k}\\left(x\\right)=2^{j/2}\\psi\\left(2^jx-k\\right)', ja: '段 j・場所 k のハールの関数（もとの ψ の行と一緒に）' },
      { label: 'P_{0,1}=', insert: 'P_{0,1}=\\left(0,1,0\\right)', ja: '番号 2 つの制御点（P_{i,j} で使える）' },
      { label: 'j_{m,k}', insert: 'j_{#?,#?}', ja: 'ベッセル関数 J_m の k 番目の正の零点' },
      { label: 'Y_ℓᵐ(θ,φ)', insert: 'Y_{#?}^{#?}\\left(\\theta,\\phi\\right)', ja: '球面の波（球面調和関数。θ は軸からの角、φ は回る角）' },
    ],
  },
  command('データ', 'hull'), command('データ', 'voronoi'), command('データ', 'delaunay'),
  {
    group: '時間発展', feature: 'evolve', label: 'uₜ=uₓₓ', insert: 'u_t=u_{xx},u\\left(x,0\\right)=e^{-x^2}', ja: '熱の広がり（初めの形・端の条件を同じ行に。長押しで平面の上の式・波動関数・流れの式）',
    variants: [
      { label: 'uₜ=Δu', insert: 'u_t=\\Delta u,u\\left(x,y,0\\right)=e^{-x^2-y^2}', ja: '平面の上の熱の広がり（2D は色、3D は面）' },
      {
        label: 'uₜ, vₜ', insert: 'u_t=\\Delta u+0.1-u+u^2v,v_t=20\\Delta v+0.9-u^2v,u\\left(x,y,0\\right)=1+0.1\\cos0.6x\\cos0.5y,v\\left(x,y,0\\right)=0.9,0\\le t\\le40',
        ja: '平面の上の 2 つの物質（反応しながら広がって模様を作る）',
      },
      { label: 'iψₜ=…', insert: 'i\\psi_t=-\\frac12\\psi_{xx},\\psi\\left(x,0\\right)=e^{-x^2+2ix}', ja: '波動関数の動き（|ψ|² と実部・虚部。ポテンシャルは + V(x)ψ）' },
      { label: 'ρₜ+(F)ₓ=0', insert: '\\rho_t+\\left(\\rho\\left(1-\\rho\\right)\\right)_x=0,\\rho\\left(x,0\\right)=0.2+0.6e^{-x^2}', ja: '流れの式（保存則。段ができて進む）' },
    ],
  },
  {
    group: '時間発展', feature: 'evolve', label: 'uₜₜ=uₓₓ', insert: 'u_{tt}=u_{xx},u\\left(x,0\\right)=e^{-x^2}', ja: '波の伝わり（長押しで平面の上の波）',
    variants: [{ label: 'uₜₜ=Δu', insert: 'u_{tt}=\\Delta u,u\\left(x,y,0\\right)=e^{-x^2-y^2}', ja: '平面の上の波（2D は色、3D は面）' }],
  },
  command('反復', 'descent'),
  command('作用', 'act'),
  {
    ...command('標構', 'frame'), ja: '曲線 γ の t = a での動く標構と接触円（長押しで、曲線 γ・曲面 S の決め方）',
    variants: [
      { label: 'γ(t)=', insert: '\\gamma\\left(t\\right)=\\left(#?,#?\\right)', ja: '曲線の定義 γ(t) = (x(t), y(t))（空間なら成分を 3 つに）' },
      { label: 'S(u,v)=', insert: 'S\\left(u,v\\right)=\\left(#?,#?,#?\\right)', ja: '曲面の定義（frame(S, (a, b)) で、その点の接平面と法線）' },
    ],
  },
  { group: '信号', feature: 'signal', label: 'f∗g', insert: '\\left(f\\ast g\\right)\\left(x\\right)', ja: '畳み込み（関数の名前どうしの ∗）' },
  command('信号', 'spectrum'),
  command('表', 'table'), command('表', 'cells'),
  command('行列', 'pinv'), {
    ...command('行列', 'cond'), ja: '条件数 σ_max/σ_min（大きいほど、Ax = b の解が b の小さなずれで大きく動く。長押しで、A は可逆か（同値な条件の表））',
    variants: [{ label: 'invertible', insert: '\\operatorname{invertible}\\left(#?\\right)', ja: '行列 A は可逆か（det・核・階数・固有値などの 8 つの条件を並べて見せる）' }],
  }, command('行列', 'adj'), command('行列', 'diag'), command('行列', 'vec'),
  {
    group: '展開', feature: 'expansion', label: 'eᴬeᴮ', insert: 'e^{#?}e^{#?}', ja: '指数の積（下の「展開」で、指数の中身を次数ごとに。長押しで、U′ = A(t)U・木の式・表の次数・網）',
    variants: [
      { label: "U'=A(t)U", insert: "U'=A\\left(t\\right)U", ja: '行列の微分方程式（行列の関数 A(t) = … の行の下で）' },
      { label: "y'''=f''(f,f)+f'f'f", insert: "y'''=f''\\left(f,f\\right)+f'f'f", ja: "y' = f(y) の解の 3 階の導関数（y' = f(y) の行の下で。根のある木の式）" },
      { label: 'rkorder', insert: '\\operatorname{rkorder}\\left(#?,#?\\right)', ja: 'ルンゲ・クッタの表の次数' },
      { label: 'hodge', insert: '\\operatorname{hodge}\\left(#?\\right)', ja: '三角形の網の上の流れの、残りの次元（穴の数）' },
      { label: 'incidence', insert: '\\operatorname{incidence}\\left(#?,1\\right)', ja: '三角形の網の接続行列（1: 辺 → 頂点、2: 三角形 → 辺）' },
    ],
  },
  {
    ...command('行列', 'rref'), ja: '簡約した階段形（掃き出しの終わりの形。⚙ の「掃き出し」で 1 手ずつ。長押しで、階段形・左逆・右逆）',
    variants: [
      { label: 'echelon', insert: '\\operatorname{echelon}\\left(#?\\right)', ja: '階段形（ピボットの下だけを 0 に）' },
      { label: 'linv', insert: '\\operatorname{linv}\\left(#?\\right)', ja: '左逆行列の 1 つ（BA = I。列が 1 次独立なとき）' },
      { label: 'rinv', insert: '\\operatorname{rinv}\\left(#?\\right)', ja: '右逆行列の 1 つ（AB = I。行が 1 次独立なとき）' },
    ],
  },
  {
    group: '行列', feature: 'elimination', label: '[A|b]', insert: '\\left[A\\mid b\\right]', ja: '右に b を並べた行列の掃き出し（▶ で 1 手ずつ。A・b の行が要る。長押しで、逆行列を出す [A|I]）',
    variants: [
      { label: '[A|I]', insert: '\\left[A\\mid I\\right]', ja: '右に単位行列を並べた掃き出し（終わると右側が逆行列）' },
    ],
  },
  {
    group: '行列', feature: 'elimination', label: 'PA=LU', insert: 'PA=LU', ja: '行列 A の分解（A の行が要る。P・L・U が決まって、ほかの行で使える。長押しで、入れ替えのない A=LU・対称行列の LDLᵀ・階数分解 CR・好きな名前で）',
    variants: [
      { label: 'A=LU', insert: 'A=LU', ja: '行を入れ替えない分解（無いこともある）' },
      { label: 'A=LDLᵀ', insert: 'A=LDL^{\\mathsf{T}}', ja: '対称行列の分解（D は対角）' },
      { label: 'A=CR', insert: 'A=CR', ja: '階数分解（C はピボットの列、R は簡約した階段形の行）' },
      { label: '(P,L,U)=plu(A)', insert: '\\left(P,L,U\\right)=\\operatorname{plu}\\left(A\\right)', ja: '好きな名前で部品を受け取る' },
      { label: 'plu', insert: '\\operatorname{plu}\\left(#?\\right)', ja: '分解 PA = LU の手順だけ（名前を付けない）' },
      { label: 'ldl', insert: '\\operatorname{ldl}\\left(#?\\right)', ja: '対称行列の分解 A = LDLᵀ の手順だけ（名前を付けない）' },
    ],
  },
  {
    ...command('行列', 'qr'), insert: '\\left(Q,R\\right)=\\operatorname{qr}\\left(#?\\right)', ja: 'QR 分解（A = QR と分けて、Q と R に名前を付ける。長押しで、特異値分解・極分解・コレスキー分解・低い階数の近似・二次形式の分類）',
    variants: [
      { label: 'svd', insert: '\\left(U,\\Sigma,V\\right)=\\operatorname{svd}\\left(#?\\right)', ja: '特異値分解 A = UΣVᵀ（回す・伸ばす・回す）' },
      { label: '(Q,S)=polar', insert: '\\left(Q,S\\right)=\\operatorname{polar}\\left(#?\\right)', ja: '極分解 A = QS（S は対称で伸ばすだけ、Q は回すだけ）' },
      { label: 'chol', insert: '\\operatorname{chol}\\left(#?\\right)', ja: 'コレスキー分解の L（正定値の A = LLᵀ）' },
      { label: 'lowrank', insert: '\\operatorname{lowrank}\\left(#?,1\\right)', ja: '階数 k 以下の行列の中で、最も近いもの' },
      { label: 'inertia', insert: '\\operatorname{inertia}\\left(#?\\right)', ja: '二次形式 xᵀAx の分類（正・負・0 の向きの数）' },
      { label: 'max xᵀAx', insert: '\\max_{\\lVert x\\rVert=1}x^{\\mathsf T}Ax', ja: '長さ 1 の x の中での xᵀAx の最大（最大の固有値。A を決めておく）' },
    ],
  },
  {
    ...command('行列', 'gramschmidt'), insert: '\\operatorname{gramschmidt}_{H}\\left(#?,#?\\right)', ja: '自分で決めた内積 H での直交化（H(x, y) = xᵀGy や、関数の H(f, g) = ∫ f(t)g(t)dt を決めておく。長押しで、長さをそろえない直交化・正射影・最小二乗・桁を決めた消去）',
    variants: [
      { label: 'orthogonalize', insert: '\\operatorname{orthogonalize}_{H}\\left(1,x,x^2\\right)', ja: '長さをそろえない直交化（関数の並びなら、多項式の族）' },
      { label: 'H(f,g)=∫fg', insert: 'H\\left(f,g\\right)=\\int_{-1}^{1}f\\left(t\\right)g\\left(t\\right)dt', ja: '関数の内積の定義' },
      { label: 'proj', insert: '\\operatorname{proj}_{#?}\\left(#?\\right)', ja: '正射影: 添字のベクトル・行列の列が張る空間への正射影' },
      { label: 'lstsq', insert: '\\operatorname{lstsq}\\left(#?,#?\\right)', ja: 'Ax = b の最小二乗解（3 つ目に重みの行列）' },
      { label: 'roundsolve', insert: '\\operatorname{roundsolve}\\left(#?,#?,3\\right)', ja: '3 桁に丸めながら解いた答え（割る数を選ばない）' },
      { label: 'pivotsolve', insert: '\\operatorname{pivotsolve}\\left(#?,#?,3\\right)', ja: '3 桁に丸めながら解いた答え（割る数に、絶対値が最大の成分を選ぶ）' },
    ],
  },
  {
    ...command('行列', 'stationary'), ja: '確率の行列 P の定常分布 π（πP = π。長押しで、吸収確率・平均ステップ数・n ステップ後の分布の式）',
    variants: [
      { label: 'absorb', insert: '\\operatorname{absorb}\\left(#?\\right)', ja: '吸収確率（行が初めの状態、列が、入ると出られない状態の集まり（吸収類））' },
      { label: 'absorbtime', insert: '\\operatorname{absorbtime}\\left(#?\\right)', ja: '吸収までの平均ステップ数' },
      { label: '(1,0)Pⁿ', insert: '\\left(1,0\\right)P^{#?}', ja: 'n 歩後の分布（左の組は横の並び。P は 2×2 の確率の行列）' },
    ],
  },
  {
    ...command('テンソル', 'softmax'), ja: '指数の和で割った重み（行ごと。長押しで、定義の和・注意の重み・応力・状態の分割）',
    variants: [
      { label: 'eˢ/Σeˢ', insert: 'W_{ij}=\\frac{e^{S_{ij}}}{\\sum_{k}e^{S_{ik}}}', ja: '重みの定義の式（S の行が要る。softmax(S) と同じ）' },
      { label: 'attention', insert: '\\operatorname{attention}\\left(#?,#?,#?\\right)', ja: 'softmax(QKᵀ/√d)V の 1 つの出力への寄与の棒' },
      { label: 'mohr', insert: '\\operatorname{mohr}\\left(#?,#?\\right)', ja: 'モールの円（応力の行列と、面の向きの角か法線）' },
      { label: 'σᵢⱼnⱼ', insert: 'f_{i}=\\sum_{j}\\sigma_{ij}n_{j}', ja: '法線 n の面に働く力（σ と n の行が要る）' },
      { label: 'schmidt', insert: '\\operatorname{schmidt}\\left(#?\\right)', ja: '状態を 2 つに分けた係数・固有値・エントロピー' },
      { label: 'ρᵢᵢ′', insert: "\\rho_{ii'}=\\sum_{j}\\psi_{ij}\\overline{\\psi_{i'j}}", ja: '部分トレース（ψ の行が要る。後ろの ψ は共役）' },
      { label: 'e₁₁+e₂₂', insert: '\\psi=\\frac{1}{\\sqrt{2}}\\left(e_1\\otimes e_1+e_2\\otimes e_2\\right)', ja: '単位ベクトルの積の和で書いた状態' },
    ],
  },
  {
    ...command('乱数', 'viterbi'), ja: '隠れ状態の、最も確率の高い経路（初めの確率・推移の行列・状態ごとの観測の確率の行列・観測の番号の並び。長押しで、前向きの和・時刻ごとの確率・時刻ごとに違う推移）',
    variants: [
      { label: 'forward', insert: '\\operatorname{forward}\\left(\\left(0.6,0.4\\right),#?,#?,\\left(1,2,1\\right)\\right)', ja: '前向きの和（行が時刻、列が状態。最後の行の和が、観測の並びの確率）' },
      { label: 'posterior', insert: '\\operatorname{posterior}\\left(\\left(0.6,0.4\\right),#?,#?,\\left(1,2,1\\right)\\right)', ja: 'すべての観測を知ったときの、時刻ごとの状態の確率' },
      { label: 'pₜ₊₁=pₜPₜ', insert: 'p_{t+1}=p_tP_t', ja: '時刻ごとに違う推移（p_0 = (1, 0) と P_t = … の行と一緒に。⚙「推移の図」で、時刻を横に並べた図）' },
    ],
  },
  { group: '表', feature: 'table', label: 'ℤ²の点', insert: '\\left\\{\\left(x,y\\right)\\in\\mathbb{Z}^2\\mid x^2+y^2=25\\right\\}', ja: '条件に合う整数の点' },
  {
    group: '表', feature: 'grid', label: 'aₙ₊₁(i,j)', insert: 'a_{n+1}\\left(i,j\\right)=a_n\\left(i-1,j\\right)+a_n\\left(i+1,j\\right)', ja: '格子の漸化式（初めの段は a_0(i, j) = …）。長押しで、横 1 列の格子・段の無い格子の表',
    variants: [
      { label: 'bₙ₊₁(i)', insert: 'b_{n+1}\\left(i\\right)=b_n\\left(i-1\\right)+b_n\\left(i+1\\right)', ja: '横 1 列の格子（初めの段は b_0(i) = …）' },
      { label: 'D(i,j)=', insert: 'D\\left(i,j\\right)=D\\left(i-1,j\\right)+D\\left(i,j-1\\right)', ja: '左と下の値から決まる格子（端は D(i, 0) = 1・D(0, j) = 1）' },
    ],
  },
  {
    group: '分割と測度', feature: 'partition', label: 'Δ', insert: '\\Delta', ja: '分割の名前 Δ（Δ=[0,0.3,1] で決める。点は x_k、幅は Δx_k）。長押しで、刻む点の並び・小区間の幅・和の形',
    variants: [
      { label: 'Δ=[,,]', insert: '\\Delta=\\left[#?,#?,#?\\right]', ja: '刻む点を並べて決める' },
      { label: 'Δx_k', insert: '\\Delta x_k', ja: 'k 番目の小区間の幅 x_k − x_{k−1}' },
      { label: 'Σf(ζ_k)Δx_k', insert: '\\sum_{k=1}^{n}f\\left(\\zeta_k\\right)\\Delta x_k', ja: 'リーマン和の、もとの形' },
    ],
  },
  command('分割と測度', 'partition'), command('分割と測度', 'mesh'),
  {
    group: '分割と測度', feature: 'choice', label: 'ζₖ∈', insert: '\\zeta_k\\in\\left[x_{k-1},x_k\\right]', ja: '小区間ごとに 1 つ選んだ点（代表点）ζ_k。長押しで、集合から選んだ 1 点・2 つ目の番号の代表点',
    variants: [
      { label: 'c∈A', insert: 'c\\in\\left[#?,#?\\right]', ja: '区間や集合から選んだ 1 点（選び方は ⚙。図の点を引いても選べる）' },
      { label: 'ηⱼ∈', insert: '\\eta_j\\in\\left[y_{j-1},y_j\\right]', ja: '縦の分割の、小区間ごとの代表点' },
    ],
  },
  {
    group: '分割と測度', feature: 'riemann', label: 'R(f,Δ,ζ)', insert: 'R\\left(f,\\Delta,\\zeta\\right)', ja: 'リーマン和 Σ f(ζ_k)Δx_k（関数・分割・代表点）。長押しで上の和・下の和・床や線や面の上の和',
    variants: [
      { label: 'U(f,Δ)', insert: 'U\\left(f,\\Delta\\right)', ja: '上の和: 小区間ごとの上限を高さにした和' },
      { label: 'L(f,Δ)', insert: 'L\\left(f,\\Delta\\right)', ja: '下の和: 小区間ごとの下限を高さにした和' },
      { label: 'R(f,Δ₁×Δ₂)', insert: 'R\\left(f,\\Delta_1\\times\\Delta_2\\right)', ja: '床を升に割って、柱を足す和' },
      { label: 'R(f,Δ;C)', insert: 'R\\left(f,\\Delta;C\\right)', ja: '曲線 C に沿った和（C(t)=(cos t, sin t) のように決めておく）' },
      { label: 'R(f,Δ₁×Δ₂;S)', insert: 'R\\left(f,\\Delta_1\\times\\Delta_2;S\\right)', ja: '曲面 S の上の和（S(u,v)=(…) と決めておく）' },
    ],
  },
  {
    group: '分割と測度', feature: 'netlimit', label: 'lim|Δ|→0', insert: '\\lim_{\\left|\\Delta\\right|\\to0}#?', ja: '分割の一番広い幅を 0 に近づける極限（空欄は R(f,Δ,ζ) など。長押しでほかの量 → 0・大きさ → ∞）',
    variants: [
      { label: 'lim q→0', insert: '\\lim_{#?\\to0}#?', ja: '量が 0 に近づく極限（空欄は a_n・x²+y² などの量）' },
      { label: '‖x‖→∞', insert: '\\lim_{\\left\\|#?\\right\\|\\to\\infty}#?', ja: '大きさを限りなく大きくした極限' },
      { label: 'lim|Δ₁×Δ₂|→0', insert: '\\lim_{\\left|\\Delta_1\\times\\Delta_2\\right|\\to0}#?', ja: '縦と横の分割を一緒に細かくする極限' },
    ],
  },
  {
    group: '分割と測度', feature: 'darboux', label: '上積分', insert: '\\overline{\\int_{#?}^{#?}}#?\\,dx', ja: '上積分: 上の和の下限（長押しで下積分・分割を動かした上限と下限）',
    variants: [
      { label: '下積分', insert: '\\underline{\\int_{#?}^{#?}}#?\\,dx', ja: '下積分: 下の和の上限' },
      { label: 'inf U', insert: '\\inf_{\\Delta}U\\left(f,\\Delta\\right)', ja: '分割を動かした、上の和の下限（区間は Δ の行の両端）' },
      { label: 'sup L', insert: '\\sup_{\\Delta}L\\left(f,\\Delta\\right)', ja: '分割を動かした、下の和の上限' },
    ],
  },
  {
    group: '分割と測度', feature: 'darboux', label: 'ω_f', insert: '\\omega_{f}\\left(x\\right)', ja: '点 x での f の振れ幅（連続なら 0。長押しで区間の上の振れ幅）',
    variants: [{ label: 'ω_f([a,b])', insert: '\\omega_{f}\\left(\\left[#?,#?\\right]\\right)', ja: '区間の上の f の上限と下限の差' }, { label: 'osc f', insert: '\\operatorname{osc}_{x\\in\\left[#?,#?\\right]}#?', ja: '式の振れ幅（上限 − 下限。空欄は範囲と式）' }],
  },
  {
    group: '分割と測度', feature: 'darboux', label: 'V(f)', insert: 'V_{#?}^{#?}\\left(f\\right)', ja: '全変動: 上がりと下がりの大きさの合計（長押しで上がりだけ・下がりだけ）',
    variants: [
      { label: 'P(f)', insert: 'P_{#?}^{#?}\\left(f\\right)', ja: '正の変動（上がった分の合計）' },
      { label: 'N(f)', insert: 'N_{#?}^{#?}\\left(f\\right)', ja: '負の変動（下がった分の合計）' },
    ],
  },
  { group: '分割と測度', feature: 'darboux', label: '∫f d(g)', insert: '\\int_{#?}^{#?}#?\\,d\\left(x^2\\right)', ja: 'g の増えた分で重みを付けた積分（スティルチェス積分。g は ⌊x⌋ のように跳んでもよい。長押しで、端を選べる集合の上の ∫ f dF・跳びの前後の値・カントール関数）',
    variants: [
      { label: '∫₍ₐ,ᵦ₎f dF', insert: '\\int_{\\left(#?,#?\\right]}#?\\,dF', ja: '集合の上の、関数 F の増分での積分（端の跳びは、端が範囲に入るときだけ足す。F は、ほかの行で決めた関数）' },
      { label: 'F(x−)', insert: 'F\\left(#?-\\right)', ja: '左から近づけた F の値（跳びの直前の値）' },
      { label: 'F(x+)', insert: 'F\\left(#?+\\right)', ja: '右から近づけた F の値（跳びの直後の値）' },
      { label: 'cantor', insert: '\\operatorname{cantor}\\left(#?\\right)', ja: 'カントール関数: 0 から 1 へ、ほとんどすべての点で傾き 0 のまま増える連続な関数（2 つ目の引数は、残す割合。ふつうは 1/3）' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: 'μ(A)', insert: '\\mu\\left(#?\\right)', ja: '集合の測度（決めていなければ長さ・面積。長押しで、ルベーグ測度 λ・個数・f が t より大きい所・曲線の長さ）',
    variants: [
      { label: 'λ(A)', insert: '\\lambda\\left(#?\\right)', ja: '長さ・面積・体積（ルベーグ測度）' },
      { label: '#(A)', insert: '\\#\\left(#?\\right)', ja: '元の個数' },
      { label: 'μ({f>t})', insert: '\\mu\\left(\\left\\{f>t\\right\\}\\right)', ja: 'f が t より大きい所の測度' },
      { label: 'H¹(C)', insert: '\\mathcal{H}^1\\left(#?\\right)', ja: '曲線の像の長さ（同じ所を何回なぞっても 1 回だけ数える）' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: 'μ*(A)', insert: '\\mu^{*}\\left(#?\\right)', ja: '外測度: 開いた区間で覆う長さの下限（長押しで、内測度・外容積・内容積）',
    variants: [
      { label: 'μ_*(A)', insert: '\\mu_{*}\\left(#?\\right)', ja: '内測度: 中に入る閉じた集合の上限' },
      { label: 'J̄(A)', insert: '\\overline{J}\\left(#?\\right)', ja: '外容積: 有限個の区間や長方形で覆う大きさ' },
      { label: 'J̲(A)', insert: '\\underline{J}\\left(#?\\right)', ja: '内容積: 有限個の区間や長方形で中を埋める大きさ' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: '|ν|(A)', insert: '\\left|\\nu\\right|\\left(#?\\right)', ja: '符号つき測度の全変動: 負の重みも正に数えた大きさ（長押しで、正の部分・負の部分・関数 F の増分で測った大きさ）',
    variants: [
      { label: 'ν⁺(A)', insert: '\\nu^+\\left(#?\\right)', ja: '符号つき測度の、正の部分だけの大きさ' },
      { label: 'ν⁻(A)', insert: '\\nu^-\\left(#?\\right)', ja: '符号つき測度の、負の部分だけの大きさ' },
      { label: 'μ_F(A)', insert: '\\mu_F\\left(#?\\right)', ja: '関数 F の増分で測った大きさ（F は、ほかの行で決めた関数。跳ぶ点は、跳びの高さが重み）' },
    ],
  },
  // 集合の極限（文書 34 の「集合の極限の書き方」）: 記号と、長押しで定義どおりの ⋂⋃・⋃⋂
  {
    group: '集合の極限', feature: 'measure', label: 'limsup Aₙ', insert: '\\limsup_{n\\to\\infty}A_n', ja: '集合の上極限: 何度でも現れる点の集合（長押しで定義どおりの形 ⋂⋃・∀∃）',
    variants: [
      { label: '⋂⋃Aₖ', insert: '\\bigcap_{n=1}^{\\infty}\\bigcup_{k=n}^{\\infty}A_k', ja: '上極限の定義: どの番号から先にも、入る番号がある' },
      { label: '∀n∃k', insert: '\\left\\{x\\mid\\forall n\\in\\mathbb{N},\\exists k\\ge n,\\ x\\in A_k\\right\\}', ja: '上極限を ∀・∃ で書いた形' },
    ],
  },
  {
    group: '集合の極限', feature: 'measure', label: 'liminf Aₙ', insert: '\\liminf_{n\\to\\infty}A_n', ja: '集合の下極限: ある番号から先はずっと入っている点の集合（長押しで定義どおりの形 ⋃⋂・∃∀）',
    variants: [
      { label: '⋃⋂Aₖ', insert: '\\bigcup_{n=1}^{\\infty}\\bigcap_{k=n}^{\\infty}A_k', ja: '下極限の定義: ある番号から先の、どの集合にも入る' },
      { label: '∃n∀k', insert: '\\left\\{x\\mid\\exists n\\in\\mathbb{N},\\forall k\\ge n,\\ x\\in A_k\\right\\}', ja: '下極限を ∃・∀ で書いた形' },
    ],
  },
  {
    group: '集合の極限', feature: 'measure', label: 'lim t→a+', insert: '\\lim_{t\\to0+}A_t', ja: '集合の右極限: t を右から近づけたときの A_t の極限（長押しで定義どおりの形・両側の上極限と下極限）',
    variants: [
      { label: '⋂⋃ 右', insert: '\\bigcap_{r>0}\\bigcup_{0<t<r}A_t', ja: '右からの上極限の定義' },
      { label: '⋃⋂ 右', insert: '\\bigcup_{r>0}\\bigcap_{0<t<r}A_t', ja: '右からの下極限の定義' },
      { label: '⋂⋃ 両側', insert: '\\bigcap_{r>0}\\bigcup_{0<\\left|t\\right|<r}A_t', ja: '両側からの上極限 limsup_{t→0} A_t の定義' },
      { label: '⋃⋂ 両側', insert: '\\bigcup_{r>0}\\bigcap_{0<\\left|t\\right|<r}A_t', ja: '両側からの下極限 liminf_{t→0} A_t の定義' },
    ],
  },
  {
    group: '集合の極限', feature: 'measure', label: 'lim t→a−', insert: '\\lim_{t\\to0-}A_t', ja: '集合の左極限: t を左から近づけたときの A_t の極限（長押しで定義どおりの形）',
    variants: [
      { label: '⋂⋃ 左', insert: '\\bigcap_{r>0}\\bigcup_{-r<t<0}A_t', ja: '左からの上極限の定義' },
      { label: '⋃⋂ 左', insert: '\\bigcup_{r>0}\\bigcap_{-r<t<0}A_t', ja: '左からの下極限の定義' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: '∫f dμ', insert: '\\int_{#?}#?\\,d\\mu', ja: '測度 μ での積分（ルベーグ積分。長押しで、くり返しの積分 ∫∫f dμ dν・μ(dx) と書く形・L^p ノルム・関数の内積）',
    variants: [
      { label: '∫f μ(dx)', insert: '\\int_{#?}#?\\,\\mu\\left(dx\\right)', ja: '測度での積分の、積む文字を後ろに書く形' },
      { label: '∫∫f dμdν', insert: '\\int_{#?}\\int_{#?}#?\\,d\\mu\\left(x\\right)\\,d\\nu\\left(y\\right)', ja: 'くり返しの積分: 内側を μ、外側を ν で、書いた順に積む（順番を替えた式と = で結ぶと、替えてよいかを調べる）' },
      { label: '‖f‖_{L^p}', insert: '\\left\\|f\\right\\|_{L^{#?}\\left(\\mu\\right)}', ja: 'L^p ノルム: |f|^p の積分の p 乗根' },
      { label: '⟨f,g⟩_{L²}', insert: '\\left\\langle #?,#?\\right\\rangle_{L^2\\left(\\left[#?,#?\\right]\\right)}', ja: '関数の内積: 区間の上の f(x)g(x) の積分（空欄は 2 つの関数と区間の両端）' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: 'dν/dμ', insert: '\\frac{d\\nu}{d\\mu}\\left(x\\right)', ja: '密度: μ で測り直して ν になる倍率（長押しで、絶対連続 ≪・その否定・特異 ⊥・ルベーグ分解）',
    variants: [
      { label: 'ν≪μ', insert: '\\nu\\ll\\mu', ja: '絶対連続: μ で 0 の集合は、ν でも 0 か' },
      { label: 'ν̸≪μ', insert: '\\nu\\not\\ll\\mu', ja: '絶対連続でない: μ で 0 なのに、ν で 0 でない集合があるか' },
      { label: 'ν⊥μ', insert: '\\nu\\perp\\mu', ja: '互いに特異: ν と μ が、交わらない集合に集中しているか' },
      { label: 'ν_ac(A)', insert: '\\nu_{\\mathrm{ac}}\\left(#?\\right)', ja: 'ルベーグ分解の、密度のある部分の大きさ（添字 s なら特異な部分、pp なら点の重み、sc なら残り）' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: 'f=g a.e.', insert: 'f=g\\ \\text{a.e.}', ja: 'ほとんど至る所で等しい: 違う所の測度が 0 か（長押しで、ほとんど至る所で近づくか・本質的な上限・不連続点の集合）',
    variants: [
      { label: 'fₙ→f a.e.', insert: 'f_n\\to #?\\ \\text{a.e.}', ja: 'ほとんど至る所で近づくか（⚙ で収束の種類を見比べる）' },
      { label: 'ess sup', insert: '\\operatorname{ess\\,sup}_{#?}#?', ja: '本質的な上限: 測度 0 の点での値を数えない上限（空欄は範囲と関数）' },
      { label: 'D_f', insert: 'D_f', ja: 'f の不連続点の集合' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: '(C)∫f dν', insert: '\\left(C\\right)\\int_{#?}#?\\,d\\nu', ja: 'ショケ積分: 横に切った層の大きさ ν を、高さの順に足す（長押しで、上限と最小の積分 (S)∫・加法性を満たさない集合関数の行）',
    variants: [
      { label: '(S)∫f dν', insert: '\\left(S\\right)\\int_{#?}#?\\,d\\nu', ja: '上限と最小の積分: 高さ t と、その層の大きさ ν({f ≥ t}) の小さいほうの、上限' },
      { label: 'ν(A)=√λ', insert: '\\nu\\left(A\\right)=\\sqrt{\\lambda\\left(A\\right)}', ja: '加法性を満たさない集合関数の行（λ(A)²・|A|²・g(P(A)) なども。(C)∫・(S)∫ で積む）' },
      { label: 'ν({1})=…', insert: '\\nu\\left(\\left\\{1\\right\\}\\right)=0.3,\\ \\nu\\left(\\left\\{2\\right\\}\\right)=0.4,\\ \\nu\\left(\\left\\{1,2\\right\\}\\right)=1', ja: '有限集合の集合関数を、部分集合ごとの値の表で決める行' },
    ],
  },
  {
    group: '測度', feature: 'measure', label: 'δₐ', insert: '\\delta_{a}', ja: '点 a だけに重み 1 を置いた測度。長押しで、密度・写した測度・制限・平面の測度と直積',
    variants: [
      { label: 'dμ=…dx', insert: 'd\\mu=#?\\,dx', ja: '密度で決めた測度' },
      { label: 'f_*μ', insert: 'f_{*}\\mu', ja: 'f で写した測度: 集合の逆像の測度' },
      { label: 'μ|_A', insert: '\\mu|_{A}', ja: '集合 A の中だけで測る測度' },
      { label: 'μ×ν', insert: '\\mu\\times\\nu', ja: '2 つの測度の積' },
      { label: 'μ(A)=∬x+y', insert: '\\mu\\left(A\\right)=\\int_A\\left(x+y\\right)\\,dA', ja: '場所ごとの濃さ x+y で量る、平面の測度の行（点の重みは +3δ_{(1,1)}(A)）' },
      { label: '(μ×ν)(A)', insert: '\\left(\\mu\\times\\nu\\right)\\left(#?\\right)', ja: '直積測度: 横を μ、縦を ν で量る（A は [0,1]×[0,2] のような平面の集合。μ・ν は、ほかの行で決めた測度）' },
    ],
  },
  { group: '測度', feature: 'measure', label: 'f⁻¹(A)', insert: 'f^{-1}\\left(A\\right)', ja: '逆像: f の値が A に入る x の集合' },
  { group: '測度', feature: 'partition', label: '𝟏_A', insert: '\\mathbf{1}_{A}\\left(x\\right)', ja: '指示関数: x が集合 A に入れば 1、入らなければ 0' },
  {
    group: '系', feature: 'states', label: "q′,p′", insert: "q'=p,p'=-\\sin q", ja: '好きな文字の微分方程式の系（長押しで 2 階の式・1 つの量の増え方・感染の広がり）',
    variants: [
      { label: 'x″=−x', insert: "s''=-s,s\\left(0\\right)=1,s'\\left(0\\right)=0", ja: '2 階の式（ばねの動き。初めの値も同じ行に）' },
      { label: "N′=", insert: "N'=N\\left(1-\\frac{N}{10}\\right),N\\left(0\\right)=1", ja: '1 つの量の増え方' },
      { label: 'S′,I′,R′', insert: "S'=-2SI,I'=2SI-I,R'=I,S\\left(0\\right)=0.99,I\\left(0\\right)=0.01,R\\left(0\\right)=0,0\\le t\\le20", ja: '3 つの量の移り変わり（t の範囲も同じ行に）' },
      { label: 'ẋᵢ=…', insert: '\\dot x_i=-i\\,x_i,\\ x_i\\left(0\\right)=1,\\ i=1,\\ldots,4', ja: '番号の付いた連立（番号の範囲も書く。端の条件 x_0=x_n などは、別の行に分けてもよい）' },
    ],
  },
  { group: '系', feature: 'family', label: '族', insert: '\\left\\{\\left(t,kt\\right)\\mid0\\le t\\le1,k\\in\\left\\{0,\\dots,12\\right\\}\\right\\}', ja: '番号 k で並べた曲線の族' },
  // 商と数の集合（文書 27 の NQ6）。1 段の幅 9 にちょうど 3 段なので、足すときは長押しに
  {
    group: '商', feature: 'quotient', label: 'ℝ/ℤ', insert: '\\mathbb{R}/#?\\mathbb{Z}', ja: '数直線を整数倍だけずらして重ねた円 ℝ/Lℤ（空欄は周の長さ L。長押しで ℚ/ℤ・ℝ/ℚ）',
    variants: [
      { label: 'ℚ/ℤ', insert: '\\mathbb{Q}/\\mathbb{Z}', ja: '1 で割った余りが同じ有理数を 1 点に' },
      { label: 'ℝ/ℚ', insert: '\\mathbb{R}/\\mathbb{Q}', ja: '割る側が数直線に詰まっている商' },
      { label: 'ℤ[1/p]/ℤ', insert: '\\mathbb{Z}\\left[\\frac{1}{#?}\\right]/\\mathbb{Z}', ja: '分母が p のべきの数を、1 で割った余りで分けた商（どの元の位数も p のべき）' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: 'ℝ²/ℤ²', insert: '\\mathbb{R}^2/\\mathbb{Z}^2', ja: '平面を格子で割ったトーラス（長押しで、格子を ⟨ ⟩ の中の 2 つのベクトルで書く形・1 方向だけで割った円柱）',
    variants: [
      { label: 'ℝ²/⟨u,v⟩', insert: '\\mathbb{R}^2/\\left\\langle\\left(#?,#?\\right),\\left(#?,#?\\right)\\right\\rangle', ja: '2 つのベクトルの格子で割ったトーラス' },
      { label: '円柱', insert: '\\mathbb{R}^2/\\left(\\mathbb{Z}\\times\\left\\{0\\right\\}\\right)', ja: '横の向きだけで割った円柱' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: 'ℂ/Λ', insert: '\\mathbb{C}/\\left(\\mathbb{Z}+#?\\mathbb{Z}\\right)', ja: '複素平面を格子 ℤ + τℤ で割ったトーラス（空欄は τ。虚部が 0 でない数。長押しで、掛け算で割った商・射影直線）',
    variants: [
      { label: 'ℂ^×/(z∼az)', insert: '\\mathbb{C}^{\\times}/\\left(z\\sim #?z\\right)', ja: 'z と az を同じ点にした商（|a| が 1 でなければトーラス。代表は円環）' },
      { label: 'ℂ/(z∼−z)', insert: '\\mathbb{C}/\\left(z\\sim-z\\right)', ja: 'z と −z を同じ点にした円すいの形（z∼iz なら 1/4 の扇形。z² で平面と同じ形）' },
      { label: 'ℂP¹', insert: '\\mathbb{C}P^1', ja: '射影直線: [z : w] を、0 でない数を掛けても同じ点とみた球面' },
      { label: '[z:w]=[u:v]', insert: '\\left[#?:#?\\right]=\\left[#?:#?\\right]', ja: '斉次座標の 2 点が同じ点か' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: 'ℤ/nℤ', insert: '\\mathbb{Z}/#?\\mathbb{Z}', ja: 'n で割った余りの円（長押しで 2 つの積・整数の格子で割った商・有限集合の商 A/∼）',
    variants: [
      { label: 'ℤ/m×ℤ/n', insert: '\\mathbb{Z}/#?\\mathbb{Z}\\times\\mathbb{Z}/#?\\mathbb{Z}', ja: '余りの円 2 つの積' },
      { label: 'ℤ²/⟨u,v⟩', insert: '\\mathbb{Z}^2/\\left\\langle\\left(#?,#?\\right),\\left(#?,#?\\right)\\right\\rangle', ja: '整数の点を、整数の格子で割った商' },
      { label: 'A/∼', insert: 'A/{\\sim}', ja: '有限集合 A を、ほかの行で x∼y⇔… と決めた関係で分けた類の一覧と図（同値関係でなければ、壊れた組を示す）' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: '[a]', insert: '\\left[#?\\right]_{\\mathbb{R}/#?\\mathbb{Z}}', ja: '商の点 [a]（類）。下付きは商の式か、T = ℝ/ℤ のように付けた名前（長押しで平面の点の類・2 つの類の比べ）',
    variants: [
      { label: '[(a,b)]', insert: '\\left[\\left(#?,#?\\right)\\right]_{\\mathbb{R}^2/\\mathbb{Z}^2}', ja: 'トーラスの点 [(a, b)]' },
      { label: '[a]=[b]', insert: '\\left[#?\\right]_{\\mathbb{R}/\\mathbb{Z}}=\\left[#?\\right]_{\\mathbb{R}/\\mathbb{Z}}', ja: '2 つの点が同じ類かを答える（下付きは同じ商）' },
      { label: 'x∼y⇔x≡y', insert: 'x\\sim y\\iff x\\equiv y\\pmod{#?}', ja: '関係 ∼ を決める行: n で割った余りが同じ（下付きの無い [2]+[3]=[1] の行と一緒に）' },
      { label: '[a]+[b]=[c]', insert: '\\left[#?\\right]+\\left[#?\\right]=\\left[#?\\right]', ja: '類の足し算（積 [a][b]・べき [a]^2 も。関係 ∼ の行が要る）' },
      { label: '[a]∈X/∼', insert: '\\left[#?\\right]\\in #?/{\\sim}', ja: '類が商の元か（∼ が X の上の同値関係なら、a ∈ X と同じ）' },
      { label: 'x∼y⇔∃A∈P', insert: 'x\\sim y\\iff\\exists A\\in P\\ \\left(x\\in A\\land y\\in A\\right)', ja: '分割 P={{…},{…}} から決まる関係: 同じ組に入ること' },
      { label: 'q(x)=[x]', insert: 'q\\left(x\\right)=\\left[x\\right]_{\\sim}', ja: '商の写像: x を、その類へ' },
      { label: 'f̄([x])=f(x)', insert: '\\bar{f}\\left(\\left[x\\right]\\right)=#?', ja: '商の上の写像。代表元の選び方で値が変わらないかを、反例つきで答える' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: 'd([a],[b])', insert: 'd\\left(\\left[#?\\right]_{\\mathbb{R}/\\mathbb{Z}},\\left[#?\\right]_{\\mathbb{R}/\\mathbb{Z}}\\right)', ja: '商の上の 2 点の平らな距離と最短の道（下付きは同じ商。長押しで、商の間の写像・元の位数・番号で並べた類・組から作る整数）',
    variants: [
      { label: 'f([a])', insert: 'f:\\mathbb{Z}/#?\\mathbb{Z}\\to\\mathbb{Z}/#?\\mathbb{Z},\\ f\\left(\\left[a\\right]\\right)=\\left[#?a\\right]', ja: '商の間の写像: 代表の取り方によらないか・単射・全射・位数と、矢印の図（ℝ/ℤ・ℝ²/ℤ²・ℂ/(z∼−z) からも）' },
      { label: 'ord([a])', insert: '\\operatorname{ord}\\left(\\left[#?\\right]_{\\mathbb{Q}/\\mathbb{Z}}\\right)', ja: '元の位数: 何倍すると 0 の類になるか' },
      { label: '{[an]}', insert: '\\left\\{\\left[#?n\\right]\\mid n\\in\\mathbb{N}\\right\\}\\subset\\mathbb{R}/\\mathbb{Z}', ja: '番号で並べた類の集合: 係数が分数なら有限個、無理数なら円に詰まる' },
      { label: '(a,b)∼(c,d)', insert: '\\left(a,b\\right)\\sim\\left(c,d\\right)\\iff a+d=b+c', ja: '組から整数を作る関係（ad = bc なら有理数）。[(1,3)]+[(5,2)]=[(4,3)] や、演算の決まり [(a,b)]·[(c,d)]=… の行と一緒に' },
      { label: 'F([x,y])', insert: 'F:\\mathbb{R}^2/\\mathbb{Z}^2\\to\\mathbb{R},\\ F\\left(\\left[x,y\\right]\\right)=\\sin2\\pi x+\\cos2\\pi y', ja: 'トーラスの上の関数: 周期があれば、代表の取り方によらない（F([x,y]) = x は反例つきで違う）' },
    ],
  },
  { group: '商', feature: 'quotient', label: '[(t,kt)]', insert: '\\left[\\left(t,#?t\\right)\\right]_{\\mathbb{R}^2/\\mathbb{Z}^2}', ja: 'トーラスに巻き付く直線（空欄は傾き。分数なら閉じる）' },
  {
    group: '商', feature: 'quotient', label: '帯を貼る', insert: '\\left[0,1\\right]\\times\\left[-1,1\\right]/\\left(\\left(0,t\\right)\\sim\\left(1,-t\\right)\\right)', ja: '帯の左右の辺を逆向きに貼ったメビウスの帯（長押しで同じ向きの円柱・線分の両端）',
    variants: [
      { label: '同じ向き', insert: '\\left[0,1\\right]\\times\\left[-1,1\\right]/\\left(\\left(0,t\\right)\\sim\\left(1,t\\right)\\right)', ja: '同じ向きに貼った円柱' },
      { label: '線分の端', insert: '\\left[0,1\\right]/\\left\\{0,1\\right\\}', ja: '線分の両端を 1 点にした円' },
      { label: 'はり合わせの行', insert: '\\left(0,t\\right)\\sim\\left(1,1-t\\right)', ja: '同じ点にする 2 つを決める行。X=[0,1]×[0,1] の行と X/∼ の行と一緒に（文字の無い p ∼ q は、同じ点かの問い）' },
      { label: 'X/∼', insert: 'X/{\\sim}', ja: 'ほかの行のはり合わせ (0, t) ∼ (1, 1−t)・x ∼ −x か、x∼y⇔… の行で、集合 X を割った商' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: '□を貼る', insert: '\\left[0,1\\right]^2/\\left(\\left(0,v\\right)\\sim\\left(1,v\\right),\\left(u,0\\right)\\sim\\left(u,1\\right)\\right)', ja: '正方形の向かい合う辺を貼ったトーラス（長押しで、上下が逆向きのクラインの壺・どちらも逆向きの射影平面）',
    variants: [
      { label: '壺', insert: '\\left[0,1\\right]^2/\\left(\\left(0,v\\right)\\sim\\left(1,v\\right),\\left(u,0\\right)\\sim\\left(1-u,1\\right)\\right)', ja: '上下の辺が逆向き: クラインの壺' },
      { label: '射影平面', insert: '\\left[0,1\\right]^2/\\left(\\left(0,v\\right)\\sim\\left(1,1-v\\right),\\left(u,0\\right)\\sim\\left(1-u,1\\right)\\right)', ja: 'どちらの組も逆向き: 射影平面' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: 'S²/±', insert: 'S^2/\\left(p\\sim-p\\right)', ja: '球面の向かい合う点を 1 点にした射影平面（長押しで円周の形）',
    variants: [{ label: 'S¹/±', insert: 'S^1/\\left(p\\sim-p\\right)', ja: '円周の向かい合う点を 1 点に' }],
  },
  {
    group: '商', feature: 'quotient', label: 'Sⁿ', insert: 'S^{#?}', ja: '単位円周 S¹・単位球面 S²（空欄は 1 か 2。長押しで中の詰まった Dⁿ・円周 2 つの積）',
    variants: [
      { label: 'Dⁿ', insert: 'D^{#?}', ja: '区間 [−1, 1] の D¹・単位円板 D²' },
      { label: 'S¹×S¹', insert: 'S^1\\times S^1', ja: '円周 2 つの積はトーラス' },
    ],
  },
  {
    group: '商', feature: 'quotient', label: 'D²/∂D²', insert: 'D^2/\\partial D^2', ja: '円板の縁全体を 1 点にした球面（長押しで正方形の形）',
    variants: [{ label: '□/∂□', insert: '\\left[0,1\\right]^2/\\partial\\left[0,1\\right]^2', ja: '正方形の縁を 1 点にした球面' }],
  },
  {
    group: '商', feature: 'quotient', label: 'x∼−x', insert: '\\mathbb{R}/\\left(x\\sim-x\\right)', ja: '数直線を 0 で折った半直線（長押しで、1 だけずらす同一視）',
    variants: [{ label: 'x∼x+1', insert: '\\mathbb{R}/\\left(x\\sim x+1\\right)', ja: 'ずらす同一視は ℝ/ℤ と同じ円' }],
  },
  {
    group: '数の集合', feature: 'numbers', label: 'aℤ+b', insert: '#?\\mathbb{Z}+#?', ja: 'a おきに並ぶ点（長押しで倍数 aℤ・0 から片側だけの aℕ・2 つの間隔の和）',
    variants: [
      { label: 'aℤ', insert: '#?\\mathbb{Z}', ja: 'a の倍数' },
      { label: 'aℕ', insert: '#?\\mathbb{N}', ja: 'a の正の倍数' },
      { label: 'aℤ+bℤ', insert: '#?\\mathbb{Z}+#?\\mathbb{Z}', ja: '2 つの間隔の和（比が有理数なら等間隔、無理数なら詰まる）' },
      { label: '⟨a,b⟩ℤ', insert: '\\left\\langle #?,#?\\right\\rangle_{\\mathbb{Z}}', ja: '数で生成する群: 整数倍の和の全体（最大公約数の倍数）' },
    ],
  },
  {
    group: '数の集合', feature: 'numbers', label: 'ℤ+iℤ', insert: '\\mathbb{Z}+i\\mathbb{Z}', ja: '複素平面の格子点（長押しで ℤ[ ] の形・ベクトルの格子）',
    variants: [
      { label: 'ℤ[·]', insert: '\\mathbb{Z}\\left[#?\\right]', ja: 'ℤ[i]・ℤ[√2]（空欄は i か √2 など）' },
      { label: 'uℤ+vℤ', insert: '\\left(#?,#?\\right)\\mathbb{Z}+\\left(#?,#?\\right)\\mathbb{Z}', ja: '2 つのベクトルの格子点' },
    ],
  },
  {
    group: '数の集合', feature: 'numbers', label: 't∈ℚ', insert: '\\left\\{\\left(#?,#?\\right)\\mid t\\in\\mathbb{Q}\\right\\}', ja: 't を有理数だけで動かした点（空欄は t の式。長押しで無理数だけ）',
    variants: [{ label: 't∉ℚ', insert: '\\left\\{\\left(#?,#?\\right)\\mid t\\notin\\mathbb{Q}\\right\\}', ja: 't を無理数だけで動かした点' }],
  },
  // 集合だけで作る世界（文書 31 の LF7）
  {
    group: '集合だけの世界', feature: 'set_of_sets', label: 'Vₙ₊₁=𝒫(Vₙ)', insert: 'V_{n+1}=\\mathcal{P}\\left(V_n\\right)', ja: '前の段の部分集合をすべて集めて、次の段を作る（V_0 = ∅ の行と一緒に。V_4 や V_n の行の ⚙ で ∈ の図）。長押しで初めの段・階数・推移的',
    variants: [
      { label: 'V₀=∅', insert: 'V_0=\\varnothing', ja: '初めの段（空集合）' },
      { label: 'rank', insert: '\\operatorname{rank}\\left(#?\\right)', ja: '集合の階数: 元の階数 + 1 の上限（∅ は 0。中が行列なら行列の階数）' },
      { label: '推移的', insert: 'T\\left(x\\right):\\Leftrightarrow\\forall y\\in x\\left(y\\subseteq x\\right)', ja: '元の元が、いつも元でもある集合。T(V_3) のように使う' },
    ],
  },
  {
    group: '集合だけの世界', feature: 'set_of_sets', label: 'vₙ₊₁=vₙ∪{vₙ}', insert: 'v_{n+1}=v_n\\cup\\left\\{v_n\\right\\}', ja: 'フォン・ノイマンの自然数: 次の数は、それまでの数をすべて集めた集合（v_0 = ∅ の行と一緒に。v_3 = {v_0, v_1, v_2}）。長押しで初めの数・自然数の全体',
    variants: [
      { label: 'v₀=∅', insert: 'v_0=\\varnothing', ja: '初めの数 0（空集合）' },
      { label: 'ω={vₙ}', insert: '\\omega=\\left\\{v_n\\mid n\\in\\mathbb{N}_0\\right\\}', ja: 'フォン・ノイマンの自然数の全体' },
      { label: 'm<n⇔vₘ∈vₙ', insert: '\\forall m,n\\in\\mathbb{N}_0,\\left(m<n\\iff v_m\\in v_n\\right)', ja: '大小が、元かどうかと同じ（どの m・n でも成り立つかを調べる）' },
    ],
  },
  {
    group: '集合だけの世界', feature: 'set_of_sets', label: '0=∅', insert: '0=\\varnothing', ja: 'この行のあるグラフでは、∈・⊆・波括弧の中の数字を集合として読む（3 = {0, 1, 2}、2 ∈ 3）。長押しで次の数・別の決め方・順序対',
    variants: [
      { label: '3={0,1,2}', insert: '3=\\left\\{0,1,2\\right\\}', ja: '0 = ∅ の行があれば、成り立つかを調べる' },
      { label: 'S(x)=x∪{x}', insert: 'S\\left(x\\right)=x\\cup\\left\\{x\\right\\}', ja: '次の数を作る（S(2) = 3）' },
      { label: 'n+1={n}', insert: 'n+1=\\left\\{n\\right\\}', ja: '数の別の決め方（この行があると 3 = {2}、2 = {1}）' },
      { label: '(a,b)={{a},{a,b}}', insert: 'p\\left(a,b\\right)=\\left\\{\\left\\{a\\right\\},\\left\\{a,b\\right\\}\\right\\}', ja: '順序対を集合で作る（p(1, 2) と p(2, 1) は違う集合）' },
    ],
  },
  {
    group: '集合だけの世界', feature: 'set_of_sets', label: '(M,∈)', insert: '\\forall x\\in M\\,\\forall y\\in M\\left(\\left(\\forall z\\in M\\left(z\\in x\\Leftrightarrow z\\in y\\right)\\right)\\Rightarrow x=y\\right)',
    ja: '小さい世界 M（M = V_3 などの行）の中で「元が同じなら同じ集合」が成り立つか。長押しで、対・和集合・べき集合・部分集合の取り出し・底がある',
    variants: [
      { label: '対', insert: '\\forall a\\in M\\,\\forall b\\in M\\,\\exists p\\in M\\,\\forall z\\in M\\left(z\\in p\\Leftrightarrow z=a\\lor z=b\\right)', ja: 'どの 2 つにも、それだけを元に持つ集合があるか' },
      { label: '和集合', insert: '\\forall x\\in M\\,\\exists u\\in M\\,\\forall z\\in M\\left(z\\in u\\Leftrightarrow\\exists y\\in M\\left(y\\in x\\land z\\in y\\right)\\right)', ja: '元の元をすべて集めた集合があるか' },
      { label: 'べき集合', insert: '\\forall x\\in M\\,\\exists p\\in M\\,\\forall z\\in M\\left(z\\in p\\Leftrightarrow z\\subseteq x\\right)', ja: '部分集合をすべて集めた集合があるか' },
      { label: '取り出し', insert: '\\forall x\\in M\\,\\forall s\\subseteq x\\,\\exists y\\in M\\,\\forall z\\in M\\left(z\\in y\\Leftrightarrow z\\in x\\land z\\in s\\right)', ja: '部分集合を取り出しても、まだ M の中か' },
      { label: '底がある', insert: '\\forall x\\in M\\left(x\\ne\\varnothing\\Rightarrow\\exists y\\in x\\ y\\cap x=\\varnothing\\right)', ja: '空でない集合には、自分と元を共有しない元があるか（正則性）' },
    ],
  },
  // ブール代数とその拡張（文書 32）。中身が入るまで READY_FEATURES に入れない。自分のキー・長押しは、自分のまとまりに足す
  command('ブール関数', 'cube'),
  {
    ...command('ブール関数', 'Inf'), insert: '\\operatorname{Inf}_{x}\\left(#?\\right)', ja: '影響度: 変数 x を反転すると値が変わる割合（空欄は 0・1 の関数の名前。長押しで、すべての変数の合計・定義の形）',
    variants: [
      { label: 'Inf(f)', insert: '\\operatorname{Inf}\\left(#?\\right)', ja: 'すべての変数の影響度の合計' },
      { label: '#{f(v)≠f(v⊕e₁)}', insert: '2^{-3}\\#\\left\\{v\\in\\left\\{0,1\\right\\}^{3}\\mid f\\left(v\\right)\\ne f\\left(v\\oplus e_1\\right)\\right\\}', ja: '影響度の定義: 1 番目の変数を反転すると値が変わる組の割合（3 変数の f）' },
    ],
  },
  command('ブール関数', 'anf'),
  command('ブール関数', 'maj'),
  {
    group: 'ブール関数', feature: 'cube', label: 'Dᵥf', insert: 'D_{\\left(#?,#?,#?\\right)}f', ja: 'ブール関数 f の向きつきの差分 f(x) ⊕ f(x ⊕ v)（空欄は 0 か 1。1 の変数を同時に反転する。長押しで 1 つずつ・2 階・右辺から f を求める）',
    variants: [
      { label: 'Dₓf', insert: 'D_xf', ja: 'x を反転した差分（ブール微分）' },
      { label: 'DₓD_yf', insert: 'D_xD_yf', ja: '2 階のブール微分（4 つの角の値の ⊕。面を塗る）' },
      { label: 'L(v)=Σ…', insert: 'L\\left(v\\right)=\\sum_{i=1}^3\\left(f\\left(v\\right)-f\\left(v\\oplus e_i\\right)\\right)', ja: '0・1 の組を 1 つの文字 v で受ける定義（3 変数の f の、1 つずつ反転した値との差の和）' },
      { label: '∂f/∂x=', insert: '\\frac{\\partial f}{\\partial x}=\\lnot y\\land\\lnot z', ja: '微分がこの式になる f（f の行が無いとき。解の個数と、その 1 つ）' },
    ],
  },
  {
    ...command('スペクトル', 'walsh'),
    ja: 'ブール関数 f のスペクトル: 変数の組ごとの係数の棒（長押しで、係数 1 つ・教科書の定義の和）',
    variants: [
      { label: 'walsh(f)(S)', insert: '\\operatorname{walsh}\\left(#?\\right)\\left(0,0,1\\right)', ja: '係数 1 つ（S は、使う変数を 1 にした 0・1 の組）' },
      { label: 'Σ(−1)^{f(v)+S·v}', insert: '2^{-3}\\sum_{v\\in\\left\\{0,1\\right\\}^3}\\left(-1\\right)^{f\\left(v\\right)+v_1}', ja: '係数の定義（3 変数の f の、1 番目の変数だけの組）' },
    ],
  },
  {
    ...command('スペクトル', 'mle'),
    ja: '0・1 の点の値を通り、変数ごとに 1 次の、実数への拡張。変数が確率のときの f = 1 の確率（長押しで、点での値・教科書の定義の和）',
    variants: [
      { label: 'mle(f)(½,½)', insert: '\\operatorname{mle}\\left(#?\\right)\\left(\\frac12,\\frac12\\right)', ja: '点での値（2 変数の f）' },
      { label: 'Σf(b)∏xᵇ(1−x)¹⁻ᵇ', insert: 'z=\\sum_{b\\in\\left\\{0,1\\right\\}^2}f\\left(b\\right)x^{b_1}\\left(1-x\\right)^{1-b_1}y^{b_2}\\left(1-y\\right)^{1-b_2}', ja: '拡張の定義（2 変数の f）' },
    ],
  },
  {
    ...command('スペクトル', 'Stab'), insert: '\\operatorname{Stab}_{#?}\\left(#?\\right)',
    ja: '雑音安定性: 各入力を確率 (1−ρ)/2 で反転したときの、値が同じ割合 − 違う割合（ρ は添字に。長押しで、ρ を横にした曲線・教科書の定義の和）',
    variants: [
      { label: 'Stab(f)', insert: '\\operatorname{Stab}\\left(#?\\right)', ja: 'ρ を −1 から 1 まで動かした曲線' },
      { label: 'Σρ^{|S|}c²', insert: '\\sum_{s\\in\\left\\{0,1\\right\\}^3}\\left(#?\\right)^{s_1+s_2+s_3}\\operatorname{walsh}\\left(#?\\right)\\left(s\\right)^2', ja: 'スペクトルでの定義（3 変数の f。初めの空欄は ρ）' },
    ],
  },
  {
    group: '代数', feature: 'algebra', label: 'K=(B,∧,∨,¬)', insert: 'K=\\left(\\left\\{0,\\frac12,1\\right\\},\\min,\\max,x\\mapsto1-x,0,1;\\left\\{1\\right\\}\\right)',
    ja: '代数の行: 台・∧・∨・¬・0・1 と、; の後ろに指定値（真とみなす値。省くと 1 だけ）。長押しで 2 値・約数・部分集合・[0, 1]・演算 1 つの構造',
    variants: [
      { label: '{0,1}', insert: 'B=\\left(\\left\\{0,1\\right\\},\\land,\\lor,\\lnot,0,1\\right)', ja: '2 値の代数' },
      { label: '30 の約数', insert: 'D=\\left(\\left\\{1,2,3,5,6,10,15,30\\right\\},\\gcd,\\operatorname{lcm},x\\mapsto\\frac{30}{x},1,30\\right)', ja: '約数の代数（∧ は最大公約数、∨ は最小公倍数）' },
      { label: '𝒫(A)', insert: 'P=\\left(\\mathcal{P}\\left(\\left\\{1,2,3\\right\\}\\right),\\cap,\\cup,{}^c,\\varnothing,\\left\\{1,2,3\\right\\}\\right)', ja: '部分集合の代数' },
      { label: '[0,1]', insert: 'L=\\left(\\left[0,1\\right],\\min,\\max,x\\mapsto1-x,0,1\\right)', ja: '0 から 1 の数の代数（x ∧_L y は曲面にもなる）' },
      { label: '(G,∘)', insert: 'G=\\left(\\left\\{0,1,2\\right\\},\\left(a,b\\right)\\mapsto\\operatorname{mod}\\left(a+b,3\\right)\\right)', ja: '演算 1 つの構造（群かどうかを調べる）' },
    ],
  },
  {
    group: '代数', feature: 'algebra', label: 'K⊨φ', insert: 'K\\models #?', ja: 'K の元のどれを入れても、式の値が指定値に入るか（s = t なら等しいか）。式の 0・1 は K の 0・1（長押しで前提つき）',
    variants: [
      { label: 'φ⊨ψ', insert: '#?\\models_{K}#?', ja: '帰結: 左の式（, で並べる）が指定値に入る元では、いつも右も入るか' },
      { label: 'K⊨s=t', insert: 'K\\models #?=#?', ja: 'いつも等しいか' },
      { label: 'G⊨(x⋆y)⋆z=…', insert: 'G\\models\\left(x\\star y\\right)\\star z=x\\star\\left(y\\star z\\right)', ja: '演算 1 つの構造 G の法則。⋆・並べた xy・べき x² は、どれも G の演算（足し算の G では x + y）' },
    ],
  },
  {
    group: '代数', feature: 'algebra', label: '∧ₖ', insert: '#?\\land_{K}#?', ja: '代数 K の ∧（長押しで ∨・¬・⇒・≤・K の 1 と 0）',
    variants: [
      { label: '∨ₖ', insert: '#?\\lor_{K}#?', ja: '代数 K の ∨' },
      { label: '¬ₖ', insert: '\\lnot_{K}#?', ja: '代数 K の ¬' },
      { label: '⇒ₖ', insert: '#?\\Rightarrow_{K}#?', ja: '代数 K の含意（決めていなければ、a∧z≤b となる最大の z）' },
      { label: '≤ₖ', insert: '#?\\le_{K}#?', ja: '代数 K の順序（x ∧ y = x のこと）' },
      { label: '1ₖ', insert: '1_{K}', ja: '代数 K の 1' },
      { label: '0ₖ', insert: '0_{K}', ja: '代数 K の 0' },
    ],
  },
  {
    group: '代数', feature: 'algebra', label: '⟦φ⟧ₖ', insert: '\\left[\\!\\left[#?\\right]\\!\\right]_{K}', ja: '式の ∧・∨・¬ を、すべて K の演算で読んだ値',
  },
  {
    group: '代数', feature: 'algebra', label: '演算表', insert: 'T=\\begin{pmatrix}\\land&0&u&1\\\\0&0&0&0\\\\u&0&u&u\\\\1&0&u&1\\end{pmatrix}', ja: '見出しつきの演算表（1 行目と 1 列目が見出し）。代数の行に T と書いて使う（長押しで ¬ の表・表を使う代数）',
    variants: [
      { label: '¬ の表', insert: 'N=\\begin{pmatrix}\\lnot&0&u&1\\\\x&1&u&0\\end{pmatrix}', ja: '1 つの元の表（上の行が元、下の行がその否定）' },
      { label: '(…,T,S,N)', insert: 'M=\\left(\\left\\{0,u,1\\right\\},T,S,N,0,1\\right)', ja: '演算表 T・S・N で決めた代数（u は値の無い文字のまま使える）' },
    ],
  },
  {
    group: '代数', feature: 'algebra', label: 'x⋆y=', insert: 'x\\star y=#?', ja: '演算の定義（この行があると a ⋆ b はその値。無ければ積）。長押しで代数の演算・⊓・⊔・⊗・⊞・⊠',
    variants: [
      { label: 'x∧ₖy=', insert: 'x\\land_{K}y=#?', ja: '集合か代数 K の ∧ を、別の行で決める' },
      { label: 'a⇒ₖb=', insert: 'a\\Rightarrow_{K}b=#?', ja: '代数 K の含意を決める' },
      { label: 'x⊓y=', insert: 'x\\sqcap y=#?', ja: '⊓ を決める（⊔ も同じ）' },
      { label: 'x⊔y=', insert: 'x\\sqcup y=#?', ja: '⊔ を決める' },
      { label: 'x⊗y=', insert: 'x\\otimes y=#?', ja: '⊗ を決める（この行が無ければ、行列のクロネッカー積）' },
      { label: 'x⊞y=', insert: 'x\\boxplus y=#?', ja: '⊞ を決める（この行の無い a ⊞ b は誤り）' },
      { label: 'x⊠y=', insert: 'x\\boxtimes y=#?', ja: '⊠ を決める' },
    ],
  },
  {
    group: '構造', feature: 'algebra', label: 'G=(ℤ/nℤ,+)', insert: 'G=\\left(\\mathbb{Z}/6\\mathbb{Z},+\\right)',
    ja: '構造の行: 台と、演算・距離・関係・集合の族。法則を 1 つずつ調べて、壊れた所を図で光らせる（長押しで、掛け算・環・距離・関係・集合の族・作用・自分の演算）',
    variants: [
      { label: '(ℤ/nℤ,×)', insert: 'G=\\left(\\mathbb{Z}/6\\mathbb{Z},\\times\\right)', ja: '余りの掛け算（0 に逆元が無い）' },
      { label: '(ℤ/nℤ,+,×)', insert: 'F=\\left(\\mathbb{Z}/5\\mathbb{Z},+,\\times\\right)', ja: '和と積（環・体の法則）' },
      { label: '(D,d)', insert: 'X=\\left(\\left\\{0,1,2\\right\\},d\\right)', ja: '距離の 4 つの法則（d(a,b)=… の行が要る。名前が d なら距離と読む）' },
      { label: '(D,∣)', insert: 'P=\\left(\\left\\{1,2,3,6\\right\\},\\mid\\right)', ja: '関係の反射・対称・反対称・推移（∣・≤ のほか、a∼b⇔… の行で決めた ∼・≼、組の集まり R）' },
      { label: '(X,𝒯)', insert: 'T=\\left(\\left\\{1,2,3\\right\\},\\left\\{\\varnothing,\\left\\{1\\right\\},\\left\\{1,2\\right\\},\\left\\{1,2,3\\right\\}\\right\\}\\right)', ja: '集合の族: ∅ と全体・和集合・共通部分が入るか' },
      { label: '(G,X,·)', insert: 'A=\\left(\\mathbb{Z}/4\\mathbb{Z},\\left\\{0,1,2,3\\right\\},\\left(g,x\\right)\\mapsto\\operatorname{mod}\\left(x+g,4\\right)\\right)', ja: '作用: 1 つ目の元が、2 つ目の点を動かす（1 つ目を G=(…) の行の名前にすると、法則も調べる）' },
    ],
  },
  {
    group: '構造', feature: 'algebra', label: 'a⋆ᴳb', insert: '#?\\star_{G}#?', ja: '構造 G の演算の値。片側が集合 H なら剰余類 a⋆H（長押しで和・積・単位元・逆元・位数・冪・部分群・剰余類の全体）',
    variants: [
      { label: 'a+ᴿb', insert: '#?+_{R}#?', ja: '環 R の和' },
      { label: 'a·ᴿb', insert: '#?\\cdot_{R}#?', ja: '環 R の積' },
      { label: 'eᴳ', insert: 'e_{G}', ja: 'G の単位元' },
      { label: 'invᴳ(a)', insert: '\\operatorname{inv}_{G}\\left(#?\\right)', ja: 'a の逆元' },
      { label: 'ordᴳ(a)', insert: '\\operatorname{ord}_{G}\\left(#?\\right)', ja: 'a の位数: 何回演算すると単位元に戻るか' },
      { label: 'a^⋆ⁿ', insert: '#?^{\\star#?}', ja: 'くり返しの冪 a ⋆ a ⋆ …（左から順に。0 回は単位元、負の回数は逆元。台を付けるなら a^{⋆_G n}）' },
      { label: '⟨a⟩ᴳ', insert: '\\left\\langle #?\\right\\rangle_{G}', ja: 'a の作る部分群' },
      { label: 'G/H', insert: 'G/\\left\\{0,3\\right\\}', ja: '剰余類の全体（正規部分群かも調べる）' },
    ],
  },
  {
    group: '構造', feature: 'algebra', label: 'Bˣ(c,r)', insert: 'B_{X}\\left(#?,#?\\right)', ja: '距離の構造 X=(D,d) の、中心 c・半径 r の球（長押しで、縁も入る球・距離・矢印の写像・核）',
    variants: [
      { label: 'B̄ˣ(c,r)', insert: '\\bar{B}_{X}\\left(#?,#?\\right)', ja: '縁も入る球 d(p,c) ≤ r' },
      { label: 'dˣ(p,q)', insert: 'd_{X}\\left(#?,#?\\right)', ja: '構造 X の距離' },
      { label: 'f:G→G', insert: 'f:\\mathbb{Z}/6\\mathbb{Z}\\to\\mathbb{Z}/6\\mathbb{Z},\\ x\\mapsto 2x', ja: '構造の間の写像: 演算を保つか（準同型か）を調べる' },
      { label: 'ker f', insert: '\\ker f', ja: '写像 f の核（単位元に写る元の全体。f の行が要る）' },
      { label: 'im f', insert: '\\operatorname{im}f', ja: '写像 f の像' },
    ],
  },
  {
    ...command('束', 'hasse'),
    ja: '代数・順序 K のハッセ図（下が小さい元。⚙ で ∧・∨ への道・⇒ の候補・補元・法則の反例。長押しで、元の集まりを光らせる・順序から直に）',
    variants: [
      { label: 'hasse(K,S)', insert: '\\operatorname{hasse}\\left(#?,\\left\\{#?\\right\\}\\right)', ja: '図の上で元の集まりを光らせ、最大・最小の元を答える' },
      { label: 'hasse(D,∣)', insert: '\\operatorname{hasse}\\left(\\left\\{1,2,3,4,6,12\\right\\},\\mid\\right)', ja: '台と順序から直に（∣ は「割り切る」。≤・⊆・決めた ≼ も）' },
    ],
  },
  {
    group: '束', feature: 'order', label: 'K=(D,∣)', insert: 'K=\\left(\\left\\{1,2,3,4,6,12\\right\\},\\mid\\right)',
    ja: '順序だけで決めた代数: ∧ は最大の下界、∨ は最小の上界（束でなければ、界の無い組を答える）。長押しで部分集合の族・自分で決めた ≼',
    variants: [
      { label: '(F,⊆)', insert: 'F=\\left(\\left\\{\\varnothing,\\left\\{1\\right\\},\\left\\{2\\right\\},\\left\\{3\\right\\},\\left\\{1,2,3\\right\\}\\right\\},\\subseteq\\right)', ja: '集合を並べた台と包含（分配の法則が崩れる束の例）' },
      { label: '(D,≼)', insert: 'K=\\left(D,\\preceq\\right)', ja: '別の行で x ≼ y ⇔ … と決めた順序' },
    ],
  },
  {
    ...command('束', 'atoms'),
    variants: [{ label: '#atoms(K)', insert: '\\#\\operatorname{atoms}\\left(#?\\right)', ja: '原子の個数' }],
  },
  {
    group: '束', feature: 'order', label: 'max_K{z|…}', insert: '\\max_{K}\\left\\{z\\in #?\\mid #?\\land_{K}z\\le_{K}#?\\right\\}',
    ja: '束 K の順序で最大の元（数の大小ではない。無ければ極大の元を答える）。この形が a ⇒ b の定義（長押しで ⇒・最小）',
    variants: [
      { label: 'a⇒ₖb', insert: '#?\\Rightarrow_{K}#?', ja: '含意: a ∧ z ≤ b となる最大の z' },
      { label: 'min_K', insert: '\\min_{K}\\left\\{z\\in #?\\mid #?\\right\\}', ja: '束 K の順序で最小の元' },
    ],
  },
  {
    ...command('束', 'gen'), insert: '\\operatorname{gen}\\left(\\land,\\lor\\right)',
    ja: '演算の組から作れる 0・1 の関数の全体（▶ で 1 段ずつ。長押しで、ほかの組・個数だけ）',
    variants: [
      { label: 'gen(⇒)', insert: '\\operatorname{gen}\\left(\\Rightarrow\\right)', ja: '⇒ だけから' },
      { label: 'gen(∧,⊕)', insert: '\\operatorname{gen}\\left(\\land,\\oplus\\right)', ja: '∧ と ⊕ から' },
      { label: 'gen(¬∧)', insert: '\\operatorname{gen}\\left(\\left(x,y\\right)\\mapsto\\lnot\\left(x\\land y\\right)\\right)', ja: '否定つきの ∧ だけから（すべての関数を作れる）' },
      { label: '#gen(…)', insert: '\\#\\operatorname{gen}\\left(\\land,\\lor\\right)', ja: '作れる 2 変数の関数の個数' },
    ],
  },
  {
    group: '集合の代数', feature: 'set_algebra', label: '△', insert: '#?\\triangle #?', ja: '対称差（片方だけに入る元。ブール環の和）。長押しで定義・代数の ⊕',
    variants: [
      { label: '(A∖B)∪(B∖A)', insert: '\\left(#?\\setminus #?\\right)\\cup\\left(#?\\setminus #?\\right)', ja: '対称差の定義' },
      { label: 'x⊕ₖy', insert: '#?\\oplus_{K}#?', ja: '代数 K の環の和 (x ∧ ¬y) ∨ (¬x ∧ y)' },
    ],
  },
  {
    ...command('集合の代数', 'ideals'),
    variants: [
      { label: 'filters', insert: '\\operatorname{filters}\\left(#?\\right)', ja: 'フィルターの全体（1 が入り、∧ に閉じ、上に閉じる集まり）' },
      { label: '#ideals(K)', insert: '\\#\\operatorname{ideals}\\left(#?\\right)', ja: 'イデアルの個数' },
      {
        label: '{I⊆K∣…}', insert: '\\left\\{I\\subseteq K\\mid0_K\\in I\\land\\forall x\\in I\\,\\forall y\\in I\\left(x\\lor_Ky\\in I\\right)\\land\\forall x\\in I\\,\\forall y\\in K\\left(x\\land_Ky\\in I\\right)\\right\\}',
        ja: 'イデアルの定義の条件で、すべての部分集合から選ぶ（ideals(K) と同じ集まり）',
      },
    ],
  },
  {
    ...command('集合の代数', 'ultrafilters'),
    variants: [
      {
        label: '{F⊆K∣…}', insert: '\\left\\{F\\subseteq K\\mid1_K\\in F\\land0_K\\notin F\\land\\forall x\\in F\\,\\forall y\\in F\\left(x\\land_Ky\\in F\\right)\\land\\forall x\\in F\\,\\forall y\\in K\\left(x\\lor_Ky\\in F\\right)\\land\\forall x\\in K\\left(x\\in F\\lor\\lnot_Kx\\in F\\right)\\right\\}',
        ja: '超フィルターの定義の条件で選ぶ（ultrafilters(K) と同じ集まり）',
      },
    ],
  },
  {
    group: '集合の代数', feature: 'set_algebra', label: 'K/I', insert: 'L=#?/#?', ja: '代数 K をイデアル I で割った代数（x ⊕ y が I に入る元どうしを 1 つにまとめる）。長押しで、類・関係で割った商・直積・自由な代数',
    variants: [
      { label: '[x]ᵢ', insert: '\\left[#?\\right]_{I}', ja: 'x の類（商の代数の元）' },
      { label: 'D/∼', insert: '#?/{\\sim}', ja: '有限集合 D を、x ∼ y ⇔ … で決めた関係で割った、類の全体' },
      { label: 'x∼y⇔x⊕y∈I', insert: 'x\\sim y\\Leftrightarrow x\\oplus_Ky\\in I', ja: 'イデアル I が決める関係（この行と D/∼ で、K/I と同じ類になる）' },
      { label: 'K×L', insert: '#?\\times #?', ja: '代数の直積（成分ごとの演算）' },
      { label: 'free(x,y)', insert: 'F=\\operatorname{free}\\left(x,y\\right)', ja: '文字 x, y の自由な代数（x と y から作れる論理式の全体。同じ真理値表の式は 1 つ）' },
    ],
  },
  {
    group: '集合の代数', feature: 'set_algebra', label: 'h:K→L', insert: 'h\\colon K\\to L', ja: '代数の写像（h(x) = … の行を先に書く）。∧・∨・¬・0・1 を保つか（準同型か）を調べる。長押しで、式つきの形・表現・同型',
    variants: [
      { label: 'h:K→L, x↦…', insert: 'h\\colon K\\to L,\\ x\\mapsto #?', ja: '式も同じ行に書く形' },
      { label: 'K≅𝒫(atoms)', insert: 'K\\cong\\mathcal{P}\\left(\\operatorname{atoms}\\left(K\\right)\\right)', ja: '表現: x を「x 以下の原子の集合」に写すと、1 対 1 で演算も保たれるか' },
      { label: 'K≅L', insert: 'K\\cong L', ja: '2 つの有限のブール代数が同型か' },
    ],
  },
  {
    ...command('多値', 'luk'),
    ja: 'max(0, x+y−1)。0 と 1 の間の数の「かつ」の 1 つ（長押しで、定義の式・ほかの「かつ」・間を動かす族）',
    variants: [
      { label: 'max(0,x+y−1)', insert: 'T\\left(x,y\\right)=\\max\\left(0,x+y-1\\right)', ja: 'luk の定義の行。右辺を書き換えれば、自分の演算になる' },
      { label: 'xy', insert: 'T\\left(x,y\\right)=xy', ja: '積の「かつ」（独立な 2 つが両方起こる確率）' },
      { label: 'min(x,y)', insert: 'T\\left(x,y\\right)=\\min\\left(x,y\\right)', ja: '小さいほうを取る「かつ」' },
      { label: '族', insert: 'T\\left(x,y\\right)=\\max\\left(0,\\left(1-a\\right)\\left(x+y-1\\right)+axy\\right)', ja: 'a = 0 で max(0, x+y−1)、a = 1 で積になる「かつ」の族（a の行が要る）' },
    ],
  },
  {
    group: '多値', feature: 'fuzzy', label: 'T*', insert: 'S=T^{*}', ja: '「かつ」T の双対 1−T(1−x, 1−y)。「または」の側の演算になる（T の行が要る。長押しで値・定義の式）',
    variants: [
      { label: 'T*(a,b)', insert: 'T^{*}\\left(#?,#?\\right)', ja: '双対の値' },
      { label: '1−T(1−x,1−y)', insert: 'S\\left(x,y\\right)=1-T\\left(1-x,1-y\\right)', ja: '双対の定義の行' },
    ],
  },
  {
    group: '多値', feature: 'fuzzy', label: '⇒ₜ', insert: '#?\\Rightarrow_{T}#?', ja: '「かつ」T の含意: T(a, t) ≤ b となる最大の t（T の行が要る。長押しで定義の式・随伴の文）',
    variants: [
      { label: 'max{t∣T(x,t)≤y}', insert: 'z=\\max\\left\\{t\\in\\left[0,1\\right]\\mid T\\left(x,t\\right)\\le y\\right\\}', ja: '含意の定義の曲面' },
      { label: 'T(a,b)≤c⇔b≤a⇒c', insert: '\\forall a,b,c\\in\\left\\{0,\\frac14,\\frac12,\\frac34,1\\right\\}\\left(T\\left(a,b\\right)\\le c\\Leftrightarrow b\\le\\left(a\\Rightarrow_{T}c\\right)\\right)', ja: '随伴: 5 個の数の 125 組すべてで調べる' },
    ],
  },
  {
    group: '多値', feature: 'fuzzy', label: 'R∘S', insert: '#?\\circ_{\\max,\\min}#?', ja: '関係の合成: 真ん中 k を通る道の、小さいほうの強さの、最大値（R・S は強さの表。長押しで定義の式・ほかの演算）',
    variants: [
      { label: 'maxₖ min', insert: 'Q_{ij}=\\max_{k}\\min\\left(R_{ik},S_{kj}\\right)', ja: '合成の定義の行（R・S の行が要る）' },
      { label: '∘(max,T)', insert: '#?\\circ_{\\max,T}#?', ja: 'min の代わりに自分の演算 T を使う合成（T の行が要る）' },
      { label: '∘(max,·)', insert: '#?\\circ_{\\max,\\cdot}#?', ja: 'min の代わりに積を使う合成' },
      // 足した番号 k を開いて見る行（core/src/views/opened.rs）。番号の範囲は、表の大きさから決まる
      { label: 'Σₖ PₖQₖⱼ', insert: '\\sum_{k}P_{k}Q_{kj}', ja: '中間の点 k について和をとる（P は組、Q は行列の行が要る。k の範囲は書かなくてよい）' },
      { label: 'maxₖ PₖQₖⱼ', insert: '\\max_{k}P_{k}Q_{kj}', ja: '一番起きやすい 1 本の道（答えを決めた k は「番号ごとに開く」で）' },
      { label: 'minₖ(cₖ+dₖⱼ)', insert: '\\min_{k}\\left(c_{k}+d_{kj}\\right)', ja: '一番安い道（通れない所は ∞）' },
      { label: '⋁ₖ(Rᵢₖ∧Sₖⱼ)', insert: '\\bigvee_{k}\\left(R_{ik}\\land S_{kj}\\right)', ja: 'どこかを通って届くか（R・S は 0 と 1 の行列）' },
    ],
  },
  {
    group: '多値', feature: 'fuzzy', label: '{μ≥α}', insert: '\\left\\{x\\mid\\mu\\left(x\\right)\\ge\\alpha\\right\\}', ja: 'α 切断: 度合い μ(x) が α 以上の x の集合（μ の行と、α の行が要る）',
    variants: [
      { label: 'μ(x)=', insert: '\\mu\\left(x\\right)=\\max\\left(0,1-\\left|x\\right|\\right)', ja: '度合いの関数の例（山の形）' },
      { label: 'α=', insert: '\\alpha=0.5', ja: '切る高さのスライダー' },
    ],
  },
  {
    group: '有限の位相', feature: 'finite_topology', label: '(X,T)', insert: '\\left(X,T\\right)', ja: '有限集合 X と開集合の族 T の組。位相の 3 つの条件を反例つきで調べ、点を押して閉包・内部・境界を見る図を描く（X と T の行が要る。長押しで名前つき・族の作り方）',
    variants: [
      { label: 'S=(X,T)', insert: 'S=\\left(X,T\\right)', ja: '名前を付けた空間' },
      { label: 'T={∅,…,X}', insert: 'T=\\left\\{\\varnothing,\\left\\{#?\\right\\},X\\right\\}', ja: '開集合を並べた族' },
      { label: 'top_X(B)', insert: '\\operatorname{top}_{X}\\left(#?\\right)', ja: '部分集合を並べた族 B を含む、X の最小の位相（B を開基・準開基にして作る位相）' },
      { label: '{U∩A∣U∈T}', insert: '\\left\\{U\\cap A\\mid U\\in T\\right\\}', ja: '部分集合 A に T から決まる位相（部分空間の位相）' },
      { label: 'top_{X×Y}', insert: '\\operatorname{top}_{X\\times Y}\\left(\\left\\{U\\times V\\mid U\\in S,V\\in T\\right\\}\\right)', ja: '直積の位相（X の位相 S と Y の位相 T の開集合どうしの直積から作る）' },
    ],
  },
  {
    group: '有限の位相', feature: 'finite_topology', label: 'cl_T', insert: '\\operatorname{cl}_{T}\\left(#?\\right)', ja: '開集合の族 T の中の閉包（長押しで定義の式・内部・境界・外部・導集合・最小の開近傍・特殊化順序）',
    variants: [
      { label: '{x∣∀U…}', insert: '\\left\\{x\\in X\\mid\\forall U\\in T\\left(x\\in U\\Rightarrow U\\cap A\\ne\\varnothing\\right)\\right\\}', ja: '閉包の定義: x を含む開集合が、どれも A と交わる' },
      { label: 'int_T', insert: '\\operatorname{int}_{T}\\left(#?\\right)', ja: 'T の中の内部' },
      { label: '⋃{U∣U⊆A}', insert: '\\bigcup\\left\\{U\\in T\\mid U\\subseteq A\\right\\}', ja: '内部の定義: A に含まれるすべての開集合の和集合' },
      { label: '∂_T', insert: '\\partial_{T}\\left(#?\\right)', ja: 'T の中の境界（閉包から内部を除いたもの）' },
      { label: 'ext_T', insert: '\\operatorname{ext}_{T}\\left(#?\\right)', ja: 'T の中の外部（補集合の内部）' },
      { label: 'der_T', insert: '\\operatorname{der}_{T}\\left(#?\\right)', ja: '導集合: x を含む開集合が、どれも x のほかの A の点と交わる' },
      { label: '⋂{U∣x∈U}', insert: '\\bigcap\\left\\{U\\in T\\mid x\\in U\\right\\}', ja: '点を含むすべての開集合の共通部分である、最小の開近傍' },
      { label: 'x≤y', insert: 'x\\le y\\iff x\\in\\operatorname{cl}_{T}\\left(\\left\\{y\\right\\}\\right)', ja: '特殊化順序: x が {y} の閉包に入る組を並べる（空間の行 (X,T) が 1 つ要る）' },
    ],
  },
  {
    group: '有限の位相', feature: 'finite_topology', label: 'f:X→Y', insert: 'f:\\left(X,S\\right)\\to\\left(Y,T\\right)', ja: '写像 f が連続か（どの開集合の逆像も開集合か）・同相かを調べて、矢印の図を描く（f の行が要る。長押しで定義の式・逆像）',
    variants: [
      { label: '∀U f⁻¹(U)∈S', insert: '\\forall U\\in T\\ f^{-1}\\left(U\\right)\\in S', ja: '連続の定義: 終域のどの開集合の逆像も開集合' },
      { label: 'f⁻¹(U)', insert: 'f^{-1}\\left(#?\\right)', ja: '集合の逆像（有限集合の中の点だけ）' },
    ],
  },
  {
    group: '有限の位相', feature: 'finite_topology', label: 'Top(X)', insert: '\\operatorname{Top}\\left(X\\right)', ja: '有限集合 X の位相の全体（4 個の点まで。3 個までは一覧の図。長押しで個数・定義の式）',
    variants: [
      { label: '|Top(X)|', insert: '\\left|\\operatorname{Top}\\left(X\\right)\\right|', ja: '位相の個数' },
      { label: 'T∈Top(X)', insert: 'T\\in\\operatorname{Top}\\left(X\\right)', ja: 'T が X の位相か' },
      { label: '{T∣∅,X∈T…}', insert: '\\left\\{T\\subseteq\\mathcal{P}\\left(X\\right)\\mid\\varnothing\\in T\\land X\\in T\\land\\forall U\\in T\\,\\forall V\\in T\\left(U\\cup V\\in T\\land U\\cap V\\in T\\right)\\right\\}', ja: '位相の全体の定義の式' },
    ],
  },
  {
    group: '様相', feature: 'modal', label: '□P', insert: '\\Box_{R}#?', ja: '関係 R で移る先がすべて P に入る点の集合（移る先の無い点も入る。R・W・P の行が要る。⚙ で矢印の図。長押しで定義の式・ダランベール演算子の □）',
    variants: [
      { label: '{x∈W∣∀y…}', insert: '\\left\\{x\\in W\\mid\\forall y\\in W\\left(\\left(x,y\\right)\\in R\\Rightarrow y\\in P\\right)\\right\\}', ja: '□P の定義' },
      { label: '□P⊆P', insert: '\\forall P\\subseteq W\\left(\\Box_{R}P\\subseteq P\\right)', ja: '反射的な関係と同じことを言う式（W のすべての部分集合で調べる）' },
      { label: '□P⊆□□P', insert: '\\forall P\\subseteq W\\left(\\Box_{R}P\\subseteq\\Box_{R}\\Box_{R}P\\right)', ja: '推移的な関係と同じことを言う式' },
      { label: '□u', insert: '\\Box u\\left(x,y,t\\right)', ja: 'ダランベール演算子（波の式）。□ の後ろが集合でなく関数なら、こちらの意味' },
    ],
  },
  {
    group: '様相', feature: 'modal', label: '◇P', insert: '\\Diamond_{R}#?', ja: '関係 R で移る先のどれかが P に入る点の集合（移る先の無い点は入らない。長押しで定義の式）',
    variants: [
      { label: '{x∈W∣∃y…}', insert: '\\left\\{x\\in W\\mid\\exists y\\in W\\left(\\left(x,y\\right)\\in R\\land y\\in P\\right)\\right\\}', ja: '◇P の定義' },
      { label: 'P⊆□◇P', insert: '\\forall P\\subseteq W\\left(P\\subseteq\\Box_{R}\\Diamond_{R}P\\right)', ja: '対称的な関係と同じことを言う式' },
      { label: 'R=', insert: 'R=\\left\\{\\left(0,1\\right),\\left(1,2\\right),\\left(2,0\\right),\\left(2,3\\right)\\right\\}', ja: '矢印（組）を並べた関係の行' },
    ],
  },
  {
    group: '様相', feature: 'modal', label: 'Up(W,R)', insert: '\\operatorname{Up}\\left(W,R\\right)', ja: '上に閉じた集合の全体（R の矢印に沿って進んでも出ない集合。W・R の行が要る。長押しで代数・有限の位相の内部と閉包）',
    variants: [
      { label: '(Up,⊆)', insert: 'K=\\left(\\operatorname{Up}\\left(W,R\\right),\\subseteq\\right)', ja: '上に閉じた集合の代数（K ⊨ p ∨ ¬p は、枝分かれする点で成り立たない）' },
      { label: 'int_T', insert: '\\operatorname{int}_{T}\\left(#?\\right)', ja: '有限の位相 T（開集合を並べた行）の中の内部: 入っている開集合の和' },
      { label: 'cl_T', insert: '\\operatorname{cl}_{T}\\left(#?\\right)', ja: '有限の位相 T の中の閉包' },
    ],
  },
  {
    group: '様相', feature: 'modal', label: '𝒪(ℝ)', insert: 'K=\\left(\\mathcal{O}\\left(\\mathbb{R}\\right),\\cap,\\cup,U\\mapsto\\operatorname{int}\\left(\\mathbb{R}\\setminus U\\right),\\varnothing,\\mathbb{R}\\right)', ja: '数直線の開集合の代数。¬ₖU は「U の外の内部」で、2 回で元に戻るとは限らない（長押しで順序だけの形・定義の式）',
    variants: [
      { label: '(𝒪(ℝ),⊆)', insert: 'K=\\left(\\mathcal{O}\\left(\\mathbb{R}\\right),\\subseteq\\right)', ja: '包含の順序だけで書いた、同じ代数' },
      { label: 'int(ℝ∖U)', insert: '\\operatorname{int}\\left(\\mathbb{R}\\setminus #?\\right)', ja: '開集合の代数の ¬ の定義' },
    ],
  },
  {
    group: '様相', feature: 'modal', label: 'a∩(b+c)', insert: 'a\\cap\\left(b+c\\right)=\\left(a\\cap b\\right)+\\left(a\\cap c\\right)', ja: '平面の直線の交わりと、張る空間。両辺を 2 つの円に並べる（a・b・c の行が要る。長押しで直線の行・束・直交する空間）',
    variants: [
      { label: 'a=span{…}', insert: 'a=\\operatorname{span}\\left\\{\\left(1,1\\right)\\right\\}', ja: '0 を通る直線に名前を付ける' },
      { label: 'L=({0},a,b,c,ℝ²)', insert: 'L=\\left(\\left\\{\\left\\{0\\right\\},a,b,c,\\mathbb{R}^2\\right\\},\\cap,+,{}^\\perp,\\left\\{0\\right\\},\\mathbb{R}^2\\right)', ja: '直線を並べた束（∧ は交わり、∨ は張る空間、¬ は直交する空間）' },
      { label: 'Sub(a,b,c)', insert: 'L=\\operatorname{Sub}\\left(a,b,c\\right)', ja: '同じ束の短い書き方' },
      { label: 'a^⊥', insert: '#?^{\\perp}', ja: '直交する空間' },
    ],
  },
  command('状態', 'transitions'),
  {
    group: '状態', feature: 'transitions', label: 'x_{n+1}=…⊕…', insert: '\\left(x_{n+1},y_{n+1}\\right)=\\left(x_n\\oplus y_n,x_n\\right)', ja: '0・1 の連立の漸化式。4 つの状態の動きの図（長押しで写像の形・入力のある形）',
    variants: [
      { label: '(x,y)↦(…)', insert: '\\left(x,y\\right)\\mapsto\\left(x\\land y,x\\lor y\\right)', ja: '写像の形（名前なし）' },
      { label: '(a,b,c,d)↦(…)', insert: '\\left(a,b,c,d\\right)\\mapsto\\left(b,c,d,a\\oplus b\\right)', ja: '4 つの値を 1 つずつずらす写像（16 個の状態）' },
      { label: "Q'=T⊕Q", insert: "Q'=T\\oplus Q", ja: '次の値 Q′。決めていない文字 T は入力（矢印の字）' },
      { label: "Q'=(J∧¬Q)∨…", insert: "Q'=\\left(J\\land\\lnot Q\\right)\\lor\\left(\\lnot K\\land Q\\right)", ja: '入力が 2 つの記憶素子' },
    ],
  },
  {
    group: '波形', feature: 'waveform', label: 'h(t)=x∧¬x(t−1)', insert: 'h\\left(t\\right)=x\\left(t\\right)\\land\\lnot x\\left(t-1\\right)', ja: '0・1 の波形: 入力 x(t) と、1 だけ遅れた波形を組み合わせた式を、上下に並べた段の線で（x(t) の行が要る。長押しで入力の波形）',
    variants: [
      { label: 'x(t): 段', insert: 'x\\left(t\\right)=\\begin{cases}1&t<0\\\\0&t\\ge0\\end{cases}', ja: '時刻 0 で 1 から 0 に変わる波形' },
      { label: 'x(t): 時計', insert: 'x\\left(t\\right)=\\operatorname{mod}\\left(\\lfloor t\\rfloor,2\\right)', ja: '1 ごとに 0 と 1 をくり返す波形' },
    ],
  },
  {
    ...command('波形', 'bdd'), insert: '\\operatorname{bdd}\\left(#?;x,y,z\\right)',
    ja: '決定図: 変数を上の段から順に 0・1 で分け、同じ部分をまとめた図（空欄は 0・1 の関数、後ろは変数の順。長押しで、順を書かない形・1 段を開く定義の式）',
    variants: [
      { label: 'bdd(f)', insert: '\\operatorname{bdd}\\left(#?\\right)', ja: '変数の順は、関数の引数の順（⚙ で替えられる）' },
      { label: '(¬x∧f₀)∨(x∧f₁)', insert: '\\left(\\lnot x\\land f\\left(0,y,z\\right)\\right)\\lor\\left(x\\land f\\left(1,y,z\\right)\\right)', ja: '1 段を開く式（3 変数の f。値は f(x, y, z) と同じ）' },
    ],
  },
  {
    group: '辺と情報', feature: 'edge_bits', label: 'φ(p)⊕φ(q)', insert: 'e\\left(p,q\\right)=\\phi\\left(p\\right)\\oplus\\phi\\left(q\\right)', ja: '格子の辺の 0・1: 両端の頂点の値が違えば 1（φ(i, j) の行が要る。押すと反転。長押しで、頂点の値・直接書く形）',
    variants: [
      { label: 'φ(i,j)=', insert: '\\phi\\left(i,j\\right)=\\operatorname{mod}\\left(ij+i,2\\right)', ja: '格子の頂点 (i, j) の 0・1' },
      { label: 'e(p,q)=', insert: 'e\\left(p,q\\right)=\\operatorname{mod}\\left(p_1q_2,2\\right)', ja: '辺の値を、両端の点 p, q の成分で直接書く' },
    ],
  },
  {
    ...command('辺と情報', 'entropy'), ja: '出力の情報の量（ビット）: 入力を等しい割合で選んだときの −Σ p log₂ p（空欄は 0・1 の関数か、0・1 の組の写像。長押しで定義の和）',
    variants: [
      { label: 'p(b)=', insert: 'p\\left(b\\right)=2^{-2}\\#\\left\\{v\\in\\left\\{0,1\\right\\}^{2}\\mid f\\left(v\\right)=b\\right\\}', ja: '2 変数の f の出力が b になる割合' },
      { label: '−Σp log₂p', insert: '-\\sum_{b\\in\\left\\{0,1\\right\\}}p\\left(b\\right)\\log_{2}p\\left(b\\right)', ja: '情報の量の定義（p(b) の行が要る。割合が 0 の出力があると値なし）' },
    ],
  },
  // 縮約の順とテンソルネットワークの図
  {
    group: '縮約', feature: 'networks', label: 'network', insert: '\\operatorname{network}\\left(ABC\\right)',
    ja: '積を、頂点（テンソル）と線（番号）の図に（▶ で 1 手ずつまとめる。長押しで、番号で書いた形・環・共有の番号・鎖）',
    variants: [
      { label: 'ΣAᵢⱼBⱼₖCₖₗ', insert: '\\operatorname{network}\\left(\\sum_{j,k}A_{ij}B_{jk}C_{kl}\\right)', ja: '番号で書いた積（i と l が外に出る線）' },
      { label: '環', insert: '\\operatorname{network}\\left(\\sum_{i,j,k}A_{ij}B_{jk}C_{ki}\\right)', ja: '輪になった縮約（値は tr(ABC)）' },
      { label: '共有', insert: '\\operatorname{network}\\left(\\sum_{j}A_{ij}B_{jk}C_{jl}\\right)', ja: '3 つが共有する番号 j（1 つの点に集まる線）' },
      { label: '鎖', insert: '\\operatorname{network}\\left(\\sum_{a,b}G_{pa}H_{aqb}K_{br}\\right)', ja: '隣どうしだけがつながる鎖（番号が 3 つのテンソルの分解。p, q, r が外に出る）' },
      { label: 'A∈ℝ^(50×3)', insert: 'A\\in\\mathbb{R}^{50\\times3}', ja: '形だけの宣言（成分を決めずに、回数を数える）' },
    ],
  },
  { group: '縮約', feature: 'networks', label: 'contractionorder', insert: '\\operatorname{contractionorder}\\left(A,B,C\\right)', ja: 'まとめる順ごとの、掛け算の数・途中の成分の数の最大・同時に持つ数（▶ の図つき）' },
  // 行列式の定義式（文書 35 の DT1）
  {
    group: '置換', feature: 'permutation', label: 'Σsgn(σ)Π', insert: '\\sum_{\\sigma\\in S_3}\\operatorname{sgn}\\left(\\sigma\\right)\\prod_{i=1}^{3}A_{i,\\sigma\\left(i\\right)}',
    ja: '行列式の定義式: すべての置換 σ にわたる和（3 次の行列 A の行が要る。▶ で項が 1 つずつ進む。長押しで、ε の和・余因子展開・符号の無い和）',
    variants: [
      { label: 'Σεₘₙₖ', insert: '\\sum_{i,j,k}\\varepsilon_{ijk}a_{1i}a_{2j}a_{3k}', ja: 'ε の 3 重の和（3 次の行列 A の行が要る）' },
      { label: 'Σ±aM', insert: '\\sum_{j=1}^{3}\\left(-1\\right)^{1+j}a_{1j}M_{1j}', ja: '1 行目での余因子展開（M_{1j} は、1 行目と j 列目を除いた小行列式）' },
      { label: 'A_îĵ', insert: 'A_{\\hat{1}\\hat{2}}', ja: '1 行目と 2 列目を除いた小行列' },
      { label: 'perm', insert: '\\operatorname{perm}\\left(#?\\right)', ja: 'パーマネント: 行列式の定義式から符号を外した和' },
    ],
  },
  {
    group: '置換', feature: 'permutation', label: 'σ=(1 2 3)', insert: '\\sigma=\\left(1\\ 2\\ 3\\right)', ja: '巡回置換 1 → 2 → 3 → 1（矢印の図。長押しで、2 行の書き方・積・逆・符号）',
    variants: [
      { label: 'σ=(1 2 3;2 1 3)', insert: '\\sigma=\\begin{pmatrix}1&2&3\\\\2&1&3\\end{pmatrix}', ja: '2 行の書き方（上の番号を下の番号へ移す）' },
      { label: 'σ∘τ', insert: '\\sigma\\circ\\tau', ja: '積: 先に τ、次に σ（σ と τ の行が要る）' },
      { label: '(1 2)(2 3)', insert: '\\left(1\\ 2\\right)\\left(2\\ 3\\right)', ja: '名前を付けない巡回の積（右から順に動かす。番号の間は空白）' },
      { label: 'σ⁻¹', insert: '\\sigma^{-1}', ja: '逆の置換' },
      { label: 'sgn(σ)', insert: '\\operatorname{sgn}\\left(\\sigma\\right)', ja: '符号: 転倒の数が偶数なら 1、奇数なら −1' },
    ],
  },
  {
    group: '置換', feature: 'permutation', label: 'S₃', insert: 'S_3', ja: '対称群: 1, 2, 3 の置換の全体（長押しで、個数・偶置換の集まり・すべての置換についての文）',
    variants: [
      { label: '#S₄', insert: '\\#S_4', ja: '置換の個数 4! = 24' },
      { label: '{σ∈S₄∣…}', insert: '\\left\\{\\sigma\\in S_4\\mid\\operatorname{sgn}\\left(\\sigma\\right)=1\\right\\}', ja: '偶置換の集まり' },
      { label: '∀σ,τ∈S₃', insert: '\\forall\\sigma,\\tau\\in S_3,\\ \\operatorname{sgn}\\left(\\sigma\\circ\\tau\\right)=\\operatorname{sgn}\\left(\\sigma\\right)\\operatorname{sgn}\\left(\\tau\\right)', ja: '積の符号は、符号の積（36 組すべてで確かめる）' },
    ],
  },
  {
    group: '置換', feature: 'permutation', label: '(aᵢⱼ)', insert: 'H_{ij}=\\frac{1}{i+j-1},\\ 1\\le i,j\\le3', ja: '成分の式で決めた行列（大きさはスライダー n でもよい。長押しで、括弧の書き方・大きさを決めない行列とその行列式・長方形・文字のべき・行列を引数に取る関数）',
    variants: [
      { label: '(xᵢʲ⁻¹)', insert: 'V=\\left(i^{j-1}\\right)_{1\\le i,j\\le4}', ja: '括弧の右下に番号の範囲を書く形' },
      { label: '[·]ᵢ,ⱼ₌₁ⁿ', insert: '\\left[\\min\\left(i,j\\right)\\right]_{i,j=1}^{3}', ja: '角括弧と、番号の下の端・上の端' },
      { label: 'Kₙ=(·)ₙ', insert: 'K_n=\\left(\\max\\left(i,j\\right)\\right)_{i,j=1}^{n}', ja: '大きさ n を決めない行列（K_5・det K_n・K_n⁻¹ のように使う）' },
      { label: 'det Kₙ', insert: '\\det K_n', ja: 'n が文字のままの行列式（K_n = … の行が要る。rank K_n・tr K_n も）' },
      { label: 'Bₘ,ₙ', insert: 'B_{m,n}=\\left(i+j\\right)_{1\\le i\\le m,1\\le j\\le n}', ja: '長方形の行列族（行 m・列 n。階数・転置・積）' },
      { label: 'Kₙᵐ', insert: 'K_n^{m}', ja: '行列族の、文字 m のべき（K_n = … の行が要る）' },
      { label: 'D(M)=', insert: 'D\\left(M\\right)=M_{11}M_{22}-M_{12}M_{21}', ja: '行列を引数に取る関数（D(A) のように使う）' },
    ],
  },
  // 環・体・加群（文書 42 の ST8）
  {
    group: '環と体', feature: 'rings', label: '𝔽ₚ', insert: '\\mathbb{F}_{#?}', ja: '素数 p で割った余りの体（{x∈𝔽₅ ∣ x²=4} のように、集合や ∀・∃ の範囲に。長押しで、2 つの組・単元・多項式の剰余・既約か・根の集合）',
    variants: [
      { label: '𝔽ₚ²', insert: '\\mathbb{F}_{#?}^{2}', ja: '2 つの組の全体（曲線の点の集合の範囲に）' },
      { label: '𝔽ₚˣ', insert: '\\mathbb{F}_{#?}^{\\times}', ja: '掛けて 1 になる相手のある元（0 でない元の全体）' },
      { label: '𝔽ₚ[t]/(f)', insert: '\\mathbb{F}_{#?}\\left[t\\right]/\\left(#?\\right)', ja: '多項式を f で割った余りの環（f が既約なら体。K = … と名前を付けられる）' },
      { label: '[t]', insert: '\\left[t\\right]', ja: 't の類（a = [t] と置くと、a² や a⁻¹ が計算できる。K = 𝔽₂[t]/(t²+t+1) などの行が要る）' },
      { label: '既約', insert: '#?\\text{ は }\\mathbb{F}_{#?}\\left[t\\right]\\text{ で既約}', ja: 't の多項式が、次数の低い多項式の積に分けられないか（分けられれば因数も出る）' },
      { label: 'V_K(f)', insert: 'V_{#?}\\left(#?\\right)', ja: '体 K の中の、f = 0 の解の集合（K は ℚ・ℝ・ℂ・𝔽₅ など。体を変えると解が変わる）' },
      { label: 'は体', insert: '#?\\text{ は体}', ja: '0 でないすべての元に逆元があるか（「は整域」も。無ければ、その元を示す）' },
    ],
  },
  {
    group: '環と体', feature: 'rings', label: '(a) in R', insert: '\\left(#?\\right)\\text{ in }R', ja: '環 R のイデアル (a)（R = ℤ/12ℤ などの行が要る。(a, b) も。長押しで、イデアルか・すべてのイデアル・素と極大・根基・割った環）',
    variants: [
      { label: 'I⊴R', insert: 'I\\trianglelefteq R', ja: '部分集合 I が R のイデアルか（和と、R の元を掛けることで外へ出ないか）' },
      { label: '{I∣I⊴R}', insert: '\\left\\{I\\mid I\\trianglelefteq R\\right\\}', ja: 'すべてのイデアルと、包含関係の図' },
      { label: 'Spec R', insert: '\\operatorname{Spec}\\left(R\\right)', ja: '素イデアルの全体' },
      { label: 'Max R', insert: '\\operatorname{Max}\\left(R\\right)', ja: '極大イデアルの全体' },
      { label: 'は素イデアル', insert: 'I\\text{ は }R\\text{ の素イデアル}', ja: '積が入るなら、どちらかが入っているか（「極大イデアル」も）' },
      { label: '√I', insert: '\\sqrt{I}', ja: '根基: 何乗かすると I に入る元の全体（I はイデアルの行）' },
      { label: 'R/I', insert: 'R/I', ja: 'イデアルで割った環（足し算と掛け算の表の図）' },
    ],
  },
  {
    group: '環と体', feature: 'rings', label: 'M[n]', insert: 'M\\left[#?\\right]', ja: 'n 倍すると 0 になる元の全体（M = ℤ/12ℤ などの行が要る。長押しで、n 倍の全体・行列の像で割った群）',
    variants: [
      { label: 'nM', insert: '#?M', ja: 'n 倍の全体 {nm ∣ m∈M}' },
      { label: '自由か', insert: 'M\\text{ は自由加群}', ja: '基底を持つか（持たないときは、ねじれている元を示す）' },
      { label: 'ℤ²/Aℤ²', insert: '\\mathbb{Z}^{2}/A\\mathbb{Z}^{2}', ja: '整数の行列 A の像で割った群と、基本の領域の図（A の行が要る）' },
      { label: '|ℤ²/Aℤ²|', insert: '\\left|\\mathbb{Z}^{2}/A\\mathbb{Z}^{2}\\right|', ja: '類の個数（|det A| と同じ。det A = 0 なら無限個）' },
    ],
  },
  {
    group: '環と体', feature: 'rings', label: 'ℚ(√d)', insert: '\\mathbb{Q}\\left(\\sqrt{#?}\\right)', ja: 'a + b√d（a, b は有理数）の全体。元の計算は、式の後ろに in K を付ける（長押しで、in K・ノルム・トレース・共役）',
    variants: [
      { label: 'in K', insert: '#@\\text{ in }K', ja: '体 K の中で計算し、a + b√d の形で答える（K = ℚ(√2) などの行が要る）' },
      { label: 'N', insert: 'N_{K/\\mathbb{Q}}\\left(#?\\right)', ja: 'ノルム: 元と共役の積' },
      { label: 'Tr', insert: '\\operatorname{Tr}_{K/\\mathbb{Q}}\\left(#?\\right)', ja: 'トレース: 元と共役の和' },
      { label: '共役', insert: '\\overline{#?}\\text{ in }K', ja: '√d の符号を変えた元' },
    ],
  },
  {
    ...command('添字の共有', 'share'), insert: '\\operatorname{share}\\left(\\left\\{#?,#?,#?\\right\\},2\\right)', ja: '点 P=(0,0) などが d 個の値の添字を共有するテンソルと、線の長さ w（長押しで、D_I(d) の書き方・Δ・w・積和の形・3 点目の増え）',
    variants: [
      { label: 'D_I(d)', insert: 'D_{\\left\\{#?,#?,#?\\right\\}}\\left(2\\right)', ja: '同じもの。⊗ でつなぐと、独立な添字の積' },
      { label: 'Δ(I)', insert: '\\Delta\\left(\\left\\{#?,#?,#?\\right\\}\\right)', ja: '点の凸包の周の半分（2 点なら距離）' },
      { label: 'w(Y)', insert: 'w\\left(Y\\right)', ja: 'Δ·log₂ d の和（Y = D_{…}(2)⊗… の行と一緒に）' },
      { label: 'Σa·b·c', insert: '\\operatorname{share}\\left(\\sum_{i,j,k}a_{ij}b_{jk}c_{ki},\\left(#?,#?,#?\\right),2\\right)', ja: '積和の形: 因子を順に点へ置き、同じ添字を使う点を結ぶ' },
      { label: 'detour', insert: '\\operatorname{detour}\\left(#?,#?,#?\\right)', ja: '3 点目にも配るときの長さの増えと、増えが等しい楕円' },
    ],
  },
  {
    ...command('添字の共有', 'cuts'), ja: '2 つに分ける切り方ごとの階数（長押しで、2 つを並べる・e_j の和・2 つの誤差の分解）',
    variants: [
      { label: 'cuts(Y,U)', insert: '\\operatorname{cuts}\\left(Y,U\\right)', ja: '2 つのテンソルの階数を並べて比べる' },
      { label: 'U=Σe⊗e⊗e', insert: 'U=\\sum_{j=2}^{d}\\left(e_1\\otimes e_j\\otimes e_j+e_j\\otimes e_1\\otimes e_j+e_j\\otimes e_j\\otimes e_1\\right)', ja: '線 3 組の和（標準の基底 e_j で書いたテンソル。d の行と一緒に）' },
      { label: 'Y^{⊗n}=Z+G+L', insert: 'Y^{\\otimes n}=Z_n+G_n+L_n', ja: '2 で割り切れる誤差 G_n と、小さい誤差 L_n に分けた式の確かめ（Y・Z_n・G_n・L_n の行と一緒に）' },
      { label: 'twoerrors', insert: '\\operatorname{twoerrors}\\left(Y^{\\otimes n},#?,#?,#?\\right)', ja: '同じ確かめを、3 つの部分を直接書いて' },
    ],
  },
  {
    ...command('添字の共有', 'places'), insert: '\\operatorname{places}\\left(\\frac{#?}{#?}\\right)', ja: '有理数の、通常の絶対値と p 進絶対値の棒グラフ（長押しで、積公式）',
    variants: [
      { label: '|x|∏|x|ₚ=1', insert: '\\left|\\frac{45}{28}\\right|_{\\infty}\\prod_{p}\\left|\\frac{45}{28}\\right|_{p}=1', ja: '積公式: すべての絶対値の積は 1（0 でない有理数）' },
    ],
  },
  {
    ...command('添字の共有', 'embeddings'), insert: '\\operatorname{embeddings}\\left(\\left(1+\\sqrt{2}\\right)^{#?}\\right)', ja: '√2 ↦ ±√2 などの、埋め込みごとの値と、和（トレース）・積（ノルム）。長押しで、いつも整数か',
    variants: [
      { label: '∀n Tr∈ℤ', insert: '\\forall n\\in\\mathbb{N}\\ \\operatorname{Tr}_{\\mathbb{Q}\\left(\\sqrt{2}\\right)/\\mathbb{Q}}\\left(\\left(1+\\sqrt{2}\\right)^{n}\\right)\\in\\mathbb{Z}', ja: 'n 乗のトレースが、どの n でも整数か' },
    ],
  },
]

/**
 * 中身の入った機能（キーを出す機能）。まだの機能のキーは、押すと「準備中です」の誤りになるので出さない。
 * **機能が入ったら、その行の // を外す**（VIEW_KEYS のその機能のキーが、下の頁に出る）
 */
export const READY_FEATURES: readonly ViewFeature[] = [
  'amoebas',
  'histories',
  'random',
  'data',
  'evolve',
  'steps',
  'table',
  'act',
  'states',
  'signal',
  'frame',
  'cells',
  'family',
  'grid',
  'partition',
  'choice',
  'riemann',
  'darboux',
  'netlimit',
  'measure',
  'numbers',
  'quotient',
  'subspaces',
  'elimination',
  'conditions',
  'decompose',
  'chain',
  'canonical',
  'symmetry',
  'set_of_sets',
  'permutation',
  'networks',
  'expansion',
  'rings',
  'shared_index',
  // ブール代数とその拡張（文書 32 の組 1）。機能が入ったら、自分の行の // だけを外す
  'algebra',
  'cube',
  'walsh',
  'set_algebra',
  'transitions',
  'waveform',
  'edge_bits',
  'fuzzy',
  'order',
  'modal',
  'finite_topology',
  'tensor_uses',
]

/**
 * 数式キーボードに足す分野の頁（まとまりの並び。calcKeys.ts の viewPages が 1 頁 3 段までに並べる）。
 * 置く所は「f(x)」のタブで、`tab: 'matrix'` は「行列」、`'calc'` は「∑∫∈」のタブ
 */
export const VIEW_KEY_PAGES: readonly { title: string; groups: readonly string[]; tab?: 'matrix' | 'calc' }[] = [
  { title: '乱数', groups: ['乱数'] },
  { title: 'データ・複素曲線', groups: ['データ', '複素曲線'] },
  { title: '発展・構造・様相', groups: ['時間発展', '反復', '作用', '標構', '信号', '構造', '様相'] },
  { title: '表・系・多値・有限の位相', groups: ['表', '系', '多値', '有限の位相'] },
  { title: '図と分解', groups: ['行列'], tab: 'matrix' },
  { title: '置換と成分・縮約', groups: ['置換', 'テンソル', '展開', '縮約'], tab: 'matrix' },
  { title: '空間と写像', groups: ['空間'], tab: 'matrix' },
  { title: '分割とリーマン和', groups: ['分割と測度'], tab: 'calc' },
  { title: '測度', groups: ['測度'], tab: 'calc' },
  { title: '商・数の集合', groups: ['商', '数の集合'] },
  { title: '環・体・加群', groups: ['環と体'], tab: 'calc' },
  { title: '添字の共有と素数の大きさ', groups: ['添字の共有'], tab: 'matrix' },
  // ブール代数とその拡張（文書 32）
  { title: 'ブール関数', groups: ['ブール関数', 'スペクトル', '状態', '波形', '辺と情報'] },
  { title: '束と代数', groups: ['代数', '束'] },
  { title: '集合の世界・集合の代数', groups: ['集合だけの世界', '集合の極限', '集合の代数'] },
]

/** 打った字を立体の名前に変える命令（4 文字以上で、中身の入った機能のもの。autoNames.ts の OPERATOR_FUNCTIONS） */
export const TYPED_VIEW_NAMES: readonly string[] = VIEW_NAMES.filter((v) => v.name.length >= 4 && READY_FEATURES.includes(v.feature)).map((v) => v.name)

/** 計算エンジンの名前の書き方にそろえる（core/src/views/mod.rs の `unwritten`）: `X_1` → `X1`、`X_(k)` → `X`、`{alpha}` → `alpha`（theta・phi などは波括弧なしで届く） */
function plainName(text: string): string {
  const m = /^(?:([A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi)|\{(\w+)\})(?:_(?:(\d+)|\(.*\)))?$/.exec(text.trim())
  return m ? (m[1] ?? m[2]) + (m[3] ?? '') : text.trim()
}

/** 代数の組 `(⦃0,1⦄,∧,∨,¬,0,1;⦃1⦄)`（1 つ目が集合、2 つ目が演算 1 つだけ。core/src/algebra/read.rs の `algebra`）か */
function isAlgebraText(text: string): boolean {
  const parts = ['']
  let depth = 0
  for (const c of text) {
    if ('([⦃⟦'.includes(c) && depth++ === 0) continue
    if (')]⦄⟧'.includes(c) && --depth === 0) {
      parts.push('')
      continue
    }
    // 括弧 1 つの組の外に、字があれば組でない
    if (depth === 0) return false
    if (depth === 1 && (c === ',' || c === ';')) parts.push('')
    else parts[parts.length - 1] += c
  }
  const [set, op, more] = parts.map((p) => p.trim())
  // 台と順序だけの組 (D,≼)・(F,⊆)
  if (parts.filter((p) => p.trim() !== '').length === 2 && /^(?:[⦃(]|\{(?:cal_O|scr_O|cal_P|Up)\}|[A-Z](?:_\d+)?$)/.test(set) && /^(?:<=|>=|[≼≽∣⊆⊇⊂⊃])$/.test(op)) return true
  // 構造（文書 31 の LF6）: 距離 (D,d)・関係 (D,∼)・集合の族 (X,⦃…⦄)・作用 (G,X,(g,x)↦…)
  if (parts.length > 2 && /^(?:[⦃[(ℝℤℕℚ]|[A-Z](?:_\d+)?$)/.test(set) && (/^(?:[-×∼≼≽≺≻≈≡∣<>=⊂⊆]|<=|>=|(?:d|\{?rho\}?|\{delta\})(?:_\d+)?|⦃.*|\{cal_P\}.*)$/s.test(op) || (more ?? '').includes('↦'))) return true
  // 小文字の名前の演算 (⦃0,1,2⦄,v)（文書 32 の BA12）
  if (parts.length > 2 && /^[⦃ℤ]/.test(set) && /^[a-z](?:_[0-9]+)?$/.test(op)) return true
  return parts.length > 2 && /^(?:[⦃[(ℝℤℕℚ]|\{(?:cal_O|scr_O|cal_P|Up)\}|[A-Z](?:_\d+)?$)/.test(set) && /^(?:[∧∨∩∪△⊓⊔⋆⊗⊞⊠+*]|\{?(?:min|max|gcd|lcm|luk)\}?|[A-Z](?:_\d+)?|.*↦.*)$/s.test(op)
}

/**
 * 乱数の分布を決める行 f_{X,Y}(x,y)=x+y（0≤x,y≤1）・p_X(k)=k/10（k=1,2,3,4）・P(X=k)=… か（core/src/views/random/given/reading.rs の read）。
 * 右辺が引数を使わず範囲も無い f_{X,Y}(x,y)=1 は等高線
 */
export function isLawRow(source: string | null): boolean {
  const name = '[A-Z](?:_\\d+)?'
  const letter = '[a-z](?:_\\d+)?'
  const head = new RegExp(`^\\s*(?:[fpF]_\\((${name}(?:,${name})*|[A-Z]{2,})\\)\\s*\\((${letter}(?:,${letter})*)\\)|@prob\\(@cases\\(1,([^;]*);0\\)\\))\\s*=(.+)$`, 's').exec(source ?? '')
  if (!head) return false
  let names = head[1]?.split(',') ?? []
  let letters = head[2]?.split(',') ?? []
  if (head[3] !== undefined) {
    const pairs = head[3].split('∧').map((t) => new RegExp(`^\\(?(${name})=(${letter})\\)?$`).exec(t.replace(/\s+/g, '')))
    if (pairs.some((p) => p === null)) return false
    names = pairs.map((p) => p![1])
    letters = pairs.map((p) => p![2])
  }
  if (names.length === 1 && letters.length > 1) names = [...names[0]]
  if (names.length !== letters.length) return false
  if (!names.every((n, k) => n.toLowerCase() === letters[k]) && !names.every((n) => /^[XYZW]/.test(n))) return false
  const right = head[4].replace(/@\w+|\{\w+\}|(?:sqrt|ln|sin|cos|abs|exp|pi)\b/g, '')
  return right.includes(',') || letters.some((l) => right.includes(l))
}

/** 分布の書き方（core/src/views/random/laws.rs の TABLE と同じ名前。χ² は `{chi} ^(2)(5)`・`{chi}_5^(2)`、t と F は添字も） */
const DISTRIBUTION =
  /^(?:\{?(?:N|U|B|Exp|Bin|Poisson|Poi|Pois|Po|Beta|Gamma|Ber|Bernoulli|Bern|Geom|Geo|Ge|Geometric|NB|NegBin|NegativeBinomial|HG|Hyp|HGeom|Hypergeom|Hypergeometric|t|F|Cauchy|LogNormal|Lognormal|LN|Weibull)\}?\s*\(.*\)|\{?(?:Cauchy|LogNormal|Lognormal|LN)\}?|\{?(?:t|F)_(?:\w+\}?|\(.*\))|\{chi.*\^\(2\)(?:\(.*\))?|U?⦃.*⦄)$/

const CHAIN_TERM = String.raw`(?:\d+\s*\*?\s*)?(?:[A-Za-z]|\{\w+\}|theta|phi|rho|sigma|tau|mu|nu|psi)(?:_\d+)?(?!\w)`
/** 名前の整数倍の和と差だけの式（2 項以上） */
const CHAIN = new RegExp(String.raw`^[+-]?\s*${CHAIN_TERM}(?:\s*[+-]\s*${CHAIN_TERM})+\s*$`)

/**
 * 計算エンジンの文から、機能が引き受ける行（core/src/views/mod.rs の CLAIMS）の代表の名前。今までの定義の形（f(x) = …・a_n = …・S = {…}）は
 * App.svelte の sourceDefinitionName が先に見る。
 *
 * 計算の答え（`defName`）が届けばそちらを使うので、ここは**計算の前と、隠したまま開いた行**のため。形だけで分かるものだけを書く。
 * 分からない行は null（`Y = X² + 1`・`q′ = p` など。前に一度計算していれば、保存した名前を使う）。違う名前を返すと、使う行が計算し直されない
 */
export function viewDefinitionName(source: string): string | null {
  const text = source.trim()
  // 添字の共有の積 Y=D_{P,Q}(2)⊗…・e_j で書いた和 U=Σ e_j⊗e_j・番号つきの冪の式 Z_n=Y^{⊗n}−…（core/src/views/shared_index.rs）
  const shared = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=(?=.*(?:\{share\}|@ddir\(\((?:[A-Z]|\()|D_\((?:[A-Z]\)|⦃)|@sum\(.*e_\(.*⊗))[^=<>≤≥∈]*$/.exec(text)
  if (shared && !/^[xyzwr]$/.test(shared[1])) return plainName(shared[1]) + (shared[2] ?? '')
  const member = /^([A-Za-z]|\{\w+\})_\([a-z]\)\s*=(?=.*\^\(⊗)[^=<>≤≥∈]*$/.exec(text)
  if (member) return plainName(member[1])
  // 番号 2 つの関数 ψ_{j,k}(x)=…・B_i^n(t)=… と、1 つずつ書いた点 P_{0,1}=…（core/src/textbook/two_indices.rs。f_{X,Y}(x,y) は同時密度）
  const twice = /^([A-Za-z]|\{\w+\})_(?:\(-?\d+,-?\d+\)|\((?![A-Z]\w*,[A-Z])[^(),]+,[^(),]+\)\([^()]*\)|(?:\d+|\([^(),]+\))\^\([^(),]+\)\([^()]*\))\s*=(?!=)/.exec(text)
  if (twice) return plainName(twice[1])
  // テンソル T=u⊗v⊗w・T=v^(⊗3)・C={einsum}(…)・S={Sym}(T) と、断面 T_(::1)=A（core/src/tensors.rs）。
  // 計算する前から名前が分からないと、下の行 T_{ijk}=u_iv_jw_k の方が T を決めた行になる
  const tensor = tensorName(text)
  if (tensor !== null) return tensor
  // 乱数の分布を決める行は、名前で 1 つに絞らず全部をほかの行へ渡す（views/quotientRows.ts の isCompanionRow。食い違いを言うため）
  if (isLawRow(text)) return null
  // 終わりの無い共通部分・合併に付けた名前 K=⋂C_n（文書 42 の ST9。core/src/textbook/unbounded.rs）。隠した行も、使う行へ渡す
  const endless = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*@big(?:cup|cap)\(/.exec(text)
  if (endless) return plainName(endless[1]) + (endless[2] ?? '')
  // 多項式の環の元 f,g∈𝔽₃[X]（core/src/derivatives/formal.rs）
  const polynomials = declaredPolynomials(text)
  if (polynomials.length > 0) return polynomials[0]
  // 斉次座標の点 p=[1:3i:2]（core/src/generic/projective.rs）
  const point = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*\[[^[\]=,;]*:[^[\]=,;]*\]$/.exec(text)
  if (point) return plainName(point[1]) + (point[2] ?? '')
  // 番号の座標の宣言 x∈ℝ^(n)・(x_1,…,x_n)∈ℝ^(n)（core/src/numbered.rs）
  if (/^(?:x|\(x_1,[^=∈]*\))∈(?:ℝ\^\(?\w+\)?|\[-∞,∞\](?:×\[-∞,∞\])+)$/.test(text.replace(/\s+/g, ''))) return 'x'
  // 番号の座標をまとめて切る行 x_4=…=x_100=a（core/src/numbered.rs の Tie）
  const tied = /^x_(\d+)=(?:x_\d+=)*…=x_\d+=[^=<>≤≥,…]+$/.exec(text.replace(/\s+/g, ''))
  if (tied) return `x_tied${tied[1]}`
  // 空間と写像（文書 37 の LN5。core/src/space.rs）
  const space = spaceDefinition(text)
  if (space) return space
  // 有限の群（文書 42 の ST5。core/src/groups.rs）
  const grouped = groupDefinition(text)
  if (grouped) return grouped
  // 商の間の写像（core/src/views/quotient/sheet.rs）
  const between = quotientDefinition(text)
  if (between) return between
  // 自分で決めた演算（文書 43。core/src/operations.rs）
  const declared = operationDefinition(text)
  if (declared) return declared
  // 数列・多項式の作用素（文書 37 の LN7。core/src/views/operators.rs）
  const operator = operatorDefinition(text)
  if (operator) return operator
  // 行列の分解 (Q,R)=qr(A)（文書 37 の LN6。代表は初めの名前。core/src/views/decompose/notation.rs の parts）
  const parts = /^\(\s*([A-Za-z]|\{\w+\})(?:_(\d+))?\s*,[^()=]*\)\s*=\s*\{(?:qr|svd|polar)\}\s*\(/.exec(text)
  if (parts) return plainName(parts[1]) + (parts[2] ?? '')
  // 乱数の宣言 X ∼ N(0,1)・X_k ∼ …・X, Y ∼ …（代表は初めの名前）
  const [left, right, ...more] = text.split('∼')
  // まとめて決めた正規分布の組 (X, Y) ∼ N(μ, Σ)（core/src/views/random/vector.rs。代表は初めの名前）
  if (right !== undefined && more.length === 0 && /^\{?(?:N|cal_N|MVN|BVN|Normal)\}?(?:_\w|_\(\w+\))?\s*\(.+\)$/s.test(right.trim())) {
    const group = /^(?:\((.+)\)|⟦(.+)⟧)\s*(?:\^\((?:T|⊤)\))?$/s.exec(left.trim())
    const parts = (group?.[1] ?? group?.[2] ?? '').split(/[,;]/).map((s) => s.trim())
    if (parts.length > 1 && parts.every((n) => /^(?:[A-Z]|\{[A-Z]\w*\})(?:_\d+)?$/.test(n))) return plainName(parts[0].split('_')[0]) + (parts[0].split('_')[1] ?? '')
  }
  if (right !== undefined && more.length === 0 && DISTRIBUTION.test(right.trim())) {
    // 括弧の中のカンマ（X_(i,j)）では分けない
    const names = left.split(/,(?![^()]*\))/).map((s) => s.trim())
    return names.every((n) => /^(?:[A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi|\{\w+\})(?:_(?:\d+|\([^()]*\)))?$/.test(n)) ? plainName(names[0]) : null
  }
  // ブラウン運動の宣言 W_t ∼ Brown・W, B ∼ Brown（文書 41 の CG5。core/src/views/sde.rs の wieners）
  if (right !== undefined && more.length === 0 && /^\{?(?:Brown|Brownian|Wiener|BM)\}?$/.test(right.trim())) {
    const first = left.split(',')[0].trim().replace(/_\(t\)$/, '')
    return /^(?:[A-Za-z]|\{\w+\})(?:_\d+)?$/.test(first) ? plainName(first) : null
  }
  // 相関のある 2 つ (W_t, B_t) ∼ Brown(ρ)（文書 41 の CG9。core/src/views/stochastic/correlated.rs）
  const correlated = right !== undefined && more.length === 0 && /^\{?(?:Brown|Brownian|Wiener|BM)\}?\s*\(.+\)$/s.test(right.trim()) && /^\(\s*([A-Za-z]|\{\w+\})(?:_\(t\))?\s*,\s*(?:[A-Za-z]|\{\w+\})(?:_\(t\))?\s*\)$/.exec(left.trim())
  if (correlated) return plainName(correlated[1])
  // ポアソン過程 N ∼ PP(λ)（core/src/views/arrivals.rs）
  if (right !== undefined && more.length === 0 && /^\{(?:PP|PoissonProcess)\}\s*\(.*\)$/.test(right.trim())) {
    const first = left.split(',')[0].trim().replace(/_\(t\)$/, '')
    return /^(?:[A-Za-z]|\{\w+\})(?:_\d+)?$/.test(first) ? plainName(first) : null
  }
  // 確率微分方程式 dX_t = a dt + b dW_t（core/src/views/sde.rs）の代表は X
  // 時刻を省いた dX=-2X dt+0.3dW・関数の形 dX(t)=…（core/src/views/stochastic/untimed.rs）も
  const flow = /^d\s*([A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi|\{\w+\})_\(t\)\s*=.*d/.exec(text) ?? /^d\s*([A-Z])\s*(?:\(t\)\s*)?=[^=]*(?<![A-Za-z])d\s*(?:W(?:_\w+|_\(\w+\)|\(t\))?|t)(?![A-Za-z(])/.exec(text)
  if (flow) return plainName(flow[1])
  // 代数（文書 32 の BA2。core/src/algebra.rs の declare）: 演算の行 x∧_(D)y=…・¬_(D)x=…は D∧・D¬、組の行 K=(…)・演算表の行は K
  const operands = '(?:[A-Za-z]\\w*|\\([A-Za-z]\\w*(?:,[A-Za-z]\\w*)*\\))'
  const operation = new RegExp(`^(?:${operands})?\\s*([∧∨¬⇒])(?:_\\((\\w+)\\))?\\s*${operands}\\s*=`).exec(text)
  if (operation && operation[2] !== undefined) return (operation[2] ?? '').replace('_', '') + operation[1]
  const algebra = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*(.+)$/s.exec(text)
  if (algebra && (algebra[3].startsWith('@optable(') || isAlgebraText(algebra[3]))) return plainName(algebra[1]) + (algebra[2] ?? '')
  // 有限の位相（文書 42 の ST6。core/src/views/finite_topology.rs）: 空間 S=(X,{cal_T})・作った位相 T={top_X} (B)・位相の全部 Z={Top} (X)・閉包 B=@relcl(T) (A)
  if (algebra && /^(?:\(\s*(?:[A-Z](?:_\d+)?|\{\w+\}|⦃.*⦄)\s*,\s*(?:\{(?:cal|scr|frak)_[A-Z]\}|\{[A-Z]_\w+\}|tau|\{top[_}].*)\s*\)$|\{top[_}]|\{Top\}|\{der_|@rel(?:cl|int|bd|ext)\()/.test(algebra[3])) return plainName(algebra[1]) + (algebra[2] ?? '')
  // 様相 Q=□_(R)P・上に閉じた集合 T={Up}(R)・平面の直線 a=@span(…)・束 L={Sub}(a,b,c)（文書 32 の BA10。core/src/views/modal.rs）
  if (algebra && /^(?:[◇□]|\{Up\}|\{Sub\}|@span)/.test(algebra[3])) return plainName(algebra[1]) + (algebra[2] ?? '')
  // 分解の行 A=LU・PA=LU・A=LDL^(T)・A=CR・(P,L,U)={plu}(A)（core/src/views/elimination/claims.rs。代表は 1 つ目の部品）
  const letter = '[A-Za-z](?:_\\d+)?'
  const split = new RegExp(`^(?:(${letter})\\s*)?${letter}\\s*=\\s*(?:(L(?:_\\d+)?)\\s*(?:U(?:_\\d+)?|D(?:_\\d+)?\\s*\\2\\s*\\^\\(?T\\)?)|(C(?:_\\d+)?)\\s*R(?:_\\d+)?)$`).exec(text)
  if (split && (split[1] === undefined || /U/.test(text))) return plainName(split[1] ?? split[2] ?? split[3])
  const named = /^\(\s*([A-Za-z](?:_\d+)?)\s*(?:,[^()=]*)\)\s*=\s*\{(?:plu|lu|ldl|cr)\}\s*\(.*\)$/.exec(text)
  if (named) return plainName(named[1])
  // 微分形式 ω=x dy-y dx・σ=x dy∧dz・η=dω（文書 36 の RG2。core/src/forms.rs の definition）
  const form = /^([A-Za-z]|sigma|tau|mu|nu|psi|\{\w+\})(?:_(\d+))?\s*=([^=<>≠∈⇔∣@]+)$/.exec(text)
  if (form && !/^[xyzwd]$/.test(form[1]) && /(?:^|[^A-Za-z])d\s*(?:[xyzwrstuvqp](?![A-Za-z(])|\{\w+\}|(?:theta|phi|sigma|tau|mu|nu|psi)\b)/.test(form[3])) return plainName(form[1]) + (form[2] ?? '')
  // 鎖 K=γ_1-2γ_2・M=C_1+C_2（文書 39 の WF3）: 右辺が、名前の整数倍の和と差だけ。隠したまま開いても、∫_K の行へ渡す
  const cycle = /^([A-Z])(?:_(\d+))?\s*=\s*([^=]+)$/.exec(text)
  if (cycle && CHAIN.test(cycle[3])) return cycle[1] + (cycle[2] ?? '')
  // 計量の行 ds²=…（core/src/forms/metric.rs の LINE）と、演算で決めた形式・ベクトル場 β=𝓛_X α・V=(df)^♯・Z=[X,Y]（文書 39 の WF4）
  if (/^ds\^\(2\)\s*=[^=]+$/.test(text)) return 'ds²'
  // 写像から決まる計量 g=(DS)^⊤DS・g=S_u·S_u の行列など（core/src/derivatives/induced.rs）。隠した行も、曲率の行へ渡す
  if (/^g\s*=[^=]*(?:(?<![A-Za-z])D\s*(?:[A-Za-z]|\{\w+\})|J_|\{J_\w+\}).*$/.test(text) && text.includes('^(T)')) return 'g'
  const made = /^([A-Za-z]|sigma|tau|mu|nu|psi|\{\w+\})(?:_(\d+))?\s*=([^=<>≠∈⇔∣]+)$/.exec(text)
  if (made && !/^[xyzwd]$/.test(made[1]) && (/[⋆⌟♭♯]|\{cal_L\}_\(|\{iota\}_\(|\{vol\}/.test(made[3]) || /^\s*\[[A-Z](?:_\d+)?,[A-Z](?:_\d+)?\]\s*$/.test(made[3]))) return plainName(made[1]) + (made[2] ?? '')
  // 行列値の形式 F=dA+A∧A・B=g^(-1)Ag+g^(-1) dg（文書 39 の WF7。core/src/forms/matrix.rs）
  if (form && !/^[xyzwd]$/.test(form[1]) && /∧|\^\(-1\)/.test(form[3]) && /(?:^|[^A-Za-z])d\s*(?:[A-Za-z](?![A-Za-z])|\{\w+\})/.test(form[3])) return plainName(form[1]) + (form[2] ?? '')
  // 括弧が 2 つの定義 K(P,Q)(x,y) = …・ギリシャ文字の引数 I(ω) = …（文書 29 の一般の引数・文書 39 の自分で決めた演算）
  const arg = '(?:[A-Za-z](?:_\\d+)?|theta|phi|rho|sigma|tau|mu|nu|psi|\\{\\w+\\})'
  const names = `\\(\\s*${arg}(?:\\s*,\\s*${arg})*\\s*\\)\\s*`
  const general = new RegExp(`^([A-Za-z]|\\{\\w+\\})(?:_(\\d+))?\\s*${names}(${names})?=`).exec(text)
  // 括弧 1 つでふつうの文字だけの f(x,y) = … は、App.svelte の DEF_HEAD が見る
  if (general && general[1] !== 'd' && (general[3] !== undefined || /^[^=]*\((?:[^=()]*,)?\s*\{/.test(text))) return plainName(general[1]) + (general[2] ?? '')
  // 段の行 a_(n+1)(i,j) = …・F_(n+1)(x) = … は a・F。初めの行 a_0(i,j) = … は f_0(x) = … と同じ形なので sourceDefinitionName が a0 とする
  const step = /^([A-Za-z]|\{\w+\})_\([A-Za-z]\+\d+\)\s*\([^()=]*\)\s*=/.exec(text)
  if (step) return plainName(step[1])
  // 番号 n の式で決めた関数の列 f_(n)(x) = x^(n)（収束の行 f_n → 0 が使う。core/src/views/lebesgue/converge.rs）。
  // 特殊関数の名前は、右辺が番号も使うときだけ（P_n(x) = 0 は方程式、P_n(x) = x^n は定義。core/src/views/steps.rs の any_rule と同じ）
  const run = /^([A-Za-z]|\{\w+\})_\(([A-Za-z])\)\s*\([^()=]*\)\s*=(.*)$/s.exec(text)
  const numbered = run !== null && hasLetter(run[3], run[2])
  if (run && !/^[xyzw]$/.test(run[1]) && (numbered || !/^[JYIKTUHLPCA]$/.test(run[1]))) return plainName(run[1])
  // 番号の付いた集合の名前 C_0 = {…}（集合の漸化式の初めの段。core/src/views/recursion.rs。番号の無い名前は App.svelte の SET_DEF_HEAD）
  const start = /^([A-Za-z]|\{\w+\})_(\d+)\s*=.*[⦃∪∩∖△ᶜ∁∂∅]/.exec(text)
  if (start) return plainName(start[1]) + start[2]
  // 分割 Δ = partition([0,1],n)・Δ_n = …・Δ = {x_k}・Δ: a = x_0 < … < x_n = b（core/src/views/partition.rs の claim）
  const cut = /^([A-Za-z]|\{\w+\})(?:_(?:(\d+)|\([A-Za-z]\)))?\s*=\s*(?:\{partition\}|@nodes)\s*\(/.exec(text)
  if (cut) return plainName(cut[1]) + (cut[2] ?? '')
  const chain = /^(?:\{Delta\}(?:_(?:(\d+)|\([A-Za-z]\)))?\s*:\s*)?(?:[^<>=:]+=\s*)?(?:[A-Za-z]|\{\w+\})_0\s*<[^<>=]/.exec(text)
  if (chain && !/<=|[>≤≥,;∣]/.test(text)) return `Delta${chain[1] ?? ''}`
  // 自分で決めた微分・積分 L(f)(x)=lim …・J(f)(x)=∫ …（文書 41 の CG2。core/src/derivatives/operators.rs の curried）
  const applied = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*\(\s*[A-Za-z]\s*\)\s*\(\s*[A-Za-z]\s*(?:,\s*[A-Za-z]\s*)*\)\s*=[^=]/.exec(text)
  if (applied) return plainName(applied[1]) + (applied[2] ?? '')
  // 選んだ元 c∈[0,1]・ζ_k∈[x_(k-1),x_k]（core/src/views/choice.rs の claim。右辺は集合 1 つだけ）
  const chosen = /^([A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi|\{\w+\})(?:_(?:(\d+)|(\([A-Za-z]\))))?\s*∈(.+)$/.exec(text)
  if (chosen) {
    // 劣微分の問い s∈∂f(0) は、傾き s が入るかを答える行で、s を決めない（文書 41 の CG2）
    if (/^\s*(?:∂|partial)\s*(?:[a-z]|\{\w+\})\s*\(/.test(chosen[4])) return null
    // 数列の空間への所属 a∈ℓ²・a∈c_0 は、数列 a の真偽（文書 37 の LN7）
    if (/^\s*(?:\{ell\}|c_\(?00?\)?\s*$)/.test(chosen[4])) return null
    // 座標・媒介変数の名前は、番号つき t_k だけ
    const free = chosen[3] ? !/^[xyzwei]$/.test(chosen[1]) : !/^(?:[xyzwreituv]|theta|phi|rho)$/.test(chosen[1])
    let set = chosen[4]
    // 括弧の中を除いて、関係・論理・商・2ℤ が無いか
    for (let before = ''; before !== set; ) {
      before = set
      set = set.replace(/\([^()[\]⦃⦄]*\)|\[[^()[\]⦃⦄]*\]|⦃[^()[\]⦃⦄]*⦄|[[(][^()[\]⦃⦄]*[\])]/g, 'S')
    }
    return free && !/[=<>≤≥≠∈∉∋⊂⊆⊊⊃⊇∧∨¬⇒⇐⇔∼,;:/]|[ℤℕℚ]\s*[^\s∩∪∖]|[^\s∩∪∖]\s*[ℤℕℚ]/.test(set) ? plainName(chosen[1]) + (chosen[2] ?? '') : null
  }
  // 数の並び L = [1, 2, 4]（点の並び P = [(0,1), …] と、座標の名前は別の道）
  const list = /^([A-Za-z]|\{\w+\})(?:_?(\d+))?\s*=\s*\[(?!\s*\()[^\]]*,[^\]]*\]$/.exec(text)
  if (list && !/^[xyzwr]$/.test(list[1])) return plainName(list[1]) + (list[2] ?? '')
  // 名前つきの商 T = ℝ/ℤ（core/src/views/quotient.rs の claim）
  const quotient = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*\(*[ℝℤℚℂ][ℝℤℚℂ()^×\d\s]*\//.exec(text)
  if (quotient) return plainName(quotient[1]) + (quotient[2] ?? '')
  // 別の行のはり合わせ・関係で割った商 M = X/∼（core/src/textbook/gluings.rs・quotients.rs）
  const divided = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*[^=∈∣]+\/\s*(?:∼|\(\s*∼\s*\))$/.exec(text)
  if (divided) return plainName(divided[1]) + (divided[2] ?? '')
  // 同一視で割った商 M = [0,1]×[-1,1]/((0,t)∼(1,-t))（core/src/views/quotient/identify.rs）
  const glued = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*(?:ℝ|\[[^\]=]*\]|[SD]\^)[^=/]*\/[^=]*[∼∂⦃][^=]*$/.exec(text)
  if (glued) return plainName(glued[1]) + (glued[2] ?? '')
  // 伸ばしてずらした数の集合 A = 2ℤ+1・A = ℤ+iℤ（core/src/views/numbers/scaled.rs の claim。演算の A = 2ℤ∩3ℤ は集合の定義の形）
  const scaled = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*[^=∈∣/]*[ℤℕ][^=∈∣/]*$/.exec(text)
  if (scaled && !/^[xyzwr]$/.test(scaled[1])) return plainName(scaled[1]) + (scaled[2] ?? '')
  // 測度 dμ = e^{-x}dx・μ((a,b]) = F(b)-F(a)・μ = 2λ+3δ_1（core/src/views/measure/read.rs の held）
  const measure =
    /^d\s+([A-Za-z]|mu|nu|\{\w+\})(?:_(\d+))?\s*(?:\(\w\))?\s*=.*d/.exec(text) ??
    /^([A-Za-z]|mu|nu|\{\w+\})(?:_(\d+))?\s*\(\s*[[(]\s*[a-z]\s*,\s*[a-z]\s*[\])]\s*\)\s*=/.exec(text) ??
    /^([A-Za-z]|mu|nu|\{\w+\})(?:_(\d+))?\s*=.*(?:\{lambda\}|\{count\}|\{delta\}|@pointmass|@restrict|_\(\*\)|\{P_\w+\})(?!\s*\()/.exec(text)
  if (measure && !/^[xyzw]$/.test(measure[1])) return plainName(measure[1]) + (measure[2] ?? '')
  // 集合関数 ν(A) = λ(A)²・μ_1(B) = |B|²（core/src/views/measure/capacity.rs の held。英字 1 つの名前は App.svelte の DEF_HEAD が見る）。
  // 右辺に同じ文字の大きさ λ(A)・|A|・P(A∩B) があるものだけ（χ_A(A) = O は、行列の文）
  const sized = /^(mu|nu|psi|[A-Za-z](?=_)|\{\w+\})(?:_(\d+))?\s*\(\s*([A-Z])\s*\)\s*=(?!=)(.*)/.exec(text)
  if (sized && new RegExp(`(?:abs|\\{\\w+\\}|[A-Z]|mu|nu|\\))\\s*\\(\\s*${sized[3]}\\s*[)∩]`).test(sized[4])) return plainName(sized[1]) + (sized[2] ?? '')
  // 区間を使った集合 A = [0,1]∪[2,3]・A = (0,1]・A = [0,1]∖ℚ（core/src/views/measure.rs の of_intervals）
  const spans = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*([^=<>≤≥∈∣⦃]*)$/.exec(text)
  if (spans && !/^[xyzwr]$/.test(spans[1])) {
    const right = spans[3].trim()
    const joined = /[∪∩∖△]/.test(right) && /[[(][^()[\]]*,[^()[\]]*[\])]/.test(right) && !/×/.test(right)
    if (joined || /^(?:\([^()[\]]*,[^()[\]]*\]|\[[^()[\]]*,[^()[\]]*\))$/.test(right)) return plainName(spans[1]) + (spans[2] ?? '')
  }
  // 切り口の族 S^y = {x ∣ (x,y) ∈ S}（core/src/views/families.rs の claim。S_x は sequenceDefinitionName が、F(x) は関数の定義の形が決める）
  const upper = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*\^\(\s*([a-z]|theta|phi|rho|\{\w+\})\s*\)\s*=\s*[⦃[(∅∁∂ℝℤℕℚℂ@]/.exec(text)
  if (upper && upper[3] !== 'c') return `${plainName(upper[1])}${upper[2] ?? ''}^${plainName(upper[3])}`
  // 文字が 2 つの族 F_{a,b} = {…}
  const pair = /^([A-Za-z]|\{\w+\})_\(\s*[a-z](?:\s*,\s*[a-z])+\s*\)\s*=\s*[⦃[(]/.exec(text)
  if (pair) return plainName(pair[1])
  // 番号の付いた族 T_{ijk}=…・x_i=…, 1≤i≤n・M_{ij}(a)=…（core/src/textbook/index_rows.rs）。偏微分の式 u_(xx)=… と、範囲の無い番号 1 つの数列は除く
  const family = /^([A-Za-z]|\{\w+\})_\(((?:\s*(?:[A-Za-z]|\{\w+\})\s*,?)+)\)\s*(?:\(([A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)*)\)\s*)?=(?!=)(.+)$/s.exec(text)
  if (family && family[1] !== 'd' && !/^\s*@matrixof\(/.test(family[4])) {
    const letters = family[2].match(/\{\w+\}|[A-Za-z]/g) ?? []
    // 右辺の後ろの条件（いちばん外のカンマより後ろ）に、番号の範囲があるか
    let depth = 0
    const cut = [...family[4]].findIndex((c) => {
      depth += '([{⦃⟦'.includes(c) ? 1 : ')]}⦄⟧'.includes(c) ? -1 : 0
      return depth === 0 && c === ','
    })
    const conditions = cut < 0 ? '' : [...family[4]].slice(cut + 1).join('')
    const ranged = /[<>∈≠]|=\s*\[/.test(conditions) && letters.some((v) => new RegExp(`(?<![A-Za-z{])${v.replace(/[{}]/g, '\\$&')}(?![A-Za-z}])`).test(conditions))
    if (new Set(letters).size === letters.length && (ranged || letters.length > 1 && !letters.some((v) => /^[xyzwtuv]$/.test(v)))) return plainName(family[1])
  }
  // 段の付いた族 u_i^{(0)}=…・u_i^{(k+1)}=…（同じ名前の行が 2 つで 1 つの族）
  const staged = /^([A-Za-z]|\{\w+\})_\(\s*[A-Za-z]\s*\)\s*\^\s*\(\(\s*(?:\d+|[A-Za-z](?:\s*[+-]\s*\d+)?)\s*\)\)\s*=(?!=)/.exec(text)
  if (staged) return plainName(staged[1])
  // 点の並びの凸包に付けた名前 A = hull(P)・A = hull(P)∪hull(Q)（core/src/views/measure.rs の set_line）と、極集合 B = polar(A)
  const hull = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=(?=.*\{(?:hull|polar)\}\s*\()[^=<>≤≥∈]*$/.exec(text)
  if (hull && !/^[xyzwr]$/.test(hull[1])) return plainName(hull[1]) + (hull[2] ?? '')
  // 組の引数の関数・文 M((a,b),(c,d)) = (…)・E((a,b),(c,d)):⇔…（core/src/textbook/patterns.rs。文書 34 の NS6）
  const letters = String.raw`(?:[A-Za-z]\w*|\{\w+\})`
  const tuples = new RegExp(String.raw`^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*\((?=[^=⇔]*\()\s*(?:${letters}|\(\s*${letters}(?:\s*,\s*${letters})+\s*\))(?:\s*,\s*(?:${letters}|\(\s*${letters}(?:\s*,\s*${letters})+\s*\)))*\s*\)\s*(?:=(?!=)|:⇔)`).exec(text)
  if (tuples) return plainName(tuples[1]) + (tuples[2] ?? '')
  // 数列の関係 (a_n)∼(b_n) ⇔ …（core/src/textbook/sequences.rs）は記号、数列の集まり S = ℚ^ℕ は S
  const runs = /^\(\s*(?:[A-Za-z]|\{\w+\})_\([a-z]\)\s*\)\s*([∼≈≅≃])\s*\(\s*(?:[A-Za-z]|\{\w+\})_\([a-z]\)\s*\)\s*⇔/.exec(text)
  if (runs) return runs[1]
  const sequences = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*[^=∈]*\^\(ℕ\)$/.exec(text)
  if (sequences) return plainName(sequences[1]) + (sequences[2] ?? '')
  // 環・体・加群（文書 42 の ST8。core/src/rings.rs）: … in K の行・角括弧の類 a=[t]・商の環 Q=R/(4)・単元 U=R^×・T=M[4]・ℚ(√d)・𝔽₂[t]/(f)
  const within = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*(?:[^=]* in \S.*|@gauss\([^()]*[A-Za-z][^()]*\)|[A-Z]\/\([^()]*\)|[A-Z]\s*\^\(×\)|[A-Z]\[\s*\w+\s*\]|ℚ\(\s*sqrt\([^()]*\)\s*\)|\{vec_F\}_[^=]*@gauss\([A-Za-z]\)\s*\/.*)$/.exec(text)
  if (within && !/^[xyzw]$/.test(within[1])) return plainName(within[1]) + (within[2] ?? '')
  // 多項式の剰余環 R = ℝ[X]/(X²+1)（core/src/views/quotient/ring.rs）
  const ring = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*\(*[ℝℚℤℂ]\s*@gauss\([A-Za-z]\)\s*\)*\s*\//.exec(text)
  if (ring) return plainName(ring[1]) + (ring[2] ?? '')
  // 波括弧なしで届くギリシャ文字の関数 φ(i,j) = …・θ(t) = …（隠したまま開いた行も、使う行に届くように。App.svelte の DEF_HEAD は英字 1 つと {…} だけ）
  const greek = /^(theta|phi|rho|sigma|tau)(?:_(\d+))?\s*\(\s*[A-Za-z]\w*(?:\s*,\s*[A-Za-z]\w*)*\s*\)\s*=/.exec(text)
  if (greek) return greek[1] + (greek[2] ?? '')
  // 置換 σ = (1 2 3)(4 5)・2 行の書き方・ρ = σ∘τ（core/src/textbook/permutations.rs）
  const moved = /^(sigma|tau|rho|mu|nu|\{(?:varsigma|eta)\})(?:_(\d+))?\s*=\s*(?:(?:\(\d+(?:\s+\d+)+\)\s*)+|⟦[\d\s,]+;[\d\s,]+⟧|[^=]*∘[^=]*)$/.exec(text)
  if (moved) return plainName(moved[1]) + (moved[2] ?? '')
  // 端の行 D(i,0) = …・D(0,j) = … は、書いたままの D(i,0)
  const edge = /^([A-Za-z]|\{\w+\})\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)\s*=/.exec(text)
  if (edge && [edge[2], edge[3]].some((a) => /^\d+$/.test(a))) return `${plainName(edge[1])}(${edge[2]},${edge[3]})`
  return null
}
