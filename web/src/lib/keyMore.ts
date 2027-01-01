// 2026-12-23 より後に足した記法・言葉の文の、数式キーボードの入れ口（担当 kc15）。
//
// キーの表（calcKeys.ts・views/viewNames.ts）のうち、もうあるキーの長押しの候補に足すものと、「論理・定義」の頁の言葉の段。
// 表のほうを直さずにここへ分けたのは、記法を足す担当の変更とぶつからないようにするため。
//
// - 候補は部品だけ。1 つのキーに 8 個まで（表の候補と合わせて。keyboardCoverage.test.ts が見る）
// - 候補を足しても、キーの数・大きさ・位置は変わらない（候補の窓と名前の吹き出しは、キーボードの上に重ねて出す）
// - ここに足した候補は、core/tests/data/key_entrances.tsv に、その候補で打った行と正しい答えを、真と偽の対で足す
//   （keyEntrances.test.ts が、どの候補にも行があることを見る）。記法からキーを引く表は docs/key-entrances.md

import type { CalcKey } from './calcKeys.ts'

/** 足す候補: 頁の題（「行列」のタブの初めの 4 頁は MATRIX_PAGE）・キーの表示・候補・名前（吹き出しの終わりに足す） */
export interface MoreKeys {
  page: string
  label: string
  add: readonly string[]
  ja: string
}

/** 「行列」のタブの初めの 4 頁（calcKeys.ts の MATRIX_ROWS）の呼び名 */
export const MATRIX_PAGE = '行列の雛形'

/** 前の式か名前に続ける文「… は〜」 */
const is = (words: string) => `#@\\text{ は${words}}`
/** 「… は □ 〜」 */
const isOf = (words: string) => `#@\\text{ は }#?\\text{ ${words}}`
/** 「… と □ は〜」 */
const pair = (words: string) => `#@\\text{ と }#?\\text{ は${words}}`

