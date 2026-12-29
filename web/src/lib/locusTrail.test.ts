// 軌跡の残像（文書 6 の L2）のテスト。npm test で実行する
import { addTrailPoint, PARAM_TRAIL_MAX, trailBands, type ParamTrail } from './locusTrail.ts'

function check(ok: boolean, what: string) {
  if (!ok) throw new Error(what)
}

// 点を足す: 同じ媒介変数の値は足さない（ほかのスライダーだけが動いた）
let t: ParamTrail | undefined
let r = addTrailPoint(t, [1, 0, 0, 0], 'a')
check(r.added && r.trail.values.length === 1, '1 つ目を足す')
t = r.trail
r = addTrailPoint(t, [1.5, 0, 0, 0], 'a')
check(!r.added && r.trail.values.length === 1, '同じ媒介変数の値は足さない')
r = addTrailPoint(t, [0, 1, 0, 0.5], 'a')
check(r.added && r.trail.points.join() === '1,0,0,0,1,0', '2 つ目を足す')
// 座標が有限でない・今の点が無いものは足さない
check(!addTrailPoint(t, [NaN, 0, 0, 1], 'a').added, 'NaN は足さない')
check(!addTrailPoint(t, [], 'a').added, '今の点が無い')
// 回転などが変わったら初めから
r = addTrailPoint(t, [2, 2, 0, 0.7], 'b')
check(r.added && r.trail.values.length === 1 && r.trail.key === 'b', 'key が変わったら初めから')

// 上限を超えたら古いものから捨てる
let long: ParamTrail | undefined
for (let k = 0; k < PARAM_TRAIL_MAX + 25; k++) long = addTrailPoint(long, [k, 0, 0, k], 'a').trail
check(long!.values.length === PARAM_TRAIL_MAX && long!.values[0] === 25 && long!.points[0] === 25, '上限')

// 段に分ける: すべての点が古い順に入り、新しい段ほど濃い
const bands = trailBands(long!)
check(bands.length === 4, '段の数')
check(bands.reduce((n, b) => n + b.positions.length / 3, 0) === PARAM_TRAIL_MAX, 'すべての点を含む')
check(bands[0].positions[0] === 25 && bands[3].positions[bands[3].positions.length - 3] === PARAM_TRAIL_MAX + 24, '古い順')
check(bands.every((b, i) => i === 0 || b.opacity > bands[i - 1].opacity), '新しい段ほど濃い')
// 点が段の数より少なければ段を減らす（空の段を作らない）
const few = trailBands({ key: '', points: [0, 0, 0, 1, 1, 1], values: [0, 1] })
check(few.length === 2 && few.every((b) => b.positions.length === 3), '少ない点')
check(trailBands({ key: '', points: [], values: [] }).length === 0, '点が無い')

console.log('locusTrail: ok')
