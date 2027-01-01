import { playAround, playBounce, playFromStart, playOnce, playToward } from './playWords.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (got !== want) {
    failures++
    console.log(`NG  ${name}\n    結果: ${got}\n    期待: ${want}`)
  }
}
check('端で止まる', playOnce(false, '0', '1', 4), '今の所から 1 まで動かして止まる（1 のときは 0 から。端から端まで 4 秒）')
check('端で止まる（時間の決まっていないもの）', playOnce(false, '0', '3'), '今の所から 3 まで動かして止まる（3 のときは 0 から）')
check('繰り返す', playAround(false), '今の値から最大値まで動かし、最小値に戻って繰り返す')
check('向きが逆の端（δ を小さくしていくなど）', playOnce(false, '0.5', '0.01'), '今の所から 0.01 まで動かして止まる（0.01 のときは 0.5 から）')
check('初めから', playFromStart(false, '左の端', '右の端', '6 秒'), '左の端から右の端まで動かして止まる（6 秒）')
check('初めから（添え書き無し）', playFromStart(false, '左の端', '右の端'), '左の端から右の端まで動かして止まる')
check('決まった向き', playToward(false, '0', 4), '今の所から 0 まで動かして止まる（端から端まで 4 秒）')
check('往復', playBounce(false, 4), '最小値と最大値の間を往復する（片道 4 秒）')
for (const words of [playOnce(true, '0', '1', 4), playAround(true), playBounce(true, 4), playFromStart(true, '左', '右'), playToward(true, '0', 4)]) check('動いている間', words, '止める')

if (failures) throw new Error(`${failures} 件の失敗`)
console.log('playWords: OK')
