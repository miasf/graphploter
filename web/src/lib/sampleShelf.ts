import { newId } from './library.ts'
import type { SavedItem } from './persist'
import type { PlotItem } from './types'
import type { Sample } from './samples'

export const shelfKey = 'graphploter:samples'
export interface UserSample {
  id: string
  label: string
  created: number
  items: (SavedItem & { paramName?: string })[]
  dims?: number
  regions?: Record<string, string>
}
export type Entry = UserSample | { label: string; reason: string; raw: unknown }

/**
 * 行の設定を、自分のサンプルに持ち込むか。設定を増やしたら、ここにも書く（書かないと型の検査で落ちる。黙って消えないように）。
 * 他のグラフの行番号・回転・フォルダ・座標系（グラフの側の番号で指すもの）、ほかの行から決まる覚え（宣言・範囲）、計算中の状態は持ち込まない
 */
const PORTABLE: Record<keyof UserSample['items'][number], boolean> = {
  paramName: true, latex: true, note: true, color: true, visible: true, limitSourceHidden: true, conformalThin: true, limitValueHidden: true,
  opacity: true, backColor: true, grid: true, lineWidth: true, ranges: true, vertical: true, slider: true, complexMode: true, hidden: true,
  paintRange: true, sliceGraph: true, complexCoords: true, complexShadow: true, joined: true, complexEval: true, complexZ: true, complexRow: true,
  multiRow: true, lines: true, slice: true, walls: true, boolean: true, field: true, ode: true, layers: true, edges: true, apparent: true,
  curvature: true, topology: true, dimension: true, knotDiagram: true, riemannSurface: true, riemannSheets: true, directionalLesson: true,
  setPaint: true, setProbe: true, setComponents: true, setTerms: true, multiplicity: true, inverseBranches: true, nestStage: true, convex: true,
  relation: true, classPaint: true, surfaceModel: true, weierstrassPolar: true, epicyclesByK: true, view: true, looks: true, viewDef: true,
  fractal: true, ifsPoints: true, hyperbolicModel: true, locusTrail: true, locusConstruction: true, locusEquation: true, section: true, basin: true,
  ftle: true, conformal: true, linear: true, geodesic: true, render: true, mapCoordRow: true, angleRanges: true, riemann: true,
  integralProgress: true, integralColor: true, showSequenceTable: true, integralTarget: true, bands: true, integralBands: true, integralArrows: true,
  integralValueKind: true, heightColor: true, volumeLook: true, cutDepth: true, valueColors: true, lift: true, pane: true, place: true,
  declared: false, spanned: false, shadow: false, rotGroup: false, rotation: false, center: false, rotRates: false, definition: false, folder: false,
  coordSys: false, integralAutoHidden: false, inlineRegionsShown: false, fieldExprs: false,
}

