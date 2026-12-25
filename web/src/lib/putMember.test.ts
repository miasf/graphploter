// 足りない集合を族の行に足す（views/putMember.ts）。実行: npm test
import { putMember } from './views/putMember.ts'

const failures: string[] = []
const check = (latex: string, member: string, want: string | null) => {
  const got = putMember(latex, member)
  if (got !== want) failures.push(`${latex}: ${got}（正しくは ${want}）`)
}

check(String.raw`T=\left\{\varnothing,\left\{1\right\}\right\}`, String.raw`\left\{1,2\right\}`, String.raw`T=\left\{\varnothing,\left\{1\right\},\left\{1,2\right\}\right\}`)
check(String.raw`T=\{\varnothing,X\}`, String.raw`\left\{2\right\}`, String.raw`T=\{\varnothing,X,\left\{2\right\}\}`)
check(String.raw`\left(X,\left\{\varnothing\right\}\right)`, 'X', String.raw`\left(X,\left\{\varnothing,X\right\}\right)`)
check(String.raw`(X,\{\{1\}\})`, String.raw`\varnothing`, String.raw`(X,\{\{1\},\varnothing\})`)
check(String.raw`T=\left\{\right\}`, 'X', String.raw`T=\left\{X\right\}`)
// 条件で書いた族・並びでない行には足せない
check(String.raw`T=\left\{U\subseteq X\mid1\in U\right\}`, 'X', null)
check(String.raw`T=\mathcal{P}\left(X\right)`, 'X', null)
// 中の集合が条件でも、並びなら足せる
check(String.raw`T=\left\{\left\{x\in X\mid x>1\right\}\right\}`, 'X', String.raw`T=\left\{\left\{x\in X\mid x>1\right\},X\right\}`)

if (failures.length > 0) {
  console.error(failures.join('\n'))
  process.exit(1)
}
console.log('putMember: ok')
