// 分野ごとの見方（文書 25）の名前・キー・説明の表と、行の左辺の名前。部品（.svelte）を読み込まない。
//
// - VIEW_NAMES: `\operatorname{名前}` で書く命令（計算エンジンの表は core/src/views/mod.rs の VIEWS・CALLS。両方に同じ名前があることを
//   views.test.ts が確かめる）。4 文字以上の名前は、打った字を立体の名前に変える表（autoNames.ts）にも入る。
//   `fit`・`act` は文字の積（f·i·t）と紛れるので、キーと \operatorname だけ
// - VIEW_KEYS: 数式キーボードの頁「分野」のキー（FV0b が calcKeys.ts で頁にする）。命令の名前の無い書き方（X ∼ N(0,1) など）も入れる
import type { ViewFeature } from './features.ts'

export interface ViewName {
  name: string
  feature: ViewFeature
  /** 説明（1 行） */
  ja: string
  /** 引数の並び（説明とキーの空欄に使う） */
  args: string[]
}

export const VIEW_NAMES: readonly ViewName[] = [
  { name: 'fit', feature: 'data', args: ['P', 'ax+b'], ja: '点の並び P に式を当てはめる（スライダーの無い文字を決める）' },
  { name: 'interp', feature: 'data', args: ['P'], ja: '点を全部通る多項式' },
  { name: 'spline', feature: 'data', args: ['P'], ja: '点を滑らかに通る 3 次スプライン' },
  { name: 'bezier', feature: 'data', args: ['P'], ja: 'ベジエ曲線（点は制御点）' },
  { name: 'hull', feature: 'data', args: ['P'], ja: '点を囲む凸包' },
  { name: 'voronoi', feature: 'data', args: ['P'], ja: 'いちばん近い点ごとの領分（ボロノイ図）' },
  { name: 'delaunay', feature: 'data', args: ['P'], ja: '点を結ぶ三角形分割（ドロネー）' },
  { name: 'descent', feature: 'steps', args: ['f', '(4,1)', '0.1', '20'], ja: '勾配降下の歩み（関数・初めの点・歩幅・歩数）' },
  { name: 'act', feature: 'act', args: ['S', 'f', 'g'], ja: '図形 S を写像 f, g とその逆で何回でも写す' },
  { name: 'frame', feature: 'frame', args: ['\\gamma', 'a'], ja: '曲線 γ の t = a での動く標構と接触円' },
  { name: 'spectrum', feature: 'signal', args: ['f'], ja: '関数 f のスペクトル（周波数ごとの大きさ）' },
  { name: 'table', feature: 'table', args: ['c', 'm', 'n'], ja: '番号の関数 c(i, j) の表を色のマス目で（table(f, N) は 1〜N を並べる）' },
  { name: 'partition', feature: 'partition', args: ['[0,1]', 'n'], ja: '区間を n 個に等分した分割（partition(0, 0.3, 1) は点を並べたもの）' },
  { name: 'mesh', feature: 'partition', args: ['\\Delta'], ja: '分割 Δ の一番広い幅（|Δ|・‖Δ‖・d(Δ) と同じ）' },
  { name: 'cells', feature: 'cells', args: ['S', 'h'], ja: '図形 S を 1 辺 h のマスで測る（中のマスと境目のマス）' },
]

export interface ViewKey {
  /** 頁「分野」の中のまとまり */
  group: string
  feature: ViewFeature
  label: string
  /** 入れる LaTeX（#? は空欄） */
  insert: string
  ja: string
}

/** 命令のキー（空欄は引数の数だけ） */
function command(group: string, name: string): ViewKey {
  const v = VIEW_NAMES.find((n) => n.name === name)!
  const args = v.args.map((a) => (/^[A-Za-z]$|^\\gamma$/.test(a) ? '#?' : a)).join(',')
  return { group, feature: v.feature, label: name, insert: `\\operatorname{${name}}\\left(${args}\\right)`, ja: v.ja }
}

