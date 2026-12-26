// 数だけの欄に書いた式（文書 20 の PF0）。表示範囲・細かさ・回転の中心などの数の欄に a・2a+1 のようなパラメータの式を書くと、
// 画面の側（App）が今のスライダーの値と定義で値にし、欄の今の set 関数で入れる（計算エンジンには今までどおり数を送る。D2）。
// ここは純粋な所だけ（欄の鍵・丸めと端へのそろえの決まり・名前の重なり・保存の検査）。計算は差し替えられる形にして、node のテストで試す。
//
// 鍵の形（全体の欄。App の fieldExprs）:
//   'domain.xmin' … 'domain.zmax' | 'resolution' | 'implicitResolution' | 'space.samples' | 'space.perspective' | 'perspective' | 'cut.pos'
//   | `slice.${k}` | 'sliceRange.0' | 'sliceRange.1' | `rot.${i}${j}` | `center.${k}` | `group.${id}.rot.${i}${j}` | `group.${id}.center.${k}` | `coord.${id}.morph`
//   | `flat.pos.${平面}` | `flatCoord.${座標系の id}.pos.${固定する座標}`
//   回転角は座標の組 (i, j) の番号 2 桁（'rot.01' は xy。次元を変えて回転角の並びが変わっても同じ組を指す。PF1）。
//   2D 断面の位置は平面ごと（xy・yz・zx と座標面の r・θ… は位置を別々に持つので、欄の式も別々）
// 鍵の形（式ごとの欄。item.fieldExprs）:
//   `rot.${i}${j}` | `center.${k}`（その式だけの回転のとき。PF1） | `slice.${名前}` | 'lineWidth' | 'opacity' | 'layers' | 'riemann.n' | 'paintRange.0' | 'paintRange.1'
//   | `grid.division.${軸}` | `grid.spacing.${軸}` | 'grid.width' | 'fractal.period' | 'fractal.shift' | 'fractal.fade' | 'fractal.edge' | 'fractal.tilePeriod'
//   | C の欄（PF3）: 'nestStage' | 'conformal.lines' | 'fractal.radius' | 'ifsPoints' | 'setTerms' | 'riemannSheets' | 'basin.time' | 'ftle.time'
//   | `fractal.box.${0〜3}` | `fractal.grid.${0〜1}` | 'de.period' | 'de.bands' | 'de.shift' | 'de.steps' | 'paint.period' | 'paint.steps'
//   | `paint.rgb.${0〜2}` | `paint.trap.${0〜1}` | 'paint.bands' | 'paint.stripe' | `${'palette' | 'insidePalette' | 'divergePalette'}.stop.${k}`
//   C の鍵は欄ごと（de.* は DePaint・paint.* は FractalPaint の欄。同じ FractalOptions の値でも欄の決まりが違うので鍵を分けた。行の種類で出る欄は 1 つ）。

/** 欄の鍵 → 書いた式（LaTeX） */
export type FieldExprs = Record<string, string>

/** 欄の値の決まり（今の EditableValue・type=number の min・max・integer を写したもの）。label は欄の下の 1 行に出す名前 */
export interface FieldRule {
  min?: number
  max?: number
  integer?: boolean
  label: string
}

/** 欄の式を計算した結果: 値（決まりでそろえた後）と使ったパラメータの名前 / 誤りと、スライダーにできる決めていない名前 */
export type FieldState = { value: number; uses: string[]; note?: string } | { error: string; missing: string[] }

/** 式 1 つを今のパラメータと定義で計算する（App では evalExpr.evalValue と lastUsedParams・missingOf を包んだもの）。準備待ちなら null */
export type Evaluate = (latex: string) => { value: number; uses: string[] } | { error: string; missing: string[] } | null

type Scope = 'global' | 'item'

