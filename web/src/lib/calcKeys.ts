// 数式キーボードの「∑∫∈」「行列」「f(x)」「特殊」のタブのキー（微積・ベクトル・集合と論理の雛形・関数・特殊関数）。
// MathLive を読み込まない（テスト calcKeys.test.ts・keyboardCoverage.test.ts から、全部のキーが変換できることと、
// 計算エンジンの関数の名前の全部にキーがあることを確かめるため）。型だけは MathLive のものを使う。

import type { VirtualKeyboardKeycap } from 'mathlive'
import { MATRIX_PAGE, WORD_KEYS, withMore } from './keyMore.ts'
import { READY_FEATURES, VIEW_KEY_PAGES, VIEW_KEYS } from './views/viewNames.ts'
import type { ViewFeature } from './views/features.ts'

export const LIMIT_TEMPLATE = '\\lim_{#?\\to#?}#?'

/** キー 1 つ（MathLive の VirtualKeyboardKeycap の一部） */
export interface CalcKey {
  label: string
  insert: string
  tooltip: string
  class?: string
  width?: 2
  /** 長押しで出る別のキー（入れる LaTeX） */
  variants?: string[]
}

/** 雛形のキー（label はキーの表示、insert は入れる LaTeX（#? は空欄、#0 は選んでいた部分）、ja は長押しで出る名前） */
function key(label: string, insert: string, ja: string, small = false): CalcKey {
  // 全角の文字は、欧文の文字のおよそ 2 文字分として幅を決める。
  const length = [...label.replace(/<[^>]*>/g, '').replace(/[\u3000-\u9fff]/g, 'aa')].length
  return {
    label,
    insert,
    tooltip: ja,
    ...(small || length > 2 ? { class: 'small' } : {}),
    ...(small || length >= 4 ? { width: 2 } : {}),
  }
}

/**
 * 「∑∫∈」のタブ: 数学の記法（微積・ベクトル・集合と論理）の雛形。スマホで探さずに入れられるように、abc の奥ではなくここにまとめる。
 * 長いラベルにはキー 2 個分の幅を使う。ページは下の段の ◀ ▶ でめくる
 */
