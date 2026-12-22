// 分野ごとの見方の ⚙ の値（PlotItem.view。文書 25）: 保存したものの検査と、計算エンジンへ送る文（core/src/views/mod.rs の Settings）。
import { VIEW_NAMES } from './viewNames.ts'

/** ⚙ の値 */
export type ViewSettings = Record<string, number | string | boolean>

/**
 * 画面だけが使う鍵（計算エンジンへ送らない。変えても計算し直さない）: 式の下の ▶ と小さなグラフを消す、小さなグラフ k の対数の目盛り（'x'・'y'・'xy'・''）
 */
const SCREEN = 'panel.'
export const PANEL_HIDDEN = `${SCREEN}hidden`
export const GRAPH_LOG = `${SCREEN}log`
/** 式の下に「聞く」の欄を出す（文書 25 の D9。⚙「音で聞く」を入れた行だけ） */
export const SOUND_SHOWN = `${SCREEN}sound`

/** 鍵に使える形（計算エンジンへは「鍵=値」の行で送るので、= と空白は使えない） */
const KEY = /^[A-Za-z][\w.]*$/

/** 保存・共有リンクの中身を調べる（外から来るので、数・文・真偽だけを残す）。何も無ければ undefined */
export function savedViewSettings(v: unknown): ViewSettings | undefined {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return undefined
  const kept = Object.entries(v).filter(
    ([k, x]) => KEY.test(k) && (typeof x === 'boolean' || (typeof x === 'number' && Number.isFinite(x)) || typeof x === 'string'),
  )
  return kept.length > 0 ? (Object.fromEntries(kept) as ViewSettings) : undefined
}

/** ⚙ の値を書き換えたもの（undefined の鍵は消す = 既定に戻す）。何も残らなければ undefined */
export function patchView(view: ViewSettings | undefined, patch: Record<string, number | string | boolean | undefined>): ViewSettings | undefined {
  const next = Object.fromEntries(Object.entries({ ...view, ...patch }).filter(([, v]) => v !== undefined)) as ViewSettings
  return Object.keys(next).length > 0 ? next : undefined
}

/** 計算エンジンが覚えさせたい値（絵の見出しの keep）を、まだ無い鍵だけに入れる */
export function keepView(view: ViewSettings | undefined, keep: Record<string, string> | undefined): ViewSettings | undefined {
  return keep && Object.keys(keep).length > 0 ? { ...keep, ...view } : view
}

/** 「鍵=値」の行（画面だけの鍵は除く）。改行は空白にする */
function lines(view: ViewSettings | undefined, head = ''): string[] {
  return Object.entries(view ?? {}).filter(([k]) => !k.startsWith(SCREEN)).map(([k, v]) => `${head}${k}=${String(v).replace(/\s*\n\s*/g, ' ')}`)
}

/** 式の下のボタン（SceneAction の set）の値の文を、⚙ の値（数・真偽・文）に */
export function viewValue(text: string): number | string | boolean {
  if (text === 'true' || text === 'false') return text === 'true'
  return text.trim() !== '' && Number.isFinite(Number(text)) ? Number(text) : text
}

/** ほかの行（定義の行）: 名前・⚙ の値・媒介変数の範囲（名前, 始まりと終わりの計算エンジンの文） */
export interface OtherRow {
  name: string
  view?: ViewSettings
  ranges: (readonly [string, string, string])[]
}

/** 図形の名前を引数に取れる命令がある行（`{act} (S,f)`。見本の viewprobe も） */
const COMMAND = new RegExp(`\\{(?:${[...VIEW_NAMES.map((v) => v.name), 'viewprobe'].join('|')})\\}`)
export const takesFigures = (source: string) => COMMAND.test(source)

/**
 * 計算エンジンに送る ⚙ の文: 自分の「鍵=値」と、ほかの定義の行の「@名前 鍵=値」（乱数の種など。`Row::settings_of`）。
 * 図形の名前を使う命令の行には、曲線・面の媒介変数の範囲（`@γ range.t=0,2π`。`views::figure` が読む）も添える（takesFigures）。
 * どの行にも値が無ければ空の文（今までと同じ依頼）
 */
export function viewRequest(view: ViewSettings | undefined, others: OtherRow[]): string {
  const out = lines(view)
  for (const o of others) {
    out.push(...lines(o.view, `@${o.name} `))
    for (const [v, a, b] of o.ranges) out.push(`@${o.name} range.${v}=${a},${b}`)
  }
  return out.join('\n')
}
