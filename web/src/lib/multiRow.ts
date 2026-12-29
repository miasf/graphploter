// 多変数関数の定義の行（f(x, y, z) = …、F(x, y, z, w) = (…, …) など）の見方。画面に依らない中身（文書 44 の CN11）。
//
// 定義の行だけでは図の決まらない型に、行の下の帯（MultiStrip.svelte）で見方を付ける。図は、今ある書き方の行に直して頼む:
//   4 成分以上の曲線 p(t) と、隠れた成分の色、
//   等値面 f(x, y, z) = c、霧 f(x, y, z)、曲面 F(u, v)、交線 F(x, y, z) = (a, b)、成分 F(x, y, z)·(0, 1) = c
// 4 つ目からの引数は、値を決めて切った断面。値はどれも計算エンジンの答えで、ここでは計算しない。

import { latexToText } from './latex.ts'
import { functionDefinitionName } from './params.ts'

/** off: 定義の行の今までの図。level: 値が c の点の全部。part は level の、成分 1 つ。path: 4 成分以上の曲線（part は色にする成分） */
export type MultiView = 'off' | 'level' | 'shells' | 'cut' | 'grains' | 'fog' | 'slices' | 'field' | 'surface' | 'curve' | 'path'

export interface MultiRow {
  view: MultiView
  /** 等値面の値（成分ごと）。無い成分は、関数の値から決める */
  c: (number | null)[]
  /** 4 つ目からの引数の値 */
  at: number[]
  /** level で見る成分の番号 */
  part: number
  /** 組を値にする関数の、成分でなく大きさ |F| の図（等値面・霧。2 変数なら高さ）。値 c は、成分の後ろ（番号 outs）に覚える */
  norm?: true
  /** 押した点（空間の点・曲面の (x, y)・曲線の t。4 つ目からの引数は at） */
  probe?: number[]
}

export interface MultiSource {
  /** 計算エンジンの名前 */
  name: string
  /** 式の欄の書き方の名前（値を聞くとき） */
  latexName: string
  /** 仮引数の名前（計算エンジンの書き方） */
  args: string[]
  /** 値の成分の数（数なら 1） */
  outs: number
  /** 計算エンジンの定義の文 */
  def: string
}

/** 一番外の「,」で分ける。括弧が合わなければ null */
function topParts(s: string): string[] | null {
  const out: string[] = []
  let [depth, from] = [0, 0]
  for (let i = 0; i < s.length; i++) {
    if ('([{⦃'.includes(s[i])) depth++
    else if (')]}⦄'.includes(s[i])) depth--
    else if (s[i] === ',' && depth === 0) {
      out.push(s.slice(from, i))
      from = i + 1
    }
    if (depth < 0) return null
  }
  return depth === 0 ? [...out, s.slice(from)] : null
}

/** 右辺が組 (a, b, …) なら成分の数、数なら 1 */
function outsOf(body: string): number {
  const s = body.trim()
  if (s[0] !== '(' || s[s.length - 1] !== ')') return 1
  return topParts(s.slice(1, -1))?.length ?? 1
}

const cache = new Map<string, MultiSource | null>()

/** 帯を出す行なら、その読み方。引数が 3 つ以上か、座標 (x, y) から 3 つの成分への写像か、4 成分以上の曲線 */
export function multiSourceOf(latex: string): MultiSource | null {
  const known = cache.get(latex)
  if (known !== undefined) return known
  if (cache.size > 300) cache.clear()
  const out = read(latex)
  cache.set(latex, out)
  return out
}