export const CALC_PAGES: { title: string; rows: CalcKey[][] }[] = ([
  {
    title: '微積',
    rows: [
      [
        { ...key('Σ', '\\sum_{n=1}^{#?}#?', '総和 Σ（中身は直後の項）。長押しで、範囲を下に書く形 Σ_{k∈A}・Σ_{1≤k≤9}'), variants: ['\\sum_{k\\in #?}#?', '\\sum_{#?}#?'] },
        { ...key('Π', '\\prod_{n=1}^{#?}#?', '総積 Π。長押しで、範囲を下に書く形 Π_{k∈A}・Π_{1≤k≤9} と、細かく分けた倍率を掛け続ける積の積分 ∏(1 + f(s) ds)'), variants: ['\\prod_{k\\in #?}#?', '\\prod_{#?}#?', '\\prod_{#?}^{#?}\\left(1+#?\\,ds\\right)'] },
        { ...key('∫ₐᵇ', '\\int_{#?}^{#?}#?\\,dx', '定積分。長押しで、主値 PV・有限部分 f.p.・とびとびの点 𝕋・2 の整数乗の点の集合 2^ℤ の上の ∫ f Δt、q 積分 ∫ f d_q x（端は ∞ でもよい）、面積の極限 lim∫。範囲を下に書く形は「積分」の頁の ∫_A'), variants: ['\\operatorname{PV}\\int_{#?}^{#?}#?\\,dx', '\\operatorname{f.p.}\\int_{#?}^{#?}#?\\,dx', '\\int_{\\mathbb{T}}#?\\,\\Delta t', '\\int_{2^{\\mathbb{Z}}}#?\\,\\Delta t', '\\int_{0}^{#?}#?\\,d_{q}x', '\\int_{0}^{\\infty}#?\\,d_{q}x', '\\lim_{n\\to\\infty}\\int_{0}^{1}#?\\,dx'] },
        { ...key('∫dx', '\\int #?\\,dx', '不定積分（微分すると被積分関数になる関数の集合。F(x) = ∫ … dx と名前を付け、F(0) = 1 の行で定数を決められる）。長押しで、名前と条件を付けた行・定義の集合・1 次形式の不定積分'), variants: ['F=\\int #?\\,dx,\\ F\\left(0\\right)=1', '\\left\\{F\\mid F\'=#?\\right\\}', '\\int #?\\,dx+#?\\,dy'] },
        { ...key('d/dx', '\\frac{d}{dx}#?', '微分（分数階・片側・劣微分・差分・q 微分・汎関数の微分は「微分の種類」の頁。長押しで、作用素の名前を決める行 D = d/dx と、その式・交換子 [D, x]）'), variants: ['D=\\frac{d}{dx}', '\\left(D^{2}-3D+2\\right)y=0', '\\left[D,x\\right]'] },
        { ...key('∂/∂x', '\\frac{\\partial}{\\partial x}#?', '偏微分。長押しで、決めた関数 u(x,t) が満たすかを調べる文 u_t = u_xx・Δu = 0、演算子の和と積 (∂_t + c∂_x)f・(∂_x + y)(∂_x − y)f、複素数の ∂f/∂z̄'), variants: ['u_t=u_{xx}', '\\Delta u=0', '\\left(\\partial_{t}+#?\\,\\partial_{x}\\right)f', '\\left(\\partial_{x}+y\\right)\\left(\\partial_{x}-y\\right)f', '\\partial_{\\bar z}f'] },
        { ...key('d²/dx²', '\\frac{d^{2}}{dx^{2}}#?', '2 階の微分。長押しで、端 2 つの条件の行 −u″ = f, u(0) = 0, u(1) = 0'), variants: ['-u\'\'=#?,\\ u\\left(0\\right)=0,\\ u\\left(1\\right)=0', '-\\left(#?\\,u\'\\right)\'=#?,\\ u\\left(0\\right)=0,\\ u\\left(1\\right)=0'] },
        { ...key("f′", "#@^{\\prime}", '導関数 f′（定義した関数・括弧の式 (x^x)′・絶対値 |x|′ の後ろに。長押しで k 回の導関数の値 f⁽ᵏ⁾(a)。k は Σ の番号でもよい）'), variants: ['f^{\\left(#?\\right)}\\left(#?\\right)'] },
      ],
      [
        // ↘・↗ の片側極限と片側の値 f(a+0)（文書 21 の RD7）は長押しに
        {
          ...key('lim', LIMIT_TEMPLATE, '極限（片側極限は近づく先に上付きの + または −。長押しで右から近づく x ↘ a・左から近づく x ↗ a の形と、片側の値 f(a+0)・f(a−0)（f は定義した関数）'),
          variants: ['\\lim_{#?\\searrow#?}#?', '\\lim_{#?\\nearrow#?}#?', 'f\\left(#?+0\\right)', 'f\\left(#?-0\\right)'],
        },
        key('∬_D', '\\iint_{D}#?\\,dA', '平面の領域 D の上の 2 重積分（D の範囲は式の下の欄に書く。線積分・面積分は「積分」のページ）'),
        key('∭_V', '\\iiint_{V}#?\\,dV', '空間の領域 V の上の 3 重積分（V の範囲は式の下の欄に書く）'),
        key('fₓ', '#@_{x}', '偏微分の添字 f_x = ∂f/∂x（定義した関数の名前の後ろに。f_{yx} は y、x の順に微分。添字は x, y, z）'),
        {
          ...key('D₁f', 'D_{1}#?', '1 番目の変数での偏微分 D₁f（f(x, y) なら ∂f/∂x。D₂f は 2 番目）。長押しで、向き v の微分 D_v f(p)・2 つの向きの D²f(p)[u, v]・行列の写像の微分 Df(X)[H]・D_H f(X)・D(X ↦ X²)・D det(A)[H]'),
          variants: ['D_{\\left(#?,#?\\right)}f\\left(#?,#?\\right)', 'D^{2}f\\left(#?,#?\\right)\\left[\\left(1,0\\right),\\left(0,1\\right)\\right]', 'Df\\left(X\\right)\\left[H\\right]', 'D_{H}f\\left(X\\right)', 'D\\left(X\\mapsto #?\\right)', 'D\\left(A^{-1}\\right)\\left[H\\right]', 'D\\det\\left(A\\right)\\left[H\\right]'],
        },
      ],
      [
        { ...key('{⋮', '\\begin{cases}#? & #?\\\\ #? & \\text{otherwise}\\end{cases}', '場合分け（値 & 条件）。長押しで、欠測 NA（値の無い所。使う計算は「決まらない」になる）'), variants: ['\\mathrm{NA}'] },
        key('±', '\\pm', 'プラスマイナス（両方の符号を描く）'),
        key('∞', '\\infty', '無限大（積分の端・区間の端）'),
        key('…', '\\ldots', 'くり返しの省略（[1, 2, …, 10]・1 + 2 + ⋯ + n・√(2 + √(2 + ⋯))・成分を並べた (1, 2, …, 16)）'),
        key('x°', '#@^{\\circ}', '度'),
        key('f∘g', '\\circ', '関数の合成'),
        // 関数・点・集合・関係を取る定義（文書 29）は、長押しの候補に
        {
          ...key('f(x)=', 'f\\left(x\\right)=#?', '関数の定義（長押しで、関数を取る T(f, x)・関数を返す D(f)(x)・点の条件で決まる集合 B(d, c, r)・名前の無い関数 x ↦ 式・空けた引数 d(·, c)・関数を写す作用素 Tf(x)（下の行で T sin と使う）・元の像を並べた写像 a ↦ 1, b ↦ 2）'),
          variants: [
            'T\\left(f,x\\right)=#?',
            'D\\left(f\\right)\\left(x\\right)=#?',
            'B\\left(d,c,r\\right)=\\left\\{p\\mid d\\left(p,c\\right)<r\\right\\}',
            'x\\mapsto #?',
            'd\\left(\\cdot,#?\\right)',
            'Tf\\left(x\\right)=#?',
            'f\\colon a\\mapsto #?,\\ b\\mapsto #?',
          ],
        },
        // 性質だけで決めた写像（文書 35 の DT3）: 続けて押すと、線型・入れ替え・値の 3 行になる
        {
          ...key('D(u,v)', 'D\\left(au+bv,w\\right)=a\\,D\\left(u,w\\right)+b\\,D\\left(v,w\\right)', '性質だけで決める写像。式を書かずに、線型・入れ替え・値の行を並べると、D の式が導かれる（長押しで、入れ替えると符号が変わる D(u,v)=−D(v,u)・同じなら 0・値 D(e₁,e₂)=1・大きさの宣言 D: ℝ²×ℝ²→ℝ・引数 1 つの線型 T）'),
          variants: [
            'D\\left(u,v\\right)=-D\\left(v,u\\right)',
            'D\\left(u,u\\right)=0',
            'D\\left(e_1,e_2\\right)=#?',
            'D\\colon\\mathbb{R}^2\\times\\mathbb{R}^2\\to\\mathbb{R}',
            'T\\left(au+bv\\right)=a\\,T\\left(u\\right)+b\\,T\\left(v\\right)',
          ],
        },
        // ダランベール演算子（文書 21 の RD14。2 段目は 8 個なので 3 段目の終わりに）
        key('□u', '\\Box #?', 'ダランベール演算子 □u = (1/c²)∂²u/∂t² − ∇²u（中身は式か、定義した関数 f(x, y, t)。c は名前 c で、定義が無ければスライダー）'),
      ],
    ],
  },
  {
    // 積分を、範囲の次元で並べる: 1 段目は 1 次元（区間 → 曲線）、2 段目は 2 次元（平面の領域 → 曲面）、3 段目は 3 次元（空間の領域）。
    // 線積分・面積分は、定積分・2 重積分の範囲（まっすぐな区間・平らな領域）を、曲がった曲線・曲面に広げたもの。
    // どの積分も、被積分関数がスカラー場 f（長さ・面積・体積で足す）か、ベクトル場 F（接線・法線の成分を足す。向きに依る）かの 2 通り。
    // 範囲 C・S・D・V は式の下の欄に、集合 {(x, y) | x² + y² = 1} でも、媒介変数表示 {(cos t, sin t) | 0 ≤ t ≤ 2π} でも書ける
    title: '積分',
    rows: [
      [
        key('∫ₐᵇ', '\\int_{#?}^{#?}#?\\,dx', '定積分 ∫_a^b f dx（区間 [a, b] の上の積分。1 次元の範囲）'),
        { ...key('∫_A', '\\int_{#?}#?\\,dx', '範囲を下に書く積分（下の枠に [0,1]・0≤x≤1・x²<2・[0,1]∪[2,3]・集合の名前 A。長押しで ∬・∭ と、重なりを 1 回だけ数える ∬_{A∪B}）'), variants: ['\\int_{x\\in #?}#?\\,dx', '\\iint_{A\\cup B}#?\\,dA', '\\iint_{#?}#?\\,dx\\,dy', '\\iiint_{#?}#?\\,dx\\,dy\\,dz'] },
        key('∫dx', '\\int #?\\,dx', '不定積分（微分すると被積分関数になる関数の集合。F(x) = ∫ … dx と名前を付け、F(0) = 1 の行で定数を決められる）'),
        {
          ...key('∫_C f ds', '\\int_{C}#?\\,ds', 'スカラー場の線積分 ∫_C f ds = ∫_a^b f(r(t)) |r′(t)| dt（弧長についての積分。f = 1 なら C の長さ。C は式の下の欄に書く。長押しで ∮）'),
          variants: ['\\oint_{C}#?\\,ds'],
        },
        {
          ...key('∫_C F·dr', '\\int_{C}#?\\cdot d\\mathbf{r}', 'ベクトル場の線積分 ∫_C F · dr = ∫_a^b F(r(t)) · r′(t) dt（接線成分の積分。C の向きで符号が変わる。F は (P, Q, R) か、定義したベクトル場 F⃗。長押しで ∮・端の 2 点だけの形・法線の形 F · n ds）'),
          variants: ['\\oint_{C}#?\\cdot d\\mathbf{r}', '\\int_{(0,0)}^{(1,1)}#?\\cdot d\\mathbf{r}', '\\oint_{C}#?\\cdot\\vec{n}\\,ds'],
        },
        key('∮_C F·dr', '\\oint_{C}#?\\cdot d\\mathbf{r}', '閉じた曲線の上のベクトル場の線積分 ∮_C F · dr（計算は ∫ と同じ。平面ならグリーンの定理で ∬_D (Q_x − P_y) dA と等しい）'),
        { ...key('∫dx+dy', '\\int_{C}#?\\,dx+#?\\,dy', '座標についての線積分 ∫_C P dx + Q dy = ∫_a^b (P x′(t) + Q y′(t)) dt（(P, Q) · dr と同じ。向きに依る）。長押しで、範囲に等式をじかに書く形・分母でまとめた形。形式 ω や dω・∧ は「微分形式」の頁'), variants: ['\\oint_{x^2+y^2=1}#?\\,dx+#?\\,dy', '\\oint_{C}\\frac{#?\\,dx+#?\\,dy}{#?}'] },
      ],
      [
        key('∬_D f dA', '\\iint_{D}#?\\,dA', '2 重積分 ∬_D f dA（平面の領域 D の上の積分。D を媒介変数で書くと変数変換 |det J| du dv になる）'),
        {
          ...key('∬_S f dS', '\\iint_{S}#?\\,dS', 'スカラー場の面積分 ∬_S f dS = ∬ f(r(u, v)) |r_u × r_v| du dv（面積についての積分。f = 1 なら S の面積。S は式の下の欄に書く。長押しで ∯）'),
          variants: ['\\oiint_{S}#?\\,dS'],
        },
        {
          ...key('∬_S F·dS', '\\iint_{S}#?\\cdot d\\mathbf{S}', 'ベクトル場の面積分 ∬_S F · dS = ∬ F(r(u, v)) · (r_u × r_v) du dv（法線成分の積分。法線の向きで符号が変わる。長押しで ∯）'),
          variants: ['\\oiint_{S}#?\\cdot d\\mathbf{S}'],
        },
        key('∯_S F·dS', '\\oiint_{S}#?\\cdot d\\mathbf{S}', '閉じた曲面の上のベクトル場の面積分 ∯_S F · dS（計算は ∬ と同じ。外向きの法線なら、ガウスの発散定理で ∭_V ∇ · F dV と等しい）'),
        key('∬ f dx dy', '\\iint_{S}#?\\,dx\\,dy', '座標についての面積分 ∬_S f dx dy = ∬ f (r_u × r_v)_z du dv（曲面を xy 平面に映した、符号付きの面積で積分する。向きに依る）'),
      ],
      [
        {
          ...key('∭_V f dV', '\\iiint_{V}#?\\,dV', '3 重積分（体積分）∭_V f dV（空間の領域 V の上の積分。f = 1 なら V の体積。V を媒介変数で書くと |det J| du dv dw。長押しで、4 重積分 ∫ f dx dy dz dw・番号の変数の 5 重積分 ∫ f dx₁⋯dx₅・w だけの積分 ∫_{x²+y²+w²≤4} f dw（x と y の関数になる））'),
          variants: ['\\int_{x^2+y^2+z^2+w^2\\le4}#?\\,dx\\,dy\\,dz\\,dw', '\\int_{x_1^2+\\cdots+x_5^2\\le1}#?\\,dx_1\\cdots dx_5', '\\int_{x^2+y^2+w^2\\le4}#?\\,dw'],
        },
        key('∭∇·F dV', '\\iiint_{V}\\nabla\\cdot #?\\,dV', '発散の体積分 ∭_V ∇ · F dV（ガウスの発散定理で、V の境界の面の外向きの面積分 ∯ F · dS と等しい）'),
        key('f=', 'f\\left(x,y,z\\right)=#?', 'スカラー場の定義 f(x, y, z) = …（積分の中で f と書ける）'),
        key('F⃗=', '\\vec{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)', 'ベクトル場の定義 F⃗(x, y, z) = (P, Q, R)（積分の中で F⃗ と書ける。ふつうの f・F とは別の名前）'),
        { ...key('∇f', '\\nabla #?', '勾配 ∇f（スカラー場からベクトル場。∫_C ∇f · dr = f(終点) − f(始点)。長押しで点での勾配 ∇f(p)。点は (1,2)・名前・式のどれでもよい）'), variants: ['\\nabla f\\left(#?\\right)'] },
        key('∇·F', '\\nabla\\cdot #?', '発散 ∇ · F（ベクトル場からスカラー場）'),
        key('∇×F', '\\nabla\\times #?', '回転 ∇ × F（ストークスの定理: ∬_S (∇ × F) · dS = ∮_{∂S} F · dr）'),
      ],
    ],
  },
  {
    // 積分の範囲（式の下の欄）の書き方: 集合の書き方（等式・不等式）と、媒介変数表示。どの積分にも、どちらでも書ける
    title: '範囲',
    rows: [
      [
        key('{(x,y)|}', '\\left\\{\\left(x,y\\right)\\mid #?\\right\\}', '平面の集合 {(x, y) | 条件}（不等式なら領域、等式 x² + y² = 1 なら曲線）'),
        key('{(x,y,z)|}', '\\left\\{\\left(x,y,z\\right)\\mid #?\\right\\}', '空間の集合 {(x, y, z) | 条件}（不等式なら立体、等式 1 つなら曲面、等式 2 つなら曲線）'),
        key('F=0', '\\left\\{\\left(x,y\\right)\\mid #?=#?\\right\\}', '等式で書いた平面の曲線 {(x, y) | F = G}（線積分の向きは、F < G の側を左に見る向き）'),
        key('F=0₃', '\\left\\{\\left(x,y,z\\right)\\mid #?=#?\\right\\}', '等式で書いた曲面 {(x, y, z) | F = G}（法線は、F − G が増える向き。球面 x² + y² + z² = 1 なら外向き）'),
        key('[a,b]×[c,d]', '\\left[#?,#?\\right]\\times\\left[#?,#?\\right]', '区間の直積（長方形）'),
      ],
      [
        key('r(t)', '\\left\\{\\left(#?,#?\\right)\\mid #?\\le t\\le #?\\right\\}', '媒介変数表示の平面の曲線 {(x(t), y(t)) | a ≤ t ≤ b}（向きは t が増える向き）'),
        key('r(t)₃', '\\left\\{\\left(#?,#?,#?\\right)\\mid #?\\le t\\le #?\\right\\}', '媒介変数表示の空間の曲線 {(x(t), y(t), z(t)) | a ≤ t ≤ b}'),
        key('r(u,v)', '\\left\\{\\left(#?,#?,#?\\right)\\mid #?\\le u\\le #?,#?\\le v\\le #?\\right\\}', '媒介変数表示の曲面 {r(u, v) | 範囲}（法線の向きは r_u × r_v）'),
        key('r(r,θ)', '\\left\\{\\left(r\\cos\\theta,r\\sin\\theta\\right)\\mid 0\\le r\\le #?,0\\le\\theta\\le 2\\pi\\right\\}', '極座標で書いた平面の領域（2 重積分の変数変換。dA = r dr dθ）'),
        key('r(u,v,w)', '\\left\\{\\left(#?,#?,#?\\right)\\mid #?\\le u\\le #?,#?\\le v\\le #?,#?\\le w\\le #?\\right\\}', '媒介変数表示の立体 {r(u, v, w) | 範囲}（3 重積分の変数変換。dV = |det J| du dv dw）'),
      ],
      [
        key('円', '\\left\\{\\left(\\cos t,\\sin t\\right)\\mid 0\\le t\\le 2\\pi\\right\\}', '単位円（媒介変数表示。反時計回り）'),
        key('円=', '\\left\\{\\left(x,y\\right)\\mid x^{2}+y^{2}=1\\right\\}', '単位円（等式。反時計回り）'),
        key('球面', '\\left\\{\\left(\\sin u\\cos v,\\sin u\\sin v,\\cos u\\right)\\mid 0\\le u\\le\\pi,0\\le v\\le 2\\pi\\right\\}', '単位球面（媒介変数表示。法線は外向き）'),
        key('球面=', '\\left\\{\\left(x,y,z\\right)\\mid x^{2}+y^{2}+z^{2}=1\\right\\}', '単位球面（等式。法線は外向き）'),
        key('球', '\\left\\{\\left(x,y,z\\right)\\mid x^{2}+y^{2}+z^{2}\\le 1\\right\\}', '単位球（不等式で書いた立体）'),
        key('円板', '\\left\\{\\left(x,y\\right)\\mid x^{2}+y^{2}\\le 1\\right\\}', '単位円板（不等式で書いた平面の領域）'),
      ],
    ],
  },
  {
    title: 'ベクトル',
    rows: [
      [
        key('(a,b)', '\\left(#?,#?\\right)', '2 成分のベクトル'),
        key('(a,b,c)', '\\left(#?,#?,#?\\right)', '3 成分のベクトル'),
        key('a·b', '\\cdot', '内積（スカラーなら掛け算）'),
        { ...key('a×b', '\\times', '外積 a × b（数どうしなら掛け算、集合どうしなら直積 A × B）。長押しで u ∧ v（平面なら符号つきの面積、空間なら 3 成分）'), variants: ['\\wedge'] },
        key('|a|', '\\left|#0\\right|', 'ベクトルの大きさ（スカラーなら絶対値）'),
        key('∠(u,v)', '\\angle\\left(#?,#?\\right)', '2 つのベクトルのなす角'),
        // ヤコビ行列と変数変換の倍率（文書 30 の DF14）
        {
          ...key('J_F', 'J_{#?}\\left(#?,#?\\right)', 'ヤコビ行列 J_F(u, v)（F(u,v) = (…) と決めた関数の、偏微分を並べた行列。長押しで行列式 det J_F・行列の形の ∂F/∂(u,v)・2 階の偏微分を並べたヘッセ行列 H_f）'),
          variants: ['H_{#?}\\left(#?,#?\\right)', '\\left|\\det J_{#?}\\left(#?,#?\\right)\\right|', '\\frac{\\partial #?}{\\partial\\left(u,v\\right)}'],
        },
        key('∂(x,y)/∂(u,v)', '\\frac{\\partial\\left(#?,#?\\right)}{\\partial\\left(u,v\\right)}', 'ヤコビアン ∂(x, y)/∂(u, v)（変数変換で面積が何倍になるか。上には u, v の式か、X(u,v) = … と決めた関数の名前を書く）'),
      ],
      [
        { ...key('∇f', '\\nabla #?', '勾配 grad。長押しで、未定乗数の行 ∇f = λ∇g, g = 0（条件の曲線の上で、f の等高線が触れる点と λ）'), variants: ['\\nabla f=\\lambda\\nabla g,\\ g\\left(x,y\\right)=0'] },
        key('∇·F', '\\nabla\\cdot #?', '発散 div'),
        key('∇×F', '\\nabla\\times #?', '回転 rot'),
        key('∇²f', '\\nabla^{2}#?', 'ラプラシアン'),
        key('F⃗=', '\\vec{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)', 'ベクトル場の定義 \\vec{F}(x, y, z) = (P, Q, R)（ベクトルの名前 F は、ふつうの f・F とは別の名前）'),
        key('∭∇·F', '\\iiint_{V}\\nabla\\cdot #?\\,dV', '発散の体積分 ∭_V ∇ · F dV（V は式の下の欄に書く。ガウスの発散定理で、V の境界の面の外向きの面積分 ∯ F · dS と等しい）'),
        { ...key('⊥', '\\perp', '直交 u ⊥ v（u · v = 0。A・B が部分空間の名前なら、どの元どうしも直交するか。長押しで直交補空間 A^⊥）'), variants: ['#@^{\\perp}'] },
        key('∥', '\\parallel', '平行 u ∥ v（u × v = 0）'),
      ],
      [
        key('(⋮⋮)', '\\begin{pmatrix}#? & #?\\\\ #? & #?\\end{pmatrix}', '2×2 の行列（大きさは、行列の中で出る帯・Enter・カンマで変える）'),
        key('(⋮⋮⋮)', '\\begin{pmatrix}#? & #? & #?\\\\ #? & #? & #?\\\\ #? & #? & #?\\end{pmatrix}', '3×3 の行列'),
        key('|⋮⋮|', '\\begin{vmatrix}#? & #?\\\\ #? & #?\\end{vmatrix}', '行列式（1 行にそれだけなら、列ベクトルが張る平行四辺形・平行六面体）'),
        key('det', '\\det', '行列式'),
        key('Aᵀ', '#@^{T}', '転置'),
        key('A⁻¹', '#@^{-1}', '逆行列'),
        key('ker', '\\ker', '零空間 ker A（1 行にそれだけなら、点・直線・平面）'),
        // 張る空間 span{v₁, v₂}（文書 23 の ST4）は Im の長押し
        { ...key('Im', '\\operatorname{Im}', '像 Im A（列ベクトルが張る空間。長押しでベクトルを並べた span{v₁, v₂}）'), variants: ['\\operatorname{span}\\left\\{#?\\right\\}'] },
        key('v⃗', '\\vec{#@}', '直前の文字をベクトルの名前にする（v の後に押すと \\vec{v}。v とは別の名前）'),
      ],
    ],
  },
  {
    // 微分の仲間（文書 41 の CG2・CG4・RD15 の差分）。1 段目は分数階・q・片側・劣微分、2 段目は番号や幅で引く差分、3 段目は汎関数・超関数・形状・距離・シュワルツ
    title: '微分の種類',
    rows: [
      [
        { ...key('D½', 'D^{1/2}#?', '分数階の微分 D^{1/2}（1/2 回の微分。長押しで、カプートの ᶜD^{1/2}・始まりの点 a と階数 α を書く形）'), variants: ['{}^{C}D^{1/2}#?', '{}_{#?}D_{x}^{\\alpha}#?'] },
        key('I½', 'I^{1/2}#?', '分数階の積分 I^{1/2}（2 回続けると、通常の積分）'),
        key('D_q', 'D_{q}#?', 'q 微分 (f(qx) − f(x))/((q − 1)x)'),
        key('fᐃ', 'f^{\\Delta}\\left(#?\\right)', '時間尺度の微分 f^Δ（とびとびの点の集合 𝕋 の上の微分）'),
        { ...key('D₊f', 'D_{+}f\\left(#?\\right)', '右からの微分係数 D₊f(a)（長押しで、上極限で決める D⁺f(a)）'), variants: ['D^{+}f\\left(#?\\right)'] },
        key('D₋f', 'D_{-}f\\left(#?\\right)', '左からの微分係数 D₋f(a)'),
        key("f′(a+0)", "f'\\left(#?+0\\right)", '導関数の右からの極限 f′(a+0)（右からの微分係数とは別）'),
        { ...key('∂f(a)', '\\partial f\\left(#?\\right)', '劣微分 ∂f(a)（下から支える直線の傾きの集合。長押しで、2 変数・クラークの ∂_C f(a)・余微分 D^*f(a)(v)）'), variants: ['D^{*}f\\left(#?\\right)\\left(#?\\right)', '\\partial f\\left(#?,#?\\right)', '\\partial_{C}f\\left(#?\\right)'] },
      ],
      [
        { ...key('Δₓ', '\\Delta_{x}#?', '前進差分 f(x+h) − f(x)（幅は Δ_{x, h}。長押しで、数列の差分 Δaₙ・k 階の差分 Δᵏf(0)・ずらし Eaₙ）'), variants: ['\\Delta a_{n}', '\\Delta^{#?}f\\left(0\\right)', 'Ea_{n}'] },
        { ...key('∇ₓ', '\\nabla_{x}#?', '後退差分 f(x) − f(x−h)（長押しで、数列の後退差分 ∇aₙ と 2 階の ∇²aₙ）'), variants: ['\\nabla a_{n}', '\\nabla^{2}a_{n}'] },
        { ...key('δₓ', '\\delta_{x}#?', '中心差分 f(x+h/2) − f(x−h/2)（長押しで、番号が同じなら 1・違えば 0 のクロネッカーの δ_{mn}）'), variants: ['\\delta_{mn}'] },
        key('n^k̲', '#@^{\\underline{#?}}', '下降階乗 n(n−1)⋯（差分で、べきの代わりになる。(n)_r とも書ける）'),
        { ...key('[n]_q', '\\left[#?\\right]_{q}', 'q 数 [n]_q = 1 + q + ⋯ + q^{n−1}（長押しで、q 階乗 [n]_q!）'), variants: ['\\left[#?\\right]_{q}!'] },
      ],
      [
        {
          ...key('δJ/δu', '\\frac{\\delta J}{\\delta u}', '汎関数の微分 δJ/δu（J(u) = ∫ L dx の行と一緒に。2 変数の u なら J(u) = ∬ L dA。長押しで、向き h の微分 DJ(u)[h]）'),
          variants: ['DJ\\left(u\\right)\\left[h\\right]'],
        },
        key('⟨Dδ,φ⟩', '\\left\\langle D\\delta,\\varphi\\right\\rangle', '超関数の微分を、試す関数 φ に当てた値'),
        key('H′=δ', "H'=\\delta", '階段関数の微分は、デルタ（超関数の等式）'),
        key('dJ(Ω)[V]', 'dJ\\left(\\Omega\\right)\\left[V\\right]', '形状微分 dJ(Ω)[V]（領域 Ω を場 V の向きに動かしたときの J の変わり方。J(D) = ∬_D g dA・Ω = {(x, y) | …}・V(x, y) = (…) の行と一緒に）'),
        key('|γ′|(t)', '\\left|\\dot{\\gamma}\\right|\\left(#?\\right)', '距離微分 |γ̇|(t)（曲線 γ の点の動く速さ。lim |γ(s) − γ(t)| / |s − t|）'),
        { ...key('{f,x}', '\\left\\{f,x\\right\\}', 'シュワルツ微分 {f, x} = f‴/f′ − (3/2)(f″/f′)²（1 次分数の関数なら 0。長押しで S(f)(x)）'), variants: ['S\\left(f\\right)\\left(x\\right)'] },
      ],
    ],
  },
  {
    // 微分形式（文書 39）。1 段目は形式を作って値を取る、2 段目は長さの測り方が要るもの、3 段目は積分と範囲、4 段目は判定と複素の形式
    title: '微分形式',
    rows: [
      [
        { ...key('ω=', '\\omega=#?\\,dx+#?\\,dy', '微分形式 ω = P dx + Q dy（長押しで、2 次の形式 ω = f dx∧dy）'), variants: ['\\omega=#?\\,dx\\wedge dy'] },
        { ...key('dω', 'd\\omega', '外微分 dω（(Q_x − P_y) dx∧dy。長押しで、行列を係数に持つ形式 A = (…) と、その曲率 dA + A∧A・枠を替えた形 g⁻¹Ag + g⁻¹dg）'), variants: ['A=\\begin{pmatrix}0&#?\\,dx\\\\#?\\,dy&0\\end{pmatrix}', 'dA+A\\wedge A', 'g^{-1}Ag+g^{-1}\\,dg'] },
        key('dx∧dy', '#?\\,dx\\wedge dy', '向きのある面積の形式 dx∧dy（入れ替えると符号が変わる）'),
        key('⊗', '#?\\otimes#?', 'テンソル積 α ⊗ β'),
        { ...key('ω_p(v)', '\\omega_{#?}\\left(#?\\right)', '点 p で、ベクトル v を入れた値（図は、矢印が横切る線の本数。長押しで、2 本を入れた値 (dx∧dy)(u, v)。図は平行四辺形）'), variants: ['\\left(dx\\wedge dy\\right)\\left(#?,#?\\right)'] },
        key('F*ω', 'F^{\\ast}\\left(#?\\right)', '写像 F での引き戻し F^*ω'),
        { ...key('ι_X', '\\iota_{X}\\left(#?\\right)', '1 つ目にベクトル場 X を入れる ι_X ω（長押しで、X⌟ω の書き方）'), variants: ['X\\lrcorner\\omega'] },
        { ...key('𝓛_X', '\\mathcal{L}_{X}\\omega', 'X の流れに沿った変化 𝓛_X ω（長押しで、2 つの場のずれ [X, Y]）'), variants: ['\\left[X,Y\\right]'] },
      ],
      [
        key('g=', 'g=dx^2+dy^2', '長さの測り方（計量）の行 g = dx² + dy²（⋆・♭・♯・δ・Δ_H は、これで決まる）'),
        key('⋆ω', '\\star\\omega', '星 ⋆ω（直角な向きの形式）'),
        { ...key('⟨α,β⟩', '\\left\\langle\\alpha,\\beta\\right\\rangle', '形式どうしの内積（長押しで、計量 h の名前つき ⟨α, β⟩_h）'), variants: ['\\left\\langle\\alpha,\\beta\\right\\rangle_{h}'] },
        key('vol', '\\operatorname{vol}', '計量で決まる体積の形式'),
        { ...key('X♭', 'X^{\\flat}', 'ベクトル場を 1 次の形式に X^♭（長押しで、計量 h の名前つき X^{♭_h}）'), variants: ['X^{\\flat_{h}}'] },
        { ...key('ω♯', '\\omega^{\\sharp}', '1 次の形式をベクトル場に ω^♯（長押しで、計量 h の名前つき ω^{♯_h}）'), variants: ['\\omega^{\\sharp_{h}}'] },
        key('δω', '\\delta\\omega', '余微分 δω（発散の仲間）'),
        key('Δ_H', '\\Delta_{H}\\omega', 'ホッジのラプラス Δ_H ω = dδω + δdω'),
      ],
      [
        { ...key('∮_∂D ω', '\\oint_{\\partial D}\\omega', '縁の上の積分 ∮_{∂D} ω（長押しで、4 次元の箱の縁 ∂[0,1]⁴ の上・集合の和の縁 ∂(D∪E)・ストークスの定理・縁の縁 ∂(∂M) = 0）'), variants: ['\\int_{\\partial\\left[0,1\\right]^{4}}#?', '\\oint_{\\partial\\left(D\\cup E\\right)}\\omega', '\\int_{\\partial M}\\omega=\\int_{M}d\\omega', '\\partial\\left(\\partial M\\right)=0'] },
        key('∫_D dω', '\\int_{D}d\\omega', '中の積分 ∫_D dω（ストークスの定理で、縁の積分と等しい）'),
        { ...key('∫_{C₁−C₂}', '\\int_{C_1-C_2}#?', '範囲の足し引き C₁ − C₂ の上の積分（引いた曲線は逆向き。長押しで、K = γ₁ − 2γ₂ と名前を付ける）'), variants: ['K=\\gamma_1-2\\gamma_2'] },
      ],
      [
        key('閉形式', '#?\\text{ は閉形式}', 'dω = 0 かを調べる文'),
        key('完全形式', '#?\\text{ は完全形式}', 'ω = dη となる η があるかを調べる文（あれば η の式も出る）'),
        key('H¹', '\\dim H^1_{\\mathrm{dR}}\\left(#?\\right)', 'ド・ラームのコホモロジーの次元 = 穴の数（範囲を入れる）'),
        { ...key('∂f', '\\partial #?', '複素の形式 ∂f = (∂f/∂z) dz（長押しで、∂f/∂z̄・dz∧dz̄）'), variants: ['\\frac{\\partial #?}{\\partial\\bar{z}}', '#?\\,dz\\wedge d\\bar{z}'] },
        key('∂̄f', '\\bar{\\partial}#?', '複素の形式 ∂̄f = (∂f/∂z̄) dz̄（0 なら正則）'),
      ],
    ],
  },
  {
    title: '方程式',
    rows: [
      [
        key("x′=", "x'=#?", '常微分方程式 x′ = …（行ごとに , で並べると連立。独立変数は t）'),
        key('ẋ', '\\dot{#0}', '時間の導関数 ẋ'),
        key('ẍ', '\\ddot{#0}', '2 階の時間の導関数 ẍ'),
        key('dx/dt', '\\frac{dx}{dt}', '導関数 dx/dt'),
        { ...key("y″", "y''", '2 階の導関数（y″ + y = 0 は 1 本の常微分方程式。長押しで、範囲と始めの値を書いた 1 階の方程式 y′ = …, y(0) = …, 0 ≤ x ≤ …）'), variants: ["y'=#?,\\ y\\left(0\\right)=#?,\\ 0\\le x\\le#?"] },
        // 評価 F|_a^b・[F]_a^b（文書 21 の RD7）は長押しに
        {
          ...key('f|ₓ', '\\left.#?\\right|_{x=#?}', '点での値（x に指定した値を代入する。長押しで評価 F|_a^b・[F]_a^b = F(b) − F(a)）'),
          variants: ['\\left.#?\\right|_{#?}^{#?}', '\\left[#?\\right]_{#?}^{#?}'],
        },
      ],
      [
        { ...key('∃', '\\exists a\\in\\left[#?,#?\\right],', '存在する（a を範囲で動かした和。2D の x, y の多項式の族は境目が正確、ほかは近似が混ざる。長押しで開いた範囲 (a, b)・有限の集合・整数）'), variants: ['\\exists a\\in\\left(#?,#?\\right),', '\\exists k\\in\\left\\{#?,#?\\right\\},', '\\exists n\\in\\mathbb{Z},'] },
        { ...key('∀', '\\forall a\\in\\left[#?,#?\\right],', '任意の（不等式だけ。近似。長押しで開いた範囲 (a, b)・有限の集合・整数）'), variants: ['\\forall a\\in\\left(#?,#?\\right),', '\\forall k\\in\\left\\{#?,#?\\right\\},', '\\forall n\\in\\mathbb{Z},'] },
        { ...key('max_t', '\\max_{t\\in\\left[#?,#?\\right]}#?', '範囲での最大（ほかの文字によって変わるときは場合分けの式。式で決まらなければ 64 等分の点での近似。長押しで開いた範囲 (a, b)・ℝ）'), variants: ['\\max_{t\\in\\left(#?,#?\\right)}#?', '\\max_{t\\in\\mathbb{R}}#?'] },
        { ...key('min_t', '\\min_{t\\in\\left[#?,#?\\right]}#?', '範囲での最小（長押しで開いた範囲 (a, b)・ℝ・2 つ重ねた min max。端でだけ近づくなら「最小値は無い」と出る）'), variants: ['\\min_{t\\in\\left(#?,#?\\right)}#?', '\\min_{t\\in\\mathbb{R}}#?', '\\min_{x\\in\\left[#?,#?\\right]}\\max_{y\\in\\left[#?,#?\\right]}#?'] },
      ],
    ],
  },
  {
    title: '数論',
    rows: [
      [
        key('mod', '\\bmod', 'a mod b（余り）'),
        key('≡', '\\equiv', '合同 a ≡ b（\\pmod{n} を後ろに付ける）'),
        key('(mod n)', '\\pmod{#?}', '合同の法'),
        key('gcd', '\\gcd\\left(#?,#?\\right)', '最大公約数'),
        key('a⁻¹ mod m', '\\operatorname{modinv}\\left(#?,#?\\right)', '合同式の逆元 modinv(a, m)'),
        key('d∣n', '\\mid', '割り切る d ∣ n'),
        {
          ...key('disc', '\\operatorname{disc}\\left(#?\\right)', '多項式の判別式 disc(x³ + ax + b)（係数は文字のままでよい。長押しで、文字を書いた判別式 disc_x・2 つの多項式の終結式 Res(f, g)・特異点の集合 Sing(f)・𝔽₅[x] の中の形式微分・体 𝔽₇ の演算の表）'),
          variants: ['\\operatorname{disc}_{x}\\left(#?\\right)', '\\operatorname{Res}\\left(#?,#?\\right)', '\\operatorname{Sing}\\left(#?\\right)', '\\left(#?\\right)^{\\prime}\\text{ in }\\mathbb{F}_{5}[x]', '\\operatorname{table}\\left(\\mathbb{F}_{7}\\right)'],
        },
      ],
      // 数論の関数（文書 36 の RG3）。長押しは、どんな式でも使える長い名前
      [
        { ...key('φ(n)', '\\operatorname{totient}\\left(#?\\right)', 'オイラーの φ 関数（n 以下で n と互いに素な数の個数。長押しで、教科書の書き方 φ(n)）'), variants: ['\\varphi\\left(#?\\right)'] },
        { ...key('μ(n)', '\\operatorname{moebius}\\left(#?\\right)', 'メビウスの関数 μ(n)（長押しで、教科書の書き方 μ(n)）'), variants: ['\\mu\\left(#?\\right)'] },
        { ...key('Λ(n)', '\\operatorname{mangoldt}\\left(#?\\right)', 'マンゴルトの関数 Λ(n)（p のべきなら log p。長押しで、教科書の書き方 Λ(n)）'), variants: ['\\Lambda\\left(#?\\right)'] },
        { ...key('σₖ(n)', '\\sigma_{#?}\\left(#?\\right)', '約数の k 乗の和 σ_k(n)（長押しで、divisorSigma(k, n)）'), variants: ['\\operatorname{divisorSigma}\\left(#?,#?\\right)'] },
      ],
      [
        { ...key('d(n)', 'd\\left(#?\\right)', '約数の個数 d(n)（長押しで、同じ意味の τ(n)）'), variants: ['\\tau\\left(#?\\right)'] },
        { ...key('ω(n)', '\\operatorname{primeomega}\\left(#?\\right)', '違う素因数の個数 ω(n)（長押しで、教科書の書き方 ω(n)）'), variants: ['\\omega\\left(#?\\right)'] },
        { ...key('Ω(n)', '\\operatorname{primebigomega}\\left(#?\\right)', '重ねて数えた素因数の個数 Ω(n)（長押しで、教科書の書き方 Ω(n)）'), variants: ['\\Omega\\left(#?\\right)'] },
        {
          ...key('素数?', '\\operatorname{isprime}\\left(#?\\right)', '素数判定（素数なら 1、そうでなければ 0。長押しで、x 以下の素数の個数・ルジャンドルの記号・ヤコビの記号）'),
          variants: ['\\pi_{\\mathbb{P}}\\left(#?\\right)', '\\left(\\frac{#?}{#?}\\right)_{\\mathrm{L}}', '\\left(\\frac{#?}{#?}\\right)_{\\mathrm{J}}'],
        },
      ],
      [
        key('C(n,k)', '\\binom{#?}{#?}', '二項係数'),
        { ...key('S(n,k)', '\\operatorname{stirling}\\left(#?,#?\\right)', '第 2 種スターリング数（長押しで、第 1 種〈符号なし〉）'), variants: ['\\operatorname{stirlingFirst}\\left(#?,#?\\right)'] },
        key('(n)ᵣ', '\\left(#?\\right)_{#?}', '下降階乗 (n)_r = n(n−1)⋯(n−r+1)（上昇階乗は特殊関数の pochhammer）'),
        // 有限の群（文書 42 の ST5）
        {
          ...key('⟨a⟩', '\\left\\langle#?\\right\\rangle', '群の元 a が生成する部分群（G = ℤ/12ℤ の行の下か、置換 ⟨(1 2), (1 2 3)⟩。長押しで、2 つの元・位数 ord(a)・部分群の全体 Sub(G)・群 A_n・D_n・Q_8）'),
          variants: ['\\left\\langle#?,#?\\right\\rangle', '\\operatorname{ord}\\left(#?\\right)', '\\operatorname{Sub}\\left(#?\\right)', 'A_{#?}', 'D_{#?}', 'Q_8'],
        },
        { ...key('H⊴G', '\\trianglelefteq', '正規部分群 H ⊴ G（どの g でも gHg⁻¹ = H か。長押しで、部分群 H ≤ G・正規でない・共役 gHg⁻¹・同型 ≅）'), variants: ['\\le', '\\ntrianglelefteq', '#?H#?^{-1}', '\\cong'] },
        { ...key('G/H', 'G/H', '剰余類 gH の全体 G/H（長押しで、個数 [G:H]・1 つの剰余類 a + H・{gH | g ∈ G}・右の {Hg | g ∈ G}）'), variants: ['\\left[G:H\\right]', '#?+H', '\\left\\{gH\\mid g\\in G\\right\\}', '\\left\\{Hg\\mid g\\in G\\right\\}'] },
        { ...key('ker f', '\\ker f', '準同型 f の核（長押しで、像 im f・有限の群の間の写像の宣言 f: ℤ/nℤ → ℤ/mℤ。決め方 f(x) = … は別の行に）'), variants: ['\\operatorname{im}f', 'f\\colon\\mathbb{Z}/#?\\mathbb{Z}\\to\\mathbb{Z}/#?\\mathbb{Z}'] },
        { ...key('Z(G)', 'Z\\left(G\\right)', '群 G の中心（どの元とも交換する元。長押しで、中心化群 C_G(a)・正規化群 N_G(H)・交換子の群 [G, G]・共役類 Cl(a)）'), variants: ['C_G\\left(#?\\right)', 'N_G\\left(#?\\right)', '\\left[G,G\\right]', '\\operatorname{Cl}\\left(#?\\right)'] },
        { ...key('G↷X', '\\curvearrowright', '群 G が集合 X に作用する宣言 G ↷ X（決め方 g·x = … は別の行に。長押しで、軌道 G·x・固定群 G_x・動かない点 X^g・軌道の全体 X/G）'), variants: ['G\\cdot#?', '\\operatorname{Stab}\\left(#?\\right)', 'X^{#?}', 'X/G'] },
      ],
    ],
  },
  {
    title: '漸化式',
    rows: [
      [
        { ...key('aₙ₊₁', 'a_{n+1}=#?', '数列の漸化式（初項は a_0 = … の行。長押しで、番号と段の 2 つの漸化式 u_i^{(0)} = …・u_i^{(k+1)} = … の 2 行と、i ∈ ℤ/nℤ。番号 2 つの表 c_{i+1,j+1} = … と、その初めの値）'), variants: ['c_{i+1,j+1}=c_{i,j}+c_{i,j+1}', 'c_{i,0}=1,\\ c_{0,j}=0\\ \\left(j\\ge1\\right)', 'u_{i}^{\\left(0\\right)}=#?', 'u_{i}^{\\left(k+1\\right)}=#?', 'u_{i-1}^{\\left(k\\right)}', ',\\ i\\in\\mathbb{Z}/n\\mathbb{Z}'] },
        { ...key('aₙ', 'a_{#?}', '数列の項（長押しで、番号の範囲を付けた定義 x_i = …, 1 ≤ i ≤ n と T_{ijk} = …）'), variants: ['x_{i}=#?,\\ 1\\le i\\le n', 'T_{ij}=#?,\\ 1\\le i,j\\le n', 'T_{ijk}=#?,\\ 1\\le i,j,k\\le n'] },
        key('cobweb', '\\operatorname{cobweb}\\left(#?,#?\\right)', 'クモの巣図 cobweb(a₀, N)（開始項・反復回数）。関数なら cobweb(f, x₀, N)'),
        key('行列軌道', '\\operatorname{orbit}\\left(#?,\\left(#?,#?\\right),#?\\right)', '行列の反復 orbit(A, (x₀,y₀), N)。3D は初期点に第 3 成分を追加'),
      ],
      [
        key('orbit₁', '\\operatorname{orbit}\\left(#?,#?\\right)', '1 列の軌道 orbit(a₀, N)（実数は数直線、複素数は複素平面）'),
        key('orbit₂', '\\operatorname{orbit}\\left(#?,#?,#?\\right)', '2D の軌道 orbit(a₀, b₀, N)（2 個の開始項・反復回数）'),
        key('orbit₃', '\\operatorname{orbit}\\left(#?,#?,#?,#?\\right)', '3D の軌道 orbit(a₀, b₀, c₀, N)（3 個の開始項・反復回数）'),
        // 「…」の略記の雛形（文書 19 の D2）。入れ子の形は 2 回書く決まりなので、最初から 2 回書いてある
        key('項の列', '#?+#?+#?+\\cdots', '項の並びの略記 a + b + c + ⋯（3 項以上書くと規則を読み取る。終わりの項を足すと有限の和）'),
        key('連分数', '#?+\\cfrac{#?}{#?+\\cfrac{#?}{#?+\\cdots}}', '連分数の略記 a + b/(c + d/(e + ⋯))（入れ子を 2 回書くと規則を読み取る）'),
        key('塔', '#?^{#?^{#?^{\\cdots}}}', 'べきの塔の略記 x^(x^(x^⋯))（入れ子を 2 回書くと規則を読み取る）'),
      ],
      [
        key('点₁', '\\operatorname{orbitpoints}\\left(#?,#?\\right)', '1 列の軌道を点で表示 orbitpoints(a₀, N)（複素数は複素平面）'),
        key('軌道の点', '\\operatorname{orbitpoints}\\left(#?,#?,#?\\right)', '軌道を点で表示 orbitpoints(a₀, b₀, N)'),
        key('近接網', '\\operatorname{recurrence}\\left(#?,#?,#?\\right)', 'リカレンスネットワーク recurrence(a₀, 項数, 距離)'),
        key('分岐図', '\\operatorname{bifurcation}\\left(#?,#?,#?,#?\\right)', '分岐図 bifurcation(f, 初期値, 下限, 上限)。f(x, r) を別の行に定義'),
      ],
    ],
  },
  {
    // 無限の側（文書 42 の ST9）
    title: '無限と p 進',
    rows: [
      [
        { ...key('|x|ₚ', '\\left|#?\\right|_{#?}', 'p 進の絶対値 |x|_p（p で割れる回数が多いほど小さい。|12|_2 = 1/4。p は素数か、素数のスライダー。長押しで、p で割れる回数 v_p(x)）'), variants: ['v_{#?}\\left(#?\\right)'] },
        key('in ℚₚ', '#@\\ \\text{in}\\ \\mathbb{Q}_{#?}', '行の後ろに付けて、等式と級数の和を p 進の距離で読む（Σ 2ⁿ = −1 in ℚ_2）'),
        { ...key('lim← ℤ/pⁿ', '\\varprojlim_{n}\\mathbb{Z}/{#?}^{n}\\mathbb{Z}', '逆極限（mod p, mod p², … の余りの、互いに整合する列の全体。p 進の整数。長押しで、縮んでいく区間の族の逆極限）'), variants: ['\\varprojlim_{n}\\left[0,\\frac{1}{n}\\right]'] },
      ],
      [
        { ...key('∏₁^∞ X', '\\prod_{n=1}^{\\infty}\\left[#?,#?\\right]', '可算個の直積（数列の全体。長押しで、番号の列 (aₙ)ₙ・箱の位相 𝒯_box と積の位相 𝒯_prod で開いているか）'), variants: ['\\left(#?\\right)_{n\\in\\mathbb{N}}\\in\\prod_{n=1}^{\\infty}\\left[#?,#?\\right]', '\\prod_{n=1}^{\\infty}\\left(#?,#?\\right)\\in\\mathcal{T}_{\\mathrm{box}}', '\\prod_{n=1}^{\\infty}\\left(#?,#?\\right)\\in\\mathcal{T}_{\\mathrm{prod}}'] },
        { ...key('{x∣x₁=1}', '\\left\\{x\\in\\left\\{0,1\\right\\}^{\\mathbb{N}}\\mid x_1=1\\right\\}', '可算個の直積の部分集合（直積の位相・箱の位相で開か閉か。長押しで、どの座標も 0 の集合・ある座標が 0 でない集合）'), variants: ['\\left\\{x\\in\\left\\{0,1\\right\\}^{\\mathbb{N}}\\mid\\forall n\\in\\mathbb{N},\\ x_n=0\\right\\}', '\\left\\{x\\in\\mathbb{R}^{\\mathbb{N}}\\mid\\exists n\\in\\mathbb{N},\\ x_n\\ne0\\right\\}'] },
        { ...key('x⁽ⁿ⁾', 'x^{(n)}=\\left(\\frac{1}{n},\\frac{1}{n},\\dots\\right)', '数列の列 x⁽ⁿ⁾ = (1/n, 1/n, …)。直積の位相（座標ごと）と箱の位相で収束するか（長押しで、決めた列の収束の主張）'), variants: ['x^{(n)}\\to\\left(0,0,\\dots\\right)', 'x^{(n)}\\text{ は箱の位相で収束する}'] },
        { ...key('コンパクト', '#@\\text{ はコンパクト}', '集合の後ろに付けて、コンパクトか（ℝ なら閉で有界か。長押しで、開・閉・有界・連結・箱の位相で開）'), variants: ['#@\\text{ は開集合}', '#@\\text{ は閉集合}', '#@\\text{ は有界}', '#@\\text{ は連結}', '#@\\text{ は箱の位相で開}'] },
        { ...key('⋂₁^∞', '\\bigcap_{n=1}^{\\infty}#?', '終わりの無い共通部分（長押しで合併 ⋃）'), variants: ['\\bigcup_{n=1}^{\\infty}#?'] },
      ],
      [
        { ...key('ℵ₀', '\\aleph_0', '可算無限の濃度 ℵ₀ = |ℕ|（長押しで ℵ₁・実数の濃度 𝔠）'), variants: ['\\aleph_1', '\\mathfrak{c}'] },
        key('|A|', '\\left|#?\\right|', '集合の濃度（|ℕ| = |ℚ|・|ℕ| < |ℝ|。有限集合なら個数）'),
        { ...key('∃f 全単射', '\\exists f\\colon#?\\to#?\\ \\text{全単射}', '全単射があるか（濃度が等しいことの定義。長押しで、単射・全射）'), variants: ['\\exists f\\colon#?\\to#?\\ \\text{単射}', '\\exists f\\colon#?\\to#?\\ \\text{全射}'] },
        { ...key('ω', '\\omega', '最小の無限順序数 ω（1 + ω = ω、ω + 1 ≠ ω。整数と ω だけの和・積・べき・比較の行で。ほかの行では、ふつうの文字。長押しで上限 sup）'), variants: ['\\sup_{n\\in\\mathbb{N}}\\omega\\cdot#?'] },
      ],
      // 基本群・ホモロジー群・関数解析の言葉（core/src/homotopy.rs）
      [
        { ...key('π₁(X)', '\\pi_1\\left(#?\\right)', '基本群（図形は S^2・T^2・S^1∨S^1・商 X/∼ などの式か、X=… の名前。長押しで、群との同型の主張・高次のホモトピー群）'), variants: ['\\pi_1\\left(#?\\right)\\cong#?', '\\pi_{#?}\\left(#?\\right)'] },
        { ...key('Hₙ(X)', 'H_{#?}\\left(#?\\right)', 'ホモロジー群（長押しで、係数を決めた群・コホモロジー群・オイラー標数 χ・階数の交代和・境界の行列からの ker/im）'), variants: ['H_{#?}\\left(#?;\\mathbb{Q}\\right)', 'H^{#?}\\left(#?;\\mathbb{Z}\\right)', '\\chi\\left(#?\\right)', '\\sum_{k=0}^{#?}\\left(-1\\right)^k\\operatorname{rank}H_k\\left(#?\\right)', '\\ker d_1/\\operatorname{im}d_2\\cong#?'] },
        { ...key('X≅Y', '#@\\cong#?', '2 つの図形が同相か・2 つの群が同型か（長押しで、同相でない・ホモトピー同値・1 点の和 ∨・連結和 #・懸垂 Σ・貼り合わせ ∪_f）'), variants: ['#@\\not\\cong#?', '#@\\simeq#?', 'S^1\\vee S^1', 'T^2\\#T^2', '\\Sigma S^1', 'D^2\\cup_{f}S^1'] },
        { ...key('0→A→B→C→0', '0\\to#?\\xrightarrow{#?}#?\\to#?\\to0\\text{ は完全}', '完全列か（矢印の上に、行列か掛ける数を書く。長押しで、鎖複体のホモロジー・帰納極限）'), variants: ['0\\to#?\\xrightarrow{#?}#?\\xrightarrow{#?}#?\\to0', '\\varinjlim_{n}\\frac{1}{2^n}\\mathbb{Z}'] },
        { ...key('完備', '#@\\text{ は完備}', '集合・関数の空間・数列の空間が完備か（長押しで、ヒルベルト空間・稠密・コンパクト作用素・関数の列の弱収束と強収束）'), variants: ['#@\\text{ はヒルベルト空間}', '#@\\text{ は }\\mathbb{R}\\text{ で稠密}', '#@\\text{ はコンパクト作用素}', 'f_n\\rightharpoonup0\\text{ in }L^2\\left(\\left[0,#?\\right]\\right)', 'f_n\\to0\\text{ in }L^2\\left(\\left[0,#?\\right]\\right)'] },
      ],
    ],
  },
  {
    title: '集合',
    rows: [
      [
        { ...key('{xy|}', '\\left\\{\\left(x,y\\right)\\mid#?\\right\\}', '集合 {(x, y) | 条件}（平面。長押しで空間 {(x, y, z) | …}・数直線 {x | …}・整数 {n ∈ ℤ | …}・a ごとの集合 F_a = …・点ごとの区間 F(x) = [ , ]・切り口 S_x = {y | (x, y) ∈ S}・複素数の集合 {z ∈ ℂ | …}）'), variants: ['\\left\\{\\left(x,y,z\\right)\\mid#?\\right\\}', '\\left\\{x\\mid#?\\right\\}', '\\left\\{n\\in\\mathbb{Z}\\mid#?\\right\\}', 'F_a=\\left\\{\\left(x,y\\right)\\mid#?\\right\\}', 'F\\left(x\\right)=\\left[#?,#?\\right]', 'S_x=\\left\\{y\\mid\\left(x,y\\right)\\in S\\right\\}', 'S^y=\\left\\{x\\mid\\left(x,y\\right)\\in S\\right\\}', '\\left\\{z\\in\\mathbb{C}\\mid#?\\right\\}'] },
        { ...key('{f(p)|}', '\\left\\{#?\\mid p\\in\\left[#?,#?\\right]\\right\\}', '像 {f(p) | p ∈ 範囲}（p を動かしたときの値の集合。長押しで式の族 {y = ax | a ∈ 範囲}・∃ で書いた像 {x | ∃t ∈ 範囲, x = 式}・整数の像・複素数の円板の像 {f(z) | |z| ≤ 1}）'), variants: ['\\left\\{y=#?\\mid a\\in\\left[#?,#?\\right]\\right\\}', '\\left\\{x\\mid\\exists t\\in\\left[#?,#?\\right],\\ x=#?\\right\\}', '\\left\\{#?\\mid k\\in\\mathbb{Z}\\right\\}', '\\left\\{#?\\mid z\\in\\mathbb{C},\\ \\left|z\\right|\\le1\\right\\}'] },
        { ...key('∈', '\\in', '属する（長押しで ∉ 属さない）'), variants: ['\\notin'] },
        key('∣', '\\mid', '集合の区切りの縦線 {点 ∣ 条件}（消してしまったときに。約数 d ∣ 12 にも）'),
        key('∩', '\\cap', '共通部分'),
        // 集合の計算 A + B・近傍・凸包（文書 26 の SN18）・支持関数と極集合（文書 30 の DF10）は長押し
        { ...key('∪', '\\cup', '和集合（長押しで、点どうしの和の集合 A + B・集合までの距離が r より小さい点の集合・有限個の点の凸包・支持関数 h_A(θ)・幅・極集合 polar(A)・直径 diam(A)・集合どうしの距離 dist(A, B)）'), variants: ['#?+#?', '\\left\\{p\\mid d\\left(p,#?\\right)<#?\\right\\}', '\\operatorname{conv}\\left(\\left\\{#?,#?,#?\\right\\}\\right)', 'h_{#?}\\left(\\theta\\right)', '\\operatorname{width}\\left(#?,\\theta\\right)', '\\operatorname{polar}\\left(#?\\right)', '\\operatorname{diam}\\left(#?\\right)', '\\operatorname{dist}\\left(#?,#?\\right)'] },
        key('A×B', '\\times', '直積 A × B（組 (a, b) の全体。[0, 1] × [0, 2] は長方形、{1, 2} × {3, 4} は 4 点。ベクトルどうしなら外積）'),
        { ...key('∖', '\\setminus', '差集合（長押しで対称差 △。どちらか一方だけに入る点の集合）'), variants: ['\\triangle'] },
        { ...key('A/R', '#@/#?', '商集合 A/R（同値関係 R で同じとみなした類の全体。R = {(x, y) ∈ A² | …} を別の行に。長押しで、x ∼ y ⇔ … で決めた関係の A/∼・類 [a]_R・剰余類 ℤ/nℤ）'), variants: ['#@/{\\sim}', '\\left[#?\\right]_{#?}', '\\mathbb{Z}/#?\\mathbb{Z}'] },
      ],
      [
        // 両側が値（0・1）なら値の演算（文書 32 の BA1）
        key('∧', '\\land', 'かつ（x > 0 ∧ y > 0 は両方の条件。両側が 0・1 の値なら値の演算: f(x, y) = x ∧ y）'),
        key('∨', '\\lor', 'または（両側が 0・1 の値なら値の演算: x ∨ y は、どちらかが 1 なら 1）'),
        key('¬', '\\neg', 'でない（0・1 の値なら ¬0 = 1・¬1 = 0）'),
        { ...key('⇒', '\\Rightarrow', 'ならば（0・1 の値なら ¬x ∨ y。長押しで、命題の文字の p → q・p ⊃ q）'), variants: ['p\\to q', 'p\\supset q'] },
        { ...key('⇔', '\\Leftrightarrow', '同値（長押しで、命題の文字の p ↔ q・いつも真かを見る (p → q) ↔ (¬p ∨ q)）'), variants: ['p\\leftrightarrow q', '\\left(p\\to q\\right)\\leftrightarrow\\left(\\neg p\\lor q\\right)'] },
        {
          ...key('XOR', '\\oplus', '排他的論理和（どちらか一方だけ。0・1 の値なら 1 ⊕ 1 = 0。長押しで、添字で重ねた ⨁_{k=1}^{n}・0・1 のすべての組で重ねた ⨁・0・1 の n 個の組 {0, 1}ⁿ・ブール関数の微分 ∂f/∂x = f(0, y) ⊕ f(1, y)）', true),
          variants: ['\\bigoplus_{k=1}^{#?}#?', '\\bigoplus_{b\\in\\left\\{0,1\\right\\}^{#?}}#?', '\\left\\{0,1\\right\\}^{#?}', '\\frac{\\partial f}{\\partial x}'],
        },
        key('NAND', '\\barwedge', '否定論理積（両方ではない）', true),
        key('NOR', '\\downarrow', '否定論理和（どちらでもない）', true),
      ],
      [
        // 数の集合だけの行は、その集合を描く（文書 26 の SN5a）
        { ...key('ℝ', '\\mathbb{R}', '実数（この字だけの行は x 軸。長押しで平面 ℝ²・空間 ℝ³・複素平面 ℂ・リーマン球面 ℂ̂・正の実数 ℝ_{>0}）'), variants: ['\\mathbb{R}^2', '\\mathbb{R}^3', '\\mathbb{C}', '\\widehat{\\mathbb{C}}', '\\mathbb{R}_{>0}'] },
        { ...key('ℤ', '\\mathbb{Z}', '整数（長押しで格子点 ℤ²・有理数 ℚ・群で割った商 ℝ/ℤ・ℝ²/ℤ²・ℤ/nℤ と、その類 [a]）'), variants: ['\\mathbb{Z}^2', '\\mathbb{Q}', '\\mathbb{R}/\\mathbb{Z}', '\\mathbb{R}^2/\\mathbb{Z}^2', '\\mathbb{Z}/#?\\mathbb{Z}', '\\left[#?\\right]_{\\mathbb{R}/\\mathbb{Z}}'] },
        { ...key('ℕ', '\\mathbb{N}', '自然数（1 以上。長押しで 0 も入る ℕ₀）'), variants: ['\\mathbb{N}_0'] },
        key('[a,b]', '\\left[#?,#?\\right]', '閉区間'),
        { ...key('[a,b)', '\\left[#?,#?\\right)', '半開区間（長押しで開区間 (a, b)・(a, b]・有限の集合 {a, b}）'), variants: ['\\left(#?,#?\\right)', '\\left(#?,#?\\right]', '\\left\\{#?,#?\\right\\}'] },
        key('Aᶜ', '#@^{c}', '補集合'),
        // 終わりの無い番号と、集合の漸化式（文書 26 の SN17）は長押し
        {
          ...key('⋃', '\\bigcup_{k=1}^{#?}#?', '添字で並べた和集合 ⋃_{k=1}^{n}（⋃_{k ∈ S} も。長押しで、終わりの無い ⋃_{n=1}^{∞}・添字の集合を動く ⋃_{i∈I}・集合の集まりの和 ⋃𝒜・番号つきの集合 D_n = {…}・前の段から次の段を作る集合の漸化式 C_{n+1} = … と、その初めの段 C_0 = [0, 1]・どの集合から来た元かを番号で区別する非交和 ∐_{i=1}^{n} A_i と A ⊔ B）'),
          variants: ['\\coprod_{i=1}^{#?}A_i', '#@\\sqcup #?','\\bigcup_{n=1}^{\\infty}#?', '\\bigcup_{i\\in I}#?', '\\bigcup\\mathcal{A}', 'D_n=\\left\\{\\left(x,y\\right)\\mid#?\\right\\}', 'C_0=\\left[0,1\\right]', 'C_{n+1}=\\frac{1}{3}C_n\\cup\\left(\\frac{2}{3}+\\frac{1}{3}C_n\\right)'],
        },
        {
          ...key('⋂', '\\bigcap_{k=1}^{#?}#?', '添字で並べた共通部分 ⋂_{k=1}^{n}（長押しで、終わりの無い ⋂_{n=1}^{∞}・集合の上極限 limsup Aₙ と下極限 liminf Aₙ の、定義どおりの形 ⋂⋃・⋃⋂・短い形・添字の集合を動く ⋂_{i∈I}・互いに素な族の文）'),
          variants: ['\\bigcap_{n=1}^{\\infty}#?', '\\bigcap_{n=1}^{\\infty}\\bigcup_{k=n}^{\\infty}A_k', '\\bigcup_{n=1}^{\\infty}\\bigcap_{k=n}^{\\infty}A_k', '\\bigcap_{i\\in I}#?', '\\limsup A_n', '\\liminf A_n', 'i\\ne j\\Rightarrow A_i\\cap A_j=\\varnothing'],
        },
      ],
      [
        // 集合の境界・閉包・内部・外部（文書 11 の BD3）
        { ...key('∂A', '\\partial #?', '境界 ∂A（内点でも外点でもない点。境界の点が A に入るかは別の話）。偏微分は ∂/∂x の形で。長押しで、部分空間 Y の中での境界 ∂_Y A'), variants: ['\\partial_{#?}#?'] },
        { ...key('Ā', '\\overline{#@}', '閉包 Ā（A に境界の点をすべて加えた集合。中が数なら共役。長押しで、部分空間 Y の中での閉包 cl_Y A）'), variants: ['\\operatorname{cl}#?', '\\operatorname{cl}_{#?}#?'] },
        { ...key('A°', '#@^{\\circ}', '内部 A°（境界の点をすべて除いた集合。底が数なら度。長押しで、部分空間 Y の中での内部 int_Y A）'), variants: ['\\operatorname{int}#?', '\\operatorname{int}_{#?}#?'] },
        key('ext', '\\operatorname{ext}#?', '外部 ext A（A とまったく重ならない小さい円板がとれる点の全体）', true),
        // 集合の包含と指示関数（文書 21 の RD14）
        {
          ...key('⊆', '\\subseteq', '部分集合（等しくてもよい。A ⊆ B の行は真偽を確かめる。長押しで ⊂（⊆ と同じ）・⊊ 真部分集合・⊈ 部分集合でない・⊇ 含む・冪集合 𝒫(A)・その個数・条件に合う部分集合 {X ⊆ A | …}）'),
          variants: ['\\subset', '\\subsetneq', '\\nsubseteq', '\\supseteq', '\\mathcal{P}\\left(#?\\right)', '\\left|\\mathcal{P}\\left(#?\\right)\\right|', '\\left\\{X\\subseteq#?\\mid#?\\right\\}', '\\left\\{f\\mid f\\colon #?\\to #?\\right\\}'],
        },
        // 指示関数の値（文書 23 の ST1）: 引数つき 𝟙_A(x)。添字は集合の名前・区間 [0, 1)・集合の式。長押しで条件の添字 𝟙_{x>0}（引数なし）
        {
          ...key('𝟙_A', '\\mathbb{1}_{#?}\\left(#?\\right)', '指示関数 𝟙_A(x)（x が A に入れば 1、入らなければ 0。添字は集合の名前・区間 [0, 1)。長押しで条件の添字 𝟙_{x>0}・条件の値 [x ≤ a]（アイバーソンの括弧。成り立てば 1、成り立たなければ 0）・割り切るとき 1 の [3 ∣ k]）'),
          variants: ['\\mathbb{1}_{#?}', '\\left[#?\\le#?\\right]', '\\left[#?\\mid#?\\right]'],
        },
        // 写像の矢印の形とエピグラフ（文書 13 の RL2・PO1。文書 21 の RD15 で棚に入れた）
        { ...key('f:A→B', 'f\\colon #?\\to #?,\\ x\\mapsto #?', '写像の定義 f: A → B, x ↦ 式（f(2)・y = f(x) と関数のように使える。値は x が A に、値が B に入るときだけ。長押しで定義域 dom f・値域 ran f・最小や最大を取る点の集合 argmin・argmax・台 supp f・像の等式 f([0, 2]) = [0, 4]・決まりを別の行に書く宣言 f: X → Y・制限 f|_A）'), variants: ['\\operatorname{dom}#?', '\\operatorname{ran}#?', '\\operatorname{argmin}_{x\\in\\left[#?,#?\\right]}#?', '\\operatorname{argmax}_{x\\in\\left[#?,#?\\right]}#?', '\\operatorname{supp}#?', 'f\\left(\\left[#?,#?\\right]\\right)=\\left[#?,#?\\right]', 'f\\colon #?\\to #?', 'f|_{#?}'] },
        // 関数の性質の文（core/src/textbook/map_words.rs。定義の文に直して答える）
        { ...key('f は 単射', '#@\\text{ は単射}', '関数の名前の後ろに付けて、性質の真偽（教科書の定義の文に直して答える。始域・終域は f: X → Y の行から。長押しで全射・全単射・偶関数・奇関数・周期関数・連続・狭義単調増加・下に凸）'), variants: ['#@\\text{ は全射}', '#@\\text{ は全単射}', '#@\\text{ は偶関数}', '#@\\text{ は奇関数}', '#@\\text{ は周期関数}', '#@\\text{ は連続}', '#@\\text{ は狭義単調増加}', '#@\\text{ は下に凸}'] },
        { ...key('epi', '\\operatorname{epi}#?', 'エピグラフ epi f = {(x, y) | y ≥ f(x)}（f は 1 変数の関数の名前。長押しでハイポグラフ hypo f）'), variants: ['\\operatorname{hypo}#?'] },
      ],
    ],
  },
  {
    title: '極限・上限',
    rows: [
      [
        key('limₙ', '\\lim_{n\\to\\infty,n\\in\\mathbb{N}}#0', '数列の極限'),
        key('limₓᵧ', '\\lim_{(x,y)\\to(#?,#?)}#0', '2 変数の極限'),
        {
          ...key('Tₙ', '\\operatorname{Taylor}\\left(#?,x,0,#?\\right)', 'テイラー多項式 Taylor(f, x, a, n)（中心 a・n 次。説明に多項式が出る。n をスライダーにすると次数を動かせる。⚙ で元の式・1 項・差・収束する範囲。長押しで、多変数 Taylor(f, (x, y), (a, b), n)・3 次の項だけ・混合項 x²y だけ・別の関数 eˣ − 1 の冪・定義の Σ のまま）'),
          variants: ['\\operatorname{Taylor}\\left(#?,\\left(x,y\\right),\\left(0,0\\right),#?\\right)', '\\operatorname{Taylor}\\left(#?,\\left(x,y\\right),\\left(0,0\\right),3,3\\right)', '\\operatorname{Taylor}\\left(#?,\\left(x,y\\right),\\left(0,0\\right),\\left(2,1\\right)\\right)', '\\operatorname{Taylor}\\left(#?,e^{x},0,#?\\right)', '\\sum_{k=0}^{#?}\\frac{1}{k!}D^{k}f\\left(0,0\\right)\\left[\\left(x,y\\right),\\dots,\\left(x,y\\right)\\right]', '\\sum_{\\left|\\alpha\\right|\\le #?}\\frac{\\partial^{\\alpha}f\\left(0,0\\right)}{\\alpha!}\\left(x,y\\right)^{\\alpha}'],
        },
        {
          ...key('crit', '\\operatorname{crit}#?', '停留点 crit f（∇f = 0 の点を探し、極大・極小・鞍点に分ける。ヘッセ行列で決まらなければ、もっと高い次数の項で。1 行にそれだけ。長押しで、1 点を確かめる文「f は (0,0) で極小」と、その定義の式）'),
          variants: ['f\\text{ は }\\left(0,0\\right)\\text{ で極小}', '\\exists\\delta>0\\ \\forall x\\ \\forall y\\ \\left(x^2+y^2<\\delta^2\\Rightarrow f\\left(x,y\\right)\\ge f\\left(0,0\\right)\\right)'],
        },
        // 上極限・漸近等価・一様収束（文書 21 の RD14）
        { ...key('lim sup', '\\limsup_{n\\to\\infty}#0', '上極限 lim sup（数列は n → ∞、関数は x → a。長押しで下極限 lim inf）'), variants: ['\\liminf_{n\\to\\infty}#0'] },
        // 条件「〜が収束」（文書 33 の TS4）
        {
          ...key('Σ収束', '\\left\\{x\\mid\\sum_{n=1}^{\\infty}#?\\text{ が収束}\\right\\}', '級数が収束する点の集合 {x | Σ aₙxⁿ が収束}（長押しで複素数 z ∈ ℂ・「が収束」だけ・「が発散」・「が絶対収束」「が条件収束」・収束半径・関数 f の極の位数。級数の行は ⚙ で収束円が描ける）'),
          variants: ['\\left\\{z\\in\\mathbb{C}\\mid\\sum_{n=1}^{\\infty}#?\\text{ が収束}\\right\\}', '#?\\text{ が収束}', '#?\\text{ が発散}', '#?\\text{ が絶対収束}', '#?\\text{ が条件収束}', '#?\\text{ の収束半径}', 'z=#?\\text{ は }f\\text{ の }1\\text{ 位の極}'],
        },
        // f = O(g) など（文書 36 の RG3）は長押しに
        {
          ...key('∼', '#?\\sim #?\\quad\\left(x\\to#?\\right)', '漸近等価 f ∼ g（x → a）: x → a で f/g → 1 かを確かめる（長押しで f = O(g)・o(g)・Θ(g)・f ≪ g。比の極限で決め、帯 C|g| を描く）'),
          variants: ['#?=O\\left(#?\\right)\\quad\\left(x\\to#?\\right)', '#?=o\\left(#?\\right)\\quad\\left(x\\to#?\\right)', '#?=\\Theta\\left(#?\\right)\\quad\\left(x\\to#?\\right)', '#?\\ll #?\\quad\\left(x\\to#?\\right)'],
        },
        key('⇉', '#?\\rightrightarrows #?\\quad\\left(x\\in\\left[#?,#?\\right]\\right)', '一様収束 f_n ⇉ f（x ∈ [a, b]）: sup|f_n − f| → 0（n → ∞）かを確かめる'),
      ],
      [
        {
          ...key('Σ∈', '\\sum_{n\\in#?}#?', '集合の上の総和 Σ_{n ∈ S}（S は {1, 4, 9}・1 ≤ n ≤ 10, …・d ∣ 12 など。長押しで a + b = n・a² + b² = n の組の和、1 の n 乗根の和、ℤ[i] の点の和、像の 1 点に来る元の上の和 Σ_{x ∈ g⁻¹({y})}）'),
          variants: ['\\sum_{a+b=#?,\\,a,b\\ge0}#?', '\\sum_{a^{2}+b^{2}=#?}#?', '\\sum_{z^{#?}=1}#?', '\\sum_{z\\in\\mathbb{Z}\\left[i\\right],\\,\\left|z\\right|\\le#?}#?', '\\sum_{x\\in g^{-1}\\left(\\{#?\\}\\right)}#?'],
        },
        key('Π∈', '\\prod_{n\\in#?}#?', '集合の上の総積'),
        key('⋁', '\\bigvee_{k=1}^{#?}#?', '添字で並べた論理和'),
        key('⋀', '\\bigwedge_{k=1}^{#?}#?', '添字で並べた論理積'),
        { ...key('sup', '\\sup_{t\\in\\left[#?,#?\\right]}#0', '上限（長押しで集合の上限 sup{… | …}・開いた範囲 (a, b)・ℝ・条件を下に書く sup{‖v‖=1} ‖Av‖・max{x²+y²=1}・条件に合う最大の元 max{t ∈ 範囲 | 条件}（無ければ誤り）・最小の元 min・番号で並べた値の上限 sup{… | n ∈ ℕ}）'), variants: ['\\sup\\left\\{#?\\mid#?\\right\\}', '\\sup\\left\\{#?\\mid n\\in\\mathbb{N}\\right\\}', '\\sup_{\\left\\|v\\right\\|=1}\\left\\|Av\\right\\|', '\\max_{x^2+y^2=1}#0', '\\sup_{t\\in\\left(#?,#?\\right)}#0', '\\sup_{t\\in\\mathbb{R}}#0', '\\max\\left\\{t\\in\\left[#?,#?\\right]\\mid#?\\right\\}', '\\min\\left\\{t\\in\\left[#?,#?\\right]\\mid#?\\right\\}'] },
        { ...key('inf', '\\inf_{t\\in\\left[#?,#?\\right]}#0', '下限（長押しで開いた範囲 (a, b)・ℝ・条件を下に書く inf{‖v‖=1} ‖Av‖・min{x²+y²=1}）'), variants: ['\\inf_{\\left\\|v\\right\\|=1}\\left\\|Av\\right\\|', '\\min_{x^2+y^2=1}#0', '\\inf_{t\\in\\left(#?,#?\\right)}#0', '\\inf_{t\\in\\mathbb{R}}#0'] },
        // 母関数の係数（文書 44）
        {
          ...key('[xⁿ]', '\\left[x^{#?}\\right]\\left(#?\\right)', '母関数の係数 [xⁿ] f(x)（f を x で展開した xⁿ の係数。すぐ後ろに括弧・分数・Σ・Π を書く。長押しで 2 つの文字の係数・無限積の係数（分割数））'),
          variants: ['\\left[x^{#?}y^{#?}\\right]\\left(#?\\right)', '\\left[q^{#?}\\right]\\prod_{k=1}^{\\infty}\\frac{1}{1-q^{k}}'],
        },
        // 部分集合を動く和（文書 21 の RD14）
        key('Σ⊆', '\\sum_{J\\subseteq#?}#?', '部分集合を動く和 Σ_{J ⊆ S}（S は要素を並べた集合。中の |J| は J の要素の数。∅ ≠ J ⊆ S で空集合を除く）'),
        // 素数を動く積と和（文書 19 の EL14。オイラー積）
        {
          ...key('Π素数', '\\prod_{p\\ \\text{素数}}#?', '素数を動く総積 Π_{p 素数}（オイラー積 Π 1/(1 − p^{−s}) = ζ(s)。\\text{prime} とも書ける。条件はカンマで足せる: Π_{p ≤ 100, p 素数}。長押しで総和 Σ_{p 素数}）'),
          variants: ['\\sum_{p\\ \\text{素数}}#?'],
        },
      ],
      [
        // 順序の上界・下界・極大元・極小元（文書 13 の PO0。上限・下限は 2 段目の sup・inf）
        key('ub', '\\operatorname{ub}\\left(#?\\right)', '上界の集合 ub(S)（順序は定義した ≼。無ければ実数は ≤、平面は成分ごとの ≤）'),
        key('lb', '\\operatorname{lb}\\left(#?\\right)', '下界の集合 lb(S)（引数が数の式なら log₂）'),
        key('maximal', '\\operatorname{maximal}\\left(#?\\right)', '極大元 maximal(S)（平面はパレート前線の線）'),
        key('minimal', '\\operatorname{minimal}\\left(#?\\right)', '極小元 minimal(S)'),
      ],
    ],
  },
  {
    title: '論理・定義',
    rows: [
      // 文を調べる（文書 31）: 座標を使わない ∀・∃ の行は、真か偽かと、例・反例を答える
      [
        { ...key('∀ε>0', '\\forall\\varepsilon>0\\,', '範囲を不等式で書く「任意の」。座標を使わない文は、真か偽かと反例を答える（長押しで n ≥ N・M > 0・x ∈ ℝ・どの n でも和が c より小さい）'), variants: ['\\forall n\\ge N\\,', '\\forall M>0\\,', '\\forall x\\in\\mathbb{R}\\,', '\\forall n\\in\\mathbb{N},\\ \\sum_{k=1}^{n}#?<#?'] },
        { ...key('∃δ>0', '\\exists\\delta>0\\,', '範囲を不等式で書く「存在する」（長押しで N ∈ ℕ・L > 0・x ∈ ℝ）'), variants: ['\\exists N\\in\\mathbb{N}\\,', '\\exists L>0\\,', '\\exists x\\in\\mathbb{R}\\,'] },
        key('∃!', '\\exists!x\\in\\mathbb{R}\\,', 'ただ 1 つ存在する'),
        { ...key('ε–δ', '\\forall\\varepsilon>0\\,\\exists\\delta>0\\,\\forall x\\in\\mathbb{R}\\left(0<\\left|x-#?\\right|<\\delta\\Rightarrow\\left|#?\\right|<\\varepsilon\\right)', '関数の極限の定義。真か偽かを調べる（近づく先と、f(x) − 極限を入れる。ε や δ に数を入れたスライダーも使える。⚙「証拠・反例」で図に。長押しで一様連続・x → ∞・右からの極限）'), variants: ['\\forall\\varepsilon>0\\,\\exists\\delta>0\\,\\forall x\\in\\left[#?,#?\\right]\\,\\forall y\\in\\left[#?,#?\\right]\\left(\\left|x-y\\right|<\\delta\\Rightarrow\\left|f\\left(x\\right)-f\\left(y\\right)\\right|<\\varepsilon\\right)', '\\forall\\varepsilon>0\\,\\exists M>0\\,\\forall x>M\\left(\\left|#?\\right|<\\varepsilon\\right)', '\\forall\\varepsilon>0\\,\\exists\\delta>0\\,\\forall x\\in\\mathbb{R}\\left(0<x-#?<\\delta\\Rightarrow\\left|#?\\right|<\\varepsilon\\right)'] },
        { ...key('ε–N', '\\forall\\varepsilon>0\\,\\exists N\\in\\mathbb{N}\\,\\forall n\\ge N\\left(\\left|#?\\right|<\\varepsilon\\right)', '数列の極限の定義。真か偽かを調べる（aₙ − 極限を入れる。長押しで、漸化式の項 zₙ がずっと 2 以下・有界な c の集合）'), variants: ['\\left\\{c\\in\\mathbb{C}\\mid\\forall n\\in\\mathbb{N},\\ \\left|z_n\\right|\\le2\\right\\}', '\\left\\{c\\in\\mathbb{C}\\mid\\exists M\\in\\mathbb{R}\\ \\forall n\\in\\mathbb{N},\\ \\left|z_n\\right|\\le M\\right\\}'] },
        { ...key(':⇔', '\\operatorname{P}\\left(#?\\right):\\Leftrightarrow #?', '文に名前を付ける定義。P(x) :⇔ x > 3 と書いた行の下で、P(5)・P(1) ∧ ¬P(4)・∀x∈A P(x) のように使う（長押しで、値を条件で決める写像 y = g(x) :⇔ …・g(x) := ∃!y …。連続・単射・開集合・素数などの定義の全文は、サンプルを「の定義」で検索）'), variants: ['y=g\\left(x\\right):\\Leftrightarrow #?', 'g\\left(x\\right):=\\exists!y\\in\\mathbb{R},\\ #?'] },
      ],
      [
        { ...key('x⋆y=', 'x\\star y=#?', '演算を自分で決める。下の行で 2 ⋆ 3 のように使う（長押しで、台を書いた宣言・台の名前を付けた ⋆_G と +_G（記号が同じでも別の演算になる）・組どうしの演算・法則を調べる組の行 (A, ⋆)・くり返しの冪 a^{⋆n}・ほかの記号 ⋄ と ⊖）'), variants: ['\\star:#?\\times#?\\to#?,\\ \\left(x,y\\right)\\mapsto#?', '#?\\star_{G}#?', '#?+_{G}#?', '\\left(a,b\\right)\\star\\left(c,d\\right)=\\left(#?,#?\\right)', 'M=\\left(#?,\\star\\right)', '#?^{\\star#?}', '\\diamond', '\\ominus'] },
        { ...key('公理', '\\left(a\\star b\\right)\\star c=a\\star\\left(b\\star c\\right)', '式を書かずに、公理だけで演算を決める。初めの行と、新しい e・⁻¹ が出る行が公理になり、ほかの行 e ⋆ a = a などは「公理から出るか」を答える（長押しで、単位元・逆元・交換・べき等・もう 1 つの演算の分配・簡約・台を書いた ∃ の形）'), variants: ['a\\star e=a', 'a\\star a^{-1}=e', 'a\\star b=b\\star a', 'a\\star a=a', 'a\\diamond\\left(b\\star c\\right)=\\left(a\\diamond b\\right)\\star\\left(a\\diamond c\\right)', 'a\\star b=a\\star c\\Rightarrow b=c', '\\exists e\\in G\\ \\forall a\\in G\\ a\\star e=e\\star a=a'] },
        key('Σm', '\\operatorname{minterms}\\left(#?\\right)', '論理回路の最小項 Σm（番号をカンマで区切る。⚙ を入れなくても読む。論理式を入れると、その式の最小項の番号を出す）'),
        key('ΠM', '\\operatorname{maxterms}\\left(#?\\right)', '論理回路の最大項'),
        key('Σd', '\\operatorname{dontcare}\\left(#?\\right)', '論理回路のドントケア'),
        key('fsm', '\\operatorname{fsm}\\begin{pmatrix}x&0&1\\\\S_0&S_0/0&S_1/0\\\\S_1&S_0/0&S_1/1\\end{pmatrix}', '順序回路の状態遷移表（2 状態の例）'),
      ],
      WORD_KEYS,
    ],
  },
] satisfies { title: string; rows: CalcKey[][] }[]).map((p) => ({ ...p, rows: withMore(p.title, p.rows) }))

