// 深い拡大の表示の状態（文書 3 docs/plan-fractal-hyperbolic.md の K1・D8）。three.js にも Svelte にも WASM にも依存しない（deepView.test.ts）。
//
// ふつうの数（倍精度）は 16 桁ほどしか持てないので、幅 10⁻¹³ より細かく拡大すると隣の画素の座標が同じ数になる。
// 深い拡大の間は、表示範囲の中心を 10 進の文字列（何百桁でもよい。計算エンジンの bigfloat.rs）で持ち、
// 画面（Viewer）の 2D の座標を「中心からのずれ ÷ 10^k」（k は幅の位。画面の座標は 1〜10 ほどの大きさ）にする（深い拡大の座標）。
//
// - 入る・出る: 2D 表示で脱出時間の式があり、止まった画面の幅が 10⁻¹² より細かければ入り、10⁻¹⁰ より粗ければ出る（間を空けて行き来しない）
// - 移動・拡大: 画面は今までどおり（f64 のカメラ）。止まるたびに、画面の中心のずれを計算エンジンの deep_move に渡して中心の文字列を作り直し、
//   画面の座標をその中心に置き直す（置き直し p ↦ (p − c)·f + t。カメラ・計算する範囲・予備の画像の範囲を同じ式で写すので、絵は動かない）。
//   止まるたびに中心 = 画面の座標の 0 になるので、目盛りは中心からのきりのよいずれ（+2 × 10⁻⁴⁰）になる
// - K0 の基準点（f64 の中心を 32 ビットの頂点から引く）とは別の層: 深い拡大の座標は 0 の近くなので、K0 の基準点はいつも 0。
//   GPU で摂動法を使えるなら、K0 の基準点が働く前に深い拡大に入る。

import { FAR } from './origin.ts'

/** 止まった画面の幅がこれより細かければ深い拡大に入る（D8） */
export const DEEP_ENTER = 1e-12
/** 深い拡大の間、止まった画面の幅がこれより粗ければ出る（入る幅との間を空けて、行き来しない） */
export const DEEP_EXIT = 1e-10
/**
 * 深い拡大の深さに上限は付けない（文書 3 の K4。2026-12-11 に利用者が決めた。D7 の 10⁻³⁰⁰ はやめた。K2・K3 の測定では 10⁻¹⁰⁰⁰ でも正解と一致）。
 * 深いほど中心の桁が増え、基準の軌道の計算が重くなるので、この桁数から「時間がかかります」と知らせる（App の深い拡大の枠）
 */
export const DEEP_HEAVY_DIGITS = 300

/** 2D の画面の長方形（flatView.ts の Rect と同じ形） */
export type DeepRect = { x0: number; x1: number; y0: number; y1: number }

/** 深い拡大の座標: 画面の座標 p は、絶対の座標 (re + p.x · 10^k, im + p.y · 10^k) */
export interface DeepFrame {
  re: string
  im: string
  k: number
}

/** 置き直し: 画面の座標 p ↦ (p − c)·f + t（c・t は横・縦） */
export interface Rebase {
  c: [number, number]
  f: number
  t: [number, number]
}

/** 中心の文字列を動かす（計算エンジンの deep_move。幅 = wm · 10^we を 1 とした (dx, dy)。読めなければ空） */
export type MoveCenter = (re: string, im: string, wm: number, we: number, dx: number, dy: number) => string[]

/** 入っているか（deep）と止まった画面の幅（絶対）から、次に入っているか。入る 10⁻¹²・出る 10⁻¹⁰ */
export function nextDeep(deep: boolean, width: number): boolean {
  if (!(width > 0) || !Number.isFinite(width)) return deep
  return deep ? width <= DEEP_EXIT : width < DEEP_ENTER
}

/** 正の数 v の位 ⌊log₁₀ v⌋（対数の丸めの差を直す） */
export function place(v: number): number {
  let n = Math.floor(Math.log10(v))
  if (10 ** n > v) n--
  else if (10 ** (n + 1) <= v) n++
  return n
}

/** 幅を「仮数 × 10^指数」に（画面の座標の幅 w と単位の指数 k から。絶対の幅 = w · 10^k は f64 の範囲の外でもよい） */
export function widthParts(w: number, k: number): { mant: number; exp: number } {
  const n = place(w)
  return { mant: w / 10 ** n, exp: n + k }
}

