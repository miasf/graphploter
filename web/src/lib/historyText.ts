// 「元に戻す」「やり直す」で何を戻したかの短い文（「断面 w = 0.3 に戻しました」）と、ボタンの名前。段の中身は history.ts

import { DEPTH_4D } from './ndView.ts'
import type { Flat, Step } from './history.ts'
import { cycle, planeOf } from './flatSlice.ts'
import { coordName, pairs, prettyName, rotDims } from './params.ts'

const minus = (s: string) => s.replace(/-/g, '−')
/** 表示の数（計算の端数を出さない。値そのものは変えない） */
const num = (v: unknown) => (typeof v === 'number' ? minus(String(Number(v.toPrecision(6)))) : minus(String(v)))
const coord = (k: number) => prettyName(coordName(k))
const parse = (text: string | undefined): any => (text === undefined ? undefined : JSON.parse(text))

/** スライダーの行 a=3・\alpha_{1}=-2.5 の名前と値（値が式や複素数なら value は null）。ほかの行なら null */
export function sliderText(latex: unknown): { name: string; value: string | null } | null {
  const m = typeof latex === 'string' ? /^\s*(?:\\([A-Za-z]+)|([A-Za-z]))(?:_(?:\{(\w+)\}|(\w)))?\s*=(.+)$/.exec(latex) : null
  if (!m) return null
  const rhs = m[5].trim()
  if (/[A-Za-z\\=]/.test(rhs.replace(/\\(?:pi|frac|sqrt|cdot|left|right)|i/g, ''))) return null
  return { name: prettyName((m[1] ?? m[2]) + (m[3] ?? m[4] ?? '')), value: /^-?\d+(\.\d+)?$/.test(rhs) ? minus(rhs) : null }
}

/** 行の項目 → 名前（見せ方・範囲の欄。ここに無い項目は「見せ方」） */
const ROW_KEYS: [RegExp, string][] = [
  [/^(color|backColor)$/, '色'],
  [/^(paintRange|heightColor|bands|curvature)$/, '色の塗り方'],
  [/^(ranges|angleRanges)$/, '範囲'],
  [/^lineWidth$/, '線の太さ'],
  [/^grid$/, '格子'],
  [/^slice$/, 'この式だけの断面'],
  [/^(rotation|center|rotGroup|rotRates)$/, '回転'],
  [/^(coordSys|mapCoord)$/, '座標系'],
  [/^folder$/, 'フォルダ'],
  [/^shadow$/, '射影と断面の札'],
  [/^(complexRow|complexMode|complexZ)$/, '複素数の見方'],
  [/^lines$/, '定義域に描いた線'],
  [/^multiRow$/, '多変数の見方'],
  [/^(riemann|integral\w*)$/, '積分の図'],
  [/^(pane|place)$/, '小窓'],
]