const pm = (rows: number, cols: number, env = 'pmatrix') =>
  `\\begin{${env}}${Array.from({ length: rows }, () => Array.from({ length: cols }, () => '#?').join(' & ')).join('\\\\ ')}\\end{${env}}`

/**
 * 「行列」のタブ: 行列・ベクトルの雛形と演算（∑∫∈ の奥まで行かなくても、1 回で開けるように）。
 * tr・det・rank は、名前の前に付けると値になる（その行だけなら、説明に値が出る）
 */
export const MATRIX_ROWS: CalcKey[][] = withMore<CalcKey>(MATRIX_PAGE, [
  [
    key('(⋮⋮)', pm(2, 2), '2×2 の行列（大きさは、行列の中で出る帯・Enter・カンマで変える）'),
    { ...key('(⋮⋮⋮)', pm(3, 3), '3×3 の行列（長押しで、対角行列 diag(a, b, c)・単位行列 I₃・零行列 O₂ₓ₃・行列を並べたブロック行列・その行列式のシューア補行列の等式と、大きさを周りから決める行列単位 E₁₂・全部 1 のベクトル、長さが n の値で決まる (1, …, 1)）'), variants: ['\\operatorname{diag}\\left(#?,#?,#?\\right)', 'I_{3}', 'O_{2\\times3}', '\\begin{pmatrix}A & B\\\\ O & D\\end{pmatrix}', '\\det\\begin{pmatrix}A & B\\\\ C & D\\end{pmatrix}=\\det A\\det\\left(D-CA^{-1}B\\right)', 'E_{12}', 'A\\mathbf{1}', '\\left(1,\\ldots,1\\right)'] },
    key('(⋮)₂', pm(2, 1), '2 成分の列ベクトル'),
    key('(⋮)₃', pm(3, 1), '3 成分の列ベクトル'),
    key('[⋮⋮]', pm(2, 2, 'bmatrix'), '2×2 の行列（角括弧）'),
    key('|⋮⋮|', pm(2, 2, 'vmatrix'), '2×2 の行列式（1 行にそれだけなら、列ベクトルが張る平行四辺形）'),
    key('|⋮⋮⋮|', pm(3, 3, 'vmatrix'), '3×3 の行列式（平行六面体）'),
    { ...key('A=', 'A=' + pm(2, 2), '行列の定義 A = …（ほかの式で A と書ける。長押しで、すべての行列で成り立つかを調べる文 ∀A ∈ ℝ²ˣ²（…）・∃B ∈ ℝ²ˣ²（…）と、その例・もう決めた A が PDP⁻¹ に等しいか）', true), variants: ['\\forall A\\in\\mathbb{R}^{2\\times2}\\left(#?\\right)', '\\exists B\\in\\mathbb{R}^{2\\times2}\\left(#?\\right)', '\\forall A,B\\in\\mathbb{R}^{2\\times2}\\left(\\det\\left(AB\\right)=\\det A\\det B\\right)', 'A=PDP^{-1}'] },
  ],
  [
    { ...key('det', '\\det #?', '行列式 det A（その行だけなら値が出る。長押しで、列を並べた det(a, b)・余因子行列 adj A・固有値の方程式 det(A − λI) = 0）'), variants: ['\\det\\left(#?,#?\\right)', '\\operatorname{adj}\\left(#?\\right)', '\\det\\left(A-\\lambda I\\right)=0'] },
    key('tr', '\\operatorname{tr}#?', 'トレース tr A（対角成分の和。その行だけなら値が出る）'),
    // 可逆の同値な条件・階数の文（文書 37 の LN8）
    {
      ...key('rank', '\\operatorname{rank}#?', '階数 rank A（長押しで、可逆と同値な条件の表 invertible(A)・同値の文 det A ≠ 0 ⇔ ker A = {0}・積の階数の不等式・逆行列の成分がすべて整数か A⁻¹ ∈ ℤ²ˣ²。テンソルの階数は「テンソルの階数」の頁）'),
      variants: [
        '\\operatorname{invertible}\\left(#?\\right)',
        '\\det A\\ne0\\iff\\ker A=\\left\\{0\\right\\}',
        '\\operatorname{rank}\\left(AB\\right)\\le\\min\\left(\\operatorname{rank}A,\\operatorname{rank}B\\right)',
        'A^{-1}\\in\\mathbb{Z}^{2\\times2}',
      ],
    },
    { ...key('Aᵀ', '#@^{T}', '転置（直前の行列に付ける。長押しで、逆行列の転置 A⁻ᵀ と、行列の性質の文「A は対称行列」・直交行列・正定値・対角化可能。定義の式に直して真偽を答える）'), variants: ['#@^{-T}', '#@\\text{ は対称行列}', '#@\\text{ は直交行列}', '#@\\text{ は正定値}', '#@\\text{ は対角化可能}'] },
    // 擬似逆行列（文書 30 の DF4）
    { ...key('A⁻¹', '#@^{-1}', '逆行列（長押しで擬似逆行列 A⁺。逆行列の無い行列・正方でない行列にも使え、A⁺b は Ax = b の最小の長さの最小二乗解。有限の関係 R なら R⁺ は推移閉包、R* は反射推移閉包）'), variants: ['#@^{+}', '#@^{\\ast}'] },
    // 行列の関数（文書 37 の LN4）
    { ...key('Aⁿ', '#@^{#?}', '行列のべき（整数。成分が整数・分数なら 1000 乗でも正確に。長押しで行列の指数関数 e^A・e^{tA}・平方根 √A・対数 ln A・成分ごとのべき・積分 ∫₀ᵗ e^{sA} ds・小さな変化を順に掛ける積の積分 ∏(I + A(s) ds) と P exp ∫ A(s) ds）'), variants: ['e^{#?}', 'e^{tA}', '\\sqrt{A}', '\\ln\\left(A\\right)', '#@^{\\circ#?}', '\\int_{0}^{#?}e^{sA}\\,ds', '\\prod_{#?}^{#?}\\left(I+A\\left(s\\right)\\,ds\\right)', '\\mathcal{P}\\exp\\int_{#?}^{#?}A\\left(s\\right)\\,ds'] },
    { ...key('ker', '\\ker #?', '零空間 ker A（1 行にそれだけなら、点・直線・平面。説明に式も出る。固有値 λ の固有空間は ker(A − λI)、I・E は単位行列。長押しで、その次元 nullity A と、「a, b は一次独立」・「W は ℝ² の部分空間」の文）'), variants: ['\\operatorname{nullity}#?', '#?,#?\\text{ は一次独立}', '#@\\text{ は }\\mathbb{R}^2\\text{ の部分空間}'] },
    // 張る空間 span{v₁, v₂}（文書 23 の ST4・D11。列が v_i の行列の Im と同じ図）は Im の長押し
    {
      ...key('Im', '\\operatorname{Im}#?', '像 Im A（列ベクトルが張る空間。1 行にそれだけなら、点・直線・平面。説明に式も出る。長押しで張る空間 span{v₁, v₂}（ベクトルをカンマで並べる。1 本なら直線））'),
      variants: ['\\operatorname{span}\\left\\{#?\\right\\}'],
    },
    // 大きい順の固有値（文書 37 の LN8）
    {
      ...key('eig', '\\operatorname{eig}#?', '固有値と固有空間（1 行にそれだけ。説明に固有値ごとの固有空間の式、図に固有ベクトル。長押しで、大きい順の固有値 λ₁(A)・最小の λ_min(A)・最大の λ_max(A)・固有多項式 χ_A(λ)）'),
      variants: ['\\lambda_{1}\\left(#?\\right)', '\\lambda_{\\min}\\left(#?\\right)', '\\lambda_{\\max}\\left(#?\\right)', '\\chi_{A}\\left(\\lambda\\right)'],
    },
    // 行列の値（文書 30 の DF4）
    {
      ...key('σₘᵢₙ', '\\sigma_{\\min}\\left(#?\\right)', '最小の特異値 σ_min(M)（最も縮む向きの倍率。長押しで、最大の特異値 σ_max(M)・大きい方から k 番目の σ_k(M)・作用素ノルム ‖A‖・条件数 cond(M)・その定義 ‖A‖‖A⁻¹‖・スペクトル半径 ρ(M)・zI − A の最小の特異値の線・方程式 Ax = b。⚙ で単位円の像の絵）'),
      variants: ['\\sigma_{\\max}\\left(#?\\right)', '\\sigma_{1}\\left(#?\\right)', '\\lVert #?\\rVert', '\\operatorname{cond}\\left(#?\\right)', '\\lVert A\\rVert\\lVert A^{-1}\\rVert', '\\rho\\left(#?\\right)', '\\sigma_{\\min}\\left(zI-A\\right)=0.5', 'Ax=b'],
    },
    // クロネッカー積と直和（文書 21 の RD14。数どうしの ⊕ は排他的論理和のまま）
    { ...key('A⊗B', '\\otimes', 'クロネッカー積 A ⊗ B（行列どうし。長押しで直和 A ⊕ B（ブロック対角）・成分ごとの積 A ∘ B・A ⊙ B・交換子 [A, B] = AB − BA・列を縦に積んだ vec(A)）'), variants: ['\\oplus', '\\circ', '\\odot', '\\left[A,B\\right]', '\\operatorname{vec}\\left(#?\\right)'] },
  ],

  [
    {
      ...key('v⃗', '\\vec{#@}', '直前の文字をベクトルの名前にする（F の後に押すと \\vec{F}。F とは別の名前で、定義して積分などに使える。長押しで太字 \\mathbf{F}・黒板太字 \\mathbb{F}。この 3 つは同じ名前）'),
      variants: ['\\mathbf{#@}', '\\mathbb{#@}'],
    },
    {
      ...key('F⃗=', '\\vec{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)', 'ベクトル場の定義 \\vec{F}(x, y, z) = (P, Q, R)（長押しで太字 \\mathbf{F}・黒板太字 \\mathbb{F} の形）'),
      variants: ['\\mathbf{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)', '\\mathbb{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)'],
    },
    key('a·b', '\\cdot', '内積・行列の積'),
    key('a×b', '\\times', '外積 a × b（集合どうしなら直積 A × B）'),
    // 外積代数（文書 40 の EA1〜EA3・EA5）
    {
      ...key('a∧b', '\\wedge', '外積 a ∧ b（ベクトルどうし。文どうしなら「かつ」。2 本なら、つかめる平行四辺形の図が出る。長押しで、基本のベクトルの外積 e₁ ∧ e₂・番号で並べた外積 ⋀。k 次の空間・パフィアン・幾何積は「外積代数」の頁）'),
      variants: ['e_1\\wedge e_2', '\\bigwedge_{i=1}^{#?}v_i'],
    },
    key('⟨a,b⟩', '\\left\\langle#?,#?\\right\\rangle', '内積 ⟨a, b⟩'),
    // 縦に並べた \begin{Vmatrix}（文書 21 の RD5）は長押しに
    { ...key('‖a‖', '\\left\\Vert#0\\right\\Vert', 'ノルム（大きさ。長押しで成分を縦に並べた形 \\begin{Vmatrix}）', true), variants: ['\\begin{Vmatrix}#?\\\\#?\\end{Vmatrix}'] },
    { ...key('Aᵢⱼ', '#@_{#?,#?}', '成分 A_{i,j}（長押しで、式の成分 (AB)_{i,j}・列 (A)_{:,j}・行 (A)_{i,:}・選んだ行と列）'), variants: ['\\left(#0\\right)_{#?,#?}', '\\left(#0\\right)_{:,#?}', '\\left(#0\\right)_{#?,:}', '\\left(#0\\right)_{\\{1,3\\},\\{1,2\\}}'] },
    key('A†', '#@^{\\dagger}', '共役転置'),
    key('dim', '\\dim #?', '次元 dim ker A など'),
  ],
  // 図形の関数（軌跡の L1）。点は組 (x, y) か、A = (2, 0) のように定義した点の名前
  [
    key('mid', '\\operatorname{mid}\\left(#?,#?\\right)', '中点 mid(A, B)'),
    key('内分', '\\operatorname{divide}\\left(#?,#?,#?,#?\\right)', '内分 divide(A, B, m, n)（AB を m : n に分ける点。外分は n を負に）'),
    key('重心', '\\operatorname{centroid}\\left(#?,#?,#?\\right)', '重心 centroid(A, B, C)'),
    key('dist', '\\operatorname{dist}\\left(#?,#?\\right)', '2 点の距離 dist(A, B)（|A − B| と同じ）'),
    key('foot', '\\operatorname{foot}\\left(#?,#?,#?\\right)', '垂線の足 foot(P, A, B)（P から直線 AB へ）'),
    key('reflect', '\\operatorname{reflect}\\left(#?,#?,#?\\right)', '対称点 reflect(P, A, B)（直線 AB について。reflect(P, A) は点 A について）'),
    key('rotate', '\\operatorname{rotate}\\left(#?,#?,#?\\right)', '回転 rotate(P, A, θ)（A の周りに θ。2 次元）'),
    {
      ...key('meet', '\\operatorname{meet}\\left(#?,#?,#?,#?\\right)', '交点 meet(A, B, C, D)（直線 AB と CD。2 次元）。長押しで meet(F, G)（曲線 2 つ。例: meet(x² + y² = 1, y = t)。円・2 次曲線との交点は 2 つで、軌跡は枝をつないで描く）'),
      variants: ['\\operatorname{meet}\\left(#?,#?\\right)'],
    },
    { ...key('外心', '\\operatorname{circumcenter}\\left(#?,#?,#?\\right)', '外心 circumcenter(A, B, C)（長押しで内心・垂心）'), variants: ['\\operatorname{incenter}\\left(#?,#?,#?\\right)', '\\operatorname{orthocenter}\\left(#?,#?,#?\\right)'] },
    key('∠', '\\angle ', '角 ∠APB（{P | ∠APB = π/2} のように軌跡の条件に使える）'),
    key('軌跡', '\\operatorname{locus}\\left(#?,t\\right)', '軌跡 locus(M, t)（点 M の t を動かした曲線。locus(M, t, a, b) で範囲。t のスライダーがあれば今の点と残像）'),
    key('包絡線', '\\operatorname{envelope}\\left(#?,a\\right)', '包絡線 envelope(F, a)（a を動かした曲線の族 F = 0 の包絡線。例: envelope(y = 2ax − a², a)。envelope(F, a, 0 ≤ a ≤ 1) で範囲）'),
  ],
])