export const MORE_KEYS: readonly MoreKeys[] = [
  { page: '微積', label: 'Σ', add: ['\\sum_{\\substack{#?\\\\#?}}#?'], ja: '条件を 2 行に書く Σ' },
  { page: '微積', label: 'd/dx', add: ['\\frac{d\\ln #?}{d\\ln x}'], ja: '対数どうしの微分（弾力性）d ln f/d ln x' },
  { page: '微積', label: '∂/∂x', add: ['\\frac{D#?}{Dt}'], ja: '物質微分 DT/Dt' },
  { page: '微積', label: 'f∘g', add: ['\\operatorname{id}'], ja: '恒等写像 id' },
  { page: '微分の種類', label: 'D½', add: ['{}^{GL}D^{1/2}#?'], ja: 'グリュンワルド・レトニコフの微分' },
  { page: '微分の種類', label: 'D₊f', add: ['D_{\\mathrm{sym}}f\\left(#?\\right)'], ja: '対称微分 D_sym f(a)' },
  { page: '微分の種類', label: 'Δₓ', add: ['f\\left[#?,#?,#?\\right]'], ja: '差分商 f[a, b, c]' },
  { page: '微分の種類', label: 'n^k̲', add: ['#@^{\\overline{#?}}'], ja: '上昇階乗 n(n+1)⋯' },
  { page: '微分の種類', label: '[n]_q', add: ['\\binom{#?}{#?}_{q}'], ja: 'q 二項係数' },
  { page: 'ベクトル', label: 'v⃗', add: ['\\overrightarrow{#?}', '\\mathbf{0}'], ja: '2 点を結ぶベクトル AB・零ベクトル' },
  { page: '数論', label: 'S(n,k)', add: ['{#?\\brace #?}', '{#?\\brack #?}'], ja: '波括弧と角括弧で書く第 2 種・第 1 種スターリング数' },
  { page: '数論', label: 'Z(G)', add: [is('群'), is('アーベル群'), is('巡回群'), is('有限群')], ja: '「G は群」・アーベル群・巡回群・有限群' },
  { page: '環・体・加群', label: 'M[n]', add: [is('環'), is('可換環'), is('整域'), '#@\\text{ は }\\mathbb{Q}\\text{ 上既約}'], ja: '「R は環」・可換環・整域・「多項式は ℚ 上既約」' },
  { page: '無限と p 進', label: 'in ℚₚ', add: ['\\mathbb{Z}_{#?}'], ja: 'p 進整数の全体 ℤ_p' },
  { page: '無限と p 進', label: '|A|', add: [is('無限集合'), is('有限集合')], ja: '「A は無限集合」・有限集合' },
  { page: '無限と p 進', label: 'π₁(X)', add: [is('単連結'), is('可縮'), is('向き付け可能')], ja: '「X は単連結」・可縮・向き付け可能' },
  { page: '商・数の集合', label: 'Sⁿ', add: ['\\mathbb{RP}^{2}', '\\mathbb{CP}^{#?}'], ja: '射影平面 ℝP²・複素射影空間 ℂPⁿ' },
  { page: '集合', label: 'A×B', add: ['\\operatorname{pr}_{1}\\left(#?\\right)'], ja: '1 番目の成分への射影 pr₁(A)' },
  { page: '極限・上限', label: 'crit', add: ['#@\\text{ は }f\\text{ の臨界点}', '#@\\text{ は }f\\text{ の鞍点}', '#@\\text{ は }f\\text{ の変曲点}', 'f\\text{ の最小値は }#?'], ja: '「点は f の臨界点」・鞍点・変曲点・「f の最小値は」' },
  { page: '極限・上限', label: 'inf', add: ['\\inf #?', '\\inf\\left\\{#?\\mid#?\\right\\}'], ja: '集合の下限 inf S・inf{… | …}' },
  { page: '乱数', label: 'Xₖ∼', add: ['\\bar{X}_n\\xrightarrow{P}#?', '#@\\xrightarrow{d}#?'], ja: '標本平均の確率収束・分布収束' },
  { page: '乱数', label: 'quantile', add: ['\\operatorname{mean}\\left(#?\\right)', '\\operatorname{var}\\left(#?\\right)', '\\operatorname{length}\\left(#?\\right)'], ja: '数の並びの平均・分散・個数' },
  { page: '測度', label: 'dν/dμ', add: ['\\nu_{\\mathrm{pp}}\\left(#?\\right)', '\\nu_{\\mathrm{sc}}\\left(#?\\right)'], ja: 'ルベーグ分解の点の重みの部分・残りの部分' },
  { page: '測度', label: 'f=g a.e.', add: ['\\operatorname{ess\\,inf}_{#?}#?'], ja: '本質的な下限 ess inf' },
  { page: '式変形', label: 'Res', add: ['#@\\text{ は }u\\text{ の調和共役}'], ja: '「v は u の調和共役」' },
  { page: '曲面・級数', label: 'z ↦', add: ['#@\\text{ の球の図}'], ja: '複素平面の集合を球面に写す図「A の球の図」' },
  { page: '表・系・多値・有限の位相', label: '(X,T)', add: [is('ハウスドルフ'), 'T\\text{ は }X\\text{ の位相}', '#@\\text{ は }T\\text{ の閉集合}'], ja: '「(X, T) はハウスドルフ」・「T は X の位相」・「… は T の閉集合」' },
  { page: 'テンソル', label: 'T₁₂₁', add: ['\\operatorname{shape}\\left(#?\\right)', '\\operatorname{size}\\left(#?\\right)', '\\operatorname{ndim}\\left(#?\\right)'], ja: 'テンソルの形・成分の数・軸の数' },
  { page: MATRIX_PAGE, label: 'Aᵀ', add: [is('交代行列'), is('半正定値'), is('負定値')], ja: '「A は交代行列」・半正定値・負定値' },
  {
    page: MATRIX_PAGE, label: 'A†',
    add: [is('エルミート行列'), is('ユニタリ行列'), is('正規行列'), is('冪零行列'), is('冪等行列'), is('上三角行列'), is('対角行列'), is('不定値')],
    ja: '「A はエルミート行列」・ユニタリ・正規・冪零・冪等・上三角・対角・不定値',
  },
  { page: MATRIX_PAGE, label: 'rank', add: [is('可逆'), '#@\\text{ の階数は }#?'], ja: '「A は可逆」・「A の階数は」' },
  { page: MATRIX_PAGE, label: 'ker', add: [is('一次従属'), is('正規直交系'), isOf('の基底'), pair('直交')], ja: '「… は一次従属」・正規直交系・「… は V の基底」・「u と v は直交」' },
  { page: MATRIX_PAGE, label: 'eig', add: [isOf('の固有ベクトル'), isOf('の固有値'), pair('相似'), is('実数の範囲で対角化可能')], ja: '「v は A の固有ベクトル」・固有値・「A と B は相似」・「A は実数の範囲で対角化可能」' },
  { page: MATRIX_PAGE, label: '‖a‖', add: ['\\left\\Vert#?\\right\\Vert_{#?}', '\\left\\Vert#?\\right\\Vert_{L^{#?}\\left(#?,#?\\right)}'], ja: 'p ノルム ‖a‖ₚ・関数の L^p ノルム' },
]