/** 欄の決まりの表。上から順に見て、最初に合ったもの */
export const FIELD_RULES: { scope: Scope; pattern: RegExp; rule: FieldRule }[] = [
  // ---- A. 全体の設定 ----
  // 表示範囲（A1）: 端の大きさ（10³⁸）と最小 < 最大は App の setDomainExprs が 6 つまとめて確かめる（そろえずに前の組のまま）
  ...(['x', 'y', 'z'] as const).flatMap((a) => [
    { scope: 'global' as const, pattern: new RegExp(`^domain\\.${a}min$`), rule: { label: `${a} の最小` } },
    { scope: 'global' as const, pattern: new RegExp(`^domain\\.${a}max$`), rule: { label: `${a} の最大` } },
  ]),
  { scope: 'global', pattern: /^resolution$/, rule: { min: 10, max: 600, integer: true, label: '曲面の細かさ' } },
  { scope: 'global', pattern: /^implicitResolution$/, rule: { min: 10, max: 300, integer: true, label: '陰関数・立体の細かさ' } },
  { scope: 'global', pattern: /^space\.samples$/, rule: { min: 2, integer: true, label: '範囲で重ねる枚数' } },
  { scope: 'global', pattern: /^space\.perspective$/, rule: { min: 0, max: 100, label: '4 次元の遠近感' } },
  { scope: 'global', pattern: /^perspective$/, rule: { min: 0, max: 100, label: '遠近感' } },
  { scope: 'global', pattern: /^cut\.pos$/, rule: { label: '切り口の位置' } },
  { scope: 'global', pattern: /^slice\.\d+$/, rule: { label: '断面の値' } },
  // 断面の値の範囲: 最小 < 最大は App の applySliceRange が 2 つまとめて確かめる
  { scope: 'global', pattern: /^sliceRange\.0$/, rule: { label: '範囲の最小' } },
  { scope: 'global', pattern: /^sliceRange\.1$/, rule: { label: '範囲の最大' } },
  { scope: 'global', pattern: /^(group\.\d+\.)?rot\.\d+$/, rule: { label: '回転角' } },
  { scope: 'global', pattern: /^(group\.\d+\.)?center\.\d+$/, rule: { label: '回転の中心' } },
  { scope: 'global', pattern: /^coord\.\d+\.morph$/, rule: { min: 0, max: 1, label: '移行 s' } },
  { scope: 'global', pattern: /^flat\.pos\.[0-2]$/, rule: { label: '2D 断面の位置' } },
  { scope: 'global', pattern: /^flatCoord\.\d+\.pos\.[0-2]$/, rule: { label: '2D 断面の位置' } },
  // ---- B. 式の ⚙ の EditableValue ----
  { scope: 'item', pattern: /^rot\.\d+$/, rule: { label: '回転角' } },
  { scope: 'item', pattern: /^center\.\d+$/, rule: { label: '回転の中心' } },
  { scope: 'item', pattern: /^slice\.[A-Za-z_]\w*$/, rule: { label: '断面の値' } },
  { scope: 'item', pattern: /^accumAt$/, rule: { label: 'x₀' } },
  { scope: 'item', pattern: /^riemann\.n$/, rule: { min: 1, max: 400, integer: true, label: '分割数 n' } },
  { scope: 'item', pattern: /^lineWidth$/, rule: { min: 0.5, max: 20, label: '線の太さ' } },
  { scope: 'item', pattern: /^opacity$/, rule: { min: 0, max: 100, label: '面の濃さ（%）' } },
  { scope: 'item', pattern: /^layers$/, rule: { min: 1, max: 6, integer: true, label: '分割数' } },
  { scope: 'item', pattern: /^fractal\.period$/, rule: { min: 0.1, label: '色の周期' } },
  { scope: 'item', pattern: /^fractal\.shift$/, rule: { min: 0, max: 1, label: '色のずれ' } },
  { scope: 'item', pattern: /^fractal\.fade$/, rule: { min: 0.1, label: '明るさが半分になる回数' } },
  { scope: 'item', pattern: /^fractal\.edge$/, rule: { min: 0, label: '敷き詰めの辺の太さ' } },
  { scope: 'item', pattern: /^fractal\.tilePeriod$/, rule: { min: 0.01, label: '敷き詰めの色の周期' } },
  { scope: 'item', pattern: /^paintRange\.[01]$/, rule: { label: '色の範囲' } },
  { scope: 'item', pattern: /^grid\.division\.\w+$/, rule: { min: 0, max: 200, integer: true, label: '格子の分割数' } },
  { scope: 'item', pattern: /^grid\.spacing\.\w+$/, rule: { min: 0, label: '格子線の間隔' } },
  { scope: 'item', pattern: /^grid\.width$/, rule: { min: 0.25, max: 10, label: '格子線の太さ' } },
  // ---- C. もと type=number の欄（PF3 で EditableValue に替えた）----
  // もとの欄が「0 より大きい値だけ受け、ほかは前の値のまま」だった欄（周期・帯の数・倍率・時間）は、決まりに下限を書かず、
  // App の set 関数が同じく受けずに理由を返す（下限 0 でそろえると 0 になって使えない値になる。positiveOnly）
  { scope: 'item', pattern: /^nestStage$/, rule: { min: 0, integer: true, label: '段 m' } },
  { scope: 'item', pattern: /^conformal\.lines$/, rule: { min: 1, max: 64, integer: true, label: '写像の格子の線の本数' } },
  { scope: 'item', pattern: /^fractal\.radius$/, rule: { min: 2, label: '脱出半径 R' } },
  { scope: 'item', pattern: /^ifsPoints$/, rule: { min: 1, integer: true, label: 'IFS の点の数' } },
  { scope: 'item', pattern: /^setTerms$/, rule: { min: 10, max: 100000, integer: true, label: '点の列の項の数' } },
  { scope: 'item', pattern: /^riemannSheets$/, rule: { min: 1, max: 9, integer: true, label: 'リーマン面の枚数' } },
  { scope: 'item', pattern: /^basin\.time$/, rule: { label: '吸引域の時間 T' } },
  { scope: 'item', pattern: /^ftle\.time$/, rule: { label: 'FTLE の時間 T' } },
  { scope: 'item', pattern: /^fractal\.box\.[0-3]$/, rule: { label: '始めの点の範囲' } },
  { scope: 'item', pattern: /^fractal\.grid\.[01]$/, rule: { min: 1, integer: true, label: '始めの点の数' } },
  // 3D のフラクタルの面の塗り方（DePaint）: 歩数の周期・罠の帯の数・色のずれ（0〜1 に回す）・段の数（0 でなめらか）
  { scope: 'item', pattern: /^de\.period$/, rule: { label: '歩数の周期' } },
  { scope: 'item', pattern: /^de\.bands$/, rule: { label: '罠の帯の数' } },
  { scope: 'item', pattern: /^de\.shift$/, rule: { label: '色のずれ' } },
  { scope: 'item', pattern: /^de\.steps$/, rule: { min: 0, integer: true, label: '段の数' } },
  // フラクタルの色（FractalPaint）: ニュートン法の色の周期・段の数・RGB の倍率・罠の点・帯の数・縞の密度
  { scope: 'item', pattern: /^paint\.period$/, rule: { label: '色の周期' } },
  { scope: 'item', pattern: /^paint\.steps$/, rule: { min: 0, integer: true, label: '段の数' } },
  { scope: 'item', pattern: /^paint\.rgb\.[0-2]$/, rule: { label: '周期の倍率' } },
  { scope: 'item', pattern: /^paint\.trap\.[01]$/, rule: { label: '罠の点' } },
  { scope: 'item', pattern: /^paint\.bands$/, rule: { label: '罠の帯の数' } },
  { scope: 'item', pattern: /^paint\.stripe$/, rule: { label: '縞の密度 s' } },
  // 分野ごとの見方（文書 25）: ⚙ の値（item.view の鍵）と、式の下の ▶ のコマ。端は機能が決める（ここではそろえない）
  { scope: 'item', pattern: /^view\.[A-Za-z][\w.]*$/, rule: { label: '⚙ の値' } },
  { scope: 'item', pattern: /^viewFrame$/, rule: { label: '▶ の位置' } },
  // 配色の色の止まりの位置（PaletteStrip）。配色ごと（主の配色・内側・発散した点）に、止まりの番号で持つ
  { scope: 'item', pattern: /^(palette|insidePalette|divergePalette)\.stop\.\d+$/, rule: { min: 0, max: 1, label: '止まりの位置' } },
]

