// 色・枠などの飾りを取り除く（latexDecor.ts）と、入力欄のメニューの式（fieldMenu.ts）のテスト。実行: npm test
import { congruenceModulus, isDecorated, plainLatex, bracedModulus } from './latexDecor.ts'
import { latexToText } from './latex.ts'
import { INSERTS, MATRICES } from './fieldMenu.ts'

let failures = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.error(`NG  ${what}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const R = String.raw
for (const [from, to] of [
  [R`\textcolor{#d7170b}{x^2}+1`, 'x^2+1'],
  [R`y=\colorbox{#fbbbb6}{$x^2$}+1`, 'y=x^2+1'],
  [R`y=\colorbox{#fbbbb6}{x}+1`, 'y=x+1'],
  [R`2\fcolorbox{red}{yellow}{$x+1$}`, R`2\boxed{x+1}`],
  [R`\bbox[5px, border: 1px solid red]{a+b}`, R`\boxed{a+b}`],
  [R`\bbox[yellow]{a+b}`, 'a+b'],
  [R`2\boxed{x+1}`, R`2\boxed{x+1}`],
  [R`\color{red}x+\color[rgb]{1,0,0}{y}`, 'x+{y}'],
  [R`\textcolor{red}{\colorbox{blue}{$\boxed{x}$}}`, R`\boxed{x}`],
  [R`\textcolor{red}{\pi}r`, R`\pi r`],
  [R`\textcolor{red}{x+1}^2`, '{x+1}^2'],
  [R`\textcolor{red}{x}^2`, 'x^2'],
  [R`\Large x`, 'x'],
  // 飾りでないもの・閉じていないものは、そのまま
  [R`\left\{x\right\}`, R`\left\{x\right\}`],
  [R`\textcolor{red}{x`, R`\textcolor{red}{x`],
  [R`\smallsetminus`, R`\smallsetminus`],
]) check(from, plainLatex(from), to)
check('飾りの有無', [R`\colorbox{red}{x}`, R`\boxed{x}`, R`\largetriangleup`].map(isDecorated), [true, false, false])

// 計算エンジンへは、飾りの無い式と同じ文で届く
for (const [dressed, bare] of [
  [R`y=\colorbox{#fbbbb6}{$x^2$}+1`, 'y=x^2+1'],
  [R`\textcolor{red}{y}=\sin x`, R`y=\sin x`],
  [R`y=2\fbox{$x+1$}`, 'y=2(x+1)'],
  [R`y=\bbox[red]{\frac{\color{blue}x}{2}}`, R`y=\frac{x}{2}`],
  [R`\int_0^{\textcolor{red}{1}}x\,dx`, R`\int_0^1x\,dx`],
]) check(dressed, latexToText(dressed), latexToText(bare))

// 波括弧の無い法: MathLive は \pmod n を \pmodn と書き出す
for (const [written, braced] of [
  [R`a\equiv b\pmod n`, R`a\equiv b\pmod{n}`],
  [R`a\equiv b\pmodn`, R`a\equiv b\pmod{n}`],
  [R`x\equiv 2\pmod 7`, R`x\equiv 2\pmod{7}`],
  [R`x\equiv 2\pmod{12}`, R`x\equiv 2\pmod{12}`],
  [R`x\equiv 2\pmod 12`, R`x\equiv 2\pmod 12`],
]) check(written, bracedModulus(written), braced)
check('つながった法も読める', latexToText(R`a\equiv b\pmodn`), latexToText(R`a\equiv b\pmod{n}`))

// ≡ と \bmod・\mod の組は合同式、= と \bmod は余り
for (const [written, read] of [
  [R`a\equiv b\bmod 6`, R`a\equiv b\pmod{6}`],
  [R`7\equiv1\mod{n+1}`, R`7\equiv1\pmod{{n+1}}`],
  [R`\{n\in\mathbb Z\mid n\equiv1\bmod3\}`, R`\{n\in\mathbb Z\mid n\equiv1\pmod{3}\}`],
  [R`\mathbb Z/\left(a\equiv b\bmod 2m\right)`, R`\mathbb Z/\left(a\equiv b\pmod{2m}\right)`],
  [R`x\equiv2\bmod5,\ x\equiv3\bmod7`, R`x\equiv2\pmod{5},\ x\equiv3\pmod{7}`],
  [R`7=1\bmod6`, R`7=1\bmod6`],
  [R`10\bmod3\equiv1`, R`10\bmod3\equiv1`],
  [R`a\equiv(b\bmod3)\pmod5`, R`a\equiv(b\bmod3)\pmod5`],
  [R`p\equiv q\land r`, R`p\equiv q\land r`],
]) check(written, congruenceModulus(written), read)
check('合同の \\bmod', latexToText(R`a\equiv b\bmod6`), latexToText(R`a\equiv b\pmod6`))

// メニューの「入れる」の式は、空欄を埋めれば全部読める
for (const { ja, latex, fill } of [...INSERTS, ...MATRICES]) {
  let k = 0
  const text = latex.replace(/\\placeholder\{\}|#\?/g, () => fill?.[k++] ?? '1')
  try { if (!latexToText(text)) check(ja, '空', '式') } catch (e) { check(`${ja}: ${text}`, (e as Error).message, '読める') }
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('latexDecor: すべて成功')
