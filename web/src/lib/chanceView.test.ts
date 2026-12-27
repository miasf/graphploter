// 確率の書き方（文書 36 の RG1）のテスト: 届く文・行の代表の名前・⚙ を出す行・キーの入れ口。
//   node --experimental-strip-types src/lib/chanceView.test.ts
import { latexToText } from './latex.ts'
import { hasFeature } from './views/features.ts'
import { isEquationRow } from './views/sdeRow.ts'
import { VIEW_KEYS, viewDefinitionName } from './views/viewNames.ts'

const raw = String.raw
let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

// 届く文。平均・分散の読み（条件の ∣ も）は計算エンジンの random/words.rs
const texts: [string, string][] = [
  [raw`E[X\mid X\ge2]`, 'E[X∣X>=2]'],
  // 縦棒 1 本は \mid と同じ。2 本なら絶対値
  [raw`E[X|X>0]`, 'E[X∣X>0]'],
  [raw`E\left[X|Y\right]`, 'E[X∣Y]'],
  [raw`\mathbb{E}[X|X>0]`, '@mean(X∣X>0)'],
  [raw`\operatorname{Var}(X|X>0)`, '{Var} (X∣X>0)'],
  [raw`P(X>1|X>0)`, '@prob(@cases(1,X>1;0),@cases(1,X>0;0))'],
  [raw`E[|X|]`, 'E[ abs(X)]'],
  [raw`E[|X||X>0]`, latexToText(raw`E[|X||X>0]`)],
  [raw`V(X)`, 'V(X)'],
  // 条件つきの密度の縦棒（f の添字が大文字から始まるときだけ）
  [raw`f_{Y|X}(y|x)`, 'f_(Y∣X)(y∣x)'],
  [raw`f_{Y\mid X}\left(y\mid1\right)`, 'f_(Y∣X)(y∣1)'],
  [raw`f_{X|X>1}(2)`, 'f_(X∣X>1)(2)'],
  [raw`F_X(|x|)`, 'F_(X)( abs(x))'],
  [raw`\rho(X,Y)`, 'rho (X,Y)'],
  // 有限集合の一様分布。2 つの数の区間 U(0,1) と見分ける
  [raw`X\sim U\{0,1\}`, 'X∼U⦃0,1⦄'],
  [raw`X\sim U\left\{1,2,3\right\}`, 'X∼U⦃1,2,3⦄'],
  [raw`X\sim U(0,1)`, 'X∼U(0,1)'],
  [raw`X\sim t_5`, 'X∼t_5'],
  [raw`dX_t=-X_t\,dt+0.5\,dW_t`, 'dX_(t)=-X_(t) dt+0.5 dW_(t)'],
  // ポアソン過程・相関のあるブラウン運動（文書 36 の RG9）
  [raw`N\sim\operatorname{PP}\left(2\right)`, 'N∼ {PP} (2)'],
  [raw`N_t\sim\operatorname{Poisson}\left(2t\right)`, 'N_(t)∼ {Poisson} (2t)'],
  [raw`dW_t\,dB_t=\rho\,dt`, 'dW_(t) dB_(t)= rho dt'],
  [raw`\left(W,B\right)\sim\operatorname{Brown}\left(0.5\right)`, '(W,B)∼ {Brown} (0.5)'],
]
for (const [latex, want] of texts) check(latex, latexToText(latex).trim(), want.trim())

