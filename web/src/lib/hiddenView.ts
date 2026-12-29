// 4 次元以上の表示で、今見えている図が「断面」か「影」かを、式の下に書く文。
// 断面 = 表示していない座標を値で止めた切り口、影 = 表示していない座標の向きにつぶした形（射影）。同じ図形でも形が違うので、必ずどちらかを言う。
// 値はスライダーの今の値から作る（計算し直さずに動かす速い道でも、文が遅れない）。

/** 文を決めるのに要る、行と次元の設定 */
export interface HiddenViewInput {
  dims: number
  /** 画面の横・奥・縦に表示する座標の番号 */
  axes: readonly number[]
  /** 座標の番号順の、断面の値（この式だけの値があれば、それを入れたもの） */
  slice: readonly number[]
  /** 「範囲で重ねる」座標の番号 */
  ranged: readonly number[]
  /** 行の種類の文（計算エンジンの答え） */
  kind: string | undefined
  /** 媒介変数（t・u, v・t₁, …）の数 */
  parameters: number
  /** 媒介変数の図形を、断面で描いているか（⚙ の「断面」） */
  cut: boolean
  /** 等値面を何枚も・塗り分けなど、断面 1 枚でない見せ方か */
  many: boolean
  /** 種類の文を計算したときの断面の値。今の値と違う（動かしている間の速い道）なら、断面の様子を書かない */
  drawnAt?: readonly number[]
  /** 座標の呼び名（無ければ x, y, z, w, w₂, …） */
  names?: (k: number) => string
  /** 式が使う座標の番号（書けば、使わない座標の値を断面の文に入れない） */
  used?: readonly number[]
}

