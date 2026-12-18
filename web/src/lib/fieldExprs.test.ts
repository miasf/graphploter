// fieldExprs.ts のテスト（数だけの欄に書いた式。文書 20 の PF0）。実行: npm test
import { affected, applyRule, evalField, fieldNumber, FIELD_RULES, ruleOf, validFieldExprs, valueLine, domainKeyOf, type Evaluate, type FieldState } from './fieldExprs.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// ---- 鍵の形と決まりの表 ----
// 今の EditableValue の min・max・integer と同じ（App の設定のカード・ExpressionItem の ⚙）
check('表示範囲の 6 つ', ['xmin', 'xmax', 'ymin', 'ymax', 'zmin', 'zmax'].map((k) => ruleOf(`domain.${k}`)?.label), ['x の最小', 'x の最大', 'y の最小', 'y の最大', 'z の最小', 'z の最大'])
check('表示範囲はそろえない（10³⁸・最小 < 最大は App が組で確かめる）', ruleOf('domain.xmin'), { label: 'x の最小' })
check('曲面の細かさ 10〜600 の整数', ruleOf('resolution'), { min: 10, max: 600, integer: true, label: '曲面の細かさ' })
check('陰関数の細かさ 10〜300 の整数', ruleOf('implicitResolution'), { min: 10, max: 300, integer: true, label: '陰関数・立体の細かさ' })
check('リーマン和の n は式ごと', [ruleOf('riemann.n'), ruleOf('riemann.n', 'item')?.max], [null, 400])
check('回転: 全体とグループ', [ruleOf('rot.3')?.label, ruleOf('group.2.rot.0')?.label, ruleOf('group.2.center.1')?.label], ['回転角', '回転角', '回転の中心'])
check('回転: 式ごと', [ruleOf('rot.0', 'item')?.label, ruleOf('center.2', 'item')?.label], ['回転角', '回転の中心'])
check('断面: 全体は座標の番号・式ごとは名前', [ruleOf('slice.3')?.label, ruleOf('slice.w'), ruleOf('slice.w', 'item')?.label], ['断面の値', null, '断面の値'])
check('座標面の 2D 断面', [ruleOf('flatCoord.r.pos')?.label, ruleOf('flat.pos')?.label], ['2D 断面の位置', '2D 断面の位置'])
check('知らない鍵', [ruleOf('domain.wmin'), ruleOf('domain.xmin.extra'), ruleOf('__proto__'), ruleOf('opacity')], [null, null, null, null])
check('移行 s は 0〜1', ruleOf('coord.4.morph'), { min: 0, max: 1, label: '移行 s' })
check('止まりの位置は 0〜1', [ruleOf('palette.stop.2', 'item')?.min, ruleOf('palette.stop.2', 'item')?.max], [0, 1])
// 表のどの決まりも、最小 ≤ 最大
check(
  '表の最小 ≤ 最大',
  FIELD_RULES.filter((r) => (r.rule.min ?? -Infinity) > (r.rule.max ?? Infinity)).map((r) => String(r.pattern)),
  [],
)
check('表示範囲の鍵', [domainKeyOf('domain.zmax'), domainKeyOf('resolution'), domainKeyOf('domain.x')], ['zmax', null, null])

// ---- 丸めと端へのそろえ（D5） ----
const riemann = ruleOf('riemann.n', 'item')!
check('範囲の中はそのまま', applyRule(riemann, 12), { value: 12 })
check('上の端にそろえる', applyRule(riemann, 1000), { value: 400, note: '1〜400 にそろえました' })
check('下の端にそろえる', applyRule(riemann, -3), { value: 1, note: '1〜400 にそろえました' })
check('整数に丸める', applyRule(riemann, 12.4), { value: 12, note: '整数に丸めました' })
check('丸めてから端（400.4 → 400 は丸めだけ）', applyRule(riemann, 400.4), { value: 400, note: '整数に丸めました' })
check('下の端だけ', applyRule(ruleOf('space.samples')!, 1), { value: 2, note: '2 以上にそろえました' })
check('上の端だけ', applyRule({ max: 5, label: 't' }, 7), { value: 5, note: '5 以下にそろえました' })
check('決まりの無い欄', applyRule(ruleOf('domain.xmin')!, -1e30), { value: -1e30 })
check('移行 s', applyRule(ruleOf('coord.1.morph')!, 1.5), { value: 1, note: '0〜1 にそろえました' })

