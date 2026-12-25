// 性質だけで決めた写像の行の見分け（axiomRows.ts）と、写像の宣言の変換・サンプル・キーのテスト（文書 35 の DT3）。実行: npm test
import { axiomNames, mapRules } from './axiomRows.ts'
import { CALC_PAGES } from './calcKeys.ts'
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/axioms.ts'

const raw = String.raw
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}
const names = (rows: string[], taken: string[] = []) => axiomNames(rows.map((r) => latexToText(r)), new Set(taken))
function text(latex: string): string {
  try {
    return latexToText(latex)
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}

const LINE = 'D(au+bv,w)=aD(u,w)+bD(v,w)'
const SWAP = 'D(u,v)=-D(v,u)'
check('性質の行は、どれも D を決める行', names([LINE, SWAP, 'D(e_1,e_2)=1']), ['D', 'D', 'D'])
check('名前の書き方', names([raw`\phi(u,v)=\phi(v,u)`, 'f_1(u,v)=f_1(v,u)', 'T(au+bv)=aT(u)+bT(v)', 'T(1,0)=(2,0)']), ['phi', 'f1', 'T', 'T'])
check('∀ つき', names([raw`\forall u,v\in\mathbb{R}^2,\ D(u,v)=-D(v,u)`]), ['D'])
check('使うだけの行・式の定義・方程式は入れない', names([LINE, SWAP, 'D((1,2),(3,4))', 'y=D((1,0),(x,x^2))', 'g(x)=x^2', 'x^2+y^2=1']), ['D', 'D', null, null, null, null])
check('式で決めた名前', names(['f(x)=x^2', 'f(x+y)=f(x)+f(y)']), [null, null])
check('スライダーの名前', names(['a(x+y)=a(x)+a(y)'], ['a']), [null])
check('1 つだけの値の行・再帰でない定義', names(['f(0)=1', 'f(x,y)=0']), [null, null])
check('点の名前での値の行', names([LINE, 'D(A,B)=1'], ['A', 'B']), ['D', 'D'])
check('座標の名前', names(['x(u+v)=x(u)+x(v)']), [null])

check('写像の宣言', text(raw`D\colon\mathbb{R}^2\times\mathbb{R}^2\to\mathbb{R}`), '@mapdecl(D;2,2;1)')
check('写像の宣言（コロン・3 次元・点の値）', text(raw`T:\mathbb{R}^{3}\to\mathbb{R}^2`), '@mapdecl(T;3;2)')
check('写像の宣言（べきの直積・行列）', [text(raw`D:(\mathbb{R}^2)^3\to\mathbb{R}`), text(raw`f:\mathbb{R}^{2\times2}\to\mathbb{R}`)], ['@mapdecl(D;2,2,2;1)', '@mapdecl(f;2x2;1)'])
check('宣言の名前も', names([raw`D\colon\mathbb{R}^2\times\mathbb{R}^2\to\mathbb{R}`]), ['D'])
check('ほかの集合の宣言は、値の入る所などを調べる行（文書 42 の ST3）', text(raw`f\colon\mathbb{Z}\to\mathbb{Z}`), 'f:ℤ→ℤ')
check('集合の間の写像の宣言と、値を並べた行（文書 42 の ST3）', names([raw`f\colon X\to Y`, raw`f\left(1\right)=0,\ f\left(2\right)=1`, raw`f\left(3\right)=1`]), ['f', 'f', 'f'])
check('式のある写像の値の行は、定義でない', names([raw`f\colon X\to Y`, 'f(x)=x-1', 'f(3)=1']), ['f', null, null])
check('宣言の無い値の行は、今までどおり', names(['f(3)=1', 'f(1)=0,f(2)=1']), [null, null])
check('x ↦ 式 の続く写像は、今までどおり', text(raw`f:\mathbb{R}\to\mathbb{R},\ x\mapsto x^2`).startsWith('@arrow'), true)

// サンプル: 全部の行が変換でき、1 つの写像の性質の行がそろっている。スライダーの名前に座標の文字を使わない
const samples = Object.values(SAMPLES).flat()
check('サンプルの数', samples.length, 4)
for (const s of samples) {
  const sliders = s.items.flatMap((i) => (i.param ? [i.param] : []))
  if (sliders.some((n) => 'wxyztr'.includes(n))) throw new Error(`${s.label}: スライダーの名前`)
  const rows = s.items.filter((i) => !i.param).map((i) => latexToText(i.latex))
  const found = axiomNames(rows, new Set(sliders)).filter((n) => n !== null)
  if (found.length < 3 || new Set(found).size !== 1) throw new Error(`${s.label}: 性質の行 ${JSON.stringify(found)}`)
}

// キー: 長押しの候補を続けて打つと、1 つの写像が決まる行になる
const key = CALC_PAGES.flatMap((p) => p.rows.flat()).find((k) => k.label === 'D(u,v)')
if (!key) throw new Error('性質の行のキーが無い')
const typed = [key.insert, ...(key.variants ?? [])].map((k) => k.replaceAll('#?', '1'))
check('キーの行', names(typed.filter((t) => t.includes('=') && t.startsWith('D'))).every((n) => n === 'D'), true)
// 宣言した写像の決まり（文書 42 の ST3）: 行の順によらず、書き足す・消すと変わる
const decl = 'f:⦃1,2⦄→⦃4,5⦄'
check('決まりがまだ無い', mapRules([decl, null]), { f: '' })
check('後に書いた決まり', mapRules([decl, 'f(x)=x+3', 'g(x)=x']), { f: 'f(x)=x+3\n' })
check('値の表', mapRules(['f(1)=4,f(2)=5', decl]), { f: 'f(1)=4,f(2)=5\n' })
check('宣言の無い関数', mapRules(['f(x)=x+3', 'y=f(x)']), {})
console.log('axiomRows: ok')
