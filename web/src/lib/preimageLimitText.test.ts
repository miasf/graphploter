// → の左が式の極限の結果の読み取り（文書 2 の X5）
import { branchText, preimageLimitHeadline, preimageLimitInfo, preimageTargetText } from './preimageLimitText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.error(`✗ ${name}\n  得たもの: ${JSON.stringify(got)}\n  期待: ${JSON.stringify(want)}`)
  }
}

{
  // lim_{2x→1} x² = 1/4（行き先 x → 0.5）
  const r = preimageLimitInfo([1, 1, 0, 1, 0.25, -1, -1, 1, 0, 0.5, 0, 1, 0.25, 1, 0.25, 1, 0.25], 'x', '\n\nx → 0.5\n')
  check('読み取り', r && { vars: r.vars, target: r.target, verdict: r.verdict, n: r.branches.length, point: r.branches[0].point, text: r.branches[0].text }, {
    vars: ['x'], target: [1], verdict: 'looks', n: 1, point: [0.5], text: 'x → 0.5',
  })
  check('結論', r && preimageLimitHeadline(r), '0.25 に収束')
  check('行き先の値', r && branchText(r, r.branches[0]), '≈ 0.25')
  check('近づく先', r && preimageTargetText(r), '1')
}
{
  // lim_{x²→1} x³: x → 1 で 1、x → −1 で −1（存在しない）
  const flat = [1, 1, 0, 2, NaN, 0, 1, 2, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0, -1, 0, 1, -1, 1, -1, 1, -1]
  const r = preimageLimitInfo(flat, 'x', '極限は存在しません（x → 1 で 1、x → −1 で −1）\n\nx → 1\n\nx → −1\n')
  check('違う値の結論', r && preimageLimitHeadline(r), '極限は存在しません（x → 1 で 1、x → −1 で −1）')
  check('根拠の行き先', r && [r.verdict, r.a, r.b], ['differ', 0, 1])
  check('2 つ目の行き先', r && [r.branches[1].text, branchText(r, r.branches[1])], ['x → −1', '≈ −1'])
}
{
  // lim_{x²→0} |x|/x: 行き先 x → 0 の左右で違う値
  const r = preimageLimitInfo([1, 0, 0, 2, NaN, 0, 0, 1, 0, 0, 0, 4, NaN, 1, -1, 1, 1], 'x', '極限は存在しません\n\nx → 0\n')
  check('左右', r && branchText(r, r.branches[0]), '左 −1・右 1')
}
{
  // lim_{x²→1⁻} x: 行き先は x → 1⁻ と x → −1⁺。打ち切りの知らせは無い
  const r = preimageLimitInfo([1, 1, -1, 2, NaN, 0, 1, 2, 0, 1, -1, 1, 1, 1, 1, 0, NaN, 0, -1, 1, 1, -1, 0, NaN, 1, -1], 'x', '結論\n\nx → 1⁻\n\nx → −1⁺\n')
  check('片側の近づく先', r && preimageTargetText(r), '1⁻')
  check('片側の行き先の値', r && [branchText(r, r.branches[0]), branchText(r, r.branches[1])], ['≈ 1', '≈ −1'])
  check('打ち切らない', r?.truncated, '')
}
{
  // lim_{(x+y, x−y)→(2, 0)} xy: 行き先 (1, 1) で 1 に近づいて見える
  const r = preimageLimitInfo([2, 2, 0, 0, 1, 1, -1, -1, 1, 0, 1, 1, 0, 1, 1, NaN, NaN, NaN, NaN], 'x,y', '\n\n(x, y) → (1, 1)\n')
  check('多変数の結論', r && preimageLimitHeadline(r), 'どの経路でも 1 に近づいて見えます（数値では、存在するとは言い切れません）')
  check('多変数の行き先', r && [r.branches[0].point, r.branches[0].left, branchText(r, r.branches[0])], [[1, 1], undefined, 'どの経路でも 1 に近づいて見えます'])
  check('多変数の近づく先', r && preimageTargetText(r), '(2, 0)')
}
{
  // 行き先が 2 つで同じ値（lim_{x²→1} (x² + 1) = 2）。打ち切りの知らせ
  const r = preimageLimitInfo([1, 1, 0, 1, 2, -1, -1, 2, 0, 1, 0, 1, 2, 1, 2, 1, 2, 0, -1, 0, 1, 2, 1, 2, 1, 2], 'x', '\n近づく点が多すぎます\nx → 1\n\nx → −1\n')
  check('どの近づけ方でも', r && preimageLimitHeadline(r), 'どの近づけ方でも 2 に収束')
  check('打ち切りの知らせ', r?.truncated, '近づく点が多すぎます')
}
check('行でない', preimageLimitInfo([], '', ''), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('preimageLimitText.ts: すべて成功')