function read(latex: string): MultiSource | null {
  const head = /^\s*((?:\\(?!left|right|mathbb)[A-Za-z]+(?:\{[^{}]*\})?|[A-Za-z])(?:_(?:\{\w+\}|\w))?)\s*(?:\\left)?\s*\(/.exec(latex)
  if (!head) return null
  let def: string
  try {
    def = latexToText(latex).trim()
  } catch {
    return null
  }
  const name = functionDefinitionName(def)
  const m = /^[^(=]*\(([^()=]*)\)\s*=([^=].*)$/s.exec(def)
  if (!name || !m) return null
  const args = m[1].split(',').map((a) => a.trim().replace(/^\{(\w+)\}$/, '$1'))
  // 条件・集合・写像を値にする定義と、集合・関数を引数に取る定義は、ほかの見方がある
  if (args.some((a) => !/^[A-Za-z]\w*$/.test(a) || /^[A-Z]/.test(a)) || new Set(args).size !== args.length) return null
  if (/[<>≤≥≠;|∧∨¬⇒⇐⇔∪∩∖∈∉⦃⦄↦[\]ℂ]/.test(m[2])) return null
  const outs = outsOf(m[2])
  const plane = args.length === 2 && args[0] === 'x' && args[1] === 'y' && outs === 3
  const path = args.length === 1 && outs > 3 && !/^[xyzw]\d*$/.test(args[0])
  if (!plane && !path && (args.length < 3 || args.length > 9 || outs > 9)) return null
  return { name, latexName: head[1], args, outs, def }
}

export interface MultiChoice {
  view: MultiView
  part: number
  label: string
  title: string
}

/** その型で選べる見方 */
export function multiChoices(s: MultiSource): MultiChoice[] {
  const one = (view: MultiView, label: string, title: string, part = 0): MultiChoice => ({ view, part, label, title })
  if (s.args.length === 1)
    return Array.from({ length: s.outs - 3 }, (_, k) => one('path', s.outs === 4 ? '残りを色に' : `色 = 成分 ${k + 4}`, `${k + 4} つ目の成分の値で、曲線に色を付ける`, k + 3))
  if (s.args.length === 2) return [one('surface', '曲面', '(x, y) を動かしたときの値の点の集合（像）')]
  if (s.outs === 1)
    return [
      one('shells', '透かし', '値の目盛りごとの等値面を半透明で重ね、内部まで表示する（色 = 値）'),
      one('cut', '切り欠き', '箱の中の値を色で塗り、手前の角を切り開いて中を見せる（色 = 値）'),
      one('level', '等値面', '値が c になる点の集合（逆像）'),
      one('grains', '粒', '小さな球を並べる。色 = 値、球の体積 ∝ |値|'),
      one('slices', '3 断面', '1 点を通る 3 枚の面を、値の色で塗る。点は小窓の十字で動かす（色 = 値）'),
      one('fog', '霧', '空間の各点の値を、色と濃さで'),
    ]
  const parts = Array.from({ length: s.outs }, (_, k) => one('level', `成分 ${k + 1}`, `${k + 1} つ目の成分が c になる点の集合`, k))
  if (s.outs === 2) return [one('curve', '交線', '2 つの成分が、どちらも決めた値になる点の集合（逆像）'), ...parts]
  if (s.outs === 3 && s.args.length > 3) return [one('field', '場', '残りの引数を決めたときの、点ごとの矢印'), ...parts]
  return parts
}

/** 式を打ったときの初めの見方。空間の場（ℝ³ からの組）は矢印のまま。残りの引数は 1（0 だと xw のような式がつぶれる） */
export function newMultiRow(s: MultiSource): MultiRow {
  const first = multiChoices(s)[0]
  const drawn = s.args.length === 3 && s.outs > 1
  return { view: drawn ? 'off' : first.view, c: [], at: s.args.slice(3).map(() => 1), part: first.part }
}

const text = (v: number) => (v < 0 ? `(${v})` : String(v))

/** 計算エンジンに渡す行（見方が無ければ null = 定義の行のまま）。level は、決めていない値の代わり */
export function multiPlot(s: MultiSource, r: MultiRow | undefined, level: (part: number) => number): string | null {
  // 曲線は、色を外しても描く（4 つ目からの成分をつぶした影）
  if (r && s.args.length === 1) {
    if (s.outs === 4) return `${s.name}(t)`
    const hidden = Math.min(Math.max(r.part, 3), s.outs - 1)
    const body = s.def.slice(s.def.indexOf('=') + 1).trim()
    const parts = topParts(body.slice(1, -1))!
    // 行に書ける曲線の文字は t なので、仮引数に t を入れる（右辺は掛け算の記号を省いた文 2s なので、文字列で書き換えない）
    const part = (p: number) => (s.args[0] === 't' ? parts[p].trim() : `@at(${parts[p].trim()},${s.args[0]},t)`)
    return `(${[0, 1, 2, hidden].map(part).join(',')})`
  }
  if (r?.norm && s.outs > 1) {
    if (s.args.length === 2) return `z=abs(${s.name}(x,y))`
    const size = `abs(${s.name}(${['x', 'y', 'z', ...s.args.slice(3).map((_, k) => text(r.at[k] ?? 1))].join(',')}))`
    return r.view === 'fog' || r.view === 'shells' || r.view === 'cut' || r.view === 'grains' ? size : `${size}=${r.c[s.outs] ?? level(s.outs)}`
  }
  if (!r || r.view === 'off' || !multiChoices(s).some((c) => c.view === r.view)) return null
  if (r.view === 'surface') return `${s.name}(u,v)`
  const at = s.args.slice(3).map((_, k) => text(r.at[k] ?? 1))
  const call = `${s.name}(${['x', 'y', 'z', ...at].join(',')})`
  const value = (k: number) => r.c[k] ?? level(k)
  if (r.view === 'curve') return `${call}=(${value(0)},${value(1)})`
  if (r.view !== 'level') return call
  if (s.outs === 1) return `${call}=${value(0)}`
  const part = Math.min(r.part, s.outs - 1)
  return `${call}*(${Array.from({ length: s.outs }, (_, k) => (k === part ? 1 : 0)).join(',')})=${value(part)}`
}

/** 関数の値の様子を見る点（表示範囲の箱の中の 27 点と、その 5 分の 1 の大きさの 27 点。真ん中の近くだけ大きい関数もあるので） */
export function samplePoints(box: readonly (readonly [number, number])[]): number[][] {
  const at = [-0.32, -0.06, 0.21]
  return [1, 0.2].flatMap((size) =>
    Array.from({ length: 27 }, (_, k) => [k % 3, Math.floor(k / 3) % 3, Math.floor(k / 9)].map((i, d) => (box[d][0] + box[d][1]) / 2 + (box[d][1] - box[d][0]) * size * at[(i + d) % 3])),
  )
}

const tidy = (v: number, digits = 2) => Number(v.toPrecision(digits))

/** 残りの引数を動かしても変えない、値の色の範囲を決める点（箱の中の 27 点） */
export function paintPoints(box: readonly (readonly [number, number])[]): number[][] {
  const at = [-0.45, 0.05, 0.4]
  return Array.from({ length: 27 }, (_, k) => [k % 3, Math.floor(k / 3) % 3, Math.floor(k / 9)].map((i, d) => (box[d][0] + box[d][1]) / 2 + (box[d][1] - box[d][0]) * at[i]))
}

/** 値の見本 → 色の範囲（両端の 5 % は端の色）。値が 1 つしか無ければ null（計算エンジンの範囲のまま） */
export function paintFrom(values: readonly number[]): [number, number] | null {
  const v = values.filter(Number.isFinite).sort((a, b) => a - b)
  if (v.length < 10) return null
  const [lo, hi] = [v[Math.floor(v.length * 0.05)], v[Math.ceil(v.length * 0.95) - 1]].map((x) => tidy(x))
  return hi > lo ? [lo, hi] : null
}

/** 値の見本 → 等値面の初めの値（真ん中の値をきりよく）とスライダーの範囲 */
export function levelsFrom(values: readonly number[]): { c: number; lo: number; hi: number } | null {
  const v = values.filter(Number.isFinite).sort((a, b) => a - b)
  if (v.length === 0) return null
  const [lo, hi] = [v[0], v[v.length - 1]]
  if (hi - lo < 1e-12) return { c: tidy(lo, 6), lo: lo - 1, hi: hi + 1 }
  const mid = v[Math.floor(v.length / 2)]
  const c = tidy(mid, 1)
  return { c: c > lo && c < hi ? c : tidy(mid, 6), lo: tidy(lo), hi: tidy(hi) }
}

/** 今見ている物の 1 行の文。hidden は、曲線の色にした座標の名前（4 次元以上の表示のとき） */
export function multiText(s: MultiSource, r: MultiRow | undefined, hidden?: string): string {
  if (s.args.length === 1) {
    if (!r) return '見方を選ぶと図が出ます'
    const shape = hidden ? '射影の曲線' : '成分 1〜3 の曲線（射影）'
    return r.view === 'path' ? `${shape}、色 = ${hidden ?? `成分 ${Math.max(r.part, 3) + 1}`}` : shape
  }
  if (!r || r.view === 'off') return s.outs > 1 && s.args.length <= 3 ? '今は矢印（ベクトル場）' : '見方を選ぶと図が出ます'
  const cut = s.args.length > 3 ? `（${s.args.slice(3).join(', ')} を決めた断面）` : ''
  const f = s.latexName.replace(/[\\{}]/g, '')
  if (r.norm && s.outs > 1) return (s.args.length === 2 ? `高さ = |${f}|` : r.view === 'fog' || r.view === 'shells' || r.view === 'cut' || r.view === 'grains' ? `領域の各点の |${f}|` : `|${f}| = c の点の集合（逆像）`) + cut
  const what = {
    level: s.outs > 1 ? `成分 ${r.part + 1} = c の点の全部` : 'f = c の点の集合（逆像）',
    shells: '領域の各点の値',
    cut: '領域の各点の値',
    grains: '領域の各点の値',
    fog: '領域の各点の値',
    slices: '領域の各点の値',
    field: '点ごとの矢印',
    surface: '値の点の集合（像）',
    curve: '2 つの成分を決めた点の集合（逆像）',
    path: '',
  }[r.view]
  return what.replace(/^f /, `${f} `) + cut
}

/** 保存したもの・共有リンクから来たものを確かめる */
export function savedMultiRow(v: unknown): MultiRow | undefined {
  if (!v || typeof v !== 'object') return undefined
  const o = v as Record<string, unknown>
  const views: MultiView[] = ['off', 'level', 'shells', 'cut', 'grains', 'fog', 'slices', 'field', 'surface', 'curve', 'path']
  if (!views.includes(o.view as MultiView)) return undefined
  const ok = (x: unknown): x is number => typeof x === 'number' && Number.isFinite(x) && Math.abs(x) < 1e30
  const list = (x: unknown) => (Array.isArray(x) ? x.slice(0, 10) : [])
  return {
    view: o.view as MultiView,
    c: list(o.c).map((x) => (ok(x) ? x : null)),
    at: list(o.at).map((x) => (ok(x) ? x : 0)),
    part: Number.isInteger(o.part) && (o.part as number) >= 0 && (o.part as number) < 9 ? (o.part as number) : 0,
    ...(o.norm === true ? { norm: true as const } : {}),
    ...(Array.isArray(o.probe) && o.probe.length > 0 && o.probe.length < 4 && o.probe.every(ok) ? { probe: o.probe as number[] } : {}),
  }
}