/** 置き直しで長方形を写す */
export function rebaseRect(r: DeepRect, rb: Rebase): DeepRect {
  const x = (v: number) => (v - rb.c[0]) * rb.f + rb.t[0]
  const y = (v: number) => (v - rb.c[1]) * rb.f + rb.t[1]
  return { x0: x(r.x0), x1: x(r.x1), y0: y(r.y0), y1: y(r.y1) }
}

/** 置き直しで点を写す */
export function rebasePoint(p: [number, number], rb: Rebase): [number, number] {
  return [(p[0] - rb.c[0]) * rb.f + rb.t[0], (p[1] - rb.c[1]) * rb.f + rb.t[1]]
}

/** 1 回の止まった画面の結果: 次の深い拡大の座標（無ければふつう）と、画面の置き直し（要らなければ null） */
export interface DeepStep {
  frame: DeepFrame | null
  rebase: Rebase | null
  /** 入った・出た・深い拡大のまま動いた・何もしない */
  change: 'enter' | 'exit' | 'move' | null
}

/**
 * 止まった画面 view（今の座標。深い拡大の間は深い拡大の座標）から、次の状態を決める。capable は深い拡大に入れるか
 * （2D 表示・脱出時間の式がある）。入れなくなったら、深い拡大の間でも出る
 */
export function deepStep(frame: DeepFrame | null, view: DeepRect, capable: boolean, move: MoveCenter, gpu = false): DeepStep {
  const w = view.x1 - view.x0
  const cx = (view.x0 + view.x1) / 2
  const cy = (view.y0 + view.y1) / 2
  if (!(w > 0) || !Number.isFinite(w + cx + cy)) return { frame, rebase: null, change: null }
  const scale = frame ? 10 ** frame.k : 1
  const absCx = frame ? Number(frame.re) + cx * scale : cx
  const absCy = frame ? Number(frame.im) + cy * scale : cy
  // 非ゼロの基準点で CPU 画像に切り替わる前に摂動法へ移る。縮小時は余裕を持って戻る。
  const aspect = (view.y1 - view.y0) / w
  const gpuWidth = gpu && aspect > 0 ? Math.max(Math.abs(absCx), Math.abs(absCy) / aspect) / FAR : 0
  if (!frame) {
    if (!capable || !(nextDeep(false, w) || w < 2 * gpuWidth)) return { frame: null, rebase: null, change: null }
    // 入る: 中心は f64 の中心の 10 進（最短で元に戻る書き方）を、幅の位 + 6 桁に丸めたもの
    const { mant, exp } = widthParts(w, 0)
    const s = move(String(cx), String(cy), mant, exp, 0, 0)
    if (s.length !== 2) return { frame: null, rebase: null, change: null }
    const k = exp
    return { frame: { re: s[0], im: s[1], k }, rebase: { c: [cx, cy], f: 10 ** -k, t: [0, 0] }, change: 'enter' }
  }
  const { mant, exp } = widthParts(w, frame.k)
  // 絶対の幅 = mant · 10^exp
  const absWidth = mant * 10 ** exp
  if (!capable || !(nextDeep(true, absWidth) || absWidth <= 4 * gpuWidth)) {
    // 出る: 画面の座標を絶対の座標（f64）に戻す。出る先はふつうの座標なので、中心も f64 で足りる
    // （中心の文字列を動かす計算を待たない。画面のスレッドの WASM がまだでも出られる）
    return { frame: null, rebase: { c: [cx, cy], f: scale, t: [absCx, absCy] }, change: 'exit' }
  }
  // 中心が同じなら、再生を止めても入力済みの小数を表示幅の桁に丸めない。
  const moved = move(frame.re, frame.im, mant, exp, cx / w, cy / w)
  if (moved.length !== 2) return { frame, rebase: null, change: null }
  const s = cx === 0 && cy === 0 ? [frame.re, frame.im] : moved
  // 深い拡大のまま: 中心を作り直し、画面の座標を新しい中心・幅の位に置き直す
  return { frame: { re: s[0], im: s[1], k: exp }, rebase: { c: [cx, cy], f: 10 ** (frame.k - exp), t: [0, 0] }, change: 'move' }
}

/** 深い拡大の座標の点 p の、f64 の絶対の座標（押した点の値など。10⁻¹³ ほどより細かいと f64 の刻みで粗い） */
export function deepAbs(frame: DeepFrame, p: [number, number]): [number, number] {
  const s = 10 ** frame.k
  return [Number(frame.re) + p[0] * s, Number(frame.im) + p[1] * s]
}

const SUP: Record<string, string> = { '-': '⁻', '0': '⁰', '1': '¹', '2': '²', '3': '³', '4': '⁴', '5': '⁵', '6': '⁶', '7': '⁷', '8': '⁸', '9': '⁹' }

