// tapGuard.ts のテスト（画面全体のタップの守り。文書 24 の ML3）。実行: npm test
// 判断（judgeClick）は純粋な関数で試し、document につなぐ所は小さな作り物の DOM で試す
// （このリポジトリのテストは node で流すので jsdom が無い）。
import { judgeClick, lastShiftBefore, MOVE_PX, SHIFT_MS, type ClickFacts } from './tapGuard.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// ---- 判断（純粋な関数） ----
const base: ClickFacts = {
  trusted: true, detail: 1, pointerType: 'touch', hasUnit: true, pressed: true,
  sameUnit: true, moved: 0, downAt: 10_000, shiftAt: -Infinity, unitShiftAt: -Infinity,
}
const j = (o: Partial<ClickFacts>) => judgeClick({ ...base, ...o })

check('ふつうのタップは通す', j({}), null)
check('(a) 押し始めと別のボタン', j({ sameUnit: false }), 'a')
check(`(b) 押している間に ${MOVE_PX}px 動いた`, j({ moved: MOVE_PX }), 'b')
check(`(b) ${MOVE_PX - 1}px は通す`, j({ moved: MOVE_PX - 1 }), null)
check('(c) 押し始めの 0.1 秒前に配置が動いた', j({ shiftAt: 10_000 - 100 }), 'c')
check(`(c) ちょうど ${SHIFT_MS}ms 前は捨てる`, j({ shiftAt: 10_000 - SHIFT_MS }), 'c')
check(`(c) ${SHIFT_MS + 1}ms 前は通す`, j({ shiftAt: 10_000 - SHIFT_MS - 1 }), null)
check('(c) 押し始めと同時に動いた', j({ shiftAt: 10_000 }), 'c')
check('(c) 押した後の動きは (c) で見ない（(a)(b) の受け持ち）', j({ shiftAt: 10_050 }), null)
check('(c) 押したボタン自身が直前に動いた（layout-shift）', j({ unitShiftAt: 10_000 - 200 }), 'c')
check('(c) ボタン自身の動きも 0.35 秒より前なら通す', j({ unitShiftAt: 10_000 - 400 }), null)
check('(a) が (b)(c) より先', j({ sameUnit: false, moved: 30, shiftAt: 9_900 }), 'a')
check('ペンは指と同じ', j({ pointerType: 'pen', sameUnit: false }), 'a')
check('種類が分からない click は指と同じ', j({ pointerType: '', moved: 20 }), 'b')

// 邪魔しないもの
check('キーボードの click（detail 0）は通す', j({ detail: 0, sameUnit: false, moved: 30, shiftAt: 9_900 }), null)
check('プログラムの click（isTrusted false）は通す', j({ trusted: false, sameUnit: false, shiftAt: 9_900 }), null)
check('ボタンの単位の外（入力欄・グラフ）は通す', j({ hasUnit: false, sameUnit: false, shiftAt: 9_900 }), null)
check('押し始めの無い click（ラベルの送り直し）は通す', j({ pressed: false, sameUnit: false }), null)

// マウスは (c) だけ
check('マウス: 別のボタンでも通す', j({ pointerType: 'mouse', sameUnit: false }), null)
check('マウス: 動いても通す', j({ pointerType: 'mouse', moved: 40 }), null)
check('マウス: ほかの所の動きの知らせ（キーボードを閉じたなど）では捨てない', j({ pointerType: 'mouse', shiftAt: 9_800 }), null)
check('マウス: 押したボタン自身が直前に動いたら捨てる', j({ pointerType: 'mouse', unitShiftAt: 9_800 }), 'c')
check('マウス: 押した後の動きでは捨てない', j({ pointerType: 'mouse', unitShiftAt: 10_080 }), null)

check('最新の動き（押し始めまで）', lastShiftBefore([100, 900, 400, 1200], 1000), 900)
check('動きが無い', lastShiftBefore([], 1000), -Infinity)
check('押し始めより後だけ', lastShiftBefore([1100], 1000), -Infinity)

// ---- document につなぐ所（作り物の DOM） ----
let clock = 0
Object.defineProperty(performance, 'now', { value: () => clock, configurable: true })

class FakeElement {
  parent: FakeElement | null = null
  rect = { left: 0, top: 0 }
  isConnected = true
  tag: string
  attrs: Record<string, string>
  constructor(tag: string, attrs: Record<string, string> = {}) {
    this.tag = tag
    this.attrs = attrs
  }
  add(c: FakeElement) {
    c.parent = this
    return c
  }
  closest(_sel: string): FakeElement | null {
    const unitTags = ['button', 'label', 'input', 'select', 'textarea', 'summary']
    const unitRoles = ['button', 'tab', 'menuitem', 'option', 'radio', 'checkbox', 'switch']
    for (let e: FakeElement | null = this; e; e = e.parent) {
      if (unitTags.includes(e.tag) || (e.tag === 'a' && 'href' in e.attrs) || unitRoles.includes(e.attrs.role)) return e
    }
    return null
  }
  contains(o: FakeElement) {
    for (let e: FakeElement | null = o; e; e = e.parent) if (e === this) return true
    return false
  }
  getBoundingClientRect() {
    return { ...this.rect }
  }
  getAttribute(k: string) {
    return this.attrs[k] ?? null
  }
  get textContent() {
    return this.tag
  }
  get tagName() {
    return this.tag.toUpperCase()
  }
}
class FakeInput extends FakeElement {
  get type() {
    return this.attrs.type ?? 'text'
  }
}
;(globalThis as Record<string, unknown>).Element = FakeElement
;(globalThis as Record<string, unknown>).HTMLInputElement = FakeInput

