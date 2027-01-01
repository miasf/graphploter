// サンプルを「設定つき」と「式の LaTeX だけを空のシートに貼った」の 2 通りで、画面と同じ計算担当（src/lib/plot.worker.ts）に頼む。
// scripts/paste-check.mjs が rolldown でまとめて、子のプロセスで動かす（文書 33 の TI12）。
//
// App.svelte の依頼の作り方（replot・currentDefinitions・pairReadings・givenConditions など）を写してある。写していない設定は NOT_COPIED。
import type { PlotItem, PlotRequest, PlotResponse, Domain } from '../src/lib/types'
import type { Sample, SampleItem } from '../src/lib/samples'
import { SAMPLE_GROUPS } from '../src/lib/samples'
import { buildPlotRequest } from '../src/lib/plotClient'
import { booleanLatex, complexZLatex, isBooleanNotation, latexToText, paramRangeRow, setRegions } from '../src/lib/latex'
import { complexEvalSource } from '../src/lib/complexEval'
import { pairReadings, rowText, wantsPixel, withLineMark } from '../src/lib/views/lineMark'
import { complexRowsFor } from '../src/lib/views/complexRows'
import { formalRowsFor } from '../src/lib/views/formalRows'
import { premiseRowsFor } from '../src/lib/views/premiseRows'
import { givenConditions } from '../src/lib/odeConditions'
import { takesFigures, viewRequest, type OtherRow } from '../src/lib/views/settings'
import { viewDefinitionName } from '../src/lib/views/viewNames'
import { valueDefinitionNames } from '../src/lib/valueDefs'
import { definitionKey, sequenceDefinitionName, sequenceInitialLatex, statementName } from '../src/lib/params'
import { COORD_PRESETS, autoCoord, autoRadius, coordConstantName, defaultAngleRange, nonCoordUses } from '../src/lib/coords'
import { curvatureFlag, drawModeFlags, HIDDEN_MODE_ORDER } from '../src/lib/types'
import '../src/lib/plot.worker'

declare const self: { onmessage: (e: { data: unknown }) => void; pasteReply: (r: PlotResponse) => void }

/** 依頼に写していない設定（この設定のある行は「設定つき」の側も既定で描く）。見た目か、行の外の動き */
export const NOT_COPIED = ['mapRow', 'slice（断面の位置・傾き・座標面）', 'integral（積分の図）', 'log・aspect', 'fieldExprs', 'cut', '再生']

export interface Digest {
  latex: string
  /** 計算エンジンに送った文 */
  source: string
  /** スライダー・定義の名前 */
  role: string
  error?: string
  kind?: string
  /** 値・極限・関係の判定など、絵でない答え */
  answers: Record<string, unknown>
  /** 種類ごとの点の数と範囲 */
  shape: Record<string, { n: number; box?: number[] }>
  hash: string
  /** 依頼の形（同じなら計算し直さない） */
  key: string
  ms: number
  /** 次の回に使う、スライダー・定義・未知関数の名前 */
  kept?: { param: PlotItem['param']; def: string | null; states?: string[] }
}

type Row = PlotItem & { from: SampleItem }
interface Sheet {
  dims: number
  flat: boolean
  domain: Domain
  rotation: number[]
  perspective: number
  coord?: Sample['coord']
}

