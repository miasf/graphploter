// 座標の字の添字が付いた名前（\sigma_x・v_x）と、偏微分 f_x の見分け
import { latexToText, setNamedSubscripts } from './latex.ts'
import { namedSubscripts } from './namedSubscripts.ts'
import { nameLatex } from './names.ts'

const raw = String.raw
let failures = 0
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) === JSON.stringify(expected)) return
  failures++
  console.error(`NG  ${name}\n    結果: ${JSON.stringify(actual)}\n    期待: ${JSON.stringify(expected)}`)
}
const texts = (rows: string[]) => {
  setNamedSubscripts(namedSubscripts(rows))
  const out = rows.map((r) => latexToText(r).replace(/\s+/g, ''))
  setNamedSubscripts([])
  return out
}

// 名前になるもの
check('パウリ行列', texts([raw`\sigma_x=\begin{pmatrix}0&1\\1&0\end{pmatrix}`, raw`\sigma_y=\begin{pmatrix}0&-i\\i&0\end{pmatrix}`, raw`\sigma_x\sigma_y-\sigma_y\sigma_x`]), ['{sigma_x}=⟦0,1;1,0⟧', '{sigma_y}=⟦0,-i;i,0⟧', '{sigma_x}{sigma_y}-{sigma_y}{sigma_x}'])
check('速さの成分', texts(['v_x=3', 'v_{y}=4', raw`\sqrt{v_x^2+v_y^2}=5`]), ['{v_x}=3', '{v_y}=4', 'sqrt({v_x}^(2)+{v_y}^(2))=5'])
check('時刻の関数', texts([raw`v_x(t)=\cos t`, raw`v_x(0)`]), ['{v_x}(t)=cost', '{v_x}(0)'])
check('単位ベクトルと e^x', texts(['e_x=(1,0)', '2e_x', 'y=e^x']), ['{e_x}=(1,0)', '2{e_x}', 'y=e^(x)'])
check('成分 2 つの添字と角', namedSubscripts([raw`\sigma_{xy}=4`, raw`v_\theta=3`, raw`E_{\varphi}=1`, 'J_z=2']), ['\\sigma xy', 'v theta', 'E phi', 'J z'])
check('書き戻す名前', ['sigma_x', 'sigma_xy', 'v_theta', 'e_x'].map(nameLatex), [raw`\sigma_{x}`, raw`\sigma_{xy}`, raw`v_{\theta}`, 'e_{x}'])

// 座標でない字・語の添字の定数
check('シュワルツシルト半径', texts([raw`R_s=\frac{2GM}{c^2}`, 'y=R_sx']), ['{R_s}=((2GM)/(c^(2)))', 'y={R_s}x'])
check('周りの温度', texts([raw`T_{\text{env}}=20`, raw`T(t)=T_{\text{env}}+(T_0-T_{\text{env}})e^{-kt}`]), ['{T_env}=20', 'T(t)={T_env}+(T_0-{T_env})e^(-kt)'])
check('値の行の無い定数', texts(['T(t)=T_a+(T_0-T_a)e^{-kt}']), ['T(t)={T_a}+(T_0-{T_a})e^(-kt)'])
check('そのほかの定数', namedSubscripts([raw`V_{\mathrm{in}}=5`, 'k_e=9', raw`E_{\text{kin}}=2`, raw`\lambda_c=3`, 'R_{eff}=R_a+1', 'R_a=2']), ['V in', 'k e', 'E kin', '\\lambda c', 'R eff', 'R a'])
check('書き戻す定数', ['T_env', 'R_s'].map(nameLatex), [raw`T_{\text{env}}`, 'R_{s}'])
// 番号・族・テンソルの成分は、今までどおり
for (const rows of [
  ['A_s=[0,s]', raw`\bigcup_{s>0}A_s`],
  ['a_n=3', 'b_k=k^2', 'c_p=1'],
  [raw`U_a=\{x\mid x<1\}`],
  [raw`\sum_{a=1}^3w_a`, 'w_a=2'],
  [raw`w_s=2`, raw`\forall s\in S\ w_s>0`],
  ['g_{ab}=3', 'T_{abc}=1', 'e_{ijk}=0', 'c_{mnp}=1'],
  ['f(a)=f_a+1', 'y=u_s'],
  ['f_a(x)=ax', 'X_s(w)=sw'],
]) check(rows.join(' ; '), namedSubscripts(rows), [])

// 今までどおりのもの（偏微分・数列・方程式）
for (const rows of [
  ['f(x,y)=x^2y', 'f_x(1,2)', 'f_x=2xy'],
  ['u_t=u_{xx}'],
  ['u_t+u_x=0', 'u(x,0)=e^{-x^2}'],
  ['u_x(0,t)=0', 'u_{xx}=3'],
  ['u_t(x,t)=3', 'u(x,0)=1'],
  ['A=(1,2,3)', 'A_x=1'],
  ['A_t=[0,t]'],
  [raw`S_t=S_0e^{t}`],
  ['a_n=2n', 'a_3'],
  [raw`F(x,y)=(x,y)`, 'F_x=(1,0)'],
  ['x_t=3', 'D_x', 'y=x_1'],
]) check(rows.join(' ; '), namedSubscripts(rows), [])
check('知らせなければ偏微分のまま', latexToText('f_x').replace(/\s+/g, ''), 'f_(x)')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('namedSubscripts.ts: すべて成功')
