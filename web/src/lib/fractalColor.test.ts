// フラクタルの色の付け方（文書 3 の F8。fractalColor.ts）のテスト: 配色の表・写し方・保存の形・自分の配色の棚。実行: npm test
import {
  ESCAPE_PALETTE,
  PALETTE_PRESETS,
  PALETTE_STORE_KEY,
  hueRing,
  linearToSrgb,
  loadPalettes,
  lutData,
  lutFills,
  needsPaint,
  paintLook,
  paletteStops,
  pointColors,
  removePalette,
  savePalette,
  savedPalette,
  shadeRecord,
  srgbToLinear,
  stopsColor,
} from './fractalColor.ts'
import { savedFractal } from './fractalStyle.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}
function near(name: string, got: number, want: number, tol = 1e-6) {
  if (!(Math.abs(got - want) <= tol)) {
    failed++
    console.error(`✗ ${name}: ${got}（期待 ${want} ± ${tol}）`)
  }
}

// 用意した配色: 12 個ほど・名前と id は重ならない・止まりは使える形
check('用意した配色の数（値の色と同じ一覧にした）', PALETTE_PRESETS.length, 27)
check('id は重ならない', new Set(PALETTE_PRESETS.map((p) => p.id)).size, PALETTE_PRESETS.length)
for (const p of PALETTE_PRESETS) check(`止まりの形 ${p.id}`, paletteStops(p.stops)?.length, p.stops.length)
// 淡い青（Nova の図）は 紺 → 水色 → 白 → 淡い黄
check('淡い青の止まり', PALETTE_PRESETS.find((p) => p.id === 'paleblue')?.stops.map((s) => s[1]), ['#1f3366', '#5aa8e0', '#ffffff', '#f4f7a8'])

// 色の変換は往復で戻る
for (const v of [0, 0.02, 0.2, 0.5, 1]) near(`sRGB の往復 ${v}`, linearToSrgb(srgbToLinear(v)), v, 2e-4)

// 配色の表: 色相の環の行は今までの色（fPalette の式）そのもの（3D・敷き詰め・IFS・点の群の既定の見た目は変わらない）。
// 2D の脱出時間の図の既定は 2026-12-11 に紺と橙（ESCAPE_PALETTE）に変えた（利用者が決めた。前の既定の色相の環はマンデルブロ集合の外側がほぼ黄色）
{
  check('2D の脱出時間の図の既定は紺と橙', ESCAPE_PALETTE, 'classic')
  check('紺と橙は循環する（両端が同じ紺）', [PALETTE_PRESETS.find((p) => p.id === 'classic')?.stops[0][1], PALETTE_PRESETS.find((p) => p.id === 'classic')?.stops.at(-1)?.[1]], ['#000764', '#000764'])
  check('脱出時間の図の主の配色の既定を渡せる', lutFills(undefined, 'escape', ESCAPE_PALETTE)[0], { spec: 'classic' })
  const e = lutData(undefined, 'escape', ESCAPE_PALETTE)
  // 遠くの点（ν = 2〜6・周期 32 → t = 0.06〜0.19）は紺〜青（青が赤・緑より強い）。前の色相の環では黄色（赤・緑が強い）
  for (const t of [0.06, 0.12, 0.19]) {
    const i = Math.round(t * 255)
    const [r, g, b] = [e[i * 4], e[i * 4 + 1], e[i * 4 + 2]]
    check(`紺と橙の t = ${t} は青系`, b > r && b > g, true)
  }
  const data = lutData(undefined, 'escape')
  for (const i of [0, 42, 85, 128, 200, 255]) {
    const want = hueRing(i / 255)
    for (let c = 0; c < 3; c++) near(`色相の環 ${i}・${c}`, data[i * 4 + c], want[c], 1e-6)
  }
  // 内側（行 1）と決まらない点（行 3）は内側の色（既定は黒）
  check('内側の行は黒', Array.from(data.slice(256 * 4, 256 * 4 + 3)), [0, 0, 0])
  check('決まらない点の行は黒', Array.from(data.slice(3 * 256 * 4, 3 * 256 * 4 + 3)), [0, 0, 0])
}
// 止まりの間は sRGB で直線につなぐ
check('止まりの真ん中', stopsColor([[0, '#000000'], [1, '#ffffff']], 0.5), [0.5, 0.5, 0.5])
check('止まりの外は端の色', stopsColor([[0.2, '#ff0000'], [0.8, '#0000ff']], 0.1), [1, 0, 0])
// 領域ごとの配色の既定: ニュートン法・収束は 発散 = 虹・ほかの軌道 = 白黒・根 = 主の配色・収束しない点 = 内側の色
check('ニュートン法の行の既定', lutFills({ palette: 'sea', inside: '#112233' }, 'newton'), [{ spec: 'rainbow' }, { spec: 'gray' }, { spec: 'sea' }, { solid: '#112233' }])
check('脱出時間の内側を値で塗るときは主の配色', lutFills({ palette: 'fire', inner: 'arg' }, 'escape')[1], { spec: 'fire' })
check('脱出時間の内側が単色なら内側の色', lutFills({ palette: 'fire' }, 'escape')[1], { solid: '#000000' })

