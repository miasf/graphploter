// 0・1 の状態の動きの行（文書 32 の BA8）の LaTeX が、計算エンジンの文（core/tests/bool_transitions.rs の式）になる。
// 保存した行（latexToText）と、新しく打った行（latexToSetText）の両方。キーボードで入る式も。実行: npm test
import { latexToSetText, latexToText } from './latex.ts'
import { sequenceDefinitionName, systemNames } from './params.ts'
import { VIEW_KEYS } from './views/viewNames.ts'

let failures = 0
const fail = (text: string) => {
  failures++
  console.log(`NG  ${text}`)
}
const clean = (f: (s: string) => string, latex: string) => {
  try {
    return f(latex).replace(/\s+/g, '')
  } catch (e) {
    return `誤り: ${e instanceof Error ? e.message : String(e)}`
  }
}
const raw = String.raw
const rows: [string, string][] = [
  [raw`\operatorname{transitions}\left(G\right)`, '{transitions}(G)'],
  [raw`\operatorname{transitions}\left(x,y\right)`, '{transitions}(x,y)'],
  [raw`\operatorname{transitions}\left(\left(x,y\right)\mapsto\left(x\oplus y,x\right)\right)`, '{transitions}((x,y)↦(x⊕y,x))'],
  [raw`\left(x,y\right)\mapsto\left(x\oplus y,x\right)`, '{mapping}((x,y),(x⊕y,x))'],
  [raw`\left(a,b,c\right)\mapsto\left(\lnot c,a,b\right)`, '{mapping}((a,b,c),(¬c,a,b))'],
  [raw`x_{n+1}=x_n\oplus y_n,\ y_{n+1}=x_n`, 'x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n)'],
  [raw`\begin{cases}x_{n+1}=x_n\oplus y_n\\y_{n+1}=x_n\end{cases}`, 'x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n)'],
  [raw`\left(x_{n+1},y_{n+1}\right)=\left(x_n\oplus y_n,x_n\right)`, '(x_(n+1),y_(n+1))=(x_(n)⊕y_(n),x_(n))'],
  [raw`Q'=T\oplus Q`, "Q'=T⊕Q"],
  [raw`Q^{+}=T\oplus Q`, 'Q^(+)=T⊕Q'],
  [raw`Q_{t+1}=\left(J_t\land\lnot Q_t\right)\lor\left(\lnot K_t\land Q_t\right)`, 'Q_(t+1)=(J_(t)∧¬Q_(t))∨(¬K_(t)∧Q_(t))'],
]
for (const [latex, want] of rows) {
  for (const f of [latexToText, latexToSetText]) {
    const got = clean(f, latex)
    if (got !== want) fail(`${latex}\n    結果: ${got}\n    期待: ${want}`)
  }
}

// キーと長押しで入る式は、どれも変換できる
const keys = VIEW_KEYS.filter((k) => k.feature === 'transitions').flatMap((k) => [k.insert, ...(k.variants ?? []).map((v) => v.insert)])
if (keys.length < 5) fail(`状態のキーが ${keys.length} 個しか無い`)
for (const k of keys) {
  const got = clean(latexToSetText, k.replace(/#[?@0]/g, 'G'))
  if (got.startsWith('誤り')) fail(`キー ${k}: ${got}`)
}

// 1 行に並べた漸化式の名前の全部
const same = (source: string, want: string[]) => {
  const got = systemNames(source)
  if (JSON.stringify(got) !== JSON.stringify(want)) fail(`${source} の名前 ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
}
same('x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n),x_0=1', ['x', 'y'])
same('(x_(n+1),y_(n+1))=(x_(n)⊕y_(n),x_(n))', ['x', 'y'])
same('{alpha}_(n+1)={beta}_(n), {beta}_(n+1)={alpha}_(n)∧{beta}_(n)', ['alpha', 'beta'])
same('Q_(n+1)=T_(n+1)⊕Q_(n)', [])
same('y=x^(2)', [])
if (sequenceDefinitionName('x_(n+1)=x_(n)⊕y_(n),y_(n+1)=x_(n)') !== 'x') fail('連立の行の代表の名前')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('transitions.test.ts: ok')