/** 0 より大きい値だけを受ける欄（もとの type=number の欄が 0 以下を受けずに前の値のままにしていた。PF3） */
export const POSITIVE_ONLY: RegExp = /^(basin\.time|ftle\.time|de\.period|de\.bands|paint\.period|paint\.bands|paint\.rgb\.[0-2])$/

/** 配色の止まりの欄の鍵（prefix は 'palette'・'insidePalette'・'divergePalette'） */
export function stopKey(prefix: string, k: number): string {
  return `${prefix}.stop.${k}`
}

/**
 * 止まりを位置で並べ直したときの、止まりの欄の鍵の移し先（配色を編集・式で止まりを動かして順番が変わったとき、式も同じ止まりに付いていく）。
 * from[i] は新しい並び（並べる前）の i 番目の止まりが、前の何番目だったか（足した止まりは −1）。positions は並べる前の新しい位置。
 * 返すのは、並べた後の止まりと、前の番号の鍵 → 新しい番号の鍵（消えた止まりは null。番号が変わらない鍵は入れない）
 */
export function sortStops<T>(
  prefix: string,
  stops: [number, T][],
  from: number[],
  before: number,
): { stops: [number, T][]; moves: Record<string, string | null> } {
  const order = stops.map((_, i) => i).sort((p, q) => stops[p][0] - stops[q][0] || p - q)
  const moves: Record<string, string | null> = {}
  const kept = new Set<number>()
  order.forEach((i, at) => {
    const old = from[i]
    if (old === undefined || old < 0) return
    kept.add(old)
    if (old !== at) moves[stopKey(prefix, old)] = stopKey(prefix, at)
  })
  for (let old = 0; old < before; old++) if (!kept.has(old)) moves[stopKey(prefix, old)] = null
  return { stops: order.map((i) => stops[i]), moves }
}