// 広げた塗り方（#define F_PAINT）が要るか
check('既定は要らない', needsPaint(undefined, 'escape'), false)
check('RGB の周期は要らない', needsPaint({ outer: 'rgb' }, 'escape'), false)
check('配色・写し方だけなら要らない', needsPaint({ palette: 'fire', log: true, steps: 4, outline: 0.5 }, 'escape'), false)
check('罠は要る', needsPaint({ outer: 'trap' }, 'escape'), true)
check('内側の周期は要る', needsPaint({ inner: 'period' }, 'escape'), true)
check('収束の回数は要る', needsPaint({ speed: true }, 'newton'), true)
check('ニュートン法の段の輪郭は要る（ν₁）', needsPaint({ outline: 0.3 }, 'newton'), true)

// 写し方の値: 上限は置かない（段の数・周期・帯の数）
{
  const l = paintLook({ steps: 1e6, period: 1e7, bands: 1e5, reverse: true, clamp: true, log: true, rgb: [1, 5, 9], trap: 'cross', trapPoint: [0.5, -1] })
  check('段の数に上限なし', l.steps, 1e6)
  check('周期に上限なし', l.period, 1e7)
  check('帯の数に上限なし', l.bands, 1e5)
  check('逆・端で止める・対数のビット', l.bits, 7)
  check('RGB の倍率', l.rgb, [1, 5, 9])
  check('罠の形と点', [l.trapShape, l.trapPoint], [3, [0.5, -1]])
  check('罠の点の既定は計算エンジンの値', paintLook({}, [0.1, 0.2]).trapPoint, [0.1, 0.2])
  check('罠の点の既定が無ければ 0', paintLook({}).trapPoint, [0, 0])
}

