/**
 * パラメータの平面と小窓（文書 18 docs/plan-param-plane.md の PP1）。画面に依らない純粋な関数だけを置く（paramPane.test.ts で確かめる）。
 *
 * 本体の 2D の画面を (a, b) の平面とみなし、座標がスライダーの文字の点の行（`(a,b)`・`(r,0)`。動かせる取っ手 along・free を持つ）の
 * ⚙「この点で小窓を動かす」を入れると、その点が使う文字（束ねた文字）を使う行が、画面の隅の小窓（2 つ目の Viewer）に出る。
 * 値はスライダーの 1 つだけ（小窓だけの値は持たない。D3）。点のドラッグ・スライダーで小窓の行が描き直される。
 *
 * - 小窓に出せるのは、確かめた種類の行だけ（PANE_KINDS。画像の層・脱出時間の図・値の塗りは PP4 で足した）。ほかの行は自動では本体に残る
 * - 行の ⚙「出す場所」（自動・小窓・本体）で変えられる（D2）。点の行そのもの・パラメータの行・定義の行・積分の図の行は、いつも本体
 * - 点の行が無くても、「出す場所」で小窓を選んだ行があれば小窓を出す（もう 1 つの図。文書 25 の FV14a）。出るのは選んだ行だけで、
 *   範囲・大きさの欄は小窓の行のどれか 1 つが持つ（paneSettingsRow）。連動は、本体と小窓の行が同じスライダーを使うことで起きる
 * - 小窓は 1 つ（D5）。右下に、SL7 の隅の図・F4 の小窓があればその上に積む。図の高さに収まらなければ左下（D9）
 */
import type { Handle } from './dragPoints'
import type { PaneOptions, ParamValue, PlotItem } from './types'

/** 小窓の大きさ（CSS px。D9）。大きさの欄は PP3。狭い画面はどれも PANE_SIZE_NARROW */
export const PANE_SIZES = { s: [240, 180], m: [360, 270], l: [480, 360] } as const
export const PANE_SIZE_NARROW = [160, 120] as const
export type PaneSize = keyof typeof PANE_SIZES
/** 画面の端・ほかの隅の図との間（CSS px。SL7 の隅の図・F4 の小窓と同じ） */
export const PANE_MARGIN = 8

/**
 * 小窓の縦の軸の名前の上端（小窓の上の端から CSS px。文書 18 の区切りの決めごと 12）。本体は 8 px で、小窓では左上の値の札
 * （App.svelte の .julia-c: 上 2 px・高さ 18 px）と重なるので、その下に出す。狭い画面は札の下に「追従」の札（.pane-follow-tag: 上 22 px）が
 * 出るので、さらにその下。追従の入り切りで名前が動かないよう、狭い画面ではいつもこの高さ
 */
export function paneNameTop(narrow: boolean): number {
  return narrow ? 44 : 24
}

/**
 * 小窓に出せる結果の種類（計算エンジンの種類の文の頭。2.5 の表の PP1・PP4・PP8 の道）。
 * 種類の文は数・名前を含む（「ベクトル場 · 360 本の矢印」「数列の階段図（50 回の反復）」「y = f(x)」）ので、頭の一致で見る
 */
