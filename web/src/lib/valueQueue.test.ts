// valueQueue.ts のテスト。実行: npm test
import { CACHE_SIZE, FAILURE_MS, Generations, ValueQueue, type ValueQueueJob } from './valueQueue.ts'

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

// 頼む側の形（App.svelte の updateIntegralValue・updateRiemannValues）: run は頼んだときの式を閉じ込め、
// 届いたらもう一度呼ばれる。古い呼び戻しが後から古い値で上書きして残らないこと（▶・n のスライダーを止めた後に、今の図と違う値が出たままになっていた）
{
  const run = (useGenerations: boolean) => {
    const posted: string[] = []
    const q = new ValueQueue((key) => posted.push(key))
    const gens = new Generations<number>()
    let shown: unknown
    const update = (x: string) => {
      const g = gens.next(1)
      const go = () => {
        if (useGenerations && !gens.current(1, g)) return
        const r = q.cached(x)
        if (r === undefined) q.request(x, job(x), go, 'slot')
        else shown = r
      }
      go()
    }
    update('x1') // 計算中になる
    update('x2') // 待つ
    update('x3') // x2 を置き換える（x2 の呼び戻しを引き継ぐ）
    q.finish('x1', { value: 1 })
    q.finish('x3', { value: 3 })
    // 世代が無いと、x2 の呼び戻しが x3 の後に呼ばれて x2 を頼み直す
    if (q.running !== null) q.finish(q.running, { value: 2 })
    return { shown, posted }
  }
  check('世代が無いと古い値が残る（このテストが再発を捕まえられることの確かめ）', run(false).shown, { value: 2 })
  check('世代があれば今の値', run(true).shown, { value: 3 })
  check('置き換えた途中の値は計算し直さない', run(true).posted, ['x1', 'x3'])
}

// 世代: 進めると前の番号は古い。式ごとに別
{
  const gens = new Generations<number>()
  const a = gens.next(1)
  const b = gens.next(2)
  check('今の世代', gens.current(1, a), true)
  gens.next(1)
  check('進めた後は古い', gens.current(1, a), false)
  check('別の式はそのまま', gens.current(2, b), true)
}

// 式のせいでない失敗（時間切れ・Worker の誤り）は覚えず、少しの間だけ返す
{
  let now = 0
  const posted: string[] = []
  const q = new ValueQueue((key) => posted.push(key), () => now)
  let got: unknown
  q.request('a', job('a'), () => (got = q.cached('a')))
  q.fail('時間切れ')
  check('呼び戻しは失敗を受け取る', got, { error: '時間切れ' })
  now += FAILURE_MS - 1
  check('少しの間は返す', q.cached('a'), { error: '時間切れ' })
  now += 2
  check('その後は覚えていない', q.cached('a'), undefined)
  q.request('a', job('a'), () => {})
  check('頼めば計算し直す', posted, ['a', 'a'])
  q.finish('a', { value: 5 })
  check('計算し直した値を覚える', q.cached('a'), { value: 5 })
  // remember = false の返事（計算エンジンの読み込みの失敗）も同じ
  q.request('b', job('b'), () => {})
  q.finish('b', { error: '読み込めない' }, false)
  now += FAILURE_MS
  check('読み込みの失敗も覚えない', q.cached('b'), undefined)
}

// 計算中の依頼と同じ枠に、式の違う依頼が来たら知らせる（値だけの違い・別の枠では知らせない）
{
  const told: string[] = []
  const q = new ValueQueue(() => {})
  q.replaced = (key) => told.push(key)
  q.request('x a=1', { ...job('x'), values: new Float64Array([1, 0]) }, () => {}, 'row 1')
  q.request('x a=2', { ...job('x'), values: new Float64Array([2, 0]) }, () => {}, 'row 1')
  q.request('z', job('z'), () => {}, 'row 2')
  check('値だけ・別の枠なら続ける', told, [])
  q.request('y', job('y'), () => {}, 'row 1')
  check('式が変わった', told, ['x a=1'])
  q.fail('中止')
  check('次の依頼へ進む', q.running, 'z')
  q.request('w', job('w'), () => {}, 'row 1')
  check('計算しているのは別の枠', told, ['x a=1'])
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('valueQueue: 全部通った')
