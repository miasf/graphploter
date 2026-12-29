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
