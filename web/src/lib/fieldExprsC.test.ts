// fieldExprs.ts の C の欄（もと type=number の欄。文書 20 の PF3）のテスト。実行: npm test
// （PF0 の fieldExprs.test.ts・PF2 の fieldExprsItem.test.ts と行がぶつからないよう分けた）
import { applyRule, itemFieldLabel, itemFieldPlace, moveKeys, POSITIVE_ONLY, ruleOf, sortStops, stopKey, validFieldExprs } from './fieldExprs.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** C の 21 種類の鍵（1.5 の表。成分ごと・止まりごとの欄は 1 つずつ） */
const C_KEYS = [
  'nestStage',
  'conformal.lines',
  'fractal.radius',
  'ifsPoints',
  'setTerms',
  'riemannSheets',
  'basin.time',
  'ftle.time',
  'fractal.box.0',
  'fractal.box.3',
  'fractal.grid.1',
  'de.period',
  'de.bands',
  'de.shift',
  'de.steps',
  'paint.period',
  'paint.steps',
  'paint.rgb.2',
  'paint.trap.1',
  'paint.bands',
  'paint.stripe',
  'palette.stop.0',
  'insidePalette.stop.3',
  'divergePalette.stop.12',
]

// ---- 決まりの表（もとの欄の min・max・整数を写す。部品と App が同じ表を読む） ----
check(
  'C の鍵は全部、式ごとの表にあり、全体の表には無い・⚙ の見た目のタブに 1 行',
  C_KEYS.map((k) => [ruleOf(k, 'item') !== null, ruleOf(k, 'global') === null, itemFieldPlace(k)]),
  C_KEYS.map(() => [true, true, 'look']),
)
check('知らない配色の止まり・範囲の外の成分は無い', ['otherPalette.stop.0', 'fractal.box.4', 'paint.rgb.3', 'paint.trap.2', 'fractal.grid.2'].map((k) => ruleOf(k, 'item')), [null, null, null, null, null])
check('写像の格子の線は 1〜64 の整数', applyRule(ruleOf('conformal.lines', 'item')!, 100), { value: 64, note: '1〜64 にそろえました' })
check('写像の格子の線: 2.6 は 3', applyRule(ruleOf('conformal.lines', 'item')!, 2.6), { value: 3, note: '整数に丸めました' })
check('点の列の項の数は 10〜100000', applyRule(ruleOf('setTerms', 'item')!, 3), { value: 10, note: '10〜100000 にそろえました' })
check('リーマン面の枚数は 1〜9', applyRule(ruleOf('riemannSheets', 'item')!, 12), { value: 9, note: '1〜9 にそろえました' })
check('脱出半径は 2 以上', applyRule(ruleOf('fractal.radius', 'item')!, 1), { value: 2, note: '2 以上にそろえました' })
check('段 m は 0 以上の整数（上限なし）', [applyRule(ruleOf('nestStage', 'item')!, -1), applyRule(ruleOf('nestStage', 'item')!, 500)], [{ value: 0, note: '0 以上にそろえました' }, { value: 500 }])
check('IFS の点の数は 1 以上（上限なし）', [applyRule(ruleOf('ifsPoints', 'item')!, 0), applyRule(ruleOf('ifsPoints', 'item')!, 5e6)], [{ value: 1, note: '1 以上にそろえました' }, { value: 5e6 }])
check('止まりの位置は 0〜1', applyRule(ruleOf('insidePalette.stop.1', 'item')!, 1.5), { value: 1, note: '0〜1 にそろえました' })
check('段の数は 0 以上の整数（0 でなめらか）', applyRule(ruleOf('de.steps', 'item')!, -2), { value: 0, note: '0 以上にそろえました' })
check('罠の点・縞・範囲・色のずれ（3D）は決まり無し', ['paint.trap.0', 'paint.stripe', 'fractal.box.2', 'de.shift'].map((k) => applyRule(ruleOf(k, 'item')!, -7.5)), [{ value: -7.5 }, { value: -7.5 }, { value: -7.5 }, { value: -7.5 }])

// 0 より大きい値だけの欄（もとの欄は 0 以下を受けずに前の値のまま。下限でそろえると 0 になって使えない）
check(
  '0 より大きい値だけの欄',
  C_KEYS.filter((k) => POSITIVE_ONLY.test(k)),
  ['basin.time', 'ftle.time', 'de.period', 'de.bands', 'paint.period', 'paint.rgb.2', 'paint.bands'],
)
check('0 より大きい値だけの欄は、決まりで 0 にそろえない', C_KEYS.filter((k) => POSITIVE_ONLY.test(k)).map((k) => applyRule(ruleOf(k, 'item')!, -1).value), [-1, -1, -1, -1, -1, -1, -1])

