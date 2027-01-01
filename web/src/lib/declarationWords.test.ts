// 宣言の行の言い換え（declarationWords.ts）と、宣言を使う行に渡す決まり（views/declaredRows.ts）
import { plainDeclaration } from './declarationWords.ts'
import { latexToText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'
import { figurelessKind, rowWords } from './views/premiseWords.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const R = String.raw

for (const [from, to] of [
  [R`G\text{ を群とする}`, R`G\text{ は群}`],
  [R`\text{Let }G\text{ be a group}`, R`G\text{ は群}`],
  [R`\text{Let }H\text{ be an abelian group.}`, R`H\text{ は アーベル群}`.replace(' ア', 'ア')],
  [R`n\text{ を自然数とする}`, R`n\in\mathbb{N}`],
  [R`\text{Let }m,n\text{ be integers}`, R`m,n\in\mathbb{Z}`],
  [R`a,b\text{ を正の実数とする}`, 'a,b>0'],
  [R`\varepsilon\text{ は正の数}`, R`\varepsilon>0`],
  [R`a,b>0\text{ とする}`, 'a,b>0'],
  [R`x\in\mathbb{R}\text{ とする}`, R`x\in\mathbb{R}`],
  [R`A,B\text{ を }n\text{ 次正方行列とする}`, R`A,B\in M_{n}(\mathbb{R})`],
  [R`\text{Let }A\text{ be an }n\times n\text{ matrix}`, R`A\in M_{n}(\mathbb{R})`],
  [R`\text{Let }f:X\to Y`, R`f:X\to Y`],
  [R`f:X\to Y\text{ を写像とする}`, R`f:X\to Y`],
  [R`C\text{ を正の向きの単位円とする}`, 'C:|z|=1'],
  [R`V\text{ を }K\text{ 上のベクトル空間とする}`, R`V\text{ は }K\text{ 上のベクトル空間}`],
  [R`\vec{a},\vec{b}\text{ を空間のベクトルとする}`, R`\vec{a},\vec{b}\in\mathbb{R}^3`],
  [R`H\text{ は }G\text{ の部分群}`, R`H\le G`],
  [R`N\text{ を }G\text{ の正規部分群とする}`, R`N\triangleleft G`],
  [R`a\text{ は }0\text{ でない実数}`, R`a\ne0`],
  [R`X\text{ と }Y\text{ は独立}`, R`X\text{ と }Y\text{ は独立}`],
]) check(from, plainDeclaration(from), to)
// 宣言でない行は、そのまま
for (const same of ['y=x^2', R`f(x)=x\text{ とおく}y`, R`\text{面積}=3`, R`x=1\text{ または }x=2`, R`P\text{ は円 }C\text{ の上}`, R`A\text{ は正方行列}`, R`\text{F+F--F+F}`, R`\text{Let it be}`, R`D\text{ を見る}`]) check(same, plainDeclaration(same), same)

/** 最後の行に渡す行 */
const given = (...latex: string[]) => {
  const rows = latex.map((l) => latexToText(l))
  return premiseRowsFor(rows, rows.length - 1, new Set()).map((k) => latex[k])
}
const passes = (head: string, claim: string) => check(`${head} → ${claim}`, given(head, claim), [head])
const keeps = (head: string, claim: string) => check(`${head} は ${claim} に渡らない`, given(head, claim), [])
passes(R`X,Y\text{ は独立}`, 'V[X+Y]=V[X]+V[Y]')
passes(R`X\text{ と }Y\text{ は独立}`, 'E[XY]=E[X]E[Y]')
passes(R`X\text{ と }Y\text{ は独立とする}`, 'V[2X+Y]=4V[X]+V[Y]')
passes(R`G\text{ は群},\ a,b\in G`, '(ab)^{-1}=b^{-1}a^{-1}')
passes(R`\varphi:G\to H\text{ は準同型}`, R`\varphi(ab)=\varphi(a)\varphi(b)`)
passes(R`G\text{ は群}`, '(ab)^{-1}=a^{-1}b^{-1}')
passes(R`G\text{ を群とする}`, 'ab=ba')
passes(R`T:V\to W\text{ は線型}`, 'T(u+v)=T(u)+T(v)')
passes(R`T:V\to W\text{ は線型}`, R`\dim V=\dim\ker T+\operatorname{rank}T`)
passes(R`(X,d)\text{ は距離空間}`, R`d(x,z)\le d(x,y)+d(y,z)`)
passes(R`f:X\to Y\text{ は全単射}`, R`f(A\cap B)=f(A)\cap f(B)`)
passes(R`\theta\in(0,\pi)`, R`\sin\theta>0`)
passes(R`a\in\mathbb{R},\ a\ne0`, 'a^2>0')
keeps(R`G\text{ は群}`, 'y=x^2+1')
keeps(R`G\text{ は群}`, 'y=x^2')
keeps(R`G\text{ は群}`, '(a+b)^2=a^2+b^2')
keeps(R`T:V\to W\text{ は線型}`, 'S(u+v)=S(u)+S(v)')
keeps(R`X,Y\text{ は独立}`, 'V[Z]=1')
keeps(R`\theta\in(0,\pi)`, R`y=\sin\theta`)

const role = 'G は群（種類を決める行） · 3 ms'
check('下で使っている宣言', rowWords(role, { latex: '', premise: true, assumed: false }), 'G は群（種類を決める行）。下の行の条件に使っています · 3 ms')
check('使っていない宣言', rowWords(role, { latex: '', premise: false, assumed: false }), role)
check('図の無い答え', figurelessKind(role), true)

if (failures > 0) throw new Error(`宣言の行: ${failures} 個失敗`)
console.log('宣言の行: すべて成功')
