// 空きだけで離した、1 行の 2 つの式と、集合の波括弧の中の条件・元（空きを読み飛ばして、掛け算でつながない）
import { latexToSetText, latexToText } from './latex.ts'

let failed = 0
function check(latex: string, want: string) {
  for (const [name, read] of [['保存した行', latexToText], ['新しい行', latexToSetText]] as const) {
    const [a, b] = [latex, want].map((s) => {
      try {
        return read(s).replace(/\s+/g, '')
      } catch (e) {
        return `誤り: ${String(e)}`
      }
    })
    if (a !== b) {
      failed++
      console.error(`${name} ${latex}\n  出た: ${a}\n  要る: ${b}`)
    }
  }
}

// 合同式と、もう 1 つの式
check(String.raw`a\equiv b\pmod n\quad c=d`, String.raw`a\equiv b\pmod n\land c=d`)
check(String.raw`8\equiv2\pmod{3}\qquad7=7`, String.raw`8\equiv2\pmod{3}\land7=7`)
check(String.raw`7=7\quad8\equiv2\pmod 3`, String.raw`7=7\land8\equiv2\pmod 3`)
check(String.raw`a\equiv b\pmod n\quad c\equiv d\pmod n`, String.raw`a\equiv b\pmod n\land c\equiv d\pmod n`)
check(String.raw`n\equiv2\pmod3\quad n>3`, String.raw`n\equiv2\pmod3\land n>3`)
// ≡ と法の間の空きは、区切りでない
check(String.raw`a\equiv b\quad\pmod n`, String.raw`a\equiv b\pmod n`)

// 集合の条件
check(String.raw`\{x\mid x>0\quad x<3\}`, String.raw`\{x\mid x>0,x<3\}`)
check(String.raw`\left\{x\mid x>0\qquad x<3\right\}`, String.raw`\left\{x\mid x>0,x<3\right\}`)
check(String.raw`\{(x,y)\mid x>0\quad y<3\}`, String.raw`\{(x,y)\mid x>0,y<3\}`)
check(String.raw`\{x\mid x>0\quad x<3\quad x\ne1\}`, String.raw`\{x\mid x>0,x<3,x\ne1\}`)
check(String.raw`\{n\in\{1,2,3,4\}\mid n\equiv2\pmod3\quad n>3\}`, String.raw`\{n\in\{1,2,3,4\}\mid n\equiv2\pmod3,n>3\}`)
check(String.raw`A=\{x\mid x\in\{1,2,5\}\quad x<3\}`, String.raw`A=\{x\mid x\in\{1,2,5\},x<3\}`)
check(String.raw`\{x\mid x>0\ x<3\}`, String.raw`\{x\mid x>0,x<3\}`)
check(String.raw`\{x\mid x<3\,x>0\}`, String.raw`\{x\mid x<3,x>0\}`)
check(String.raw`\{1\quad2\quad3\}`, String.raw`\{1,2,3\}`)
// 掛け算の空き・カンマの後の空き・記号のまわりの空きは、今までどおり
check(String.raw`\{x\mid 0<2\ x<3\}`, String.raw`\{x\mid 0<2x<3\}`)
check(String.raw`\{x\mid x=2\,y\}`, String.raw`\{x\mid x=2y\}`)
check(String.raw`\{\,x\ \mid\ x>0,\ x<3\,\}`, String.raw`\{x\mid x>0,x<3\}`)
check(String.raw`\{x\mid x>0\ \land\ x<3\}`, String.raw`\{x\mid x>0\land x<3\}`)
check(String.raw`\{x\mid x>0\quad\land\quad x<3\}`, String.raw`\{x\mid x>0\land x<3\}`)
check(String.raw`\{1,\ 2,\,3\}`, String.raw`\{1,2,3\}`)
check(String.raw`\{x\mid\exists k\in\mathbb Z\ (x=2k)\}`, String.raw`\{x\mid\exists k\in\mathbb Z(x=2k)\}`)
check(String.raw`\{2\,k\mid k\in\{1,2\}\}`, String.raw`\{2k\mid k\in\{1,2\}\}`)

if (failed) {
  console.error(`失敗 ${failed} 件`)
  process.exit(1)
}
console.log('空きで離した式のテスト 通過')