export const PANE_KINDS: readonly RegExp[] = [
  // 陽関数・極座標（2D の y = f(x)・x = f(y)・r = f(θ)。3D の z = f(x, y) は「,」の後に空白があるので当たらない）
  /^\S+ = f\(\S+\)/,
  // 媒介変数表示の曲線と、媒介変数を使わない点 (a, b)・(a + 1, 2b)（計算エンジンでは定数の曲線。文書 18 の区切りで種類の文を「点」にした）
  /^媒介変数表示の曲線/,
  /^点(?:$|[（ ])/,
  // 2D の陰関数のメッシュの線と画素ごとの層・不等式の領域（画素ごとの層）
  /^陰関数の曲線/,
  /^不等式の領域/,
  // 点・線でつないだ点（数列の点・軌道・くもの巣図・分岐図）
  /^数列の(点|軌道|階段図)/,
  /^分岐図/,
  // ベクトル場の矢印・流線、常微分方程式の解曲線
  /^ベクトル場/,
  /^常微分方程式の(解曲線|傾きの場)/,
  // 流れの絵の画像の層（PP4）: LIC・FTLE・吸引域（種類の文は「LIC（筋の長さ 20）とベクトル場」の形）。3 次元の場・3 つの状態の断面
  // （「LIC（3 次元の場の断面。…」）は、本体の切り口の位置と断面の積み重ねに結び付いているので本体
  /^(LIC|FTLE|吸引域)（(?!3 次元)/,
  // 脱出時間の図（PP4。GLSL の層は uniform だけで動き、GLSL に移せない規則は CPU の画像）。ニュートン法・反復の写像は確かめていないので本体
  /^脱出時間（/,
  // 2D の z = f(x, y) の値の塗り分け（PP4。メッシュの塗りで、切り口の位置によらない）。切り口・3 変数の関数の断面の値は、
  // 本体の切り口の位置・傾き・ためた格子に結び付いているので本体
  /^\S+ の値で塗り分け/,
  // 文書 14 の線形写像の行（PP8）: 2×2 だけ（3×3・2×3・3×2 は 2D 表示では描かず「3D 表示で描きます」。x, y を表示していないときの文も当たらない）。
  // 部品は動かす前の位置で、画面が鍵の行列を掛ける（小窓の点を動かしている間は鍵だけを作り直す。App.svelte の moveLinearKeys）
  /^線形写像 x ↦ .+（2×2）$/,
  // 2 次形式の行（文書 14 の LX10）: 陰関数の曲線・不等式の領域と主軸（線形写像の層。鍵は単位行列）
  /^2 次形式 · /,
  // スライダー 2 つの平面で、等式・不等式が成り立つ所（core/src/views/tensor_picture/plane.rs。曲線・領域になる行は、上の陰関数・不等式の種類）
  /^スライダーの平面/,
]

/** 小窓に出せる種類か（種類がまだ分からない行は出せない: 最初の結果が届いてから決める） */
export function paneKind(kind: string | undefined): boolean {
  return !!kind && PANE_KINDS.some((re) => re.test(kind))
}

/** 小窓を動かせる取っ手（曲線に沿う along・1 次式の free） */
export function movable(h: Handle): h is Extract<Handle, { kind: 'along' | 'free' }> {
  return h.kind === 'along' || h.kind === 'free'
}

/** 小窓を出す点の行: 見えていて誤りが無く、pane.on で、動かせる取っ手を持つ最初の 1 つ（D5） */
export function paneHost(items: readonly PlotItem[], handlesOf: (id: number) => readonly Handle[]): PlotItem | undefined {
  return items.find((it) => it.visible && !it.error && !it.param && it.pane?.on === true && handlesOf(it.id).some(movable))
}

/** 束ねた文字（動かせる取っ手の文字。出てきた順、重なりなし） */
export function boundNames(handles: readonly Handle[]): string[] {
  const out: string[] = []
  for (const h of handles) {
    if (!movable(h)) continue
    for (const n of h.kind === 'along' ? [h.param] : h.params) if (!out.includes(n)) out.push(n)
  }
  return out
}

/** 行が使う束ねた文字（usedParams・params。スライダーを動かしたときに頼み直す行の決め方 paramsChanged と同じ） */
export function usesBound(item: Pick<PlotItem, 'usedParams' | 'params'>, bound: readonly string[]): string[] {
  return bound.filter((n) => item.usedParams.includes(n) || item.params.includes(n))
}

/** いつも本体に出す行か: 点の行そのもの・パラメータの行・定義の行・積分の図などの行 */
function alwaysMain(item: PlotItem, host: PlotItem | undefined): boolean {
  return item.id === host?.id || !!item.param || item.def !== undefined || item.regionName !== undefined || item.integralOf !== undefined
}