// ---- 計算（偽物の計算エンジン） ----
const params: Record<string, number> = { a: 2, b: -1 }
const fake: Evaluate = (latex) => {
  if (latex === 'wait') return null
  if (latex === 'x') return { error: "変数 'x' はここでは使えません", missing: [] }
  const names = latex.match(/[a-z]/g) ?? []
  const missing = names.filter((n) => !(n in params))
  if (missing.length) return { error: `変数 '${missing[0]}' はここでは使えません（パラメータとして定義してください）`, missing: [...missing, missing[0]] }
  if (latex === '1/(a-2)') return { value: Infinity, uses: ['a'] }
  // 足し算だけ（-a, a+b, 2）
  const value = latex.split('+').reduce((s, t) => s + (t.startsWith('-') ? -1 : 1) * (params[t.replace('-', '')] ?? Number(t)), 0)
  return { value, uses: [...names, ...names] }
}
check('値と使った名前（重ねない）', evalField('a+b', fake), { value: 1, uses: ['a', 'b'] })
check('-a', evalField('-a', fake), { value: -2, uses: ['a'] })
check('数だけの式は名前なし', evalField('2', fake), { value: 2, uses: [] })
check('決めていない名前（重ねない）', evalField('c+d', fake), { error: "変数 'c' はここでは使えません（パラメータとして定義してください）", missing: ['c', 'd'] })
check('座標はボタンなし', evalField('x', fake), { error: "変数 'x' はここでは使えません", missing: [] })
check('準備待ち', evalField('wait', fake), null)
check('空の欄', evalField('  ', fake), { error: '値を入れてください', missing: [] })
check('有限でない値', evalField('1/(a-2)', fake), { error: '値が有限ではありません', missing: [] })

// ---- 名前の重なり（paramsChanged の頭で計算し直す欄） ----
{
  const exprs = { 'domain.xmin': '-a', 'domain.xmax': 'a', 'domain.ymin': 'b', 'domain.ymax': 'c', 'resolution': '2' }
  const states: Record<string, FieldState> = {
    'domain.xmin': { value: -2, uses: ['a'] },
    'domain.xmax': { value: 2, uses: ['a'] },
    'domain.ymin': { value: -1, uses: ['b'] },
    'domain.ymax': { error: 'c', missing: ['c'] },
  }
  check('a が動いた: a を使う欄と、誤りの欄と、まだ計算していない欄', affected(exprs, states, ['a']), ['domain.xmin', 'domain.xmax', 'domain.ymax', 'resolution'])
  check('b が動いた', affected(exprs, states, ['b']), ['domain.ymin', 'domain.ymax', 'resolution'])
  check('関係の無い名前', affected(exprs, { ...states, 'domain.ymax': { value: 3, uses: ['c'] }, resolution: { value: 2, uses: [] } }, ['q']), [])
  // 式を外した鍵の古い結果は数えない
  check('式の無い鍵は数えない', affected({ 'domain.xmin': '-a' }, states, ['a', 'b']), ['domain.xmin'])
}

// ---- 欄の下の 1 行 ----
check('値の行', valueLine('x の最小', { value: -2, uses: ['a'] }), 'x の最小 = −2（a で動きます）')
check('値の行: 名前 2 つと理由', valueLine('分割数 n', { value: 400, uses: ['a', 'b'], note: '1〜400 にそろえました' }), '分割数 n = 400（a, b で動きます）。1〜400 にそろえました')
check('値の行: 定義だけで決めた式', valueLine('x の最大', { value: 0.5, uses: [] }), 'x の最大 = 0.5（式で決めています）')
check('値の行: 表に出す名前', valueLine('遠近感', { value: 3, uses: ['alpha'] }, ['α']), '遠近感 = 3（α で動きます）')
check('数の書き方', [fieldNumber(-0), fieldNumber(1 / 3), fieldNumber(-6.283185307179586), fieldNumber(1e-7)], ['0', '0.333333', '−6.28319', '1e−7'])

// ---- 保存の検査（D6） ----
check('正しい全体の式', validFieldExprs({ 'domain.xmin': '-a', resolution: '10a' }, 'global'), { 'domain.xmin': '-a', resolution: '10a' })
check(
  '知らない鍵・文字でない値・空の式は捨てる',
  validFieldExprs({ 'domain.xmin': '-a', 'domain.qmin': 'a', 'domain.xmax': 3, 'domain.ymin': '', 'domain.ymax': null, 'domain.zmin': ['a'] }, 'global'),
  { 'domain.xmin': '-a' },
)
check('残らなければ無し', validFieldExprs({ 'domain.qmin': 'a' }, 'global'), undefined)
for (const bad of [null, undefined, 'a', 3, ['a'], true]) check(`壊れた形 ${JSON.stringify(bad)}`, validFieldExprs(bad, 'global'), undefined)
check('式ごとの鍵は全体に入れない', validFieldExprs({ opacity: '10a', 'domain.xmin': 'a' }, 'global'), { 'domain.xmin': 'a' })
check('全体の鍵は式ごとに入れない', validFieldExprs({ opacity: '10a', 'domain.xmin': 'a' }, 'item'), { opacity: '10a' })
check('長すぎる式は捨てる', validFieldExprs({ 'domain.xmin': 'a'.repeat(2001) }, 'global'), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('fieldExprs.ts: すべて成功')
