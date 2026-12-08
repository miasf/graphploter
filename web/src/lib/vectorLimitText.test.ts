// ベクトルの極限の結果の読み取り（文書 2 の X6）
import { partText, vectorLimitHeadline, vectorLimitInfo } from './vectorLimitText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.error(`✗ ${name}\n  得たもの: ${JSON.stringify(got)}\n  期待: ${JSON.stringify(want)}`)
  }
}

{
  // lim_{t→0} (sin t / t, (1 − cos t)/t) → (1, 0)
  const r = vectorLimitInfo([1, 0, 0, 0, 2, -1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0], 't', '\n\n')
  check('読み取り', r && { vars: r.vars, point: r.point, failed: r.failed, n: r.parts.length, s: r.parts[1].state }, { vars: ['t'], point: [0], failed: -1, n: 2, s: 'finite' })
  check('結論', r && vectorLimitHeadline(r), '(1, 0) に収束')
  check('成分', r && partText(r, r.parts[0]), '≈ 1')
}
{
  // lim_{t→0} (t, 1/t): 2 つ目の成分が発散（左 −∞・右 +∞）
  const r = vectorLimitInfo([1, 0, 0, 0, 2, 1, 1, 0, 1, 0, 1, 0, 2, NaN, 2, -Infinity, 2, Infinity], 't', '2 つ目の成分が発散するので、極限はありません\n\n')
  check('発散の結論', r && vectorLimitHeadline(r), '2 つ目の成分が発散するので、極限はありません')
  check('左右', r && partText(r, r.parts[1]), '左 −∞ に発散・右 +∞ に発散')
}
{
  // 多変数: (sin x / x, x y²/(x² + y²)) → (1, 0) に近づいて見える。(x, xy/(x² + y²)) は 2 つ目が経路で違う
  const ok = vectorLimitInfo([2, 0, 0, 0, 0, 2, -1, 1, 1, NaN, NaN, NaN, NaN, 1, 0, NaN, NaN, NaN, NaN], 'x,y', '\n\n')
  check('多変数の結論', ok && vectorLimitHeadline(ok), 'どの経路でも (1, 0) に近づいて見えます（数値では、存在するとは言い切れません）')
  check('多変数の成分', ok && partText(ok, ok.parts[0]), 'どの経路でも 1 に近づいて見えます')
  check('左右なし', ok?.parts[0].left, undefined)
  const bad = vectorLimitInfo([2, 0, 0, 0, 0, 2, 1, 1, 0, NaN, NaN, NaN, NaN, 4, NaN, NaN, NaN, NaN, NaN], 'x,y', '結論\n\n理由')
  check('多変数の理由', bad && [partText(bad, bad.parts[1]), bad.parts[1].detail], ['経路によって違う値', '理由'])
}
check('行でない', vectorLimitInfo([], '', ''), undefined)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('vectorLimitText.ts: すべて成功')
