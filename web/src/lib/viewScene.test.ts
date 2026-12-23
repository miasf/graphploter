// 分野ごとの見方の絵の、数の並びの計算（文書 25 の FV0b。views/sceneGeometry.ts・sceneColors.ts・graphShapes.ts）のテスト。実行: npm test
import { graphShapes, nearestFrame, valueAt } from './views/graphShapes.ts'
import { cellAt, cellText, insideTriangle, packSegments, pieceOf, playInterval, segmentDistance, segmentsBefore, smoothNormals, weldGroups } from './views/sceneGeometry.ts'
import { cellCss, copyStyle, cssOf, inkOn, paletteIndex, paletteTable, rgbOf, roleColor, sameStyle, sheetAlpha, toneColor, valueRange } from './views/sceneColors.ts'
import type { SceneCells } from './views/scene.ts'

let failures = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}: ${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}
const ok = (name: string, cond: boolean) => check(name, cond, true)

// 折れ線 → 線分
{
  const N = NaN
  const p = new Float32Array([0, 0, 0, 1, 0, 0, 2, 0, 0, N, N, N, 3, 0, 0, 4, 0, 0])
  const out = new Float32Array(30)
  check('NaN で切る', packSegments(p, 0, 6, out), 3)
  check('線分の中身', [...out.slice(0, 18)], [0, 0, 0, 1, 0, 0, 1, 0, 0, 2, 0, 0, 3, 0, 0, 4, 0, 0])
  check('見せる範囲だけ', packSegments(p, 1, 2, out), 1)
  check('範囲の線分', [...out.slice(0, 6)], [1, 0, 0, 2, 0, 0])
  check('終わりを超えない', packSegments(p, 4, 99, out), 1)
  const before = segmentsBefore(p)
  check('初めから c 個の線分の数', [...before], [0, 0, 1, 2, 2, 2, 3])
  for (let c = 0; c <= 6; c++) check(`詰め直した数と同じ（${c} 個）`, before[c], packSegments(p, 0, c, out))
  const col = new Float32Array(p.length).map((_, k) => k)
  const outCol = new Float32Array(30)
  packSegments(p, 4, 2, out, col, outCol)
  check('色も同じ順', [...outCol.slice(0, 6)], [12, 13, 14, 15, 16, 17])
}

// 面の向き: 直角に折れた 2 枚の三角形の、共有する辺では平均、離れた頂点では面の向き
{
  const p = new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1])
  const w = weldGroups(p)
  check('同じ場所の頂点は同じ組', [...w.group], [0, 1, 2, 0, 1, 3])
  const out = new Float32Array(18)
  smoothNormals(p, w, out)
  check('離れた頂点は面の向き', [...out.slice(6, 9)].map(Math.abs), [0, 0, 1])
  ok('共有する頂点は平均（長さ 1）', Math.abs(Math.hypot(out[0], out[1], out[2]) - 1) < 1e-6 && Math.abs(out[1]) > 0.5 && Math.abs(out[2]) > 0.5)
  // 回り方が逆の三角形が並んでも打ち消し合わない
  const q = new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 0, 1, 0])
  smoothNormals(q, weldGroups(q), out)
  ok('逆回りでも平らなら平ら', [0, 1, 2, 3, 4, 5].every((v) => Math.abs(Math.abs(out[3 * v + 2]) - 1) < 1e-6))
}

// 見た目の比べ方: 覚えるのは写し（行はその場で書き換わる）
{
  const item = { color: '#2d70b3', lineWidth: 3, opacity: 1, visible: true }
  const kept = copyStyle(item)
  ok('同じ見た目', sameStyle(kept, item))
  item.visible = false
  ok('その場で隠しても分かる', !sameStyle(kept, item))
}

