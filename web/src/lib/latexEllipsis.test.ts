// 「…」の略記（計画 docs/plan-ellipsis.md = 文書 19）の EL0: 今の LaTeX → 計算エンジンの文字列の変換を固定する。
// 1.2 章の「今の動き」のとおり、latex.ts は \cdots・\ldots・\dots などを `…` に変えて通すだけで、意味は計算エンジン側で決める。
// 後のステップで変える所（循環小数の上線・連分数の括弧・q-ポッホハマー記号・素数の下付き・\substack）は、
// 「今は誤り／今はこの文字列」を書いておき、変えたステップがここを直す（期待を新しくする）。
// EL1 で直した所: 書き方の揺れ（D1）を全部 … に（\ddots・\dotsm・\dotso・\dotsi・\mathellipsis・⋯・⋱・点 3 つ）、
// \cdot\cdots は \cdot の無い形と同じ文字列に。\vdots・\ldotp・\cdotp は今のまま誤り。
// EL6: 連分数の括弧 [a_0; a_1, …] と、その中の上線は今の変換のまま（上線は conj(…)。計算エンジンが周期と読む）。上線の行を足した。
// EL14 で直した所: Σ・Π の下の素数の言葉・\mathbb{P}・添字の文字だけ・\substack（下の「Π の拡充の今の変換」の表）。
// 実行: node --experimental-strip-types --no-warnings web/src/lib/latexEllipsis.test.ts
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** 誤りなら文、通れば null */
function message(latex: string): string | null {
  try {
    latexToText(latex)
    return null
  } catch (e) {
    return (e as Error).message
  }
}

