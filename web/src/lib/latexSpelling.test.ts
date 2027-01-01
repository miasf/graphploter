// 貼り付けた LaTeX の書き方の違い（担当 kc33）: 書き方だけを替えた行が、計算エンジンの同じ文になること（latexSpelling.ts・latexRows.ts・latexPaste.ts）。
// 答えの表のもっと多くの行での比べは scripts/spelling-check.mjs。実行: npm test -- latexSpelling
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { latexToSetText, latexToText } from './latex.ts'
import { clipboardLatex, normalizeExternalLatex, pastedRows } from './latexPaste.ts'
import { bareRow, canonicalSpelling } from './latexSpelling.ts'
import { WAYS } from './spellingWays.ts'

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const raw = String.raw
const text = (latex: string, f = latexToSetText) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `読めない: ${(e as Error).message}`
  }
}
const pasted = (latex: string) => text(normalizeExternalLatex(latex, 'plain'))

// ---- 表 core/tests/data/spellings.tsv の変換（計算エンジンのテストが読む） ----
const data = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const read = (name: string): string[] => readFileSync(data(name), 'utf8').split(/\r?\n/).filter((l: string) => l)
const flat = (t: string) => t.replace(/\s+/g, ' ').trim()
const table = read('spellings.tsv').map((l) => l.split('\t'))
/** 前の行の a=5 は、画面と同じくスライダー `$a=5` */
const slider = (t: string, k: number, all: string[]) => (k < all.length - 1 && /^[a-z]=-?\d+$/.test(t) ? `$${t}` : t)
const texts = table.map(([, , latex]) => latex.split(';;').map((l) => flat(latexToSetText(normalizeExternalLatex(l, 'plain')))).map(slider).join(' ; '))
// @ts-ignore
const { env } = process
if (env.SPELLINGS_WRITE) writeFileSync(data('spellings.txt'), texts.join('\n') + '\n')
else read('spellings.txt').forEach((want, k) => check(`表の ${table[k][0]} 番`, texts[k], want))
// 貼り付けの直しを通さない行（保存した行・共有した行・打った行）も同じ文
table.forEach(([n, , latex], k) => check(`表の ${n} 番（貼り付けの直しなし）`, latex.split(';;').map((l) => text(l)).map(slider).join(';'), texts[k].split(' ; ').map((t) => t.replace(/\s+/g, '')).join(';')))

// ---- 正しい主張と間違った主張の行を、全部の書き方で ----
const ROWS = [
  raw`\int_0^3 x^2\,dx=\frac{27}{3}`, raw`\int_0^3 x^2\,dx=\frac{27}{2}`,
  raw`\lim_{n\to\infty}\left(1+\frac{2}{n}\right)^n=e^{2}`, raw`\lim_{n\to\infty}\left(1+\frac{2}{n}\right)^n=e^{3}`,
  raw`\sum_{k=1}^{n}k^3=\frac{n^2(n+1)^2}{4}`, raw`\sum_{k=1}^{n}k^3=\frac{n(n+1)^2}{4}`,
  raw`\forall x\in\mathbb R\ (x^2\ge0)`, raw`\forall x\in\mathbb R\ (x^3\ge0)`,
  raw`\forall a,b\in\mathbb R\left(\left|a+b\right|\le\left|a\right|+\left|b\right|\right)`, raw`\forall a,b\in\mathbb R\left(\left|a+b\right|\le\left|a\right|-\left|b\right|\right)`,
  raw`\{x\in\mathbb R\mid x^2<4\}=(-2,2)`, raw`\{x\in\mathbb R\mid x^2<4\}=(-4,4)`,
  raw`\begin{pmatrix}1&2\\3&4\end{pmatrix}\begin{pmatrix}0&1\\1&0\end{pmatrix}=\begin{pmatrix}2&1\\4&3\end{pmatrix}`, raw`\det\begin{pmatrix}1&2\\3&4\end{pmatrix}=2`,
  raw`f(x)=\begin{cases}x^2&x\ge0\\-x&x<0\end{cases}`, raw`e^{i\pi}=-1`, raw`\sin(x+y)=\sin x\cos y+\cos x\sin y`, raw`\sin(x+y)=\sin x\cos y-\cos x\sin y`,
  raw`A\setminus(B\cup C)=(A\setminus B)\cap(A\setminus C)`, raw`A\setminus(B\cup C)=(A\setminus B)\cup(A\setminus C)`,
  raw`\operatorname{rank}(AB)\le\min(\operatorname{rank}A,\operatorname{rank}B)`, raw`f''(x)+4f(x)=0`, raw`x_1+x_2=3`, raw`\binom{5}{2}=10`, raw`2^{-1}=\frac{1}{2}`,
  raw`f:\mathbb R\to\mathbb R`, raw`\alpha+\beta=\pi`, raw`\|u+v\|\le\|u\|+\|v\|`, raw`p\land q\Rightarrow p`, raw`\emptyset\subset A`,
]
/** 書き方を替えると、括弧が 1 組増えるだけの組（答えは同じ） */
const LOOSE = new Set(['関数の引数の波括弧'])
let pairs = 0
for (const [name, way] of Object.entries(WAYS)) {
  for (const row of ROWS) {
    const other = way(row)
    if (other === row) continue
    pairs++
    const same = (t: string) => (LOOSE.has(name) ? t.replace(/\(([a-z])\)/g, '$1') : t)
    check(`${name}: ${other}`, same(pasted(other)), same(text(row)))
  }
}
// 保存した行の読み方でも
for (const name of ['dfrac', 'leqslant', 'mathrm d', '全角の字', 'Unicode の記号', '終わりの .']) for (const row of ROWS) check(`保存した行 ${name}`, text(WAYS[name](row), latexToText), text(row, latexToText))

