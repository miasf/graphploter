import { fieldLook, firstView, hiddenChoice, hiddenPatch, solvedFor, viewGroup, type ViewRow } from './viewChoices.ts'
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
check('4 次元の等式', ids({ hidden: ['w'], implicit: true, relation: true }), ['slice', 'stack', 'both', 'layers', 'fieldshells', 'fieldcut', 'fieldgrains', 'field'])
for (const [look, id] of [['shells', 'fieldshells'], ['cut', 'fieldcut'], ['grains', 'fieldgrains'], ['fog', 'field']] as const)
  check(`4 次元の等式の F の値: ${look}`, [viewGroup(row({ hidden: ['w'], implicit: true, relation: true, look, style: { ...DEFAULT_HIDDEN, mode: 'field' } }))?.value, hiddenPatch(id).mode, fieldLook(id)], [id, 'field', look])
check('2D の 4 次元の等式', ids({ hidden: ['w'], flat: true, implicit: true, relation: true }), ['slice', 'stack', 'field'])
check('4 次元の不等式', ids({ hidden: ['w'], region: true, relation: true }), ['slice', 'stack', 'both', 'layers', 'fog'])
check('w = f(x, y, z)', ids({ hidden: ['w'], solved: true, implicit: true, relation: true }), ['slice', 'stack', 'both', 'layers', 'shells', 'cut', 'grains', 'planes', 'volume'])
check('2D', ids({ hidden: ['w'], flat: true, relation: true }), ['slice', 'stack'])
check('解いた形', ['w=xy+z', 'x+y = w', 'w_2=x', 'w^2=x', 'x=w=y', 'wx=1'].map((l) => solvedFor(l, ['w', 'w2'])), [true, true, true, false, false, false])

check('2D の w = f は、値の見せ方が 1 つ', [ids({ hidden: ['w'], flat: true, solved: true, relation: true }), viewGroup(row({ hidden: ['w'], flat: true, solved: true, style: { ...DEFAULT_HIDDEN, mode: 'volume' } }))?.value], [['slice', 'stack', 'planes'], 'planes'])
// 打った w = f(x, y, z) は、色で値が読める見せ方で始まる
const first = firstView('w=', 'w=x', ['w', 'w2'], undefined)
check('w = f を打った', [first?.hidden?.mode, first?.look], ['volume', 'shells'])
check('続きを打っても変えない', firstView('w=x', 'w=xy', ['w'], first?.hidden), undefined)
check('等式に打ち替えたら外す', firstView('w=x', 'w^2=x', ['w'], first?.hidden), { hidden: undefined, look: undefined })
check('自分で選んだ見せ方は変えない', [firstView('w=', 'w=x', ['w'], DEFAULT_HIDDEN), firstView('w=x', 'w^2=x', ['w'], { ...DEFAULT_HIDDEN, mode: 'stack' })], [undefined, undefined])
check('値だけ・関数の名前だけの行は変えない', ['w=3', 'w=\\frac{1}{2}', 'z=x', 'w^2+x^2=1'].map((l) => firstView('', l, ['w'], undefined)), [undefined, undefined, undefined, undefined])
// 選ぶ → 設定 → 選んだものに戻る
for (const id of ['slice', 'stack', 'both', 'layers', 'planes', 'volume', 'fog']) check(`往復 ${id}`, hiddenChoice({ ...DEFAULT_HIDDEN, shell: true, ...hiddenPatch(id) }), id)

// ほかの種類
check('3 次元の等式', ids({ implicit: true }), ['slice', 'fieldshells', 'fieldcut', 'fieldgrains', 'field'])
{
  const surface = { height: false, heightOn: false, curvature: true, curvatureOn: 'mean' as const }
  const names = ['slice', 'fieldshells', 'fieldcut', 'fieldgrains', 'field', 'gauss', 'mean']
  check('曲率を塗れる等式', [ids({ implicit: true, surface }), viewGroup(row({ implicit: true, surface }))?.value], [names, 'mean'])
  check('F の値を見せていれば、曲率より先', viewGroup(row({ implicit: true, surface, style: { ...DEFAULT_HIDDEN, mode: 'field' } }))?.value, 'fieldshells')
}
check('3 変数の関数', [ids({ scalar: true, look: 'fog' }), viewGroup(row({ scalar: true }))?.value], [['shells', 'cut', 'grains', 'slices', 'fog'], 'shells'])
check('値の格子の描き方', (['cut', 'grains', 'fog'] as const).map((look) => [viewGroup(row({ implicit: true, look, style: { ...DEFAULT_HIDDEN, mode: 'field' } }))?.value, hiddenChoice({ ...DEFAULT_HIDDEN, ...hiddenPatch(look === 'fog' ? 'volume' : look) }, look)]), [['fieldcut', 'cut'], ['fieldgrains', 'grains'], ['field', 'volume']])
check('領域', ids({ region: true }), ['slice', 'fog'])
check('ベクトル場', viewGroup(row({ field: 'lic', flat: true }))?.value, 'lic')
// LIC は 2D 表示だけ。3D では押せない形にして、並びは同じ（矢印へは戻せる）
check('ベクトル場の 3D', viewGroup(row({ field: 'lic' }))!.choices.map((v) => [v.id, !!v.off]), [['arrows', false], ['lic', true], ['both', true]])
check('ベクトル場の 2D', viewGroup(row({ field: 'lic', flat: true }))!.choices.some((v) => v.off), false)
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