// 行の代表の名前（その行を直したとき、使う行が計算し直される）
const names: [string, string | null][] = [
  [raw`X\sim\chi^2(5)`, 'X'],
  [raw`X\sim\chi^2_5`, 'X'],
  [raw`T\sim t_5`, 'T'],
  [raw`T\sim t_{\nu}`, 'T'],
  [raw`X\sim F_{5,10}`, 'X'],
  [raw`X\sim\operatorname{Geom}(0.3)`, 'X'],
  [raw`X_k\sim\operatorname{Cauchy}(0,1)`, 'X'],
  [raw`X\sim U\{1,2,3\}`, 'X'],
  [raw`X\sim\operatorname{Cauchy}`, 'X'],
  [raw`(X,Y)\sim N\left((0,0),\begin{pmatrix}2&1\\1&2\end{pmatrix}\right)`, 'X'],
  [raw`\begin{pmatrix}X\\Y\end{pmatrix}\sim\mathcal N(m,S)`, 'X'],
  [raw`(U_1,U_2)\sim N(0,0,1,1,0.5)`, 'U1'],
  [raw`(x,y)\sim(u,v)`, null],
  [raw`dX_t=-X_t\,dt+0.5\,dW_t`, 'X'],
  [raw`dX=-2X\,dt+0.3\,dW`, 'X'],
  [raw`dX\left(t\right)=-X\left(t\right)\,dt+dW\left(t\right)`, 'X'],
  [raw`dY=X\,dt`, 'Y'],
  [raw`dF=2x\,dx`, null],
  [raw`\mathrm{d}S_t=\mu S_t\,\mathrm{d}t`, 'S'],
  [raw`N\sim\operatorname{PP}\left(2\right)`, 'N'],
  [raw`N_t\sim\operatorname{Poisson}\left(2t\right)`, 'N'],
  // 関係・漸近は名前なし
  [raw`x\sim y`, null],
  [raw`f\sim g`, null],
]
for (const [latex, want] of names) check(`${latex} の名前`, viewDefinitionName(latexToText(latex)), want)

// ⚙ を出す行
const row = (latex: string, feature?: string) => ({ latex, kind: '', error: feature ? undefined : '誤り', scene: feature ? { feature } : undefined }) as never
check('方程式の行', [raw`dX_t=dt`, raw`\mathrm{d}X_t=dt`, raw`dX_{t}=dt`, raw`d\theta_t=dW_t`].map(isEquationRow), [true, true, true, true])
check('過程の宣言の行', [raw`N\sim\operatorname{PP}\left(2\right)`, raw`N_t\sim\operatorname{Poisson}(2t)`, raw`dW_t\,dB_t=0.5\,dt`, raw`(W,B)\sim\operatorname{Brown}(0.5)`, raw`W_t\sim\operatorname{Brown}`].map(isEquationRow), [true, true, true, true, true])
check('番号ごとの乱数・微分の積', [raw`N_k\sim\operatorname{Poisson}(2)`, raw`N\sim\operatorname{Poisson}(2)`, raw`d(W_tB_t)=dt`].map(isEquationRow), [false, false, false])
check('ほかの行', [raw`X_t=2`, raw`d\mu=e^{-x}dx`, raw`dx=y\,dt`, raw`(X_t,Y_t)`].map(isEquationRow), [false, false, false, false])
check('誤りの方程式の行にも ⚙', hasFeature(row(raw`dX_t=X_t`), 'sde'), true)
check('平面の道の行', [hasFeature(row(raw`(X_t,Y_t)`, 'sde'), 'sde'), hasFeature(row(raw`(X_t,Y_t)`, 'random'), 'sde')], [true, false])

// キー: 足した書き方が、長押しのどれかから入る。押して入る式は、どれも読める
const inserts = VIEW_KEYS.filter((k) => k.group === '乱数').flatMap((k) => [k.insert, ...(k.variants ?? []).map((v) => v.insert)])
for (const part of ['Ber', 'Geom', 'NB', 'HG', 'sim t', 'chi^2', 'sim F', 'Cauchy', 'LogNormal', 'Weibull', 'mid X>', 'mid Y', 'Var', 'sigma', 'Cov', 'rho', 'dX_t', 'dS_t', 'dB_t', 'PP', 'mathrm{iid}', 'max_{1', 'perp', 'f_{X}', 'F_{X}', 'f_{Y', 'left(X,Y']) {
  check(`${part} のキー`, inserts.some((i) => i.includes(part)), true)
}
for (const insert of inserts) {
  const latex = insert.replaceAll('#?', '1')
  try {
    latexToText(latex)
  } catch (e) {
    check(latex, (e as Error).message, '読める')
  }
}

if (failed) throw new Error(`${failed} 件失敗`)
console.log('chanceView: すべて成功')