/** 10 の累乗の文字（10⁻⁴⁰） */
export function pow10Text(e: number): string {
  return `10${String(e)
    .split('')
    .map((c) => SUP[c] ?? c)
    .join('')}`
}

/** 整数 q · 10^e を「3.2 × 10⁻⁴⁰」に（q の末尾の 0 は消す。q = 0 は 0） */
function sciText(q: number, e: number): string {
  if (q === 0) return '0'
  const s = String(Math.abs(Math.round(q)))
  const lead = s[0]
  const rest = s.slice(1).replace(/0+$/, '')
  const exp = e + s.length - 1
  return `${lead}${rest ? `.${rest}` : ''} × ${pow10Text(exp)}`
}

/**
 * 深い拡大の目盛りの数字: 中心からのずれ（「+3.2 × 10⁻⁴⁰」）。value は目盛りの位置（深い拡大の座標。間隔 step の整数倍）、
 * step は主線の間隔（1・2・5 × 10ⁿ）、k は単位の指数。整数の計算で作るので、深さによらず丸めの差が出ない
 */
export function deepTickText(value: number, step: number, k: number): string {
  if (!(step > 0)) return ''
  const n = place(step)
  const lead = Math.round(step / 10 ** n)
  const q = Math.round(value / step) * lead
  if (q === 0) return '0'
  return `${q > 0 ? '+' : '−'}${sciText(q, n + k)}`
}

/** 画面の幅（深い拡大の座標の幅 w・単位の指数 k）を「3.2 × 10⁻²⁰」に（有効数字 2 桁） */
export function deepWidthText(w: number, k: number): string {
  const { mant, exp } = widthParts(w, k)
  let m = Math.round(mant * 10) / 10
  let e = exp
  if (m >= 10) {
    m /= 10
    e++
  }
  return `${m.toFixed(1)} × ${pow10Text(e)}`
}

/**
 * 深い拡大の拡大・縮小の限度（Viewer の clampZoom）。frame の k（深い拡大の間）か null（ふつうの座標で、深い拡大に入れる 2D）。
 * 深い拡大の間は f64 の画面の座標の刻みだけ（中心は止まるたびに 0 に戻るので、1 回の操作で 10¹¹ 倍ほど拡大できる。深さの上限は無い。K4）。
 * 入る手前のふつうの座標は、f64 の刻みの 1/4 画素まで（幅 10⁻¹² を越えて止まれば、深い拡大の座標に置き直して先へ進める）
 */
export function deepZoomLimits(view: DeepRect, px: number, k: number | null): { minWidth: number; maxWidth: number } {
  const big = Math.max(Math.abs(view.x0), Math.abs(view.x1), Math.abs(view.y0), Math.abs(view.y1))
  if (k === null) return { minWidth: Math.max(Number.MIN_VALUE, big * 2 ** -52 * Math.max(1, px) * 0.25), maxWidth: 1e30 }
  // 縮小の限度 10³⁰（絶対の幅）は、単位 10^k の座標で 10^(30 − k)。f64 を超える深さでは無限大（限度なし）
  return { minWidth: Math.max(Number.MIN_VALUE, big * 2 ** -52 * 16 * Math.max(1, px)), maxWidth: 1e30 * 10 ** -k }
}

/** 保存・共有リンクの深い拡大（中心の文字列と、画面の高さ h · 10^k） */
export interface DeepSaved {
  re: string
  im: string
  h: number
  k: number
}

const DECIMAL = /^[+-]?(\d+\.?\d*|\.\d+)$/

/**
 * 保存データ・共有リンクの deep（外から来る）。中心が 10 進の文字列（指数の形は使わない）、高さが正、k が 0 以下の整数のときだけ。
 * 深さ・桁数に上限は付けない（文書 3 の K4。K1 では k ≥ −310・5,000 文字まで）
 */
export function savedDeep(x: unknown): DeepSaved | undefined {
  if (!x || typeof x !== 'object') return undefined
  const v = x as Record<string, unknown>
  const dec = (s: unknown) => typeof s === 'string' && DECIMAL.test(s)
  if (!dec(v.re) || !dec(v.im)) return undefined
  if (typeof v.h !== 'number' || !(v.h > 0) || !Number.isFinite(v.h)) return undefined
  if (typeof v.k !== 'number' || !Number.isSafeInteger(v.k) || v.k > 0) return undefined
  return { re: v.re as string, im: v.im as string, h: v.h, k: v.k }
}