export const VIEW_KEYS: readonly ViewKey[] = [
  { group: '乱数', feature: 'random', label: 'X∼N', insert: 'X\\sim N\\left(0,1\\right)', ja: '正規分布の乱数 X ∼ N(平均, 分散)' },
  { group: '乱数', feature: 'random', label: 'X∼U', insert: 'X\\sim U\\left(0,1\\right)', ja: '一様分布の乱数 X ∼ U(a, b)' },
  { group: '乱数', feature: 'random', label: 'X∼Exp', insert: 'X\\sim\\operatorname{Exp}\\left(1\\right)', ja: '指数分布（Bin・Poisson・Beta・Gamma も同じ書き方）' },
  { group: '乱数', feature: 'random', label: 'Xₖ∼', insert: 'X_k\\sim N\\left(0,1\\right)', ja: '番号ごとに独立な乱数 X₁, X₂, …' },
  { group: '乱数', feature: 'random', label: 'P(X≤a)', insert: 'P\\left(X\\le #?\\right)', ja: '確率（標本の割合）' },
  { group: '乱数', feature: 'random', label: '𝔼[X]', insert: '\\mathbb{E}\\left[X\\right]', ja: '平均（分散は 𝕍[X]）' },
  command('データ', 'fit'), command('データ', 'interp'), command('データ', 'spline'), command('データ', 'bezier'),
  command('データ', 'hull'), command('データ', 'voronoi'), command('データ', 'delaunay'),
  { group: '時間発展', feature: 'evolve', label: 'uₜ=uₓₓ', insert: 'u_t=u_{xx},u\\left(x,0\\right)=e^{-x^2}', ja: '熱の広がり（初めの形・端の条件を同じ行に）' },
  { group: '時間発展', feature: 'evolve', label: 'uₜₜ=uₓₓ', insert: 'u_{tt}=u_{xx},u\\left(x,0\\right)=e^{-x^2}', ja: '波の伝わり' },
  command('反復', 'descent'),
  command('作用', 'act'),
  command('標構', 'frame'),
  { group: '信号', feature: 'signal', label: 'f∗g', insert: '\\left(f\\ast g\\right)\\left(x\\right)', ja: '畳み込み（関数の名前どうしの ∗）' },
  command('信号', 'spectrum'),
  command('表', 'table'), command('表', 'cells'),
  { group: '表', feature: 'table', label: 'ℤ²の点', insert: '\\left\\{\\left(x,y\\right)\\in\\mathbb{Z}^2\\mid x^2+y^2=25\\right\\}', ja: '条件に合う整数の点' },
  { group: '表', feature: 'grid', label: 'aₙ₊₁(i,j)', insert: 'a_{n+1}\\left(i,j\\right)=a_n\\left(i-1,j\\right)+a_n\\left(i+1,j\\right)', ja: '格子の漸化式（初めの段は a_0(i, j) = …）' },
  { group: '分割と測度', feature: 'partition', label: 'Δ', insert: '\\Delta', ja: '分割の名前 Δ（Δ=[0,0.3,1] で決める。点は x_k、幅は Δx_k）' },
  command('分割と測度', 'partition'), command('分割と測度', 'mesh'),
  { group: '分割と測度', feature: 'choice', label: 'ζₖ∈', insert: '\\zeta_k\\in\\left[x_{k-1},x_k\\right]', ja: '小区間ごとに 1 つ選んだ点（代表点）ζ_k' },
  { group: '分割と測度', feature: 'riemann', label: 'R(f,Δ,ζ)', insert: 'R\\left(f,\\Delta,\\zeta\\right)', ja: 'リーマン和 Σ f(ζ_k)Δx_k（関数・分割・代表点）' },
  { group: '分割と測度', feature: 'netlimit', label: 'lim|Δ|→0', insert: '\\lim_{\\left|\\Delta\\right|\\to0}#?', ja: '一番広い幅を 0 に近づけた極限' },
  { group: '分割と測度', feature: 'measure', label: 'μ(A)', insert: '\\mu\\left(#?\\right)', ja: '集合の測度（決めていなければ長さ・面積）' },
  { group: '分割と測度', feature: 'measure', label: '∫f dμ', insert: '\\int_{#?}#?\\,d\\mu', ja: '測度 μ での積分（ルベーグ積分）' },
  { group: '分割と測度', feature: 'measure', label: 'δₐ', insert: '\\delta_{a}', ja: '点 a だけに重み 1 を置いた測度' },
  { group: '分割と測度', feature: 'measure', label: 'f⁻¹(A)', insert: 'f^{-1}\\left(A\\right)', ja: '逆像: f の値が A に入る x の集合' },
  { group: '分割と測度', feature: 'partition', label: '𝟏_A', insert: '\\mathbf{1}_{A}\\left(x\\right)', ja: '指示関数: x が集合 A に入れば 1、入らなければ 0' },
  { group: '系', feature: 'states', label: "q′,p′", insert: "q'=p,p'=-\\sin q", ja: '好きな文字の微分方程式の系' },
  { group: '系', feature: 'family', label: '族', insert: '\\left\\{\\left(t,kt\\right)\\mid0\\le t\\le1,k\\in\\left\\{0,\\dots,12\\right\\}\\right\\}', ja: '番号 k で並べた曲線の族' },
]

