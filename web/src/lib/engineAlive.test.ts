// engineAlive.ts のテスト。実行: npm test
import { EngineAlive, isEngineStopped, toAskAgain } from './engineAlive.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

{
  let at = 4000
  const alive = new EngineAlive(() => at)
  check('読み込む前は、止まったと言わない', alive.stopped(), false)
  alive.started()
  check('同じ位置なら動いている', alive.stopped(), false)
  at = 1200
  check('スタックの位置が戻っていなければ止まった', alive.stopped(), true)
}
{
  let broken = false
  const alive = new EngineAlive(() => {
    if (broken) throw new Error('unreachable')
    return 1
  })
  alive.started()
  broken = true
  check('印も読めなければ止まった', alive.stopped(), true)
}
{
  const pending = new Map([
    [1, { worker: 0, request: { a: 1 } }],
    [2, { worker: 1, request: { a: 2 } }],
    [3, { worker: 0 }],
  ])
  const { again, lost } = toAskAgain(pending, 0)
  check('頼み直すのは、その担当の、手元に残っている頼みだけ', [again.map((p) => p[0]), lost.map((p) => p[0])], [[1], [3]])
}
check('知らせの見分け', [isEngineStopped({ engineStopped: true }), isEngineStopped({ requestId: 1, ok: true }), isEngineStopped(null)], [true, false, false])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('engineAlive: ok')