/** ⚙ に出す小窓の範囲の欄（range。空の所は home を薄く出す）・欄の下の 1 行（rangeNote）・大きさ */
export interface PaneFieldsView {
  range: PaneRange
  home: PaneRange
  /** 横・縦の座標の名前 */
  axes: [string, string]
  rangeNote: string
  /** 範囲の欄の決めていない名前（「a のスライダーを追加」。文書 20 の PF1） */
  rangeMissing?: string[]
  size: PaneSize
  /** 狭い画面（どの大きさも 160 × 120） */
  narrow: boolean
}

/** ⚙ の「出す場所」: 選んだもの・今の場所の理由・小窓を出す点の行があるか・範囲と大きさの欄（点の行が無いとき、欄を持つ行だけ） */
export interface PanePlaceView {
  choice: 'auto' | 'pane' | 'main'
  why: string
  point: boolean
  fields?: PaneFieldsView
  /** 写した先を小窓に出している写像の行（文書 25 の FV14b）: 行そのものは本体のままなので「出す場所」は出さず、欄は写した先の ⚙ の下 */
  image?: boolean
}

/** 出す場所の決め方の、図の様子（placeWhy・placeOf） */
export interface PlaceState {
  /** 点の ⚙「この点で小窓を動かす」を切ってある（paneClosed）: 小窓を選んだ行だけでは小窓を出さない */
  closed?: boolean
  /** 本体が 3D 表示か: 小窓の中は 2D なので、種類は 2D として頼んだ結果（PlotItem.kind2d）で見る */
  view3d?: boolean
}

/**
 * 出す場所を決めるときに見る種類。本体が 3D 表示なら、今の式を 2D として頼んだ結果の種類（3D の結果の種類は、同じ式でも「陰関数の曲面」などで違う）。
 * まだ頼んでいなければ undefined
 */
function placeKind(item: PlotItem, view3d: boolean | undefined): string | undefined {
  if (!view3d) return item.kind
  return item.kind2d?.latex === item.latex ? item.kind2d.kind : undefined
}

/**
 * 行の出す場所と、その理由（⚙ の「今は小窓（b, c を使うため）」の 1 行）。小窓を出す点が無ければ、小窓を選んだ行だけが小窓（文書 25 の FV14a）で、
 * 選んでいない行は本体（理由は空）。
 * 3D 表示で 2D の種類がまだ分からない行は、出せる種類とみなして決める（小窓なら 2D として頼むので、種類が分かる。出せなければ本体に戻る）。
 * mapIn は、座標系に選んだ線形写像の行（文書 14 の LX5）の出す場所（PP8）。自動なら写像の行に付いていく（鍵の行列は写像の行の画面が持つ）
 */
export function placeWhy(item: PlotItem, host: PlotItem | undefined, bound: readonly string[], mapIn?: 'pane' | 'main', state: PlaceState = {}): { place: 'pane' | 'main'; why: string } {
  if (alwaysMain(item, host) || (!host && item.place === undefined && mapIn !== 'pane')) return { place: 'main', why: '' }
  const kind = placeKind(item, state.view3d)
  if (kind === undefined && !state.view3d) return { place: 'main', why: '今は本体（計算が届いたら決めます）' }
  if (kind !== undefined && !paneKind(kind)) return { place: 'main', why: 'この種類の行は小窓に出せません' }
  if (!host && state.closed) return { place: 'main', why: '今は本体（点の ⚙ の小窓のチェックが切ってあるため）' }
  if (item.place === 'pane') return { place: 'pane', why: '今は小窓（「表示する場所」で小窓を選んだため）' }
  if (item.place === 'main') return { place: 'main', why: '今は本体（「表示する場所」で本体を選んだため）' }
  if (mapIn === 'pane') return { place: 'pane', why: '今は小窓（座標系の線形写像の行が小窓にあるため）' }
  if (mapIn === 'main') return { place: 'main', why: '今は本体（座標系の線形写像の行が本体にあるため）' }
  const used = usesBound(item, bound)
  return used.length > 0
    ? { place: 'pane', why: `今は小窓（${used.join(', ')} を使うため）` }
    : { place: 'main', why: `今は本体（${bound.join(', ')} を使わないため）` }
}

/** 行の出す場所（placeWhy の場所だけ） */
export function placeOf(item: PlotItem, host: PlotItem | undefined, bound: readonly string[], mapIn?: 'pane' | 'main', state?: PlaceState): 'pane' | 'main' {
  return placeWhy(item, host, bound, mapIn, state).place
}

