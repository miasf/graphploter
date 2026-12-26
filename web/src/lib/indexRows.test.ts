// 番号と範囲を付けた族の書き方（core/src/textbook/index_rows.rs）: 計算エンジンの文と、行の名前。node --experimental-strip-types で動かす
import { latexToText } from './latex.ts'
import { viewDefinitionName } from './views/viewNames.ts'

const raw = String.raw
let failures = 0
function check(name: string, actual: unknown, expected: unknown) {
  if (actual === expected) return
  failures++
  console.error(`${name}: ${JSON.stringify(actual)} → ${JSON.stringify(expected)} のはず`)
}
const text = (latex: string) => latexToText(latex).replace(/\s+/g, '')

// ---- 範囲の書き方 ----
check('不等号', text(raw`x_i=2i+c,\quad 1\le i\le m`), 'x_(i)=2i+c,1<=i<=m')
check('並び', text(raw`x_i=2i,\quad i=1,\ldots,m`), 'x_(i)=2i,i=[1,…],m')
check('組と累乗', text(raw`T_{ijk}=i-j,\ (i,j,k)\in J^3`), 'T_(ijk)=i-j,(i,j,k)∈J^(3)')
check('まとめた範囲', text(raw`T_{ij}=i-j,\ 0\le i,j<m`), 'T_(ij)=i-j,0<=i<m,0<=j<m')
check('点の族と ℕ', text(raw`x_i=(i,i^2),\ i\in\mathbb N`), 'x_(i)=(i,i^(2)),i∈ℕ')
check('始まりが文字の並び', text(raw`C_k=\{kn,\ldots,kn+n-1\},\ k=0,\ldots,9`), 'C_(k)=⦃j∣(j-(kn)∈ℤ)∧(kn<=j<=kn+n-1)⦄,k=[0,…,9]')
check('一般解は今までどおり', text(raw`x=2k,\ k\in\mathbb Z`).startsWith('⦃(x,y)∣'), true)
check('段', text(raw`u_i^{(k+1)}=u_{(i-1)\bmod n}^{(k)}`), 'u_(i)^((k+1))=u_((i-1)%%n)^((k))')

// ---- 場合分けの条件の奇数・偶数 ----
check('odd と even', text(raw`a_i=\begin{cases}3i&i\text{ odd}\\0&i\text{ even}\end{cases}`), 'a_(i)=@cases(3i,mod(i,2)=1;0,mod(i,2)=0)')
check('is odd', text(raw`a_i=\begin{cases}3i&\text{if }i\text{ is odd}\\0&\text{otherwise}\end{cases}`), 'a_(i)=@cases(3i,mod(i,2)=1;0)')
check('が偶数', text(raw`a_i=\begin{cases}3i&i+1\text{ が偶数}\\0&\text{それ以外}\end{cases}`), 'a_(i)=@cases(3i,mod(i+1,2)=0;0)')
check('並べた条件', text(raw`a_i=\begin{cases}3i&i\text{ odd},\ i>4\\0&\text{otherwise}\end{cases}`), 'a_(i)=@cases(3i,mod(i,2)=1,i>4;0)')
check('ふつうの条件', text(raw`f(x)=\begin{cases}x&x>0\\0&x\le0\end{cases}`), 'f(x)=@cases(x,x>0;0,x<=0)')

// ---- 行の名前 ----
for (const [latex, want] of [
  [raw`x_i=2i+c,\quad 1\le i\le m`, 'x'],
  [raw`x_i=2i,\quad i=1,\ldots,m`, 'x'],
  [raw`p_j=(j,j^2),\quad 0\le j<m,\ j\in\mathbb Z`, 'p'],
  [raw`T_{ijk}=i-j,\ (i,j,k)\in J^3`, 'T'],
  [raw`U_{ijk}=T_{kji}`, 'U'],
  [raw`M_{ij}(a)=\sum_{k=1}^aT_{ijk}`, 'M'],
  [raw`u_i^{(0)}=i^2,\ i=0,\ldots,n-1`, 'u'],
  [raw`u_i^{(k+1)}=u_{i-1}^{(k)}`, 'u'],
  [raw`u_i^{(k)}`, null],
  [raw`T_{i,j}`, null],
  [raw`u_{xy}=x+y`, null],
] as [string, string | null][]) check(`名前 ${latex}`, viewDefinitionName(latexToText(latex)), want)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('indexRows: すべて成功')