/** 「行列」のタブの「外積代数」の頁（文書 40 の EA1〜EA6）。1・2 段目は外積、3 段目は幾何積（クリフォード代数）。定理や例の全文はサンプルの欄「外積代数」 */
export const EXTERIOR_KEYS: CalcKey[][] = [
  [
    { ...key('∧', '\\wedge', '外積（ベクトルどうし。文どうしなら「かつ」）。長押しで、2 本が張る平行四辺形の面積 |u ∧ v|・同じ面積を集合で書いた形・媒介変数の面の面積'), variants: ['\\left|#?\\wedge#?\\right|', '\\operatorname{area}\\left(\\left\\{s#?+t#?\\mid0\\le s\\le1,0\\le t\\le1\\right\\}\\right)', '\\int_0^{2\\pi}\\int_0^{2\\pi}\\left|\\sigma_s\\wedge\\sigma_t\\right|\\,ds\\,dt'] },
    { ...key('e₁∧e₂', 'e_1\\wedge e_2', '基本のベクトルの外積（大きさ 1 の、向きのある面）。長押しで、2 本の外積 1 つに戻せるか・直角な 2 本に戻せるか・2 つの外積の和に書けるか'), variants: ['\\exists u,v,\\ #?=u\\wedge v', '\\exists u,v,\\ #?=u\\wedge v\\land u\\cdot v=0', '\\exists u,v,w,z,\\ #?=u\\wedge v+w\\wedge z'] },
    { ...key('⋀vᵢ', '\\bigwedge_{i=1}^{#?}v_i', '番号で並べた外積 v₁ ∧ v₂ ∧ ⋯（v_i の行が要る）。長押しで、列を 2 本ずつ選んだ小さな行列式の積の和 det A_S det B_S・長方形の行列が面積や体積を何倍にするか'), variants: ['\\sqrt{\\sum_{S}\\left(\\det A_S\\right)^2}', '\\sum_{S}\\det A_S\\det B_S', '\\sum_{1\\le i<j\\le n}\\det A_{ij}\\det B_{ij}'] },
    key('Λ²T', '\\left(\\Lambda^{2}T\\right)\\left(#?\\right)', '写像 T を面に働かせる (Λ²T)(u ∧ v) = Tu ∧ Tv'),
    { ...key('dim Λᵏ', '\\dim\\Lambda^{#?}\\left(\\mathbb{R}^{#?}\\right)', 'k 本の外積の空間の次元 = 二項係数（長押しで、2 次の小行列式の表の階数 rank Λ²A・大きさ n の行列 K_n の、k 次の小さな行列式の和 tr ΛᵏK_n・次数が文字の元 α ∈ ΛᵖV）'), variants: ['\\operatorname{rank}\\Lambda^{2}A', '\\operatorname{tr}\\Lambda^{k}K_n', '\\forall\\alpha\\in\\Lambda^{p}V,\\ '] },
  ],
  [
    { ...key('Pf', '\\operatorname{Pf}\\left(#?\\right)', 'パフィアン Pf(A)（折り返すと符号が変わる行列。2 乗が行列式）。長押しで、大きさが文字のままの Pf(K₂ₙ)'), variants: ['\\operatorname{Pf}\\left(K_{2n}\\right)'] },
    { ...key('eⁱ(eⱼ)', 'e^i\\left(e_j\\right)=\\delta_{ij}', '成分を取り出す 1 次式 eⁱ の決まり。長押しで、双対の空間の元 ∈ V*（α = 2e¹ − e³ ∈ V* の形）'), variants: ['\\in V^{*}'] },
    key('⟨v⊗v⟩', 'I=\\left\\langle v\\otimes v\\mid v\\in V\\right\\rangle', '同じものの積 v ⊗ v を 0 とみなす、外積代数の作り方'),
    key('𝔽₂ⁿ', 'V=\\mathbb{F}_{2}^{#?}', '0 と 1 だけの体の上の空間 V = 𝔽₂ⁿ'),
  ],
  [
    key('v²=g(v,v)', 'v^2=g\\left(v,v\\right)', '幾何積の決まり: 同じベクトルの 2 乗は、長さの 2 乗（この行があると、uv は幾何積）'),
    { ...key('Cl(V,g)', '\\operatorname{Cl}\\left(V,g\\right)=T\\left(V\\right)/\\left\\langle v\\otimes v-g\\left(v,v\\right)\\right\\rangle', 'クリフォード代数 Cl(V, g)（長押しで、決まりを式で書く形: e₁² = 1, e₂² = 1, e₁e₂ = −e₂e₁・四元数 i² = j² = k² = ijk = −1・γ_μγ_ν + γ_νγ_μ = 2g_μν）'), variants: ['e_1^2=1,\\ e_2^2=1,\\ e_1e_2=-e_2e_1', 'i^2=j^2=k^2=ijk=-1', '\\gamma_\\mu\\gamma_\\nu+\\gamma_\\nu\\gamma_\\mu=2g_{\\mu\\nu}'] },
    key('−nvn⁻¹', '-nvn^{-1}', '単位ベクトル n に直角な鏡での折り返し'),
    key('RvR̃', 'Rv\\tilde{R}', '回転 R で v を回す（R は 2 枚の鏡の積）'),
  ],
]

