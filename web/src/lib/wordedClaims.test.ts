// 教科書の文のままの主張（wordedClaims.ts）が、正しい向き・否定・範囲の記号の文になるか。分からない言葉が残る行は直さないか
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync } from 'node:fs'
import { latexToSetText } from './latex.ts'
import { premiseRowsFor } from './views/premiseRows.ts'
import { WORDED, withoutWords, wordedText } from './wordedClaims.ts'

let bad = 0
/** 葉の「閉じる文字」と文だけの、短い形 */
const short = (t: string | null): string =>
  (t ?? 'なし')
    .replace(/^@worded⟪[^⟪⟫]*⟫⟪([^⟪⟫]*)⟫/, (_, d: string) => (d ? `${d} ; ` : ''))
    .replace(/L⟪([^␟]*)␟([^␟]*)␟[^⟫]*⟫/g, (_, over: string, text: string) => `[${over ? `${over}: ` : ''}${text.replace(/\s+/g, '')}]`)
const same = (latex: string, want: string) => {
  const got = short(wordedText(latex, latexToSetText))
  if (got === want) return
  bad++
  console.error(`✗ ${latex}\n  得た: ${got}\n  期待: ${want}`)
}
const t = String.raw

// 必要・十分の向き。「A は B であるための必要条件」は B⇒A
same(t`x^2=1\text{ は }x=1\text{ であるための必要条件だが十分条件でない}`, 'A⟪[!x∈ℝ: x=1⇒x^(2)=1]N⟪[!x∈ℝ: x^(2)=1⇒x=1]⟫⟫')
same(t`x^2=1\text{ は }x=1\text{ であるための十分条件だが必要条件でない}`, 'A⟪N⟪[!x∈ℝ: x=1⇒x^(2)=1]⟫[!x∈ℝ: x^(2)=1⇒x=1]⟫')
same(t`x>2\text{ であるためには、}x>1\text{ であることが必要である}`, '[!x∈ℝ: x>2⇒x>1]')
same(t`x^2=x\text{ となるのは }x=1\text{ のときに限る}`, 'W⟪[!x∈ℝ: x^(2)=x⇒x=1][!x∈ℝ: x=1⇒x^(2)=x]⟫')
same(t`x=1\text{ only if }x^2=1`, '[x∈ℝ: x=1⇒x^(2)=1]')
// 否定の掛かる所
same(t`21\text{ は素数でなく、奇数である}`, 'A⟪[isprime(21)=0][mod(21,2)=1]⟫')
same(t`x^2=1\text{ ならば }x=1\text{ とは限らない}`, 'N⟪[x∈ℝ: x^(2)=1⇒x=1]⟫')
same(t`\text{命題「}x>1\text{ ならば }x^2>1\text{」の逆は偽である}`, 'N⟪[!x∈ℝ: x^(2)>1⇒x>1]⟫')
same(t`[0,1)\text{ は開集合でも閉集合でもない}`, 'A⟪N⟪[[0,1)は開集合]⟫N⟪[[0,1)は閉集合]⟫⟫')
// 述語に、左の主語と場所を補う
same(t`f(x)=\lvert x\rvert\text{ は }x=0\text{ で連続だが微分可能でない}`, 'f(x)= abs(x) ; A⟪[fはx=0で連続]N⟪[fはx=0で微分可能]⟫⟫')
same(t`f(x)=\lfloor x\rfloor\text{ は }x=2\text{ で連続でないが }x=\frac12\text{ で連続である}`, 'f(x)= floor(x) ; A⟪N⟪[fはx=2で連続]⟫[fはx=((1)/(2))で連続]⟫')
// 整数の言葉の文字は整数、ほかは実数
same(t`n\text{ が }6\text{ の倍数ならば }n\text{ は偶数である}`, '[n∈ℤ: 6∣n⇒mod(n,2)=0]')
same(t`\text{Let }n\text{ be an integer. If }n^2\text{ is even, then }n\text{ is even.}`, '[n∈ℤ: mod(n^(2),2)=0⇒mod(n,2)=0]')
// 行の中で並んだ言葉だけを先に直して、「a または mod(b,2)=0」としない
same(t`ab\text{ が偶数ならば、}a\text{ または }b\text{ は偶数である}`, '[a∈ℤ;b∈ℤ: mod(ab,2)=0⇒(mod(a,2)=0∨mod(b,2)=0)]')
// そのまま打った行も同じ
same('n が 6 の倍数ならば n は偶数である', '[n∈ℤ: 6∣n⇒mod(n,2)=0]')

