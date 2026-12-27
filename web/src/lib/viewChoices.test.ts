import { hiddenChoice, hiddenPatch, solvedFor, viewGroup, type ViewRow } from './viewChoices.ts'
import { DEFAULT_HIDDEN } from './types.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failed++
    console.error(`${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
  }
}
const row = (r: Partial<ViewRow>): ViewRow => ({ flat: false, hidden: [], style: DEFAULT_HIDDEN, solved: false, region: false, implicit: false, relation: false, params: 0, ...r })
const ids = (r: Partial<ViewRow>) => viewGroup(row(r))?.choices.map((c) => c.id) ?? null

// 隠れた座標を使う行: 断面・断面＋範囲・通過範囲が、いつも先頭に並ぶ
check('4 次元の等式', ids({ hidden: ['w'], implicit: true, relation: true }), ['slice', 'stack', 'both', 'layers'])
check('4 次元の不等式', ids({ hidden: ['w'], region: true, relation: true }), ['slice', 'stack', 'both', 'layers', 'fog'])
check('w = f(x, y, z)', ids({ hidden: ['w'], solved: true, implicit: true, relation: true }), ['slice', 'stack', 'both', 'layers', 'shells', 'cut', 'grains', 'planes', 'volume'])
check('2D', ids({ hidden: ['w'], flat: true, relation: true }), ['slice', 'stack'])
check('解いた形', ['w=xy+z', 'x+y = w', 'w_2=x', 'w^2=x', 'x=w=y', 'wx=1'].map((l) => solvedFor(l, ['w', 'w2'])), [true, true, true, false, false, false])

// 選ぶ → 設定 → 選んだものに戻る
for (const id of ['slice', 'stack', 'both', 'layers', 'planes', 'volume', 'fog']) check(`往復 ${id}`, hiddenChoice({ ...DEFAULT_HIDDEN, shell: true, ...hiddenPatch(id) }), id)

// ほかの種類
check('3 次元の等式', ids({ implicit: true }), ['slice', 'fieldshells', 'fieldcut', 'fieldgrains', 'field'])
check('3 変数の関数', [ids({ scalar: true, look: 'fog' }), viewGroup(row({ scalar: true }))?.value], [['shells', 'cut', 'grains', 'fog'], 'shells'])
check('値の格子の描き方', (['cut', 'grains', 'fog'] as const).map((look) => [viewGroup(row({ implicit: true, look, style: { ...DEFAULT_HIDDEN, mode: 'field' } }))?.value, hiddenChoice({ ...DEFAULT_HIDDEN, ...hiddenPatch(look === 'fog' ? 'volume' : look) }, look)]), [['fieldcut', 'cut'], ['fieldgrains', 'grains'], ['field', 'volume']])
check('領域', ids({ region: true }), ['slice', 'fog'])
check('ベクトル場', viewGroup(row({ field: 'lic', flat: true }))?.value, 'lic')
check('媒介変数 3 つ', ids({ params: 3, drawMode: 'sheets', section: 'w' }), ['sheets', 'edges', 'outline', 'section'])
check('媒介変数 5 つ', ids({ params: 5, drawMode: 'sheets', section: 'w' }), ['sheets', 'edges'])
check('面', viewGroup(row({ surface: { height: true, heightOn: true, curvature: true } })), { name: '面の色', value: 'height', choices: viewGroup(row({ surface: { height: true, heightOn: false, curvature: true } }))!.choices })
check('曲率', viewGroup(row({ surface: { height: true, heightOn: false, curvature: true, curvatureOn: 'mean' } }))?.value, 'mean')
// 選べるものが 1 つしかない行・2D の曲線には出さない
check('曲線', [ids({}), ids({ flat: true, implicit: true }), ids({ surface: { height: false, heightOn: false, curvature: false } }), ids({ relationView: { value: 'dots', square: false, arrows: false } })], [null, null, null, null])
// 名前は短い（式の一覧の幅に、1 段か、値の格子にもできる行だけ 2 段で並ぶ）
for (const r of [{ hidden: ['w'], solved: true, relation: true }, { hidden: ['w'], region: true, relation: true }, { complex: 'plane' as const, curve: true }, { complex: 'implicit' as const }]) {
  const n = viewGroup(row(r))!.choices.reduce((s, c) => s + [...c.label].reduce((a, ch) => a + (ch.charCodeAt(0) > 255 ? 12 : 7), 14) + 3, 0)
  check(`幅 ${n}`, n <= ('solved' in r ? 520 : 330), true)
}

if (failed) throw new Error(`${failed} 件`)
console.log('viewChoices: OK')