// ---- 点の行が無い小窓（文書 25 の FV14a）----

/**
 * 点の ⚙「この点で小窓を動かす」を切ってあるか（小窓の × も同じ）: 見えている動かせる点の行に、切った印（on: false）がある。
 * この間は、小窓を選んだ行が残っていても小窓を出さない（× で閉じた小窓が、選んだ行だけで開き直さないように）
 */
export function paneClosed(items: readonly PlotItem[], handlesOf: (id: number) => readonly Handle[]): boolean {
  return items.some((it) => it.visible && !it.param && it.pane?.on === false && handlesOf(it.id).some(movable))
}

/** 小窓の設定のある点の行の、最初の計算を待っているか（開いた直後。点の行の範囲・大きさで開くために、小窓を選んだ行だけでは開かずに待つ） */
export function panePending(items: readonly PlotItem[]): boolean {
  return items.some((it) => it.visible && !it.error && !it.param && it.pane?.on !== undefined && it.kind === undefined && it.latex.trim() !== '')
}

/**
 * 点の行が無いとき、小窓の範囲・大きさの欄を持つ行（inPane が真の行から選ぶ）: 範囲か大きさを書いてある見えている最初の行、無ければ見えている最初の行。
 * 書いてある行を先にするので、行の順を替えても小窓の範囲は変わらない。書いてある行を隠したときも、同じフォルダの行が残っていればその範囲のまま
 * （別のフォルダの隠した行は見ない: 次のサンプルを開いて隠れた、前のサンプルの範囲を使わないように）。見えている行が無ければ undefined（小窓を出さない）
 */
export function paneSettingsRow(items: readonly PlotItem[], inPane: (item: PlotItem) => boolean): PlotItem | undefined {
  const rows = items.filter(inPane)
  const shown = rows.find((it) => it.visible)
  const written = rows.filter((it) => it.pane?.range !== undefined || it.pane?.size !== undefined)
  return shown && (written.find((it) => it.visible) ?? written.find((it) => it.folder === shown.folder) ?? shown)
}

/**
 * 点の行が無い小窓の枠を見せるか: 3D 表示では、小窓の行（rows）の種類が 1 つでも分かるまで隠しておく
 * （小窓に出せない種類の行で小窓を選んだとき、空の枠が一瞬出て消えないように）。書き換えた式は、前の式の種類が分かっていれば見せたまま
 */
export function paneReady(rows: readonly PlotItem[], state: PlaceState): boolean {
  return !state.view3d || rows.some((it) => paneKind(it.kind2d?.kind))
}

/** 点の行が無い小窓の値の札に出す文字: 小窓の行が使うスライダー（sliders の順）。2 つまで（3 つ以上は札に収まらないので出さない） */
export function paneLabelNames(rows: readonly PlotItem[], sliders: readonly string[]): string[] {
  const out = sliders.filter((n) => rows.some((it) => it.usedParams.includes(n) || it.params.includes(n)))
  return out.length <= 2 ? out : []
}

/** 小窓の大きさ（CSS px） */
export function paneSize(size: PaneSize, narrow: boolean): { w: number; h: number } {
  const [w, h] = narrow ? PANE_SIZE_NARROW : PANE_SIZES[size]
  return { w, h }
}

/**
 * 小窓の大きさと位置（CSS px。図の右下・左下の端から）。below は右下にもう積んである高さ（SL7 の隅の図・F4 の小窓と、それぞれの間）。
 * その上に置いて図の高さ viewH に収まらなければ、左下に置く
 */
export function paneBox(size: PaneSize, narrow: boolean, below: number, viewH: number): { w: number; h: number; right?: number; left?: number; bottom: number } {
  const { w, h } = paneSize(size, narrow)
  const bottom = PANE_MARGIN + below
  if (below > 0 && bottom + h + PANE_MARGIN > viewH) return { w, h, left: PANE_MARGIN, bottom: PANE_MARGIN }
  return { w, h, right: PANE_MARGIN, bottom }
}

