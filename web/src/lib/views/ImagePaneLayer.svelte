<script lang="ts">
  // 写した先の小窓の中身（文書 25 の FV14b）: 写像の行 map の、本体の格子・図形・点を写した先を小窓の Viewer に描く。画面には何も置かない。
  // - 格子・図形は計算担当（Worker）に頼む。仕事ごとに走らせるのは 1 本だけで、その間に変わったら終わってからもう 1 回（スライダーを速く動かしてもたまらない）
  // - カーソルの点と、点 1 つの行は、画面のスレッドで写す（本体の点と同じコマで動く）
  // 頼みの文・見分けは ../imagePane.ts、計算は core/src/views/image_pane.rs
  import { onDestroy, untrack } from 'svelte'
  import type { Viewer } from '../Viewer'
  import type { Domain, ParamValue, PlotItem, PlotRequest } from '../types'
  import { imageBend, imagePoints } from '../evalExpr'
  import { askView } from '../plotClient'
  import {
    areaText, askChecks, askFigure, askGrid, askTurns, CHECK_ID, CURSOR_ID, cursorText, dotScene, GRID_ID, IMAGE_ABOUT, IMAGE_AREA, IMAGE_CHECK, IMAGE_CIRCLES, IMAGE_ID, isCurveKind, isPointKind, isRegionKind,
    paneMoved, regionRow, sourceRect, TURNS_ID, turnsRow, type ImageInfo, type Rect4,
  } from '../imagePane'
  import type { SceneData } from './scene'

  interface Seen { x0: number; x1: number; y0: number; y1: number }

  let {
    map,
    items,
    main,
    pane,
    domain,
    paneDomain,
    plain,
    flat,
    dark,
    source,
    params,
    definitions,
    inMain,
    request,
    onInfo,
  }: {
    map: PlotItem
    items: PlotItem[]
    main: Viewer
    pane: Viewer
    /** 本体・小窓の表示範囲（設定か欄のもの） */
    domain: Domain
    paneDomain: Domain
    /** 本体の平面が、元の座標のままの xy 平面か */
    plain: boolean
    flat: boolean
    dark: boolean
    /** 写像の行の計算エンジンの文・スライダーの値・ほかの行の定義 */
    source: string | null
    params: Record<string, ParamValue>
    definitions: string
    /** 本体に描いている行か */
    inMain: (item: PlotItem) => boolean
    /** 行の最後の描く依頼 */
    request: (id: number) => PlotRequest | undefined
    /** 式の下に出す文とグラフ（書き換える分だけ。null は消す） */
    onInfo: (patch: Partial<ImageInfo> | null) => void
  } = $props()

  const GREY = '#888888'
  let seen: Seen | null = null
  let paneSeen: Seen | null = null
  /** 今の絵を作った小窓・本体の範囲（動いたら作り直すかを決める） */
  let madeFor: Rect4 | null = null
  let gridFrom = ''
  let alive = true
  /** 点の行の、本体に描いた場所 */
  const dots = new Map<number, [number, number]>()
  let cursor: [number, number] | null = null
  /** 本体に描けた後の行だけを写す（id → 描いた回数） */
  const shown = new Set<number>()

  const own = $derived(map.view ?? {})
  const about = $derived(IMAGE_ABOUT.map((k) => Number(own[k] ?? 0) || 0) as [number, number])
  /** 写す行: 本体に見えている、写像の行でない行 */
  const rows = $derived(items.filter((it) => it.id !== map.id && it.visible && !it.error && !it.param && !it.condition && it.kind !== undefined && inMain(it)))
  const curves = $derived(rows.filter((it) => isCurveKind(it.kind)))
  const counted = $derived(turnsRow(curves, map.view))
  /** 像の検査の色（しなければ undefined）と、領域の行 */
  const check = $derived(own[IMAGE_CHECK] === 'sheets' || own[IMAGE_CHECK] === 'bends' ? own[IMAGE_CHECK] : undefined)
  const regions = $derived(rows.filter((it) => isRegionKind(it.kind)))
  const region = $derived(regionRow(regions, map.view))
  /** 写像が使うスライダーだけの値（ほかのスライダーを動かしても、格子は写し直さない） */
  const used = $derived(JSON.stringify([source, definitions, Object.entries(params).filter(([n]) => map.usedParams.includes(n) || map.params.includes(n))]))

  function tell(patch: Partial<ImageInfo>) {
    if (alive) onInfo(patch)
  }

  // ---- 計算担当への頼み ----
  const running = new Map<string, boolean>()
  function run(key: string, id: number, make: () => string | null, done: (scene: SceneData | null, error: string) => void) {
    if (running.has(key)) return void running.set(key, true)
    const args = make()
    if (!alive || args === null || source === null) return
    running.set(key, false)
    const base = { itemId: id, source, params, definitions } as unknown as PlotRequest
    askView(base, 'imagepane', args)
      .then((a) => ({ scene: { ...a.head, data: a.data } as unknown as SceneData, error: '' }))
      .catch((e: unknown) => ({ scene: null, error: e instanceof Error ? e.message : String(e) }))
      .then(({ scene, error }) => {
        const again = running.get(key)
        running.delete(key)
        if (!alive) return
        done(scene, error)
        if (again) run(key, id, make, done)
      })
  }

  const rect = (s: Seen): Rect4 => [s.x0, s.x1, s.y0, s.y1]
  const paneRect = (): Rect4 => (paneSeen ? rect(paneSeen) : [paneDomain.xmin, paneDomain.xmax, paneDomain.ymin, paneDomain.ymax])
  const from = () => sourceRect(domain, flat ? seen : null)
  const gridStep = () => main.linearGridStep()

  function grid() {
    const [area, circles] = [own[IMAGE_AREA] === true, own[IMAGE_CIRCLES] === true]
    run('grid', map.id, () => (plain ? askGrid('grid', from(), paneRect(), gridStep(), area, circles) : null), (scene, error) => {
      pane.setOverlay(GRID_ID, scene, { color: GREY, lineWidth: 2, opacity: 1 })
      tell({ problem: error || undefined, area: areaText(scene?.notes[0]) })
    })
    if (circles && plain) {
      run('circles', map.id + 1, () => askGrid('circles', from(), paneRect(), gridStep(), false, true), (scene) => {
        if (own[IMAGE_CIRCLES] === true) main.setOverlay(GRID_ID, scene, { color: GREY, lineWidth: 1.5, opacity: 1 })
      })
    } else main.setOverlay(GRID_ID, null)
  }

  const mapped = (id: number) => rows.find((it) => it.id === id)

  /** 検査の絵が、像そのものを描いている行（行の塗りを重ねると、枚数・等角の色が隠れる） */
  const covered = (id: number) => check !== undefined && region?.id === id

  function figure(id: number) {
    if (covered(id)) return pane.setOverlay(IMAGE_ID + id, null)
    const it = mapped(id)
    if (!it || dots.has(id) || !shown.has(id)) return
    run(`row${id}`, id, () => {
      const req = plain && mapped(id) ? request(id) : undefined
      return req ? askFigure(from(), paneRect(), req.ranges, req.source) : null
    }, (scene) => {
      const now = plain ? mapped(id) : undefined
      pane.setOverlay(IMAGE_ID + id, now && !dots.has(id) && !covered(id) ? scene : null, now)
    })
  }

  function turns() {
    const id = counted?.id
    if (id === undefined || !plain) {
      pane.setOverlay(TURNS_ID, null)
      return tell({ turns: undefined, scene: undefined })
    }
    run('turns', map.id + 2, () => {
      const req = counted && request(counted.id)
      return req ? askTurns(from(), paneRect(), about, req.ranges, req.source) : null
    }, (scene, error) => {
      pane.setOverlay(TURNS_ID, scene && counted ? scene : null, { color: GREY, lineWidth: 3, opacity: 1 })
      tell(counted ? { turns: error || scene?.notes[0], scene: scene ?? undefined } : { turns: undefined, scene: undefined })
    })
  }

  // ---- 像の検査 ----
  function checks() {
    if (!check || !plain) {
      pane.setOverlay(CHECK_ID, null)
      main.setOverlay(CHECK_ID, null)
      return tell({ checks: undefined, checksProblem: undefined })
    }
    const args = (what: 'checks' | 'checksfrom') => () => {
      const req = region && request(region.id)
      // 領域の行をまだ描いていなければ、描いた後（rowDrawn）に頼む
      if (!check || !plain || (region && !req)) return null
      return askChecks(what, from(), paneRect(), about, check === 'bends', req ? { ranges: req.ranges, source: req.source } : null)
    }
    // 本体の絵は、小窓の絵の計算を使い回せるように後から頼む
    run('checks', map.id, args('checks'), (scene, error) => {
      const on = check && plain
      pane.setOverlay(CHECK_ID, on ? scene : null, { color: GREY, lineWidth: 3, opacity: 1 })
      tell({ checks: on ? (scene ?? undefined) : undefined, checksProblem: (on && error) || undefined })
      run('checksfrom', map.id, args('checksfrom'), (back) => {
        main.setOverlay(CHECK_ID, check && plain ? back : null, { color: GREY, lineWidth: 3, opacity: 1 })
      })
    })
  }

  // ---- 同じコマで写す点 ----
  const toImage = (points: [number, number][]) => (plain && source !== null ? imagePoints({ source, defs: definitions, params }, points) : null)

  function drawDots() {
    const list = [...dots].filter(([id]) => mapped(id))
    const to = list.length > 0 ? toImage(list.map((d) => d[1])) : []
    list.forEach(([id], k) => {
      const p = to?.[k]
      pane.setOverlay(IMAGE_ID + id, p ? dotScene([[p[0], p[1]]], 'main') : null, mapped(id))
    })
  }

  function drawCursor() {
    const to = cursor && toImage([cursor])
    if (!cursor || !to) return
    const style = { color: '#c74440', lineWidth: 3, opacity: 1 }
    main.setOverlay(CURSOR_ID, dotScene([cursor]), style)
    pane.setOverlay(CURSOR_ID, to[0] ? dotScene([[to[0][0], to[0][1]]]) : null, style)
    tell({ cursor: cursorText(cursor, to[0]), bend: check && source !== null ? (imageBend({ source, defs: definitions, params }, cursor) ?? undefined) : undefined })
  }

  function all() {
    madeFor = paneRect()
    gridFrom = `${from().join(',')};${gridStep()}`
    grid()
    for (const it of rows) figure(it.id)
    turns()
    checks()
    drawDots()
    drawCursor()
  }

  // ---- App から呼ぶ ----

  /** カーソル（指なら押した所）の点 */
  export function hover(x: number, y: number) {
    cursor = [x, y]
    drawCursor()
  }

  /** 本体の行を描き直した。point は、点 1 つの行ならその場所 */
  export function rowDrawn(item: PlotItem, point: readonly number[] | null) {
    if (item.id === map.id) return
    shown.add(item.id)
    if (point && isPointKind(item.kind)) {
      dots.set(item.id, [point[0], point[1]])
      drawDots()
      return
    }
    dots.delete(item.id)
    figure(item.id)
    if (counted?.id === item.id) turns()
    if (region?.id === item.id) checks()
  }

  /** 本体・小窓の画面が止まった */
  export function viewMoved(mainRect: Seen | null, paneNow: Seen | null) {
    ;[seen, paneSeen] = [mainRect, paneNow]
    if (`${from().join(',')};${gridStep()}` !== gridFrom || paneMoved(madeFor, paneRect())) all()
  }

  /** 開いたとき: もう描いてある行を写す */
  export function start(mainRect: Seen | null, paneNow: Seen | null, drawn: readonly (readonly [number, readonly number[] | null])[]) {
    ;[seen, paneSeen] = [mainRect, paneNow]
    for (const [id, p] of drawn) {
      shown.add(id)
      if (p && isPointKind(items.find((it) => it.id === id)?.kind)) dots.set(id, [p[0], p[1]])
    }
    all()
  }

  // 写像・⚙・範囲が変わった: 全部
  $effect(() => {
    void [used, plain, own[IMAGE_AREA], own[IMAGE_CIRCLES], domain, paneDomain, flat]
    untrack(all)
  })
  $effect(() => {
    void [counted?.id, ...about]
    untrack(turns)
  })
  $effect(() => {
    void [check, region?.id, ...about]
    untrack(checks)
  })
  // 検査の入り切り・領域の選び直しで、行の塗りを出し入れする
  let before: string | undefined
  $effect(() => {
    const now = check && region ? String(region.id) : undefined
    if (now === before) return
    const ids = [before, now].filter((v) => v !== undefined).map(Number)
    before = now
    untrack(() => ids.forEach(figure))
  })
  // 見えなくなった行・小窓へ移した行を消す。見えるようになった行を写す。色・太さを合わせる
  let last = new Set<number>()
  $effect(() => {
    const now = new Set(rows.map((it) => it.id))
    for (const it of rows) pane.setOverlayStyle(IMAGE_ID + it.id, { color: it.color, lineWidth: it.lineWidth, opacity: it.opacity })
    untrack(() => {
      for (const id of last) if (!now.has(id)) pane.setOverlay(IMAGE_ID + id, null)
      for (const id of now) if (!last.has(id)) figure(id)
      last = now
      drawDots()
    })
  })
  $effect(() => {
    const list = curves.map((it) => ({ latex: it.latex, label: `式 ${items.indexOf(it) + 1}` }))
    tell({ curves: list })
  })
  $effect(() => {
    tell({ regions: regions.map((it) => ({ latex: it.latex, label: `式 ${items.indexOf(it) + 1}` })) })
  })
  $effect(() => {
    tell({ problem: plain ? undefined : 'x, y をそのまま表示しているとき（xy 平面・回転なし）だけ写せます' })
    if (plain) return
    for (const id of [GRID_ID, TURNS_ID, CURSOR_ID, CHECK_ID, ...untrack(() => rows.map((it) => IMAGE_ID + it.id))]) pane.setOverlay(id, null)
    for (const id of [GRID_ID, CURSOR_ID, CHECK_ID]) main.setOverlay(id, null)
    onInfo({ cursor: undefined, area: undefined, bend: undefined, checks: undefined })
  })
  // 明暗を切り替えたら、薄い色を作り直す（色は背景で決まる）
  $effect(() => {
    void dark
    untrack(all)
  })

  // 楕円をたたくと、軸の比と倍率
  $effect(() => {
    pane.onPick = (r) => {
      if (r?.scene) tell({ cursor: r.scene.text })
    }
    return () => (pane.onPick = null)
  })

  onDestroy(() => {
    alive = false
    main.setOverlay(GRID_ID, null)
    main.setOverlay(CURSOR_ID, null)
    main.setOverlay(CHECK_ID, null)
    for (const id of [GRID_ID, TURNS_ID, CURSOR_ID, CHECK_ID, ...[...last].map((id) => IMAGE_ID + id)]) pane.setOverlay(id, null)
    onInfo(null)
  })
</script>