// 記録 → 色（GLSL の fShade と同じ式）
{
  const data = lutData(undefined, 'escape')
  const l = paintLook(undefined)
  // 回数 ν = 8・周期 32 → t = 0.25 の色相の環
  const c = shadeRecord([0, 8, 0, 0], l, data, false, false)
  const want = hueRing(0.25)
  for (let k = 0; k < 3; k++) near(`回数の色 ${k}`, c[k], want[k], 2e-3)
  check('内側は内側の色', shadeRecord([1, -1, 0, 0], l, data, false, false), [0, 0, 0])
  for (const inner of ['modulus', 'arg'] as const) {
    const style = { inner, insidePalette: 'gray' as const }
    const look = paintLook(style)
    const lut = lutData(style, 'escape')
    const direct = shadeRecord([1, -1, 0.75, 0], look, lut, false, true)
    check(inner + ' の色は深い拡大でも同じ', shadeRecord([1, -1, 0.75, 1], look, lut, false, false), direct)
    check(inner + ' 未計算の画素を最終値と区別', shadeRecord([1, -1, 0, 0], look, lut, false, false), [0, 0, 0])
  }
  // 端で止める + 段 4: t = 0.6 → 段 2/3
  const g = lutData({ palette: 'gray' }, 'escape')
  const s = shadeRecord([0, 0.6 * 32, 0, 0], paintLook({ palette: 'gray', clamp: true, steps: 4 }), g, false, false)
  near('段 4・端で止める', linearToSrgb(s[0]), 2 / 3, 3e-3)
  // 逆
  const r = shadeRecord([0, 0.25 * 32, 0, 0], paintLook({ palette: 'gray', reverse: true }), g, false, false)
  near('逆', linearToSrgb(r[0]), 0.75, 3e-3)
  // 対数の目盛り: ν = 周期 → t = 1（端で止める）
  const lg = shadeRecord([0, 32, 0, 0], paintLook({ palette: 'gray', log: true, clamp: true }), g, false, false)
  near('対数の目盛り', linearToSrgb(lg[0]), 1, 3e-3)
  // RGB の周期: ν = 周期/4 → 赤の u = 0.25 → 4u(1−u) = 0.75
  const rgb = shadeRecord([0, 8, 0, 0], paintLook({ outer: 'rgb' }), data, false, false)
  near('RGB の周期の赤', linearToSrgb(rgb[0]), 0.75, 1e-4)
  // 広げた塗り方で無い材質では、罠を選んでも回数で塗る（予備の画像）
  check('予備の画像は回数', shadeRecord([0, 8, 0.3, 0], paintLook({ outer: 'trap' }), data, false, false), shadeRecord([0, 8, 0.3, 0], l, data, false, false))
  // 段の輪郭: 整数の所を暗くする
  const e0 = shadeRecord([0, 8, 0, 0], paintLook({ outline: 1 }), data, false, false)
  check('輪郭の上は黒', e0, [0, 0, 0])
  // ニュートン法: 根の色 × 明るさ（ν = 0 なら 1 倍）
  const nd = lutData(undefined, 'newton')
  const root = shadeRecord([2, 0, 1, 0], paintLook(undefined), nd, true, false, [0, 1 / 3, 2 / 3])
  const hw = hueRing(1 / 3)
  for (let k = 0; k < 3; k++) near(`根の色 ${k}`, root[k], hw[k], 2e-3)
}

// 保存の形: 用意した配色は名前、自分の配色は中身（壊れた値は落とす）
check('用意した配色', savedPalette('fire'), 'fire')
check('知らない名前は落とす', savedPalette('nope'), undefined)
check('止まりが 1 個は落とす', savedPalette({ stops: [[0, '#000000']] }), undefined)
check('止まりは並べ替え・小文字・0〜1 に寄せる', savedPalette({ name: ' 私の ', stops: [[2, '#FFFFFF'], [-1, '#000000'], [0.5, 'red']] }), {
  name: '私の',
  stops: [
    [0, '#000000'],
    [1, '#ffffff'],
  ],
})
// 止まりの数に上限は置かない
check('止まり 1000 個', paletteStops(Array.from({ length: 1000 }, (_, k) => [k / 999, '#123456']))?.length, 1000)
// グラフの保存（savedFractal）に配色の中身と写し方が入る。既定は落とす
check(
  '保存: 色の付け方',
  savedFractal({ outer: 'trap', inner: 'period', palette: { name: 'a', stops: [[0, '#000000'], [1, '#ffffff']] }, log: true, steps: 5, outline: 0.4, trap: 'real', trapPoint: [1, 2], bands: 4, stripe: 5, rgb: [1, 2, 3] }),
  { outer: 'trap', inner: 'period', palette: { name: 'a', stops: [[0, '#000000'], [1, '#ffffff']] }, log: true, steps: 5, outline: 0.4, trap: 'real', trapPoint: [1, 2] },
)
check('保存: 色相の環も残す（脱出時間の図の既定は紺と橙なので、選んだ色相の環を開き直しても保つ）', savedFractal({ palette: 'hue' }), { palette: 'hue' })
check('保存: 使えない塗り方は落とす', savedFractal({ outer: 'x' as never, inner: 'y' as never }), undefined)

