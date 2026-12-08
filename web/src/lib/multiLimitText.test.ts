// multiLimitText.ts のテスト（多変数の極限の結果の読み取りと文。文書 2 の X0）。実行: npm test
import { approachText, multiLimitInfo, multiLimitSummary, pathValueText } from './multiLimitText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** 計算エンジンの並び（MeshResult::multi_limit）を作る。paths は [直線か, 状態, 値] */
function flat(point: number[], code: number, value: number, a: number, b: number, paths: [boolean, number, number][]): number[] {
  const out = [point.length, ...point, code, value, a, b, paths.length]
  for (const [line, state, v] of paths) out.push(line ? 1 : 2, 0, 0, 0, 0, 0, state, v)
  return out
}

// xy/(x² + y²): y = 0 で 0、y = x で 0.5 → 存在しない
{
  const r = multiLimitInfo(flat([0, 0], 2, NaN, 0, 1, [[true, 1, 0], [true, 1, 0.5], [false, 1, 0]]), 'x,y', 'y = 0（x > 0）\ny = x（x > 0）\ny = x²（x > 0）')!
  check('読み取り: 変数', r.vars, ['x', 'y'])
  check('読み取り: 判定', r.verdict, 'differ')
  check('読み取り: 経路', r.paths.map((p) => [p.text, p.kind, p.state.kind]), [
    ['y = 0（x > 0）', 'line', 'finite'],
    ['y = x（x > 0）', 'line', 'finite'],
    ['y = x²（x > 0）', 'power', 'finite'],
  ])
  const s = multiLimitSummary(r)
  check('存在しない: 結論', s.headline, '極限は存在しません')
  check('存在しない: 根拠', s.reason, 'y = 0（x > 0） に沿うと 0、y = x（x > 0） に沿うと 0.5')
  check('存在しない: 値は出さない', s.exists, false)
  check('近づく先', approachText(r), '(x, y) → (0, 0)')
}

// どの経路でも 1 → 「近づいて見えます」（「存在します」とは言わない）
{
  const r = multiLimitInfo(flat([1, 2], 1, 1, -1, -1, [[true, 1, 1], [true, 1, 1], [false, 5, NaN]]), 'x,y', 'a\nb\nc')!
  const s = multiLimitSummary(r)
  check('近づいて見える: 結論', s.headline, 'どの経路でも 1 に近づいて見えます')
  check('近づいて見える: 言い切らない', s.notes[0], '数値では、存在するとは言い切れません（調べた経路 2 本）')
  check('近づいて見える: 数えない経路', s.notes[1].startsWith('標本が取れない経路 1 本'), true)
  check('近づいて見える: 「存在します」と言わない', [s.headline, s.reason, ...s.notes].some((t) => t?.includes('存在します')), false)
  check('近づく先（ずらした点）', approachText(r), '(x, y) → (1, 2)')
}

// 発散・振動・判定できない
{
  const inf = multiLimitSummary(multiLimitInfo(flat([0, 0], 4, Infinity, -1, -1, [[true, 2, Infinity]]), 'x,y', 'a')!)
  check('発散', inf.headline, 'どの経路でも +∞ に発散して見えます')
  const osc = multiLimitSummary(multiLimitInfo(flat([0, 0], 3, NaN, 0, -1, [[true, 3, NaN]]), 'x,y', 'y = 0（x > 0）')!)
  check('振動', [osc.headline, osc.reason], ['極限は存在しません', 'y = 0（x > 0） に沿うと振動します'])
  const unknown = multiLimitSummary(multiLimitInfo(flat([0, 0], 0, NaN, -1, -1, [[true, 5, NaN], [true, 5, NaN]]), 'x,y', 'a\nb')!)
  check('判定できない', [unknown.headline, unknown.reason], ['判定できません', 'どの経路でも、点の近くの値が計算できません'])
  const mixed = multiLimitSummary(multiLimitInfo(flat([0, 0], 0, 0, -1, -1, [[true, 1, 0], [true, 0, NaN]]), 'x,y', 'a\nb')!)
  check('判定できない経路がある', mixed.reason, '判定できない経路が 1 本あります（判定できた経路はどれも ≈ 0）')
  const ab = multiLimitSummary(multiLimitInfo(flat([0, 0], 2, NaN, 0, 1, [[true, 1, 0], [true, 2, -Infinity]]), 'x,y', 'a\nb')!)
  check('有限と発散', ab.reason, 'a に沿うと 0、b に沿うと −∞ に発散')
}

check('経路の値の文', [pathValueText({ kind: 'finite', value: 0.5 }), pathValueText({ kind: 'infinite', value: -Infinity }), pathValueText({ kind: 'oscillating' }), pathValueText({ kind: 'unknown' })], [
  '≈ 0.5',
  '−∞ に発散',
  '振動',
  '判定できません',
])
check('多変数の極限の行でない', multiLimitInfo([], '', ''), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('multiLimitText.ts: すべて成功')
