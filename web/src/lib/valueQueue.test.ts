// valueQueue.ts のテスト。実行: npm test
import { CACHE_SIZE, ValueQueue, type ValueQueueJob } from './valueQueue.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const job = (text: string): ValueQueueJob => ({ text, names: '', values: new Float64Array(), defs: '' })

// 1 つずつ頼み、届いたら覚えて呼び戻す
{
  const posted: string[] = []
  const q = new ValueQueue((key) => posted.push(key))
  let called = 0
  q.request('a', job('a'), () => called++)
  q.request('b', job('b'), () => called++)
  check('始めは 1 つだけ頼む', posted, ['a'])
  check('計算中は覚えていない', q.cached('a'), undefined)
  q.finish('a', { value: 1 })
  check('終わったら次を頼む', posted, ['a', 'b'])
  check('呼び戻しは 1 回', called, 1)
  check('覚えた結果', q.cached('a'), { value: 1 })
  q.finish('b', { error: 'x' })
  check('誤りも覚える', q.cached('b'), { error: 'x' })
  check('呼び戻しは 2 回', called, 2)
}

// 同じ key は 1 回だけ計算し、呼び戻しは全部呼ぶ
{
  const posted: string[] = []
  const q = new ValueQueue((key) => posted.push(key))
  const log: string[] = []
  q.request('a', job('a'), () => log.push('1'))
  q.request('a', job('a'), () => log.push('2'))
  q.finish('a', { value: 2 })
  check('同じ key は 1 回', posted, ['a'])
  check('呼び戻しは両方', log, ['1', '2'])
}

// 同じ枠のまだ始まっていない依頼は置き換え、呼び戻しを引き継ぐ。計算中の依頼は置き換えない
{
  const posted: string[] = []
  const q = new ValueQueue((key) => posted.push(key))
  const log: string[] = []
  q.request('s0', job('s0'), () => log.push('s0'), 'slot')
  q.request('s1', job('s1'), () => log.push('s1'), 'slot')
  q.request('s2', job('s2'), () => log.push('s2'), 'slot')
  check('計算中の s0 はそのまま、s1 は s2 に置き換え', posted, ['s0'])
  q.finish('s0', { value: 0 })
  check('次は s2', posted, ['s0', 's2'])
  check('s0 の呼び戻し', log, ['s0'])
  q.finish('s2', { value: 2 })
  check('s1 の呼び戻しは s2 が終わったときに呼ぶ', [...log].sort(), ['s0', 's1', 's2'])
  check('捨てた s1 は覚えていない', q.cached('s1'), undefined)
  // 別の枠は置き換えない
  q.request('t0', job('t0'), () => {}, 'A')
  q.request('t1', job('t1'), () => {}, 'A')
  q.request('u0', job('u0'), () => {}, 'B')
  q.finish('t0', { value: 0 })
  check('次は枠 A の t1（枠 B の u0 は残る）', posted[posted.length - 1], 't1')
  q.finish('t1', { value: 1 })
  check('最後に u0', posted[posted.length - 1], 'u0')
}

// 古い結果から捨てる
{
  const q = new ValueQueue(() => {})
  for (let k = 0; k <= CACHE_SIZE; k++) {
    q.request(String(k), job(String(k)), () => {})
    q.finish(String(k), { value: k })
  }
  check('いちばん古い結果は捨てた', q.cached('0'), undefined)
  check('新しい結果は残る', q.cached(String(CACHE_SIZE)), { value: CACHE_SIZE })
}

// 誤り（Worker の作り直し）: 計算中の依頼を誤りで終わらせ、次を始める
{
  const posted: string[] = []
  const q = new ValueQueue((key) => posted.push(key))
  let got = 0
  q.request('a', job('a'), () => got++)
  q.request('b', job('b'), () => {})
  q.fail('壊れた')
  check('誤りで終わる', q.cached('a'), { error: '壊れた' })
  check('呼び戻し', got, 1)
  check('次を頼む', posted, ['a', 'b'])
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('valueQueue: 全部通った')
