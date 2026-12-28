// 対数・偏角の組の行に、ほかの行の等式を渡す（logImages.ts・declarations.ts）。計算は core/tests/view_amoebas.rs。実行: npm test -- logImages
import { latexToText } from './latex.ts'
import { resolveDeclarations } from './declarations.ts'
import { logPair, oneEquation } from './logImages.ts'

let failed = 0
function check(what: string, got: unknown, want: unknown) {
  const [g, w] = [JSON.stringify(got), JSON.stringify(want)]
  if (g === w) return
  failed++
  console.error(`✗ ${what}\n  結果 ${g}\n  正解 ${w}`)
}

const text = (latex: string) => latexToText(latex)
const pair = String.raw`(\ln\lvert z\rvert,\ln\lvert w\rvert)`
for (const l of [pair, String.raw`(\log|w|,\log|z|)`, String.raw`(\operatorname{Log}|z|,\operatorname{Log}|w|)`, String.raw`(\arg z,\arg w)`, String.raw`(\operatorname{Arg}z,\operatorname{Arg}w)`, `${pair}=(0,1)`, `${pair},z+w=1`, String.raw`(\log_{10}|z|,\log_{10}|w|)`])
  check(`組の行 ${l}`, logPair(text(l)), true)
for (const l of ['(z,w)', String.raw`(\ln z,w)`, String.raw`(z,w)\in\mathbb C^2`, String.raw`(\sin t,\cos t)`, 'z+w=1', String.raw`(\ln|z|)(\ln|w|)`])
  check(`組の行でない ${l}`, logPair(text(l)), false)
check('等式', ['z+w=1', 'f(z,w)=0', 'z<w', 'a=b=c'].map((l) => oneEquation(text(l))), [true, true, false, false])

const rows = (list: (string | { note: string })[]) => list.map((l, k) => (typeof l === 'string' ? { id: k + 1, text: text(l) } : { id: k + 1, text: null, note: l.note }))
const given = (list: (string | { note: string })[], id: number) => (resolveDeclarations(rows(list)).lines.get(id) ?? []).filter((l) => l.startsWith('@under'))
const declared = String.raw`(z,w)\in\mathbb C^2`
check('下の等式', given([declared, 'z+w=1', pair], 3), ['@under z+w=1'])
check('関数の等式', given([declared, 'f(z,w)=1+z+w', 'f(z,w)=0', pair], 4), ['@under f(z,w)=1+z+w', '@under f(z,w)=0'])
check('宣言が無ければ渡さない', given(['z+w=1', pair], 2), [])
check('組でない行には渡さない', given([declared, 'z+w=1', '(z,w^2)'], 3), [])
check('まとまりごと', given([declared, 'z+w=1', { note: '次' }, 'zw=2', pair], 5), ['@under zw=2'])
check('自分のまとまりに無ければ、宣言のまとまり', given([declared, 'z+w=1', { note: '次' }, pair], 4), ['@under z+w=1'])

if (failed > 0) {
  console.error(`${failed} 件の失敗`)
  throw new Error(`${failed} 件の失敗`)
}
console.log('logImages: OK')
