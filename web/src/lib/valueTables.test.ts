import { latexToSetText, latexToText } from './latex.ts'
import { valueTableRows } from './valueTables.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

/** 行の番号の並び。`$a` はスライダーの行 */
const rows = (...latex: string[]) => [...valueTableRows(latex.map((l) => (l[0] === '$' ? { source: null, param: l.slice(1) } : { source: latexToSetText(l) }))).keys()]

const X = 'X=\\{a,b\\}'
check('元の文字の値の行', rows(X, 'f(a)=1', 'f(b)=2'), [1, 2])
check('順を替える', rows('f(b)=2', X, 'f(a)=1'), [0, 2])
check('1 行に並べる', rows(X, 'f(a)=1,f(b)=2', 'f(X)'), [1])
check('値も元', rows('S=\\{p,q\\}', 'g(p)=q', 'g(q)=p'), [1, 2])
check('恒等写像の表', rows(X, 'f(a)=a', 'f(b)=b'), [1, 2])
check('写像の名前が φ', rows('D=\\{p,q\\}', '\\phi(p)=q', '\\phi(q)=p'), [1, 2])
check('数の元は、宣言があるとき', rows('X=\\{1,2\\}', 'Y=\\{0,1\\}', 'f:X\\to Y', 'f(1)=0', 'f(2)=1'), [3, 4])
check('保存した行の文でも', [...valueTableRows([X, 'f(a)=1'].map((l) => ({ source: latexToText(l) }))).keys()].length <= 1, true)

check('仮引数', rows(X, 'f(a)=a^2'), [])
check('恒等写像の仮引数', rows(X, 'f(a)=a'), [])
check('スライダーのある文字', rows(X, '$a', '$b', 'f(a)=1'), [])
check('並べた集合が無い', rows('f(a)=1', 'f(b)=2'), [])
check('式のある関数', rows(X, 'f(x)=x^2', 'f(a)=1'), [])
check('値の文 f(a)=f(b)', rows(X, 'f(a)=f(b)'), [])
check('宣言の無い数の行', rows('f(1)=0', 'f(2)=1'), [])
check('条件で書いた集合の文字', rows('A=\\{a\\mid a>0\\}', 'f(a)=1'), [])

// 矢印を並べた写像の行
check('矢印の並び', latexToSetText('f:X\\to Y,\\ a\\mapsto1,\\ b\\mapsto2'), 'f:X→Y,f(a)=1,f(b)=2')
check('コロンの矢印', latexToSetText('f\\colon a\\mapsto1,b\\mapsto2'), 'f(a)=1,f(b)=2')
check('1 つだけの矢印は関数のまま', latexToSetText('f\\colon x\\mapsto x^2').replace(/\s/g, ''), latexToSetText('f(x)=x^2').replace(/\s/g, ''))
check('宣言の付いた矢印の並びも表の行', rows(X, 'Y=\\{1,2\\}', 'g:X\\to Y,\\ a\\mapsto1,\\ b\\mapsto2', 'g(X)'), [2])
check('終域が実数の矢印の並び', rows(X, 'g:X\\to\\mathbb R,\\ a\\mapsto1,\\ b\\mapsto2'), [1])
check('終域が波括弧', latexToSetText('f:X\\to\\{1,2\\},\\ a\\mapsto1,\\ b\\mapsto2'), 'f:X→⦃1,2⦄,f(a)=1,f(b)=2')
check('宣言だけの行は表でない', rows(X, 'Y=\\{1,2\\}', 'g:X\\to Y'), [])
check('矢印の並びも表の行', rows(X, 'f\\colon a\\mapsto1,b\\mapsto2'), [1])

if (failed > 0) throw new Error(`${failed} 件失敗`)
console.log('valueTables: 全部通った')