/**
 * 小窓の行のベクトル場の矢印の本数（画面の横あたり。PP0 の測定から足したこと 3）。⚙ で本数を決めた行はそれ、
 * 無ければ矢印の間隔が本体と同じ画素数になる本数（本体の既定 18 本 × 小窓の幅 / 本体の幅）。下限 6
 */
export function paneArrowCount(count: number | undefined, paneW: number, mainW: number): number {
  if (count !== undefined && count > 0) return count
  if (!(paneW > 0) || !(mainW > 0)) return 6
  return Math.max(6, Math.round((18 * paneW) / mainW))
}

/** 小窓の行の細かさ（本体の 1/2。2.6・PP0 の測定。粗くしても下限 min は保つ） */
export function paneResolution(n: number, min: number): number {
  return Math.max(min, Math.round(n / 2))
}

/**
 * 平面を押したときの点の操作（PP2）。指（ホバーが無い）と追従中のマウスは、押した所へ点を動かして固定（'fix'）。
 * 固定のマウスは、何にも当たらなかったら追従（'follow'）、式の点に当たったら何もしない（押した点の札だけ）
 */
export function panePressAction(follow: boolean, touch: boolean, hit: boolean): 'fix' | 'follow' | null {
  if (touch || follow) return 'fix'
  return hit ? null : 'follow'
}

/**
 * 平面を押した所が、追従 ⇄ 固定の切り替えを止める「式の点」か（panePressAction の hit。#279）。曲線・点・注目する点に当たったときだけ真。
 * 平面全体を覆う画像の層（脱出時間の図。pick の fractal）と 2D の面（値の塗り分け・メッシュの不等式の領域。注目する点でない面の点 area）は、
 * どこを押しても当たるので、何も無い所と同じ（例 D のマンデルブロ集合の上でも追従にできる）
 */
export function pressHit(r: { fractal?: boolean; poi?: number } | null, area: boolean): boolean {
  if (!r) return false
  if (r.poi !== undefined) return true
  return !r.fractal && !area
}

/** 小窓の値の札: (a, b) = (1.20, −0.50)。文字 1 つなら r = 3.20。show は文字の見せ方（j1 → j₁ など） */
export function paneLabel(bound: readonly string[], params: Readonly<Record<string, ParamValue>>, show: (name: string) => string = (n) => n): string {
  const num = (v: number | undefined) => (v === undefined || !Number.isFinite(v) ? '?' : (Math.abs(v) < 5e-3 ? 0 : v).toFixed(2).replace('-', '−'))
  const values = bound.map((n) => num(params[n]?.re))
  const names = bound.map(show)
  if (bound.length === 1) return `${names[0]} = ${values[0]}`
  return `(${names.join(', ')}) = (${values.join(', ')})`
}

// ---- 保存・表示範囲・平面の軸の名前（PP3）----

/** 小窓の表示範囲の欄 [横の最小, 横の最大, 縦の最小, 縦の最大]（式の LaTeX） */
export type PaneRange = [string, string, string, string]

/** 範囲の欄が 4 つとも書いてあるか（空なら設定の表示範囲。一部だけ書いた間も設定の表示範囲） */
export function paneRangeFilled(r: unknown): r is PaneRange {
  return Array.isArray(r) && r.length === 4 && r.every((s) => typeof s === 'string' && s.trim() !== '')
}

/**
 * 保存する点の行の小窓の設定（F4 の savedFractal と同じく、検査して残す）。切なら残さない（無い = 切）。
 * range は 4 つとも書いてあって readable が偽を返さないときだけ（readable は欄 4 つを読んで、読めないと分かれば false。
 * 計算エンジンの準備待ちで分からないときは true にして残す）。size は 'm'・'l' のときだけ（無ければ 's'）。
 * 追従か固定か・小窓の中で動かした範囲は持たない（D8・D10）。
 * keep は、入れていない行の設定も残すか（文書 25 の FV14a）: 小窓を選んだ行の範囲・大きさと、小窓を選んだ行がある図で点の ⚙ を切ったこと（on: false）
 */
