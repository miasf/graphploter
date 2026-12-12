// deepView.ts のテスト（文書 3 の K1。深い拡大の表示の状態）
// - 幅 10⁻¹² を境に入り、10⁻¹⁰ を境に出る。間を空けているので、10⁻¹¹ の所で 100 回拡大縮小しても切り替わりは 0 回
// - 移動・拡大で中心の文字列が正しく変わり、置き直しで画面の絵（長方形）が動かない
// - 目盛りの数字（中心からのずれ）・幅の文字・保存の形
// 中心を動かす計算は、計算エンジンの deep_move の代わりに BigInt の 10 進の計算で同じ決まり（小数点以下 = 幅の位 + 6 桁・末尾の 0 を消す）
import { deepAbs, deepStep, deepTickText, deepWidthText, deepZoomLimits, nextDeep, rebasePoint, rebaseRect, savedDeep, widthParts, type DeepFrame, type DeepRect, type MoveCenter } from './deepView.ts'

function ok(cond: boolean, msg: string) {
  if (!cond) throw new Error(msg)
}
function near(a: number, b: number, tol: number, msg: string) {
  ok(Math.abs(a - b) <= tol, `${msg}: ${a} と ${b}`)
}

/** 10 進の文字列 → 10^d 倍の整数（はみ出した桁は四捨五入） */
function scaled(s: string, d: number): bigint {
  const neg = s.startsWith('-')
  const [i, f = ''] = s.replace(/^[+-]/, '').split('.')
  const digits = (f + '0'.repeat(d + 1)).slice(0, d + 1)
  const v = (BigInt(i || '0') * 10n ** BigInt(d + 1) + BigInt(digits) + 5n) / 10n
  return neg ? -v : v
}
/** 10^d 倍の整数 → 10 進の文字列（末尾の 0 を消す） */
function text(v: bigint, d: number): string {
  const neg = v < 0n
  const a = (neg ? -v : v).toString().padStart(d + 1, '0')
  const s = d > 0 ? `${a.slice(0, -d)}.${a.slice(-d)}`.replace(/0+$/, '').replace(/\.$/, '') : a
  return neg && s !== '0' ? `-${s}` : s
}
let moves = 0
const move: MoveCenter = (re, im, wm, we, dx, dy) => {
  moves++
  const p = Math.floor(Math.log10(wm)) + we
  const d = Math.max(0, 6 - p)
  const off = (t: number) => BigInt(Math.round(t * wm * 1e6)) * 10n ** BigInt(d - 6 + we)
  return [text(scaled(re, d) + off(dx), d), text(scaled(im, d) + off(dy), d)]
}

const rect = (cx: number, cy: number, w: number): DeepRect => ({ x0: cx - w / 2, x1: cx + w / 2, y0: cy - (w * 0.75) / 2, y1: cy + (w * 0.75) / 2 })

// GPU の座標精度が落ちる前に入り、同じ幅で判定し直しても戻らない。
{
  const v = rect(-0.75, 0.1, 1e-3)
  const s = deepStep(null, v, true, move, true)
  ok(s.change === 'enter', 'GPU では CPU 画像に切り替わる前に入る')
  ok(deepStep(null, v, true, move).change === null, 'CPU では従来の幅で入る')
  ok(deepStep(s.frame, rebaseRect(v, s.rebase!), true, move, true).change === 'move', '同じ幅では戻らない')
  ok(deepStep(s.frame, rect(0, 0, 4e-3 / 10 ** s.frame!.k), true, move, true).change === 'exit', '十分縮小すると戻る')
  ok(deepStep(null, rect(0, 0.75, 1.8e-3), true, move, true).change === 'enter', '縦の座標精度も考慮する')
}