// 直さない行
for (const latex of [
  // 2 通りに読める
  t`a,b\text{ がともに偶数でないならば }ab\text{ は偶数である}`,
  // 知らない言葉が残る
  t`n\text{ が楽しい数ならば }n\text{ は偶数である}`,
  t`f(x)=x^2\text{ は }x=0\text{ でなめらかだが連続でない}`,
  t`x>0\text{ ならば }x>1\text{ である。ただし例外がある}`,
  // 下の行の条件
  t`m,n\text{ は奇数}`,
  t`p,q\text{ は異なる素数}`,
  t`f\text{ は単射}`,
  // 範囲の付いた図・定義
  t`y=x^2\quad\text{if }x>0`,
  t`x>0\text{ のとき、}f(x)=x^2`,
  // 場合分け
  t`f(x)=\begin{cases}1&x\text{ は有理数}\\0&x\text{ は無理数}\end{cases}`,
  // 今までの読み方で、全部が記号の文になる
  t`\text{任意の }x\in\mathbb R\text{ に対して }x^2\ge0`,
  t`x^2+y^2=1`,
]) same(latex, 'なし')

// 画面の変換の入口でも同じ。前の変換の文も一緒に渡す（下の行の条件に使う）
const row = latexToSetText(t`7\text{ は素数だが }9\text{ は素数でない}`)
if (!row.startsWith(`${WORDED}⟪`) || !row.includes('7 は素数だが')) {
  bad++
  console.error(`✗ 入口: ${row}`)
}

// 言葉の条件の行が、下の行に渡る（「A は対称行列である」も「A は対称行列」も同じ）
for (const given of [t`A\text{ は正定値である}`, t`A\text{ は正定値}`]) {
  const rows = [latexToSetText(given), latexToSetText(t`\det A>0`)]
  if (premiseRowsFor(rows, 1, new Set()).join() !== '0') {
    bad++
    console.error(`✗ 条件の行が渡らない: ${rows.join(' ; ')}`)
  }
}
if (withoutWords('x=1') !== 'x=1' || withoutWords(row) !== '7 は素数だが isprime (9)=0') {
  bad++
  console.error(`✗ 今までの文: ${withoutWords(row)}`)
}
// 「there exists … for every …」は、かかり方が 2 通り
same(t`\text{There exists an integer }n\text{ such that }n>x\text{ for every real number }x`, 'なし')

// 答えの表の行は、\\text{…} に入れても、言葉をそのまま打っても、同じ文になる
const table = (readFileSync(new URL('../../../core/tests/data/worded_claims.tsv', import.meta.url), 'utf8') as string).split('\n').filter((l) => l !== '' && !l.startsWith('#'))
const tail = (s: string | null) => s?.replace(/^@worded⟪[^⟪⟫]*⟫/, '').replace(/P⟪(.*)⟫$/, '$1') ?? null
let compared = 0
for (const l of table) {
  const latex = l.split('\t')[2].split(';;').at(-1)!
  const bare = latex.replace(/\\text\{([^{}]*)\}/g, '$1').trim()
  const [a, b] = [wordedText(latex, latexToSetText), /[ぁ-ん]/.test(bare) ? wordedText(bare, latexToSetText) : null].map(tail)
  if (a === null || b === null) continue
  compared++
  if (a !== b) {
    bad++
    console.error(`✗ そのまま打った行と違う: ${latex}\n  ${a}\n  ${b}`)
  }
}
if (compared < 600) {
  bad++
  console.error(`✗ 比べた行が少ない: ${compared}`)
}

if (bad > 0) throw new Error(`${bad} 個が違う`)
console.log('wordedClaims: ok')