export function savedPane(o: unknown, readable: (r: PaneRange) => boolean = () => true, keep = false): PaneOptions | undefined {
  if (!o || typeof o !== 'object' || ((o as PaneOptions).on !== true && !keep)) return undefined
  const s = o as PaneOptions
  const out: PaneOptions = typeof s.on === 'boolean' ? { on: s.on } : {}
  if (paneRangeFilled(s.range) && readable(s.range)) out.range = [...s.range]
  if (s.size === 'm' || s.size === 'l') out.size = s.size
  return Object.keys(out).length > 0 ? out : undefined
}

/** 保存する行の出す場所（'pane'・'main' だけ。無ければ自動） */
export function savedPlace(o: unknown): 'pane' | 'main' | undefined {
  return o === 'pane' || o === 'main' ? o : undefined
}

/**
 * 小窓の表示範囲の数（読んだ欄 4 つ）から、範囲か理由を決める。最小 < 最大・有限のときだけ範囲（理由は欄の下に出し、小窓は設定の表示範囲）
 */
export function paneRangeOf(v: readonly number[], names: readonly [string, string]): { range: [number, number, number, number] } | { error: string } {
  if (v.length !== 4 || !v.every(Number.isFinite)) return { error: '小窓の表示範囲: 値が有限ではありません' }
  for (const k of [0, 1]) if (!(v[2 * k] < v[2 * k + 1])) return { error: `小窓の表示範囲: ${names[k]} の最小を最大より小さくしてください` }
  return { range: [v[0], v[1], v[2], v[3]] }
}

/**
 * 平面の軸の名前（D12）: 点の横・縦の座標が、ちょうど 1 つの文字そのものなら、その名前。ほかは null で今の名前のまま。
 * - free（パラメータの 1 次式の点）: ある文字の列（ヤコビ行列の列）がちょうど (1, 0, 0) で、横の座標をほかの文字が動かさないなら横の名前（縦は (0, 1, 0)）
 * - along（文字 1 つの点。計算エンジンは `(r,0)` もこれで返す）: 曲線の標本が全部「横 = 値・縦と奥は一定」なら横の名前（縦も同じ）。
 *   `(a,a^2/4)` のような曲がった点は null
 * `(p,q)` は [p, q]、`(r,0)` は [r, null]、`(0,r)` は [null, r]、`(a+b,a-b)`・`(2p,q)` の横は null
 */
export function planeAxisNames(h: Handle | undefined): [string | null, string | null] {
  const out: [string | null, string | null] = [null, null]
  if (h?.kind === 'along') {
    const c = h.curve
    for (const a of [0, 1] as const) {
      let n = 0
      let ok = true
      const rest = [0, 1, 2].filter((i) => i !== a)
      const first: number[] = []
      for (let i = 0; i + 3 < c.length && ok; i += 4) {
        const v = c[i]
        const p = [c[i + 1], c[i + 2], c[i + 3]]
        if (!Number.isFinite(v) || !p.every(Number.isFinite)) continue
        if (n === 0) for (const r of rest) first.push(p[r])
        ok = Math.abs(p[a] - v) <= 1e-9 * Math.max(1, Math.abs(v)) && rest.every((r, k) => Math.abs(p[r] - first[k]) <= 1e-9 * Math.max(1, Math.abs(first[k])))
        n++
      }
      if (ok && n >= 2) out[a] = h.param
    }
    return out
  }
  if (!h || h.kind !== 'free') return out
  const k = h.params.length
  if (h.jacobian.length !== 3 * k) return out
  for (let j = 0; j < k; j++) {
    const col = [h.jacobian[j], h.jacobian[k + j], h.jacobian[2 * k + j]]
    // ほかの文字が同じ向きにも動かす（(p+q, q) の q）なら、横・縦の名前にしない
    const unit = (a: number) => col.every((c, i) => c === (i === a ? 1 : 0))
    const alone = (a: number) => h.params.every((_, m) => m === j || h.jacobian[a * k + m] === 0)
    for (const a of [0, 1] as const) if (unit(a) && alone(a)) out[a] = out[a] === null ? h.params[j] : out[a]
  }
  return out
}
