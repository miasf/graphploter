// 押している間だけ、反対の見方を覗くボタン。短く押せばふつうの切り替え（onclick）、長く押せば（指・マウス・スペースではなくポインターだけ）離すまで反対の見方
/** 長く押したとみなすまでの時間（ms） */
export const HOLD_MS = 350

/** onPeek: 覗き始め・終わりに 1 回ずつ。終わりは必ず呼ぶ（指が外れた・取り消された・ボタンが消えたときも） */
export function holdPeek(node: HTMLElement, onPeek: () => void) {
  let timer: ReturnType<typeof setTimeout> | undefined
  let peeking = false
  /** 覗き終わりの click は、切り替えとして扱わない */
  let swallow = false
  let peek = onPeek
  const down = (e: PointerEvent) => {
    if (e.button !== 0) return
    swallow = false
    clearTimeout(timer)
    timer = setTimeout(() => {
      peeking = true
      swallow = true
      peek()
    }, HOLD_MS)
  }
  const up = () => {
    clearTimeout(timer)
    if (!peeking) return
    peeking = false
    peek()
  }
  const click = (e: Event) => {
    if (!swallow) return
    swallow = false
    e.preventDefault()
    e.stopImmediatePropagation()
  }
  const menu = (e: Event) => {
    if (peeking) e.preventDefault()
  }
  node.addEventListener('pointerdown', down)
  node.addEventListener('pointerleave', up)
  node.addEventListener('contextmenu', menu)
  node.addEventListener('click', click, true)
  window.addEventListener('pointerup', up)
  window.addEventListener('pointercancel', up)
  return {
    update(next: () => void) {
      peek = next
    },
    destroy() {
      up()
      node.removeEventListener('pointerdown', down)
      node.removeEventListener('pointerleave', up)
      node.removeEventListener('contextmenu', menu)
      node.removeEventListener('click', click, true)
      window.removeEventListener('pointerup', up)
      window.removeEventListener('pointercancel', up)
    },
  }
}
