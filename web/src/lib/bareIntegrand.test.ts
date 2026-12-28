import { withIntegrandArguments } from './bareIntegrand.ts'

let failed = 0
function equal(rows: string[], latex: string, want: string) {
  const got = withIntegrandArguments(latex, rows)
  if (got !== want) {
    failed++
    console.error(`NG ${latex}\n  期待 ${want}\n  実際 ${got}`)
  }
}
const r = String.raw
const rows = ['f(x)=x^2', 'g(x)=x', 'h(x,y)=xy']
equal(rows, r`\int_0^1 f\,dx`, r`\int_0^1 f(x)\,dx`)
equal(rows, r`\int_0^1 fg\,dx`, r`\int_0^1 f(x)g(x)\,dx`)
equal(rows, r`\int_0^1 f^2+f'\,dx`, r`\int_0^1 f(x)^2+f'(x)\,dx`)
equal(rows, r`\int_0^1 f\,dt`, r`\int_0^1 f(t)\,dt`)
equal(rows, r`\iint_D h\,dA`, r`\iint_D h(x,y)\,dA`)
equal(rows, r`\int_0^1\int_0^2 h\,dx\,dy`, r`\int_0^1\int_0^2 h(x,y)\,dx\,dy`)
// もう引数のあるもの・決めていない文字・積分の無い式・合わない個数は、そのまま
for (const s of [r`\int_0^1 f(x)\,dx`, r`\int_0^1 f\left(x\right)\,dx`, r`\int_0^1 k\,dx`, 'f+g', r`\int_0^1 h\,dx`, r`\int_0^1 \frac{1}{x}\,dx`]) equal(rows, s, s)
equal(rows, r`\int_{f}^{g} x\,dx`, r`\int_{f}^{g} x\,dx`)
if (failed > 0) throw new Error(`${failed} 件失敗`)
console.log('bareIntegrand: ok')