/**
 * 中身の入った機能（キーを出す機能）。まだの機能のキーは、押すと「準備中です」の誤りになるので出さない。
 * **機能が入ったら、その行の // を外す**（VIEW_KEYS のその機能のキーが、下の頁に出る）
 */
export const READY_FEATURES: readonly ViewFeature[] = [
  'random',
  'data',
  'evolve',
  'steps',
  'table',
  'act',
  'states',
  'signal',
  'frame',
  // 'cells',
  'family',
  'grid',
  'partition',
  // 'choice',
  // 'riemann',
  // 'netlimit',
  // 'measure',
]

/** 数式キーボードの「f(x)」のタブに足す分野の頁（まとまりの並び。calcKeys.ts の viewPages が 1 頁 3 段までに並べる） */
export const VIEW_KEY_PAGES: readonly { title: string; groups: readonly string[] }[] = [
  { title: '乱数・データ', groups: ['乱数', 'データ'] },
  { title: '発展・作用', groups: ['時間発展', '反復', '作用', '標構', '信号'] },
  { title: '表・系', groups: ['表', '系'] },
  { title: '分割と測度', groups: ['分割と測度'] },
]

/** 打った字を立体の名前に変える命令（4 文字以上。autoNames.ts の OPERATOR_FUNCTIONS） */
export const TYPED_VIEW_NAMES: readonly string[] = VIEW_NAMES.filter((v) => v.name.length >= 4).map((v) => v.name)

