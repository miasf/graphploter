import { chartAsk, decimal, detAsk, firstPoint, fitAll, jacobianAsk, matrixLatex, numberText, pointText, renameLatex, symbolicAsk, valueAsk } from './multiPoint.ts'
import { multiSourceOf } from './multiRow.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw
const f = multiSourceOf(R`f(x,y,z)=xy+z^2`)!
const F = multiSourceOf(R`F(x,y,z)=(x^2y,z)`)!
const S = multiSourceOf(R`F_1(x,y)=(x\cos y,x\sin y,y)`)!
const p = multiSourceOf(R`p(s)=(\cos s,\sin s,\cos2s,\sin2s)`)!

check('指数の形にしない', [decimal(3e-8), decimal(-2), decimal(0.1), decimal(1e-15), decimal(-1e-15), decimal(123456.5)], ['0.00000003', '-2', '0.1', '0', '0', '123456.5'])
check('1 つの値', valueAsk(f, [1, 2, 3]), [R`f\left(1,2,3\right)`])
check('組の値', valueAsk(F, [1, -2, 3]), [R`F\left(1,-2,3\right)\cdot\left(1,0\right)`, R`F\left(1,-2,3\right)\cdot\left(0,1\right)`])
check('勾配', jacobianAsk(f, [1, 2, 3]), [[R`J_{f}\left(1,2,3\right)\cdot\left(1,0,0\right)`, R`J_{f}\left(1,2,3\right)\cdot\left(0,1,0\right)`, R`J_{f}\left(1,2,3\right)\cdot\left(0,0,1\right)`]])
check('ヤコビ行列の大きさ', [jacobianAsk(F, [1, 2, 3]).length, jacobianAsk(F, [1, 2, 3])[0].length], [2, 3])
check('ヤコビ行列の成分（2 行 3 列目）', jacobianAsk(F, [1, 2, 3])[1][2], R`\left(J_{F}\left(1,2,3\right)\left(0,0,1\right)\right)\cdot\left(0,1\right)`)
check('番号の付いた名前', jacobianAsk(S, [1, 2])[0][0], R`\left(J_{F_1}\left(1,2\right)\left(1,0\right)\right)\cdot\left(1,0,0\right)`)
check('曲線の速度', jacobianAsk(p, [0.5]).map((r) => r[0])[2], R`p'\left(0.5\right)\cdot\left(0,0,1,0\right)`)
check('行列式は正方のときだけ', [detAsk(F, [1, 2, 3]), detAsk(multiSourceOf(R`G(x,y,z)=(x,y,z)`)!, [1, 2, 3])], [null, R`\det J_{G}\left(1,2,3\right)`])

check('式の微分', symbolicAsk(F)!.sources[0], ['@diff(x) (F(x,y,z)*(1,0))', '@diff(y) (F(x,y,z)*(1,0))', '@diff(z) (F(x,y,z)*(1,0))'])
check('勾配の式', symbolicAsk(f)!.sources, [['@diff(x) (f(x,y,z))', '@diff(y) (f(x,y,z))', '@diff(z) (f(x,y,z))']])
const g = multiSourceOf(R`g(a,b,c)=(a^2b,a_0\sin c)`)!
check('ほかの文字の引数は、座標の文字で微分して戻す', [symbolicAsk(g)!.sources[0][1], symbolicAsk(g)!.back(R`2xy+\sin x+e^{xz}`)], ['@diff(y) (g(x,y,z)*(1,0))', R`2ab+\sin a+e^{ac}`])
check('曲線は t で', symbolicAsk(p)!.sources[3], ['@diff(t) (p(t)*(0,0,0,1))'])
check('曲線の文字に戻す', symbolicAsk(p)!.back(R`2\cos 2t`), R`2\cos 2s`)
// スライダーの x・t と、引数を直した x・t がまざる
check('文字がぶつかるときは出さない', [R`g(a,b,c)=(a+x,b+c)`, R`g(a,b,c)=(2ax,b+c)`, R`g(a,b,c)=(x(a+1),b+c)`, R`q(s)=(st,s,s,s)`].map((l) => symbolicAsk(multiSourceOf(l)!)), [null, null, null, null])
check('名前の中の文字は、ぶつかりではない', [R`q(s)=(\tan s,\sqrt{s},\theta s,\cot s)`, R`g(a,b,c)=(\exp(a),b+c)`].map((l) => symbolicAsk(multiSourceOf(l)!) !== null), [true, true])
check('命令の名前は替えない', renameLatex(R`\operatorname{exp}\left(x\right)\theta x`, { x: '\\theta', t: 's' }), R`\operatorname{exp}\left(\theta \right)\theta \theta `)
check('番号の引数', renameLatex('xy', { x: 'x_{1}', y: 'x_{2}' }), 'x_{1}x_{2}')

check('行列', matrixLatex([['1', '2'], ['3', '4']]), R`\begin{pmatrix}1&2\\3&4\end{pmatrix}`)
check('数の書き方', [0, -0.5, 1 / 3, 123456, 1e-7, -1e-17, NaN, 2e9].map(numberText), ['0', '−0.5', '0.3333', '123500', '1e−7', '0', '—', '2e9'])
check('押した点の札', pointText(F, [1, 2, 3], [2, 3]), 'F(1, 2, 3) = (2, 3)\n|F| = 3.606')
check('1 つの値の札', pointText(f, [1, 2, 3], [11]), 'f(1, 2, 3) = 11')
check('曲線の札', pointText(p, [0], [1, 0, 1, 0]), 'p(0) = (1, 0, 1, 0)\n|p| = 1.414')
check('値の無い点', pointText(F, [1, 2, 3], [2, NaN]), 'F(1, 2, 3) = (2, —)')

check('成分のグラフの頼み方', chartAsk(p, ''), ['Q(x,y)=(p(x)*(1,0,0,0),0)', 'Q(x,y)=(p(x)*(0,1,0,0),0)', 'Q(x,y)=(p(x)*(0,0,1,0),0)', 'Q(x,y)=(p(x)*(0,0,0,1),0)', 'Q(x,y)=(abs(p(x)),0)'])
check('グラフの関数の名前は、使っていない文字', chartAsk(p, 'Q(t)=t^(2)')[0].slice(0, 6), 'H(x,y)')
check('グラフの縦の枠は、全部の値が入る', fitAll([0, 1, 2, 3, 4]), [-0.24, 4.24])
check('いつも同じ値', fitAll([2, 2, 2]), [1, 3])
check('極の大きな値には合わせない', fitAll([...Array.from({ length: 60 }, (_, k) => k / 60), 1e6])[1] < 10, true)
check('初めの点', [firstPoint(f, [[-5, 5], [-5, 5], [2, 9]], [0, 0]), firstPoint(p, [], [0, 6]), firstPoint(multiSourceOf(R`f(x,y,z,w)=xw`)!, [[-5, 5], [-5, 5], [-5, 5]], [0, 0])], [[1, 1, 5.5], [1], [1, 1, 1]])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('multiPoint: すべて成功')
