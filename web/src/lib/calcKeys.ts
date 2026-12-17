// 数式キーボードの「∑∫∈」のタブのキー（微積・ベクトル・集合と論理の雛形）。
// MathLive を読み込まない（テスト calcKeys.test.ts から、全部のキーが変換できることを確かめるため）。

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
export const CALC_PAGES: { title: string; rows: CalcKey[][] }[] = [
  {
    title: '微積',
    rows: [
      [
        key('Σ', '\\sum_{n=1}^{#?}#?', '総和 Σ（中身は直後の項）'),
        key('Π', '\\prod_{n=1}^{#?}#?', '総積 Π'),
        key('∫ₐᵇ', '\\int_{#?}^{#?}#?\\,dx', '定積分'),
        key('∫dx', '\\int #?\\,dx', '不定積分（積分定数を省く）'),
        key('d/dx', '\\frac{d}{dx}#?', '微分'),
        key('∂/∂x', '\\frac{\\partial}{\\partial x}#?', '偏微分'),
        key('d²/dx²', '\\frac{d^{2}}{dx^{2}}#?', '2 階の微分'),
        key("f′", "#@^{\\prime}", '導関数 f′（定義した関数の後ろに）'),
      ],
      [
        key('lim', LIMIT_TEMPLATE, '極限（片側極限は近づく先に上付きの + または −）'),
        key('Δₓ', '\\Delta_{x}#?', '前進差分 f(x+h) − f(x)（幅は Δ_{x, h}）'),
        key('∇ₓ', '\\nabla_{x}#?', '後退差分 f(x) − f(x−h)'),
        key('δₓ', '\\delta_{x}#?', '中心差分 f(x+h/2) − f(x−h/2)'),
        key('∬_D', '\\iint_{D}#?\\,dA', '平面の領域 D の上の 2 重積分（D の範囲は式の下の欄に書く。線積分・面積分は「積分」のページ）'),
        key('∭_V', '\\iiint_{V}#?\\,dV', '空間の領域 V の上の 3 重積分（V の範囲は式の下の欄に書く）'),
        key('fₓ', '#@_{x}', '偏微分の添字 f_x = ∂f/∂x（定義した関数の名前の後ろに。f_{yx} は y、x の順に微分。添字は x, y, z）'),
        key('D₁f', 'D_{1}#?', '1 番目の変数での偏微分 D₁f（f(x, y) なら ∂f/∂x。D₂f は 2 番目）'),
      ],
      [
        key('{⋮', '\\begin{cases}#? & #?\\\\ #? & \\text{otherwise}\\end{cases}', '場合分け（値 & 条件）'),
        key('±', '\\pm', 'プラスマイナス（両方の符号を描く）'),
        key('∞', '\\infty', '無限大（積分の端・区間の端）'),
        key('…', '\\ldots', 'くり返しの省略（[1, 2, …, 10]・1 + 2 + ⋯ + n・√(2 + √(2 + ⋯))）'),
        key('x°', '#@^{\\circ}', '度'),
        key('f∘g', '\\circ', '関数の合成'),
        key('f(x)=', 'f\\left(x\\right)=#?', '関数の定義'),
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
        key('∫dx', '\\int #?\\,dx', '不定積分（積分定数を省く）'),
        {
          ...key('∫_C f ds', '\\int_{C}#?\\,ds', 'スカラー場の線積分 ∫_C f ds = ∫_a^b f(r(t)) |r′(t)| dt（弧長についての積分。f = 1 なら C の長さ。C は式の下の欄に書く。長押しで ∮）'),
          variants: ['\\oint_{C}#?\\,ds'],
        },
        {
          ...key('∫_C F·dr', '\\int_{C}#?\\cdot d\\mathbf{r}', 'ベクトル場の線積分 ∫_C F · dr = ∫_a^b F(r(t)) · r′(t) dt（接線成分の積分。C の向きで符号が変わる。F は (P, Q, R) か、定義したベクトル場 F⃗。長押しで ∮）'),
          variants: ['\\oint_{C}#?\\cdot d\\mathbf{r}'],
        },
        key('∮_C F·dr', '\\oint_{C}#?\\cdot d\\mathbf{r}', '閉じた曲線の上のベクトル場の線積分 ∮_C F · dr（計算は ∫ と同じ。平面ならグリーンの定理で ∬_D (Q_x − P_y) dA と等しい）'),
        key('∫dx+dy', '\\int_{C}#?\\,dx+#?\\,dy', '座標についての線積分 ∫_C P dx + Q dy = ∫_a^b (P x′(t) + Q y′(t)) dt（(P, Q) · dr と同じ。向きに依る）'),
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
        key('∭_V f dV', '\\iiint_{V}#?\\,dV', '3 重積分（体積分）∭_V f dV（空間の領域 V の上の積分。f = 1 なら V の体積。V を媒介変数で書くと |det J| du dv dw）'),
        key('∭∇·F dV', '\\iiint_{V}\\nabla\\cdot #?\\,dV', '発散の体積分 ∭_V ∇ · F dV（ガウスの発散定理で、V の境界の面の外向きの面積分 ∯ F · dS と等しい）'),
        key('f=', 'f\\left(x,y,z\\right)=#?', 'スカラー場の定義 f(x, y, z) = …（積分の中で f と書ける）'),
        key('F⃗=', '\\vec{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)', 'ベクトル場の定義 F⃗(x, y, z) = (P, Q, R)（積分の中で F⃗ と書ける。ふつうの f・F とは別の名前）'),
        key('∇f', '\\nabla #?', '勾配 ∇f（スカラー場からベクトル場。∫_C ∇f · dr = f(終点) − f(始点)）'),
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
        key('a×b', '\\times', '外積（スカラーなら掛け算）'),
        key('|a|', '\\left|#0\\right|', 'ベクトルの大きさ（スカラーなら絶対値）'),
        key('∠(u,v)', '\\angle\\left(#?,#?\\right)', '2 つのベクトルのなす角'),
      ],
      [
        key('∇f', '\\nabla #?', '勾配 grad'),
        key('∇·F', '\\nabla\\cdot #?', '発散 div'),
        key('∇×F', '\\nabla\\times #?', '回転 rot'),
        key('∇²f', '\\nabla^{2}#?', 'ラプラシアン'),
        key('F⃗=', '\\vec{F}\\left(x,y,z\\right)=\\left(#?,#?,#?\\right)', 'ベクトル場の定義 \\vec{F}(x, y, z) = (P, Q, R)（ベクトルの名前 F は、ふつうの f・F とは別の名前）'),
        key('∭∇·F', '\\iiint_{V}\\nabla\\cdot #?\\,dV', '発散の体積分 ∭_V ∇ · F dV（V は式の下の欄に書く。ガウスの発散定理で、V の境界の面の外向きの面積分 ∯ F · dS と等しい）'),
        key('⊥', '\\perp', '直交 u ⊥ v（u · v = 0）'),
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
        key('Im', '\\operatorname{Im}', '像 Im A（列ベクトルが張る空間）'),
        key('v⃗', '\\vec{#@}', '直前の文字をベクトルの名前にする（v の後に押すと \\vec{v}。v とは別の名前）'),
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
        key("y″", "y''", '2 階の導関数（y″ + y = 0 は 1 本の常微分方程式）'),
        key('mod', '\\bmod', 'a mod b（余り）'),
      ],
      [
        key('∃', '\\exists a\\in\\left[#?,#?\\right],', '存在する（a を範囲で動かした和。2D の x, y の多項式の族は境目が正確、ほかは近似が混ざる）'),
        key('∀', '\\forall a\\in\\left[#?,#?\\right],', '任意の（不等式だけ。近似）'),
        key('max_t', '\\max_{t\\in\\left[#?,#?\\right]}#?', '範囲での最大（64 等分の点での近似）'),
        key('min_t', '\\min_{t\\in\\left[#?,#?\\right]}#?', '範囲での最小（近似）'),
        key('≡', '\\equiv', '合同 a ≡ b（\\pmod{n} を後ろに付ける）'),
        key('(mod n)', '\\pmod{#?}', '合同の法'),
        key('gcd', '\\gcd\\left(#?,#?\\right)', '最大公約数'),
        key('C(n,k)', '\\binom{#?}{#?}', '二項係数'),
      ],
      [
        key('f|ₓ', '\\left.#?\\right|_{x=#?}', '点での値（x に指定した値を代入する）'),
        key('φ(n)', '\\operatorname{totient}\\left(#?\\right)', 'オイラーの φ 関数（n 以下で n と互いに素な数の個数）'),
        key('a⁻¹ mod m', '\\operatorname{modinv}\\left(#?,#?\\right)', '合同式の逆元 modinv(a, m)'),
        key('S(n,k)', '\\operatorname{stirling}\\left(#?,#?\\right)', '第 2 種スターリング数'),
        key('素数?', '\\operatorname{isprime}\\left(#?\\right)', '素数判定（素数なら 1、そうでなければ 0）'),
        key('(n)ᵣ', '\\left(#?\\right)_{#?}', '下降階乗 (n)_r = n(n−1)⋯(n−r+1)（上昇階乗は特殊関数の pochhammer）'),
      ],
    ],
  },
  {
    title: '漸化式',
    rows: [
      [
        key('aₙ₊₁', 'a_{n+1}=#?', '数列の漸化式（初項は a_0 = … の行）'),
        key('aₙ', 'a_{#?}', '数列の項'),
        key('cobweb', '\\operatorname{cobweb}\\left(#?,#?\\right)', 'クモの巣図 cobweb(a₀, N)（開始項・反復回数）'),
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
    title: '集合',
    rows: [
      [
        key('{xy|}', '\\left\\{\\left(x,y\\right)\\mid#?\\right\\}', '集合 {(x, y) | 条件}（平面）'),
        key('{xyz|}', '\\left\\{\\left(x,y,z\\right)\\mid#?\\right\\}', '集合 {(x, y, z) | 条件}（空間）'),
        { ...key('∈', '\\in', '属する（長押しで ∉ 属さない）'), variants: ['\\notin'] },
        key('∣', '\\mid', '集合の区切りの縦線 {点 ∣ 条件}（消してしまったときに。約数 d ∣ 12 にも）'),
        key('∩', '\\cap', '共通部分'),
        key('∪', '\\cup', '和集合'),
        key('∖', '\\setminus', '差集合'),
        key('Aᶜ', '#@^{c}', '補集合'),
      ],
      [
        key('∧', '\\land', 'かつ'),
        key('∨', '\\lor', 'または'),
        key('¬', '\\neg', 'でない'),
        key('⇒', '\\Rightarrow', 'ならば'),
        key('⇔', '\\Leftrightarrow', '同値'),
        key('XOR', '\\oplus', '排他的論理和（どちらか一方だけ）', true),
        key('NAND', '\\barwedge', '否定論理積（両方ではない）', true),
        key('NOR', '\\downarrow', '否定論理和（どちらでもない）', true),
      ],
      [
        key('ℝ', '\\mathbb{R}', '実数'),
        key('ℤ', '\\mathbb{Z}', '整数'),
        key('ℕ', '\\mathbb{N}', '自然数（1 以上）'),
        key('[a,b]', '\\left[#?,#?\\right]', '閉区間'),
        key('[a,b)', '\\left[#?,#?\\right)', '半開区間'),
        key('△', '\\triangle', '対称差（集合の XOR）'),
        key('⋃', '\\bigcup_{k=1}^{#?}#?', '添字で並べた和集合 ⋃_{k=1}^{n}（⋃_{k ∈ S} も）'),
        key('⋂', '\\bigcap_{k=1}^{#?}#?', '添字で並べた共通部分 ⋂_{k=1}^{n}'),
      ],
      [
        // 集合の境界・閉包・内部・外部（文書 11 の BD3）
        key('∂A', '\\partial #?', '境界 ∂A（内点でも外点でもない点。境界の点が A に入るかは別の話）。偏微分は ∂/∂x の形で'),
        key('Ā', '\\overline{#@}', '閉包 Ā（A に境界を全部足したもの。中が数なら共役）'),
        key('A°', '#@^{\\circ}', '内部 A°（境界を全部除いたもの。底が数なら度）'),
        key('ext', '\\operatorname{ext}#?', '外部 ext A（A とまったく重ならない小さい円板がとれる点の全体）', true),
        // 集合の包含と指示関数（文書 21 の RD14）
        {
          ...key('⊆', '\\subseteq', '部分集合（等しくてもよい。A ⊆ B の行は真偽を確かめる。長押しで ⊂（⊆ と同じ）・⊊ 真部分集合・⊈ 部分集合でない・⊇ 含む）'),
          variants: ['\\subset', '\\subsetneq', '\\nsubseteq', '\\supseteq'],
        },
        key('𝟙_A', '\\mathbb{1}_{#?}', '指示関数 𝟙_A（A の中で 1、外で 0。\\mathbf{1}_A と同じ）'),
      ],
    ],
  },
  {
    title: '極限・論理',
    rows: [
      [
        key('limₙ', '\\lim_{n\\to\\infty,n\\in\\mathbb{N}}#0', '数列の極限'),
        key('limₓᵧ', '\\lim_{(x,y)\\to(#?,#?)}#0', '2 変数の極限'),
        key('Tₙ', '\\operatorname{Taylor}\\left(#?,x,0,#?\\right)', 'テイラー多項式 Taylor(f, x, a, n)（中心 a・n 次。多変数は Taylor(f, (x, y), (a, b), n)。説明に多項式が出る。n をスライダーにすると次数を動かせる）'),
        key('crit', '\\operatorname{crit}#?', '停留点 crit f（∇f = 0 の点を探し、ヘッセ行列で極大・極小・鞍点に分ける。1 行にそれだけ。説明に一覧、図に点）'),
        // 上極限・漸近等価・一様収束（文書 21 の RD14）
        { ...key('lim sup', '\\limsup_{n\\to\\infty}#0', '上極限 lim sup（数列は n → ∞、関数は x → a。長押しで下極限 lim inf）'), variants: ['\\liminf_{n\\to\\infty}#0'] },
        key('∼', '#?\\sim #?\\quad\\left(x\\to#?\\right)', '漸近等価 f ∼ g（x → a）: x → a で f/g → 1 かを確かめる'),
        key('⇉', '#?\\rightrightarrows #?\\quad\\left(x\\in\\left[#?,#?\\right]\\right)', '一様収束 f_n ⇉ f（x ∈ [a, b]）: sup|f_n − f| → 0（n → ∞）かを確かめる'),
      ],
      [
        key('Σ∈', '\\sum_{n\\in#?}#?', '集合の上の総和 Σ_{n ∈ S}（S は {1, 4, 9}・1 ≤ n ≤ 10, …・d ∣ 12 など）'),
        key('Π∈', '\\prod_{n\\in#?}#?', '集合の上の総積'),
        key('⋁', '\\bigvee_{k=1}^{#?}#?', '添字で並べた論理和'),
        key('⋀', '\\bigwedge_{k=1}^{#?}#?', '添字で並べた論理積'),
        key('sup', '\\sup_{t\\in\\left[#?,#?\\right]}#0', '上限'),
        key('inf', '\\inf_{t\\in\\left[#?,#?\\right]}#0', '下限'),
        // 部分集合を動く和（文書 21 の RD14）
        key('Σ⊆', '\\sum_{J\\subseteq#?}#?', '部分集合を動く和 Σ_{J ⊆ S}（S は要素を並べた集合。中の |J| は J の要素の数。∅ ≠ J ⊆ S で空集合を除く）'),
      ],
      [
        key('Σm', '\\operatorname{minterms}\\left(#?\\right)', '論理回路の最小項 Σm（番号をカンマで区切る。⚙ を入れなくても読む。論理式を入れると、その式の最小項の番号を出す）'),
        key('ΠM', '\\operatorname{maxterms}\\left(#?\\right)', '論理回路の最大項'),
        key('Σd', '\\operatorname{dontcare}\\left(#?\\right)', '論理回路のドントケア'),
        key('fsm', '\\operatorname{fsm}\\begin{pmatrix}x&0&1\\\\S_0&S_0/0&S_1/0\\\\S_1&S_0/0&S_1/1\\end{pmatrix}', '順序回路の状態遷移表（2 状態の例）'),
      ],
    ],
  },
]

const pm = (rows: number, cols: number, env = 'pmatrix') =>
  `\\begin{${env}}${Array.from({ length: rows }, () => Array.from({ length: cols }, () => '#?').join(' & ')).join('\\\\ ')}\\end{${env}}`

/**
 * 「行列」のタブ: 行列・ベクトルの雛形と演算（∑∫∈ の奥まで行かなくても、1 回で開けるように）。
 * tr・det・rank は、名前の前に付けると値になる（その行だけなら、説明に値が出る）
 */
export const MATRIX_ROWS: CalcKey[][] = [
  [
    key('(⋮⋮)', pm(2, 2), '2×2 の行列（大きさは、行列の中で出る帯・Enter・カンマで変える）'),
    key('(⋮⋮⋮)', pm(3, 3), '3×3 の行列'),
    key('(⋮)₂', pm(2, 1), '2 成分の列ベクトル'),
    key('(⋮)₃', pm(3, 1), '3 成分の列ベクトル'),
    key('[⋮⋮]', pm(2, 2, 'bmatrix'), '2×2 の行列（角括弧）'),
    key('|⋮⋮|', pm(2, 2, 'vmatrix'), '2×2 の行列式（1 行にそれだけなら、列ベクトルが張る平行四辺形）'),
    key('|⋮⋮⋮|', pm(3, 3, 'vmatrix'), '3×3 の行列式（平行六面体）'),
    key('A=', 'A=' + pm(2, 2), '行列の定義 A = …（ほかの式で A と書ける）', true),
  ],
  [
    key('det', '\\det #?', '行列式 det A（その行だけなら値が出る）'),
    key('tr', '\\operatorname{tr}#?', 'トレース tr A（対角成分の和。その行だけなら値が出る）'),
    key('rank', '\\operatorname{rank}#?', '階数 rank A'),
    key('Aᵀ', '#@^{T}', '転置（直前の行列に付ける）'),
    key('A⁻¹', '#@^{-1}', '逆行列'),
    key('Aⁿ', '#@^{#?}', '行列のべき（20 までの整数）'),
    key('ker', '\\ker #?', '零空間 ker A（1 行にそれだけなら、点・直線・平面。説明に式も出る。固有値 λ の固有空間は ker(A − λI)、I・E は単位行列）'),
    key('Im', '\\operatorname{Im}#?', '像 Im A（列ベクトルが張る空間。1 行にそれだけなら、点・直線・平面。説明に式も出る）'),
    key('eig', '\\operatorname{eig}#?', '固有値と固有空間（1 行にそれだけ。説明に固有値ごとの固有空間の式、図に固有ベクトル）'),
    // クロネッカー積と直和（文書 21 の RD14。数どうしの ⊕ は排他的論理和のまま）
    { ...key('A⊗B', '\\otimes', 'クロネッカー積 A ⊗ B（行列どうし。長押しで直和 A ⊕ B（ブロック対角））'), variants: ['\\oplus'] },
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
    key('a×b', '\\times', '外積'),
    key('⟨a,b⟩', '\\left\\langle#?,#?\\right\\rangle', '内積 ⟨a, b⟩'),
    key('‖a‖', '\\left\\Vert#0\\right\\Vert', 'ノルム（大きさ）', true),
    key('Aᵢⱼ', '#@_{#?,#?}', '成分 A_{i,j}'),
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
]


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
      [call('tube', 'γ, r', '曲線に沿う管'), call('lk', 'γ₁, γ₂', '絡み数'), key('z ↦', 'z\\mapsto #0', '等角写像', true)],
      [call('fourier', 'f, N', 'フーリエ級数'), call('fourier', 'f, N, P', '周期を指定するフーリエ級数', '周期指定'), call('epicycles', 'γ, N, τ', '周転円')],
    ],
  },
  {
    title: '式変形',
    rows: [
      [call('factor', '式', '因数分解'), call('expand', '式', '展開'), call('apart', '式', '部分分数分解')],
      [key('ℒ', '\\mathcal{L}\\left[#0\\right]', 'ラプラス変換（t の式。後ろに (2) と書くと s = 2 での値）'), key('ℒ⁻¹', '\\mathcal{L}^{-1}\\left[#0\\right]', '逆ラプラス変換（s の式）'),
        key('H', '\\operatorname{H}\\left(#0\\right)', 'ヘヴィサイドの階段関数'), key('δ', '\\delta\\left(#0\\right)', 'ディラックのデルタ関数')],
      [key('Res', '\\operatorname{Res}_{z=#?}#0', '留数（点・式）'), key('ind', '\\operatorname{ind}_{|z|=1}\\left(#0\\right)', '回転数（単位円の例）'),
        key('PV∫', '\\operatorname{PV}\\int_{#?}^{#?}#0\\,dt', 'コーシーの主値積分')],
    ],
  },
]

export const LINEAR_KEYS = [
  [call('diagonalize', 'A', '対角化'), call('jordan', 'A', 'ジョルダン標準形')],
  [call('gramschmidt', 'A', 'グラム・シュミットの正規直交化'), key('x ↦ Ax', '\\vec{x}\\mapsto #0\\vec{x}', '線形写像（行列 A を入れる）', true)],
  [call('gramschmidt', 'u, v', 'ベクトルを正規直交化', '直交化 (u,v)'), key('Aᵀ', '#@^{T}', '転置'), key('A⁻¹', '#@^{-1}', '逆行列')],
]