/** 座標 = 値の関係から描く図（切り口になる）の種類の文 */
const RELATION = /^(?:陰関数|不等式の領域|連立方程式|[xyzw][₀-₉\d]* = f\(|複素数の陰関数|範囲で重ねた)/
/** 点の座標から描く図（影になる）の種類の文 */
const PLACED = /^(?:媒介変数表示|点(?:$|（)|点の列|有限集合|像集合)|（(?:曲線|曲面|立体|点) |次元の点の射影/

/** 座標の番号 → 名前（w₂ は添字） */
function usualName(k: number): string {
  if (k < 4) return 'xyzw'[k]
  return `w${[...String(k - 2)].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)]).join('')}`
}

/** 断面の値の書き方（小数 3 桁まで。負号は −） */
function value(v: number): string {
  // 4 桁の小数で書き切れるなら、そのまま（0.3749 を 0.375 と書かない）
  const s = String(+v.toFixed(+v.toFixed(4) === v ? 4 : 3))
  return (s === '-0' ? '0' : s).replace('-', '−')
}

/** 計算エンジンが種類の文に付ける、描けなかった断面の様子（core/src/section_point.rs）→ 1 行に収まる短い文 */
const NOTES: [RegExp, (m: RegExpExecArray) => string][] = [
  [/（この断面は、表示範囲の中では空です）（(ほかの断面には点があります|どの断面も空です)）/, (m) => `空（表示範囲の中。${m[1]}）`],
  [/（この断面は空です）（(ほかの断面には点があります|どの断面も空です)）/, (m) => `空（${m[1]}）`],
  [/（この断面は、表示範囲の中では空です）/, () => '空（表示範囲の中）'],
  [/（この断面は、表示範囲の外にあります。\([^()]*\) の近く）/, () => '表示範囲の外'],
  [/（この断面は空です）/, () => '空'],
  [/（この断面は、すべての点が入ります。塗っていません）/, () => 'すべての点を含む（塗っていません）'],
  [/（この断面は、調べた点はすべて入ります。境界の面が見つからないので、塗っていません）/, () => '調べた点はすべて含む（境の面が無いので、塗っていません）'],
  [/（この断面は 1 点 (\([^()]*\)) だけ）/, (m) => `1 点 ${m[1]} だけ`],
  [/（この断面の点は見つかりません。空とは言い切れません）/, () => '点が見つからない（空とは限らない）'],
]

/** 影の色分け（⚙「隠れた成分の値で色を付ける」。core/src/lib.rs の color_by_hidden）の注 */
const COLORS = /（色は (\S+) の値: (紫 \S+ 〜 黄 [^）]+)）/

/** 曲率の色（⚙・帯。core/src/lib.rs の paint_curvature）の注。範囲は色の帯に出ているので外し、どこでも 0 の面だけ短く書く */
const CURVATURE = /（色は\S+曲率 [HK]: 青 [^（）]+ 〜 白 0 〜 赤 [^（）]+）/
const FLAT_CURVATURE = /（色は\S+曲率 [HK]: ([HK] ≈ 0)（[^（）]*））/

/** 種類の文 → 影の色（座標の名前と、両端の値）。色を付けていなければ null */
export function hiddenColorOf(kind: string | undefined): { name: string; lo: string; hi: string } | null {
  const m = COLORS.exec(kind ?? '')
  const ends = m && /^紫 (\S+) 〜 黄 (.+)$/.exec(m[2])
  return ends ? { name: m[1], lo: ends[1], hi: ends[2] } : null
}

/**
 * 種類の文から、断面の様子・影の色・曲率の色の部分を外す（どれも、選んだときに説明が 2 行に伸びて下の行が動く）。様子は「断面 w = 1」の行に続けて書く（種類の文に足すと、w を動かして断面が消えた所で
 * 説明が 2 行に伸び、下の行が動く。docs/ui-layout.md）
 */
export function withoutSectionNote(kind: string): string {
  return NOTES.reduce((k, [r]) => k.replace(r, ''), kind).replace(COLORS, '').replace(CURVATURE, '').replace(FLAT_CURVATURE, '（$1）')
}

/** 種類の文の、断面の様子の短い文（無ければ空） */
function sectionNote(kind: string): string {
  for (const [r, say] of NOTES) {
    const m = r.exec(kind)
    if (m) return say(m)
  }
  return ''
}

/** 点の座標で決まる図形（影になる）か、等式・不等式（断面になる）か。どちらでもなければ null */
export function shownAs(kindText: string | undefined, parameters: number): 'placed' | 'relation' | null {
  if (!kindText) return null
  // 名前を付けた図 `A の定義（不等式の領域…` は、中の種類で
  const kind = kindText.replace(/^\S+ の定義（(?=.)/, '')
  if (parameters > 0 || PLACED.test(kind) || PLACED.test(kindText)) return 'placed'
  return RELATION.test(kind) ? 'relation' : null
}

/** 式の下に書く文。4 次元より低い表示・図の無い行では null */
export function hiddenViewText(v: HiddenViewInput): string | null {
  if (v.dims < 4 || !v.kind) return null
  const name = v.names ?? usualName
  const hidden = Array.from({ length: v.dims }, (_, k) => k).filter((k) => !v.axes.includes(k) && (!v.used || v.used.includes(k)))
  if (hidden.length === 0) return null
  const as = shownAs(v.kind, v.parameters)
  const placed = as === 'placed'
  if (placed && !v.cut) {
    const color = COLORS.exec(v.kind)
    // 成分の数だけの座標にある図形（宣言を使った行の「実 3 次元の中にあります」）は、無い成分の向きにはつぶしていない
    const own = Number(/実 (\d+) 次元の中にあります/.exec(v.kind)?.[1] ?? Infinity)
    while (hidden.length > 0 && hidden[hidden.length - 1] >= own) hidden.pop()
    if (hidden.length === 0) return null
    // 色の範囲も同じ行に（色を付けたとき・外したときに、下の行が動かない）
    return color ? `射影（色は ${color[1]}: ${color[2]}）` : `射影（${hidden.map(name).join('・')} の向き）`
  }
  if (as === null) return null
  const fixed = hidden.filter((k) => !v.ranged.includes(k))
  const moved = hidden.filter((k) => v.ranged.includes(k))
  const at = fixed.map((k) => `${name(k)} = ${value(v.slice[k] ?? 0)}`).join(', ')
  // 動かした座標だけを書く（v = 0 で止めたまま u だけを動かした跡）。どれを動かしたかが分からなければ、全部
  if (v.many) return `断面を重ねた図（${(moved.length > 0 ? moved : hidden).map(name).join('・')} を動かした切り口${moved.length > 0 && at ? `。${at}` : ''}）`
  if (moved.length > 0) return `${moved.map(name).join('・')} の範囲で重ねた射影${at ? `（${at} の断面）` : ''}`
  const fresh = !v.drawnAt || fixed.every((k) => Math.abs((v.drawnAt![k] ?? 0) - (v.slice[k] ?? 0)) < 1e-12)
  const note = fresh ? sectionNote(v.kind) : ''
  return `断面 ${at}${note ? ` — ${note}` : ''}`
}
