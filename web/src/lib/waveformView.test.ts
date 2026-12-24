// 波形・決定図・格子の辺のビット（文書 32 の BA9・BA11）: 順の入れ替え・たたいて反転・キーとサンプルの式の読み方。node --experimental-strip-types で流す
import { latexToSetText, latexToText } from './latex.ts'
import { SAMPLES as EDGES } from './samples/views/edgeBits.ts'
import { SAMPLES as WAVES } from './samples/views/waveform.ts'
import { moved, sameOrder } from './views/bddOrder.ts'
import { tapPatch, toggled } from './views/tapFlip.ts'
import { READY_FEATURES, TYPED_VIEW_NAMES, VIEW_KEYS, viewDefinitionName } from './views/viewNames.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw

// 1. 変数の順
check('上へ', moved([2, 0, 1], 1, -1), [0, 2, 1])
check('下へ', moved([2, 0, 1], 1, 1), [2, 1, 0])
check('端', [moved([2, 0, 1], 0, -1), moved([2, 0, 1], 2, 1)], [[2, 0, 1], [2, 0, 1]])
check('同じ順か', [sameOrder([0, 1], [0, 1]), sameOrder([0, 1], [1, 0]), sameOrder([0], [0, 1])], [true, false, false])

// 2. たたいて反転: 並びに出し入れ。~ の無い鍵は、今までどおり番号
check('足す', toggled(undefined, 4), '4')
check('後ろに足す', toggled('4', 12), '4 12')
check('外す', toggled('4 12', 4), '12')
check('空になれば既定', toggled('12', 12), undefined)
check('1 と 12 を取り違えない', toggled('12', 1), '12 1')
check('数で保存されていても', toggled(5, 5), undefined)
check('書き込む値', tapPatch([['ebflipe~', 3]], { ebflipe: '1' }), { ebflipe: '1 3' })
check('ふつうの鍵', tapPatch([['wpick', 3]], { wpick: 1 }), { wpick: 3 })

// 3. キーと、打った字
check('キーを出す', [READY_FEATURES.includes('waveform'), READY_FEATURES.includes('edge_bits')], [true, true])
check('打った字は 4 文字から', [TYPED_VIEW_NAMES.includes('entropy'), TYPED_VIEW_NAMES.includes('bdd')], [true, false])
const keys = VIEW_KEYS.filter((k) => k.feature === 'waveform' || k.feature === 'edge_bits').flatMap((k) => [k, ...(k.variants ?? [])])
check('キーの数', keys.length >= 8, true)
for (const k of keys) {
  for (const read of [latexToSetText, latexToText]) {
    try {
      read(k.insert.replaceAll('#?', 'f'))
    } catch (e) {
      check(`キー ${k.label}`, (e as Error).message, '読める')
    }
  }
}

// 4. 計算エンジンに届く文
check('決定図', latexToText(R`\operatorname{bdd}\left(f;x,y\right)`).replace(/\s/g, ''), '{bdd}(f;x,y)')
check('辺', latexToText(R`e\left(p,q\right)=\phi\left(p\right)\oplus\phi\left(q\right)`).replace(/\s/g, ''), 'e(p,q)=phi(p)⊕phi(q)')
check('遅れ', latexToText(R`h\left(t\right)=x\left(t\right)\land\lnot x\left(t-d\right)`).replace(/\s/g, ''), 'h(t)=x(t)∧¬x(t-d)')

check('φ の行の名前', ['\\phi\\left(i,j\\right)=ij', '\\theta\\left(t\\right)=t^2', '\\phi=1'].map((l) => viewDefinitionName(latexToText(l))), ['phi', 'theta', null])

// 5. サンプル: 題・動かすもの・スライダーの名前
const samples = [...Object.values(WAVES), ...Object.values(EDGES)].flat()
check('サンプルの数', samples.length, 5)
for (const s of samples) {
  const params = s.items.flatMap((i) => (i.param ? [i.param] : []))
  check(`${s.label.slice(0, 12)}: スライダーの名前`, params.some((p) => /^[wxyztr]$/.test(p)), false)
  for (const i of s.items) if (!i.param) latexToText(i.latex)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('waveformView.test.ts: ok')