// ---- 今の変換（… に変えて通す）。計算エンジンの `core/tests/ellipsis.rs` はこの文字列を使う ----
const cases: [string, string][] = [
  // A 項の並び
  [String.raw`1+2+\cdots+100`, '1+2+…+100'],
  [String.raw`1^2+2^2+\cdots+10^2`, '1^(2)+2^(2)+…+10^(2)'],
  [String.raw`1+2+\cdots+n`, '1+2+…+n'],
  [String.raw`1+3+5+\cdots+(2n-1)`, '1+3+5+…+(2n-1)'],
  [String.raw`x+x^2+\cdots+x^n`, 'x+x^(2)+…+x^(n)'],
  [String.raw`1+2+4+\cdots+64`, '1+2+4+…+64'],
  [String.raw`1+\frac12+\frac14+\cdots`, '1+((1)/(2))+((1)/(4))+…'],
  [String.raw`1-\frac13+\frac15-\cdots`, '1-((1)/(3))+((1)/(5))-…'],
  [String.raw`1-1+1-1+\cdots`, '1-1+1-1+…'],
  [String.raw`1-\frac13+\frac15+\cdots`, '1-((1)/(3))+((1)/(5))+…'],
  [String.raw`1+\frac12+\cdots`, '1+((1)/(2))+…'],
  // 積（点のすぐ前に \cdot が無い形は、点が積の項のように続く。EL1 で \cdot\cdots も同じ文字列にした。計算エンジンは並べた積と読む）
  [String.raw`\frac21\cdot\frac23\cdot\frac43\cdots`, '((2)/(1))*((2)/(3))*((4)/(3))…'],
  [String.raw`\frac21\cdot\frac23\cdot\frac43\cdot\cdots`, '((2)/(1))*((2)/(3))*((4)/(3))…'],
  [String.raw`1\cdot2\cdot3\cdots n`, '1*2*3…n'],
  [String.raw`\left(1-\frac{1}{2^2}\right)\left(1-\frac{1}{3^2}\right)\left(1-\frac{1}{4^2}\right)\cdots`, '(1-((1)/(2^(2))))(1-((1)/(3^(2))))(1-((1)/(4^(2))))…'],
  [String.raw`\cos\frac{x}{2}\cos\frac{x}{4}\cos\frac{x}{8}\cdots`, 'cos ((x)/(2)) cos ((x)/(4)) cos ((x)/(8))…'],
  // リスト
  [String.raw`\left[1,3,\ldots,9\right]`, '[1,3,…,9]'],
  [String.raw`[1,4,9,\ldots,100]`, '[1,4,9,…,100]'],
  [String.raw`[1,2,4,\ldots,64]`, '[1,2,4,…,64]'],
  [String.raw`[2,3,5,7,11,\ldots]`, '[2,3,5,7,11,…]'],
  [String.raw`[1,2,4,8,16,31,\ldots]`, '[1,2,4,8,16,31,…]'],
  // 値の並び（Q11）
  [String.raw`x=1,2,3,\ldots`, 'x=[1,2,3,…]'],
  // B 自分に似た入れ子
  [String.raw`1+\cfrac{1}{1+\cfrac{1}{1+\cdots}}`, '1+((1)/(1+((1)/(1+…))))'],
  [String.raw`\sqrt2^{\sqrt2^{\sqrt2^{\cdots}}}`, 'sqrt(2)^(sqrt(2)^(sqrt(2)^(…)))'],
  [String.raw`\sqrt{2+\sqrt{2+\cdots}}`, 'sqrt(2+ sqrt(2+…))'],
  [String.raw`\cos(\cos(\cos(\cdots)))`, 'cos ( cos ( cos (…)))'],
  [String.raw`x^{x^{x^{\cdots}}}`, 'x^(x^(x^(…)))'],
  [String.raw`\cos\cos\cdots x`, 'cos cos …x'],
  [String.raw`1+\cfrac{1}{1+\cfrac{1}{1+\ddots}}`, '1+((1)/(1+((1)/(1+…))))'],
  [String.raw`\sqrt{x+\sqrt{x+\cdots}}`, 'sqrt(x+ sqrt(x+…))'],
  // C 番号が進む入れ子
  [String.raw`\sqrt{1+2\sqrt{1+3\sqrt{1+\cdots}}}`, 'sqrt(1+2 sqrt(1+3 sqrt(1+…)))'],
  [String.raw`\cfrac{1}{1+\cfrac{2}{2+\cfrac{3}{3+\cdots}}}`, '((1)/(1+((2)/(2+((3)/(3+…))))))'],
  [String.raw`\sqrt{1+\sqrt{2+\sqrt{3+\cdots}}}`, 'sqrt(1+ sqrt(2+ sqrt(3+…)))'],
  [String.raw`1+\cfrac{1^2}{2+\cfrac{3^2}{2+\cfrac{5^2}{2+\cdots}}}`, '1+((1^(2))/(2+((3^(2))/(2+((5^(2))/(2+…))))))'],
  // 連分数の記法（角括弧のまま通す。計算エンジンがセミコロンのある角括弧を連分数と読む。EL6）
  [String.raw`\left[1;2,2,2,\ldots\right]`, '[1;2,2,2,…]'],
  [String.raw`[2;1,2,1,1,4,1,1,6,\ldots]`, '[2;1,2,1,1,4,1,1,6,…]'],
  [String.raw`[3;7,15,1,292]`, '[3;7,15,1,292]'],
  // 周期の上線は共役 conj のまま通す。連分数の括弧の中の conj(…) を、計算エンジンが周期の印と読む（EL6。EL7 の循環小数と同じ）
  [String.raw`[1;\overline{2}]`, '[1; conj(2) ]'],
  [String.raw`[2;\overline{1,4}]`, '[2; conj(1,4) ]'],
  [String.raw`\left[1;2,\overline{3}\right]`, '[1;2, conj(3) ]'],
  [String.raw`[1;]`, '[1;]'],
  // 循環小数（上線は共役 conj のまま通す。小数のすぐ後ろの conj(数字) を、計算エンジンが循環の印と読む。EL7）
  [String.raw`0.333\ldots`, '0.333…'],
  [String.raw`0.1666\ldots`, '0.1666…'],
  [String.raw`0.999\ldots`, '0.999…'],
  [String.raw`3.14159\ldots`, '3.14159…'],
  [String.raw`0.333...`, '0.333…'],
  [String.raw`0.\overline{142857}`, '0. conj(142857)'],
  [String.raw`0.1\overline{6}`, '0.1 conj(6)'],
  [String.raw`0.\bar{3}`, '0. conj(3)'],
  [String.raw`0.\overline{09}`, '0. conj(09)'],
  // 引数の並び（EL1 で「引数の並びの … は使えません」と計算エンジンが言う）
  [String.raw`f(x_1,\ldots,x_n)`, 'f(x_1,…,x_(n))'],
]
for (const [latex, want] of cases) check(latex, latexToText(latex), want)

