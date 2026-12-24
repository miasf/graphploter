// サンプルを開いたときの表示範囲（文書 38 の D9）のテスト。実行: npm test
import { fitsNow, sampleBox } from './sampleRange.ts'
import { SAMPLE_GROUPS } from './samples.ts'

let failures = 0
function check(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.error(`NG  ${what}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const box = (half: number, xy?: [number, number, number, number]) => sampleBox({ half, xy })
const screen = (w: number, h: number) => ({ xmin: -w, xmax: w, ymin: -h, ymax: h })

check('範囲', box(3, [0, 4, -1, 1]), { xmin: 0, xmax: 4, ymin: -1, ymax: 1, zmin: -3, zmax: 3 })
// 3D: 縦も見る
check('同じ', fitsNow(box(3), box(3)), true)
check('少し小さい', fitsNow(box(2.5), box(4)), true)
check('はみ出す', fitsNow(box(4), box(3)), false)
check('わずかなはみ出し', fitsNow(box(3.1), box(3)), true)
check('小さすぎる', fitsNow(box(1), box(4)), false)
check('3D 平たい箱の中', fitsNow(box(2.5), { ...box(10), zmin: -4, zmax: 4 }), false)
check('縦だけはみ出す', fitsNow({ ...box(2), zmax: 9 }, box(3)), false)
// 2D: 画面だけを見る（縦の範囲は見ない）。横長の画面では、入る向きのうち大きいほうの割合で
check('2D', fitsNow({ ...box(2), zmax: 9 }, screen(6, 4)), true)
check('2D 小さい', fitsNow(box(1), screen(6, 4)), false)
check('2D 片側に寄る', fitsNow(box(3, [2, 7, -1, 1]), screen(6, 4)), false)
check('2D 移動した先', fitsNow(box(2), { xmin: 10, xmax: 16, ymin: 0, ymax: 4 }), false)
// どの例も、自分の範囲なら合う
for (const s of SAMPLE_GROUPS.flatMap((g) => g.samples)) if (s.view && !fitsNow(sampleBox(s.view), sampleBox(s.view))) check(s.label, false, true)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('sampleRange: すべて成功')