// ---- 入る・出る（行き来しない）----
ok(nextDeep(false, 0.9e-12) && !nextDeep(false, 1e-12) && !nextDeep(false, 1e-11), '入るのは 10⁻¹² より細かいとき')
ok(nextDeep(true, 1e-11) && nextDeep(true, 1e-10) && !nextDeep(true, 1.1e-10), '出るのは 10⁻¹⁰ より粗いとき')
ok(nextDeep(true, NaN) && !nextDeep(false, 0), 'おかしな幅では変えない')

// ふつうの座標で、幅 10⁻¹¹ の所で 100 回拡大縮小（半分〜2 倍）: 入らない
{
  let frame: DeepFrame | null = null
  let flips = 0
  for (let i = 0; i < 100; i++) {
    const w = 1e-11 * (i % 2 === 0 ? 0.5 : 2)
    const s = deepStep(frame, rect(-0.75, 0.1, w), true, move)
    if (s.change === 'enter' || s.change === 'exit') flips++
    frame = s.frame
  }
  ok(flips === 0 && frame === null, `ふつうの座標の 10⁻¹¹ で切り替わりは 0 回: ${flips}`)
}

// 入る: 幅 8 × 10⁻¹³。中心は f64 の中心の 10 進、画面の座標の単位は 10⁻¹³（画面の幅は 8）
const view0 = rect(-0.7436438870371587, 0.1318259042053120, 8e-13)
const enter = deepStep(null, view0, true, move)
ok(enter.change === 'enter' && enter.frame !== null && enter.rebase !== null, '入った')
const f0 = enter.frame!
ok(f0.k === -13, `単位は 10⁻¹³: ${f0.k}`)
near(Number(f0.re), -0.7436438870371587, 2e-16, '中心の文字列（横）')
near(Number(f0.im), 0.131825904205312, 2e-16, '中心の文字列（縦）')
ok(f0.re.length <= 21 && /^-0\.743643887037158\d*$/.test(f0.re), `小数点以下は幅の位 + 6 桁まで: ${f0.re}`)
const local0 = rebaseRect(view0, enter.rebase!)
near(local0.x0, -4, 1e-3, '置き直した画面の左端')
near(local0.x1, 4, 1e-3, '置き直した画面の右端')
near((local0.y0 + local0.y1) / 2, 0, 1e-2, '中心は 0')
// 入るのに 2D・脱出時間の式が要る
ok(deepStep(null, view0, false, move).change === null, '入れないときは入らない')

{
  const target = { re: '-0.74329189085243020293162432597251', im: '0.13124055230879760477084590658147', k: -13 }
  const stopped = deepStep(target, rect(0, 0, 1), true, move)
  ok(stopped.frame?.re === target.re && stopped.frame.im === target.im, '中心を動かさない再生停止で桁を失わない')
}

// 深い拡大の座標で、幅 10⁻¹¹ の所で 100 回拡大縮小（半分〜2 倍。画面の座標の幅は今の単位で測る）: 出ない
{
  let frame: DeepFrame = f0
  let flips = 0
  for (let i = 0; i < 100; i++) {
    const abs = 1e-11 * (i % 2 === 0 ? 0.5 : 2)
    const s = deepStep(frame, rect(0, 0, abs / 10 ** frame.k), true, move)
    if (s.change === 'enter' || s.change === 'exit') flips++
    if (!s.frame) break
    frame = s.frame
  }
  ok(flips === 0, `深い拡大の 10⁻¹¹ で切り替わりは 0 回: ${flips}`)
}

// 移動: 画面の座標の中心 (2, −1)・幅 8（単位 10⁻¹³）→ 中心が 2 × 10⁻¹³・−1 × 10⁻¹³ 動く。置き直しで新しい中心が 0
{
  const v = rect(2, -1, 8)
  const s = deepStep(f0, v, true, move)
  ok(s.change === 'move' && s.frame !== null, '深い拡大のまま')
  const want = (c: string, d: number) => text(scaled(c, 19) + BigInt(d) * 10n ** 6n, 19)
  ok(s.frame!.re === want(f0.re, 2) && s.frame!.im === want(f0.im, -1), `動いた中心: ${s.frame!.re} ${s.frame!.im}`)
  const r = rebaseRect(v, s.rebase!)
  near((r.x0 + r.x1) / 2, 0, 1e-12, '新しい中心は 0')
  near(r.x1 - r.x0, 8, 1e-12, '幅の位が同じなら倍率 1')
  // 絶対の座標は置き直しの前後で同じ
  const before = deepAbs(f0, [3, 0.5])
  const after = deepAbs(s.frame!, rebasePoint([3, 0.5], s.rebase!))
  near(after[0], before[0], 1e-27, '置き直しの前後で同じ点（横）')
  near(after[1], before[1], 1e-27, '置き直しの前後で同じ点（縦）')
}

