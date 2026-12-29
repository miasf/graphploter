// history.ts・historyText.ts のテスト（「元に戻す」の段）。実行: npm test -- history
import { diff, flatten, History, merge, unflatten, type Flat, type Snap } from './history.ts'
import { stepName, stepText } from './historyText.ts'
import type { SavedState } from './persist.ts'

let count = 0
function check(name: string, got: unknown, want: unknown) {
  count++
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)} → expected ${JSON.stringify(want)}`)
}
const sorted = (f: Flat) => Object.fromEntries(Object.entries(f).sort(([a], [b]) => (a < b ? -1 : 1)))
const same = (name: string, got: Flat, want: Flat) => check(name, sorted(got), sorted(want))

const row = (latex: string, more: object = {}) => ({ latex, color: '#c74440', visible: true, opacity: 1, lineWidth: 3, slider: { min: -10, max: 10, complex: false, stack: false }, ...more })
function snap(rows: [number, object][], more: object = {}, space: object = {}): Snap {
  return {
    ids: rows.map(([id]) => id),
    state: {
      version: 1, title: '題', items: rows.map(([, r]) => r), resolution: 150, implicitResolution: 80, perspective: 41, dark: false, flat: false, flatSlice: false,
      domain: { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 },
      space: { dims: 4, axes: [0, 1, 2], slice: [0, 0, 0, 0], sliceMin: -5, sliceMax: 5, ranges: [null, null, null, null], samples: 24, rotation: [0, 0, 0, 0, 0, 0], center: [0, 0, 0, 0], perspective: 40, ...space },
      cut: { enabled: false, axis: 0, pos: 0, flip: false }, groups: [], folders: [], rotOwn: true, odeT0: true, controlMode: 'A', ...more,
    } as unknown as SavedState,
  }
}
const flat = (...a: Parameters<typeof snap>) => flatten(snap(...a))
const TWO: [number, object][] = [[1, row('a=3')], [2, row('y=ax')]]
const second = (more: object): [number, object][] => [[1, row('a=3')], [2, row('y=ax', more)]]
const base = flat(TWO)

// ---- 平らな表 ⇔ 状態 ----
{
  const s = snap([[7, row('f(x)=x')], [3, row('y=2', { mapCoordRow: 0, shadow: { open: true, cut: 0.5 } })]], { integralsShown: [1], groups: [{ id: 4, name: 'G', rotation: [1], center: [0] }], folders: [{ id: 2, name: 'F', collapsed: true }] })
  const back = unflatten(flatten(s))
  check('番号', back.ids, [7, 3])
  check('写像の行・積分は、行の番号を通って元の位置に', [back.state.items[1].mapCoordRow, back.state.integralsShown], [0, [1]])
  check('札', back.state.items[1].shadow, { open: true, cut: 0.5 })
  check('グループとフォルダ', [back.state.groups, back.state.folders], [s.state.groups, s.state.folders])
  check('範囲と次元', [back.state.domain, back.state.space], [s.state.domain, s.state.space])
  same('もう一度平らにしても同じ', flatten(back), flatten(s))
}

// ---- 段になるもの・ならないもの（同じ数だけ） ----
const YES: [string, Flat][] = [
  ['断面 w', flat(TWO, {}, { slice: [0, 0, 0, 0.3] })],
  ['回転の角', flat(TWO, {}, { rotation: [0, 0, 30, 0, 0, 0] })],
  ['4 次元の遠近感', flat(TWO, {}, { perspective: 70 })],
  ['スライダーの値', flat([[1, row('a=4.5')], [2, row('y=ax')]])],
  ['色', flat(second({ color: '#123456' }))],
  ['札の切る値', flat(second({ shadow: { cut: 1 } }))],
]
for (const [name, after] of YES) {
  const h = new History(base)
  check(`${name}: 段になる`, h.commit(after), true)
  same(`${name}: 戻すと前と同じ`, h.travel('undo')!.target, base)
  same(`${name}: やり直すと後と同じ`, h.travel('redo')!.target, after)
}
const NO: [string, Flat][] = [
  ['同じ', { ...base }],
  ['グラフの名前', flat(TWO, { title: '別の題' })],
  ['マウスの操作', flat(TWO, { controlMode: 'B' })],
  ['2D の画面をずらしただけ', flat(TWO, { view2d: { cx: 1, cy: 2, height: 3 } })],
  ['札を開いただけ', flat(second({ shadow: { open: true } }))],
  ['項の表を開いただけ', flat(second({ showSequenceTable: true }))],
]
for (const [name, after] of NO) {
  const h = new History(base)
  check(`${name}: 段にならない`, [h.commit(after), h.past.length, h.travel('undo')], [false, 0, null])
}

// ---- 画面をずらした後の、色と範囲 ----
{
  const [v1, v2] = [{ view2d: { cx: 1, cy: 0, height: 3 } }, { view2d: { cx: 5, cy: 0, height: 9 } }]
  const h = new History(flat(TWO, v1))
  h.commit(flat(second({ color: '#000000' }), v2))
  check('色を戻しても、ずらした画面は動かさない', h.travel('undo')!.target['g/view2d'], JSON.stringify(v2.view2d))
  const g = new History(flat(TWO, v1))
  g.commit(flat(TWO, { domain: { xmin: -1, xmax: 1, ymin: -1, ymax: 1, zmin: -1, zmax: 1 } }))
  check('範囲を戻したら、前の画面も戻る', g.travel('undo')!.target['g/view2d'], JSON.stringify(v1.view2d))
}

// ---- 後から届いた変化・▶ で動いている値 ----
{
  const spanned = (a: string, s: string) => flat([[1, row(a)], [2, row('y=ax', { spanned: { a: s } })]])
  const h = new History(base)
  h.commit(flat([[1, row('a=4')], [2, row('y=ax')]]))
  check('触っていない変化は、前の段に足す', [h.commit(spanned('a=4', 'x'), { user: false }), h.past.length], [false, 1])
  same('1 回で前に戻る', h.travel('undo')!.target, base)
  h.settle(base)
  h.commit(spanned('a=3', 'y'), { user: false })
  check('戻した後に届いた変化で、やり直しが消えない', [h.past.length, h.future.length], [0, 1])
  const p = new History(base)
  const playing = flat([[1, row('a=7')], [2, row('y=ax', { color: '#000000' })]])
  p.commit(playing, { user: true, hold: (path) => path === 'row/1/latex' })
  check('再生中の値は数えない', p.past[0].patches.map((x) => x.path), ['row/2/color'])
  p.commit(playing)
  check('止めたら 1 段（再生の前へ）', p.past[1].patches, [{ path: 'row/1/latex', before: '"a=3"', after: '"a=7"' }])
}

// ---- 新しい操作でやり直しが消える・空の行 + 打った式は 1 段・行って戻る ----
{
  const h = new History(base)
  h.commit(YES[0][1])
  h.travel('undo')
  h.commit(YES[4][1])
  check('新しい操作', [h.past.length, h.travel('redo')], [1, null])
  const g = new History(base)
  for (const latex of ['', 'y=1']) g.commit(flat([...TWO, [5, row(latex)]]))
  check('空の行を足して打った', g.past.length, 1)
  g.commit(flat([...TWO, [5, row('y=2')]]))
  check('打ち終えた行の書き換えは別の段', g.past.length, 2)
  check('行って戻ったら無い', merge([{ path: 'p', before: '1', after: '2' }], [{ path: 'p', before: '2', after: '1' }]), [])
}

// ---- 何段でも。覚える大きさは増え続けない ----
{
  const at = (k: number) => flat([[1, row(`a=${k + 4}`)], [2, row('y=ax')]])
  const h = new History(base, 20_000)
  for (let k = 0; k < 3000; k++) h.commit(at(k))
  check('大きさ', h.size() <= 20_000, true)
  check('直前の段は残る', h.travel('undo')!.target['row/1/latex'], '"a=3002"')
  const many = new History(base)
  for (let k = 0; k < 3000; k++) many.commit(at(k))
  check('段の数に上限は無い', many.past.length, 3000)
  while (many.travel('undo'));
  same('全部戻すと初めの状態', many.base, base)
}

// ---- 何を戻したか ----
const slid = (more: object): [number, object][] => [[1, row('a=3', { slider: { min: -10, max: 10, complex: false, stack: false, ...more } })], TWO[1]]
const TEXT: [string, Flat, Flat][] = [
  ['断面 w = 0.3 に戻しました', YES[0][1], base],
  ['断面 w = 0 に戻しました', base, YES[0][1]],
  ['a = 3 に戻しました', base, YES[3][1]],
  ['a の範囲を −10 〜 10 に戻しました', base, flat(slid({ min: 0, max: 1 }))],
  ['a の刻みを自動に戻しました', base, flat(slid({ step: 0.5, stepExpr: '0.5' }))],
  ['行 2 の色を戻しました', base, YES[4][1]],
  ['行 2 の濃さを 100% に戻しました', base, flat(second({ opacity: 0.4 }))],
  ['行 2 を表示に戻しました', base, flat(second({ visible: false }))],
  ['行 2 の式を戻しました', base, flat([[1, row('a=3')], [2, row('y=x')]])],
  ['行 2 の射影と断面の札を戻しました', base, YES[5][1]],
  ['行 2 の見せ方を戻しました', base, flat(second({ edges: true }))],
  ['回転 xw = 0° に戻しました', base, YES[1][1]],
  ['4次元の遠近感を 40% に戻しました', base, YES[2][1]],
  ['表示範囲 x を −10 〜 10 に戻しました', base, flat(TWO, { domain: { xmin: -1, xmax: 1, ymin: -10, ymax: 10, zmin: -6, zmax: 6 } })],
  ['4 次元に戻しました', base, flat(TWO, {}, { dims: 5, slice: [0, 0, 0, 0, 0] })],
  ['見せる座標を x, y, z に戻しました', base, flat(TWO, {}, { axes: [0, 1, 3] })],
  ['切る向きを xy 平面に戻しました', base, flat(TWO, {}, { flatPlane: 0 })],
  ['3D 表示に戻しました', base, flat(TWO, { flat: true })],
  ['消した行を戻しました', base, flat([TWO[0]])],
  ['足した行を消しました', flat([TWO[0]]), base],
  ['並びを戻しました', base, flat([TWO[1], TWO[0]])],
]
for (const [want, before, after] of TEXT) check(want, stepText({ patches: diff(before, after) }, 'undo', before), want)
check('やり直し', stepText({ patches: diff(base, YES[0][1]) }, 'redo', YES[0][1]), '断面 w = 0.3 にやり直しました')
check('サンプル', stepText({ patches: [], sample: '球' }, 'undo', base), 'サンプル「球」を開く前に戻しました')
check('ボタン', [flat([TWO[0]]), flat([TWO[1], TWO[0]]), YES[0][1]].map((after) => stepName({ patches: diff(base, after) })), ['削除を戻す', '移動を戻す', '元に戻す'])
console.log(`history: ${count} 個通過`)
