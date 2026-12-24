// 教科書の式の残りの組 2（文書 33）の、行の文への変換とキー。計算の答えは core/tests/textbook_second.rs。実行: npm test -- textbookSecond
import { CALC_PAGES } from './calcKeys.ts'
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/textbookSecond.ts'
import { checkSample } from './sampleChecks.ts'
import { VIEW_KEYS } from './views/viewNames.ts'

const R = String.raw
const bare = (s: string) => s.replace(/\s+/g, '')
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${what}: ${JSON.stringify(got)} は ${JSON.stringify(want)} でない`)
}

// 範囲を書いた微分方程式（括弧でも、カンマでも同じ行になる）
for (const latex of [R`y'=x-y\ \left(0\le x\le3\right)`, R`y'=x-y,\ 0\le x\le3`]) check(latex, bare(latexToText(latex)), "y'=x-y,0<=x<=3")
check('∈ の範囲', bare(latexToSetText(R`y'=x-y,\ y\left(0\right)=1,\ x\in\left[0,3\right]`)), "y'=x-y,y(0)=1,x∈[0,3]")

// 2 点の並び: 保存した行は並び、打った行は区間の形で届く（どちらかは計算エンジンが、A・B の中身で決める）
check('保存した L', bare(latexToText(R`L=\left[A,B\right]`)), 'L=[A,B]')
check('打った L', bare(latexToSetText(R`L=\left[A,B\right]`)), 'L=⦃x∣x∈([A,B])⦄')

// キーの長押しに、入れ口がある
const inserts = JSON.stringify([CALC_PAGES, VIEW_KEYS])
for (const part of [R`\sup\left\{#?\mid n\in\mathbb{N}\right\}`, R`y'=#?,\ y\left(0\right)=#?,\ 0\le x\le#?`, R`L=\left[A,B\right]`]) {
  if (!inserts.includes(JSON.stringify(part).slice(1, -1))) throw Error(`キーが無い: ${part}`)
}

for (const s of Object.values(SAMPLES).flat()) checkSample(s)
console.log('textbookSecond ok')
