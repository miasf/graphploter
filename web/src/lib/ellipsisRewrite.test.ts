// ellipsisRewrite.ts のテスト。実行: node --experimental-strip-types --no-warnings ellipsisRewrite.test.ts
import { rewriteRow } from './ellipsisRewrite.ts'

const same = (got: unknown, want: unknown, what: string) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${what}: ${JSON.stringify(got)}`)
}
const sum = '\\sum_{k=0}^{\\infty}\\frac{1}{2^{k}}'
same(rewriteRow('1+\\frac12+\\frac14+\\cdots', sum), { before: [], row: sum }, '式だけの行')
same(rewriteRow('y=x+x^2+\\cdots+x^n', '\\sum_{k=1}^{n}x^{k}'), { before: [], row: 'y=\\sum_{k=1}^{n}x^{k}' }, '右辺')
same(rewriteRow('1+2+\\cdots+n=\\frac{n\\left(n+1\\right)}{2}', '\\sum_{k=1}^{n}k'), { before: [], row: '\\sum_{k=1}^{n}k=\\frac{n\\left(n+1\\right)}{2}' }, '左辺')
same(rewriteRow('\\sqrt{2+\\sqrt{2+\\cdots}}', 'a_{n+1}=\\sqrt{2+a_{n}}\na_{0}=0\n\\lim_{n\\to\\infty}a_{n}'),
  { before: ['a_{n+1}=\\sqrt{2+a_{n}}', 'a_{0}=0'], row: '\\lim_{n\\to\\infty}a_{n}' }, '漸化式')
same(rewriteRow('1+2+\\cdots+n=1+2+\\cdots+n', sum), null, '両側に …')
same(rewriteRow('y=1+x+\\cdots, x>0', sum), null, '連立')
same(rewriteRow('y=1+2', sum), null, '… の無い行')
same(rewriteRow('y=1+x+\\cdots', ''), null, '書き直しの無い行')
console.log('ellipsisRewrite.ts: すべて成功')
