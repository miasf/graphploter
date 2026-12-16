// 定義の名前がぶつかるサンプルを新しいグラフで開く（#280）。
// サンプルは今のグラフに足すので、同じ名前の定義（群「線形写像」の行列 A など）があると、上の行の定義が使われ、
// 足したサンプルの定義が使われない。そういうサンプルは新しいグラフで開き、そのことを知らせる。
// パラメータどうしは今までどおり共有する（同じ名前のパラメータは足さず、今ある行を使う）。

import type { Sample } from './samples.ts'

/** グラフ・サンプルの中の名前: 定義の名前と、パラメータの名前 */
export interface RowNames {
  defs: Set<string>
  params: Set<string>
}

/**
 * サンプルの名前のうち、今のグラフとぶつかるもの（出てくる順）。
 * 定義がどちらかの定義かパラメータと同じ名前・サンプルのパラメータが今の定義と同じ名前・
 * 範囲の欄（`regions`）の中身が今の中身と違うもの（どれも、サンプルの式が別のものを指すか、前の行が変わる）
 */
export function nameClashes(
  current: RowNames,
  sample: RowNames,
  currentRegions: Record<string, string> = {},
  sampleRegions: Record<string, string> = {},
): string[] {
  const out = new Set<string>()
  for (const d of sample.defs) if (current.defs.has(d) || current.params.has(d)) out.add(d)
  for (const p of sample.params) if (current.defs.has(p)) out.add(p)
  for (const [name, latex] of Object.entries(sampleRegions)) {
    const now = (currentRegions[name] ?? '').trim()
    if (now !== '' && now !== latex.trim()) out.add(name)
  }
  return [...out]
}

/** 新しいグラフで開いたときの知らせ（名前は 4 つまで） */
export function clashNotice(names: string[]): string {
  const shown = names.slice(0, 4).join('・') + (names.length > 4 ? ' など' : '')
  return `定義の名前（${shown}）が前のグラフとぶつかるので、新しいグラフで開きました。前のグラフは「グラフ」の一覧に残っています`
}

/** 読み込み直した後に開くサンプル（このタブだけ。読み込み直しをまたぐ） */
const PENDING_KEY = 'graphploter.pendingSample'

/**
 * 読み込み直した後に開くサンプルをしまう。用意したサンプル（`builtin`）は名前だけ（読み込み直した後に一覧から探す。
 * JSON にすると ∞ などの値が変わるため）、自分のサンプルは中身ごと
 */
export function savePendingSample(store: Storage, sample: Sample, names: string[], builtin: boolean): boolean {
  try {
    store.setItem(PENDING_KEY, JSON.stringify(builtin ? { label: sample.label, names } : { sample, names }))
    return true
  } catch {
    return false
  }
}

/** 読み込み直す前に頼んだサンプル（1 回だけ取り出す。無い・読めなければ null）。`find` は用意したサンプルを名前で探す */
export function takePendingSample(store: Storage, find: (label: string) => Sample | undefined): { sample: Sample; names: string[] } | null {
  let raw: string | null
  try {
    raw = store.getItem(PENDING_KEY)
    store.removeItem(PENDING_KEY)
  } catch {
    return null
  }
  if (!raw) return null
  try {
    const v = JSON.parse(raw)
    if (!v || typeof v !== 'object' || !Array.isArray(v.names)) return null
    const sample: Sample | undefined = typeof v.label === 'string' ? find(v.label) : v.sample
    if (!sample || !Array.isArray(sample.items)) return null
    return { sample, names: v.names.map(String) }
  } catch {
    return null
  }
}