// ---- よそのソフト・教科書・百科事典の出力 ----
for (const [other, usual] of [
  [raw`f(x)=\left\{ \begin{array}{rl} x & (x>0) \\ -x & (x\leqq 0) \end{array} \right.`, raw`f(x)=\begin{cases}x&(x>0)\\-x&(x\le0)\end{cases}`],
  [raw`\left\{ \begin{array}{ccc} x+y & = & 1 \\ x-y & = & 3 \end{array} \right.`, raw`\begin{cases}x+y=1\\x-y=3\end{cases}`],
  [raw`\begin{eqnarray}y&=&x^2\\z&=&2x\end{eqnarray}`, raw`\begin{aligned}y&=x^2\\z&=2x\end{aligned}`],
  [raw`\begin{array}{rcl}y&=&x^2\\z&=&2x\end{array}`, raw`\begin{aligned}y&=x^2\\z&=2x\end{aligned}`],
  [raw`y=x^2\\z=2x`, raw`\begin{aligned}y&=x^2\\z&=2x\end{aligned}`],
  [raw`{\displaystyle |x|={\begin{cases}x,&{\text{if }}x\geq 0\\-x,&{\text{if }}x<0\end{cases}}}`, raw`\left|x\right|=\begin{cases}x&x\ge0\\-x&x<0\end{cases}`],
  [raw`{\displaystyle {\frac {d}{dx}}\sin x=\cos x.}`, raw`\frac{d}{dx}\sin x=\cos x`],
  [raw`\frac{d}{d x} f{\left(x \right)} + \log{\left(x \right)}`, raw`\frac{d}{dx}f(x)+\log(x)`],
  [raw`\int\limits_{0}^{1} x^{2}\, dx`, raw`\int_0^1x^2dx`],
  [raw`A=\left[\begin{smallmatrix}1&2\\3&4\end{smallmatrix}\right]`, raw`A=\begin{pmatrix}1&2\\3&4\end{pmatrix}`],
  [raw`\left.x^2\Bigr|_{x=3}`, raw`\left.x^2\right|_{x=3}`],
  [raw`\overline{\lim}_{n\to\infty}a_n`, raw`\limsup_{n\to\infty}a_n`],
  [raw`\{f:A\to B\}`, raw`\left\{f:A\to B\right\}`],
  ['x² + y² = 1', 'x^2+y^2=1'],
  ['∫₀¹ x² dx', raw`\int_0^1x^2\,dx`],
  ['√(x²+1)', raw`\sqrt{x^2+1}`],
  ['2∣E∣', raw`2\left|E\right|`],
  ['a∣b', raw`a\mid b`],
  [raw`\int_0^1 x^2{\mathrm{d}x}`, raw`\int_0^1x^2\,dx`],
  [raw`\int_0^1 x^2\rm{d}x`, raw`\int_0^1x^2\,dx`],
  ['lim_{x→0} sin x/x=1', raw`\lim_{x\to0}sin x/x=1`],
  ['log₂8=3', raw`\log_28=3`],
  ['17≡2 (mod 5)', raw`17\equiv2\pmod5`],
  [raw`\sum_{\begin{subarray}{l}1\le i\le3\\1\le j\le3\end{subarray}}ij`, raw`\sum_{\substack{1\le i\le3\\1\le j\le3}}ij`],
  [raw`y=x\qquad(2)`, 'y=x'],
  [raw`E\bigl[X^2\bigr]-E\bigl[X\bigr]^2`, raw`E[X^2]-E[X]^2`],
  [raw`\mathcal L^{-1}\Bigl[\frac1{s+1}\Bigr](t)`, raw`\mathcal L^{-1}\left[\frac1{s+1}\right](t)`],
  [raw`2\bigl[x+1\bigr]`, raw`2(x+1)`],
  [raw`\mathop{\rm lim}_{x\to0}\frac{\sin x}{x}=1`, raw`\lim_{x\to0}\frac{\sin x}{x}=1`],
  [raw`\mathop{\rm max}\limits_{0\le t\le1}t^2`, raw`\max_{0\le t\le1}t^2`],
  [raw`A^{\rm T}A`, raw`A^{\mathrm T}A`],
  [raw`{\bf a}\cdot{\bf b}=0`, raw`\mathbf a\cdot\mathbf b=0`],
  ['① y=x^2', 'y=x^2'],
  ['2(y+1)=x', '2(y+1)=x'],
  ['∣∣x∣−1∣', raw`\left|\left|x\right|-1\right|`],
] as const) check(`よその出力 ${other}`, pasted(other), text(usual))