// 拡大: 幅 0.004（4 × 10⁻¹⁶）→ 単位は 10⁻¹⁶、画面の座標の幅は 4
{
  const v = rect(0.5, 0, 0.004)
  const s = deepStep(f0, v, true, move)
  ok(s.frame!.k === -16, `単位 10⁻¹⁶: ${s.frame!.k}`)
  const r = rebaseRect(v, s.rebase!)
  near(r.x1 - r.x0, 4, 1e-9, '画面の座標の幅')
  ok(s.frame!.re === text(scaled(f0.re, 22) + 5n * 10n ** 8n, 22), `拡大した中心: ${s.frame!.re}`)
}

// 1 万回の小さな移動の後も、中心は足し合わせた量だけ動く（10 進で持つので、丸めの差がたまらない）
{
  let frame: DeepFrame = { re: '-1.25', im: '0.5', k: -40 }
  for (let i = 0; i < 10_000; i++) {
    const s = deepStep(frame, rect(0.001, -0.002, 5), true, move)
    frame = s.frame!
  }
  ok(frame.k === -40, '単位はそのまま')
  // 1 万 × 0.001 × 10⁻⁴⁰ = 10⁻³⁹
  ok(frame.re === '-1.249999999999999999999999999999999999999' && frame.im === '0.499999999999999999999999999999999999998', `${frame.re} ${frame.im}`)
}

// 出る: 幅 2 × 10⁻¹⁰（画面の座標の幅 2000）→ 画面の座標を絶対の座標に戻す
{
  const v = rect(10, 20, 2000)
  const s = deepStep(f0, v, true, move)
  ok(s.change === 'exit' && s.frame === null, '出た')
  const r = rebaseRect(v, s.rebase!)
  near((r.x0 + r.x1) / 2, Number(f0.re) + 10e-13, 1e-16, '絶対の中心（横）')
  near((r.y0 + r.y1) / 2, Number(f0.im) + 20e-13, 1e-16, '絶対の中心（縦）')
  near(r.x1 - r.x0, 2e-10, 2e-16, '絶対の幅（f64 の絶対の座標の刻みの分だけずれる）')
  // 入れなくなった（脱出時間の式を消した・3D にした）ときは、細かくても出る
  ok(deepStep(f0, rect(0, 0, 1), false, move).change === 'exit', '入れなくなったら出る')
  // 出るのに中心を動かす計算（WASM）は要らない（開いた直後で WASM がまだでも、ふつうの座標に戻れる）
  const noWasm = deepStep(f0, rect(10, 20, 2000), true, () => [])
  ok(noWasm.change === 'exit' && Math.abs((rebaseRect(rect(10, 20, 2000), noWasm.rebase!).x0 + rebaseRect(rect(10, 20, 2000), noWasm.rebase!).x1) / 2 - (Number(f0.re) + 1e-12)) < 1e-16, 'WASM なしで出る')
  ok(deepStep(f0, rect(0, 0, 1), true, () => []).change === null, 'WASM がまだなら、深い拡大のまま動かさない')
}

