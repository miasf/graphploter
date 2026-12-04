// integralStory.ts のテスト（文書 12 の IV6）。実行: npm test
import { STORY_SURFACE_FADED, storyLength, storyStages, storyState, type StoryKind, type StoryState } from './integralStory.ts'

function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}
const near = (a: number, b: number) => Math.abs(a - b) < 1e-12

// 完了の条件: scalarLine の決まった時刻の状態
check('0 秒', storyState('scalarLine', 0), { stage: 1, lift: 0, unroll: 0, surface: 0, upTo: 0, done: false })
{
  const s = storyState('scalarLine', 2.25)
  check('2.25 秒は ② の真ん中', [s.stage, near(s.upTo, 0.5), s.lift, s.surface, s.unroll], [2, true, 0, 1, 0])
}
{
  const s = storyState('scalarLine', 3.75)
  check('3.75 秒は ③ の真ん中', [s.stage, near(s.lift, 0.5), s.upTo, s.surface], [3, true, 1, 1])
}
{
  const s = storyState('scalarLine', 5.25)
  check('5.25 秒は ④ の真ん中', [s.stage, near(s.surface, (1 + STORY_SURFACE_FADED) / 2), s.lift], [4, true, 1])
}
{
  const s = storyState('scalarLine', 6.75)
  check('6.75 秒は ⑤ の真ん中', [s.stage, near(s.unroll, 0.5), s.surface], [5, true, STORY_SURFACE_FADED])
}
check('8 秒は ⑥（止まっている）', storyState('scalarLine', 8), { stage: 6, lift: 1, unroll: 1, surface: STORY_SURFACE_FADED, upTo: 1, done: false })
check('9 秒で終わり', storyState('scalarLine', 9), { stage: 6, lift: 1, unroll: 1, surface: STORY_SURFACE_FADED, upTo: 1, done: true })
check('9 秒より後も ⑤ の状態', storyState('scalarLine', 100), storyState('scalarLine', 9))
check('負の時刻・NaN は 0 秒', [storyState('scalarLine', -3), storyState('scalarLine', NaN)], [storyState('scalarLine', 0), storyState('scalarLine', 0)])

// 長さ: scalarLine 9 秒、vectorLine 6 秒（②③⑤⑥）、double 7.5 秒（①②③④⑥）。速さ 2 で半分、½ で倍
check('長さ', [storyLength('scalarLine'), storyLength('vectorLine'), storyLength('double')], [9, 6, 7.5])
check('速さ 2 で半分', [storyLength('scalarLine', 2), storyLength('vectorLine', 2), storyLength('double', 2)], [4.5, 3, 3.75])
check('速さ ½ で倍', storyLength('scalarLine', 0.5), 18)
check('速さ 2 の 4.5 秒で終わり', [storyState('scalarLine', 4.4, 2).done, storyState('scalarLine', 4.5, 2).done], [false, true])
{
  // 速さ 2 の t 秒は、速さ 1 の 2t 秒と同じ状態
  const a = storyState('scalarLine', 1.6, 2)
  const b = storyState('scalarLine', 3.2)
  check('速さ 2 は時間を 2 倍', a, b)
}
check('段の並び', [storyStages('scalarLine'), storyStages('vectorLine'), storyStages('double')], [[1, 2, 3, 4, 5, 6], [2, 3, 5, 6], [1, 2, 3, 4, 6]])
// 持ち上げを使えない図（2D 表示・空間の曲線の幕）は ③ を飛ばす。持ち上げは 1 のまま
check('③ を飛ばす', [storyStages('scalarLine', false), storyLength('scalarLine', 1, false)], [[1, 2, 4, 5, 6], 7.5])
check('③ を飛ばすと持ち上げは 1', storyState('scalarLine', 0, 1, false).lift, 1)
check('③ を飛ばすと 3.75 秒は ④', storyState('scalarLine', 3.75, 1, false).stage, 4)

// 曲面の無い幕（F · dr）: 濃さはいつも 0、始めは ②（経路を引く）。2 重積分: 広げるはいつも 0、⑥ で止まる
check('vectorLine の 0 秒', storyState('vectorLine', 0), { stage: 2, lift: 0, unroll: 0, surface: 0, upTo: 0, done: false })
check('vectorLine の 3.75 秒は ⑤', [storyState('vectorLine', 3.75).stage, near(storyState('vectorLine', 3.75).unroll, 0.5)], [5, true])
check('double の 0 秒', storyState('double', 0), { stage: 1, lift: 0, unroll: 0, surface: 0, upTo: 0, done: false })
check('double の終わり', storyState('double', 7.5), { stage: 6, lift: 1, unroll: 0, surface: STORY_SURFACE_FADED, upTo: 1, done: true })

// どの値も 0〜1 の外に出ず、段ごとに決まった向きにしか動かない（surface は ① で増え ④ で減る。ほかは減らない）
for (const kind of ['scalarLine', 'vectorLine', 'double'] as StoryKind[]) {
  for (const lift of [true, false]) {
    for (const speed of [0.5, 1, 2]) {
      let prev: StoryState | null = null
      const end = storyLength(kind, speed, lift)
      for (let i = 0; i <= 2000; i++) {
        const t = (i / 2000) * (end + 1)
        const s = storyState(kind, t, speed, lift)
        for (const v of [s.lift, s.unroll, s.surface, s.upTo]) if (!(v >= 0 && v <= 1)) throw new Error(`${kind} ${t} 秒: 0〜1 の外 ${JSON.stringify(s)}`)
        if (prev) {
          const where = `${kind}（lift ${lift}・速さ ${speed}）${t.toFixed(3)} 秒`
          if (s.stage < prev.stage) throw new Error(`${where}: 段が戻った`)
          if (s.lift < prev.lift || s.unroll < prev.unroll || s.upTo < prev.upTo) throw new Error(`${where}: 減った ${JSON.stringify([prev, s])}`)
          const inStage = (n: number) => s.stage === n || prev!.stage === n
          if (s.surface > prev.surface && !inStage(1)) throw new Error(`${where}: ① の外で濃さが増えた`)
          if (s.surface < prev.surface && !inStage(4)) throw new Error(`${where}: ④ の外で濃さが減った`)
          // 動かす段の外では値が変わらない
          if (s.lift !== prev.lift && s.stage !== 3 && prev.stage !== 3) throw new Error(`${where}: ③ の外で持ち上げが変わった`)
          if (s.unroll !== prev.unroll && s.stage !== 5 && prev.stage !== 5) throw new Error(`${where}: ⑤ の外で広げるが変わった`)
          if (s.upTo !== prev.upTo && s.stage !== 2 && prev.stage !== 2) throw new Error(`${where}: ② の外で経路が変わった`)
          if (prev.done && !s.done) throw new Error(`${where}: 終わった後に戻った`)
        }
        prev = s
      }
      if (!prev?.done) throw new Error(`${kind}: 終わらない`)
    }
  }
}
console.log('integralStory.test.ts: ok')
