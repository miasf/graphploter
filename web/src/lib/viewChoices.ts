// 式のすぐ下の、見せ方の切り替え（ViewStrip.svelte）に並べるもの。⚙ の中の同じ設定と同じ値を変える（⚙ には細かい設定が残る）。
// 行の種類ごとに 1 組だけ。選べるものが 2 つより少ない行には出さない
import { DEFAULT_HIDDEN, type ComplexMode, type HiddenStyle, type VolumeLook } from './types.ts'

export interface ViewChoice {
  id: string
  /** 短い名前（式の一覧の幅に全部並ぶ長さ） */
  label: string
  title: string
  /** 今の表示では効かないわけ（押せない形で出しておく。並びと高さは変えない） */
  off?: string
}
export interface ViewGroup {
  /** 今は効かない（押せない形で出しておく） */
  idle?: boolean
  /** 何の見せ方か（読み上げ・説明用） */
  name: string
  value: string
  choices: ViewChoice[]
}

export interface ViewRow {
  flat: boolean
  /** 式が使っている、画面に出していない座標の名前 */
  hidden: string[]
  style: HiddenStyle
  /** 不等式の領域 */
  region: boolean
  /** 等式 F = 0（F の値を色で見せられる） */
  implicit: boolean
  /** 3 変数の関数 f(x, y, z)（いつも値の格子） */
  scalar?: boolean
  /** 値の格子の描き方（切り欠き・霧） */
  look?: VolumeLook
  /** w = f(x, y, z) の形（値で塗れる。[`solvedFor`]） */
  solved: boolean
  /** 通過範囲を重ねられる（等式・不等式） */
  relation: boolean
  field?: 'arrows' | 'lic' | 'both'
  /** 媒介変数が 3 つ以上の図形 */
  drawMode?: string
  params: number
  /** 切れる座標の名前（断面にできるとき） */
  section?: string
  motion?: boolean
  relationView?: { value: string; square: boolean; arrows: boolean }
  /** 値が複素数の行 */
  complex?: 'plane' | 'implicit' | 'value'
  complexMode?: ComplexMode
  curve?: boolean
  /** z = f(x, y) の面・等式の面の色 */
  surface?: { height: boolean; heightOn: boolean; curvature: boolean; curvatureOn?: 'gauss' | 'mean' }
}

/** 「隠れた座標 = 式」の形か（どちらかの辺が、その座標だけ） */
export function solvedFor(latex: string, names: readonly string[]): boolean {
  const sides = latex.split('=')
  return sides.length === 2 && sides.some((s) => names.includes(s.replace(/\\[,;:! ]|[\s{}_]/g, '')))
}

/** 値の色で塗る見せ方か（色の範囲は、隠れた座標の範囲を決めていなければ値の全体） */
export const paintsValues = (mode: HiddenStyle['mode']) => mode === 'volume' || mode === 'planes'

/** w = f(x, y, z) を打ったときの初めの見せ方: 値を色で（切らずに中が見える透かし） */
const FIRST: HiddenStyle = { ...DEFAULT_HIDDEN, mode: 'volume' }
/** 「隠れた座標 = x, y, z を使う式」か（`w=3` などは、断面のまま） */
const graphOf = (latex: string, names: readonly string[]) => solvedFor(latex, names) && /[xyz]/.test(latex.replace(/\\[A-Za-z]+/g, ' '))
/**
 * 式を打ち替えたときの見せ方。まだ選んでいない行が w = f(x, y, z) の形になったら、色で値が読める見せ方で始める。
 * その形でなくなったら、付けた見せ方を外す（自分で選んだ見せ方は変えない）。変えないなら undefined
 */
export function firstView(before: string, after: string, names: readonly string[], now: HiddenStyle | undefined): { hidden: HiddenStyle | undefined; look: VolumeLook | undefined } | undefined {
  const [was, is] = [graphOf(before, names), graphOf(after, names)]
  if (is && !was && now === undefined) return { hidden: { ...FIRST }, look: 'shells' }
  if (was && !is && now !== undefined && JSON.stringify(now) === JSON.stringify(FIRST)) return { hidden: undefined, look: undefined }
  return undefined
}


const c = (id: string, label: string, title: string): ViewChoice => ({ id, label, title })