/** 戻した先（「断面 w = 0.3 に」「行 2 の色を」）。now は戻した・進めた後の状態 */
function subject(step: Step, back: boolean, now: Flat): string {
  const keys = new Map(step.patches.map((p) => [p.path, { from: back ? p.after : p.before, to: back ? p.before : p.after }]))
  const at = (path: string) => parse(now[path])
  const change = (path: string) => {
    const k = keys.get(path)
    return k && { from: parse(k.from), to: parse(k.to) }
  }
  /** 変わった番号（並びの長さが違えば null） */
  const moved = (path: string): number[] | null => {
    const c = change(path)
    if (!c || !Array.isArray(c.from) || !Array.isArray(c.to) || c.from.length !== c.to.length) return null
    return c.to.flatMap((v: unknown, k: number) => (JSON.stringify(v) === JSON.stringify(c.from[k]) ? [] : [k]))
  }

  const rows = change('rows#')
  if (rows) {
    const [from, to] = [(rows.from ?? []) as number[], (rows.to ?? []) as number[]]
    const [more, less] = [to.some((id) => !from.includes(id)), from.some((id) => !to.includes(id))]
    if (more && !less) return back ? '消した行を' : '足した行を'
    if (less && !more) return back ? '足した行を消し' : '行を消し'
    if (!more) return '並びを'
    return '行を'
  }

  // 次元と、見せる座標
  const dims = change('space/dims')
  if (dims) return `${dims.to} 次元に`
  const axes = change('space/axes')
  if (axes) return `見せる座標を ${axes.to.map(coord).join(', ')} に`
  const slices = moved('space/slice')
  if (slices?.length) return `断面 ${slices.map((k) => `${coord(k)} = ${num(at('space/slice')[k])}`).join(', ')} に`
  if (keys.has('space/sliceMin') || keys.has('space/sliceMax')) return `断面のスライダーの範囲を ${num(at('space/sliceMin'))} 〜 ${num(at('space/sliceMax'))} に`
  if (keys.has('space/ranges')) return '重ねる座標の範囲を'

  // スライダーの行・行の式
  const ids = parse(now['rows#']) as number[]
  const rowOf = (id: string) => `行 ${ids.indexOf(Number(id)) + 1}`
  for (const path of keys.keys()) {
    const m = /^row\/(\d+)\/latex$/.exec(path)
    if (!m) continue
    const [a, b] = [sliderText(change(path)!.from), sliderText(change(path)!.to)]
    if (a && b && a.name === b.name) return b.value === null ? `${b.name} の値を` : `${b.name} = ${b.value} に`
    return `${rowOf(m[1])} の式を`
  }

  // 回転（全体・グループ・この式だけ）
  const n = rotDims(at('space/dims') ?? 3)
  const rotation = (path: string, whose: string) => {
    const ks = moved(path)
    return ks?.length ? `${whose}回転 ${ks.map((k) => `${pairs(n)[k]?.map(coord).join('') ?? ''} = ${num(at(path)[k])}°`).join(', ')} に` : null
  }
  for (const path of keys.keys()) {
    const m = /^(space|groups\/(\d+)|row\/(\d+))\/rotation$/.exec(path)
    const text = m && rotation(path, m[3] ? `${rowOf(m[3])} の` : m[2] ? `「${at(`groups/${m[2]}/name`)}」の` : '')
    if (text) return text
  }
  if (keys.has('space/center')) return '回転の中心を'

  // 切る向き・位置
  if (keys.has('space/flatPlane')) {
    const [a, b] = cycle((at('space/axes') ?? [0, 1, 2]).map(coord) as [string, string, string], planeOf({ flatPlane: at('space/flatPlane') }))
    return `切る向きを ${a}${b} 平面に`
  }
  if (keys.has('space/flatPos')) {
    const plane = planeOf({ flatPlane: at('space/flatPlane') })
    const to = at('space/flatPos')?.[plane] ?? 0
    return `断面 ${coord((at('space/axes') ?? [0, 1, 2])[plane])} = ${num(to)} に`
  }
  if (keys.has('space/flatTilt')) return '切る面の傾きを'
  if (keys.has('space/flatCoord') || keys.has('space/flatCoordState')) return '座標面の切り方を'
  const cut = change('g/cut')
  if (cut) return cut.to?.enabled && cut.from?.axis === cut.to.axis ? `立体の切り口の位置を ${num(cut.to.pos)} に` : '立体の切り口を'

  const seen = change('g/ndView')
  const differs = (k: string) => JSON.stringify(seen?.from?.[k]) !== JSON.stringify(seen?.to?.[k])
  if (seen && !keys.has('g/flat') && seen.to?.n === seen.from?.n && !differs('look')) return differs('turn') ? '世界の向きを' : differs('strength') ? `4次元の遠近感を ${num(seen.to?.strength ?? DEPTH_4D)}% に` : differs('second') ? (seen.to?.second === undefined ? '2 段目の透視をなしに' : `2 段目の透視の奥行きを ${coord(seen.to.second)} に`) : differs('strength2') ? `2 段目の透視の強さを ${num(seen.to?.strength2 ?? DEPTH_4D)}% に` : differs('depth') ? '透視の奥行きにする座標を' : differs('eye') ? '視点の位置を' : differs('turns') ? '覚えた向きを' : differs('range') ? '範囲の箱の見せ方を' : '世界の巡りを'
  if (seen && !keys.has('g/flat')) return seen.to?.n === seen.from?.n ? `隠れた座標を${seen.to?.look === 'keep' ? '落とすだけ（座標を保つ）' : '透視'}に` : `見る空間を ${seen.to?.n ?? 3}D に`
  if (keys.has('g/flat')) return `${at('g/flat') ? '2D' : '3D'} 表示に`
  if (keys.has('g/flatSlice')) return `2D 表示を${at('g/flatSlice') ? '切り口' : '投影'}に`
  if (keys.has('g/region')) return '表示範囲の形を'
  const ends = (['x', 'y', 'z'] as const).filter((a) => keys.has(`domain/${a}min`) || keys.has(`domain/${a}max`))
  if (ends.length === 1) return `表示範囲 ${ends[0]} を ${num(at(`domain/${ends[0]}min`))} 〜 ${num(at(`domain/${ends[0]}max`))} に`
  if (ends.length) return '表示範囲を'
  if (keys.has('g/aspect2d') || keys.has('g/log2d')) return '軸の目盛りの取り方を'
  if (keys.has('space/perspective')) return `4次元の遠近感を ${num(at('space/perspective'))}% に`
  const beside = change('g/compare')
  if (beside) return !beside.to ? '見方を比べるのを終わりに' : !beside.from ? '2 つの見方を並べて比べるように' : beside.to.at !== beside.from.at ? '比べる図の仕切りを' : '比べる見方を'
  if (keys.has('g/measuring')) return at('g/measuring') ? '計測の見方に' : '計測の見方を終わりに'
  if (keys.has('g/perspective')) return `遠近感を ${num(at('g/perspective'))}% に`
  if (keys.has('space/samples')) return `重ねる枚数を ${num(at('space/samples'))} に`
  if (keys.has('g/resolution') || keys.has('g/implicitResolution') || keys.has('g/findSmall')) return '細かさを'
  if (keys.has('g/dark')) return `${at('g/dark') ? '暗い' : '明るい'}配色に`

  // 行の設定（スライダーの範囲・刻み・色・濃さ・見せ方）
  for (const path of keys.keys()) {
    const m = /^row\/(\d+)\/(\w+)/.exec(path)
    if (!m) continue
    const [, id, key] = m
    if (key === 'slider') {
      const c = change(path)!
      const name = sliderText(at(`row/${id}/latex`))?.name ?? rowOf(id)
      if (c.from?.min !== c.to?.min || c.from?.max !== c.to?.max) return `${name} の範囲を ${num(c.to.min)} 〜 ${num(c.to.max)} に`
      if (c.from?.step !== c.to?.step || c.from?.stepExpr !== c.to?.stepExpr) return `${name} の刻みを${c.to?.step === undefined ? '自動' : ` ${num(c.to.step)} `}に`
      return `${name} のスライダーの設定を`
    }
    if (key === 'opacity') return `${rowOf(id)} の濃さを ${num((at(path) ?? 1) * 100)}% に`
    if (key === 'visible') return `${rowOf(id)} を${at(path) ? '表示' : '非表示'}に`
    if (key === 'note') return `${rowOf(id)} のメモを`
    return `${rowOf(id)} の${ROW_KEYS.find(([re]) => re.test(key))?.[1] ?? '見せ方'}を`
  }
  for (const [head, name] of [['coordSystems', '座標系を'], ['groups', '回転のグループを'], ['folders', 'フォルダを'], ['g/regions', '積分の範囲を'], ['g/reversedRegions', '積分の範囲の向きを'], ['g/integralsShown', '積分の図を']]) {
    for (const path of keys.keys()) if (path.startsWith(head)) return name
  }
  return '設定を'
}

/** 「断面 w = 0.3 に戻しました」「断面 w = 0.5 にやり直しました」。now は戻した・進めた後の状態 */
export function stepText(step: Step, dir: 'undo' | 'redo', now: Flat): string {
  const back = dir === 'undo'
  if (step.sample !== undefined) return back ? `サンプル「${step.sample}」を開く前に戻しました` : `サンプル「${step.sample}」をもう一度開きました`
  const what = subject(step, back, now)
  if (what.endsWith('消し')) return `${what}ました`
  return `${what}${back ? '戻しました' : 'やり直しました'}`
}

/** 元に戻すボタンの名前（どれも同じくらいの幅） */
export function stepName(step: Step): string {
  const rows = step.graph || step.sample !== undefined ? undefined : step.patches.find((p) => p.path === 'rows#')
  if (!rows) return '元に戻す'
  const [before, after] = [parse(rows.before) as number[], parse(rows.after) as number[]]
  if (after.some((id) => !before.includes(id))) return '元に戻す'
  return after.length < before.length ? '削除を戻す' : '移動を戻す'
}