/** 鍵の付け替え（moves: 前の鍵 → 新しい鍵、null は消す）。入れ替え（1 ↔ 2）も、前の値から一度に作るので正しい */
export function moveKeys<V>(obj: Record<string, V> | undefined, moves: Record<string, string | null>): Record<string, V> | undefined {
  if (!obj) return obj
  const out: Record<string, V> = {}
  for (const [k, v] of Object.entries(obj)) if (!(k in moves)) out[k] = v
  for (const [k, v] of Object.entries(obj)) {
    const to = moves[k]
    if (to) out[to] = v
  }
  return Object.keys(out).length > 0 ? out : undefined
}

/** 欄の鍵の決まり（知らない鍵なら null） */
export function ruleOf(key: string, scope: Scope = 'global'): FieldRule | null {
  return FIELD_RULES.find((r) => r.scope === scope && r.pattern.test(key))?.rule ?? null
}

/** 数を短く書く（−0 は 0、マイナスは −） */
export function fieldNumber(v: number): string {
  return String(Number(v.toPrecision(6)) || 0).replace(/-/g, '−')
}

/** 決まりで丸め・端へそろえた値。値を変えたら、欄の下の 1 行に出す理由（D5「1〜400 にそろえました」） */
export function applyRule(rule: FieldRule, v: number): { value: number; note?: string } {
  const lo = rule.min ?? -Infinity
  const hi = rule.max ?? Infinity
  const rounded = rule.integer ? Math.round(v) : v
  const value = Math.min(hi, Math.max(lo, rounded))
  if (value === v) return { value }
  if (value !== rounded) {
    const range =
      rule.min !== undefined && rule.max !== undefined
        ? `${fieldNumber(rule.min)}〜${fieldNumber(rule.max)} `
        : rule.min !== undefined
          ? `${fieldNumber(rule.min)} 以上`
          : `${fieldNumber(rule.max!)} 以下`
    return { value, note: `${range}にそろえました` }
  }
  return { value, note: '整数に丸めました' }
}

/** 欄の式を計算する（evaluate は App が今のパラメータと定義で作る。テストでは偽物）。準備待ちなら null */
export function evalField(latex: string, evaluate: Evaluate): FieldState | null {
  if (latex.trim() === '') return { error: '値を入れてください', missing: [] }
  const r = evaluate(latex)
  if (r === null) return null
  if ('error' in r) return { error: r.error, missing: [...new Set(r.missing)] }
  if (!Number.isFinite(r.value)) return { error: '値が有限ではありません', missing: [] }
  return { value: r.value, uses: [...new Set(r.uses)] }
}

/**
 * パラメータ・定義 names が変わったとき計算し直す鍵: 使った名前が names と重なる欄と、まだ計算していない・誤りの欄
 * （誤りの欄は、決めていなかった名前が増えたかもしれないので全部）
 */
export function affected(exprs: FieldExprs, states: Record<string, FieldState | undefined>, names: string[]): string[] {
  return Object.keys(exprs).filter((key) => {
    const s = states[key]
    return !s || 'error' in s || s.uses.some((n) => names.includes(n))
  })
}

/** 欄の下の 1 行の、値の文（「x の最小 = −2（a で動きます）」）。名前は表に出す形（prettyName）で渡す */
export function valueLine(label: string, state: { value: number; uses: string[]; note?: string }, names: string[] = state.uses): string {
  const why = names.length > 0 ? `${names.join(', ')} で動きます` : '式で決めています'
  return `${label} = ${fieldNumber(state.value)}（${why}）${state.note ? `。${state.note}` : ''}`
}

