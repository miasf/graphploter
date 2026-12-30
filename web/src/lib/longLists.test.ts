// 要素の多い波括弧の並びと、文ごとの見分けの覚え（docs/perf/load.md）
import { latexToSetText, latexToText } from './latex.ts'
import { perText } from './perText.ts'

const wrong: string[] = []
const same = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) wrong.push(`${name}\n  期待 ${JSON.stringify(want)}\n  実際 ${JSON.stringify(got)}`)
}
const tight = (s: string) => s.replace(/\s+/g, '')

// 4096 個までは書き並べ、それより多い並びは … のまま渡す（前は「4096 個までです」と断っていた）
same('短い並び', tight(latexToText(String.raw`V=\{1,\dots,5\}`)), 'V=⦃1,2,3,4,5⦄')
same('4096 個', tight(latexToText(String.raw`V=\{1,\dots,4096\}`)).split(',').length, 4096)
same('4097 個', tight(latexToText(String.raw`V=\{1,\dots,4097\}`)), 'V=⦃1,…,4097⦄')
same('差が 2', tight(latexToText(String.raw`V=\{1,3,\dots,20001\}`)), 'V=⦃1,3,…,20001⦄')
for (const read of [latexToText, latexToSetText]) {
  same('内包的表記の範囲', tight(read(String.raw`\{(\cos k,\sin k)\mid k\in\{1,\dots,10000\}\}`)).includes('⦃1,…,10000⦄'), true)
}
// 終わりに届かない並びは、多くても誤り
let error = ''
try {
  latexToText(String.raw`V=\{1,3,\dots,20000\}`)
} catch (e) {
  error = String(e)
}
same('届かない', error.includes('届きません'), true)

// 答えが undefined・null・空でも、文ごとに 1 度しか計算しない
let calls = 0
const seen = perText((t) => {
  calls++
  return t === 'a' ? undefined : t === 'b' ? null : ''
})
same('値', ['a', 'b', 'c', 'a', 'b', 'c'].map((t) => String(seen(t))), ['undefined', 'null', '', 'undefined', 'null', ''])
same('回数', calls, 3)

if (wrong.length > 0) throw new Error(`${wrong.length} 件違う:\n${wrong.join('\n')}`)
console.log('longLists.test: 全部通過')