// かたまりの番号・当たり判定
check('かたまりの番号', [0, 2, 3, 8, 9].map((v) => pieceOf([0, 3, 9], v)), [0, 0, 1, 1, 2])
check('かたまりの前', pieceOf([4], 1), -1)
check('線分までの距離', segmentDistance(1, 1, 0, 0, 2, 0), { d: 1, t: 0.5 })
check('長さ 0 の線分', segmentDistance(3, 4, 0, 0, 0, 0), { d: 5, t: 0 })
ok('三角形の中', insideTriangle(1, 1, [0, 0], [4, 0], [0, 4]) !== null)
check('三角形の外', insideTriangle(5, 5, [0, 0], [4, 0], [0, 4]), null)
check('つぶれた三角形', insideTriangle(1, 0, [0, 0], [2, 0], [4, 0]), null)

// マスの札
{
  const cells: SceneCells = {
    kind: 'class', w: 4, h: 3, rect: [5, 9, 0, 3], channels: 1, at: 0, n: 12, labels: ['余り 0', '余り 1'], numbers: true, texts: [],
    index: { first: [1, 1], right: [1, 0], up: [0, 1] },
  }
  check('左下のマス', cellAt(cells, 5.1, 0.1), 0)
  check('右上のマス', cellAt(cells, 8.9, 2.9), 11)
  check('外', [cellAt(cells, 4.9, 1), cellAt(cells, 6, 3.1)], [-1, -1])
  check('番号と値', cellText(cells, 9, 1), '(2, 3): 1（余り 1）')
  check('名前の無い番号', cellText({ ...cells, labels: [] }, 9, 1), '(2, 3): 1')
  check('字のあるマス', cellText({ ...cells, labels: [], texts: Array(12).fill('e') }, 0, NaN), '(1, 1): e')
  check('値の無いマス', cellText(cells, 0, NaN), null)
  check('単位の付いた値', cellText({ ...cells, kind: 'value', labels: [], index: null, unit: ' dB' }, 9, -19.1944), '−19.2 dB')
  check('番号の無い塗り', cellText({ ...cells, kind: 'value', index: null }, 0, -0.25), '−0.25')
  // 転置した表（右で j、下で i が増える）
  check('行列の並び', cellText({ ...cells, labels: [], index: { first: [3, 1], right: [0, 1], up: [-1, 0] } }, 5, 2), '(2, 2): 2')
}

// ▶ の間隔
check('少ないコマは 0.4 秒ずつ', playInterval(8), 400)
check('60 コマは全部で 6 秒', playInterval(60), 100)
ok('多いコマは画面の 1 コマずつ', Math.abs(playInterval(5000) - 1000 / 60) < 1e-9)

// 色
{
  const palette = ['#2d70b3', '#c74440', '#388c46', '#6042a6', '#fa7e19', '#1a9ea0']
  check('0 は行の色', cssOf(toneColor(0, rgbOf('#2d70b3'))), '#2d70b3')
  for (const row of palette) {
    const tones = [0, 1, 2, 3, 4].map((t) => cssOf(toneColor(t, rgbOf(row))))
    check(`${row}: 5 つの色が全部違う`, new Set(tones).size, 5)
  }
  const bg = rgbOf('#f7f7f4')
  const far = (role: 'main' | 'aux' | 'faint') => Math.hypot(...roleColor(role, 0, rgbOf('#2d70b3'), bg).map((v, k) => v - bg[k]))
  ok('本体 > 補助 > 前の段 の順に濃い', far('main') > far('aux') && far('aux') > far('faint') && far('faint') > 0.1)
  ok('結果の色は、橙の行でも違う', cssOf(roleColor('result', 0, rgbOf('#fa7e19'), bg)) !== cssOf(roleColor('result', 0, rgbOf('#2d70b3'), bg)))
  check('値の範囲', valueRange(null, 'value', [[1, NaN, 3], [-2]]), [-2, 3])
  check('0 が真ん中の範囲', valueRange(null, 'diverging', [[1, 3], [-2]]), [-3, 3])
  check('決まった範囲', valueRange([0, 5], 'value', [[9]]), [0, 5])
  check('値が無い', valueRange(null, 'value', [[NaN]]), [0, 1])
  const t = paletteTable('value', true)
  check('色の表の端と外', [0, 5, -1, NaN].map((v) => paletteIndex('value', t, [0, 5], v)), [0, 765, 0, -1])
  const c = paletteTable('class', false)
  check('番号は回る（負も）', [0, 1, 8, -1].map((v) => paletteIndex('class', c, [0, 1], v)), [0, 3, 0, 21])
  // 線の 2 色の真ん中は、白い背景で見える灰色
  const mid = paletteTable('diverging', true).slice(3 * 128, 3 * 128 + 3)
  ok('線の 0 の色は白くない', Math.max(...mid) < 0.5)
  check('0 の番号は薄い灰・0 の無い表の 1 つ目はふつうの色', [cellCss({ kind: 'class', labels: ['0', '1'] }, 0), cellCss({ kind: 'class', labels: ['入らない', '入る'] }, 0), cellCss({ kind: 'class', labels: ['−1', '1'] }, 0) === cellCss({ kind: 'class', labels: ['0', '1'] }, 0)], ['#dbdbdb', '#dbdbdb', false])
  check('明るいマスの字は黒・暗いマスは白', [inkOn('class', 3, [0, 1])[0] < 0.5, inkOn('class', 7, [0, 1])[0] > 0.5], [true, true])
}

