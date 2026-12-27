// motionQuality.ts のテスト。実行: npm test
import { KEEP_FULL_TRIANGLES, MotionQuality, fractalSampleCount, motionModeOf, pickLod, stageList } from './motionQuality.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

/** 基準の画素密度 2、三角形 10 万個（粗い版あり）の場面で操作を始めたもの（下げ方を試すので「軽さ優先」） */
function start(): MotionQuality {
  const q = new MotionQuality()
  q.setMode('light')
  q.setScene(2, 100_000, true)
  q.begin()
  return q
}
/** dt の1コマを n 回数え、各コマの後の段階を返す（dt が関数なら、今の段階から1コマの時間を決める） */
function run(q: MotionQuality, dt: number | ((level: number) => number), n: number): number[] {
  const levels: number[] = []
  for (let k = 0; k < n; k++) {
    q.frame(typeof dt === 'number' ? dt : dt(q.level))
    levels.push(q.level)
  }
  return levels
}
/** 段階を 1 つ下げるごとに 1 コマの時間が縮む端末（画素密度で重い場面） */
const helps = (level: number) => 60 / (1 + level)

// 段階の一覧
// 重い面の粗い版を、画素密度より先にする
check('基準 2 の段階', stageList(2, true).map((s) => [s.lod, s.ratio]), [
  [false, 2], [true, 2], [true, 1.5], [true, 1], [true, 0.75], [true, 0.55], [true, 0.4], [true, 0.3],
])
check('基準 1 では同じ描き方の段階をまとめる', stageList(1, true).length, 6)
check('粗い版が無ければ画素密度だけ', stageList(1, false).map((s) => s.ratio), [1, 0.75, 0.55, 0.4, 0.3])
check('軽さ優先: 光線の面はどの段階でも動かしている間は軽く', stageList(2, true, 'light').every((s) => s.ray), true)
// 2D の脱出時間の図の画素の中の点（Q10 の後に利用者が決めた）: keep では遅いときの段階だけ 1 点、止まっていれば 4 点、full は下げない
{
  const keep = stageList(1, false, 'keep', true)
  check('脱出時間の図: keep の段階 0 は動かしても 4 点', fractalSampleCount(true, keep[0]), 4)
  check('脱出時間の図: keep の遅いときの段階は 1 点', fractalSampleCount(true, keep[1]), 1)
  check('脱出時間の図: 止まっていれば 4 点', fractalSampleCount(false, keep[1]), 4)
  check('脱出時間の図: light は動かしている間 1 点', stageList(1, false, 'light', true).map((s) => fractalSampleCount(true, s)).every((n) => n === 1), true)
  check('脱出時間の図: full は下げない', stageList(1, false, 'full', true).map((s) => fractalSampleCount(true, s)), [4])
}
// くっきり（既定。2026-12-08）: 画素密度も粗い版も使わない。光線の面がある場面だけ、光線を軽くする段階が 1 つ
check('くっきり: 光線の面が無ければ段階 0 だけ', stageList(2, true, 'keep'), [{ lod: false, ratio: 2, ray: false }])
check('くっきり: 光線の面があれば光線だけ軽く', stageList(2, true, 'keep', true), [{ lod: false, ratio: 2, ray: false }, { lod: false, ratio: 2, ray: true }])
check('常にそのまま: 段階 0 だけ（光線も軽くしない）', stageList(2, true, 'full', true), [{ lod: false, ratio: 2, ray: false }])
check('既定はくっきり', new MotionQuality().mode, 'keep')
check('前の設定の名前は読まない（auto・sharp はくっきり）', ['auto', 'sharp', null, 'light', 'full'].map(motionModeOf), ['keep', 'keep', 'keep', 'light', 'full'])

// 最初の 2 コマは数えない（止まっている間の重い描画の時間が入るので、それで画素密度を下げない）
{
  const q = start()
  q.frame(500)
  q.frame(400)
  check('最初の 2 コマ（500・400 ms）の後も 16.7 ms なら段階 0', Math.max(...run(q, 16.7, 60)), 0)
}
// forget: 覚えた段階を捨てる（重い式を隠したとき）
{
  const q = start()
  run(q, helps, 40)
  check('遅い操作で段階が下がる', q.level > 0, true)
  q.end()
  q.forget()
  q.begin()
  check('forget の後の操作は段階 0 から', q.level, 0)
  const r = start()
  run(r, helps, 40)
  r.end()
  r.begin()
  check('forget しなければ、覚えた段階から', r.level > 0, true)
}
// (a) 16.7 ms が続けば、段階 0 のまま
{
  const q = start()
  check('(a) 60 コマ/秒なら段階 0', Math.max(...run(q, 16.7, 300)), 0)
}

// (b) 下げるたびに速くなる端末では、8 コマ以内に1段下がり、60 コマ/秒になるまで下がり続ける
{
  const q = start()
  const levels = run(q, helps, 120)
  check('(b) 8 コマ以内に下がる', levels.slice(0, 8).some((l) => l >= 1), true)
  check('(b) 間に合う段階まで下がる', helps(levels[levels.length - 1]) <= 1.3 * 16.7, true)
}

// (b2) 下げても速くならない（40 ms のまま）なら、元に戻して、その操作の間はもう下げない（ぼやけさせても得が無い）
{
  const q = start()
  const levels = run(q, 40, 120)
  check('(b2) 一度は下げてみる', levels.slice(0, 8).some((l) => l >= 1), true)
  check('(b2) 戻して、もう下げない', levels.slice(30).every((l) => l === 0), true)
  // 次の操作では、また試す
  q.end()
  q.begin()
  check('(b2) 次の操作でまた試す', run(q, 40, 8).some((l) => l >= 1), true)
}