/** 保存データの検査: 文字の値で、鍵の形がその持ち主（全体・式ごと）の表にあるものだけ残す（無ければ undefined） */
export function validFieldExprs(x: unknown, scope: Scope): FieldExprs | undefined {
  if (!x || typeof x !== 'object' || Array.isArray(x)) return undefined
  const kept = Object.entries(x as Record<string, unknown>).filter(
    (e): e is [string, string] => typeof e[1] === 'string' && e[1].trim() !== '' && e[1].length <= 2000 && ruleOf(e[0], scope) !== null,
  )
  return kept.length > 0 ? Object.fromEntries(kept) : undefined
}

// ---- パネルの欄（文書 20 の PF1） ----

/** 欄 1 つの結び付け（部品に渡す）: 書いた式・App が計算した結果・式を書いた（latex）／外した（null） */
export interface FieldBinding {
  expr?: string
  state?: FieldState
  onExpr: (latex: string | null) => void
}

/**
 * パネル（次元・回転・座標系・2D 断面）に渡す欄の持ち主。of はパネルの中の鍵（'slice.3'・'rot.01'・'center.2'・'morph'・'pos'）から
 * 結び付けを返す（App がグループ・式ごと・座標系の本当の鍵に直す）。onAddSlider は「a のスライダーを追加」
 */
export interface FieldHost {
  of: (key: string) => FieldBinding
  onAddSlider: (name: string) => void
  /** 欄の下の 1 行に「a のスライダーは式の一覧にあります」を足す（式の ⚙ の中のパネル。D10） */
  listNote?: boolean
}

/** EditableValue に渡す、式ごとの欄の props（ExpressionItem の fieldProps。決まりの表の鍵・式・式を書いた／外した・App が計算した結果） */
export interface ItemFieldProps {
  field: string
  fieldScope: 'item'
  expr?: string
  onExpr?: (latex: string | null) => void
  exprState?: FieldState
}

/**
 * 式の ⚙ の中の部品（FractalPaint・DePaint・PaletteStrip）に渡す、式ごとの欄の持ち主（文書 20 の PF3）。
 * props は鍵の欄の props、move は鍵の付け替え（配色の止まりを並べ直した・消したとき、式も同じ止まりに付いていく）
 */
export interface ItemFieldHost {
  props: (key: string) => ItemFieldProps
  move: (moves: Record<string, string | null>) => void
}

/** 座標の組 (i, j) の回転角の鍵（'rot.01' は xy。番号は 0〜9 なので 2 桁） */
export function rotKey(i: number, j: number): string {
  return `rot.${i}${j}`
}

/** 回転角・中心の鍵 → 回転角の組 [i, j] か中心の座標の番号（グループの前置きは外して見る）。どちらでもなければ null */
export function rotPartOf(key: string): { pair: [number, number] } | { center: number } | null {
  const m = /^(?:group\.\d+\.)?(?:rot\.(\d)(\d)|center\.(\d+))$/.exec(key)
  if (!m) return null
  return m[3] !== undefined ? { center: Number(m[3]) } : { pair: [Number(m[1]), Number(m[2])] }
}

/** 回転の持ち主 gid（0: 全体・正: グループ）の欄の、全体の鍵（式だけの回転 gid < 0 は item.fieldExprs にそのままの鍵で持つ） */
export function rotOwnerKey(gid: number, key: string): string {
  return gid > 0 ? `group.${gid}.${key}` : key
}

/** 2D 断面の位置の鍵: 平面（xy・yz・zx）で切るときは平面ごと、座標面（SL12）は座標系と固定する座標ごと */
export function flatPosKey(plane: number, coord?: number | null): string {
  return coord === undefined || coord === null ? `flat.pos.${plane}` : `flatCoord.${coord}.pos.${plane}`
}

/**
 * 次元・座標の役割を変えたとき、もう無い欄の鍵: 断面の値は「固定」でなくなった座標（軸・範囲にした・次元を減らした）、
 * 回転角・中心は回転の次元 rotN より先の座標を使うもの。式ごとの回転の鍵（'rot.01'・'center.2'）にも使える
 */
export function staleLayoutKeys(keys: string[], fixed: (k: number) => boolean, rotN: number): string[] {
  return keys.filter((key) => {
    const s = /^slice\.(\d+)$/.exec(key)
    if (s) return !fixed(Number(s[1]))
    const r = rotPartOf(key)
    if (!r) return false
    return 'center' in r ? r.center >= rotN : r.pair[1] >= rotN
  })
}

