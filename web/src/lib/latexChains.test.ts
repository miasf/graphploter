// 鎖の範囲の書き方（文書 39 の WF3）: LaTeX → 計算エンジンの文。計算は core/tests/form_chains.rs
import { latexToSetText, latexToText } from './latex.ts'
import { edgeNoteGhost, truthGhosts } from './kindReserve.ts'

const R = String.raw
const failures: string[] = []
const plain = (s: string) => s.replace(/\s+/g, '')
const read = (latex: string, f: (s: string) => string) => {
  try {
    return plain(f(latex))
  } catch (e) {
    return `誤り: ${(e as Error).message}`
  }
}
const IN = (set: string, body = '{omega}', marks = '{form}') => `@intset((x,y),(x,y)∈${set};${marks})(${body})`

for (const [latex, want] of [
  // 和・差・倍・逆向き
  [R`\int_{C_1+C_2}\omega`, IN('C_1+C_2')],
  [R`\int_{C_1-C_2}\omega`, IN('C_1-C_2')],
  [R`\int_{-C_1-2C_2}\omega`, IN('-C_1-2C_2')],
  [R`\int_{2C}\omega`, IN('2C')],
  [R`\int_{aC}\omega`, IN('aC')],
  [R`\int_{\frac12\left(C_1+C_2\right)}\omega`, IN('((1)/(2))(C_1+C_2)')],
  [R`\int_{\gamma_1+\gamma_2}\omega`, IN('{gamma}_1+{gamma}_2')],
  [R`\int_{C+E}x\,dy`, IN('C+E', 'x', '{d_y}')],
  [R`\int_{2\partial D}\omega`, IN('2∂D')],
  // 境界と、写像の像
  [R`\int_{\partial(S-T)}\omega`, IN('∂(S-T)')],
  [R`\int_{\varphi([0,1]^2)}\omega`, IN('phi([0,1]^(2))')],
  [R`\int_{\partial\varphi\left(\left[0,1\right]^2\right)}\omega`, IN('∂phi([0,1]^(2))')],
  [R`\int_{F(D)}\omega`, IN('F(D)')],
  [R`\int_{\partial\left[0,1\right]^4}\omega=\int_{\left[0,1\right]^4}d\omega`, `${IN('∂([0,1]^(4))')}=@intset([0,1]^(4);{form})(d{omega})`],
  [R`\int_{\partial([0,\infty)\times[0,1])}\omega`, IN('∂([0,∞)×[0,1])')],
  // 今までの読み（変わらない）
  [R`\int_{-C}\omega`, IN('C', '{omega}', '{form},{rev}')],
  [R`\int_C\omega`, IN('C')],
  [R`\int_{\partial D}\omega`, IN('∂(D)')],
  [R`\iint_{x+y\le1,x\ge0,y\ge0}x\,dx\,dy`, '@intset((x,y),x+y<=1,x>=0,y>=0;{d_x},{d_y})(x)'],
  [R`\oint_{x^2+y^2=1}x\,dy`, '@intset((x,y),x^(2)+y^(2)=1;{d_y})(x)'],
  [R`\int_{C_1\cup C_2}\omega`, '@lebint(C_1∪C_2;{dx};{auto})({omega})'],
  [R`\partial\left(S-T\right)=0`, '∂(S-T)=0'],
]) {
  for (const f of [latexToText, latexToSetText]) {
    const got = read(latex, f)
    if (got !== want) failures.push(`${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}

// スライダーで値の桁・理由の文が変わっても、説明と注の高さが同じ写し
const same = (what: string, a: unknown, b: unknown) => {
  if (a === undefined || JSON.stringify(a) !== JSON.stringify(b)) failures.push(`${what}\n    ${JSON.stringify(a)}\n    ${JSON.stringify(b)}`)
}
same('説明の写し', truthGhosts('成り立つ（真）。左 = 3π、右 = 3π（左右を別々に計算）（a = 1 のとき） · 5 ms', ['a']), truthGhosts('成り立たない（偽）。左 = 2.31π、右 = 0（差 7.257）（a = 1.3 のとき） · 5 ms', ['a']))
same('寄与の写し', edgeNoteGhost('縁の片ごとの寄与: r = 2 → 4π、r = 1 → −π（合計 3π）')?.length, edgeNoteGhost('縁の片ごとの寄与: r = 2 → 4π、r = 1 → −1.69π（合計 2.31π）')?.length)
if (truthGhosts('成り立つ（真）。左 = 3π、右 = 3π · 5 ms', []) !== undefined) failures.push('スライダーを使わない行に写しがある')

if (failures.length > 0) throw new Error(`${failures.length} 件失敗\n${failures.join('\n')}`)
console.log('ok latexChains')
