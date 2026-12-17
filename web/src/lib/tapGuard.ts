// 画面全体のタップの守り（文書 24 の ML3・D3）。
// スマホで、タッチの最中や直後にシート・式の一覧・キーボードが動くと、指の下に来たボタンが反応していた
// （ボタンごとに直しても無くならなかった）。ページの入り口（document の捕まえる段）で 1 か所だけ見て、
// 怪しい click を捨てる。新しいボタンにも自動で効く。
//
// 捨てる click（指・ペン）:
//   (a) 押し始めのボタンと click のボタンが違う（ボタンの単位は UNIT。中の子要素どうしは同じボタン）
//   (b) 押している間に、押したボタンが MOVE_PX 以上動いた
//   (c) 押し始めの直前 SHIFT_MS 以内（押し始めの時刻まで）に、配置が動いた。配置が動いたことは
//       noteLayoutShift() で知らせてもらう（シートの上端・キーボードの開閉・一覧の並べ替え・スクロールの跳び）。
//       加えて、ブラウザの Layout Instability（layout-shift）で、押したボタン（かその祖先）が
//       MOVE_PX 以上動いたことが分かれば、知らせが無くても同じに扱う（Chrome だけ。一覧の流し直しなど）
// マウスは (c) のうち、押したボタン自身が動いた場合（layout-shift）だけを見る（PC で困らないように。
// マウスの click は押した所と離した所の共通の祖先に届くので (a)(b) の誤りは起きにくく、カーソルは置いた所に
// 留まるので、ほかの所の動き（キーボードを閉じたなど）の直後のクリックは狙いどおり）。
//
// 邪魔しないもの: click でない操作（MathLive のキー・スライダー・つまみのドラッグ・グラフの操作）は見ない。
// キーボード操作の click（Enter・Space。detail が 0）、プログラムが出す click（isTrusted が false）、
// ボタンの単位に入らない所（入力欄の math-field・グラフ・スライダー）への click は通す。

/** (b) と layout-shift でボタンが「動いた」とみなす距離（CSS の px） */
export const MOVE_PX = 8
/** (c) 配置が動いてから押し始めるまで、そのタップを疑う時間（ms） */
export const SHIFT_MS = 350

/** ボタンの単位（click の行き先をここまでそろえて比べる） */
const UNIT =
  'button, a[href], [role=button], [role=tab], [role=menuitem], [role=option], [role=radio], [role=checkbox], [role=switch], label, input, select, textarea, summary'

export type DropReason = 'a' | 'b' | 'c'

/** click が来たときに分かっていること（判断を DOM から切り離して試せるように） */
export interface ClickFacts {
  /** 利用者の操作から出た click か（el.click() などは false） */
  trusted: boolean
  /** click の回数。キーボード（Enter・Space）とプログラムの click は 0 */
  detail: number
  /** 'touch'・'pen'・'mouse'（分からなければ '') */
  pointerType: string
  /** click の行き先がボタンの単位に入っているか */
  hasUnit: boolean
  /** 押し始めを覚えているか（押してから click までの 1 組） */
  pressed: boolean
  /** 押し始めのボタンと click のボタンが同じか */
  sameUnit: boolean
  /** 押し始めからのボタンの動き（px。左上の x・y の大きいほう） */
  moved: number
  /** 押し始めの時刻（ms） */
  downAt: number
  /** 押し始めまでで、いちばん新しい配置の動きの知らせの時刻（ms。無ければ -Infinity） */
  shiftAt: number
  /** 押し始めまでで、押したボタン（かその祖先）が動いた時刻（layout-shift。ms。無ければ -Infinity） */
  unitShiftAt: number
}

/** 捨てるなら理由、通すなら null（純粋な関数） */
export function judgeClick(f: ClickFacts): DropReason | null {
  if (!f.trusted || f.detail === 0) return null
  if (!f.hasUnit || !f.pressed) return null
  const mouse = f.pointerType === 'mouse'
  if (!mouse && !f.sameUnit) return 'a'
  if (!mouse && f.moved >= MOVE_PX) return 'b'
  const recent = (t: number) => t <= f.downAt && f.downAt - t <= SHIFT_MS
  if (recent(f.unitShiftAt) || (!mouse && recent(f.shiftAt))) return 'c'
  return null
}

/** 時刻の並びから、at までで最新の動きを選ぶ（at より後の動きは (b) の受け持ち） */
export function lastShiftBefore(times: readonly number[], at: number): number {
  let last = -Infinity
  for (const t of times) if (t <= at && t > last) last = t
  return last
}

// ---- 画面の中の動き ----

const now = () => performance.now()

/** 配置の動いた時刻（新しい 16 個だけ覚える） */
const shifts: number[] = []
function remember(t: number) {
  shifts.push(t)
  if (shifts.length > 16) shifts.shift()
}

/** 配置が動いたことを知らせる（シートの上端・キーボードの開閉・一覧の並べ替え・スクロールの跳び） */
export function noteLayoutShift() {
  remember(now())
}

