// 命題の矢印（propositionArrows.ts）と、細かい記法の行の受け渡し（views/shortRows.ts）
//
//   node --experimental-strip-types src/lib/propositionArrows.test.ts
import { latexToSetText, latexToText } from './latex.ts'
import { propositionArrows } from './propositionArrows.ts'
import { isShortRow, shortRowsFor } from './views/shortRows.ts'

let failed = 0
const check = (what: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`✗ ${what}\n  得た: ${JSON.stringify(got)}\n  正解: ${JSON.stringify(want)}`)
}
const r = String.raw
const tight = (s: string) => s.replace(/\s+/g, '')

// 命題の行: ⇒・⇔ に
for (const [latex, want] of [
  [r`p\to q`, 'p⇒q'],
  [r`p\rightarrow q`, 'p⇒q'],
  [r`P\longrightarrow Q`, 'P⇒Q'],
  [r`p\leftrightarrow q`, 'p⇔q'],
  [r`\left(p\to q\right)\to r`, '(p⇒q)⇒r'],
  [r`(p\to q)\equiv(\lnot p\lor q)`, '(p⇒q)⇔(¬p∨q)'],
  [r`A\land(A\to B)\to B`, 'A∧(A⇒B)⇒B'],
  [r`p_1\to p_2`, 'p_1⇒p_2'],
  [r`\neg p\lor q`, '¬p∨q'],
]) {
  check(latex, tight(latexToText(latex)), want)
  check(`${latex}（新しく打った行）`, tight(latexToSetText(latex)), want)
}

// 命題でない矢印: そのまま
for (const latex of [r`f:A\to B`, r`f\colon A\to B`, r`x\to0`, r`A\to B`, r`x\to y`, r`pq\to r`, r`a\equiv b\pmod5`, r`p\equiv q`, r`\frac1x\to0\quad(x\to\infty)`, r`p\to1`, r`\lim_{p\to q}p`]) {
  check(latex, propositionArrows(latex), latex)
}

// 漸化式の行・初めの値の行は、その項を使う行にだけ渡す
const rows = ['c_(i+1,j+1)=c_(i,j)+c_(i,j+1)', 'c_(i,0)=1', 'c_(0,j)=0,j>=1', 'c_(6,3)', 'f(a,b)=a+b', 'f(1,2)', 'S(n,k)=kS(n-1,k)+S(n-1,k-1)', 'S(n,0)=0 (n>=1)', '2S(5,2)+1', 'cc_(1,2)']
check('c_{6,3} の行に渡す行', shortRowsFor(rows, 3), [0, 1, 2])
check('初めの値の行に渡す行', shortRowsFor(rows, 1), [0, 2])
check('f(1,2) の行に渡す行', shortRowsFor(rows, 5), [])
check('S(5,2) の行に渡す行', shortRowsFor(rows, 8), [6, 7])

// データの並び x=[1,2,3,4] は、項か平均を使う行にだけ
const data = ['x=[1,2,3,4]', ' conj(x) =((5)/(2))', '((1)/(4)) @sum(i,1,4) (x_(i)- conj(x) )^(2)=((5)/(4))', 'y=x^(2)', 'x=[1,2]+y']
check('データを使う行', data.map((_, k) => shortRowsFor(data, k)), [[], [0], [0], [], []])
check('ふつうの 2 変数の関数', isShortRow('f(a,b)=a+b'), false)
// たたみ込みの決まり・文字の条件
const more = ['@falling(x*y,n) = @sumset(m; ⊤) x_(m)y_(n-m)', 'x*y', 'a*b', 'abs(a)<1', '@intset(C; {d_z})(((1)/(z-a)))', '@intset(C; {d_z})(((1)/(z-b)))']
check('x*y の行', shortRowsFor(more, 1), [0])
check('a*b の行', shortRowsFor(more, 2), [])
check('a の積分の行', shortRowsFor(more, 4), [3])
check('b の積分の行', shortRowsFor(more, 5), [])

// 座標と同じ字の並び: 番号の付いた項・変換で使う行と、それで決めた名前を使う行へ
const lists = ['x=(0,1,0,0)', '{hat_x}_(k)= @sum(n,0,3) x_(n)e^(-2 pi ikn/4)', '{hat_x}_1', '{dft} (x)', 'y=x^(2)', 'x=(cos(t),sin(t))', 'a_1']
check('x_n を使う行', shortRowsFor(lists, 1), [0])
check('\\hat x_1 の行', shortRowsFor(lists, 2), [0])
check('dft(x) の行', shortRowsFor(lists, 3), [0])
check('座標の x の行', shortRowsFor(lists, 4), [])
check('曲線の成分は並びでない', isShortRow(lists[5]), false)
check('a_1 の行', shortRowsFor(lists, 6), [])
check('条件の行へ、積分の行', shortRowsFor(more, 3), [4])
// ∀ を付けた漸化式
const every = ['@forall(i∈ℤ∩[0,∞)) @forall(j∈ℤ∩[0,∞)) c_(i+1,j+1)=c_(i,j)+c_(i,j+1)', '@forall(i∈ℤ∩[0,∞)) c_(i,0)=1', 'c_(6,3)']
check('∀ の付いた漸化式', shortRowsFor(every, 2), [0, 1])
check('∀p,q の矢印', tight(latexToText(r`\forall p,q\ ((p\to q)\leftrightarrow(\neg p\lor q))`)), '@forall(p)@forall(q)(p⇒q)⇔(¬p∨q)')

if (failed > 0) throw new Error(`${failed} 件の失敗`)
console.log('propositionArrows: 全部通過')
