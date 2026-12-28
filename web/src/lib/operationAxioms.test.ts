// 公理だけで決めた演算の行の見分け（文書 43 の OP6）。計算の答えは core/tests/operation_kinds.rs
import { CALC_PAGES } from './calcKeys.ts'
import { latexToText } from './latex.ts'
import { isOperationLaw, operationAxiomNames } from './operationAxioms.ts'
import { rowText } from './views/lineMark.ts'

let failures = 0
const R = String.raw
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const names = (rows: string[], taken: string[] = []) => operationAxiomNames(rows.map((r) => latexToText(r)), new Set(taken))

const ASSOC = R`\left(a\star b\right)\star c=a\star\left(b\star c\right)`
const UNIT = R`a\star e=a`
const INVERSE = R`a\star a^{-1}=e`
check('群の公理と、聞く文', names([ASSOC, UNIT, INVERSE, R`e\star a=a`, R`a\star b=b\star a`, R`\left(a^{-1}\right)^{-1}=a`]), ['⋆', '⋆', '⋆', '⋆', '⋆', '⋆'])
check('ほかの記号・名前', names([R`(p\diamond q)\diamond r=p\diamond(q\diamond r)`, R`p\diamond p=p`]), ['⋄', '⋄'])
check('名前の演算', names([R`(a\operatorname{op}b)\operatorname{op}c=a\operatorname{op}(b\operatorname{op}c)`]), ['op'])
check('座標の文字でも、結合の式なら', names([R`(x\star y)\star z=x\star(y\star z)`, R`x\star y=y\star x`]), ['⋆', '⋆'])
check('冪', names([UNIT, R`a^{\star3}=a`]), ['⋆', '⋆'])
check('2 つの等式を 1 行に', names([R`a\star e=a,\ e\star a=a`]), ['⋆'])
check('式の無い宣言と', names([R`\star:G\times G\to G`, ASSOC, R`\star_G:G\times G\to G`]), [null, '⋆', null])
// 公理の行でないもの
check('決まりの行があれば、ただの文', names([R`x\star y=x+y`, ASSOC]), [null, null])
check('スライダーの文字', names([R`a\star b=b\star a`], ['a', 'b']), [null])
check('座標だけの短い式', names([R`x\star y=1`, R`x\star y=y\star x`]), [null, null])
check('ほかの意味の記号・ふつうの式', names([R`a\oplus b=b\oplus a`, R`(a+b)+c=a+(b+c)`, R`y=x^{-1}`, R`f(x)=x^2`]), [null, null, null, null])
check('組の行のある演算', names([ASSOC, R`M=(\{0,1\},\star)`]), [null, null])
check('決めた集合の上の文', names([ASSOC, R`G=\{0,1\}`, R`\forall a\in G,\ a\star a=a`]), ['⋆', null, null])

// 台を書いた公理・∃・条件つき・2 つの演算
check('∀a∈G の公理', names([R`\forall a,b,c\in G\ (a\star b)\star c=a\star(b\star c)`, R`\exists e\in G\ \forall a\in G\ a\star e=e\star a=a`, R`\forall a\in G\ \exists b\in G\ a\star b=e`]), ['⋆', '⋆', '⋆'])
check('条件つき', names([ASSOC, R`a\star b=a\star c\Rightarrow b=c`, R`a\star a=a\Rightarrow a=e`]), ['⋆', '⋆', '⋆'])
check('分配', names([ASSOC, R`a\diamond(b\star c)=(a\diamond b)\star(a\diamond c)`]), ['⋆', '⋄'])
check('束', names([R`a\sqcup b=b\sqcup a`, R`a\sqcup(a\sqcap b)=a`]), ['⊔', '⊔'])
check('⊕ は、式の無い宣言があるときだけ', names([R`\oplus:R\times R\to R`, R`a\oplus b=b\oplus a`]), [null, '⊕'])

// 値を 1 つずつ書いた演算
const G = R`G=\{e,a\}`
check('値の行', names([G, R`e\star e=e`, R`e\star a=a,\ a\star e=a`, R`a\star a=e`, R`a\star a=a\star e`]), [null, '⋆', '⋆', '⋆', null])
check('決まりの式があれば文', names([R`G=\{a,b\}`, R`x\star y=x`, R`a\star b=a`, R`a\star a=a`]), [null, null, null, null])
check('集合が無ければ公理', names([R`a\star a=e`]), ['⋆'])
check('演算表', names([R`\begin{array}{c|cc}\star&e&a\\\hline e&e&a\\a&a&e\end{array}`, R`a\star a=e`]), ['⋆', null])

// ⚙ の印は、公理の行の形のときだけ付く
check('公理にする印', rowText(R`a\star b=b\star a`, { law: 'axiom' }), '@law(axiom)a⋆b=b⋆a')
check('聞く印', rowText(ASSOC, { law: 'ask' }).startsWith('@law(ask)'), true)
check('ほかの行に書き換えたら、印は付かない', rowText(R`y=x^2`, { law: 'axiom' }), latexToText(R`y=x^2`))
check('印の付いた行も見分ける', operationAxiomNames(['(a⋆b)⋆c=a⋆(b⋆c)', '@law(axiom)a⋆b=b⋆a'], new Set()), ['⋆', '⋆'])

// キー: 演算のキーの長押しから、公理の行を入れられる
const key = CALC_PAGES.flatMap((p) => p.rows.flat()).find((k) => k.label === '公理')
check('公理のキー', key !== undefined && [key.insert, ...(key.variants ?? [])].every((k) => isOperationLaw(latexToText(k))), true)

if (failures > 0) throw new Error(`${failures} 個のテストが失敗`)
console.log('operationAxioms: ok')