/** 「行列」のタブの「テンソルの階数」の頁（core の tensors/ranks/）: 1 段目は階数の種類、2 段目は分解、3 段目は対称テンソルと近づく列 */
export const TENSOR_RANK_KEYS: CalcKey[][] = [
  [
    { ...key('rank T', '\\operatorname{rank}\\left(#?\\right)', 'テンソルの CP 階数: 単純テンソル a ⊗ b ⊗ c をいくつ足せば書けるか（証明できた値か、上下の界）。長押しで、実数の上・複素数の上（値が違うことがある）・2 項で書けるかの定義の式'), variants: ['\\operatorname{rank}_{\\mathbb{R}}\\left(#?\\right)', '\\operatorname{rank}_{\\mathbb{C}}\\left(#?\\right)', '\\exists a_1,a_2,b_1,b_2,c_1,c_2\\in\\mathbb{R}^2,\\ #?=a_1\\otimes b_1\\otimes c_1+a_2\\otimes b_2\\otimes c_2'] },
    key('r̲ank T', '\\underline{\\operatorname{rank}}\\left(#?\\right)', '境界階数: いくらでも近くまで行ける項の数。階数より小さければ、誤差が 0 に、係数が無限大に向かう 2 本の曲線が出る'),
    { ...key('T₍₁₎', '#?_{\\left(1\\right)}', '1 番目の軸で広げた行列（行が 1 番目の番号。列は残りの番号の組）。長押しで、軸ごとの階数の並び'), variants: ['\\operatorname{mlrank}\\left(#?\\right)'] },
    key('Det T', '\\operatorname{Det}\\left(#?\\right)', '2×2×2 のテンソルの超行列式: det(uA + vB) の判別式。符号が階数を分ける'),
  ],
  [
    { ...key('hosvd', '\\operatorname{hosvd}\\left(#?\\right)', '軸ごとの特異値と、直交する因子・芯のテンソル（HOSVD）。長押しで、軸ごとの階数を減らした近いテンソルと残差'), variants: ['\\operatorname{lowrank}\\left(#?,\\left(1,1,1\\right)\\right)'] },
    { ...key('tt', '\\operatorname{tt}\\left(#?\\right)', 'TT 分解: 左の軸から順に特異値分解した、鎖の形の分解。長押しで、鎖のつなぎ目の次元だけ'), variants: ['\\operatorname{ttrank}\\left(#?\\right)'] },
    key('cp', '\\operatorname{cp}\\left(#?,2\\right)', '決めた数の項の分解を数値で探す（見つかったものは候補。残差・回数を添える）'),
  ],
  [
    { ...key('T ↔ f', '\\operatorname{symform}\\left(#?\\right)', '対称テンソル T に対応する斉次多項式。長押しで、多項式から対称テンソル'), variants: ['\\operatorname{symtensor}\\left(#?\\right)'] },
    key('h→0', '\\lim_{h\\to0}\\frac{1}{h}\\left(\\left(a+hb\\right)^{\\otimes3}-a^{\\otimes3}\\right)', '2 項のテンソルが 3 項のテンソルに近づく極限（a=(1,0)・b=(0,1) などの行が要る）'),
  ],
]