function unitOf(t: EventTarget | null): Element | null {
  if (!(t instanceof Element)) return null
  const u = t.closest(UNIT)
  if (!u || (u instanceof HTMLInputElement && u.type === 'range')) return null
  return u
}

interface Press {
  unit: Element
  left: number
  top: number
  at: number
  pointerType: string
  /** 押し始めまでで最新の配置の動きの知らせ */
  shiftAt: number
  /** 押し始めまでで、このボタン（かその祖先）が動いた時刻（layout-shift） */
  unitShiftAt: number
}

/** 確かめ用の数（開発中だけ window.__tapGuard から読める） */
export const tapGuardStats = { a: 0, b: 0, c: 0, passed: 0, last: null as null | { reason: DropReason; target: string; at: number } }

let installed = false

/** document に守りをつなぐ（1 回だけ） */
export function installTapGuard(doc: Document = document) {
  if (installed) return
  installed = true
  let press: Press | null = null

  // Layout Instability: 押したボタン（かその祖先）が動いた時刻。押し始めに takeRecords で取り込む
  type Moved = { at: number; node: Node }
  const movedNodes: Moved[] = []
  let observer: PerformanceObserver | null = null
  const take = (list: PerformanceEntryList) => {
    for (const e of list as unknown as LayoutShiftEntry[]) {
      for (const s of e.sources ?? []) {
        if (!s.node) continue
        const d = Math.max(Math.abs(s.currentRect.x - s.previousRect.x), Math.abs(s.currentRect.y - s.previousRect.y))
        if (d < MOVE_PX) continue
        movedNodes.push({ at: e.startTime, node: s.node })
      }
    }
    const old = now() - 2000
    while (movedNodes.length && (movedNodes.length > 64 || movedNodes[0].at < old)) movedNodes.shift()
  }
  try {
    if (PerformanceObserver.supportedEntryTypes?.includes('layout-shift')) {
      observer = new PerformanceObserver((l) => take(l.getEntries()))
      observer.observe({ type: 'layout-shift' })
    }
  } catch {
    observer = null
  }
  const unitShiftAt = (unit: Element, at: number) => {
    if (observer) take(observer.takeRecords())
    let last = -Infinity
    for (const m of movedNodes) if (m.at <= at && m.at > last && m.node.contains(unit)) last = m.at
    return last
  }

  doc.addEventListener(
    'pointerdown',
    (e) => {
      if (!e.isPrimary) return
      const at = now()
      const unit = unitOf(e.target) ?? (e.target instanceof Element ? e.target : null)
      if (!unit) {
        press = null
        return
      }
      const r = unit.getBoundingClientRect()
      press = {
        unit, left: r.left, top: r.top, at, pointerType: e.pointerType,
        shiftAt: lastShiftBefore(shifts, at), unitShiftAt: unitShiftAt(unit, at),
      }
    },
    true,
  )

  doc.addEventListener(
    'click',
    (e) => {
      const p = press
      press = null // 1 組ずつ（ラベルが入力欄へ送り直す click は、押し始めの無い click として通す）
      const unit = unitOf(e.target)
      const pointerType = (e as PointerEvent).pointerType || p?.pointerType || ''
      let moved = 0
      if (p && p.unit.isConnected) {
        const r = p.unit.getBoundingClientRect()
        moved = Math.max(Math.abs(r.left - p.left), Math.abs(r.top - p.top))
      }
      const reason = judgeClick({
        trusted: e.isTrusted,
        detail: e.detail,
        pointerType,
        hasUnit: unit !== null,
        pressed: p !== null,
        // 押したボタンが消えた（作り直された）ときは、同じ所の作り直しでも別のボタンとみなす
        sameUnit: p !== null && unit === p.unit,
        moved,
        downAt: p?.at ?? 0,
        shiftAt: p?.shiftAt ?? -Infinity,
        unitShiftAt: p?.unitShiftAt ?? -Infinity,
      })
      if (!reason) {
        tapGuardStats.passed++
        return
      }
      e.preventDefault()
      e.stopImmediatePropagation()
      tapGuardStats[reason]++
      tapGuardStats.last = { reason, target: describe(unit), at: now() }
    },
    true,
  )

  if (import.meta.env?.DEV) (window as unknown as { __tapGuard: unknown }).__tapGuard = tapGuardStats
}

function describe(el: Element | null) {
  if (!el) return ''
  const label = el.getAttribute('aria-label') ?? el.getAttribute('title') ?? el.textContent?.trim().slice(0, 24) ?? ''
  return `${el.tagName.toLowerCase()} ${label}`
}

/** Layout Instability の項目（lib.dom に無いので必要な所だけ） */
interface LayoutShiftEntry extends PerformanceEntry {
  sources?: { node: Node | null; previousRect: DOMRectReadOnly; currentRect: DOMRectReadOnly }[]
}
