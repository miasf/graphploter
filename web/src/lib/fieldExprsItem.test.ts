// fieldExprs.ts の式ごとの欄のテスト（式の ⚙ と行の中の数の欄に書いた式。文書 20 の PF2）。実行: npm test
// （PF0 の fieldExprs.test.ts と分けたのは、PF1・PF3 と同時に足すときに行がぶつからないように）
import { applyRule, evalField, itemFieldLabel, itemFieldPlace, ruleOf, savedItemFieldExprs, validFieldExprs, type Evaluate } from './fieldExprs.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** B の 16 種類の鍵（1.5 の表。色の範囲は両端、格子は方向ごと） */
const B_KEYS = [
  'accumAt',
  'riemann.n',
  'slice.w',
  'lineWidth',
  'opacity',
  'layers',
  'fractal.period',
  'fractal.shift',
  'fractal.fade',
  'fractal.edge',
  'fractal.tilePeriod',
  'paintRange.0',
  'paintRange.1',
  'grid.division.u',
  'grid.division.uv',
  'grid.spacing.x',
  'grid.width',
]

// ---- 決まりの表（今の ⚙ の EditableValue の min・max・integer。部品も同じ表を読む） ----
check(
  'B の鍵は全部、式ごとの表にあり、全体の表には無い',
  B_KEYS.map((k) => [ruleOf(k, 'item') !== null, ruleOf(k, 'global') === null]),
  B_KEYS.map(() => [true, true]),
)
check('線の太さ 0.5〜20', ruleOf('lineWidth', 'item'), { min: 0.5, max: 20, label: '線の太さ' })
check('面の濃さは % で 0〜100', ruleOf('opacity', 'item'), { min: 0, max: 100, label: '面の濃さ（%）' })
check('中の面の分割 1〜6 の整数（ExpressionItem の MAX_LAYERS）', ruleOf('layers', 'item'), { min: 1, max: 6, integer: true, label: '分割数' })
check('色のずれ 0〜1', [ruleOf('fractal.shift', 'item')?.min, ruleOf('fractal.shift', 'item')?.max], [0, 1])
check('格子の分割数: 面の集まり（uv）も 0〜200 の整数', ruleOf('grid.division.uv', 'item'), { min: 0, max: 200, integer: true, label: '格子の分割数' })
check('格子線の太さ 0.25〜10', [ruleOf('grid.width', 'item')?.min, ruleOf('grid.width', 'item')?.max], [0.25, 10])
check('x₀・断面の値・色の範囲はそろえない', [ruleOf('accumAt', 'item'), ruleOf('slice.w_2', 'item'), ruleOf('paintRange.1', 'item')], [
  { label: 'x₀' },
  { label: '断面の値' },
  { label: '色の範囲' },
])

// ---- そろえ・丸め（D5: リーマン和の n は setRiemann と同じ 1〜400） ----
const n = ruleOf('riemann.n', 'item')!
check('n = 500 → 400 と理由', applyRule(n, 500), { value: 400, note: '1〜400 にそろえました' })
check('n = 0 → 1 と理由', applyRule(n, 0), { value: 1, note: '1〜400 にそろえました' })
check('n = 6.4 → 6（整数に丸めた）', applyRule(n, 6.4), { value: 6, note: '整数に丸めました' })
check('n = 12 はそのまま', applyRule(n, 12), { value: 12 })
check('面の濃さ 150% → 100%', applyRule(ruleOf('opacity', 'item')!, 150), { value: 100, note: '0〜100 にそろえました' })
check('格子線の間隔は 0 以上（下だけ）', applyRule(ruleOf('grid.spacing.y', 'item')!, -2), { value: 0, note: '0 以上にそろえました' })

// ---- 欄の下の 1 行を出す所（行の中か、⚙ のタブ） ----
check(
  '出す所',
  ['accumAt', 'riemann.n', 'slice.w', 'opacity', 'fractal.shift', 'paintRange.0', 'grid.width', 'grid.spacing.z', 'rot.0', 'center.2', 'nestStage'].map(itemFieldPlace),
  ['accum', 'riemann', 'slice', 'look', 'look', 'look', 'grid', 'grid', 'rotate', 'rotate', 'look'],
)

// ---- 1 行に出す名前（⚙ の欄と同じ名前） ----
const axis = (a: string) => ({ x: 'X', y: 'Y', z: 'Z', u: 's', v: 't' })[a] ?? a
const pretty = (s: string) => s.replace(/_(\d)/, (_, d: string) => '₀₁₂₃₄₅₆₇₈₉'[Number(d)])
check(
  '名前',
  ['paintRange.0', 'paintRange.1', 'grid.division.uv', 'grid.division.u', 'grid.spacing.x', 'slice.w_2', 'opacity', 'riemann.n', 'fractal.fade', 'xyz'].map((k) =>
    itemFieldLabel(k, axis, pretty),
  ),
  ['色の範囲の最小', '色の範囲の最大', '面の分割数', 's 方向の分割数', 'X 方向の格子線の間隔', 'この式の w₂ の値', '面の濃さ（%）', '分割数 n', '明るさが半分になる回数', 'xyz'],
)

// ---- 保存（D6・B1: x₀ の式は保存しない） ----
check('x₀ だけ落とす', savedItemFieldExprs({ accumAt: 'a', opacity: '10a' }), { opacity: '10a' })
check('x₀ だけなら無し', savedItemFieldExprs({ accumAt: 'a' }), undefined)
check('無ければ無し', [savedItemFieldExprs(undefined), savedItemFieldExprs({})], [undefined, undefined])
check(
  '保存の検査: B の鍵は全部残る',
  validFieldExprs(Object.fromEntries(B_KEYS.map((k) => [k, 'a'])), 'item'),
  Object.fromEntries(B_KEYS.map((k) => [k, 'a'])),
)
check('保存の検査: 知らない式ごとの鍵は捨てる', validFieldExprs({ opacity: 'a', 'grid.division.': 'a', 'paintRange.2': 'a', 'slice.2w': 'a' }, 'item'), { opacity: 'a' })

// ---- 計算（偽物の計算: 自分のパラメータを除いた名前で計算する形を App と同じく試す） ----
/** a = 3 だけを知っている計算（App では行が自分のパラメータを使えないよう、そのパラメータを除いて渡す） */
const fake =
  (known: Record<string, number>): Evaluate =>
  (latex) => {
    const m = /^(\d*)([a-z])$/.exec(latex)
    if (!m) return { error: '数値として読めません', missing: [] }
    const name = m[2]
    if (!(name in known)) return { error: `変数 '${name}' はここでは使えません（パラメータとして定義してください）`, missing: [name] }
    return { value: Number(m[1] || 1) * known[name], uses: [name] }
  }
check('10a → 30（a で動く）', evalField('10a', fake({ a: 3 })), { value: 30, uses: ['a'] })
check('自分のパラメータ a を除くと誤りとボタンの名前', evalField('10a', fake({})), {
  error: "変数 'a' はここでは使えません（パラメータとして定義してください）",
  missing: ['a'],
})

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('fieldExprsItem.test.ts: すべて成功')