/** 等式 F = 0 の、F の値を色で読む見せ方。3 次元の等式と、隠れた座標を使う等式（今の断面の上の値）で同じもの */
const FIELD_LOOKS: Partial<Record<VolumeLook, string>> = { shells: 'fieldshells', cut: 'fieldcut', grains: 'fieldgrains', fog: 'field' }
const FIELD_CHOICES = [
  c('fieldshells', '値の透かし', '切らずに、F の値の目盛りごとの面を薄い殻で重ねる（色 = 値）'),
  c('fieldcut', '値の切り欠き', '箱の中を F の値の色で塗り、手前の角を切り開いて中を見せる（色 = 値）'),
  c('fieldgrains', '値の粒', '小さな球を並べる。色 = F の値、球の体積 ∝ |F|'),
  c('field', '値の霧', 'F の値を、色と濃さで箱の全体に'),
]
/** 面を曲がり方の色で塗る */
const CURVATURES = [c('gauss', 'ガウス曲率', '曲がり方 K を色で（正は赤・負は青）'), c('mean', '平均曲率', '曲がり方 H を色で')]
/** F の値の見せ方なら、値の格子の描き方。違えば undefined */
export function fieldLook(id: string): VolumeLook | undefined {
  return (Object.keys(FIELD_LOOKS) as VolumeLook[]).find((k) => FIELD_LOOKS[k] === id)
}

/** 断面だけ・通過範囲を重ねる・通過範囲だけ、の今の値 */
export function hiddenChoice(s: HiddenStyle, look: VolumeLook = 'fog'): string {
  if (s.mode === 'volume' && look !== 'fog') return look
  if (s.mode === 'field') return FIELD_LOOKS[look] ?? look
  return s.mode === 'slice' ? (s.shell ? 'both' : 'slice') : s.mode
}
/** 選んだものを、見せ方の設定に直す */
export function hiddenPatch(id: string): Partial<HiddenStyle> {
  if (id === 'shells' || id === 'cut' || id === 'grains') return { mode: 'volume', shell: undefined }
  if (fieldLook(id)) return { mode: 'field', shell: undefined }
  if (id === 'both') return { mode: 'slice', shell: true }
  if (id === 'slice') return { mode: 'slice', shell: undefined }
  return { mode: id as HiddenStyle['mode'] }
}