function record(x: unknown): x is Record<string, unknown> {
  return !!x && typeof x === 'object' && !Array.isArray(x)
}
const strings = (x: unknown): x is string[] => Array.isArray(x) && x.every(s => typeof s === 'string')
function validRow(x: unknown) {
  if (!record(x) || typeof x.latex !== 'string' || !x.latex.trim()) return false
  for (const key of ['ranges', 'angleRanges']) {
    const ranges = x[key]
    if (ranges != null && (!record(ranges) || !Object.values(ranges).every(r => strings(r) && r.length === 2))) return false
  }
  if (x.ode != null && (!record(x.ode) || !strings(x.ode.init) || typeof (x.ode.t0 ?? '') !== 'string')) return false
  if (x.geodesic != null && (!record(x.geodesic) || !strings(x.geodesic.start) ||
    typeof x.geodesic.theta !== 'string' || typeof x.geodesic.length !== 'string')) return false
  if (x.slider != null && (!record(x.slider) || !Number.isFinite(x.slider.min) || !Number.isFinite(x.slider.max))) return false
  const slider = x.slider
  if (record(slider) && (typeof (slider.stepExpr ?? '') !== 'string' ||
    (slider.bounds != null && (!strings(slider.bounds) || slider.bounds.length !== 2)))) return false
  const grid = x.grid
  if (grid != null && (!record(grid) || !['x', 'y', 'z', 'u', 'v', 'width'].every(key => Number.isFinite(grid[key])))) return false
  for (const key of ['lineWidth', 'opacity', 'layers']) if (x[key] != null && !Number.isFinite(x[key])) return false
  for (const [key, props] of Object.entries({
    section: ['coord', 'value', 'period', 'skip'], ftle: ['centers'], basin: ['targets'],
  })) {
    const value = x[key]
    if (value != null && (!record(value) || props.some(p => typeof (value[p] ?? '') !== 'string'))) return false
  }
  if (x.backColor != null && !(typeof x.backColor === 'string' && /^#[0-9a-fA-F]{6}$/.test(x.backColor))) return false
  return typeof (x.color ?? '') === 'string' && typeof (x.paramName ?? '') === 'string'
}

function parseEntry(raw: unknown, ids: Set<string>): Entry {
  const label = record(raw) && typeof raw.label === 'string' ? raw.label.trim() : ''
  const broken = (reason: string) => ({ label: label || '名称なし', reason, raw })
  if (!record(raw) || !label || typeof raw.id !== 'string' || !raw.id || !Number.isFinite(raw.created))
    return broken('名前・ID・登録日時のいずれかが不正です。')
  if (!Array.isArray(raw.items) || !raw.items.length || !raw.items.every(validRow))
    return broken('式または式の設定を読み取れません。')
  const u = raw as unknown as UserSample
  if (u.dims !== undefined && (!Number.isInteger(u.dims) || u.dims < 3 || u.dims > 10))
    return broken('次元が範囲外です。')
  if (u.regions !== undefined && (!record(u.regions) || Object.entries(u.regions).some(([k, v]) => k in Object.prototype || typeof v !== 'string')))
    return broken('範囲の指定が不正です。')
  let id = u.id
  while (ids.has(id)) id = newId()
  ids.add(id)
  const items = u.items.map(row => Object.fromEntries(
    Object.entries(row).filter(([k, v]) => Object.hasOwn(PORTABLE, k) && PORTABLE[k as keyof typeof row] && v != null),
  ) as unknown as typeof row)
  return { id, label, created: u.created, dims: u.dims, regions: u.regions, items }
}

export function toSample(u: UserSample, restoreOptions?: (item: SavedItem) => Partial<PlotItem>): Sample {
  // 追加後にスライダーなどを編集しても棚の中身を変えない。
  const copy: UserSample = JSON.parse(JSON.stringify(u))
  return {
    label: copy.label, dims: copy.dims, regions: copy.regions,
    items: copy.items.map(({ latex, paramName, mapCoordRow, heightColor, ...options }, i) => ({
      latex, param: paramName,
      options: {
        ...options,
        heightColor: heightColor === 'viridis' || heightColor === 'shade' || heightColor === 'signed' ? heightColor : undefined,
        ...restoreOptions?.(copy.items[i]),
      },
      mapRow: mapCoordRow !== undefined && Number.isInteger(mapCoordRow) && mapCoordRow >= 0 ? mapCoordRow : undefined,
    })),
  }
}

export function exportShelf(entries: Entry[]) {
  return JSON.stringify({ version: 1, samples: entries.map(e => 'raw' in e ? e.raw : e) })
}

export function importShelf(text: string, existing: Entry[] = []): Entry[] {
  const data = JSON.parse(text)
  if (data?.version !== 1 || !Array.isArray(data.samples)) throw Error('サンプルのファイルではありません。')
  const ids = new Set(existing.flatMap(e => 'id' in e ? [e.id] : []))
  return data.samples.map((raw: unknown) => parseEntry(raw, ids))
}

export function loadShelf() {
  const text = localStorage.getItem(shelfKey)
  return text === null ? [] : importShelf(text)
}

export function saveShelf(entries: Entry[]): boolean {
  try {
    localStorage.setItem(shelfKey, exportShelf(entries))
    return true
  } catch {
    return false
  }
}
