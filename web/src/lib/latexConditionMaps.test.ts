// 条件で決める写像（文書 36 の RG5。計算エンジンの core/src/implicit_maps.rs）の行の変換・名前・サンプルのテスト。実行:
//   node --experimental-strip-types src/lib/latexConditionMaps.test.ts
import { latexToText } from './latex.ts'
import { conditionMapName, statementName } from './params.ts'
import { sampleRowText } from './sampleChecks.ts'
import { SAMPLES } from './samples/views/conditionMaps.ts'

const R = String.raw

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

/** 空白の有無を見ない */
const text = (latex: string) => latexToText(latex).replace(/\s+/g, '')

for (const [latex, want] of [
  [R`y=g(x):\Leftrightarrow y^3+y=x`, 'y=g(x):⇔y^(3)+y=x'],
  [R`g(x)=y:\Leftrightarrow y^3+y=x`, 'g(x)=y:⇔y^(3)+y=x'],
  [R`y=g\left(x\right):\iff y^3+y=x`, 'y=g(x):⇔y^(3)+y=x'],
  [R`y=g(x)\overset{\mathrm{def}}{\iff}y^3+y=x`, 'y=g(x):⇔y^(3)+y=x'],
  [R`m=\mu(S):\Leftrightarrow\forall x\in S,\ x\le m`, 'm=mu(S):⇔@forall(x∈S)x<=m'],
  [R`y=\operatorname{nsd}(x):\Leftrightarrow y^3+y=x`, 'y={nsd}(x):⇔y^(3)+y=x'],
  [R`d=g(a,b):\Leftrightarrow d\mid a\land d\mid b`, 'd=g(a,b):⇔d∣a∧d∣b'],
  [R`g(x):=\exists!y\in\mathbb R,\ y^3+y=x`, 'g(x):=@unique(y)y^(3)+y=x'],
  // 範囲は「かつ」に
  [R`x\ge0,\ y=h(x):\Leftrightarrow y^2=x\land y\ge0`, 'y=h(x):⇔(y^(2)=x∧y>=0)∧(x>=0)'],
  [R`y=h(x):\Leftrightarrow y^2=x\land y\ge0\quad(x\ge0)`, 'y=h(x):⇔(y^(2)=x∧y>=0)∧(x>=0)'],
  [R`n\in\mathbb N,\ y=h(n):\Leftrightarrow y^2=n\land y>0`, 'y=h(n):⇔(y^(2)=n∧y>0)∧(n∈ℕ)'],
  // 条件の中の括弧は、範囲と読まない
  [R`y=h(x):\Leftrightarrow y^2=x\land\ (y\ge0)`, 'y=h(x):⇔y^(2)=x∧(y>=0)'],
  // 真偽の定義は、今までのまま
  [R`P(x):\Leftrightarrow x>3`, 'P(x):⇔x>3'],
  [R`P(x):=\exists!y\in\mathbb R,\ y^2=x`, 'P(x):⇔@unique(y)y^(2)=x'],
  [R`R(x,y):\Leftrightarrow3\mid x-y`, 'R(x,y):⇔3∣x-y'],
  [R`P(f):\Leftrightarrow\forall x\in\mathbb R,\ f(-x)=f(x)`, 'P(f):⇔@forall(x)f(-x)=f(x)'],
  [R`P:\Leftrightarrow1=1`, 'P:⇔1=1'],
] as const) check(text(latex), want, latex)

for (const [source, want] of [
  ['y=g(x):⇔y^(3)+y=x', 'g'],
  ['g_1(x)=y:⇔y^(3)+y=x', 'g1'],
  ['y={nsd} (x):⇔y=x', 'nsd'],
  ['g(x):=@unique(y) y=x', 'g'],
  ['P(x):⇔x>3', null],
  ['P(x)⇔x=3', null],
  ['y=g(x)', null],
  ['x=y⇔y=x', null],
] as const) {
  check(conditionMapName(source), want, source)
  if (want) check(statementName(source), want, source)
}

// サンプル: どれも条件の行があり、変換できる。式は 3 行以上
for (const [title, list] of Object.entries(SAMPLES)) {
  for (const s of list) {
    const rows = s.items.map((i) => sampleRowText(i))
    check(rows.some((r) => conditionMapName(r) !== null), true, `${title}/${s.label}`)
    check(rows.length >= 3, true, s.label)
  }
}

console.log('latexConditionMaps: ok')