export function viewGroup(r: ViewRow): ViewGroup | null {
  if (r.hidden.length > 0) {
    const w = r.hidden.join('・')
    const list = [c('slice', '断面', `${w} を今の値で止めた切り口`)]
    if (r.relation) list.push(c('stack', '通過範囲', `${r.hidden[0]} を動かしたとき通る範囲の全体（その向きにつぶした影）`))
    if (r.relation && !r.flat) list.push(c('both', '両方', `切り口に、${r.hidden[0]} を動かしたとき通る範囲の全体を薄く重ねる`))
    if (!r.flat) list.push(c('layers', '重ね描き', `${r.hidden[0]} の値を等分した切り口を何枚も。色が値`))
    if (r.solved && !r.flat) list.push(c('shells', '透かし', `切らずに、${w} の値の目盛りごとの面を薄い殻で重ねて中まで見せる（色 = 値）`), c('cut', '切り欠き', `箱の中を ${w} の値の色で塗り、手前の角を切り開いて中を見せる（色 = 値）`), c('grains', '粒', `小さな球を並べる。色 = ${w} の値、球の体積 ∝ |値|`))
    // 2D では、どの値の見せ方も断面の塗り
    if (r.solved) list.push(c('planes', '塗り分け', '平面の上を値の色で塗る'), ...(r.flat ? [] : [c('volume', '霧', '値に色と濃さを付けて重ねる')]))
    else if (r.region && !r.flat) list.push(c('fog', '霧', '領域の中身を薄く塗る'))
    // 2D では、F の値もどの見せ方でも同じ断面の塗り
    else if (r.implicit) list.push(...(r.flat ? [c('field', '塗り分け', '平面の上を F の値の色で塗る')] : FIELD_CHOICES))
    // 2D には「両方」が無い（切り口だけを描く）ので、断面を選んでいるように出す
    const now = r.flat ? hiddenChoice(r.style) : hiddenChoice(r.style, r.look)
    return { name: `${w} の見せ方`, value: r.flat && now === 'both' ? 'slice' : r.flat && now === 'volume' ? 'planes' : r.flat && r.style.mode === 'field' ? 'field' : now, choices: list }
  }
  if (r.relationView) {
    const { value, square, arrows } = r.relationView
    const list = [c('dots', '点', '格子の点で')]
    if (square) list.push(c('digraph', '有向グラフ', '元を点、関係を矢印で'), c('closure', '＋閉包', '有向グラフに推移閉包を足す'), c('hasse', 'ハッセ図', '順序の図'))
    if (arrows) list.push(c('arrows', '矢印図', '左の集合から右の集合への矢印'))
    return list.length > 1 ? { name: '関係の見せ方', value, choices: list } : null
  }
  if (r.field) return { name: 'ベクトル場の見せ方', value: r.field, choices: [c('arrows', '矢印', '格子の点の矢印'), ...[c('lic', '流れの筋', '向きに沿った筋の模様（LIC）'), c('both', '両方', '筋の模様に矢印を重ねる')].map((v) => (r.flat ? v : { ...v, off: '2D 表示にすると選べます' }))] }
  if (r.motion !== undefined) return { name: '反復の見せ方', value: r.motion ? 'motion' : 'fixed', choices: [c('fixed', '塗り', '反復の結果で平面を塗る'), c('motion', '点の動き', '点を反復で動かす')] }
  if (r.params >= 3 && r.drawMode) {
    const list = [c('sheets', '面', r.params === 3 ? '範囲の直方体の 6 つの面の像' : '媒介変数を 2 つずつ動かした面'), c('edges', '辺', '辺の像だけ')]
    if (r.params <= 4) list.push(c('outline', '外側', '影のいちばん外側の境界'))
    if (r.params <= 4 && r.section) list.push(c('section', '断面', `${r.section} の値で切る`))
    return { name: '図形の見せ方', value: r.drawMode, choices: list }
  }
  if (r.complex === 'implicit' && !r.flat)
    return { name: '複素数の等式の見せ方', value: r.complexMode ?? 'off', choices: [c('off', '曲線', 'Re F = Im F = 0'), c('abs', '|F| = 1', '色は arg F'), c('re', 'Re F = 0', '色は F'), c('im', 'Im F = 0', '色は F')] }
  if (r.complex === 'plane' && !r.flat)
    return { name: '縦の軸', value: r.complexMode ?? 'off', choices: [c('off', '平面', '縦は 0'), ...(r.curve ? [c('param', '媒介変数', '縦を媒介変数に')] : []), c('abs', '|f|', '縦を絶対値に'), c('arg', 'arg f', '縦を偏角に'), c('re', 'Re f', '縦を実部に'), c('im', 'Im f', '縦を虚部に')] }
  if (r.region && !r.flat) return { name: '領域の見せ方', value: r.style.mode === 'fog' ? 'fog' : 'slice', choices: [c('slice', '面', '境目の面'), c('fog', '霧', '領域の中身を薄く塗る')] }
  if (r.scalar && !r.flat) return { name: '値の見せ方', value: r.look ?? 'shells', choices: [c('shells', '透かし', '切らずに、値の目盛りごとの面を薄い殻で重ねて中まで見せる（色 = 値）'), c('cut', '切り欠き', '箱の中の値を色で塗り、手前の角を切り開いて中を見せる（色 = 値）'), c('grains', '粒', '小さな球を並べる。色 = 値、球の体積 ∝ |値|'), c('slices', '3 断面', '1 点を通る 3 枚の面を、値の色で塗る。点は小窓の十字で動かす（色 = 値）'), c('fog', '霧', '値に色と濃さを付けて重ねる')] }
  if (r.implicit && !r.flat) {
    const s = r.surface
    const bends = s?.curvature ? CURVATURES : []
    return { name: '等式の見せ方', value: r.style.mode === 'field' ? (FIELD_LOOKS[r.look ?? 'shells'] ?? 'slices') : (s?.curvatureOn ?? 'slice'), choices: [c('slice', '面', 'F = 0 の面'), ...FIELD_CHOICES, ...bends] }
  }
  if (r.surface && !r.flat) {
    const s = r.surface
    const list = [c('plain', '単色', '式の色で')]
    if (s.height) list.push(c('height', '高さの色', '高さを色で'))
    if (s.curvature) list.push(...CURVATURES)
    return list.length > 1 ? { name: '面の色', value: s.curvatureOn ?? (s.heightOn ? 'height' : 'plain'), choices: list } : null
  }
  return null
}