// ---- 番号で並べた組・行列の \vdots・番号の付いた要素の集合（計算エンジンの `core/tests/listed_tuples.rs`） ----
const spaces = (t: string) => t.replace(/\s+/g, '')
for (const [latex, want] of [
  [String.raw`v=(1,2,\ldots,6)`, 'v=(1,2,…,6)'],
  [String.raw`v=(3,6,\ldots,3m)`, 'v=(3,6,…,3m)'],
  [String.raw`(s_{i+1}-s_i)_{i=1}^{m-1}`, '@tupleof(i,1,m-1)(s_(i+1)-s_(i))'],
  [String.raw`\left(s_i^2\right)_{1\le i\le m}`, '@tupleof(i,1,m)(s_(i)^(2))'],
  [String.raw`(2^k)_{0\le k<m}`, '@tupleof(k,0,m-1)(2^(k))'],
  [String.raw`(k^2)_{k=1,\ldots,m}`, '@tupleof(k,1,m)(k^(2))'],
  [String.raw`D(x)=(x_{i+1}-x_i)_{i=1}^{3}`, 'D(x)=@tupleof(i,1,3)(x_(i+1)-x_(i))'],
  [String.raw`\begin{pmatrix}b_{11}&\cdots&b_{1n}\\\vdots&\ddots&\vdots\\b_{m1}&\cdots&b_{mn}\end{pmatrix}`, '⟦b_11,…,b_(1n);…,…,…;b_(m1),…,b_(mn)⟧'],
  [String.raw`\operatorname{conv}\{p_1,p_2,\ldots,p_n\}`, '{conv}(p_1,p_2,…,p_(n))'],
  [String.raw`P=\{q_1,\ldots,q_m\}`, 'P=⦃q_1,…,q_(m)⦄'],
] as [string, string][]) {
  check(latex, spaces(message(latex) ?? latexToText(latex)), want)
}
// 終わりの無い並びは数列、ふつうの積・添字の無い括弧は組にしない
for (const latex of [String.raw`(a_n)_{n=1}^{\infty}`, String.raw`(a+b)^{3}`, String.raw`(k+1)`]) {
  check(`組でない ${latex}`, (message(latex) ?? latexToText(latex)).includes('@tupleof'), false)
}
// 数の並びの集合は今までどおり、画面の側で並べる
check('数の集合', latexToText(String.raw`A=\{2,4,\ldots,10\}`), 'A=⦃2,4,6,8,10⦄')

// ---- 書き方の揺れ（D1）: 14 通りがどれも同じ文字列（EL1） ----
for (const dots of [
  String.raw`\cdots`, String.raw`\ldots`, String.raw`\dots`, String.raw`\dotsc`, String.raw`\dotsb`, String.raw`\dotsm`, String.raw`\dotso`,
  String.raw`\dotsi`, String.raw`\ddots`, String.raw`\mathellipsis`, '...', '…', '⋯', '⋱',
]) {
  check(`D1 ${dots}`, message(`1+${dots}+n`) ?? latexToText(`1+${dots}+n`), '1+…+n')
  check(`D1 リスト ${dots}`, latexToText(`[1,2,${dots},10]`), '[1,2,…,10]')
}

// ---- 今は誤りのもの（\vdots（縦）・\ldotp・\cdotp（点 1 つ）は D1 で今のまま誤り） ----
for (const [latex, why] of [
  [String.raw`\vdots`, '\\vdots はまだ使えません'],
  [String.raw`1+\vdots+n`, '\\vdots はまだ使えません'],
  [String.raw`1\ldotp2`, '\\ldotp はまだ使えません'],
  [String.raw`1\cdotp2`, '\\cdotp はまだ使えません'],
  // `(a;q)` の形でない括弧の後ろの添字は今のまま誤り（q-ポッホハマー記号は EL16 で書けるようにした。下の表）
  [String.raw`(q)_\infty`, '添字は文字の後ろに'],
  [String.raw`\left(a,q\right)_{5}`, '添字は文字の後ろに'],
  [String.raw`(a;q;r)_{5}`, '添字は文字の後ろに'],
  [String.raw`(a;q)^{2}_{5}`, '添字は文字の後ろに'],
] as [string, string][]) {
  const m = message(latex)
  check(`誤り ${latex}`, m !== null && m.includes(why), true)
}