// ---- 意味の違う書き方は、1 つにしない ----
for (const [a, b] of [
  [raw`\|a\|`, raw`|a|`],
  [raw`[x]`, raw`\Bigl[x\Bigr]`],
  [raw`\mathbf R`, raw`\mathbb R`],
  [raw`A\subset B`, raw`A\in B`],
  [raw`P\to Q`, raw`P\mapsto Q`],
  [raw`(1,2)`, raw`[1,2]`],
  [raw`a\cdot b`, raw`a\times b`],
  [raw`\{1,2\}`, raw`(1,2)`],
]) check(`${a} と ${b} は別`, text(a) !== text(b), true)
for (const same of [raw`a_1=d`, raw`ad-bc`, raw`\frac{ad}{bc}`, raw`\mathrm{e}+e`, raw`\mathbf{R}\mathbf{x}=\mathbf{b}`, raw`x>0\quad y>0`, raw`\left(x\right)^2`, raw`\{x\mid|x|<1\}`, raw`P(A|B)`, raw`f|_A`, '1,000', raw`a\,b`, raw`2\,345x`, raw`\text{ は素数}`, raw`{a+b}c`, raw`\left.\frac{1}{x}\right|`]) {
  const now = canonicalSpelling(same)
  check(`そのまま ${same}`, now === same || now.replace(/\s/g, '') === same.replace(/\s/g, ''), same !== raw`2\,345x` || now === same)
}
check('1 度そろえた式は、もう変わらない', Object.values(WAYS).flatMap((way) => ROWS.map((r) => canonicalSpelling(way(r)))).filter((l) => canonicalSpelling(l) !== l), [])
check('終わりの点', [raw`x=1.`, raw`1+2+\cdots`, '1+2+...', raw`\left.x\right.`, raw`x=1\,`, '0.5', '(1,2),'].map(bareRow), ['x=1', raw`1+2+\cdots`, '1+2+...', raw`\left.x\right.`, 'x=1', '0.5', '(1,2)'])

// ---- 2 つ以上の式 ----
for (const [source, rows] of [
  ['y=x^2\ny=2x+1', ['y=x^2', 'y=2x+1']],
  ['$y=x^2$\n$y=2x+1$', ['y=x^2', 'y=2x+1']],
  ['$$y=x^2$$\r\n$$y=2x+1$$', ['y=x^2', 'y=2x+1']],
  ['$x=1$, $y=2$', ['x=1', 'y=2']],
  ['$x=1$ と $y=2$。', ['x=1', 'y=2']],
  ['\\[y=x^2\\]\n\n\\[y=2x\\]', ['y=x^2', 'y=2x']],
  ['\\sin x\n\\cos x', ['\\sin x', '\\cos x']],
  // 1 つの式の続き
  ['f(x)=x^2\n+2x', null],
  ['f(x)=x^2+\n2x', null],
  ['(x+1)^2\n=x^2+2x+1', null],
  ['\\int_0^1\nx^2\\,dx', null],
  ['f(x)=\\frac{1\n}{x}', null],
  ['\\begin{align}y&=x\\\\\nz&=2\\end{align}', null],
  // 文章の中の式は、分けない
  ['$a>0$ のとき $a+1>0$', null],
  ['y=x^2', null],
] as [string, string[] | null][]) check(`行に分ける ${JSON.stringify(source)}`, pastedRows(source), rows)
check('右肩の × の後の空きは、∀ の範囲と中身の区切り', [raw`\forall x\in(\mathbb Z/5\mathbb Z)^\times\ x^2=1`, raw`\forall x\in K^{\times}\,x\ne0`, raw`a\times\ b`].map((l) => text(l)), ['@forall(x∈(ℤ/5ℤ)^(×))x^(2)=1', '@forall(x∈K^(×))x≠0', 'a×b'])
check('貼り付けた式の番号', ['(2) y=x^2', '2. y=x^2', '(2)(x+1)=y'].map((s) => clipboardLatex(null, s)), ['y=x^2', 'y=x^2', null])
check('打っている LaTeX ソースの (2) は積', pasted('(2) y=x^2'), '(2)y=x^(2)')
check('番号の付いた行', pastedRows('(1) y=x\n(2) y=2x'), ['y=x', 'y=2x'])
check('1 つの欄に入れるときは連立', pasted('y=x^2\ny=2x+1'), 'y=x^(2),y=2x+1')
check('文章の混ざった行は案内', text('$a>0$ のとき $a+1>0$').startsWith('読めない: 式を 1 つずつ、別の行に貼り付けてください'), true)

if (failures > 0) throw new Error(`latexSpelling: ${failures} 件失敗`)
console.log(`latexSpelling: すべて成功（表 ${table.length} 行・書き方を替えた組 ${pairs}）`)
