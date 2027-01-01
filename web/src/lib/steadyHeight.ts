// スライダーを動かしている間、式の下の説明の増減で、下の行が上下に揺れないようにする。
//
// 条件・式の形・真偽が変わると、説明の行数が変わる。文の種類ごとに一番長い文を用意する方式（kindReserve.ts）は、用意の無い文で漏れるので、
// 欄ごとに「スライダーが動き始めてから一番高かった高さ」を下回らせない（伸びることはあっても、縮んでまた伸びる往復は起きない）。
// 式を書き換えた・欄の幅が変わった・⚙ を開け閉めした・その行のボタンを押したときに戻す。スライダーを動かすまでは何もしない（式を打っている間の高さは中身のとおり）。
//
// 初めて伸びるときは、つかんでいるスライダーが指の下から逃げないように、一覧を同じだけ送る。

type Box = { el: Element; hold: () => void; free: () => void }
const boxes = new Set<Box>()

/** スライダーの値が変わる直前に呼ぶ（再生・図の点のドラッグ。つかんで動かすときは watchGrip が呼ぶ）。まだ留めていない欄を、今の高さで留める */
export function holdHeights(): void {
  for (const b of boxes) b.hold()
}

/** 式を書き換えたとき: どの行の説明も変わりうるので、全部の欄を中身の高さに戻す */
export function forgetHeights(): void {
  for (const b of boxes) b.free()
}

/** 次の高さ: 留めていれば、前より低くしない（小数の揺れ 0.5 画素までは同じとみなす） */
export function nextHeight(kept: number, now: number): number {
  return now > kept + 0.5 ? now : kept
}

/** つかんでいる部品（一覧の中のスライダー）か、最後に押したボタン（次にどこかを押すまで。▶ を止める・元に戻すために、同じ所をもう一度押せるように）と、そのときの画面での高さ */
let grip: { el: Element; top: number; list: Element; button: boolean } | null = null

/** 上から送れる一番近い祖先 */
function scrollerOf(el: Element): Element | null {
  for (let e = el.parentElement; e; e = e.parentElement) if (/auto|scroll/.test(getComputedStyle(e).overflowY)) return e
  return null
}

function watchGrip(): void {
  const down = (ev: Event) => {
    const el = ev.target instanceof Element ? ev.target.closest('input[type="range"], [role="slider"], button') : null
    const list = el && scrollerOf(el)
    grip = el && list ? { el, top: el.getBoundingClientRect().top, list, button: el.matches('button') } : null
  }
  const up = () => {
    if (grip && !grip.button) grip = null
  }
  // どのスライダーでも、値が変わる前に留める（積分の進み具合・持ち上げ・分割数・断面の値など、パラメータでないスライダーも。▶ は App の値を入れる所）
  addEventListener('input', (ev) => { if (ev.target instanceof HTMLInputElement && ev.target.type === 'range') holdHeights() }, true)
  // 利用者が一覧を送ったときは、送った先の高さを基準にする
  const moved = () => {
    // 自分で送った分は数えない（送った直後に届いた次の伸びを、基準に入れてしまわないように）
    if (grip && grip.list.scrollTop !== sent) grip.top = grip.el.getBoundingClientRect().top
  }
  addEventListener('pointerdown', down, true)
  addEventListener('resize', () => (grip = null))
  for (const t of ['pointerup', 'pointercancel', 'blur']) addEventListener(t, up, true)
  // 欄の中のボタン・チェックで中身を減らしたときは、その行だけ中身の高さに戻す（空いた余白を残さない）
  addEventListener('click', (ev) => {
    const row = ev.target instanceof Element && ev.target.closest('button, select, summary, input:not([type="range"])')?.closest('li')
    if (row) for (const b of boxes) if (row.contains(b.el)) b.free()
  })
  for (const t of ['wheel', 'touchmove', 'scroll']) addEventListener(t, () => requestAnimationFrame(moved), { capture: true, passive: true })
}
let watching = false
/** 最後に自分で送った先（一覧の scrollTop） */
let sent = -1

/**
 * 押すと自分より上の段が増減するボタン（成分を追加・消す）: 段が変わった後に、ボタンが動いた分だけ一覧を送って、指の下に残す。
 * 一覧の終わりで送れないときは、動いたまま。done は画面が書き換わった後（Svelte の tick）
 */
export async function keepUnderFinger(button: Element, done: () => Promise<void>): Promise<void> {
  const list = scrollerOf(button)
  const top = button.getBoundingClientRect().top
  await done()
  if (!list || !button.isConnected) return
  const shift = button.getBoundingClientRect().top - top
  if (Math.abs(shift) > 0.5) list.scrollTop += shift
}

/** つかんでいるスライダーが動いた分だけ、一覧を送って戻す（描く前なので、動いて見えない） */
function keepGrip(): void {
  if (!grip?.el.isConnected) return
  const shift = grip.el.getBoundingClientRect().top - grip.top
  if (Math.abs(shift) <= 0.5) return
  grip.list.scrollTop += shift
  sent = grip.list.scrollTop
}

/** 欄の高さを留める（Svelte の action。use:steadyHeight={鍵}。鍵が変わったら中身の高さに戻す） */
export function steadyHeight(box: HTMLElement, key: string) {
  if (!watching) {
    watching = true
    watchGrip()
  }
  let held = false
  let kept = 0
  let width = box.clientWidth
  const set = (h: number) => {
    kept = h
    box.style.minHeight = h > 0 ? `${h}px` : ''
  }
  const self: Box = {
    el: box,
    hold() {
      if (held) return
      held = true
      set(box.getBoundingClientRect().height)
    },
    free() {
      held = false
      set(0)
    },
  }
  const ro = new ResizeObserver(() => {
    if (box.clientWidth !== width) {
      width = box.clientWidth
      if (held) {
        set(0)
        set(box.getBoundingClientRect().height)
      }
    }
    if (held) {
      const next = nextHeight(kept, box.getBoundingClientRect().height)
      if (next !== kept) set(next)
    }
    keepGrip()
  })
  ro.observe(box)
  boxes.add(self)
  return {
    update(next: string) {
      if (next === key) return
      key = next
      self.free()
    },
    destroy() {
      ro.disconnect()
      boxes.delete(self)
    },
  }
}
