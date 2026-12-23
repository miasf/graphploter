// sampleClash.ts のテスト（#280）。実行: npm test
import { clashNotice, nameClashes, savePendingSample, sliderKey, takePendingSample } from './sampleClash.ts'
import type { Sample } from './samples.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const names = (defs: string[], params: string[] = [], key = 'k') => ({ defs: new Set(defs), params: new Map(params.map((p) => [p, key])) })

// せん断（a・A）の後に回転（b・A）: A がぶつかる
check('定義どうし', nameClashes(names(['A'], ['a']), names(['A'], ['b'])), ['A'])
check('ぶつからない', nameClashes(names(['A'], ['a']), names(['B'], ['b'])), [])
check('値も範囲も同じパラメータどうしは共有する', nameClashes(names([], ['a']), names([], ['a'])), [])
check('値か範囲の違うパラメータどうし', nameClashes(names([], ['a', 'b'], '前'), names([], ['b', 'c'], '後')), ['b'])
{
  const s = { min: 0, max: 3, complex: false, stack: false }
  check('空白だけの違いは同じ', sliderKey('a = 1', s) === sliderKey('a=1', { ...s }), true)
  check('値が違う', sliderKey('a=1.2', s) === sliderKey('a=1', s), false)
  check('範囲が違う', sliderKey('a=1', s) === sliderKey('a=1', { ...s, max: 4 }), false)
  check('刻みが違う', sliderKey('a=1', s) === sliderKey('a=1', { ...s, stepExpr: '1', step: 1 }), false)
  check('範囲を書かなければ −10〜10', sliderKey('a=1') === sliderKey('a=1', { min: -10, max: 10, complex: false, stack: false }), true)
}
check('定義とパラメータ', nameClashes(names([], ['A']), names(['A'])), ['A'])
check('パラメータと定義', nameClashes(names(['a']), names([], ['a'])), ['a'])
check('範囲の欄の中身が違う', nameClashes(names([]), names([]), { D: 'x^2+y^2\\le1' }, { D: '0\\le x\\le1' }), ['D'])
check('範囲の欄の中身が同じ・今は空', nameClashes(names([]), names([]), { D: 'x^2+y^2\\le1', E: ' ' }, { D: 'x^2+y^2\\le1', E: 'x\\le1' }), [])
check('知らせ', clashNotice(['A']), '名前（A）が前のグラフとぶつかるので、新しいグラフで開きました。前のグラフは「グラフ」の一覧に残っています')
check('5 つ以上は「など」', clashNotice(['A', 'B', 'C', 'D', 'E']).startsWith('名前（A・B・C・D など）が'), true)

// 読み込み直しをまたいで、1 回だけ取り出す
{
  const map = new Map<string, string>()
  const store = {
    getItem: (k: string) => map.get(k) ?? null,
    setItem: (k: string, v: string) => void map.set(k, v),
    removeItem: (k: string) => void map.delete(k),
  } as Storage
  const sample: Sample = { label: '回転', items: [{ latex: 'b=2.6', param: 'b' }] }
  const none = () => undefined
  check('しまえる', savePendingSample(store, sample, ['A'], false), true)
  check('取り出す', takePendingSample(store, none), { sample, names: ['A'] })
  check('2 回目は無い', takePendingSample(store, none), null)
  // 用意したサンプルは名前だけしまい、読み込み直した後に探す（∞ の値などを JSON で変えない）
  const builtin: Sample = { label: '回転', items: [{ latex: 'b=2.6', param: 'b', options: { slider: { min: -Infinity, max: 3, complex: false, stack: false } } }] }
  savePendingSample(store, builtin, ['A'], true)
  check('名前だけ', map.get('graphploter.pendingSample'), JSON.stringify({ label: '回転', names: ['A'] }))
  check('名前で探す', takePendingSample(store, (l) => (l === '回転' ? builtin : undefined))?.sample === builtin, true)
  savePendingSample(store, builtin, ['A'], true)
  check('見つからなければ null', takePendingSample(store, none), null)
  map.set('graphploter.pendingSample', '{壊れた')
  check('読めなければ null', takePendingSample(store, none), null)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('sampleClash.ts: すべて成功')
