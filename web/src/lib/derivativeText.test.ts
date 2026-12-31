// 微分の種類（文書 41 の CG2）の、LaTeX の読みと ⚙「方向を長さ 1 に直す」のテスト。実行: npm test
// 計算エンジンの側のテストは core/tests/derivative_kinds.rs
import { latexToSetText, latexToText } from './latex.ts'
import { isSingleSet, rowText, unitDirection, usesDirection, withLineMark } from './views/lineMark.ts'

const raw = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    ${JSON.stringify(got)}\n    ${JSON.stringify(want)}`)
  }
}
const bare = (s: string) => s.replace(/\s+/g, '')
const text = (latex: string) => bare(latexToText(latex))

// 片側・劣微分・複素数・計量
const READS: [string, string][] = [
  [raw`D_+f(0)`, 'D_(+)f(0)'],
  [raw`D^{-}f(0)`, 'D^(-)f(0)'],
  [raw`f'_+(0)`, "f_(+)'(0)"],
  [raw`f'_{-}(a)`, "f_(-)'(a)"],
  [raw`f'(a+0)`, "f'(a+0)"],
  [raw`\partial f(0)`, '∂f(0)'],
  [raw`\partial_{C}f(0)`, '@diff(C)f(0)'],
  [raw`\partial_{\bar z}f`, '@diff({bar_z})f'],
  [raw`\operatorname{grad}_gf`, '@bdiff(g)f'],
  [raw`DJ(u)[h]`, 'DJ(u)@gauss(h)'],
  [raw`D^2f(p)[u,v]`, 'D^(2)f(p)[u,v]'],
  // 字の順・位置だけが違う書き方（derivativeSpellings.ts）
  [raw`\partial_+f(0)`, "f_(+)'(0)"],
  [raw`\partial_{-}f\left(0\right)`, "f_(-)'(0)"],
  [raw`(f')'_+(0)`, "D_(+)f'(0)"],
  [raw`\left(f'\right)_-'(0)`, "D_(-)f'(0)"],
  [raw`f'_x(1,2)`, 'f_(x)(1,2)'],
  [raw`g''_{st}(1,2)`, 'g_(st)(1,2)'],
  [raw`D_1D_2f(0,0)`, '@diff(1)@diff(2)f(0,0)'],
  [raw`\left(\frac{\partial f}{\partial x}\right)_+(0,3)`, text(raw`\frac{\partial^+f}{\partial x}(0,3)`)],
  [raw`\nabla_{\mathbf v}f(1,2)`, '@at(@dirv({vec_v})f,x,1,y,2)'],
  [raw`\nabla_{(1,2)}f`, '@dirv((1,2))f'],
  [raw`\nabla_xf`, '@bdiff(x)f'],
  // 今までの読みのまま
  [raw`\operatorname{grad}f`, '@gradf'],
  [raw`\partial_xf`, '@diff(x)f'],
  [raw`a_{+}`, 'a_(+)'],
]
for (const [latex, want] of READS) check(latex, text(latex), want)
let refused = false
try {
  latexToText(raw`'_+`)
} catch {
  refused = true
}
check('名前の無い添字は、今までどおり断る', refused, true)

// 1 要素の波括弧は、集合（小数部分ではない）。保存した行でも同じ
check('一点の劣微分', [raw`\partial f(3)=\{6\}`, raw`\partial f\left(1\right)=\left\{-1\right\}`].map(text), ['∂f(3)=⦃6⦄', '∂f(1)=⦃-1⦄'])
check('小数部分は変えない', text(raw`y=\{x\}`), 'y=@fracpart(x)')

// 条件の後ろの (∀x)
const set = (latex: string) => bare(latexToSetText(latex))
// x(t) を使う t の関数の定義は、書いたまま（微分方程式 x'(t)=y(t) は x'=y）
check('エネルギー', set(raw`E(t)=x'(t)^2+x(t)^2`), "E(t)=x'(t)^(2)+x(t)^(2)")
check('微分方程式', set(raw`x'(t)=-2x(t)`), "x'=-2x")
check('後ろの ∀', set(raw`\{s\mid f(x)\ge f(a)+s(x-a)\ (\forall x)\}`), '⦃s∣@forall(x)f(x)>=f(a)+s(x-a)⦄')
check('範囲つき', set(raw`\{s\mid f(x)\ge sx\ (\forall x\in[0,1])\}`), set(raw`\{s\mid \forall x\in[0,1],f(x)\ge sx\}`))
check('前の ∀ は変えない', set(raw`\{s\mid \forall x\in\mathbb{R},f(x)\ge sx\}`), '⦃s∣@forall(x)f(x)>=sx⦄')

// ⚙「方向を長さ 1 に直す」: 前に保存した行（印が無い）は長さで割る。新しく打った行は割らない
const row = raw`D_{\left(3,4\right)}f\left(1,2\right)`
const typed = withLineMark(undefined, '', row)
check('方向微分の行', [usesDirection(row), usesDirection(raw`D_{n}+1`), usesDirection('y=x')], [true, false, false])
check('保存した行', [unitDirection(undefined), bare(rowText(row, undefined))], [true, '@at(@ddir((3,4))f,x,1,y,2)'])
check('打った行', [typed, bare(rowText(row, typed))], [{ dir: 'raw' }, '@at(@dirv((3,4))f,x,1,y,2)'])
check('⚙ で入れる', bare(rowText(row, { dir: 'unit' })), '@at(@ddir((3,4))f,x,1,y,2)')
const other = raw`D_{\left(6,8\right)}f\left(1,2\right)`
check('保存した行を直しても、読みは変わらない', withLineMark(undefined, row, other), undefined)
check('選んだ値も残る', withLineMark({ dir: 'unit' }, row, other), { dir: 'unit' })
check('方向微分でなくなれば外す', withLineMark({ dir: 'raw' }, row, 'y=x'), undefined)

// 劣微分の行は、数直線の集合
check('劣微分', [raw`\partial f(0)`, raw`\partial_{C}f(0)`, raw`S=\partial f(a)`].map(isSingleSet), [true, true, true])
check('境界・偏微分は変えない', [raw`\partial A`, raw`\partial_x f`, raw`\frac{\partial f}{\partial x}`].map(isSingleSet), [false, false, false])

if (failures > 0) throw new Error(`${failures} 件`)
console.log('ok: 微分の種類の読み')