type Handler = (e: FakeEvent) => void
const handlers: Record<string, Handler[]> = {}
const fakeDoc = {
  addEventListener(type: string, h: Handler, capture: boolean) {
    if (!capture) throw new Error('捕まえる段でつなぐはず')
    ;(handlers[type] ??= []).push(h)
  },
}
class FakeEvent {
  defaultPrevented = false
  stopped = false
  isPrimary = true
  isTrusted = true
  detail = 1
  pointerType = 'touch'
  type: string
  target: FakeElement
  constructor(type: string, target: FakeElement, o: Partial<FakeEvent> = {}) {
    this.type = type
    this.target = target
    Object.assign(this, o)
  }
  preventDefault() {
    this.defaultPrevented = true
  }
  stopImmediatePropagation() {
    this.stopped = true
  }
}
const fire = (type: string, target: FakeElement, o: Partial<FakeEvent> = {}) => {
  const e = new FakeEvent(type, target, o)
  for (const h of handlers[type] ?? []) h(e)
  return e
}
/** 押して click まで。途中で mid() を呼ぶ（配置を動かすなど）。捨てられたら true */
function tap(down: FakeElement, up: FakeElement = down, o: Partial<FakeEvent> = {}, mid?: () => void) {
  fire('pointerdown', down, o)
  mid?.()
  clock += 80
  const e = fire('click', up, o)
  clock += 1000
  return e.defaultPrevented && e.stopped
}

const { installTapGuard, noteLayoutShift, tapGuardStats } = await import('./tapGuard.ts')
installTapGuard(fakeDoc as unknown as Document)

const root = new FakeElement('div')
const gear = root.add(new FakeElement('button', { 'aria-label': '⚙' }))
const gearIcon = gear.add(new FakeElement('span'))
const sample = root.add(new FakeElement('button', { 'aria-label': 'サンプル' }))
const field = root.add(new FakeElement('math-field'))
const slider = root.add(new FakeInput('input', { type: 'range' }))
const tabEl = root.add(new FakeElement('div', { role: 'tab' }))
const label = root.add(new FakeElement('label'))
const box = label.add(new FakeInput('input', { type: 'checkbox' }))

clock = 5000
check('DOM: ふつうのタップ', tap(gear), false)
check('DOM: 子要素で押してボタンで click（同じボタン）', tap(gearIcon, gear), false)
check('DOM: ボタンで押して子要素で click', tap(gear, gearIcon), false)
check('DOM: (a) ⚙ で押してサンプルで click', tap(gear, sample), true)
check('DOM: (a) 入力欄で押してボタンで click', tap(field, sample), true)
check('DOM: (b) 押している間にボタンが 10px 動いた', tap(gear, gear, {}, () => (gear.rect = { left: 0, top: 10 })), true)
gear.rect = { left: 0, top: 0 }
check('DOM: (b) 7px は通す', tap(gear, gear, {}, () => (gear.rect = { left: 7, top: 0 })), false)
gear.rect = { left: 0, top: 0 }
noteLayoutShift()
clock += 200
check('DOM: (c) 配置が動いた 0.2 秒後のタップ', tap(sample), true)
noteLayoutShift()
clock += 400
check('DOM: (c) 0.4 秒後のタップは通す', tap(sample), false)
check('DOM: 押した後の知らせ（同じボタン・動かない）は通す', tap(sample, sample, {}, () => noteLayoutShift()), false)
check('DOM: 押したボタンが消えて作り直された', tap(gear, sample, {}, () => (gear.isConnected = false)), true)
gear.isConnected = true

// 邪魔しないもの
check('DOM: 入力欄への click は通す', tap(sample, field), false)
check('DOM: スライダーは通す', tap(sample, slider), false)
check('DOM: キーボードの click（detail 0）', tap(gear, sample, { detail: 0 }), false)
check('DOM: プログラムの click', tap(gear, sample, { isTrusted: false }), false)
check('DOM: role=tab も単位', tap(gear, tabEl), true)
// ラベル: ラベルへの click の後に、ブラウザが入力欄へ click を送り直す（押し始めは 1 組で使い切る）
fire('pointerdown', label)
clock += 80
check('DOM: ラベルへの click', fire('click', label).defaultPrevented, false)
check('DOM: ラベルが入力欄へ送り直す click', fire('click', box).defaultPrevented, false)
clock += 1000
// 2 本目の指は見ない
fire('pointerdown', gear)
fire('pointerdown', sample, { isPrimary: false })
clock += 80
check('DOM: 2 本目の指の pointerdown で押し始めを替えない', fire('click', gear).defaultPrevented, false)
clock += 1000

// マウス
const mouse = { pointerType: 'mouse' }
check('DOM: マウスで別のボタンに click', tap(gear, sample, mouse), false)
check('DOM: マウスで押している間に動いた', tap(gear, gear, mouse, () => (gear.rect = { left: 0, top: 30 })), false)
gear.rect = { left: 0, top: 0 }
noteLayoutShift()
clock += 100
check('DOM: マウスはほかの所の動きの知らせの直後でも通す', tap(gear, gear, mouse), false)
check('DOM: マウスで押した後に配置が動いた（キーボードが閉じた）は通す', tap(gear, gear, mouse, () => noteLayoutShift()), false)
// （layout-shift はブラウザだけにあるので、台本 scripts/check-tap-guard.mjs で試す）

check('数え', { a: tapGuardStats.a, b: tapGuardStats.b, c: tapGuardStats.c, last: tapGuardStats.last?.reason }, { a: 4, b: 1, c: 1, last: 'a' })

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('tapGuard.ts: すべて成功')