const DEF_HEAD = /^\s*([A-Za-z]_?\d*|\{\w+\})\s*\(\s*[A-Za-z]\w*(\s*,\s*[A-Za-z]\w*)*\s*\)\s*=/
const SET_DEF_HEAD = /^\s*(?:@arrow\s+)?([A-Za-z]\d*|\{\w+\})\s*=.*([⦃∪∩∖△ᶜ∁∂]|@(cl|interior|ext|coprod)\b|[A-Z⦄)]\s*[⊔⨿])/
const POINT_LIST_HEAD = /^\s*([A-Za-z])_?(\d*)\s*=\s*\[\s*\(/
function sourceDefinitionName(source: string): string | null {
  const list = POINT_LIST_HEAD.exec(source)
  if (list) return list[1] + list[2]
  const statement = statementName(source)
  if (statement) return statement
  return (source.match(DEF_HEAD) ?? source.match(SET_DEF_HEAD))?.[1].replace(/^([A-Za-z])_(?=\d)/, '$1') ?? sequenceDefinitionName(source) ?? viewDefinitionName(source)
}
const attempt = <T>(f: () => T): T | null => {
  try {
    return f()
  } catch {
    return null
  }
}

let nextId = 1
function newRow(from: SampleItem, settings: boolean): Row {
  const base = {
    id: nextId++,
    latex: from.latex,
    color: '#000',
    visible: true,
    opacity: 1,
    lineWidth: 3,
    ranges: { t: ['0', '2\\pi'], u: ['0', '2\\pi'], v: ['0', '2\\pi'] },
    params: [],
    usedParams: [],
    slider: { min: -10, max: 10, complex: false, stack: false },
  }
  const extra = settings ? structuredClone(from.options ?? {}) : { view: withLineMark(undefined, '', from.latex) }
  return { ...base, ...extra, from } as unknown as Row
}

const PX: [number, number] = [240, 180]

async function send(req: PlotRequest): Promise<PlotResponse> {
  const got = new Promise<PlotResponse>((resolve) => (self.pasteReply = resolve))
  self.onmessage({ data: req })
  const res = await got
  self.onmessage({ data: { releaseItem: req.itemId } })
  return res
}

/** 画面の replot と同じ依頼。変換できない式は投げる */
function request(rows: Row[], item: Row, sheet: Sheet, given: ReturnType<typeof givenConditions>): PlotRequest {
  const { flat, domain } = sheet
  const text = (s: string | undefined) => (!s || s.trim() === '' ? '' : latexToText(s))
  const whole = given.get(item.id) ? `${item.latex},\\ ${given.get(item.id)!.latex}` : item.latex
  const initial = sequenceInitialLatex(whole, (name) => rows.some((o) => o !== item && attempt(() => sequenceDefinitionName(latexToText(o.latex))) === name))
  const asBoolean = !!item.boolean || isBooleanNotation(initial)
  const rangeRow = asBoolean ? null : paramRangeRow(initial)
  if (rangeRow) for (const [n, r] of Object.entries(rangeRow.ranges)) item.ranges[n] = [...r] as [string, string]
  if (rangeRow?.polar !== undefined) item.conformal = { ...item.conformal, polar: rangeRow.polar || undefined }
  const z = item.complexZ && !asBoolean && !rangeRow ? complexZLatex(initial) : null
  let source = asBoolean || rangeRow || z ? latexToText(asBoolean ? booleanLatex(initial) : rangeRow ? rangeRow.body : z!) : rowText(initial, item.view)
  if (asBoolean) source = `@boolean(${source})`
  else if (item.complexEval) source = complexEvalSource(source) ?? source
  if (item.surfaceModel === false) source = source.replace('@surface(', '@surfacetext(')
  const ranges = Object.fromEntries(Object.entries(item.ranges).map(([k, [a, b]]) => [k, [latexToText(a), latexToText(b)] as [string, string]]))
  const params: PlotRequest['params'] = {}
  const stacks: Record<string, [number, number]> = {}
  for (const it of rows)
    if (it.param && !it.error && !(it.param.name in params)) {
      params[it.param.name] = { re: it.param.re, im: it.param.im, complex: it.slider.complex }
      if (it.slider.stack) stacks[it.param.name] = [it.slider.min, it.slider.max]
    }
  const texts = new Map(rows.map((it) => [it, attempt(() => rowText(it.latex, it.view))]))
  // 定義の行（currentDefinitions・shadowedDefs・valueDefs）
  const plain = rows.filter((it) => !it.param)
  const heads = plain.map((it) => (texts.get(it) === null ? null : sourceDefinitionName(texts.get(it)!)))
  const values = valueDefinitionNames(
    plain.map((it, k) => (heads[k] === null ? texts.get(it)! : null)),
    heads.flatMap((n) => (n === null ? [] : [n.replace(/^\{|\}$/g, '')])),
  )
  const nameOf = (it: Row) => it.def ?? heads[plain.indexOf(it)] ?? values[plain.indexOf(it)] ?? null
  const seen = new Set<string>()
  const shadowed = new Set<Row>()
  for (const it of plain) {
    const src = texts.get(it) ?? null
    const name = src === null || sequenceDefinitionName(src) ? null : (it.def ?? sourceDefinitionName(src))
    if (!name) continue
    const key = definitionKey(name, src!)
    if (seen.has(key)) shadowed.add(it)
    seen.add(key)
  }
  // 複素解析の行の読み方を決める行（App.svelte の currentDefinitions と同じ）
  const all = rows.map((it) => (it.param || it.boolean ? null : (texts.get(it) ?? null)))
  const at = rows.indexOf(item)
  // 公式の行の前提の行・決めていない関数の条件の行も（App.svelte と同じ）
  const plainRows = all.map((t, k) => (shadowed.has(rows[k]) ? null : t))
  const companions = item.param ? [] : [...formalRowsFor(all, at), ...premiseRowsFor(plainRows, at, new Set(Object.keys(params))), ...complexRowsFor(all, at)].map((k) => all[k]!)
  const definitions = plain
    .filter((it) => it !== item && nameOf(it) && !shadowed.has(it))
    .flatMap((it) => attempt(() => (it.boolean || isBooleanNotation(it.latex) ? `@boolean(${latexToText(booleanLatex(it.latex))})` : rowText(it.latex, it.view))) ?? [])
    .concat(companions)
    .filter((t, k, list) => list.indexOf(t) === k)
    .join('\n')
  // 座標系: 例の決めた座標系、無ければ r・θ などの名前から自動で
  const axes: [number, number][] = [[domain.xmin, domain.xmax], [domain.ymin, domain.ymax], [domain.zmin, domain.zmax]]
  let coord: PlotRequest['coord'] = null
  if (sheet.coord) {
    const p = COORD_PRESETS[sheet.coord.preset]
    const n = p.names.join(',')
    coord = {
      map: latexToText(`\\left(${p.map.join(',')}\\right)`),
      ranges: (sheet.coord.ranges ?? p.ranges).map(([a, b]) => [latexToText(a), latexToText(b)] as [string, string]),
      names: n === 'x,y,z' ? '' : n,
    }
  } else {
    const src = attempt(() => rowText(item.latex, item.view))
    const own = src === null ? null : coordConstantName(src)
    if (src !== null && !(item.param && item.param.name !== own)) {
      const defined = new Set(Object.keys(params))
      if (item.param) defined.delete(item.param.name)
      const nonCoord = new Set<string>()
      for (const it of rows) {
        if (it === item) continue
        const d = it.param?.name ?? nameOf(it)
        if (d) defined.add(d)
        if (own && it.visible && !it.param) for (const n of attempt(() => nonCoordUses(texts.get(it) ?? '')) ?? []) nonCoord.add(n)
      }
      const a = autoCoord(src, flat, defined, nonCoord, false)
      if (a) {
        const angle = (name: string) => (item.angleRanges?.[name] ?? defaultAngleRange(src, name)).map((s) => latexToText(s)) as [string, string]
        const third: [string, string] = a.kind === 'sphere' ? angle('phi') : [String(domain.zmin), String(domain.zmax)]
        coord = { map: a.map, ranges: [autoRadius(a.kind, axes, a.signedRadius), angle('theta'), third], names: a.names.join(',') }
      }
    }
  }
  const h = item.hidden
  const g = item.geodesic
  const s = item.section
  const b = item.basin
  const f = item.ftle
  const draw = item.field?.draw ?? 'arrows'
  const flow = b
    ? { kind: 3, time: b.time ?? 50, length: 0, targets: text(b.targets), px: PX }
    : f
      ? { kind: 2, time: f.time ?? 10, length: 0, targets: '', px: PX, ftle: { dir: f.dir === 'backward' ? 2 : f.dir === 'both' ? 3 : 1, blobs: f.blobs !== false, centers: text(f.centers), sheet: 0 } }
      : draw !== 'arrows'
        ? { kind: 1, time: draw === 'both' ? 1 : 0, length: item.field?.licLength ?? 20, targets: '', px: PX }
        : null
  const n = sheet.dims
  const space = { dims: n, axes: [0, 1, 2], slice: Array(n).fill(0), ranges: Array(n).fill(null), samples: 16, rotation: sheet.rotation, center: Array(5).fill(0), perspective: sheet.perspective }
  const req = buildPlotRequest(
    item.id, source, domain, 60, 32, ranges, params, space as never, stacks, null, item.complexMode ?? 'off', flat, item.walls ?? false, item.layers ?? 1, false,
    drawModeFlags(item) | curvatureFlag(item.curvature), h && h.mode !== 'slice' ? { mode: HIDDEN_MODE_ORDER.indexOf(h.mode), count: h.count } : null,
    item.complexCoords ?? false, coord, definitions, { count: item.field?.count ?? 0, unit: item.field?.unit ?? false, stream: item.field?.stream ?? 0 },
    (item.ode?.init ?? []).map(text), { src: text(item.ode?.t0), legacy: false }, g ? [...g.start.map(text), text(g.theta), text(g.length)].join('\n') : '',
    item.weierstrassPolar ?? false, item.conformal ? { polar: item.conformal.polar ?? false, lines: item.conformal.lines ?? 16 } : null, item.epicyclesByK ?? false,
    s ? { kind: s.kind === 'period' ? 2 : 1, coord: s.coord ?? '', value: text(s.value), both: s.both ?? false, period: text(s.period), skip: text(s.skip), curves: s.curves ?? false } : null,
    flow, null, null,
  )
  const written = rows.flatMap((it) => (it.param && !it.error && !/=\s*-?[\d.]+\s*$/.test(it.latex) ? (texts.get(it) ?? []) : [])).join('\n')
  if (written) req.written = written
  const figures = takesFigures(source)
  const others = rows.flatMap((it): OtherRow[] => {
    const name = it !== item && (it.view || figures) ? nameOf(it) : null
    return name ? [{ name, view: it.view, ranges: figures ? Object.entries(it.ranges).map(([v, [x, y]]) => [v, text(x), text(y)] as const) : [] }] : []
  })
  const pixel = flat && (wantsPixel(source) || item.view?.line === true) ? `px=${(domain.xmax - domain.xmin) / 800}` : ''
  const view = [viewRequest(item.view, others), pixel].filter(Boolean).join('\n')
  if (view) req.view = view
  const rect = [domain.xmin, domain.xmax, domain.ymin, domain.ymax]
  if (item.hyperbolicModel === 'upper') req.hyperbolicModel = 1
  if (item.riemannSurface && !flat && item.riemannSheets) req.riemannSheets = item.riemannSheets
  if (item.ifsPoints) req.ifsPoints = item.ifsPoints
  if (item.nestStage !== undefined) req.nestStage = item.nestStage
  if (item.fractal?.radius) req.fractal = { radius: item.fractal.radius }
  if (flat && item.setPaint) req.boundary = { paint: true }
  if (flat && /⦃/.test(source)) req.multiplicity = { mode: 1, px: PX }
  if (/⦃|⇔/.test(source) || item.relation?.view) {
    const shape = item.relation?.view ? { shape: { digraph: 1, hasse: 2, closure: 3, arrows: 4 }[item.relation.view], frame: [...rect, 800, 600] } : {}
    req.relation = { judge: 1, witness: -1, view: rect, ...shape } as PlotRequest['relation']
    if (flat) req.relationCounts = { mode: 1, px: PX }
  }
  if (/@class\(/.test(source)) req.classes = { paint: flat && !!item.classPaint, view: rect, px: PX }
  if (/^\s*@linear/.test(source)) req.linear = { step: 1, staged: false }
  return req
}

/** 比べない所（描き方の速さ・画面の部品の有無） */
const SILENT = /Available$|^(timing|ms|cost|requestId|ok|usedParams|usedDefs|curve|solid|vivid|heat|lod|lodIndices|gridSide|gridCoords|normals|transform|transformOnly|gpuReason|missing|candidates|volume|faint|origin)$/
const POINTS = /positions|outline|holes|extra|marks|named|construction|points|limitPoint|limitSource|knotLines|branchLines|multiPaths|geodesic/i

function digest(row: Row, req: PlotRequest | null, res: PlotResponse | null, failed: string | null, key: string, ms: number): Digest {
  const out: Digest = { latex: row.latex, source: req?.source ?? '', role: '', answers: {}, shape: {}, hash: '', key, ms }
  if (!res || !res.ok) return { ...out, error: (failed ?? res?.error ?? '').replace(/（\d+文字目）/g, '') }
  let hash = 0x811c9dc5
  const bits = new Float32Array(1)
  const word = new Uint32Array(bits.buffer)
  const eat = (v: number) => {
    bits[0] = v
    hash = Math.imul(hash ^ word[0], 0x01000193) >>> 0
  }
  const walk = (name: string, v: unknown): void => {
    const last = name.split('.').pop()!
    if (v === undefined || v === null || v === false || typeof v === 'function' || SILENT.test(last)) return
    if (ArrayBuffer.isView(v)) {
      const a = v as unknown as Float32Array
      a.forEach(eat)
      const points = POINTS.test(last) && !/Values$/.test(last)
      if (!points) {
        if (a.length > 0) out.shape[name] = { n: a.length }
        return
      }
      const box = [Infinity, -Infinity, Infinity, -Infinity, Infinity, -Infinity]
      let n = 0
      for (let k = 0; k + 2 < a.length; k += 3) {
        if (!Number.isFinite(a[k])) continue
        n++
        for (let j = 0; j < 3; j++) {
          box[2 * j] = Math.min(box[2 * j], a[k + j])
          box[2 * j + 1] = Math.max(box[2 * j + 1], a[k + j])
        }
      }
      if (n > 0) out.shape[name] = { n, box: box.map((x) => Number(x.toPrecision(4))) }
      return
    }
    if (Array.isArray(v) && v.length > 24) return walk(name, Float64Array.from(v, (x) => (typeof x === 'number' ? x : 0)))
    if (typeof v === 'object' && !Array.isArray(v)) {
      for (const [k, x] of Object.entries(v)) walk(name ? `${name}.${k}` : k, x)
      return
    }
    out.answers[name] = typeof v === 'number' ? Number(v.toPrecision(9)) : v
  }
  const { mesh, kind, param, defName, ...rest } = res
  walk('', rest)
  walk('', mesh)
  out.role = param ? `スライダー ${param.name}=${param.re}${param.im ? `+${param.im}i` : ''}` : defName ? `定義 ${defName}` : ''
  out.kind = String(kind)
  out.hash = hash.toString(16)
  return out
}

/** シートを、名前と定義が落ち着くまで計算する */
async function run(sample: Sample, settings: boolean, sheet: Sheet, done: Map<string, Digest>): Promise<Digest[]> {
  setRegions(settings ? (sample.regions ?? {}) : {})
  const rows = sample.items.map((i) => newRow(i, settings))
  const last = new Map<Row, Digest>()
  for (let round = 0; round < 8; round++) {
    let changed = false
    const given = givenConditions(rows.filter((r) => !r.param).map((r) => ({ id: r.id, latex: r.latex, states: r.odeStates })))
    // スライダーの行から
    for (const row of [...rows].sort((a, b) => Number(!a.from.param) - Number(!b.from.param))) {
      let req: PlotRequest | null = null
      let failed: string | null = null
      try {
        req = request(rows, row, sheet, given)
      } catch (e) {
        failed = e instanceof Error ? e.message : String(e)
      }
      const key = req ? JSON.stringify({ ...req, requestId: 0, itemId: 0 }) : `!${row.latex}`
      if (last.get(row)?.key === key) continue
      changed = true
      let d = done.get(key)
      if (!d) {
        const t0 = performance.now()
        const res = req ? await send(req) : null
        d = digest(row, req, res, failed, key, performance.now() - t0)
        if (res?.ok) d.kept = { param: res.param ?? undefined, def: res.defName, states: res.odeStates }
        done.set(key, d)
      }
      last.set(row, d)
      const source = req?.source ?? ''
      row.error = d.error
      row.param = d.kept?.param
      row.def = (d.kept ? d.kept.def : (source.match(DEF_HEAD)?.[1] ?? sequenceDefinitionName(source) ?? viewDefinitionName(source))) ?? undefined
      if (d.kept?.states?.length) row.odeStates = d.kept.states
      if (row.param && rows.slice(0, rows.indexOf(row)).some((r) => r.param?.name === row.param!.name && !r.error)) row.param = undefined
    }
    // 数 2 つの組の行を、使われ方で区間と読む（文書 33 の TI1）。保存した行でも効く
    const pairs = pairReadings(rows.filter((r) => !r.param))
    for (const r of rows) if (pairs.has(r.id)) r.view = { ...r.view, read: pairs.get(r.id)! }
    if (!changed && pairs.size === 0) break
  }
  return rows.map((r) => last.get(r)!)
}

/** 空のシートの範囲 */
const BLANK: Domain = { xmin: -10, xmax: 10, ymin: -10, ymax: 10, zmin: -6, zmax: 6 }

export async function check(group: number, index: number) {
  const g = SAMPLE_GROUPS[group]
  const s = g.samples[index]
  const v = s.view
  const h = v?.half ?? 10
  const [xmin, xmax, ymin, ymax] = v?.xy ?? [-h, h, -h, h]
  const sheet: Sheet = {
    dims: Math.max(v?.dims ?? 3, s.dims ?? 3),
    flat: s.slice ? true : (s.flat ?? s.coord?.flat ?? false),
    domain: v ? { xmin, xmax, ymin, ymax, zmin: -h, zmax: h } : BLANK,
    rotation: Array.from({ length: 10 }, (_, k) => v?.rotation?.[k] ?? 0),
    perspective: v?.perspective ?? 40,
    coord: s.coord,
  }
  const done = new Map<string, Digest>()
  const saved = await run(s, true, sheet, done)
  const bare = await run(s, false, { ...sheet, coord: undefined }, done)
  const blank = await run(s, false, { ...sheet, coord: undefined, dims: 3, domain: BLANK, rotation: Array(10).fill(0), perspective: 40 }, done)
  // ⚙ の範囲と、範囲の欄の領域を、教科書の書き方で式に書いた版: (cos t, sin t) (0 ≤ t ≤ π)・別の行の D = {…}
  const items = s.items.map((i, k): SampleItem => {
    const names = (saved[k].answers.params as string[] | undefined) ?? []
    const ranges = i.options?.ranges
    const own = names.filter((n) => ranges?.[n] && JSON.stringify(ranges[n]) !== JSON.stringify(['0', '2\\pi']))
    // 初期値の欄は、条件 x(0)=…,\\ y(0)=… に
    const states = (saved[k].answers.odeStates as string[] | undefined) ?? []
    const at = i.options?.ode?.t0?.trim() || '0'
    const init = (i.options?.ode?.init ?? []).flatMap((v, j) => (v.trim() === '' || !states[j] ? [] : [`${states[j]}\\left(${at}\\right)=${v}`]))
    if ((own.length === 0 && init.length === 0) || saved[k].error) return i
    const whole = [i.latex, ...init].join(',\\ ')
    if (own.length === 0) return { ...i, latex: whole }
    const letter = (n: string) => ({ re: '\\operatorname{Re}z', im: '\\operatorname{Im}z', theta: '\\theta ' })[n] ?? n.replace(/^([a-z])(\d+)$/, '$1_{$2}')
    return { ...i, latex: `${whole}\\ \\left(${names.map((n) => `${(ranges?.[n] ?? ['0'])[0]}\\le ${letter(n)}\\le ${(ranges?.[n] ?? ['', '2\\pi'])[1]}`).join(',')}\\right)` }
  })
  const regions = Object.entries(s.regions ?? {}).map(([n, latex]): SampleItem => ({ latex: `${n}=${latex}` }))
  const changed = regions.length > 0 || items.some((i, k) => i !== s.items[k])
  const written = changed ? (await run({ ...s, items: [...items, ...regions] }, false, { ...sheet, coord: undefined }, done)).slice(0, items.length) : bare
  const strip = (ds: Digest[]) => ds.map(({ kept: _k, ...d }) => d)
  return { written: strip(written), options: s.items.map((i) => i.options ?? {}), param: s.items.map((i) => i.param !== undefined), coord: s.coord, regions: s.regions, saved: strip(saved), bare: strip(bare), blank: strip(blank) }
}

/** 自分の行を空のシートに打った版（paste-check.mjs の --rows）。saved は、同じ行を保存した行として読んだ版 */
export async function typed(latex: string[], flat: boolean) {
  const sample = { label: '', items: latex.map((l) => ({ latex: l })) } as Sample
  const sheet: Sheet = { dims: 3, flat, domain: BLANK, rotation: Array(10).fill(0), perspective: 40 }
  const strip = (ds: Digest[]) => ds.map(({ kept: _k, ...d }) => d)
  const done = new Map<string, Digest>()
  return { saved: strip(await run(sample, true, sheet, done)), bare: strip(await run(sample, false, sheet, done)) }
}