// ---- Π の拡充の今の変換（明示の形はそのまま通る） ----
const products: [string, string][] = [
  [String.raw`\prod_{k=1}^{\infty}\left(1+\frac{(-1)^{k+1}}{k}\right)`, '@prod(k,1,∞) (1+(((-1)^(k+1))/(k)))'],
  [String.raw`\prod_{k=1}^{\infty}\left(1+2^{-k}\right)^{2^k}`, '@prod(k,1,∞) (1+2^(-k))^(2^(k))'],
  [String.raw`\prod_{k=1}^{\infty}e^{1/k^2}`, '@prod(k,1,∞) e^(1/k^(2))'],
  [String.raw`\lim_{n\to\infty}\prod_{k=1}^{n}\left(1+\frac{1}{k^2}\right)`, '@lim(n,∞) @prod(k,1,n) (1+((1)/(k^(2))))'],
  [String.raw`y=x\prod_{k=1}^{\infty}\left(1-\frac{x^2}{k^2\pi^2}\right)`, 'y=x @prod(k,1,∞) (1-((x^(2))/(k^(2) pi ^(2))))'],
  [String.raw`y=xe^{\operatorname{eulergamma}x}\prod_{k=1}^{\infty}\left(1+\frac{x}{k}\right)e^{-x/k}`, 'y=xe^(eulergamma x) @prod(k,1,∞) (1+((x)/(k)))e^(-x/k)'],
  [String.raw`\prod_{k=1}^{n}(2k-1)`, '@prod(k,1,n) (2k-1)'],
  [String.raw`\prod_{k\ge1}\left(1+\frac{1}{k^2}\right)`, '@prodset(k; k>=1) (1+((1)/(k^(2))))'],
  [String.raw`\prod_{p\le100}\frac{1}{1-p^{-2}}`, '@prodset(p; p<=100) ((1)/(1-p^(-2)))'],
  [String.raw`\prod_{p\mid12}\left(1-\frac{1}{p}\right)`, '@prodset(p; p∣12) (1-((1)/(p)))'],
  [String.raw`\sum_{d\mid12}d`, '@sumset(d; d∣12) d'],
  [String.raw`\prod_{k=1}^{\infty}\left(1+\frac{i}{k}\right)`, '@prod(k,1,∞) (1+((i)/(k)))'],
  // EL16: q-ポッホハマー記号 (a;q)_n は @qpoch(a,q,n)（計算エンジンが Π_{j=0}^{n-1}(1−aq^j) に書き直し、読み方の文を出す）
  [String.raw`(q;q)_\infty`, '@qpoch(q,q,∞)'],
  [String.raw`(q;q)_{\infty}`, '@qpoch(q,q,∞)'],
  [String.raw`\left(\frac{1}{2};\frac{1}{2}\right)_{5}`, '@qpoch(((1)/(2)),((1)/(2)),5)'],
  [String.raw`\frac{1}{(x;x)_\infty}`, '((1)/(@qpoch(x,x,∞)))'],
  [String.raw`y=(x;q)_{n+1}`, 'y= @qpoch(x,q,n+1)'],
  // EL14: 素数の言葉・\mathbb{P} は isprime(p)=1、添字の文字だけは条件の無い ⊤（p を素数と読む慣習は計算エンジン）、\substack の行は「かつ」
  [String.raw`\prod_{p\ \text{素数}}\frac{1}{1-p^{-2}}`, '@prodset(p; isprime (p)=1) ((1)/(1-p^(-2)))'],
  [String.raw`\prod_{p\text{ prime}}\frac{1}{1-p^{-2}}`, '@prodset(p; isprime (p)=1) ((1)/(1-p^(-2)))'],
  [String.raw`\prod_{p\in\mathbb{P}}\frac{1}{1-p^{-2}}`, '@prodset(p; isprime (p)=1) ((1)/(1-p^(-2)))'],
  [String.raw`\prod_{p}\frac{1}{1-p^{-2}}`, '@prodset(p; ⊤) ((1)/(1-p^(-2)))'],
  [String.raw`\sum_{p}\frac{1}{p}`, '@sumset(p; ⊤) ((1)/(p))'],
  [String.raw`\sum_{p}\frac{1}{p^2}`, '@sumset(p; ⊤) ((1)/(p^(2)))'],
  [String.raw`\prod_{\substack{1\le k\le10\\ \operatorname{mod}(k,2)=1}}k`, '@prodset(k; 1<=k<=10, mod (k,2)=1) k'],
]
for (const [latex, want] of products) check(latex, latexToText(latex), want)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexEllipsis.test.ts: すべて成功')