// 小さなグラフ
{
  const g = graphShapes([0, 1, 2, 3], [[0, 1, NaN, 2]], [false, false], 106, 72)
  check('値の無い所で切る（1 点だけも見える）', (g.lines[0].match(/M/g) ?? []).length, 2)
  check('0 の線', g.zeroY, 66)
  check('範囲', [g.x, g.y], [[0, 3], [0, 2]])
  check('横の端', [g.px(0), g.px(3)], [3, 103])
  const far = graphShapes([0, 1], [[100, 101]], [false, false], 100, 72)
  check('0 から離れた値は、値の所だけ', [far.y, far.zeroY], [[100, 101], null])
  const near = graphShapes([0, 1], [[1, 5]], [false, false], 100, 72)
  check('0 に近ければ 0 まで', near.y, [0, 5])
// 保存量のわずかな揺れ（0.05 %）は、大きな変化に見せない
  const kept = graphShapes([0, 1], [[7.772, 7.768]], [false, false], 100, 72)
  if (Math.abs(kept.py(7.772)! - kept.py(7.768)!) > 1) throw new Error('保存量の揺れが大きく見える')
    const flat = graphShapes([0, 1], [[2, 2]], [false, false], 100, 72)
  ok('同じ値だけでも線が真ん中に', !!flat.y && flat.y[0] < 2 && flat.y[1] > 2)
  const log = graphShapes([1, 10, 100], [[1, 0.1, 0]], [true, true], 106, 72)
  ok('対数: 0 の点は書かない', !log.lines[0].includes('NaN') && (log.lines[0].match(/L/g) ?? []).length === 1)
  ok('対数の横は等間隔', Math.abs(log.px(10)! - 53) < 1e-9)
  const none = graphShapes([0, 1], [[NaN, NaN]], [false, false], 100, 72)
  check('値が無ければ空', [none.lines, none.y], [[''], null])
  const many = Array.from({ length: 100000 }, (_, k) => k)
  const wave = many.map((k) => Math.sin(k / 50))
  ok('多い点は画素ごとに', graphShapes(many, [wave], [false, false], 300, 72).lines[0].length < 20000)
  check('今の値', [valueAt([0, 1, 2], [0, 10, NaN], 0.5), valueAt([0, 1, 2], [0, 10, NaN], 1), valueAt([0, 1, 2], [0, 10, NaN], 1.5), valueAt([0, 1], [0, 1], 5)], [5, 10, null, null])
  check('いちばん近いコマ', [nearestFrame([0, 0.5, 1], 0.6), nearestFrame([0, 0.5, 1], 9)], [1, 2])
}

// 重なる面（平行な面の列。文書 26 の SN5a）: 1 枚なら役目の濃さのまま、21 枚が全部重なっても 0.6 で止まり、1 枚が役目の濃さを超えない
{
  ok('面 1 枚', sheetAlpha(0.35, 1) === 0.35)
  ok('面 21 枚', Math.abs(1 - (1 - sheetAlpha(0.35, 21)) ** 21 - 0.6) < 1e-12)
  ok('面 2 枚は超えない', sheetAlpha(0.35, 2) === 0.35)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('viewScene: すべて成功')