// 自分の配色の棚（localStorage の graphploter:palettes。文書 17 の graphploter:samples とぶつからない）
{
  const mem = new Map<string, string>()
  const store = { getItem: (k: string) => mem.get(k) ?? null, setItem: (k: string, v: string) => void mem.set(k, v) }
  check('鍵', PALETTE_STORE_KEY, 'graphploter:palettes')
  check('空の棚', loadPalettes(store), [])
  check('保存', savePalette({ name: '青', stops: [[0, '#000000'], [1, '#0000ff']] }, store), undefined)
  check('同じ名前は置き換え', savePalette({ name: '青', stops: [[0, '#000000'], [1, '#0000fe']] }, store), undefined)
  savePalette({ name: '赤', stops: [[0, '#000000'], [1, '#ff0000']] }, store)
  check('棚の中身', loadPalettes(store).map((p) => [p.name, p.stops[1][1]]), [['青', '#0000fe'], ['赤', '#ff0000']])
  check('止まり 1 個は保存しない', savePalette({ name: 'x', stops: [[0, '#000000']] }, store), '色の止まりが 2 個以上要ります')
  removePalette('青', store)
  check('消す', loadPalettes(store).map((p) => p.name), ['赤'])
  mem.set(PALETTE_STORE_KEY, '{壊れた')
  check('壊れた棚は空', loadPalettes(store), [])
  const full = { getItem: () => null, setItem: () => { throw new Error('QuotaExceededError') } }
  check('書けなければ理由', savePalette({ name: 'z', stops: [[0, '#000000'], [1, '#ffffff']] }, full), 'ブラウザに保存できませんでした（QuotaExceededError）')
}

// IFS の点の色（F8）: 色の位置を主の配色に写す（sRGB）。逆にすると 1 − s。保存に残る
{
  const c = pointColors(new Float32Array([0, 1, 0.5]), { palette: 'gray' })
  check('IFS の点の色の数', c.length, 9)
  near('白黒の 0 は黒', c[0], 0, 1e-3)
  near('白黒の 1 は白', c[3], 1, 1e-3)
  near('白黒の 0.5 は真ん中の灰色', c[6], 0.5, 0.01)
  const r = pointColors(new Float32Array([0]), { palette: 'gray', reverse: true })
  near('逆にすると 0 が白', r[0], 1, 1e-3)
  const h = pointColors(new Float32Array([0]), undefined)
  hueRing(0).forEach((v, k) => near(`配色が無ければ色相の環の 0 の色 ${k}`, h[k], linearToSrgb(v), 0.01))
  check('壊れた値は 0 の色', Array.from(pointColors(new Float32Array([NaN]), { palette: 'gray' })).map((v) => Math.round(v * 1000)), [0, 0, 0])
  check('点を配色で塗るは保存に残る', savedFractal({ ifsPaint: true, palette: 'fire' }), { palette: 'fire', ifsPaint: true })
  check('入れていなければ残さない', savedFractal({ ifsPaint: undefined }), undefined)
}

// 内側が単色なら、内側の配色を選んでいても内側の色（予備の画像・深い拡大で内側の塗り方を選んでいるとき。F8）
{
  const o = { inner: 'period' as const, inside: '#ff0000' }
  const data = lutData(o, 'escape')
  const l = paintLook(o)
  check('広げない材質の内側は単色の行', shadeRecord([1, -1, 3, 0], l, data, false, false).map((v) => Math.round(v * 1000) / 1000), [1, 0, 0])
}

if (failed) throw new Error(`fractalColor.test.ts: ${failed} 個の失敗`)
console.log('fractalColor.test.ts: 全部通った')
