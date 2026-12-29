// 行列と流れの展開の、欄を出す行の見分け・木の図・一緒に渡す行（lib/views/expansionRows.ts）。実行: npm test
import { latexToText } from './latex.ts'
import { branches, drawTree, expansionKind, expansionRowsFor, showsExpansion } from './views/expansionRows.ts'
import { complexRowsFor, isComplexRow } from './views/complexRows.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`× ${name}\n   結果 ${JSON.stringify(got)}\n   期待 ${JSON.stringify(want)}`)
}
const R = String.raw
const ODE = '常微分方程式の解曲線'
const COLUMNS = '行列の列ベクトル'

// ---- 欄を出す行 ----
const kind = (latex: string, text = '', view?: Record<string, boolean>) => expansionKind({ latex, kind: text, view })
check('S^3', kind(R`S^3`, COLUMNS), 'symmetric')
check('F(S)', kind(R`F\left(S\right)`, COLUMNS), 'symmetric')
check('e^S', kind(R`e^{S}`, COLUMNS), 'symmetric')
check('入れた後（種類の文が替わる）', kind(R`S^3`, '対称行列の関数 F(S) = a₀I + a₁S + a₂S²', { exp: true }), 'symmetric')
check('行列の名前だけ', kind('S', COLUMNS), null)
check('転置', kind(R`S^{\mathsf T}`, COLUMNS), null)
check('指数の積', kind(R`e^{tA}e^{tB}`, '指数の積 e^X e^Y（2×2 の行列。t = 1 のとき）'), 'product')
check('指数 1 つ', kind(R`e^{tA}`, 'e^(tA)（2×2 の行列。x\' = Ax の流れで、t 秒後の点は e^(tA) x）'), null)
check('指数の和', kind(R`e^{x}+e^{y}`, 'z = f(x, y)'), null)
check('ふつうの指数の積', kind(R`e^{x}e^{y}`, 'z = f(x, y)'), null)
check('積の積分', kind(R`\prod_0^1\left(I+A\left(s\right)\,ds\right)`, '積の積分（2×2 の行列）'), 'ordered')
check("U'=A(t)U", kind(R`U'=A\left(t\right)U`, 'U の定義'), 'ordered')
check("y'=y^2", kind(R`y'=y^2`, ODE), 'tree')
check('連立', kind(R`x'=y,y'=-\sin x`, ODE), 'tree')
check('2 階', kind(R`y''=-y`, ODE), null)
check('流れ', kind(R`F\left(x,y\right)=\left(2+\cos x,\sin y\right)`, 'F の定義（ベクトル場）'), 'flow')
check('グラフ', kind('y=x^2', 'y = f(x)'), null)
check('誤りの行', expansionKind({ latex: 'S^3', kind: COLUMNS, error: 'x' }), null)
check('周期の無い流れは ⚙ だけ', showsExpansion({ latex: R`\left(y,-x\right)`, kind: 'ベクトル場' }), false)
check('周期のある流れ', showsExpansion({ latex: R`\left(\sin y,\cos x\right)`, kind: 'ベクトル場' }), true)

// ---- 木 ----
check('点 1 つ', branches('f'), [])
check("f'f", branches("f'f"), [[]])
check("f''(f,f'f)", branches("f''(f, f'f)"), [[], [[]]])
check('枝が 4 本', branches('f⁽⁴⁾(f, f, f, f)'), [[], [], [], []])
check('枝の数が合わない', branches("f'''(f, f)"), null)
const drawn = drawTree("f''(f, f'f)")!
check('点と辺の数', [drawn.nodes.length, drawn.edges.length, drawn.width, drawn.height], [4, 3, 1, 2])
check('根は枝の真ん中', drawn.nodes[0], { x: 0.5, y: 0 })

// ---- 一緒に渡す行 ----
const rows = (at: number, ...latex: string[]) => expansionRowsFor(latex.map((l) => latexToText(l)), at)
check("y'=f(y) の行を y''=f'f に", rows(1, "y'=f(y)", "y''=f'f"), [0])
check("y^{(4)}", rows(1, "y'=f(y)", R`y^{(4)}=f'''(f,f,f)`), [0])
check('dy/dx と d²y/dx²', rows(1, R`\frac{dy}{dx}=f(y)`, R`\frac{d^2y}{dx^2}=f'(y)f(y)`), [0])
check('違う文字', rows(1, "u'=f(u)", "y''=f'f"), [])
check('1 階の行には渡さない', rows(0, "y'=f(y)", "y''=f'f"), [])
const Q = R`F(QSQ^{\mathsf T})=QF(S)Q^{\mathsf T}`
check('QᵀQ=I', rows(1, R`Q^{\mathsf T}Q=I`, Q), [0])
check('QQᵀ=I と Sᵀ=S', rows(2, R`QQ^{\mathsf T}=I`, R`S^{\mathsf T}=S`, Q), [0, 1])
check('Q∈O(3)', rows(1, R`Q\in O(3)`, Q), [0])
check('det Q', rows(1, R`Q\in SO(3)`, R`\det Q=1`), [0])
check('PQ=QP（転置の無い式）', rows(2, R`P^{\mathsf T}P=I`, R`Q^{\mathsf T}Q=I`, 'PQ=QP'), [0, 1])
check('使わない名前', rows(1, R`P^{\mathsf T}P=I`, Q), [])
check('口から渡る', complexRowsFor([R`Q^{\mathsf T}Q=I`, Q].map((l) => latexToText(l)), 1), [0])
check('渡す行が変わったら計算し直す', [R`Q^{\mathsf T}Q=I`, "y'=f(y)", 'y=x^2'].map((l) => isComplexRow(latexToText(l))), [true, true, false])

// ---- 接続行列の積: D_1D_2 は偏微分の並びでなく、行列の積（後ろに関数があれば今までのまま） ----
check('D_1D_2=0', latexToText('D_1D_2=0'), 'D_1D_2=0')
check('D_1D_2D_3', latexToText('D_1D_2D_3'), 'D_1D_2D_3')
check('D_2D_2ᵀ', latexToText(R`D_1^{\mathsf T}D_1+D_2D_2^{\mathsf T}`), 'D_1^(T)D_1+D_2D_2^(T)')
check('D_1f', latexToText('D_1f').trim(), '@pdiff(1) f')

if (failed) throw Error(`${failed} 件落ちました`)
console.log('expansionRows: 全部通過')