/** 計算エンジンの名前の書き方にそろえる（core/src/views/mod.rs の `unwritten`）: `X_1` → `X1`、`X_(k)` → `X`、`{alpha}` → `alpha`（theta・phi などは波括弧なしで届く） */
function plainName(text: string): string {
  const m = /^(?:([A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi)|\{(\w+)\})(?:_(?:(\d+)|\(.*\)))?$/.exec(text.trim())
  return m ? (m[1] ?? m[2]) + (m[3] ?? '') : text.trim()
}

/** 分布の名前と引数の数（core/src/views/random.rs の DISTRIBUTIONS と同じ） */
const DISTRIBUTION = /^\{?(?:N|U|Exp|Bin|Poisson|Beta|Gamma)\}?\s*\(.*\)$/

/**
 * 計算エンジンの文から、機能が引き受ける行（core/src/views/mod.rs の CLAIMS）の代表の名前。今までの定義の形（f(x) = …・a_n = …・S = {…}）は
 * App.svelte の sourceDefinitionName が先に見る。
 *
 * 計算の答え（`defName`）が届けばそちらを使うので、ここは**計算の前と、隠したまま開いた行**のため。形だけで分かるものだけを書く。
 * 分からない行は null（`Y = X² + 1`・`q′ = p` など。前に一度計算していれば、保存した名前を使う）。違う名前を返すと、使う行が計算し直されない
 */
export function viewDefinitionName(source: string): string | null {
  const text = source.trim()
  // 乱数の宣言 X ∼ N(0,1)・X_k ∼ …・X, Y ∼ …（代表は初めの名前）
  const [left, right, ...more] = text.split('∼')
  if (right !== undefined && more.length === 0 && DISTRIBUTION.test(right.trim())) {
    // 括弧の中のカンマ（X_(i,j)）では分けない
    const names = left.split(/,(?![^()]*\))/).map((s) => s.trim())
    return names.every((n) => /^(?:[A-Za-z]|theta|phi|rho|sigma|tau|mu|nu|psi|\{\w+\})(?:_(?:\d+|\([^()]*\)))?$/.test(n)) ? plainName(names[0]) : null
  }
  // 段の行 a_(n+1)(i,j) = …・F_(n+1)(x) = … は a・F。初めの行 a_0(i,j) = … は f_0(x) = … と同じ形なので sourceDefinitionName が a0 とする
  const step = /^([A-Za-z]|\{\w+\})_\([A-Za-z]\+\d+\)\s*\([^()=]*\)\s*=/.exec(text)
  if (step) return plainName(step[1])
  // 分割 Δ = partition([0,1],n)・Δ_n = …・Δ = {x_k}・Δ: a = x_0 < … < x_n = b（core/src/views/partition.rs の claim）
  const cut = /^([A-Za-z]|\{\w+\})(?:_(?:(\d+)|\([A-Za-z]\)))?\s*=\s*(?:\{partition\}|@nodes)\s*\(/.exec(text)
  if (cut) return plainName(cut[1]) + (cut[2] ?? '')
  const chain = /^(?:\{Delta\}(?:_(?:(\d+)|\([A-Za-z]\)))?\s*:\s*)?(?:[^<>=:]+=\s*)?(?:[A-Za-z]|\{\w+\})_0\s*<[^<>=]/.exec(text)
  if (chain && !/<=|[>≤≥,;∣]/.test(text)) return `Delta${chain[1] ?? ''}`
  // 数の並び L = [1, 2, 4]（点の並び P = [(0,1), …] と、座標の名前は別の道）
  const list = /^([A-Za-z]|\{\w+\})(?:_?(\d+))?\s*=\s*\[(?!\s*\()[^\]]*,[^\]]*\]$/.exec(text)
  if (list && !/^[xyzwr]$/.test(list[1])) return plainName(list[1]) + (list[2] ?? '')
  // 名前つきの商 T = ℝ/ℤ（core/src/views/quotient.rs の claim）
  const quotient = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*\(*[ℝℤℚℂ][ℝℤℚℂ()^×\d\s]*\//.exec(text)
  if (quotient) return plainName(quotient[1]) + (quotient[2] ?? '')
  // 同一視で割った商 M = [0,1]×[-1,1]/((0,t)∼(1,-t))（core/src/views/quotient/identify.rs）
  const glued = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*(?:ℝ|\[[^\]=]*\]|[SD]\^)[^=/]*\/[^=]*[∼∂⦃][^=]*$/.exec(text)
  if (glued) return plainName(glued[1]) + (glued[2] ?? '')
  // 伸ばしてずらした数の集合 A = 2ℤ+1・A = ℤ+iℤ（core/src/views/numbers/scaled.rs の claim。演算の A = 2ℤ∩3ℤ は集合の定義の形）
  const scaled = /^([A-Za-z]|\{\w+\})(?:_(\d+))?\s*=\s*[^=∈∣/]*[ℤℕ][^=∈∣/]*$/.exec(text)
  if (scaled && !/^[xyzwr]$/.test(scaled[1])) return plainName(scaled[1]) + (scaled[2] ?? '')
  // 端の行 D(i,0) = …・D(0,j) = … は、書いたままの D(i,0)
  const edge = /^([A-Za-z]|\{\w+\})\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)\s*=/.exec(text)
  if (edge && [edge[2], edge[3]].some((a) => /^\d+$/.test(a))) return `${plainName(edge[1])}(${edge[2]},${edge[3]})`
  return null
}