/** 鍵が表示範囲の欄か。表示範囲の端の名前（'xmin' など）を返す */
export function domainKeyOf(key: string): 'xmin' | 'xmax' | 'ymin' | 'ymax' | 'zmin' | 'zmax' | null {
  const m = /^domain\.([xyz](?:min|max))$/.exec(key)
  return m ? (m[1] as 'xmin') : null
}

// ---- 式ごとの欄（文書 20 の PF2。式の ⚙ と、行の中の累積関数の x₀・リーマン和の n・この式の断面の値） ----

/** 式ごとの欄のうち、式を保存しない欄（累積関数の x₀。値の item.accumAt を保存しないので、式も保存しない。B1） */
export const UNSAVED_ITEM_FIELDS: readonly string[] = ['accumAt']

/** 行の fieldExprs のうち保存する分（式を保存しない欄を除く。残らなければ undefined） */
export function savedItemFieldExprs(x: FieldExprs | undefined): FieldExprs | undefined {
  if (!x) return undefined
  const kept = Object.entries(x).filter(([k]) => !UNSAVED_ITEM_FIELDS.includes(k))
  return kept.length > 0 ? Object.fromEntries(kept) : undefined
}

/**
 * 式ごとの欄の下の 1 行を出す所: 行の中（x₀・n・断面の値は、行の中の操作のすぐ下）か ⚙ のタブ（look・grid・rotate）。
 * C の欄（PF3）は見た目のタブにある
 */
export function itemFieldPlace(key: string): 'accum' | 'riemann' | 'slice' | 'frames' | 'look' | 'grid' | 'rotate' {
  if (key === 'viewFrame') return 'frames'
  if (key === 'accumAt') return 'accum'
  if (key === 'riemann.n') return 'riemann'
  if (/^slice\./.test(key)) return 'slice'
  if (/^grid\./.test(key)) return 'grid'
  if (/^(rot|center)\.\d+$/.test(key)) return 'rotate'
  return 'look'
}

/**
 * 式ごとの欄の、欄の下の 1 行に出す名前。gridAxis は格子線の方向の名前（'x' → 画面の横の座標の名前・'u' → 1 つ目の媒介変数の名前。⚙ の欄と同じ名前にする）、
 * name は断面の座標の名前の出し方（'w_2' → 'w₂'）。知らない鍵は鍵のまま
 */
export function itemFieldLabel(key: string, gridAxis: (a: string) => string = (a) => a, name: (n: string) => string = (n) => n): string {
  if (key === 'paintRange.0') return '色の範囲の最小'
  if (key === 'paintRange.1') return '色の範囲の最大'
  if (key === 'grid.division.uv') return '面の分割数'
  let m = /^grid\.division\.(\w+)$/.exec(key)
  if (m) return `${gridAxis(m[1])} 方向の分割数`
  m = /^grid\.spacing\.(\w+)$/.exec(key)
  if (m) return `${gridAxis(m[1])} 方向の格子線の間隔`
  m = /^slice\.(.+)$/.exec(key)
  if (m) return `この式の ${name(m[1])} の値`
  // C の欄（PF3）: 何番目か・どの成分かを名前に入れる（同じ決まりの欄が並ぶので）
  m = /^(palette|insidePalette|divergePalette)\.stop\.(\d+)$/.exec(key)
  if (m) return `${{ palette: '配色', insidePalette: '内側の配色', divergePalette: '発散した点の配色' }[m[1]]}の止まり ${Number(m[2]) + 1} の位置`
  m = /^fractal\.box\.([0-3])$/.exec(key)
  if (m) return `始めの点の範囲の ${['x₀', 'x₁', 'y₀', 'y₁'][Number(m[1])]}`
  m = /^fractal\.grid\.([01])$/.exec(key)
  if (m) return `始めの点の${['横', '縦'][Number(m[1])]}の数`
  m = /^paint\.rgb\.([0-2])$/.exec(key)
  if (m) return `${'RGB'[Number(m[1])]} の周期の倍率`
  m = /^paint\.trap\.([01])$/.exec(key)
  if (m) return `罠の点 d の ${['Re', 'Im'][Number(m[1])]}`
  // 分野ごとの見方の ⚙（文書 25）: 名前は機能ごとの部品が持つので、鍵を添えて見分ける
  if (key.startsWith('view.')) return `⚙ の値 ${key.slice(5)}`
  return ruleOf(key, 'item')?.label ?? key
}