// 添字つきのテンソル（計算エンジンの core/src/tensors.rs）
export const TENSOR_KEYS: CalcKey[][] = withMore<CalcKey>('テンソル', [
  [
    { ...key('Tᵢⱼₖ=', 'T_{ijk}=#?,\\ 1\\le i\\le2,\\ 1\\le j\\le2,\\ 1\\le k\\le2', '成分の式でテンソルを決める（番号は 1 から）。長押しで、番号の範囲だけの行・番号と値の組の集合'), variants: ['1\\le i,j,k\\le2', 'T=\\left\\{\\left(\\left(i,j,k\\right),#?\\right)\\mid i,j,k\\in\\left\\{1,2\\right\\}\\right\\}'] },
    { ...key('Tᵢⱼ₁=', 'T_{ij1}=A_{ij}', '断面（行列）を 1 枚ずつ決める。決めていない断面は「未定」。長押しで T_{::1} の書き方・形だけの行'), variants: ['T_{::1}=A', 'T\\in\\mathbb{R}^{2\\times2\\times2}'] },
    { ...key('u⊗v⊗w', 'T=u\\otimes v\\otimes w', 'ベクトルのテンソル積で決める。長押しで、同じベクトルの累乗 v^{⊗3}・足し合わせた形'), variants: ['T=v^{\\otimes3}', 'T=\\sum_{r=1}^{2}a_r\\otimes b_r\\otimes c_r'] },
  ],
  [
    { ...key('T₁₂₁', 'T_{121}', '成分（2 桁の番号は T_{10,2,3} のようにカンマで）。長押しで、番号を 1 つ留めた断面 T_{ij2}'), variants: ['T_{10,2,3}', 'T_{ij2}'] },
    { ...key('Σₖ Tᵢⱼₖwₖ', '\\sum_{k}T_{ijk}w_k', '番号 k をそろえて足す（縮約）。範囲はテンソルの大きさから。長押しで、行列の積・短い書き方 einsum'), variants: ['\\sum_{j}A_{ij}B_{jk}', '\\operatorname{einsum}\\left("ij,jk->ik",A,B\\right)'] },
    { ...key('T(u,v,w)', 'T\\left(u,v,w\\right)', 'すべての軸にベクトルを入れた値。長押しで、1 つだけ空けた T(·, v, w)（ベクトルになる）'), variants: ['T\\left(\\cdot,v,w\\right)'] },
  ],
  [
    { ...key('Sₖᵢⱼ=Tᵢⱼₖ', 'S_{kij}=T_{ijk}', '軸の入れ替え。S がもう決まっていれば、等式の真偽（違う成分を 1 つ挙げる）'), variants: ['T_{ijk}=T_{jik}'] },
    { ...key('‖T‖_F', '\\lVert T\\rVert_F', '成分の 2 乗の和の平方根。長押しで内積 ⟨T, S⟩'), variants: ['\\left\\langle T,S\\right\\rangle'] },
    { ...key('Sym', '\\operatorname{Sym}\\left(#?\\right)', 'すべての軸の置換にわたる平均（対称化）。長押しで、交代化 Alt・番号で書く T_{(ij)k}・T_{[ij]k}'), variants: ['\\operatorname{Alt}\\left(#?\\right)', 'T_{(ij)k}', 'T_{[ij]k}'] },
  ],
  [
    { ...key('Γᵏᵢⱼ', '\\Gamma^k_{ij}', '接続（クリストッフェル記号）の、0 でないすべての成分。計量の行 ds² = … か g = … が要る。長押しで、逆の計量・リッチ・リーマン・共変微分・測地線の方程式'), variants: ['g^{ij}', 'R_{ij}', 'R^i{}_{jkl}', '\\nabla_iV^j', '\\ddot x^k+\\Gamma^k_{ij}\\dot x^i\\dot x^j=0'] },
    { ...key('g=JᵀJ', 'g_{ij}=\\partial_iS\\cdot\\partial_jS', '曲面 S(u,v) = (…) から決まる計量。長押しで、計量の行 ds²・行列で書く形・曲率 g^{ij}R_{ij}'), variants: ['ds^2=dr^2+r^2d\\theta^2', 'g=\\left(DS\\right)^{\\top}DS', 'g^{ij}R_{ij}', '\\operatorname{Ric}'] },
    { ...key('S(x,y)', 'S\\left(x,y\\right)=\\begin{pmatrix}x & y\\\\ y & -x\\end{pmatrix}', '対称行列の場。点ごとに主軸の十字（正は実線・負は破線）と楕円を描く。長押しで、座標を変えた計量 g̃ᵢⱼ'), variants: ['\\tilde g_{ij}=\\frac{\\partial x^a}{\\partial\\tilde x^i}\\frac{\\partial x^b}{\\partial\\tilde x^j}g_{ab}'] },
  ],
])

