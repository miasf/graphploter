// 微分形式の図（文書 39 の WF5）の ⚙ の見せ方と、つかんだ矢印を行の数へ書き戻す番号
import { latexToSetText, latexToText } from './latex.ts'
import { fineness, FORM_PICTURES, formChoices, formShow } from './views/formPictures.ts'
import { hasFeature } from './views/features.ts'
import { engineNumbers, rewriteNumber } from './views/rewrite.ts'
import type { SceneData } from './views/scene.ts'

const R = String.raw
let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failed++
  console.error(`✗ ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

const scene = (names: string, feature = 'forms') => ({ feature, knobs: [{ key: 'formpics', name: names, value: 0, slider: null }] }) as unknown as SceneData
const row = (names: string, view?: Record<string, string>) => ({ scene: scene(names), view })

check('選べる見せ方', formChoices(row('arrows,lines')), ['arrows', 'lines'])
check('始めは今までの図', formShow(row('arrows,lines')), 'arrows')
check('選んだ図', formShow(row('arrows,lines', { formpic: 'lines' })), 'lines')
check('ほかの種類の行の名前は使わない', formShow(row('value,area', { formpic: 'lines' })), 'value')
check('ほかの機能の行', formChoices({ scene: scene('arrows,lines', 'act') }), [])
check('絵の無い行', formChoices({ scene: null as unknown as undefined }), [])
check('名前は全部ある', 'arrows,lines,value,area,pull,edge,cards,chain,rings,none'.split(',').filter((n) => !FORM_PICTURES[n]), [])
check('細かさのある図', ['lines', 'rings', 'pull', 'edge', 'area', 'none'].map((s) => fineness(s)?.start), [11, 9, 8, 4, undefined, undefined])
check('⚙ を出す行', hasFeature({ latex: R`\omega=x\,dy`, kind: '', scene: scene('arrows,lines') } as Parameters<typeof hasFeature>[0], 'forms'), true)

// core/tests/form_pictures.rs と同じ番号: 点の 2 つ、矢印の 2 つ
for (const latex of [R`\omega_{\left(1,2\right)}\left(\left(3,-1\right)\right)`, R`\omega_{(1,2)}((3,-1))`]) {
  for (const f of [latexToText, latexToSetText]) check('数の並び', engineNumbers(f(latex)), [1, 2, 3, 1])
  check('矢先を動かす', rewriteNumber(latex, 3, 2.5), latex.replace('-1', '2.5'))
  check('点を動かす', rewriteNumber(latex, 0, -4), latex.replace('1,2', '-4,2'))
}
const pair = R`\beta\left(\left(2,0\right),\left(1,1\right)\right)`
check('2 本目の縦', rewriteNumber(pair, 3, -3), R`\beta\left(\left(2,0\right),\left(1,-3\right)\right)`)

if (failed) throw new Error(`${failed} 個の食い違い`)
console.log('formPictures: OK')