// ---- 数字 ----
ok(deepTickText(0.6, 0.2, -40) === '+6 × 10⁻⁴¹', deepTickText(0.6, 0.2, -40))
ok(deepTickText(3.2, 0.2, -40) === '+3.2 × 10⁻⁴⁰', deepTickText(3.2, 0.2, -40))
ok(deepTickText(-0.4, 0.2, -40) === '−4 × 10⁻⁴¹', deepTickText(-0.4, 0.2, -40))
ok(deepTickText(0, 0.2, -40) === '0', '0 は 0')
ok(deepTickText(10, 5, -20) === '+1 × 10⁻¹⁹', deepTickText(10, 5, -20))
ok(deepTickText(1.5, 0.5, -300) === '+1.5 × 10⁻³⁰⁰', deepTickText(1.5, 0.5, -300))
ok(deepTickText(0.30000000000000004, 0.1, -13) === '+3 × 10⁻¹⁴', '浮動小数点の端数は整数に丸める')
ok(deepWidthText(8, -13) === '8.0 × 10⁻¹³', deepWidthText(8, -13))
ok(deepWidthText(9.96, -13) === '1.0 × 10⁻¹²', deepWidthText(9.96, -13))
ok(deepWidthText(0.32, -300) === '3.2 × 10⁻³⁰¹', deepWidthText(0.32, -300))
const wp = widthParts(0.001, -20)
ok(Math.abs(wp.mant - 1) < 1e-12 && wp.exp === -23, `widthParts: ${wp.mant} ${wp.exp}`)

// ---- 拡大の限度 ----
// ふつうの座標で中心 0.75 の近く（1,000 画素）: 10⁻¹² より細かくできる（入れる）。深い拡大の座標: 深さの上限は無い（文書 3 の K4）
ok(deepZoomLimits(rect(-0.75, 0.1, 1e-11), 1000, null).minWidth < 1e-12, '入る手前は 10⁻¹² より細かくできる')
ok(deepZoomLimits(rect(-0.75, 0.1, 1e-11), 1000, null).minWidth > 1e-15, 'f64 の刻みより細かくはしない')
ok(deepZoomLimits(rect(0, 0, 4), 1000, -299).minWidth < 1e-9, '10⁻³⁰⁰ で止めない（K4）')
ok(deepZoomLimits(rect(0, 0, 4), 1000, -1500).minWidth < 1e-9, '10⁻¹⁵⁰⁰ でも拡大できる')
ok(deepZoomLimits(rect(0, 0, 4), 1000, -1500).maxWidth === Infinity, '10^k が f64 を超える深さでも縮小の限度が壊れない')
ok(deepZoomLimits(rect(0, 0, 4), 1000, -20).minWidth < 1e-9, '深い拡大の座標では、1 回の操作で深く拡大できる')

// ---- 保存の形 ----
const sd = savedDeep({ re: '-0.743643887037158704752191506114774', im: '0.1318', h: 6, k: -20 })
ok(!!sd && sd.re.length > 30 && sd.h === 6 && sd.k === -20, '正しい形は残す')
for (const bad of [null, 1, { re: '1e-5', im: '0', h: 1, k: -13 }, { re: 'x', im: '0', h: 1, k: -13 }, { re: '0', im: '0', h: 0, k: -13 }, { re: '0', im: '0', h: 1, k: 1.5 }, { re: '0', im: '0', h: 1, k: 3 }, { re: '0', im: 0, h: 1, k: -13 }]) {
  ok(savedDeep(bad) === undefined, `捨てる: ${JSON.stringify(bad)}`)
}
// 深さ・桁数に上限は付けない（K4）: 10⁻¹⁵⁰⁰ の中心（1,500 桁を超える）も読む
const deepRe = `-0.${'7436438870371587'.repeat(100)}`
const sd2 = savedDeep({ re: deepRe, im: '0.1318', h: 6, k: -1500 })
ok(!!sd2 && sd2.re === deepRe && sd2.k === -1500, '10⁻¹⁵⁰⁰ の中心を残す')
ok(moves > 10_000, '中心を動かす計算を呼んだ')

console.log('deepView.test.ts: 深い拡大に入る・出る（行き来しない）・中心の文字列・目盛り・保存の形')