// (b3) 画質の設定: くっきりなら遅くても画素密度・粗い版は使わず、光線の面だけを軽くする。常にそのままなら何も下げない
{
  const q = new MotionQuality()
  q.setScene(2, 1_000_000, true)
  q.begin()
  run(q, helps, 120)
  check('(b3) くっきり・光線の面なし: 遅くてもそのまま', q.stage, { lod: false, ratio: 2, ray: false })
  q.end()
  q.setScene(2, 1_000_000, true, true)
  q.begin()
  run(q, 16.7, 120)
  check('(b3) くっきり・光線の面あり: 間に合う間は光線も軽くしない', q.stage, { lod: false, ratio: 2, ray: false })
  q.end()
  q.begin()
  run(q, helps, 120)
  check('(b3) くっきり・光線の面あり: 遅ければ光線だけ軽く', q.stage, { lod: false, ratio: 2, ray: true })
  q.end()
  q.setMode('full')
  q.begin()
  run(q, helps, 120)
  check('(b3) 常にそのまま', q.stage, { lod: false, ratio: 2, ray: false })
}

// (c) 下げた後に 16.7 ms が 45 コマ続くと、1段戻る
// （遅いコマが終わった直後は、ならした時間がまだ遅いので、もう1段下がることがある。下げて効いたかを確かめる間も含めて、落ち着くまで 20 コマ待つ）
function lowered(): MotionQuality {
  const q = start()
  run(q, 40, 6)
  run(q, 16.7, 20)
  return q
}
{
  const q = lowered()
  const low = q.level
  check('(c) 下がっている', low >= 1, true)
  const levels = run(q, 16.7, 45)
  check('(c) 30 コマ目までは戻らない', levels.slice(0, 30).every((l) => l === low), true)
  check('(c) 1段戻る', levels[levels.length - 1], low - 1)
}

// (d) 戻した直後に 40 ms になると元に戻り、その操作の間はもう戻さない
{
  const q = lowered()
  const low = q.level
  run(q, 16.7, 45)
  check('(d) 戻した', q.level, low - 1)
  run(q, 40, 4)
  check('(d) 元の段階に下げる', q.level, low)
  check('(d) もう戻さない', Math.min(...run(q, 16.7, 300)), low)
}

// (e) 次の操作は、前の操作が終わった段階から始まる
{
  const q = start()
  run(q, 40, 6)
  const low = q.level
  q.end()
  q.begin()
  check('(e) 前の段階から始まる', q.level, low)
  // 図形が差し替わって三角形が2倍以上変わったら、1つ上げてから始める
  q.end()
  q.setScene(2, 250_000, true)
  q.begin()
  check('(e) 図形が変わったら1つ上げる', q.level, low - 1)
}

// 粗い版にする面: 重い面だけ（細かいままの合計が KEEP_FULL_TRIANGLES 以下になるまで、多い順に）
check('(f) 1 つだけ重い式', pickLod([1_500_000, 13_000, 40_000], [true, true, false]), [true, false, false])
check('(f) 重い式が 2 つ', pickLod([400_000, 13_000, 300_000], [true, true, true]), [true, false, true])
check('(f) 軽い場面は粗くしない', pickLod([KEEP_FULL_TRIANGLES - 1, 0], [true, true]), [false, false])
check('(f) 粗い版の無い面は飛ばす', pickLod([900_000, 200_000], [false, true]), [false, true])

// 光線を軽くしても遅い式は、動かしている間だけメッシュの面（描画の監査 P2）
{
  const run = (ms: (k: number, mesh: boolean) => number, hasMesh = true) => {
    const q = new MotionQuality()
    q.setScene(1, 100_000, false, true, hasMesh)
    q.setRayCost(40)
    q.begin()
    for (let k = 0; k < 90; k++) q.frame(ms(k, !!q.stage.mesh))
    return q
  }
  check('(h) 遅ければメッシュの面で見せる', run((_, mesh) => (mesh ? 17 : 60)).stage.mesh, true)
  check('(h) 30 コマ/秒に届いていれば光線のまま', run((_, mesh) => (mesh ? 17 : 27)).stage.mesh, undefined)
  // 3 コマに 1 回だけ止まる式は、平均や最小では見落とす
  check('(h) ときどき止まる式も、遅い側で決める', run((k, mesh) => (mesh ? 17 : k % 3 === 0 ? 70 : 17)).stage.mesh, true)
  check('(h) たまに 1 コマ遅いだけなら替えない', run((k, mesh) => (mesh ? 17 : k % 30 === 0 ? 90 : 17)).stage.mesh, undefined)
  check('(h) 替えても速くならなければ光線に戻す', run(() => 60).stage.mesh, undefined)
  check('(h) メッシュに面の無い式は替えない', run(() => 60, false).stage.mesh, undefined)
  const q = run((_, mesh) => (mesh ? 17 : 60))
  q.end()
  q.begin()
  check('(h) 次に動かすときは初めからメッシュ', q.stage.mesh, true)
}

// 段階の一覧（?bench=1 の Q10 の記録が読む）: 場面に合わせた stageList と同じ。keep で光線の面があれば 2 段（そのまま・光線を軽く）
{
  const q = new MotionQuality()
  q.setScene(1, 50_000, false, true)
  check('(g) keep・光線の面あり', q.allStages, stageList(1, false, 'keep', true))
  check('(g) keep・光線の面あり は 2 段', q.allStages.length, 2)
  q.setScene(1, 50_000, false, false)
  check('(g) keep・光線の面なし は 1 段', q.allStages.length, 1)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('motionQuality.ts: すべて成功')