// 名前で呼ぶ関数には引数の数だけ欄を用意し、選んだ式を第 1 引数にする。
function call(name: string, args: string, ja: string, label = name): CalcKey {
  const slots = args.split(',').map((_, i) => i ? '#?' : '#0')
  return key(label, '\\operatorname{' + name + '}\\left(' + slots.join(',') + '\\right)', ja + '\n' + name + '(' + args + ')', true)
}

export const NEWTON = {
  ...call('newton', 'f, N', 'ニュートン法。先に別の行に f(z)=z³−1 などを定義。N は反復回数。長押しで緩和係数・2変数・式の形 newton(z³−1, z)'),
  variants: [
    '\\operatorname{newton}\\left(#0,#?,#?\\right)',
    '\\operatorname{newton}\\left(\\left(#?,#?\\right),#?\\right)',
    // 式の形（文書 21 の RD11）: 1 つ目が式・2 つ目がその変数。f(z) = 式 と newton(f, 50) と同じ
    '\\operatorname{newton}\\left(#0,z\\right)',
  ],
}

export const FUNCTION_PAGES = [
  {
    title: '反復',
    rows: [
      [NEWTON, call('iterate', 'g, N', '写像 g で点を反復（2D）'), call('escape', 'z₀, N', '漸化式の脱出時間'), call('converge', 'z₀, N', '漸化式の収束')],
      [key('f(z)=', 'f\\left(z\\right)=#0', '複素関数の定義', true), key('zₙ₊₁=', 'z_{n+1}=#0', '漸化式の定義', true),
        key('z₀=', 'z_0=#0', '初項', true), key('zₙ', 'z_n', '第 n 項'), key('i', '\\imaginaryI', '虚数単位')],
      [call('cobweb', 'a₀, N', 'クモの巣図'), call('orbit', 'a₀, N', '軌道'), call('orbitpoints', 'a₀, N', '軌道の点', '軌道の点'), call('bifurcation', 'f, x₀, a, b', '分岐図', '分岐図')],
    ],
  },
  {
    title: 'フラクタル',
    rows: [
      [call('menger', 'n', 'メンガーのスポンジ'), call('mandelbulb', 'p, N', 'マンデルバルブ（べき・反復回数）')],
      [call('apollonius', 'n', 'アポロニウスのガスケット'), call('apollonius', 'a, b, c, n', '曲率を指定するガスケット', '曲率指定')],
      [call('ifs', 'f, g, h', '反復関数系'), call('ifs', 'f, g, h, n', '深さ n の反復関数系', 'ifs 深さ'),
        key('lsystem', '\\operatorname{lsystem}\\left(\\text{F},\\text{F=F+F--F+F},60^{\\circ},#?\\right)', 'L システム（コッホ曲線の例。空欄は反復回数）', true)],
    ],
  },
  {
    title: '双曲幾何',
    rows: [
      [call('hline', 'p, q', '双曲直線'), call('hseg', 'p, q', '双曲線分'), call('hdist', 'p, q', '双曲距離')],
      [call('hpolygon', 'p, q, r', '双曲多角形'), call('hcircle', 'c, r', '双曲円'), call('hangle', 'a, b, c', '双曲角')],
      [call('tiling', 'p, q', '正多角形の敷き詰め'), call('tiling', 'p, q, a', '中心を指定する敷き詰め', '中心指定'), key('(x,y)', '\\left(#0,#?\\right)', '点の座標', true)],
    ],
  },
  {
    title: '曲面・級数',
    rows: [
      [call('weierstrass', 'f, g', '極小曲面（z の式 2 つ）'), key('surface', '\\operatorname{surface}\\left(aba^{-1}b^{-1}\\right)', '辺の貼り合わせ（トーラスの例）', true)],
      [{ ...call('tube', 'γ, r', '曲線に沿う管（長押しで、面 φ(u,v) の上の 2 点を結ぶ測地線 geodesic と、両端を決めた測地線の方程式、曲線 c(t) の曲率 κ_c(t)・捩率 τ_c(t)、曲面 S(u,v) のガウス曲率 K_S・平均曲率 H_S）'), variants: ['\\kappa_{#?}\\left(#?\\right)', '\\tau_{#?}\\left(#?\\right)', 'K_{#?}\\left(#?,#?\\right)', 'H_{#?}\\left(#?,#?\\right)', '\\operatorname{geodesic}\\left(\\varphi,\\left(#?,#?\\right),\\left(#?,#?\\right)\\right)', '\\nabla_{\\dot c}\\dot c=0,\\ c\\left(0\\right)=\\left(#?,#?\\right),\\ c\\left(1\\right)=\\left(#?,#?\\right)'] }, { ...call('lk', 'γ₁, γ₂', '絡み数（長押しで、w³ − 3w = z のような方程式の根を、z の平面の閉路 γ₁, γ₂ に沿って続けた置換 Mon・σ_γ）'), variants: ['\\operatorname{Mon}\\left(\\gamma_{1},\\gamma_{2}\\right)', '\\operatorname{Mon}\\left(\\gamma\\right)', '\\sigma_{\\gamma_{1}}\\sigma_{\\gamma_{2}}=\\sigma_{\\gamma_{2}}\\sigma_{\\gamma_{1}}'] }, { ...key('z ↦', 'z\\mapsto #0', '等角写像（長押しで平面から平面への写像。⚙「写した先を小窓に出す」で、格子と図形の像・面積の倍率・回った回数）', true), variants: ['\\left(x,y\\right)\\mapsto\\left(#?,#?\\right)', 'F\\left(x,y\\right)=\\left(#?,#?\\right)', 'f\\left(z\\right)=#?'] }],
      [{ ...call('fourier', 'f, N', 'フーリエ級数（長押しで、数の並びの離散フーリエ変換 dft・逆変換 idft・たたみ込み ∗ と、巡回のたたみ込み ⊛）'), variants: ['\\operatorname{dft}\\left(#?\\right)', '\\operatorname{idft}\\left(#?\\right)', 'a\\ast b', 'a\\circledast b'] }, call('fourier', 'f, N, P', '周期を指定するフーリエ級数', '周期指定'), call('epicycles', 'γ, N, τ', '周転円')],
    ],
  },
  {
    title: '式変形',
    rows: [
      [call('factor', '式', '因数分解'), call('expand', '式', '展開'), call('apart', '式', '部分分数分解')],
      [key('ℒ', '\\mathcal{L}\\left[#0\\right]', 'ラプラス変換（t の式。後ろに (2) と書くと s = 2 での値）'), key('ℒ⁻¹', '\\mathcal{L}^{-1}\\left[#0\\right]', '逆ラプラス変換（s の式）'),
        key('H', '\\operatorname{H}\\left(#0\\right)', 'ヘヴィサイドの階段関数'), key('δ', '\\delta\\left(#0\\right)', 'ディラックのデルタ関数')],
      [{ ...key('Res', '\\operatorname{Res}_{z=#?}#0', '留数（点・式。長押しで、係数 c_n を決める展開の行 f(z)=Σcₙ(z−a)ⁿ・「〜は正則」・零点の重複度 ord）'), variants: ['\\operatorname{ord}_{z=#?}#0', 'f\\left(z\\right)=\\sum_{n=-\\infty}^{\\infty}c_{n}\\left(z-#?\\right)^{n}', '#?\\text{ は正則}'] },
        { ...key('ind', '\\operatorname{ind}_{|z|=1}\\left(#0\\right)', '回転数（単位円の例。長押しで、経路 γ に沿って続けた値）'), variants: ['#?\\text{ の }\\gamma\\text{ に沿った解析接続}'] },
        { ...key('PV∫', '\\operatorname{PV}\\int_{#?}^{#?}#0\\,dt', 'コーシーの主値積分（長押しで、アダマールの有限部分 f.p. ∫）'), variants: ['\\operatorname{f.p.}\\int_{#?}^{#?}#0\\,dt'] }],
    ],
  },
]

export const LINEAR_KEYS = [
  [call('diagonalize', 'A', '対角化'), call('jordan', 'A', 'ジョルダン標準形')],
  [call('gramschmidt', 'A', 'グラム・シュミットの正規直交化'), key('x ↦ Ax', '\\vec{x}\\mapsto #0\\vec{x}', '線形写像（行列 A を入れる）', true)],
  [call('gramschmidt', 'u, v', 'ベクトルを正規直交化', '直交化 (u,v)'), key('Aᵀ', '#@^{T}', '転置'), key('A⁻¹', '#@^{-1}', '逆行列')],
]


// ---- 「f(x)」「特殊」のタブ（文書 21 の RD15 で mathSetup.ts から移した。MathLive を読み込まずにテストから見るため） ----

type Keycap = Partial<VirtualKeyboardKeycap>
type KeyRow = (string | Keycap)[]

/** 関数のキー（押すと「関数名(□)」が入る）。ja は長押し・カーソルを当てたときに出す名前 */
export function fn(name: string, ja: string, opts: { operator?: boolean; args?: number } = {}) {
  const head = opts.operator ? `\\operatorname{${name}}` : `\\${name}`
  const n = opts.args ?? 1
  const args = Array.from({ length: n }, (_, i) => i === 0 ? '#0' : '#?').join(',')
  const tooltip = `${ja}\n${name}(${Array.from({ length: n }, () => '□').join(', ')})`
  return {
    label: name,
    latex: head,
    insert: `${head}\\left(${args}\\right)`,
    class: 'small',
    ...(name.length >= 5 ? { width: 2 as const } : {}),
    tooltip,
  }
}

// 数字と同じページから入れられる関数。選択範囲があれば最初の引数にする。
function trigFunctions(): KeyRow {
  return ['sin', 'cos', 'tan'].map((name, i) => ({
    ...fn(name, ['正弦', '余弦', '正接'][i]),
    variants: [fn('arc' + name, '逆三角関数'), fn(name + 'h', '双曲線関数')],
  }))
}

export function quickFunctions(): KeyRow {
  return [
    ...trigFunctions(),
    { ...fn('log', '常用対数（底 10）'), variants: [fn('ln', '自然対数'), fn('exp', '指数関数')] },
  ]
}

/**
 * 特殊関数のキー。label はキーの表示、name は計算エンジンでの関数名、args は引数の名前（例: "ν, z"）、
 * ja は長押し・カーソルを当てたときに出す名前
 */
export function sp(label: string, name: string, args: string, ja: string, head?: string) {
  const h = head ?? `\\operatorname{${name}}`
  const a = args.split(',').map((_, i) => i === 0 ? '#0' : '#?').join(',')
  return {
    label: `<span>${label}</span>`, // 添字（<sub>）を含むので1つにまとめる（キーの中は縦に並ぶため）
    insert: `${h}\\left(${a}\\right)`,
    class: 'small',
    width: 2 as const, // 名前が長いので2個分の幅にする
    tooltip: `${ja}\n${name}(${args})`,
  }
}

type SpecialKey = ReturnType<typeof sp> & { variants?: ReturnType<typeof sp>[] }

/**
 * 特殊関数のページ。計算エンジンで使えるものをすべて入れる（書き方のヒントの一覧と同じ）。
 * 1ページは5個 × 3段まで（キーは2個分の幅。幅の狭いスマホでもはみ出さない数）。
 * 添字で書く教科書の書き方（$J_\nu(x)$・$T_n(x)$ など。文書 21 の RD2）は、説明の「とも書ける」に
 */
