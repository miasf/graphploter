// 複素関数による写像（core/src/views/complex_map.rs。鍵の意味もそこの表）の、欄を出す行の見分けと、値の読み書き。画面を使わない計算だけ（テストする）
import type { PlotItem } from '../types'
import type { ViewValue } from './panels'

type Row = Pick<PlotItem, 'latex' | 'param' | 'error' | 'kind' | 'scene'> & { view?: PlotItem['view'] }

export const MODE = 'cm'
export type MapLook = 'bend' | 'sheets' | 'checker'

/** 見せ方（行の種類によらず同じ順。使えないものは薄く出す） */
export const LOOKS: readonly (readonly [MapLook, string])[] = [
  ['bend', '小さな円の像と、方向ごとの微分'],
  ['sheets', '像の重なりの枚数'],
  ['checker', '市松模様の像'],
]

const tidy = (latex: string) =>
  latex
    .replace(/\\(?:left|right|bigl|bigr|Bigl|Bigr|displaystyle)(?![a-zA-Z])|\\[,;:! ]/g, '')
    .replace(/\s+/g, '')

const NAME = String.raw`(?:[A-Za-z]|\\[A-Za-z]+)(?:_(?:\w|\{\w+\}))?`
const FUNCTION = new RegExp(String.raw`^[A-Za-z](?:_(?:\w|\{\w+\}))?\((?:z|w|\\zeta)\)=`)
const ARROW = /^(?:z|w|\\zeta)\\(?:long)?mapsto/
const SET_NAME = String.raw`(?:[A-Z]|\\(?:Omega|Gamma|Delta))(?:_(?:\w|\{\w+\}))?`
/** f(D)・E=f(D)・f({…})。大文字 1 つの P(A)・E(X) は写像の像でない */
const IMAGE = new RegExp(String.raw`^(?:${SET_NAME}=)?(?:[a-z]|\\(?:varphi|phi|psi))(?:_(?:\w|\{\w+\}))?\((?:${SET_NAME}|\\\{.*\\\})\)$`)
const BUILDER = new RegExp(String.raw`^(?:${SET_NAME}=)?\\\{(.*?)(?:\\mid|\\vert|\||:)(.*)\\\}$`)

/** 関数の行（'function'）か、像の行（'image'）か、どちらでもないか */
export function mapRowKind(item: Row): 'function' | 'image' | null {
  if (item.param !== undefined) return null
  const latex = tidy(item.latex)
  if (FUNCTION.test(latex) || ARROW.test(latex)) return 'function'
  if (IMAGE.test(latex)) return 'image'
  const built = BUILDER.exec(latex)
  if (!built) return null
  const [, left, cond] = built
  // {w ∣ ∃z∈D, f(z)=w}
  if (/^(?:z|w|u|\\zeta)(?:\\in\\mathbb\{?C\}?)?$/.test(left)) return /\\exists(?:z|w|\\zeta)\\in/.test(cond) && !/\\forall/.test(cond) ? 'image' : null
  // {f(z) ∣ z∈D}・{z^2 ∣ z∈ℂ, …}
  const letter = /^(z|w|\\zeta)\\in/.exec(cond)?.[1]
  return letter && left.includes(letter) && !/^\(.*,.*\)$/.test(left) ? 'image' : null
}

/** 欄を出す行か（入れる前から出す。もう入れた行は、誤りでも閉じられるように） */
export const isComplexMapRow = (item: Row): boolean => item.param === undefined && (isLook(item.view?.[MODE]) || mapRowKind(item) !== null)

export const isLook = (v: unknown): v is MapLook => LOOKS.some(([k]) => k === v)

/** その行で使える見せ方か */
export const allowed = (kind: 'function' | 'image' | null, look: MapLook): boolean => kind !== 'image' || look !== 'bend'

/** ボタンを押したときに始める見せ方（前に選んだもの） */
export function firstLook(item: Row): MapLook {
  const last = item.view?.['panel.cm']
  const kind = mapRowKind(item)
  if (isLook(last) && allowed(kind, last)) return last
  return kind === 'image' ? 'sheets' : 'bend'
}

/** 見せ方を替える書き換え（undefined は元の図） */
export const putLook = (look: MapLook | undefined, before: unknown): Record<string, ViewValue | undefined> =>
  look ? { [MODE]: look, 'panel.cm': look } : { [MODE]: undefined, 'panel.cm': isLook(before) ? before : undefined }

/** 数の欄: 鍵・名前・使う見せ方・計算エンジンの既定（図から読めないときの字） */
export const NUMBERS: readonly { key: string; name: string; look: MapLook; positive?: boolean; step: number }[] = [
  { key: 'cmx', name: '見る点 z₀ の実部', look: 'bend', step: 0.1 },
  { key: 'cmy', name: '見る点 z₀ の虚部', look: 'bend', step: 0.1 },
  { key: 'cmh', name: '円の半径 h', look: 'bend', positive: true, step: 0.05 },
  { key: 'cmt', name: '矢印の向き θ（度）', look: 'bend', step: 5 },
  { key: 'cmu', name: '数える点 w の実部', look: 'sheets', step: 0.1 },
  { key: 'cmv', name: '数える点 w の虚部', look: 'sheets', step: 0.1 },
  { key: 'cms', name: '市松の升目の幅', look: 'checker', positive: true, step: 0.05 },
]

/** 今の値: ⚙ に無ければ、計算エンジンが使った既定（絵の knobs）。まだ無ければ null */
export function numberOf(item: Row, key: string): number | null {
  const own = item.view?.[key]
  const v = own === undefined ? item.scene?.knobs?.find((k) => k.key === key)?.value : Number(own)
  return v === undefined || !Number.isFinite(v) ? null : v
}
