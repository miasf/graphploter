// 文字の種類（実数・複素数・整数…）を決めた行が、値だけの行・主張の行へ届くこと。
// 画面が行ごとに渡すもの（sentRows.ts）が、計算エンジンのテスト（core/tests/letter_kinds.rs）の読む表 letter_kinds.txt と同じかも見る
// @ts-ignore node の型を入れていない
import { readFileSync, writeFileSync } from 'node:fs'
import { sentRows } from './sentRows.ts'

const at = (name: string) => new URL(`../../../core/tests/data/${name}`, import.meta.url)
const rows = readFileSync(at('letter_kinds.tsv'), 'utf8').split(/\r?\n/).filter((l: string) => l && !l.startsWith('#')).map((l: string) => l.split('\t')[2].split(';;').map((r) => r.trim()))
const flat = (s: string) => s.replace(/\s+/g, ' ').trim()
const texts = rows.map((latexes: string[]) => {
  const { rows, sliders } = sentRows(latexes)
  const r = rows[rows.length - 1]
  return `${r.line ? 'line' : ''}\t${[...sliders.map(([n, v]) => `$${n}=${v}`), ...r.given, r.text ?? ''].map(flat).join(' ; ')}`
})
// @ts-ignore 変換・渡し方を変えたときに、表を作り直す: WRITE=1 node --experimental-strip-types src/lib/letterKinds.test.ts
if (globalThis.process?.env?.WRITE) writeFileSync(at('letter_kinds.txt'), texts.join('\n') + '\n')

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const want = readFileSync(at('letter_kinds.txt'), 'utf8').split(/\r?\n/).filter((l: string) => l)
check('行の数', want.length, rows.length)
texts.forEach((t: string, k: number) => check(`${k + 1} 番`, t, want[k]))

const R = String.raw
/** 終わりの行に渡す行 */
const given = (...latexes: string[]) => sentRows(latexes).rows[latexes.length - 1].given.map((g) => g.replace(/\s/g, '')).join()
// 値だけの行に、複素数の記号・大きさ・累乗根の行を渡す
check('Re z=Im z', given(R`\operatorname{Re}z=\operatorname{Im}z`, R`|z|^2`), 'Rez=Imz')
check('z̄=-z', given(R`\overline z=-z`, R`|z|^2`), 'conj(z)=-z')
check('z³=1', given(R`z^3=1`, R`|z|^2`), 'z^(3)=1')
check('z=x+iy', given(R`z=x+iy`, R`|z|^2`), 'z=x+iy')
check('w を通す', given(R`|z|=1`, R`w=\frac{z-1}{z+1}`, R`|w|^2`), 'abs(z)=1,w=((z-1)/(z+1))')
check('z>0', given(R`z>0`, R`\sqrt{z^2}`), 'z>0')
// 空間の図形・別の文字・スライダーの文字の行は渡さない
check('球面', given(R`x^2+y^2+z^2=1`, R`|z|^2`), '')
check('放物面', given(R`z=x^2+y^2`, R`|z|^2`), '')
check('別の文字', given(R`\operatorname{Re}w=1`, R`|z|^2`), '')
check('下の行', sentRows([R`|z|^2`, R`\overline z=-z`]).rows[0].given.length, 0)

if (failures > 0) throw new Error(`letterKinds: ${failures} 個のテストが失敗`)
console.log(`letterKinds: ok（${rows.length} 組）`)