// ---- 欄の下の 1 行の名前 ----
check(
  '成分・止まりの欄の名前',
  ['palette.stop.0', 'insidePalette.stop.2', 'divergePalette.stop.1', 'fractal.box.1', 'fractal.grid.0', 'paint.rgb.1', 'paint.trap.1', 'basin.time', 'conformal.lines'].map((k) => itemFieldLabel(k)),
  ['配色の止まり 1 の位置', '内側の配色の止まり 3 の位置', '発散した点の配色の止まり 2 の位置', '始めの点の範囲の x₁', '始めの点の横の数', 'G の周期の倍率', '罠の点 d の Im', '吸引域の時間 T', '写像の格子の線の本数'],
)

// ---- 保存の検査（式ごとの欄。C の鍵も残り、形の違う鍵は捨てる） ----
check(
  'C の鍵は保存に残る',
  validFieldExprs({ nestStage: 'a', 'palette.stop.1': '\\frac{a}{2}', 'fractal.box.0': '-a', 'paint.rgb.0': '2a' }, 'item'),
  { nestStage: 'a', 'palette.stop.1': '\\frac{a}{2}', 'fractal.box.0': '-a', 'paint.rgb.0': '2a' },
)
check('形の違う C の鍵は捨てる', validFieldExprs({ 'de.trapBands': 'a', 'palette.stop.x': 'a', 'paint.rgb.5': 'a' }, 'item'), undefined)

// ---- 配色の止まりの並べ直しと、式の鍵の付け替え ----
const C = (n: string) => n
// 止まり 1 の位置を 0.9 にすると、止まり 2（0.6）を追い越して 2 番目になる: 1 → 2・2 → 1
let r = sortStops('palette', [[0, C('a')], [0.9, C('b')], [0.6, C('c')], [1, C('d')]], [0, 1, 2, 3], 4)
check('追い越した止まりの並び', r.stops, [[0, 'a'], [0.6, 'c'], [0.9, 'b'], [1, 'd']])
check('追い越した止まりの鍵の付け替え', r.moves, { 'palette.stop.2': 'palette.stop.1', 'palette.stop.1': 'palette.stop.2' })
check('付け替え: 入れ替えも一度に', moveKeys({ 'palette.stop.1': 'a', 'palette.stop.3': 'b', opacity: '10a' }, r.moves), { 'palette.stop.3': 'b', opacity: '10a', 'palette.stop.2': 'a' })
// 並びが変わらなければ付け替えは無い
r = sortStops('insidePalette', [[0, C('a')], [0.4, C('b')], [1, C('c')]], [0, 1, 2], 3)
check('並びが変わらない', r.moves, {})
// 止まり 1 を消す: 2 → 1・3 → 2、1 は外す
r = sortStops('palette', [[0, C('a')], [0.6, C('c')], [1, C('d')]], [0, 2, 3], 4)
check('消した止まり', r.moves, { 'palette.stop.2': 'palette.stop.1', 'palette.stop.3': 'palette.stop.2', 'palette.stop.1': null })
check('消した止まりの式は外れ、後ろの式は付いていく', moveKeys({ 'palette.stop.1': 'a', 'palette.stop.3': 'b' }, r.moves), { 'palette.stop.2': 'b' })
// 止まりを足す（いちばん広い間の真ん中 0.5 に）: 後ろの止まりの番号が 1 つずれる
r = sortStops('divergePalette', [[0, C('a')], [1, C('b')], [0.5, C('new')]], [0, 1, -1], 2)
check('足した止まり', [r.stops.map((s) => s[1]), r.moves], [['a', 'new', 'b'], { 'divergePalette.stop.1': 'divergePalette.stop.2' }])
// 同じ位置の止まりは前の並びのまま（式で動かした止まりが、同じ位置の止まりと入れ替わり続けない）
r = sortStops('palette', [[0.5, C('a')], [0.5, C('b')]], [0, 1], 2)
check('同じ位置は前の並び', r.moves, {})
check('鍵の形', stopKey('insidePalette', 4), 'insidePalette.stop.4')
check('付け替え: 何も残らなければ undefined', moveKeys({ 'palette.stop.0': 'a' }, { 'palette.stop.0': null }), undefined)
check('付け替え: 無い式は無いまま', moveKeys(undefined, { 'palette.stop.0': 'palette.stop.1' }), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('fieldExprsC.test.ts: すべて成功')
