// 分野ごとの見方のつなぎ（文書 25 の FV0a。web/src/lib/views/）のテスト。実行: npm test -- views
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { existsSync, readFileSync } from 'node:fs'
import { latexToText } from './latex.ts'
import { FUNCTION_SHORTCUTS } from './autoNames.ts'
import { keyInsert } from './keyboardSymbols.ts'
import { OLD_SAMPLE_GROUPS, SAMPLE_GROUPS } from './samples.ts'
import { strayTitles } from './samples/views/index.ts'
import { hasFeature, VIEW_FEATURES } from './views/features.ts'
import { frameCount, frameOf, isBlank, part, readScene } from './views/scene.ts'
import { keepView, patchView, savedViewSettings, takesFigures, viewRequest } from './views/settings.ts'
import { groupDefinition } from './groupText.ts'
import { VIEW_KEYS, VIEW_NAMES, viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// 1. 名前の表は、計算エンジンの表（core/src/views/mod.rs の VIEWS・CALLS）と同じ
const engine = readFileSync(new URL('../../../core/src/views/mod.rs', import.meta.url), 'utf8')
const table = (name: string) => /&\[\s*([\s\S]*?)\n\];/.exec(engine.slice(engine.indexOf(` const ${name}:`)))![1]
const entries = [...table('VIEWS').matchAll(/\("(\w+)", "(\w+)"/g)].map((m) => [m[1], m[2]])
const calls = [...table('CALLS').matchAll(/\("(\w+)"/g)].map((m) => m[1])
// 見本・今ある命令・別の綴り（Cov は cov と同じ）・記号や言葉で書くもの（P(…)・𝔼[…]・「〜が収束」）は、名前の表に無くてよい
const own = (n: string) => !['viewprobe', 'mapping', 'permutation', 'orbit', 'prob', 'mean', 'var', 'converges', 'Cov'].includes(n)
check('命令の名前', VIEW_NAMES.map((v) => v.name).sort(), [...new Set([...entries.map((e) => e[0]), ...calls])].filter(own).sort())
for (const [name, feature] of entries.filter((e) => own(e[0]))) check(`${name} の機能`, VIEW_NAMES.find((v) => v.name === name)?.feature, feature)
const features = new Set([...table('SHAPES').matchAll(/\("(\w+)"/g)].map((m) => m[1]))
check('機能の名前', VIEW_FEATURES.filter((f) => !features.has(f) && !entries.some((e) => e[1] === f)), ['surface_geometry', 'timefreq', 'sound', 'jumps', 'convexity', 'joint', 'bands', 'convergence', 'plane_transform', 'tripleslices', 'orbit', 'surface_area', 'support', 'approach', 'partial_sums', 'sight', 'fibres', 'truth_forms', 'upper_end', 'both_sides', 'singular', 'term_arrows', 'motion', 'complex_zeros', 'complex_map'])

// 2. 4 文字以上の名前は、打った字が立体の名前になる。fit・act は文字の積のまま
check('打った字', ['table', 'cells', 'frame', 'descent', 'interp'].map((n) => FUNCTION_SHORTCUTS[n]), ['table', 'cells', 'frame', 'descent', 'interp'].map((n) => `\\operatorname{${n}}`))
check('fit・act', [FUNCTION_SHORTCUTS.fit, FUNCTION_SHORTCUTS.act], [undefined, undefined])

// 3. キーは全部、空欄を埋めると計算エンジンの文になる。どの命令にもキーがある
for (const k of VIEW_KEYS) {
  try {
    latexToText(keyInsert(k.insert))
  } catch (e) {
    check(`キー ${k.label}`, (e as Error).message, '')
  }
}
check('命令のキー', VIEW_NAMES.filter((v) => !VIEW_KEYS.some((k) => k.label === v.name || k.variants?.some((w) => w.label === v.name))).map((v) => v.name), [])

// 4. 行の左辺の名前（計算エンジンの Claim の代表と同じ名前。形だけで分かるものだけ）
const names: [string, string | null][] = [
  [String.raw`X\sim N(0,1)`, 'X'],
  [String.raw`X_1\sim N(0,1)`, 'X1'],
  [String.raw`X_k\sim\operatorname{Exp}(2)`, 'X'],
  [String.raw`X,Y\sim U(0,1)`, 'X'],
  [String.raw`\varepsilon_n\sim N(0,1)`, 'varepsilon'],
  [String.raw`\theta\sim U(0,2\pi)`, 'theta'],
  [String.raw`a_{n+1}(i,j)=a_n(i-1,j)`, 'a'],
  [String.raw`F_{n+1}(x)=1+F_n(x)`, 'F'],
  [String.raw`D(i,0)=i`, 'D(i,0)'],
  [String.raw`L=[1,2,4]`, 'L'],
  [String.raw`L_2=\left[1,2,4\right]`, 'L2'],
  [String.raw`P=[(0,1),(1,2)]`, null],
  [String.raw`A=\operatorname{hull}(P)`, 'A'],
  [String.raw`A_1=\operatorname{hull}(P)\cup\operatorname{hull}(Q)`, 'A1'],
  [String.raw`y=\operatorname{area}(\operatorname{hull}(P))`, null],
  [String.raw`X_{i,j}\sim U(0,1)`, 'X'],
  // 行列の分解に付けた名前（文書 37 の LN6。代表は初めの名前）
  [String.raw`\left(Q,R\right)=\operatorname{qr}\left(A\right)`, 'Q'],
  [String.raw`(U_1,\Sigma,V)=\operatorname{svd}(A)`, 'U1'],
  [String.raw`(x,y)=(1,2)`, null],
  // 波括弧なしで届くギリシャ文字の関数（文書 32 の BA11）
  [String.raw`\phi(i,j)=ij`, 'phi'],
  [String.raw`\theta(t)=t^2`, 'theta'],
  [String.raw`\phi=1`, null],
  // 関係・漸近・今までの書き方は、機能の名前でない
  [String.raw`x\sim y`, null],
  [String.raw`x\sim y\iff x-y\in\mathbb{Z}`, null],
  [String.raw`f(x)\sim x^2`, null],
  [String.raw`y=x^2`, null],
  [String.raw`L\left(f\right)\left(x\right)=\lim_{k\to0}\frac{f\left(x+k\right)-f\left(x\right)}{k}`, 'L'],
  [String.raw`J_1\left(f\right)\left(x\right)=\int_{0}^{x}f\left(t\right)dt`, 'J1'],
  [String.raw`L\left(J\left(p\right)\right)\left(x\right)=p\left(x\right)`, null],
  [String.raw`s\in\partial f\left(0\right)`, null],
  [String.raw`c\in\partial A`, 'c'],
  [String.raw`f(x,y)=0`, null],
  [String.raw`x'=y,y'=-x`, null],
  // 数列・多項式の作用素（文書 37 の LN7）
  [String.raw`T(a)_n=a_{n+1}`, 'T'],
  [String.raw`(Ta)_n=a_{n+1}`, 'T'],
  [String.raw`\Delta(a)_n=a_{n+1}-a_n`, 'Delta'],
  [String.raw`(Tf)(x)=\int_0^xf(t)\,dt`, 'T'],
  [String.raw`(T_af)(x)=f(x-a)`, 'T'],
  [String.raw`(\tau_af)(x)=f(x-a)`, 'tau'],
  [String.raw`(T_1f)(x)=(T_2f)(x)`, null],
  [String.raw`S(a)_1=0,\ S(a)_n=a_{n-1}`, 'S'],
  [String.raw`(x)_3=6`, null],
  [String.raw`\langle f,g\rangle=\int_0^1f(x)g(x)\,dx`, 'inner'],
  [String.raw`\langle a,b\rangle=\sum_{n=1}^\infty a_nb_n`, 'inner'],
  [String.raw`\langle u,v\rangle=0`, null],
  [String.raw`a\in\ell^2`, null],
  [String.raw`a\in c_{00}`, null],
  // 環・体・加群（文書 42 の ST8）
  [String.raw`K=\mathbb F_2[t]/(t^2+t+1)`, 'K'],
  [String.raw`a=[t]`, 'a'],
  [String.raw`I=(4)\text{ in }R`, 'I'],
  [String.raw`\alpha=1+\sqrt2\text{ in }K`, 'alpha'],
  [String.raw`Q=R/(4)`, 'Q'],
  [String.raw`K=\mathbb Q(\sqrt2)`, 'K'],
  [String.raw`U=R^\times`, 'U'],
  [String.raw`T=M[4]`, 'T'],
  [String.raw`a=[2]`, null],
  [String.raw`I=(4)`, null],
  [String.raw`2\cdot3=0\text{ in }R`, null],
  // 添字を共有するテンソル（core/src/views/shared_index.rs）
  [String.raw`Y=D_{\{P,Q\}}(2)\otimes D_{\{Q,R\}}(2)`, 'Y'],
  [String.raw`Y=\operatorname{share}(\{P,Q,R\},2)`, 'Y'],
  [String.raw`Y=D_I(4)`, 'Y'],
  [String.raw`U=\sum_{j=2}^d(e_1\otimes e_j\otimes e_j)`, 'U'],
  [String.raw`Z_n=Y^{\otimes n}-2^nY^{\otimes n}`, 'Z'],
  [String.raw`Y^{\otimes n}=Z_n+G_n+L_n`, null],
  [String.raw`\operatorname{share}(\{P,Q,R\},2)`, null],
  // 番号 2 つの関数と、1 つずつ書いた点（core/src/textbook/two_indices.rs）
  [String.raw`\psi_{j,k}(x)=2^{j/2}\psi(2^jx-k)`, 'psi'],
  [String.raw`B_i^n(t)=t^i`, 'B'],
  [String.raw`N_{i,0}(t)=1`, 'N'],
  [String.raw`P_{0,1}=(0,1,0)`, 'P'],
  [String.raw`B_2^3(t)>0`, null],
  // 写像から決まる計量（core/src/derivatives/induced.rs）
  [String.raw`g=(DS)^\top DS`, 'g'],
  [String.raw`g_{ij}=\partial_iS\cdot\partial_jS`, 'g'],
  [String.raw`G=A^\top A`, null],
  // 番号の座標の宣言（core/src/numbered.rs）
  [String.raw`x\in\mathbb{R}^5`, 'x'],
  [String.raw`(x_1,\dots,x_n)\in\mathbb R^n`, 'x'],
  [String.raw`x\in\mathbb{R}^3`, 'x'],
  [String.raw`x_4=\cdots=x_{100}=a`, 'x_tied4'],
  [String.raw`x_4=x_5=\cdots=x_{9}=0.1`, 'x_tied4'],
  [String.raw`x_4=x_5`, null],
  [String.raw`x\in\mathbb{R}`, null],
  [String.raw`(1,2)\in\mathbb R^2`, null],
]
for (const [latex, want] of names) check(latex, viewDefinitionName(latexToText(latex)), want)
// PA=LU は分解の行（文書 37 の LN3）
// K=γ_1-2γ_2・S=D+F は、名前の和と差に付けた名前（文書 39 の鎖。左の名前を決める行なので、名前は正しい）
// B=Λ^2A は小行列式の行列に付けた名前（文書 40 の EA3）。形式を成分に持つ行列 A も名前（文書 39 の WF4）
// f⋆g=… は関数どうしの演算の宣言、h=u⋆v はその値に付けた名前（文書 43）
// 今のサンプルの行は、どれも機能の行にならない（定義の名前の見分けが前と同じ）。C_0 = {…} は集合の漸化式の初めの段（文書 26 の SN17）、B = hull(Q) は凸包に付けた名前、g = dx² + … と V = (df)^♯ は計量とベクトル場（文書 39 の WF4）、K = (…) と T = (演算表) は代数（文書 32 の BA2）、G = (ℤ/12ℤ,+)・(a,s)⋆(b,t) = … は構造（文書 31 の LF6）、K = (Up(W,R), ⊆)・K = (𝒪(ℝ), …)・a = span{…} は文書 32 の BA10、φ(i,j) = … はギリシャ文字の関数、U = span{…}・V = ℝ[t]_{≤2}・x⊕y = …・a⊙x = … は空間（文書 37 の LN5）、ω = x dy − y dx・A = P dx + Q dy は微分形式（文書 36 の RG2）、K(P,Q)(x,y) = … は括弧が 2 つの定義（文書 29）、L(f)(x) = … は自分で決めた微分・積分（文書 41 の CG2。隠した行も定義と分かるように）、μ(A) = ∫_A … は平面の測度（文書 41 の CG9）、G = ℤ/nℤ は剰余の集合（文書 42 の ST4）、K = ⋂ C_n は終わりの無い共通部分に付けた名前（文書 42 の ST9）
const taken = SAMPLE_GROUPS.flatMap((g) => g.samples.flatMap((s) => s.items)).filter((it) => {
  try {
    // 番号の付いた族 x_i=…,\quad 1\le i\le n と、関数の列 f_{n+1}(x)=…・g_n(x)=…、点の所属 p\in D（samples/countable.ts）・縮約 C_{ij}=\sum_k…（samples/views/opened.ts）は、名前が正しい
    if (/^[A-Za-z]_(?:[a-z]|\{[a-z]{2,}\})=.*,\\quad |^[fg]_(?:n|\{n\+1\})\(x\)=|^p\\in D$|^C_\{ij\}=\\sum_k/.test(it.latex)) return false
    // 番号の付いたテンソル T_{ijk}=…（samples/views/tensors.ts）の名前 T も正しい
    if (/^[A-Z]_\{ijk\}=/.test(it.latex) || /^T=.*\\otimes.*\\otimes/.test(it.latex)) return false
    // 曲面から決まる計量 g_{ij}=∂_iS·∂_jS（samples/views/tensorFields.ts）の名前 g も正しい
    if (it.latex.startsWith('g_{ij}=')) return false
    // 番号 2 つの関数 ψ_{j,k}(x)=…・B_i^n(t)=… と点 P_{0,1}=…（core/src/textbook/two_indices.rs）も、名前が正しい
    if (/^(?:[A-Zc]|\\psi)_(?:\{\w,\w\}|i\^n)(?:\\left\(\w\\right\))?=/.test(it.latex) && !/_\{1\\le/.test(it.latex)) return false
    // 下付きがスライダーの経路 γ_s(t)=…（core/src/complex_rows/deform.rs）の名前 γ も正しい
    if (/^\\gamma_s\\left\(t\\right\)=/.test(it.latex)) return false
    // 宣言 Z∈ℂ³・s∈ℂ、体 K=ℚ(√2)、群の台 G=ℤ/4ℤ、番号の付いた作用素 (T_af)(x)=…（samples/declared.ts）も、名前が正しい
    if (/^(?:Z\\in\\mathbb C\^3|s\\in\\mathbb C|K=\\mathbb Q\\left\(\\sqrt2\\right\)|G=\\mathbb Z\/4\\mathbb Z|\\left\([A-Z]_[a-z]f\\right\)\\left\(x\\right\)=f.*)$/.test(it.latex)) return false
    // 群の言葉で決めた名前 H=⟨4⟩・G=D_4 と宣言 H ⊴ G（文書 42 の ST5）は、名前が正しい（groupText.test.ts が見る）
    if (groupDefinition(latexToText(it.latex)) !== null) return false
    return viewDefinitionName(latexToText(it.latex)) !== null
  } catch {
    return false
  }
})
// K=𝔽₃[t]/(f)・a=[t]・R=ℤ/nℤ は環の行（文書 42 の ST8）
// σ ∈ ℂ は媒介変数の宣言（core/src/declare/source.rs）
// Y = D_{P,Q,R}(2)・U = Σ e_1⊗e_j⊗e_j は、添字を共有するテンソルに付けた名前（core/src/views/shared_index.rs）
// x ∈ ℝ^5 は番号の座標の宣言（出入りすると、x を使う行を計算し直す。core/src/numbered.rs）
// A ∈ ℝ^{50×3} は形だけの宣言（出入りすると、A を使う行を計算し直す。core/src/tensors/networks.rs）
// U=[1,2,…] は、遅れの積の入力の並びに付けた名前（core/src/views/histories/lags.rs）
check('サンプルの行', taken.filter((it) => !it.latex.startsWith('U=') && !/^\\(?:sigma|tau)\\in\\mathbb\{C\}$|^x\\in\\mathbb\{R\}\^|^K=\\mathbb\{F\}_.*\\left\[t\\right\]\/|^K=\\mathbb\{Q\}\\left\(\\sqrt|^a=\\left\[t\\right\]$|^R=\\mathbb\{Z\}\/|^f:\\mathbb\{R\}\^\{2\}\/W|^G=\\mathbb\{Z\}\/|^(?:J=E_|K=\\gamma|S=D\+F)|^\\star_\{[GH]\}:|^f\\star g=|^h=u\\star v$|^a\\o(?:plus|times) b=|\\right\)\\star\\left\(c|^M=\\left\(H,|^\\[mn]u\\left\(A\\right\)=|^A=\\begin\{pmatrix\}0&dx|^d[A-Z]_t=|\\sim|^PA=LU$|^(?:c|P|[pq]_k|\\zeta_[ik]|\\xi_i|\\eta_j|\\tau_k|\\sigma_i)\\in|^\\Delta|_\{n\+1\}\\left\(|,0\\right\)|\\left\(0,|^[a-z]_[nk]\\left\(x\\right\)=|^v_(?:0=\\varnothing$|3=)|^[A-Z]_0=(?:\\left\\\{|\\varnothing)|^d\\[mn]u=|^\\[mn]u=|^[A-Z]=\\operatorname\{(?:hull|polar|Up|Sub)\}|^[a-z]=\\operatorname\{span\}|^[A-Z]=\\left\(\\(?:operatorname\{Up\}|mathcal\{O\})|^[A-Z]=\\left\((?:\\left(?:\\\{|\[)|[DES],|\\mathcal|\\mathbb\{)|\\star\\left\(|^[A-Z]=\\begin\{pmatrix\}\\l(?:and|or)&|^\\(?:phi|theta|rho|sigma)\\left\(|^\\sigma=\\begin\{pmatrix\}|\\operatorname\{svd\}|^(?:\\omega|\\alpha|A)=.*\\,d[xyz]|^g=dx\^2\+|^V=\\left\(df\\right\)\^\{\\sharp\}$|^[A-Z]\\left\([^()]*\\right\)\\left\([^()]*\\right\)=|^[A-Z]=\\operatorname\{span\}|^\\left\\langle f,g|^V=\\mathbb\{R\}\\left\[|^[xa]\\(?:oplus|odot|star) [xy]=|^[A-Z]=\\Lambda\^|^K=\\bigcap_|^[A-Z]\\in\\mathbb\{R\}\^\{.*\\times|^Y=D_\{/.test(it.latex)).map((it) => it.latex), [])

// 5. ⚙ の値: 保存の検査・書き換え・計算エンジンへ送る文
check('保存', savedViewSettings({ n: 100, on: true, kind: '上側', bad: { a: 1 }, 'x=y': 1, nan: NaN }), { n: 100, on: true, kind: '上側' })
check('保存なし', [savedViewSettings(undefined), savedViewSettings([]), savedViewSettings({}), savedViewSettings('n=1')], [undefined, undefined, undefined, undefined])
check('書き換え', [patchView({ n: 1, m: 2 }, { n: undefined, k: 3 }), patchView({ n: 1 }, { n: undefined })], [{ m: 2, k: 3 }, undefined])
check('覚えさせる値', [keepView({ left: '-3' }, { left: '-10', right: '10' }), keepView(undefined, {})], [{ left: '-3', right: '10' }, undefined])
check(
  '送る文',
  viewRequest({ n: 100, on: false }, [
    { name: 'X', view: { seed: 7 }, ranges: [] },
    { name: 'c', ranges: [['t', '0', '2 pi']] },
  ]),
  'n=100\non=false\n@X seed=7\n@c range.t=0,2 pi',
)
check('値が無ければ空', viewRequest(undefined, [{ name: 'f', ranges: [] }]), '')
check('図形を使う命令', [takesFigures(latexToText(String.raw`\operatorname{act}(S,f)`)), takesFigures('y=x^(2)')], [true, false])

// 6. どの行に ⚙・欄を出すか
const row = (latex: string, kind?: string, feature?: string) =>
  ({ latex, kind, ...(feature ? { scene: { feature } } : {}) }) as unknown as Parameters<typeof hasFeature>[0]
const shown = (r: Parameters<typeof hasFeature>[0]) => VIEW_FEATURES.filter((f) => hasFeature(r, f))
// ε と δ（文書 30 の DF3）は、極限・関数・数列の行の全部に出る
check('関数の行', shown(row('y=x^2', 'y = f(x)')), ['timefreq', 'sound', 'jumps', 'neighborhood'])
check('横向きの関数の行', shown(row('x=y^2', 'x = f(y)')), ['jumps'])
check('定義域つきの関数の行', shown(row('y=x^2,0<x<1', '陰関数の曲線（不等式で切り取り）')), ['jumps'])
check('切り取った円の行', shown(row('x^2+y^2=1,x>0', '陰関数の曲線（不等式で切り取り）')), [])
check('曲面の行', shown(row('z=x+y', 'z = f(x, y)')), ['neighborhood', 'plane_transform', 'tripleslices', 'fuzzy'])
check('値だけの行（3D）', shown({ ...row('1+1', 'z = f(x, y)'), value: { re: 2, im: 0 } as never }), [])
check('関数の定義の行', shown(row('f(x)=x^2', 'f の定義（y = f(x)）')), ['timefreq', 'sound', 'jumps', 'neighborhood'])
check('数列の行', shown(row('a_n=n', 'a の定義（数列の点）')), ['spread', 'timefreq', 'sound', 'neighborhood', 'convergence'])
check('ほかの行', [shown(row('x^2+y^2=1', '陰関数の曲線')), shown(row('a=1', 'パラメータ'))], [[], []])
check('漸化式の ∀n の行', shown(row('z_n', '不等式の領域（∀n は n = 1〜100 まで調べた近似。塗っていない点は、…）')).includes('orbit'), true)
check('番号を全部調べた行', shown(row('z_n', '不等式の領域')).includes('orbit'), false)
check('描いた機能', shown(row('u_t=u_{xx}', '時間発展', 'evolve')), ['evolve'])
check('誤りの行は命令の名前で', shown(row(String.raw`\operatorname{act}(S,f)`)), ['act'])

// 台が開区間の構造の行 M=((-1,1),⋆) のサンプルには、集合の印が要る（印が無いと、保存した行と同じ {-1,1} の 2 個の元と読む）
const openCarrier = SAMPLE_GROUPS.flatMap((g) => g.samples.flatMap((s) => s.items)).filter((it) => /=\\left\(\\left\([^()]*,[^()]*\\right\),\\(?:oplus|star|otimes|odot|cdot)/.test(it.latex))
check('開区間の台のサンプル', [openCarrier.length > 0, openCarrier.filter((it) => it.options?.view?.line !== true).map((it) => it.latex)], [true, []])

// 7. サンプルを足す欄の題名の書き間違い
check('欄の題名', strayTitles(OLD_SAMPLE_GROUPS), [])

// 8. 計算エンジンの絵を読む（Worker と同じ手順）。WASM を作っていなければ飛ばす（CI は先に作る）
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('views: WASM が無いので、絵の受け渡しは飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const draw = (latex: string, view: string) => {
    const source = latexToText(latex)
    api.definitions(source)
    api.view_settings(view)
    const none = new Float64Array(0)
    const r = api.plot(
      source, new Float64Array([-10, 10, -10, 10, -10, 10]), 60, 40, '', none, '', none, '', 3, new Uint32Array([0, 1, 2]), new Float64Array(3),
      new Float64Array(6).fill(NaN), '', none, 16, new Float64Array(10), new Float64Array(5), 0, 0, false, true, 1, true, 0,
    )
    return { kind: r.kind, scene: readScene(r.scene_head(), () => r.take_scene_data()), positions: r.take_positions().length }
  }
  const { kind, scene } = draw(String.raw`\operatorname{viewprobe}((1,2),5)`, 'points=9')
  if (!scene) throw new Error('見本の絵が届かない')
  check('見出し', [kind, scene.feature, scene.over, scene.problem], ['部品の見本', 'probe', false, null])
  check('部品の数', [scene.lines.length, scene.points.length, scene.fills.length, scene.arrows.items.length, scene.labels.length, scene.handles.length], [3, 4, 1, 1, 1, 1])
  check('線', [part(scene, scene.lines[0]).length, [...part(scene, scene.lines[0]).slice(0, 3)], part(scene, scene.lines[0].values!).length], [27, [1, 2, 0], 9])
  check('線の切れ目', part(scene, scene.lines[1]).some(Number.isNaN), true)
  check('点の役目', scene.points.map((p) => p.role), ['main', 'closed', 'open', 'warn'])
  check('かたまり', [scene.fills[0].pieces, scene.fills[0].tags, scene.fills[0].pick], [[0, 3], ['もと', '写し'], 'piece'])
  check('マス目', [scene.cells?.kind, scene.cells?.w, scene.cells?.h, part(scene, scene.cells!).length, scene.cells?.index?.first], ['class', 4, 3, 12, [1, 1]])
  check('コマ', [frameCount(scene), scene.frames?.name, scene.frames?.texts.length, [...part(scene, scene.frames!.times)]], [5, '段', 5, [0, 1, 2, 3, 4]])
  for (const t of scene.frames!.tracks) {
    // 1 コマの数は、相手の層の数と合う
    const layer = t.layer === 'lines' || t.layer === 'points' || t.layer === 'fills' ? scene[t.layer][t.index].n : t.layer === 'arrows' ? scene.arrows.n : scene.cells!.n
    const want = { all: layer, axis: layer / 3, values: t.layer === 'cells' ? layer : layer / 3, raised: layer / 3, shown: 2 }[t.part]
    check(`コマ ${t.layer} ${t.part}`, frameOf(scene, t, 4).length, want)
  }
  check('小さなグラフ', [scene.graphs[0].title, part(scene, scene.graphs[0].xs).length, scene.graphs[0].series.map((s) => s.name), scene.graphs[0].follow], ['端の高さ', 5, ['左', '右'], 'frames'])
  check('つかめる点', scene.handles[0], { at: [1, 2, 0], write: [{ number: 0 }, { number: 1 }, null], within: null })
  check('ボタン', scene.actions, [{ label: '点の数を 2 倍にする', set: ['points', '18'] }])
  check('覚えさせる値', keepView({ points: 9 }, scene.keep), { left: '-10', points: 9 })
  check('種類の文と注', [kind, scene.notes], ['部品の見本', ['線の点は 9 個']])
  // 今までの道の絵に重ねる行・機能でない行
  const over = draw(String.raw`y=x+\operatorname{viewprobe}(2)`, '')
  check('重ねる絵', [over.scene?.over, over.scene?.lines.length, over.positions > 0], [true, 1, true])
  const plain = draw('y=x^2', '')
  check('ふつうの行', [plain.scene, plain.kind], [null, 'y = f(x)'])
  // 書き直した行は、機能の名前だけの絵（⚙ を出すため）
  const rewritten = draw(String.raw`X\sim\operatorname{viewprobe}(2,1)`, '')
  check('書き直した行', [rewritten.scene?.feature, rewritten.scene?.over, rewritten.scene && isBlank(rewritten.scene)], ['probe', true, true])
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('views: すべて成功')
