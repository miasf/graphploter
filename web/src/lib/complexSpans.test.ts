// 複素数の媒介変数の図の行と範囲の行（complexSpans.ts・declarations.ts）のテスト。実行: npm test
import { hasLetter, imageRows, spanLetters } from './complexSpans.ts'
import { resolveDeclarations, type DeclarationRow } from './declarations.ts'
import { latexToText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (got instanceof Map && want instanceof Map) [got, want] = [[...got], [...want]]
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const r = String.raw

check('文字', [hasLetter('abs( tau )<=2', 'tau'), hasLetter('abs( tau )<=2', 't'), hasLetter('sqrt(3)<=2', 't'), hasLetter('t a u', 't')], [true, false, false, false])
check('番号', [hasLetter('abs(u_1)<=2', 'u_1'), hasLetter('abs(u_1)<=2', 'u'), hasLetter('abs(u_12)<=2', 'u_1'), hasLetter('{zeta}^(2)', '{zeta}')], [true, false, false, true])

/** LaTeX の行（# で始まるのはメモ）→ 行ごとの、渡す範囲と、範囲の行の説明 */
const read = (...rows: string[]) => {
  const list: DeclarationRow[] = rows.map((t, id) => (t.startsWith('#') ? { id, text: null, note: t.slice(1) } : { id, text: latexToText(t) }))
  const { lines, images, domains } = resolveDeclarations(list)
  return {
    within: rows.map((_, id) => (lines.get(id) ?? []).filter((l) => l.startsWith('@within')).map((l) => l.replace(/\s/g, ''))),
    images: [...images],
    domains: [...domains],
  }
}
const S = r`\sigma\in\mathbb C`
const Q = r`Q\left(\sigma\right)=\left(\sigma,\sigma^2\right)`
check('円板', read(S, r`\left|\sigma\right|\le2`, Q), { within: [[], [], ['@within(sigma)abs(sigma)<=2']], images: [2], domains: [[1, 'σ の範囲（Q の図に掛けています）']] })
check('環と帯の行を 2 つ', read(S, Q, r`1\le\lvert\sigma\rvert\le2`, r`0\le\operatorname{Im}\sigma\le\pi`).within[1], ['@within(sigma)1<=abs(sigma)<=2', '@within(sigma)0<=Imsigma<=pi'])
check('円周', read(S, Q, r`|\sigma|=1`).domains.length, 1)
check('除く点', read(S, Q, r`\sigma\ne0`).within[1], ['@within(sigma)sigma≠0'])
check('方程式は範囲でない', read(S, Q, r`\sigma^2=1`).domains, [])
check('使う図が無ければ、領域の図のまま', read(S, r`|\sigma|\le2`, r`f(\sigma)=\sigma^2`), { within: [[], [], []], images: [], domains: [] })
check('組だけの行', read(S, r`|\sigma|\le2`, r`(\sigma,\sigma^2)`), { within: [[], [], ['@within(sigma)abs(sigma)<=2']], images: [2], domains: [[1, 'σ の範囲（組 の図に掛けています）']] })
check('実数の宣言は関わらない', read(r`t\in\mathbb R`, r`|t|\le2`, r`P(t)=(t,t^2)`), { within: [[], [], []], images: [], domains: [] })
check('組を通して使う', read(S, r`|\sigma|\le2`, r`G(\sigma)=\operatorname{Re}(e^{ia}F(\sigma))`, r`F(\sigma)=(\sigma,\sigma^2,1)`).images.sort(), [2, 3])
check('文字ごと', read(r`(z,w)\in\mathbb C^2`, r`|z|\le1`, r`|w|\le2`, r`P(z,w)=(z,w,zw)`).within[3], ['@within(z)abs(z)<=1', '@within(w)abs(w)<=2'])
check('まとまりごと', read(S, r`|\sigma|\le1`, Q, '#b', r`|\sigma|\le3`, r`P(\sigma)=(\sigma,\sigma^3)`).within, [[], [], ['@within(sigma)abs(sigma)<=1'], [], [], ['@within(sigma)abs(sigma)<=3']])
check('点を除いた宣言', read(r`\sigma\in\mathbb C\setminus\{0\}`, r`|\sigma|\le2`, r`Q(\sigma)=(\sigma,1/\sigma)`, 'y=x'), { within: [[], [], ['@within(sigma)abs(sigma)<=2'], []], images: [2], domains: [[1, 'σ の範囲（Q の図に掛けています）']] })
check('点を除いた宣言の行も渡す', resolveDeclarations([{ id: 5, text: 'sigma ∈ℂ∖⦃0⦄' }, { id: 6, text: 'Q( sigma )=( sigma ,1/ sigma )' }, { id: 7, text: 'zw=1' }]).lines, new Map([[6, ['sigma ∈ℂ∖⦃0⦄']]]))
// 文字を替えても、直に打った τ・ζ でも同じ
for (const n of [r`\tau`, 'τ', r`\zeta`, 'ζ', r`\lambda`, 't', 'u_1', 'u_{1}'])
  check(`文字 ${n}`, read(`${n}\\in\\mathbb C`, `|${n}|\\le2`, `Q(${n})=(${n},${n}^2)`).domains.length, 1)
check('τ と \\tau', latexToText('Q(τ)=(τ,τ^2)'), latexToText(r`Q(\tau)=(\tau,\tau^2)`))
check('ζ と \\zeta', latexToText('Q(ζ)=(ζ,ζ^2)'), latexToText(r`Q(\zeta)=(\zeta,\zeta^2)`))

check('範囲の行の形', [spanLetters('zw<=1', ['z', 'w']), spanLetters('z=1', ['z']), spanLetters('z ∈ℂ', ['z'])], [['z', 'w'], [], []])
check('集合・宣言は図の行でない', [...imageRows(['z∈ℂ', '⦃(z,z)∣z∈ℂ⦄', 'z^(2)=1'], () => ['z'])], [])

if (failures > 0) {
  console.log(`complexSpans: ${failures} 個の失敗`)
  throw new Error('complexSpans')
}
console.log('complexSpans: ok')
