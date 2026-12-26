import { advance, partnerAngle, rateKey, savedRates, twinPlanes, wrap } from './rotationPlay.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
check('−180〜180 に直す', [wrap(190), wrap(-190), wrap(540), wrap(-180), wrap(30)], [-170, 170, -180, -180, 30])
{
  // 1 コマ 1/60 秒ずつ 10 秒。比 0.05 は 1 コマ 0.025° で、丸めた角から進めると動かない
  const pos = new Map<string, number>()
  let shown = [0, 0]
  for (let k = 0; k < 600; k++) shown = advance(pos, 'g', shown, [0, 1], [1, 0.05], 1 / 60)
  check('遅い回転も止まらない・比が合う', shown, [-60, 15])
}
{
  const pos = new Map<string, number>()
  let shown = [0, 0]
  for (let k = 0; k < 60; k++) shown = advance(pos, 'g', shown, [0, 1], [1, -2], 1 / 60)
  check('逆向き・2 倍', shown, [30, -60])
  shown = [100, -60]
  shown = advance(pos, 'g', shown, [0, 1], [1, -2], 1 / 30)
  check('途中で角を変えたら、そこから', shown, [101, -62])
}
check('つまみで動かしたときの相手の角', [partnerAngle(10, 40, 20, 2), partnerAngle(0, 90, 0, -3), partnerAngle(0, 10, 5, 0)], [80, 90, 5])
check('組の鍵', rateKey(0, 3), '0.3')
check('保存した比', savedRates({ '0.3': 2, '1.2': 'x', 'a.b': 3, '2.1': 4, '1.3': Infinity, '0.1': -0.5 }), { '0.3': 2, '0.1': -0.5 })
check('壊れた保存', [savedRates(null), savedRates({}), savedRates([1])], [undefined, undefined, undefined])
// 組の番号は (0,1) (0,2) (0,3) (0,4) (1,2) … の順（5 次元まで回せる）
const planes = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]].map(([i, j], k) => ({ i, j, k }))
check('初めの 2 つの面: 隠れた座標との組と、残りの組', twinPlanes(planes, 3, [0, 0, 0, 0, 0, 0], {}), [2, 3])
check('回した面があれば、それを', twinPlanes(planes, 3, [0, 0, 0, 0, 30, 0], {}), [4, 1])
check('2 つ回していれば、その 2 つ', twinPlanes(planes, 3, [0, 0, 20, 0, 30, 0], {}), [2, 4])
check('比を決めた面は、2 つ目', twinPlanes(planes, 3, [0, 0, 20, 0, 30, 0], { '0.3': 2 }), [4, 2])
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('rotationPlay: すべて成功')