export const SPECIAL_PAGES: { title: string; keys: SpecialKey[] }[] = [
  {
    title: 'ガンマ',
    keys: [
      sp('Γ(z)', 'gamma', 'z', 'ガンマ関数（Γ′(z) は導関数 Γ(z)ψ(z)）', '\\Gamma'),
      sp('Γ(a,z)', 'gamma', 'a, z', '上側不完全ガンマ関数', '\\Gamma'),
      sp('P(a,z)', 'gammaP', 'a, z', '正則化された下側不完全ガンマ関数'),
      sp('Q(a,z)', 'gammaQ', 'a, z', '正則化された上側不完全ガンマ関数'),
      sp('lnΓ(z)', 'loggamma', 'z', '対数ガンマ関数'),
      sp('ψ(z)', 'digamma', 'z', 'ディガンマ関数', '\\psi'),
      sp('ψ⁽ⁿ⁾(z)', 'polygamma', 'n, z', 'ポリガンマ関数'),
      sp('B(a,b)', 'beta', 'a, b', 'ベータ関数'),
      sp('B(z;a,b)', 'beta', 'z, a, b', '不完全ベータ関数'),
      sp('I(z;a,b)', 'betaRegularized', 'z, a, b', '正則化された不完全ベータ関数'),
      sp('(a)ₙ', 'pochhammer', 'a, n', 'ポッホハマー記号（上昇階乗）'),
      sp('(n k)', 'binomial', 'n, k', '二項係数'),
    ],
  },
  {
    title: 'ゼータ・erf',
    keys: [
      sp('ζ(s)', 'zeta', 's', 'リーマンのゼータ関数', '\\zeta'),
      sp('ζ(s,a)', 'zeta', 's, a', 'フルヴィッツのゼータ関数', '\\zeta'),
      sp('Liₛ(z)', 'polylog', 's, z', '多重対数関数（\\operatorname{Li}_s(z) とも書ける）'),
      sp('η(s)', 'dirichletEta', 's', 'ディリクレのイータ関数（η(s) とも書ける）'),
      sp('erf', 'erf', 'z', '誤差関数'),
      sp('erfc', 'erfc', 'z', '相補誤差関数'),
      sp('erfi', 'erfi', 'z', '虚数誤差関数'),
      sp('dawson', 'dawson', 'z', 'ドーソン積分'),
      sp('S(z)', 'fresnelS', 'z', 'フレネル積分 S'),
      sp('C(z)', 'fresnelC', 'z', 'フレネル積分 C'),
    ],
  },
  {
    title: '積分',
    keys: [
      sp('Ei(z)', 'Ei', 'z', '指数積分 Ei'),
      sp('Eₙ(z)', 'En', 'n, z', '一般化指数積分 Eₙ'),
      sp('li(z)', 'li', 'z', '対数積分'),
      sp('Si(z)', 'Si', 'z', '正弦積分'),
      sp('Ci(z)', 'Ci', 'z', '余弦積分'),
      sp('Shi(z)', 'Shi', 'z', '双曲線正弦積分'),
      sp('Chi(z)', 'Chi', 'z', '双曲線余弦積分'),
      sp('sinc', 'sinc', 'z', 'sinc 関数（sin z / z）'),
    ],
  },
  {
    title: 'ベッセル',
    keys: [
      sp('J<sub>ν</sub>(z)', 'besselJ', 'ν, z', '第1種ベッセル関数（J_ν(z) とも書ける）'),
      sp('Y<sub>ν</sub>(z)', 'besselY', 'ν, z', '第2種ベッセル関数（Y_ν(z) とも書ける）'),
      sp('I<sub>ν</sub>(z)', 'besselI', 'ν, z', '第1種変形ベッセル関数（I_ν(z) とも書ける）'),
      sp('K<sub>ν</sub>(z)', 'besselK', 'ν, z', '第2種変形ベッセル関数（K_ν(z) とも書ける）'),
      sp('H<sup>(1)</sup><sub>ν</sub>(z)', 'hankelH1', 'ν, z', '第1種ハンケル関数'),
      sp('H<sup>(2)</sup><sub>ν</sub>(z)', 'hankelH2', 'ν, z', '第2種ハンケル関数'),
      sp('jₙ(z)', 'sphericalJ', 'n, z', '第1種球ベッセル関数'),
      sp('yₙ(z)', 'sphericalY', 'n, z', '第2種球ベッセル関数'),
      sp('Ai(z)', 'airyAi', 'z', 'エアリー関数 Ai'),
      sp('Bi(z)', 'airyBi', 'z', 'エアリー関数 Bi'),
      sp("Ai'(z)", 'airyAiPrime', 'z', 'エアリー関数 Ai の導関数'),
      sp("Bi'(z)", 'airyBiPrime', 'z', 'エアリー関数 Bi の導関数'),
    ],
  },
  {
    title: '多項式',
    keys: [
      sp('Pₙ(x)', 'legendreP', 'n, x', 'ルジャンドル多項式（P_n(x) とも書ける）'),
      sp('Pₙᵐ(x)', 'legendreP', 'n, m, x', 'ルジャンドル陪関数'),
      sp('Hₙ(x)', 'hermiteH', 'n, x', 'エルミート多項式（H_n(x) とも書ける）'),
      sp('Lₙ(x)', 'laguerreL', 'n, x', 'ラゲール多項式（L_n(x) とも書ける）'),
      sp('Lₙᵃ(x)', 'laguerreL', 'n, a, x', 'ラゲール陪多項式'),
      sp('Tₙ(x)', 'chebyshevT', 'n, x', '第1種チェビシェフ多項式（T_n(x) とも書ける）'),
      sp('Uₙ(x)', 'chebyshevU', 'n, x', '第2種チェビシェフ多項式（U_n(x) とも書ける）'),
      sp('Cₙᵃ(x)', 'gegenbauerC', 'n, a, x', 'ゲーゲンバウアー多項式'),
      sp('Pₙ⁽ᵃᵇ⁾(x)', 'jacobiP', 'n, a, b, x', 'ヤコビ多項式'),
      sp('Yₗᵐ(θ,φ)', 'sphericalHarmonicY', 'l, m, θ, φ', '球面調和関数（Y_l^m(θ, φ) とも書ける）'),
      // 多項式の次数（文書 21 の RD14）
      sp('deg p', 'deg', 'p', '多項式の次数（座標の変数の全次数。多項式でなければ誤り）', '\\deg'),
    ],
  },
  {
    title: '超幾何・楕円',
    keys: [
      sp('₀F₁', 'hyp0F1', 'b, z', '合流型超幾何極限関数 ₀F₁（{}_0F_1(; b; z) とも書ける）'),
      sp('₁F₁', 'hyp1F1', 'a, b, z', 'クンマーの合流型超幾何関数 ₁F₁（{}_1F_1(a; b; z) とも書ける）'),
      sp('₂F₁', 'hyp2F1', 'a, b, c, z', 'ガウスの超幾何関数 ₂F₁（{}_2F_1(a, b; c; z) とも書ける）'),
      sp('U(a,b,z)', 'hypU', 'a, b, z', 'トリコミの合流型超幾何関数 U'),
      sp('K(m)', 'ellipticK', 'm', '第1種完全楕円積分（m = k²）'),
      sp('E(m)', 'ellipticE', 'm', '第2種完全楕円積分（m = k²）'),
      sp('E(φ,m)', 'ellipticE', 'φ, m', '第2種不完全楕円積分'),
      sp('F(φ,m)', 'ellipticF', 'φ, m', '第1種不完全楕円積分'),
      sp('Π(n,m)', 'ellipticPi', 'n, m', '第3種完全楕円積分'),
      sp('Π(n,φ,m)', 'ellipticPi', 'n, φ, m', '第3種不完全楕円積分'),
      sp('sn(u,m)', 'jacobiSN', 'u, m', 'ヤコビの楕円関数 sn'),
      sp('cn(u,m)', 'jacobiCN', 'u, m', 'ヤコビの楕円関数 cn'),
      sp('dn(u,m)', 'jacobiDN', 'u, m', 'ヤコビの楕円関数 dn'),
      sp('℘(z)', '℘_Λ', 'z', 'ワイエルシュトラスの ℘ 関数（格子の行 Λ=ℤ+iℤ が要る）', '\\wp_{\\Lambda}'),
    ],
  },
  {
    title: 'その他',
    keys: [
      sp('W(z)', 'lambertW', 'z', 'ランベルトの W 関数（主枝。W(z) とも書ける）'),
      sp('W<sub>k</sub>(z)', 'lambertW', 'k, z', 'ランベルトの W 関数（第 k 枝）'),
      { label: 'γ 定数', insert: '\\operatorname{eulergamma}', tooltip: 'オイラーの定数', width: 2, class: 'small' },
      { label: 'G 定数', insert: '\\operatorname{catalan}', tooltip: 'カタランの定数', width: 2, class: 'small' },
      sp('sec', 'sec', 'x', '正割（1 / cos x）', '\\sec'),
      sp('csc', 'csc', 'x', '余割（1 / sin x）', '\\csc'),
      sp('cot', 'cot', 'x', '余接（1 / tan x）', '\\cot'),
      sp('arcsinh', 'arcsinh', 'x', '逆双曲線正弦'),
      sp('arccosh', 'arccosh', 'x', '逆双曲線余弦'),
      sp('arctanh', 'arctanh', 'x', '逆双曲線正接'),
      // 双曲線関数の逆数とその逆関数（文書 21 の RD1・RD15）。逆関数は長押しに
      { ...sp('sech', 'sech', 'x', '双曲線正割（1 / cosh x。長押しで逆関数 arcsech）'), variants: [sp('arcsech', 'arcsech', 'x', '逆双曲線正割（arccosh(1/x)）')] },
      { ...sp('csch', 'csch', 'x', '双曲線余割（1 / sinh x。長押しで逆関数 arccsch）'), variants: [sp('arccsch', 'arccsch', 'x', '逆双曲線余割（arcsinh(1/x)）')] },
      { ...sp('coth', 'coth', 'x', '双曲線余接（1 / tanh x。長押しで逆関数 arccoth）'), variants: [sp('arccoth', 'arccoth', 'x', '逆双曲線余接（arctanh(1/x)）')] },
    ],
  },
]

/** 分野の頁のキー（長押しの候補は、式が長いので短いラベルを付ける） */
type ViewCap = Omit<CalcKey, 'variants'> & { variants?: (CalcKey | string)[] }

/**
 * 分野ごとの見方（文書 25）の頁。キーの表は views/viewNames.ts の VIEW_KEYS で、ready の機能のキーだけを、1 段の幅 9 まで詰めて並べる
 * （キーの無い頁は出さない）
 */
export function viewPages(ready: readonly ViewFeature[], tab?: 'matrix' | 'calc'): { title: string; rows: ViewCap[][] }[] {
  return VIEW_KEY_PAGES.filter((p) => p.tab === tab).map(({ title, groups }) => {
    const rows: ViewCap[][] = []
    let room = 0
    for (const v of groups.flatMap((g) => VIEW_KEYS.filter((k) => k.group === g && ready.includes(k.feature)))) {
      const { variants: _, ...plain } = key(v.label, v.insert, v.ja)
      const cap: ViewCap = v.variants ? { ...plain, variants: v.variants.map((k) => key(k.label, k.insert, k.ja, true)) } : plain
      const width = cap.width ?? 1
      if (width > room) {
        rows.push([])
        room = 9
      }
      rows[rows.length - 1].push(cap)
      room -= width
    }
    return { title, rows: withMore(title, rows) }
  }).filter((p) => p.rows.length > 0)
}

/** 「∑∫∈」のタブの、分野の頁（分割と和・測度） */
export const CALC_VIEW_PAGES = viewPages(READY_FEATURES, 'calc')

/** 「行列」のタブの、分野の頁 */
export const MATRIX_VIEW_PAGES = viewPages(READY_FEATURES, 'matrix')

/** 「f(x)」のタブのページ（引数の段は mathSetup.ts がページの名前で付ける） */
export const FUNCTION_TAB_PAGES: { title: string; rows: KeyRow[] }[] = [
  { title: '基本', rows: [
    [...quickFunctions(), fn('ln', '自然対数'), fn('exp', '指数関数')],
    [fn('arcsin', '逆正弦'), fn('arccos', '逆余弦'), fn('arctan', '逆正接'), NEWTON],
    [fn('sinh', '双曲線正弦'), fn('cosh', '双曲線余弦'), fn('tanh', '双曲線正接'),
      { label: '√', latex: '\\sqrt{#0}', variants: ['\\sqrt[3]{#0}', '\\sqrt[#?]{#0}'] },
      { label: '|x|', latex: '\\left|#0\\right|' }, { label: 'xⁿ', latex: '#@^{#?}', variants: ['#@^{2}', '#@^{3}'] }],
  ] },
  ...FUNCTION_PAGES.map((p) => ({ ...p, rows: withMore<KeyRow[number] & object>(p.title, p.rows as (KeyRow[number] & object)[][]) as KeyRow[] })),
  { title: '整数', rows: [
    [fn('floor', '床関数', { operator: true }), fn('ceil', '天井関数', { operator: true }), fn('round', '四捨五入', { operator: true }), fn('sign', '符号', { operator: true }),
      // 数の書き方（文書 21 の RD5。説明に「読み方:」の行が出る）
      key('[x]', '\\left[#0\\right]', 'ガウス記号 [x] = ⌊x⌋（式の中に置いた、要素が 1 つの角括弧。行の全体の [x] はリスト）'),
      key('{x}', '\\left\\{#0\\right\\}', '小数部分 {x} = x − ⌊x⌋（中身が 1 つの項のとき。{2.7} = 0.7）')],
    [fn('mod', '余り', { operator: true, args: 2 }), fn('min', '最小', { operator: true, args: 2 }), fn('max', '最大', { operator: true, args: 2 }), fn('gcd', '最大公約数', { operator: true, args: 2 }), fn('lcm', '最小公倍数', { operator: true, args: 2 }),
      { ...key('0.3̇', '0.\\dot{#?}', '循環小数 0.3̇ = 1/3（点はくり返す桁の最初と最後の数字に付ける: 0.\\dot{1}4\\dot{2} = 142/999。長押しで上線の形 0.\\overline{142857}）'), variants: ['0.\\overline{#?}'] },
      key('2⅓', '#?\\frac{#?}{#?}', '帯分数 2⅓ = 7/3（整数のすぐ後ろの、整数どうしの分数）')],
    [fn('nCr', '組み合わせ', { operator: true, args: 2 }), fn('nPr', '順列', { operator: true, args: 2 }), '!', { latex: '\\left[#0\\right]', label: '[ ]' },
      {
        ...key('ₙCᵣ', '{}_{#?}\\mathrm{C}_{#?}', '組合せ ₙCᵣ = nCr(n, r)（C_n^r とも書ける。長押しで順列 ₙPᵣ・重複組合せ ₙHᵣ）'),
        variants: ['{}_{#?}\\mathrm{P}_{#?}', '{}_{#?}\\mathrm{H}_{#?}'],
      }],
  ] },
  { title: '複素数', rows: [
    [fn('Re', '実部', { operator: true }), fn('Im', '虚部', { operator: true }), fn('conj', '共役複素数', { operator: true }), { ...fn('arg', '偏角（−π < arg z ≤ π。長押しで大文字の主値 Arg・点 (x, y) の偏角 atan2(y, x)）', { operator: true }), variants: [fn('Arg', '主値の偏角', { operator: true }), fn('atan2', '点 (x, y) の偏角（−π より大きく π 以下。引数は y, x の順）', { operator: true, args: 2 })] }],
    [{ latex: '\\Gamma\\left(#0\\right)', label: 'Γ', tooltip: 'ガンマ関数' }, { latex: '\\imaginaryI', label: 'i' }, { latex: '\\pi' }, 'e', { label: '|z|', latex: '\\left|#0\\right|' }],
    [{ label: 'z ↦', insert: 'z\\mapsto #0' }, { label: 'eⁱᶿ', insert: 'e^{i#0}' }, { label: 'logₐ', insert: '\\log_{#?}\\left(#0\\right)', tooltip: '底 a の対数（長押しで、複素数の主値の対数 Log z = ln|z| + i Arg z）', variants: [fn('Log', '主値の対数 Log z = ln|z| + i Arg z（Log(−1) = πi）', { operator: true })] }],
  ] },
  ...viewPages(READY_FEATURES),
]

/**
 * 関数の別名の表（文書 21 の RD15）: 計算エンジンの名前（autoNames.ts の ENGINE_NAMES）のうち、その名前のキーが無いもの → キーのある名前。
 * キーのある名前は、キーの入れる式を latexToText に通して出てくる名前（\sqrt[3]{x} は surd、\operatorname{H} は heaviside）。
 * 新しい関数を計算エンジンに足したら、キーを作るか、ここに別名として足す（keyboardCoverage.test.ts が確かめる）
 */
export const KEY_ALIASES: Record<string, string> = {
  cosec: 'csc', asin: 'arcsin', acos: 'arccos', atan: 'arctan',
  asinh: 'arcsinh', arsinh: 'arcsinh', argsh: 'arcsinh',
  acosh: 'arccosh', arcosh: 'arccosh', argch: 'arccosh',
  atanh: 'arctanh', artanh: 'arctanh', argth: 'arctanh',
  arsech: 'arcsech', asech: 'arcsech', arcsch: 'arccsch', acsch: 'arccsch', arcoth: 'arccoth', acoth: 'arccoth',
  // 実数の立方根は √ の長押しの ∛（surd(x, 3)。中身が実数なら同じ値）
  cbrt: 'surd',
  unitstep: 'heaviside', diracdelta: 'dirac',
  lngamma: 'loggamma', Li: 'polylog', eulerphi: 'totient', mobius: 'moebius',
  expIntegralEi: 'Ei', expIntegralE: 'En', logIntegral: 'li', sinIntegral: 'Si', cosIntegral: 'Ci', sinhIntegral: 'Shi', coshIntegral: 'Chi',
  sphericalBesselJ: 'sphericalJ', sphericalBesselY: 'sphericalY', productLog: 'lambertW',
}