/** 言葉の段のキー（全角の文字のキーは、キー 2 個分の幅） */
const word = (label: string, insert: string, tooltip: string, variants: string[]): CalcKey => ({ label, insert, tooltip, class: 'small', width: 2, variants })

/**
 * 「論理・定義」の頁の 3 段目: 性質を言葉で書く文。ほかの行で決めた関数・数列・関係などの名前（か式）の後ろに押すと、定義の式と同じ答えを出す。
 * 行列・群・環・図形の位相の言葉は、それぞれの頁のキーの長押しにある（上の MORE_KEYS）
 */
export const WORD_KEYS: CalcKey[] = [
  word('微分可能', is('微分可能'), '関数の性質の文「f は微分可能」。f の行の下で、定義の式と同じ真偽を答える（長押しで、1 点での連続・微分可能・区間での一様連続・リプシッツ連続・狭義単調減少・定数・線形写像・調和関数）', [
    '#@\\text{ は }x=#?\\text{ で連続}', '#@\\text{ は }x=#?\\text{ で微分可能}', '#@\\text{ は }\\left[#?,#?\\right]\\text{ で一様連続}', is('リプシッツ連続'), is('狭義単調減少'), is('定数'), is('線形写像'), is('調和関数')]),
  word('収束', is('収束'), '数列・級数・広義積分の文「… は収束」（長押しで、発散・絶対収束・「… に収束」・単調増加・単調減少・上に有界・関数の列の一様収束と各点収束）', [
    is('発散'), is('絶対収束'), isOf('に収束'), is('単調増加'), is('単調減少'), is('上に有界'), '#@\\text{ は }\\left[#?,#?\\right]\\text{ で }#?\\text{ に一様収束}', '#@\\text{ は }\\left[#?,#?\\right]\\text{ で }#?\\text{ に各点収束}']),
  word('素数', is('素数'), '数の性質の文「… は素数」（長押しで、偶数・奇数・整数・有理数・無理数・平方数・「… の倍数」・「… と … は互いに素」）', [
    is('偶数'), is('奇数'), is('整数'), is('有理数'), is('無理数'), is('平方数'), isOf('の倍数'), pair('互いに素')]),
  word('同値関係', is('同値関係'), '関係 R = {(x, y) | …} の性質の文（長押しで、順序関係・全順序・反射的・対称的・反対称的・推移的・グラフ G = (V, E) の木と二部グラフ）', [
    is('順序関係'), is('全順序'), is('反射的'), is('対称的'), is('反対称的'), is('推移的'), is('木'), is('二部グラフ')]),
  word('ならば', '#?\\text{ ならば }#?', '文をつなぐ言葉「… ならば …」。⇒ と同じ（長押しで、かつ・または・「f が単射」・「f が全射」・場合分けの条件「n が偶数」・「n が奇数」・「それ以外」）', [
    '#@\\text{ かつ }#?', '#@\\text{ または }#?', '#@\\text{ が単射}', '#@\\text{ が全射}', '#@\\text{ が偶数}', '#@\\text{ が奇数}', '\\text{それ以外}']),
  word('… の上', isOf('の上にある'), '点と図形・解・場の文「P は C の上にある」（長押しで、一直線上・平行・垂直・事象の独立・「… は … の解」・極小値・保存場・渦なし）', [
    is('一直線上にある'), pair('平行'), pair('垂直'), pair('独立'), isOf('の解'), '#@\\text{ は }x=#?\\text{ で極小値 }#?\\text{ をとる}', is('保存場'), is('渦なし')]),
]

/** 吹き出しの文に、足した候補の名前を続ける（「長押しで」の前までが短い文になる。keyTip.ts の shortTip） */
function more(tooltip: string, ja: string): string {
  return tooltip.includes('長押しで') ? `${tooltip}。長押しの候補に ${ja}もある` : `${tooltip}（長押しで、${ja}）`
}

/** 頁のキーに、上の表の候補を足したもの */
export function withMore<K extends object>(page: string, rows: K[][]): K[][] {
  const mine = MORE_KEYS.filter((m) => m.page === page)
  if (mine.length === 0) return rows
  return rows.map((row) => row.map((k) => {
    const cap = k as K & { label?: string; tooltip?: string; variants?: unknown[] }
    const m = mine.find((m) => m.label === cap.label)
    return m ? { ...cap, tooltip: more(cap.tooltip ?? '', m.ja), variants: [...(cap.variants ?? []), ...m.add] } : k
  }))
}
